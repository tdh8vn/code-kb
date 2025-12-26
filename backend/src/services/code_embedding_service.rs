//! Code Embedding Service
//!
//! Orchestrates embedding generation for CodeChunk nodes.
//! Uses voyage-code-3 model for code-specialized embedding.
//!
//! # Features
//! - AST-aware code chunking (preserves syntactic structure)
//! - Batch embedding generation for CodeChunks
//! - Progress tracking and statistics
//! - Efficient batching (128 texts per API call)
//! - Source code extraction from physical files

use std::path::Path;
use std::sync::Arc;
use std::time::Instant;

use chrono::Utc;
use log::{debug, info, warn, error};
use serde::{Deserialize, Serialize};
use tokio::fs;

use crate::ai::{
    VoyageClient, VoyageError, EmbeddingInputType, VoyageModel,
    AstCodeChunker, AstChunkerConfig, AstChunk, ChunkerError,
    CodeChunkService, CodeChunkInfo,
};
use crate::db::falkordb::FalkorDBClient;
use crate::db::graph_schema::{get_graph_name, NodeType};
use crate::parsers::language_config::Language;
use crate::error::AppError;
use crate::services::StorageService;
use crate::services::project_logger::{
    log_info, log_debug, log_warn, log_error, log_separator, log_step_start, log_step_end, log_data
};

/// Batch size for embedding API calls (Voyage AI limit is 128)
const EMBEDDING_BATCH_SIZE: usize = 50;

/// Maximum chunk size in non-whitespace characters
const MAX_CHUNK_SIZE: usize = 1500;

/// Number of AST nodes to overlap between chunks (for context continuity)
const CHUNK_OVERLAP_NODES: usize = 2;

// ============================================================================
// STATISTICS AND RESULT TYPES
// ============================================================================

/// Statistics for code embedding operation
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CodeEmbeddingStats {
    /// Total callable entities (Function/Method) in project
    pub total_entities: usize,
    /// Entities that have been chunked (have CodeChunk nodes)
    pub chunked_entities: usize,
    /// Entities that need chunking
    pub pending_chunk_entities: usize,
    /// Total CodeChunk nodes
    pub total_chunks: usize,
    /// CodeChunks with embeddings
    pub embedded_chunks: usize,
    /// CodeChunks without embeddings
    pub pending_embedding_chunks: usize,
}

/// Progress information during embedding
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CodeEmbeddingProgress {
    /// Current phase: "chunking" or "embedding"
    pub phase: String,
    /// Current item being processed
    pub current: usize,
    /// Total items to process
    pub total: usize,
    /// Percentage complete (0.0 - 100.0)
    pub percentage: f32,
}

/// Result of a code embedding run
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CodeEmbeddingResult {
    /// Number of entities chunked
    pub entities_chunked: usize,
    /// Number of chunks created
    pub chunks_created: usize,
    /// Number of chunks embedded
    pub chunks_embedded: usize,
    /// Number of failures
    pub failures: usize,
    /// Duration in seconds
    pub duration_secs: f64,
}

/// Entity info for chunking
#[derive(Debug, Clone)]
struct EntityInfo {
    qualified_name: String,
    file_path: String,
    start_line: i32,
    end_line: i32,
    has_chunks: bool,
}

// ============================================================================
// CODE EMBEDDING SERVICE
// ============================================================================

/// Code Embedding Service
///
/// Manages code chunking and embedding generation for Function/Method entities.
#[derive(Clone)]
pub struct CodeEmbeddingService {
    voyage_client: Arc<VoyageClient>,
    falkordb_client: Arc<FalkorDBClient>,
    code_chunk_service: CodeChunkService,
    ast_chunker: Arc<AstCodeChunker>,
    storage_service: Arc<StorageService>,
}

impl CodeEmbeddingService {
    /// Create a new CodeEmbeddingService
    ///
    /// # Arguments
    /// * `voyage_client` - VoyageClient configured for voyage-code-3
    /// * `falkordb_client` - FalkorDB client
    /// * `storage_service` - Storage service for reading source files
    pub fn new(
        voyage_client: Arc<VoyageClient>,
        falkordb_client: Arc<FalkorDBClient>,
        storage_service: Arc<StorageService>,
    ) -> Self {
        let code_chunk_service = CodeChunkService::new((*falkordb_client).clone());

        let config = AstChunkerConfig::default()
            .max_size(MAX_CHUNK_SIZE)
            .overlap(CHUNK_OVERLAP_NODES);
        let ast_chunker = Arc::new(AstCodeChunker::with_config(config));

        Self {
            voyage_client,
            falkordb_client,
            code_chunk_service,
            ast_chunker,
            storage_service,
        }
    }

    /// Get the model name being used
    pub fn model_name(&self) -> &str {
        self.voyage_client.model_name()
    }

    /// Get embedding statistics for a project
    pub async fn get_stats(&self, project_id: &str) -> Result<CodeEmbeddingStats, AppError> {
        let graph_name = get_graph_name(project_id);

        // Count entities with code (any node with file_path + start_line + end_line)
        let entity_query = r#"
            MATCH (n)
            WHERE n.file_path IS NOT NULL
            AND n.start_line IS NOT NULL
            AND n.end_line IS NOT NULL
            RETURN
                count(n) as total,
                sum(CASE WHEN n.code_chunk_count IS NOT NULL AND n.code_chunk_count > 0 THEN 1 ELSE 0 END) as chunked
        "#;

        let entity_result = self.falkordb_client
            .query_with_stats(&graph_name, entity_query)
            .map_err(|e| AppError::InternalError(format!("Failed to get entity stats: {}", e)))?;

        let (total_entities, chunked_entities) = if let Some(row) = entity_result.data.get(1) {
            let total: usize = row.get(0).and_then(|s| s.parse().ok()).unwrap_or(0);
            let chunked: usize = row.get(1).and_then(|s| s.parse().ok()).unwrap_or(0);
            (total, chunked)
        } else {
            (0, 0)
        };

        // Count chunks
        let total_chunks = self.code_chunk_service.count_total_chunks(project_id).await?;
        let embedded_chunks = self.code_chunk_service.count_embedded_chunks(project_id).await?;

        Ok(CodeEmbeddingStats {
            total_entities,
            chunked_entities,
            pending_chunk_entities: total_entities.saturating_sub(chunked_entities),
            total_chunks,
            embedded_chunks,
            pending_embedding_chunks: total_chunks.saturating_sub(embedded_chunks),
        })
    }

    /// Run full code embedding pipeline
    ///
    /// 1. Find entities needing chunking
    /// 2. Extract code from source files
    /// 3. Chunk code using AST chunker
    /// 4. Store CodeChunk nodes
    /// 5. Generate embeddings for chunks
    ///
    /// # Arguments
    /// * `project_id` - Project ID
    /// * `force` - If true, re-chunk and re-embed all entities
    pub async fn run_code_embedding(
        &self,
        project_id: &str,
        force: bool,
    ) -> Result<CodeEmbeddingResult, AppError> {
        let start_time = Instant::now();
        let component = "CODE_EMBEDDING";

        log_separator(project_id, "CODE EMBEDDING PIPELINE");
        log_info(project_id, component, &format!("Starting code embedding for project: {}", project_id));
        log_info(project_id, component, &format!("Force mode: {}", force));
        log_info(project_id, component, &format!("Model: {}", self.model_name()));

        info!("╔══════════════════════════════════════════════════════════════╗");
        info!("║              CODE EMBEDDING PIPELINE START                   ║");
        info!("╚══════════════════════════════════════════════════════════════╝");
        info!("Project: {}, Force: {}", project_id, force);

        // Phase 1: Get entities needing chunking
        log_step_start(project_id, "PHASE 1", "Getting entities for chunking");
        let entities = self.get_entities_for_chunking(project_id, force).await?;
        log_info(project_id, component, &format!("Found {} entities to process", entities.len()));
        log_step_end(project_id, "PHASE 1", &format!("{} entities found", entities.len()), true);

        if entities.is_empty() {
            info!("No entities need chunking");
        }

        // Phase 2: Chunk code for each entity
        log_step_start(project_id, "PHASE 2", "Chunking entity code");
        let mut chunks_created = 0;
        let mut chunk_failures = 0;

        for (idx, entity) in entities.iter().enumerate() {
            if (idx + 1) % 10 == 0 || idx == 0 {
                log_debug(project_id, component, &format!(
                    "Chunking entity {}/{}: {}",
                    idx + 1, entities.len(), entity.qualified_name
                ));
            }

            match self.chunk_entity_code(project_id, entity).await {
                Ok(count) => {
                    chunks_created += count;
                }
                Err(e) => {
                    warn!("Failed to chunk entity {}: {}", entity.qualified_name, e);
                    log_warn(project_id, component, &format!(
                        "Failed to chunk {}: {}", entity.qualified_name, e
                    ));
                    chunk_failures += 1;
                }
            }
        }

        log_step_end(project_id, "PHASE 2", &format!(
            "{} chunks created, {} failures", chunks_created, chunk_failures
        ), chunk_failures == 0);

        // Phase 3: Embed all chunks without embeddings
        log_step_start(project_id, "PHASE 3", "Generating embeddings for chunks");
        let chunks_embedded = self.embed_chunks(project_id, force).await?;
        log_step_end(project_id, "PHASE 3", &format!("{} chunks embedded", chunks_embedded), true);

        let duration = start_time.elapsed();
        let duration_secs = duration.as_secs_f64();

        info!("╔══════════════════════════════════════════════════════════════╗");
        info!("║              CODE EMBEDDING PIPELINE COMPLETE                ║");
        info!("╠══════════════════════════════════════════════════════════════╣");
        info!("║  Entities chunked: {:>6}                                    ║", entities.len());
        info!("║  Chunks created:   {:>6}                                    ║", chunks_created);
        info!("║  Chunks embedded:  {:>6}                                    ║", chunks_embedded);
        info!("║  Failures:         {:>6}                                    ║", chunk_failures);
        info!("║  Duration:         {:>6.2}s                                   ║", duration_secs);
        info!("╚══════════════════════════════════════════════════════════════╝");

        log_separator(project_id, "CODE EMBEDDING COMPLETE");

        Ok(CodeEmbeddingResult {
            entities_chunked: entities.len(),
            chunks_created,
            chunks_embedded,
            failures: chunk_failures,
            duration_secs,
        })
    }

    /// Get entities that need chunking
    async fn get_entities_for_chunking(
        &self,
        project_id: &str,
        force: bool,
    ) -> Result<Vec<EntityInfo>, AppError> {
        let graph_name = get_graph_name(project_id);

        // Build query based on force flag
        let condition = if force {
            // Force: all entities with file_path and line info
            "n.file_path IS NOT NULL AND n.start_line IS NOT NULL AND n.end_line IS NOT NULL"
        } else {
            // Normal: only entities without chunks
            "n.file_path IS NOT NULL AND n.start_line IS NOT NULL AND n.end_line IS NOT NULL AND (n.code_chunk_count IS NULL OR n.code_chunk_count = 0)"
        };

        // Any node with file_path + start_line + end_line has embeddable code
        let query = format!(
            r#"MATCH (n)
            WHERE {}
            RETURN n.qualified_name, n.file_path, n.start_line, n.end_line,
                   n.code_chunk_count IS NOT NULL AND n.code_chunk_count > 0 as has_chunks
            ORDER BY n.qualified_name"#,
            condition
        );

        let result = self.falkordb_client
            .query_with_stats(&graph_name, &query)
            .map_err(|e| AppError::InternalError(format!("Failed to get entities: {}", e)))?;

        let mut entities = Vec::new();

        // Skip header row (index 0), process data rows
        for row in result.data.iter().skip(1) {
            if row.len() >= 5 {
                let qualified_name = row.get(0).cloned().unwrap_or_default();
                let file_path = row.get(1).cloned().unwrap_or_default();
                let start_line: i32 = row.get(2).and_then(|s| s.parse().ok()).unwrap_or(0);
                let end_line: i32 = row.get(3).and_then(|s| s.parse().ok()).unwrap_or(0);
                let has_chunks = row.get(4).map(|s| s == "true").unwrap_or(false);

                if !qualified_name.is_empty() && !file_path.is_empty() && start_line > 0 {
                    entities.push(EntityInfo {
                        qualified_name,
                        file_path,
                        start_line,
                        end_line,
                        has_chunks,
                    });
                }
            }
        }

        Ok(entities)
    }

    /// Extract code snippet from source file
    async fn extract_code_snippet(
        &self,
        project_id: &str,
        file_path: &str,
        start_line: i32,
        end_line: i32,
    ) -> Result<String, AppError> {
        // Normalize file_path: convert backslashes to forward slashes for cross-platform compatibility
        let normalized_file_path = file_path.replace('\\', "/");

        // Build the full path
        // Check if file_path already contains the full storage path (./storage/{project_id}/...)
        // If so, use it directly; otherwise, join with project_path
        let full_path = if normalized_file_path.contains("/storage/")
            || normalized_file_path.starts_with("./storage/")
            || normalized_file_path.starts_with("storage/")
        {
            // file_path is already a full path - use it directly
            std::path::PathBuf::from(&normalized_file_path)
        } else {
            // file_path is relative - join with project_path
            let project_path = self.storage_service.project_path(project_id);
            project_path.join(&normalized_file_path)
        };

        // Read file content
        let file_content = fs::read_to_string(&full_path)
            .await
            .map_err(|e| AppError::InternalError(format!(
                "Failed to read file {}: {}", full_path.display(), e
            )))?;

        // Extract lines [start_line, end_line] (1-indexed)
        let lines: Vec<&str> = file_content.lines().collect();
        let start_idx = (start_line - 1).max(0) as usize;
        let end_idx = (end_line as usize).min(lines.len());

        if start_idx >= lines.len() {
            return Err(AppError::InternalError(format!(
                "Invalid line range {}-{} for file {} with {} lines",
                start_line, end_line, file_path, lines.len()
            )));
        }

        Ok(lines[start_idx..end_idx].join("\n"))
    }

    /// Chunk entity code using AST chunker
    async fn chunk_entity_code(
        &self,
        project_id: &str,
        entity: &EntityInfo,
    ) -> Result<usize, AppError> {
        // 1. Extract code snippet from source file
        let code = self.extract_code_snippet(
            project_id,
            &entity.file_path,
            entity.start_line,
            entity.end_line,
        ).await?;

        if code.trim().is_empty() {
            debug!("Empty code for entity: {}", entity.qualified_name);
            return Ok(0);
        }

        // 2. Detect language from file extension
        let language = Language::from_path(Path::new(&entity.file_path))
            .unwrap_or(Language::Python);

        // 3. Chunk with AST chunker
        let chunks = match self.ast_chunker.chunkify(&code, language) {
            Ok(chunks) => chunks,
            Err(e) => {
                // Log error but don't fail the whole operation
                debug!("AST chunking failed for {}: {}", entity.qualified_name, e);

                // Fallback: create single chunk with full code
                vec![AstChunk {
                    content: code.clone(),
                    start_line: 0,
                    end_line: code.lines().count() as i32 - 1,
                    chunk_index: 0,
                    size: code.chars().filter(|c| !c.is_whitespace()).count(),
                    node_count: 1,
                    has_overlap_prev: false,
                    has_overlap_next: false,
                    ancestors: vec![],
                }]
            }
        };

        // 4. Store chunks
        let count = self.code_chunk_service.store_code_chunks(
            project_id,
            &entity.qualified_name,
            &chunks,
            Some(self.model_name()),
        ).await?;

        Ok(count)
    }

    /// Embed all CodeChunks without embeddings
    async fn embed_chunks(
        &self,
        project_id: &str,
        force: bool,
    ) -> Result<usize, AppError> {
        let mut total_embedded = 0;
        let component = "EMBED_CHUNKS";

        loop {
            // Get batch of chunks needing embedding
            let chunks = if force {
                // For force mode, get ALL chunks (we'll re-embed them)
                self.code_chunk_service
                    .get_chunks_for_embedding(project_id, EMBEDDING_BATCH_SIZE)
                    .await?
            } else {
                self.code_chunk_service
                    .get_chunks_for_embedding(project_id, EMBEDDING_BATCH_SIZE)
                    .await?
            };

            if chunks.is_empty() {
                break;
            }

            log_debug(project_id, component, &format!(
                "Processing batch of {} chunks", chunks.len()
            ));

            // Prepare texts for embedding
            let texts: Vec<String> = chunks.iter()
                .map(|c| c.content.clone())
                .collect();

            // Generate embeddings
            let embeddings = match self.voyage_client
                .embed_batch(&texts, EmbeddingInputType::Document)
                .await
            {
                Ok(embs) => embs,
                Err(e) => {
                    error!("Embedding batch failed: {}", e);
                    log_error(project_id, component, &format!("Embedding failed: {}", e));
                    break;
                }
            };

            // Update chunks with embeddings
            let updates: Vec<(String, Vec<f32>)> = chunks.iter()
                .zip(embeddings.into_iter())
                .map(|(chunk, emb)| (chunk.qualified_name.clone(), emb))
                .collect();

            let updated = self.code_chunk_service
                .batch_update_chunk_embeddings(project_id, &updates, self.model_name())
                .await?;

            total_embedded += updated;

            log_debug(project_id, component, &format!(
                "Embedded {} chunks (total: {})", updated, total_embedded
            ));

            // If we got fewer than batch size, we're done
            if chunks.len() < EMBEDDING_BATCH_SIZE {
                break;
            }
        }

        Ok(total_embedded)
    }

    /// Embed a single entity's code
    pub async fn embed_single_entity(
        &self,
        project_id: &str,
        qualified_name: &str,
    ) -> Result<CodeEmbeddingResult, AppError> {
        let start_time = Instant::now();
        let graph_name = get_graph_name(project_id);

        // Get entity info
        let query = format!(
            r#"MATCH (n {{qualified_name: '{}'}})
            RETURN n.qualified_name, n.file_path, n.start_line, n.end_line,
                   n.code_chunk_count IS NOT NULL AND n.code_chunk_count > 0 as has_chunks"#,
            escape_cypher_string(qualified_name)
        );

        let result = self.falkordb_client
            .query_with_stats(&graph_name, &query)
            .map_err(|e| AppError::InternalError(format!("Failed to get entity: {}", e)))?;

        // Parse entity info
        let entity = if let Some(row) = result.data.get(1) {
            if row.len() >= 5 {
                EntityInfo {
                    qualified_name: row.get(0).cloned().unwrap_or_default(),
                    file_path: row.get(1).cloned().unwrap_or_default(),
                    start_line: row.get(2).and_then(|s| s.parse().ok()).unwrap_or(0),
                    end_line: row.get(3).and_then(|s| s.parse().ok()).unwrap_or(0),
                    has_chunks: row.get(4).map(|s| s == "true").unwrap_or(false),
                }
            } else {
                return Err(AppError::NotFound(format!("Entity not found: {}", qualified_name)));
            }
        } else {
            return Err(AppError::NotFound(format!("Entity not found: {}", qualified_name)));
        };

        // Chunk the entity
        let chunks_created = self.chunk_entity_code(project_id, &entity).await?;

        // Embed the chunks
        let chunks = self.code_chunk_service
            .get_code_chunks(project_id, qualified_name)
            .await?;

        let texts: Vec<String> = chunks.iter()
            .map(|c| c.content.clone())
            .collect();

        let chunks_embedded = if !texts.is_empty() {
            let embeddings = self.voyage_client
                .embed_batch(&texts, EmbeddingInputType::Document)
                .await
                .map_err(|e| AppError::InternalError(format!("Embedding failed: {}", e)))?;

            let updates: Vec<(String, Vec<f32>)> = chunks.iter()
                .zip(embeddings.into_iter())
                .map(|(chunk, emb)| (chunk.qualified_name.clone(), emb))
                .collect();

            self.code_chunk_service
                .batch_update_chunk_embeddings(project_id, &updates, self.model_name())
                .await?
        } else {
            0
        };

        let duration = start_time.elapsed();

        Ok(CodeEmbeddingResult {
            entities_chunked: 1,
            chunks_created,
            chunks_embedded,
            failures: 0,
            duration_secs: duration.as_secs_f64(),
        })
    }
}

// ============================================================================
// HELPER FUNCTIONS
// ============================================================================

/// Escape string for Cypher query
fn escape_cypher_string(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('\'', "\\'")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
        .replace('\t', "\\t")
}

// ============================================================================
// TESTS
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_code_embedding_stats_default() {
        let stats = CodeEmbeddingStats::default();
        assert_eq!(stats.total_entities, 0);
        assert_eq!(stats.chunked_entities, 0);
        assert_eq!(stats.total_chunks, 0);
    }

    #[test]
    fn test_code_embedding_result() {
        let result = CodeEmbeddingResult {
            entities_chunked: 10,
            chunks_created: 25,
            chunks_embedded: 25,
            failures: 0,
            duration_secs: 1.5,
        };

        assert_eq!(result.entities_chunked, 10);
        assert_eq!(result.chunks_created, 25);
        assert_eq!(result.failures, 0);
    }

    #[test]
    fn test_escape_cypher_string() {
        assert_eq!(escape_cypher_string("hello"), "hello");
        assert_eq!(escape_cypher_string("it's"), "it\\'s");
        assert_eq!(escape_cypher_string("line\nnew"), "line\\nnew");
    }
}
