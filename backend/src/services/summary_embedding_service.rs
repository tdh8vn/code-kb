//! Summary Embedding Service
//!
//! Orchestrates embedding generation for SummaryChunk nodes and parent nodes.
//! Uses voyage-3.5 model for multilingual text embedding.
//!
//! # Features
//! - Batch embedding generation for SummaryChunks
//! - Parent node description embedding (uses synthesized description for optimal search)
//! - Fallback to summary if description not available
//! - Progress tracking and statistics
//! - Efficient batching (128 texts per API call)
//! - Comprehensive logging for debugging and monitoring
//! - Project-specific file logging (similar to enrichment)
//!
//! # Description vs Summary
//! - `description`: Synthesized by DescriptionSynthesisService via LLM, optimized for semantic search
//! - `summary`: Raw enrichment output, used as fallback if description not available

use std::sync::Arc;
use std::time::Instant;

use chrono::Utc;
use log::{debug, info, warn, error};
use serde::{Deserialize, Serialize};

use crate::ai::{
    VoyageClient, VoyageError, EmbeddingInputType,
    build_chunk_embedding_text, build_parent_embedding_text, parse_keywords,
    SummaryChunkService, extract_summary_sections_from_json,
};
use crate::db::falkordb::FalkorDBClient;
use crate::db::graph_schema::{get_graph_name, NodeType, RelationshipType};
use crate::error::AppError;
use crate::services::project_logger::{
    log_info, log_debug, log_warn, log_error, log_separator, log_step_start, log_step_end, log_data
};

/// Batch size for embedding API calls (Voyage AI limit is 128)
const EMBEDDING_BATCH_SIZE: usize = 50;

/// Approximate tokens per character ratio for voyage-3.5
const CHARS_PER_TOKEN_ESTIMATE: f32 = 4.0;

/// Statistics for embedding operation
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SummaryEmbeddingStats {
    /// Total SummaryChunk nodes in project
    pub total_chunks: usize,
    /// SummaryChunks with embeddings
    pub embedded_chunks: usize,
    /// SummaryChunks without embeddings
    pub pending_chunks: usize,
    /// Total parent nodes with summaries
    pub total_parents: usize,
    /// Parents with summary embeddings
    pub embedded_parents: usize,
    /// Parents without summary embeddings
    pub pending_parents: usize,
}

/// Progress information during embedding
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmbeddingProgress {
    /// Current phase: "chunks" or "parents"
    pub phase: String,
    /// Current item being processed
    pub current: usize,
    /// Total items to process
    pub total: usize,
    /// Percentage complete (0.0 - 100.0)
    pub percentage: f32,
}

/// Result of an embedding run
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmbeddingResult {
    /// Number of chunks embedded
    pub chunks_embedded: usize,
    /// Number of parents embedded
    pub parents_embedded: usize,
    /// Number of failures
    pub failures: usize,
    /// Total tokens used
    pub tokens_used: u64,
}

/// Internal struct for chunk data from FalkorDB
#[derive(Debug, Clone)]
struct ChunkInfo {
    qualified_name: String,
    chunk_type: String,
    content: String,
    parent_keywords: String,
}

/// Internal struct for parent node data from FalkorDB
#[derive(Debug, Clone)]
struct ParentInfo {
    qualified_name: String,
    node_type: String,
    /// Synthesized description (preferred) or fallback to summary
    description: String,
    keywords: String,
    business_domain: String,
}

/// Summary Embedding Service
///
/// Manages embedding generation for SummaryChunk nodes and their parent nodes.
#[derive(Clone)]
pub struct SummaryEmbeddingService {
    voyage_client: Arc<VoyageClient>,
    falkordb_client: Arc<FalkorDBClient>,
    summary_chunk_service: SummaryChunkService,
}

impl SummaryEmbeddingService {
    /// Create a new SummaryEmbeddingService
    pub fn new(
        voyage_client: Arc<VoyageClient>,
        falkordb_client: Arc<FalkorDBClient>,
    ) -> Self {
        let summary_chunk_service = SummaryChunkService::new((*falkordb_client).clone());
        Self {
            voyage_client,
            falkordb_client,
            summary_chunk_service,
        }
    }

    /// Get embedding statistics for a project
    pub async fn get_stats(&self, project_id: &str) -> Result<SummaryEmbeddingStats, AppError> {
        let graph_name = get_graph_name(project_id);

        // Count total and embedded chunks
        let chunk_query = format!(
            r#"MATCH (c:{})
            RETURN
                count(c) as total,
                sum(CASE WHEN c.embedding IS NOT NULL THEN 1 ELSE 0 END) as embedded"#,
            NodeType::SummaryChunk.as_str()
        );

        let chunk_result = self.falkordb_client
            .query_with_stats(&graph_name, &chunk_query)
            .map_err(|e| AppError::InternalError(format!("Failed to get chunk stats: {}", e)))?;

        let (total_chunks, embedded_chunks) = if let Some(row) = chunk_result.data.get(1) {
            let total: usize = row.get(0).and_then(|s| s.parse().ok()).unwrap_or(0);
            let embedded: usize = row.get(1).and_then(|s| s.parse().ok()).unwrap_or(0);
            (total, embedded)
        } else {
            (0, 0)
        };

        // Count all enriched parent nodes with description or summary
        // Priority: description (synthesized, optimized for search) > summary (raw enrichment)
        // A node is embeddable if it has either description OR summary
        let parent_query = format!(
            r#"MATCH (n)
            WHERE (n.enriched = true OR n.custom_enriched = true)
            AND (n.description IS NOT NULL OR n.summary IS NOT NULL)
            RETURN
                count(n) as total,
                sum(CASE WHEN n.summary_embedding IS NOT NULL THEN 1 ELSE 0 END) as embedded"#
        );

        let parent_result = self.falkordb_client
            .query_with_stats(&graph_name, &parent_query)
            .map_err(|e| AppError::InternalError(format!("Failed to get parent stats: {}", e)))?;

        let (total_parents, embedded_parents) = if let Some(row) = parent_result.data.get(1) {
            let total: usize = row.get(0).and_then(|s| s.parse().ok()).unwrap_or(0);
            let embedded: usize = row.get(1).and_then(|s| s.parse().ok()).unwrap_or(0);
            (total, embedded)
        } else {
            (0, 0)
        };

        Ok(SummaryEmbeddingStats {
            total_chunks,
            embedded_chunks,
            pending_chunks: total_chunks.saturating_sub(embedded_chunks),
            total_parents,
            embedded_parents,
            pending_parents: total_parents.saturating_sub(embedded_parents),
        })
    }

    /// Create SummaryChunk nodes from existing enrichment data
    ///
    /// This method is called when there are enriched parents but no chunks.
    /// It reads the custom_enrichment_data from each parent and creates chunks.
    ///
    /// OPTIMIZED: Uses batch Cypher queries instead of individual queries per chunk.
    pub async fn create_chunks_from_enrichment(&self, project_id: &str) -> Result<usize, AppError> {
        let component = "CHUNK_CREATION";
        let graph_name = get_graph_name(project_id);

        log_separator(project_id, "CREATING CHUNKS FROM ENRICHMENT DATA");
        log_info(project_id, component, &format!("Project ID: {}", project_id));

        info!("╔══════════════════════════════════════════════════════════════╗");
        info!("║       CREATING CHUNKS FROM EXISTING ENRICHMENT DATA          ║");
        info!("╚══════════════════════════════════════════════════════════════╝");

        // Query all enriched nodes with custom_enrichment_data
        let query = r#"MATCH (n)
            WHERE (n.enriched = true OR n.custom_enriched = true)
            AND n.custom_enrichment_data IS NOT NULL
            RETURN n.qualified_name, n.custom_enrichment_data"#;

        let result = self.falkordb_client
            .query_with_stats(&graph_name, query)
            .map_err(|e| AppError::InternalError(format!("Failed to get enriched nodes: {}", e)))?;

        let mut total_chunks_created = 0usize;
        let mut nodes_processed = 0usize;
        let now = Utc::now().timestamp();

        // Collect all chunks to create in batch
        let mut batch_creates: Vec<(String, Vec<(String, String, i32, String)>)> = Vec::new();

        for row in result.data.iter().skip(1) { // Skip header
            if row.len() >= 2 {
                let qualified_name = &row[0];
                let enrichment_data_str = &row[1];

                // Parse the enrichment JSON
                match serde_json::from_str::<serde_json::Value>(enrichment_data_str) {
                    Ok(enrichment_data) => {
                        // Extract sections from enrichment data
                        let sections = extract_summary_sections_from_json(&enrichment_data);

                        if !sections.is_empty() {
                            let mut chunk_data: Vec<(String, String, i32, String)> = Vec::new();

                            for section in &sections {
                                let chunk_qn = format!(
                                    "{}#chunk_{}_{}",
                                    qualified_name,
                                    section.section_type.as_str(),
                                    section.chunk_index
                                );
                                chunk_data.push((
                                    chunk_qn,
                                    section.section_type.as_str().to_string(),
                                    section.chunk_index,
                                    section.content.clone(),
                                ));
                            }

                            batch_creates.push((qualified_name.clone(), chunk_data));
                        }
                    }
                    Err(e) => {
                        log_warn(project_id, component, &format!(
                            "Failed to parse enrichment data for {}: {}",
                            qualified_name, e
                        ));
                    }
                }
            }
        }

        // Delete existing chunks first (to avoid duplicates)
        if !batch_creates.is_empty() {
            let parent_qns: Vec<&str> = batch_creates.iter().map(|(qn, _)| qn.as_str()).collect();

            // Delete in batches
            for parent_batch in parent_qns.chunks(100) {
                let delete_conditions: Vec<String> = parent_batch.iter()
                    .map(|qn| format!("'{}'", escape_cypher_string(qn)))
                    .collect();

                let delete_query = format!(
                    r#"MATCH (c:SummaryChunk)
                    WHERE c.parent_qualified_name IN [{}]
                    DETACH DELETE c"#,
                    delete_conditions.join(", ")
                );

                let _ = self.falkordb_client.query(&graph_name, &delete_query);
            }
            log_info(project_id, component, &format!("Deleted existing chunks for {} nodes", batch_creates.len()));
        }

        // Process in batches of 50 nodes to avoid huge queries
        const BATCH_SIZE: usize = 50;

        for batch in batch_creates.chunks(BATCH_SIZE) {
            // Build batch Cypher query with UNWIND for efficiency
            let mut unwind_data: Vec<String> = Vec::new();

            for (parent_qn, chunks) in batch {
                for (chunk_qn, chunk_type, chunk_index, content) in chunks {
                    // Escape content for Cypher
                    let escaped_content = escape_cypher_string(content);
                    let escaped_parent_qn = escape_cypher_string(parent_qn);
                    let escaped_chunk_qn = escape_cypher_string(chunk_qn);

                    unwind_data.push(format!(
                        "{{parent_qn: '{}', chunk_qn: '{}', chunk_type: '{}', chunk_index: {}, content: '{}'}}",
                        escaped_parent_qn, escaped_chunk_qn, chunk_type, chunk_index, escaped_content
                    ));
                }
            }

            if unwind_data.is_empty() {
                continue;
            }

            // Single batch query to create all chunks
            let batch_query = format!(
                r#"UNWIND [{}] AS chunk_data
                MATCH (parent {{qualified_name: chunk_data.parent_qn}})
                CREATE (c:SummaryChunk {{
                    qualified_name: chunk_data.chunk_qn,
                    parent_qualified_name: chunk_data.parent_qn,
                    chunk_index: chunk_data.chunk_index,
                    chunk_type: chunk_data.chunk_type,
                    content: chunk_data.content,
                    sub_index: 0,
                    is_sub_chunk: false,
                    total_sub_chunks: 1,
                    has_overlap: false,
                    indexed_at: {}
                }})
                CREATE (parent)-[:HAS_SUMMARY_CHUNK]->(c)
                RETURN count(c)"#,
                unwind_data.join(", "),
                now
            );

            match self.falkordb_client.query(&graph_name, &batch_query) {
                Ok(_) => {
                    let batch_chunks: usize = batch.iter().map(|(_, chunks)| chunks.len()).sum();
                    total_chunks_created += batch_chunks;
                    nodes_processed += batch.len();

                    log_info(project_id, component, &format!(
                        "Batch created {} chunks for {} nodes",
                        batch_chunks, batch.len()
                    ));
                    debug!("  ✓ Batch created {} chunks for {} nodes", batch_chunks, batch.len());
                }
                Err(e) => {
                    log_warn(project_id, component, &format!(
                        "Failed to batch create chunks: {}",
                        e
                    ));
                    warn!("  ✗ Failed to batch create chunks: {}", e);
                }
            }
        }

        log_info(project_id, component, &format!(
            "Chunk creation complete: {} chunks from {} nodes",
            total_chunks_created, nodes_processed
        ));
        info!("✓ Created {} chunks from {} enriched nodes", total_chunks_created, nodes_processed);

        Ok(total_chunks_created)
    }

    /// Embed all SummaryChunks without embeddings
    ///
    /// # Arguments
    /// * `project_id` - Project ID
    /// * `force` - If true, re-embed all chunks regardless of existing embeddings
    pub async fn embed_chunks(&self, project_id: &str, force: bool) -> Result<usize, AppError> {
        let component = "CHUNK_EMBEDDING";
        let total_start = Instant::now();
        let graph_name = get_graph_name(project_id);

        // Log to both console and file
        log_separator(project_id, "CHUNK EMBEDDING PROCESS");
        log_info(project_id, component, &format!("Project ID: {}", project_id));
        log_info(project_id, component, &format!("Graph Name: {}", graph_name));
        log_info(project_id, component, &format!("Batch Size: {}", EMBEDDING_BATCH_SIZE));
        log_info(project_id, component, &format!("Force Re-embed: {}", force));

        info!("╔══════════════════════════════════════════════════════════════╗");
        info!("║           STARTING CHUNK EMBEDDING PROCESS                   ║");
        info!("╠══════════════════════════════════════════════════════════════╣");
        info!("║ Project ID: {}", project_id);
        info!("║ Graph Name: {}", graph_name);
        info!("║ Batch Size: {}", EMBEDDING_BATCH_SIZE);
        info!("║ Force Re-embed: {}", force);
        info!("╚══════════════════════════════════════════════════════════════╝");

        // Step 1: Query chunks (all if force, or without embeddings)
        let query_start = Instant::now();
        let query_desc = if force { "Query ALL chunks (force re-embed)" } else { "Query chunks without embeddings" };
        log_step_start(project_id, component, query_desc);
        info!("[STEP 1/4] {}...", query_desc);

        let chunks = self.get_chunks_for_embedding(&graph_name, force).await?;

        log_info(project_id, component, &format!("Query completed in {:?}", query_start.elapsed()));
        log_info(project_id, component, &format!("Found {} chunks to embed", chunks.len()));
        info!("  ✓ Query completed in {:?}", query_start.elapsed());
        info!("  ✓ Found {} chunks to embed", chunks.len());

        if chunks.is_empty() {
            let msg = if force {
                "No chunks exist in this project"
            } else {
                "No chunks need embedding - all already embedded or none exist"
            };
            log_info(project_id, component, msg);
            log_step_end(project_id, component, query_desc, true);
            info!("  ℹ {}", msg);
            info!("══════════════════════════════════════════════════════════════");
            return Ok(0);
        }
        log_step_end(project_id, component, query_desc, true);

        // Step 2: Analyze data
        log_step_start(project_id, component, "Analyze chunk data");
        info!("[STEP 2/4] Analyzing chunk data...");
        let mut total_chars = 0usize;
        let mut total_content_chars = 0usize;
        let mut chunk_type_counts: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
        let mut min_content_len = usize::MAX;
        let mut max_content_len = 0usize;

        for c in &chunks {
            total_content_chars += c.content.len();
            min_content_len = min_content_len.min(c.content.len());
            max_content_len = max_content_len.max(c.content.len());
            *chunk_type_counts.entry(c.chunk_type.clone()).or_insert(0) += 1;
        }

        log_info(project_id, component, "Chunk type distribution:");
        info!("  ✓ Chunk type distribution:");
        for (chunk_type, count) in &chunk_type_counts {
            log_info(project_id, component, &format!("  - {}: {} chunks", chunk_type, count));
            info!("      - {}: {} chunks", chunk_type, count);
        }
        log_info(project_id, component, &format!("Content length: Min={} Max={} Total={} chars",
            min_content_len, max_content_len, total_content_chars));
        info!("  ✓ Content length stats:");
        info!("      - Min: {} chars (~{} tokens)", min_content_len, min_content_len as f32 / CHARS_PER_TOKEN_ESTIMATE);
        info!("      - Max: {} chars (~{} tokens)", max_content_len, max_content_len as f32 / CHARS_PER_TOKEN_ESTIMATE);
        info!("      - Total: {} chars (~{} tokens)", total_content_chars, total_content_chars as f32 / CHARS_PER_TOKEN_ESTIMATE);
        log_step_end(project_id, component, "Analyze chunk data", true);

        // Step 3: Process batches
        let total_batches = (chunks.len() + EMBEDDING_BATCH_SIZE - 1) / EMBEDDING_BATCH_SIZE;
        log_step_start(project_id, component, &format!("Process {} batches", total_batches));
        info!("[STEP 3/4] Processing {} batches...", total_batches);

        let mut embedded_count = 0;
        let mut failed_count = 0;
        let mut api_errors: Vec<String> = Vec::new();
        let mut db_errors: Vec<String> = Vec::new();

        for (batch_idx, batch) in chunks.chunks(EMBEDDING_BATCH_SIZE).enumerate() {
            let batch_start = Instant::now();
            let batch_num = batch_idx + 1;

            log_info(project_id, component, &format!("Batch {}/{} ({} chunks)", batch_num, total_batches, batch.len()));
            info!("  ┌─ Batch {}/{} ({} chunks)", batch_num, total_batches, batch.len());

            // Build embedding texts and log details
            let text_build_start = Instant::now();
            let mut texts: Vec<String> = Vec::with_capacity(batch.len());

            for (idx, c) in batch.iter().enumerate() {
                let keywords = parse_keywords(&c.parent_keywords);
                let embedding_text = build_chunk_embedding_text(
                    &c.chunk_type,
                    &c.content,
                    &keywords,
                    true, // include header
                );

                // Log each chunk's embedding text (truncated for readability)
                let preview_len = 200.min(embedding_text.len());
                let preview = &embedding_text[..preview_len].replace('\n', "\\n");
                log_data(project_id, component,
                    &format!("Chunk[{}] {}", idx, c.qualified_name),
                    &format!("type={}, content_len={}, embedding_text_len={}, preview={}...",
                        c.chunk_type,
                        c.content.len(),
                        embedding_text.len(),
                        preview
                    )
                );

                texts.push(embedding_text);
            }

            let batch_chars: usize = texts.iter().map(|t| t.len()).sum();
            let estimated_tokens = batch_chars as f32 / CHARS_PER_TOKEN_ESTIMATE;

            log_info(project_id, component, &format!("Text preparation: {:?}, {} chars (~{:.0} tokens)",
                text_build_start.elapsed(), batch_chars, estimated_tokens));
            info!("  │  Text preparation: {:?}", text_build_start.elapsed());
            info!("  │  Batch size: {} chars (~{:.0} tokens)", batch_chars, estimated_tokens);
            total_chars += batch_chars;

            // Generate embeddings via Voyage API
            let api_start = Instant::now();
            match self.voyage_client.embed_batch(&texts, EmbeddingInputType::Document).await {
                Ok(embeddings) => {
                    let api_duration = api_start.elapsed();
                    log_info(project_id, component, &format!("Voyage API success: {:?}, {} embeddings (dim={})",
                        api_duration, embeddings.len(), embeddings.first().map(|e| e.len()).unwrap_or(0)));
                    info!("  │  ✓ Voyage API: {:?} ({:.2} ms/item)",
                        api_duration,
                        api_duration.as_millis() as f32 / batch.len() as f32
                    );
                    info!("  │  ✓ Received {} embeddings (dimension: {})",
                        embeddings.len(),
                        embeddings.first().map(|e| e.len()).unwrap_or(0)
                    );

                    // Update chunks with embeddings
                    let db_start = Instant::now();
                    let mut batch_success = 0;
                    let mut batch_failed = 0;

                    for (chunk, embedding) in batch.iter().zip(embeddings.iter()) {
                        match self.update_chunk_embedding(
                            &graph_name,
                            &chunk.qualified_name,
                            embedding,
                        ).await {
                            Ok(_) => {
                                batch_success += 1;
                                log_debug(project_id, component, &format!("Embedded: {} ({})", chunk.qualified_name, chunk.chunk_type));
                                debug!("    ✓ Embedded: {} ({})", chunk.qualified_name, chunk.chunk_type);
                            }
                            Err(e) => {
                                batch_failed += 1;
                                let err_msg = format!("{}: {}", chunk.qualified_name, e);
                                log_error(project_id, component, &format!("DB update failed: {}", err_msg));
                                warn!("    ✗ Failed: {}", err_msg);
                                db_errors.push(err_msg);
                            }
                        }
                    }

                    embedded_count += batch_success;
                    failed_count += batch_failed;

                    log_info(project_id, component, &format!("DB updates: {:?}, {} success, {} failed",
                        db_start.elapsed(), batch_success, batch_failed));
                    info!("  │  ✓ DB updates: {:?} ({} success, {} failed)",
                        db_start.elapsed(), batch_success, batch_failed);
                }
                Err(e) => {
                    let api_duration = api_start.elapsed();
                    let err_msg = format!("Batch {}: {:?}", batch_num, e);
                    log_error(project_id, component, &format!("Voyage API FAILED after {:?}: {:?}", api_duration, e));
                    error!("  │  ✗ Voyage API FAILED after {:?}: {:?}", api_duration, e);
                    api_errors.push(err_msg);
                    failed_count += batch.len();
                }
            }

            let batch_duration = batch_start.elapsed();
            let progress = (batch_num as f32 / total_batches as f32) * 100.0;
            log_info(project_id, component, &format!("Batch {} complete: {:?}, Progress: {:.1}% ({}/{})",
                batch_num, batch_duration, progress, embedded_count, chunks.len()));
            info!("  └─ Batch complete: {:?} | Progress: {:.1}% ({}/{})",
                batch_duration, progress, embedded_count, chunks.len());
        }
        log_step_end(project_id, component, &format!("Process {} batches", total_batches), failed_count == 0);

        // Step 4: Summary
        let total_duration = total_start.elapsed();
        log_step_start(project_id, component, "Generate summary");

        let summary = format!(
            "Duration: {:?}, Processed: {}, Embedded: {}, Failed: {}, Success Rate: {:.1}%, Throughput: {:.2} chunks/sec",
            total_duration,
            chunks.len(),
            embedded_count,
            failed_count,
            (embedded_count as f32 / chunks.len() as f32) * 100.0,
            chunks.len() as f32 / total_duration.as_secs_f32()
        );
        log_info(project_id, component, &summary);

        info!("[STEP 4/4] Chunk embedding process complete!");
        info!("╔══════════════════════════════════════════════════════════════╗");
        info!("║                 CHUNK EMBEDDING SUMMARY                       ║");
        info!("╠══════════════════════════════════════════════════════════════╣");
        info!("║ Total Duration: {:?}", total_duration);
        info!("║ Chunks Processed: {}", chunks.len());
        info!("║ Successfully Embedded: {}", embedded_count);
        info!("║ Failed: {}", failed_count);
        info!("║ Success Rate: {:.1}%", (embedded_count as f32 / chunks.len() as f32) * 100.0);
        info!("╠══════════════════════════════════════════════════════════════╣");
        info!("║ Performance Metrics:");
        info!("║   - Total characters: {}", total_chars);
        info!("║   - Estimated tokens: ~{:.0}", total_chars as f32 / CHARS_PER_TOKEN_ESTIMATE);
        info!("║   - Avg time per chunk: {:.2}ms", total_duration.as_millis() as f32 / chunks.len() as f32);
        info!("║   - Throughput: {:.2} chunks/sec", chunks.len() as f32 / total_duration.as_secs_f32());

        if !api_errors.is_empty() {
            log_error(project_id, component, &format!("API Errors ({}): {:?}", api_errors.len(), api_errors));
            info!("╠══════════════════════════════════════════════════════════════╣");
            info!("║ API Errors ({}):", api_errors.len());
            for err in &api_errors {
                error!("║   - {}", err);
            }
        }

        if !db_errors.is_empty() {
            log_error(project_id, component, &format!("Database Errors ({}): {:?}", db_errors.len(), &db_errors[..10.min(db_errors.len())]));
            info!("╠══════════════════════════════════════════════════════════════╣");
            info!("║ Database Errors ({}):", db_errors.len());
            for err in db_errors.iter().take(10) {
                error!("║   - {}", err);
            }
            if db_errors.len() > 10 {
                error!("║   ... and {} more", db_errors.len() - 10);
            }
        }

        info!("╚══════════════════════════════════════════════════════════════╝");
        log_step_end(project_id, component, "Generate summary", true);

        Ok(embedded_count)
    }

    /// Embed all parent nodes without summary embeddings
    ///
    /// # Arguments
    /// * `project_id` - Project ID
    /// * `force` - If true, re-embed all parents regardless of existing embeddings
    pub async fn embed_parents(&self, project_id: &str, force: bool) -> Result<usize, AppError> {
        let component = "PARENT_EMBEDDING";
        let total_start = Instant::now();
        let graph_name = get_graph_name(project_id);

        // Log to both console and file
        log_separator(project_id, "PARENT EMBEDDING PROCESS");
        log_info(project_id, component, &format!("Project ID: {}", project_id));
        log_info(project_id, component, &format!("Graph Name: {}", graph_name));
        log_info(project_id, component, &format!("Batch Size: {}", EMBEDDING_BATCH_SIZE));
        log_info(project_id, component, &format!("Force Re-embed: {}", force));

        info!("╔══════════════════════════════════════════════════════════════╗");
        info!("║           STARTING PARENT EMBEDDING PROCESS                  ║");
        info!("╠══════════════════════════════════════════════════════════════╣");
        info!("║ Project ID: {}", project_id);
        info!("║ Graph Name: {}", graph_name);
        info!("║ Batch Size: {}", EMBEDDING_BATCH_SIZE);
        info!("║ Force Re-embed: {}", force);
        info!("╚══════════════════════════════════════════════════════════════╝");

        // Step 1: Query parents (all if force, or without embeddings)
        let query_start = Instant::now();
        let query_desc = if force { "Query ALL parents (force re-embed)" } else { "Query parents without embeddings" };
        log_step_start(project_id, component, query_desc);
        info!("[STEP 1/4] {}...", query_desc);

        let parents = self.get_parents_for_embedding(&graph_name, force).await?;

        log_info(project_id, component, &format!("Query completed in {:?}", query_start.elapsed()));
        log_info(project_id, component, &format!("Found {} parents to embed", parents.len()));
        info!("  ✓ Query completed in {:?}", query_start.elapsed());
        info!("  ✓ Found {} parents to embed", parents.len());

        if parents.is_empty() {
            let msg = if force {
                "No enriched parents exist in this project"
            } else {
                "No parents need embedding - all already embedded or none exist"
            };
            log_info(project_id, component, msg);
            log_step_end(project_id, component, query_desc, true);
            info!("  ℹ {}", msg);
            info!("══════════════════════════════════════════════════════════════");
            return Ok(0);
        }
        log_step_end(project_id, component, query_desc, true);

        // Step 2: Analyze data
        log_step_start(project_id, component, "Analyze parent data");
        info!("[STEP 2/4] Analyzing parent data...");
        let mut total_chars = 0usize;
        let mut total_description_chars = 0usize;
        let mut node_type_counts: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
        let mut min_description_len = usize::MAX;
        let mut max_description_len = 0usize;

        for p in &parents {
            total_description_chars += p.description.len();
            min_description_len = min_description_len.min(p.description.len());
            max_description_len = max_description_len.max(p.description.len());
            *node_type_counts.entry(p.node_type.clone()).or_insert(0) += 1;
        }

        log_info(project_id, component, "Node type distribution:");
        info!("  ✓ Node type distribution:");
        for (node_type, count) in &node_type_counts {
            log_info(project_id, component, &format!("  - {}: {} nodes", node_type, count));
            info!("      - {}: {} nodes", node_type, count);
        }
        log_info(project_id, component, &format!("Description length: Min={} Max={} Total={} chars",
            min_description_len, max_description_len, total_description_chars));
        info!("  ✓ Description length stats:");
        info!("      - Min: {} chars (~{} tokens)", min_description_len, min_description_len as f32 / CHARS_PER_TOKEN_ESTIMATE);
        info!("      - Max: {} chars (~{} tokens)", max_description_len, max_description_len as f32 / CHARS_PER_TOKEN_ESTIMATE);
        info!("      - Total: {} chars (~{} tokens)", total_description_chars, total_description_chars as f32 / CHARS_PER_TOKEN_ESTIMATE);
        log_step_end(project_id, component, "Analyze parent data", true);

        // Step 3: Process batches
        let total_batches = (parents.len() + EMBEDDING_BATCH_SIZE - 1) / EMBEDDING_BATCH_SIZE;
        log_step_start(project_id, component, &format!("Process {} batches", total_batches));
        info!("[STEP 3/4] Processing {} batches...", total_batches);

        let mut embedded_count = 0;
        let mut failed_count = 0;
        let mut api_errors: Vec<String> = Vec::new();
        let mut db_errors: Vec<String> = Vec::new();

        for (batch_idx, batch) in parents.chunks(EMBEDDING_BATCH_SIZE).enumerate() {
            let batch_start = Instant::now();
            let batch_num = batch_idx + 1;

            log_info(project_id, component, &format!("Batch {}/{} ({} nodes)", batch_num, total_batches, batch.len()));
            info!("  ┌─ Batch {}/{} ({} nodes)", batch_num, total_batches, batch.len());

            // Build embedding texts and log details
            let text_build_start = Instant::now();
            let mut texts: Vec<String> = Vec::with_capacity(batch.len());

            for (idx, p) in batch.iter().enumerate() {
                let keywords = parse_keywords(&p.keywords);
                let embedding_text = build_parent_embedding_text(
                    &p.description,
                    &keywords,
                    &p.business_domain,
                );

                // Log each parent's embedding text (truncated for readability)
                let preview_len = 300.min(embedding_text.len());
                let preview = &embedding_text[..preview_len].replace('\n', "\\n");
                log_data(project_id, component,
                    &format!("Parent[{}] {}", idx, p.qualified_name),
                    &format!("type={}, description_len={}, keywords={}, domain={}, embedding_text_len={}, preview={}...",
                        p.node_type,
                        p.description.len(),
                        keywords.len(),
                        p.business_domain,
                        embedding_text.len(),
                        preview
                    )
                );

                texts.push(embedding_text);
            }

            let batch_chars: usize = texts.iter().map(|t| t.len()).sum();
            let estimated_tokens = batch_chars as f32 / CHARS_PER_TOKEN_ESTIMATE;

            log_info(project_id, component, &format!("Text preparation: {:?}, {} chars (~{:.0} tokens)",
                text_build_start.elapsed(), batch_chars, estimated_tokens));
            info!("  │  Text preparation: {:?}", text_build_start.elapsed());
            info!("  │  Batch size: {} chars (~{:.0} tokens)", batch_chars, estimated_tokens);
            total_chars += batch_chars;

            // Generate embeddings via Voyage API
            let api_start = Instant::now();
            match self.voyage_client.embed_batch(&texts, EmbeddingInputType::Document).await {
                Ok(embeddings) => {
                    let api_duration = api_start.elapsed();
                    log_info(project_id, component, &format!("Voyage API success: {:?}, {} embeddings (dim={})",
                        api_duration, embeddings.len(), embeddings.first().map(|e| e.len()).unwrap_or(0)));
                    info!("  │  ✓ Voyage API: {:?} ({:.2} ms/item)",
                        api_duration,
                        api_duration.as_millis() as f32 / batch.len() as f32
                    );
                    info!("  │  ✓ Received {} embeddings (dimension: {})",
                        embeddings.len(),
                        embeddings.first().map(|e| e.len()).unwrap_or(0)
                    );

                    // Update parents with embeddings
                    let db_start = Instant::now();
                    let mut batch_success = 0;
                    let mut batch_failed = 0;

                    for (parent, embedding) in batch.iter().zip(embeddings.iter()) {
                        match self.update_parent_embedding(
                            &graph_name,
                            &parent.qualified_name,
                            embedding,
                        ).await {
                            Ok(_) => {
                                batch_success += 1;
                                log_debug(project_id, component, &format!("Embedded: {} ({})", parent.qualified_name, parent.node_type));
                                debug!("    ✓ Embedded: {} ({})", parent.qualified_name, parent.node_type);
                            }
                            Err(e) => {
                                batch_failed += 1;
                                let err_msg = format!("{}: {}", parent.qualified_name, e);
                                log_error(project_id, component, &format!("DB update failed: {}", err_msg));
                                warn!("    ✗ Failed: {}", err_msg);
                                db_errors.push(err_msg);
                            }
                        }
                    }

                    embedded_count += batch_success;
                    failed_count += batch_failed;

                    log_info(project_id, component, &format!("DB updates: {:?}, {} success, {} failed",
                        db_start.elapsed(), batch_success, batch_failed));
                    info!("  │  ✓ DB updates: {:?} ({} success, {} failed)",
                        db_start.elapsed(), batch_success, batch_failed);
                }
                Err(e) => {
                    let api_duration = api_start.elapsed();
                    let err_msg = format!("Batch {}: {:?}", batch_num, e);
                    log_error(project_id, component, &format!("Voyage API FAILED after {:?}: {:?}", api_duration, e));
                    error!("  │  ✗ Voyage API FAILED after {:?}: {:?}", api_duration, e);
                    api_errors.push(err_msg);
                    failed_count += batch.len();
                }
            }

            let batch_duration = batch_start.elapsed();
            let progress = (batch_num as f32 / total_batches as f32) * 100.0;
            log_info(project_id, component, &format!("Batch {} complete: {:?}, Progress: {:.1}% ({}/{})",
                batch_num, batch_duration, progress, embedded_count, parents.len()));
            info!("  └─ Batch complete: {:?} | Progress: {:.1}% ({}/{})",
                batch_duration, progress, embedded_count, parents.len());
        }
        log_step_end(project_id, component, &format!("Process {} batches", total_batches), failed_count == 0);

        // Step 4: Summary
        let total_duration = total_start.elapsed();
        log_step_start(project_id, component, "Generate summary");

        let summary = format!(
            "Duration: {:?}, Processed: {}, Embedded: {}, Failed: {}, Success Rate: {:.1}%, Throughput: {:.2} parents/sec",
            total_duration,
            parents.len(),
            embedded_count,
            failed_count,
            (embedded_count as f32 / parents.len() as f32) * 100.0,
            parents.len() as f32 / total_duration.as_secs_f32()
        );
        log_info(project_id, component, &summary);

        info!("[STEP 4/4] Embedding process complete!");
        info!("╔══════════════════════════════════════════════════════════════╗");
        info!("║                    EMBEDDING SUMMARY                          ║");
        info!("╠══════════════════════════════════════════════════════════════╣");
        info!("║ Total Duration: {:?}", total_duration);
        info!("║ Parents Processed: {}", parents.len());
        info!("║ Successfully Embedded: {}", embedded_count);
        info!("║ Failed: {}", failed_count);
        info!("║ Success Rate: {:.1}%", (embedded_count as f32 / parents.len() as f32) * 100.0);
        info!("╠══════════════════════════════════════════════════════════════╣");
        info!("║ Performance Metrics:");
        info!("║   - Total characters: {}", total_chars);
        info!("║   - Estimated tokens: ~{:.0}", total_chars as f32 / CHARS_PER_TOKEN_ESTIMATE);
        info!("║   - Avg time per parent: {:.2}ms", total_duration.as_millis() as f32 / parents.len() as f32);
        info!("║   - Throughput: {:.2} parents/sec", parents.len() as f32 / total_duration.as_secs_f32());

        if !api_errors.is_empty() {
            log_error(project_id, component, &format!("API Errors ({}): {:?}", api_errors.len(), api_errors));
            info!("╠══════════════════════════════════════════════════════════════╣");
            info!("║ API Errors ({}):", api_errors.len());
            for err in &api_errors {
                error!("║   - {}", err);
            }
        }

        if !db_errors.is_empty() {
            log_error(project_id, component, &format!("Database Errors ({}): {:?}", db_errors.len(), &db_errors[..10.min(db_errors.len())]));
            info!("╠══════════════════════════════════════════════════════════════╣");
            info!("║ Database Errors ({}):", db_errors.len());
            for err in db_errors.iter().take(10) {
                error!("║   - {}", err);
            }
            if db_errors.len() > 10 {
                error!("║   ... and {} more", db_errors.len() - 10);
            }
        }

        info!("╚══════════════════════════════════════════════════════════════╝");
        log_step_end(project_id, component, "Generate summary", true);

        Ok(embedded_count)
    }

    /// Run full embedding process (chunks + parents)
    ///
    /// # Arguments
    /// * `project_id` - Project ID
    /// * `force` - If true, re-embed all entities regardless of existing embeddings
    pub async fn run_full_embedding(&self, project_id: &str, force: bool) -> Result<EmbeddingResult, AppError> {
        let component = "FULL_EMBEDDING";
        let total_start = Instant::now();

        // Log to file
        log_separator(project_id, "FULL EMBEDDING PROCESS");
        log_info(project_id, component, &format!("Starting full embedding for project: {}", project_id));
        log_info(project_id, component, &format!("Force Re-embed: {}", force));

        info!("████████████████████████████████████████████████████████████████");
        info!("█                                                              █");
        info!("█         FULL EMBEDDING PROCESS - PROJECT: {}         █", &project_id[..8.min(project_id.len())]);
        if force {
            info!("█              🔄 FORCE RE-EMBED MODE ENABLED                  █");
        }
        info!("█                                                              █");
        info!("████████████████████████████████████████████████████████████████");
        info!("");

        // Get initial stats
        let mut initial_stats = self.get_stats(project_id).await?;
        log_info(project_id, component, &format!("Initial stats - Chunks: {} (pending: {}), Parents: {} (pending: {})",
            initial_stats.total_chunks, initial_stats.pending_chunks,
            initial_stats.total_parents, initial_stats.pending_parents));
        info!("📊 Initial Statistics:");
        info!("   - Total chunks: {} (pending: {})", initial_stats.total_chunks, initial_stats.pending_chunks);
        info!("   - Total parents: {} (pending: {})", initial_stats.total_parents, initial_stats.pending_parents);
        if force {
            info!("   ⚠️  Force mode: Will re-embed ALL entities");
        }
        info!("");

        // Phase 0: Create chunks from enrichment data if missing or if force mode
        // This handles:
        // 1. Enrichment was run before chunk creation was implemented (total_chunks == 0)
        // 2. Partial chunk creation (total_chunks < expected)
        // 3. Force re-creation of all chunks (force == true)
        //
        // Expected chunks = total_parents * ~8 (avg sections per enrichment)
        // We use a simple heuristic: if chunks < parents * 2, something is missing
        let chunks_seem_incomplete = initial_stats.total_chunks < initial_stats.total_parents * 2;
        let should_create_chunks = initial_stats.total_parents > 0
            && (initial_stats.total_chunks == 0 || force || chunks_seem_incomplete);

        if should_create_chunks {
            log_step_start(project_id, component, "Phase 0: Create Chunks from Enrichment Data");
            info!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
            info!("🔸 PHASE 0: Creating Chunks from Existing Enrichment Data");
            if force {
                info!("   🔄 Force mode: Recreating all chunks");
            } else if initial_stats.total_chunks == 0 {
                info!("   ℹ️  No chunks found but {} enriched parents exist", initial_stats.total_parents);
            } else {
                info!("   ⚠️  Chunks seem incomplete: {} chunks for {} parents",
                    initial_stats.total_chunks, initial_stats.total_parents);
            }
            info!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");

            let chunks_created = self.create_chunks_from_enrichment(project_id).await?;

            log_info(project_id, component, &format!("Phase 0 complete: {} chunks created", chunks_created));
            log_step_end(project_id, component, "Phase 0: Create Chunks from Enrichment Data", true);
            info!("🔸 Phase 0 complete: {} chunks created", chunks_created);
            info!("");

            // Refresh stats after creating chunks
            initial_stats = self.get_stats(project_id).await?;
            info!("📊 Updated Statistics after chunk creation:");
            info!("   - Total chunks: {} (pending: {})", initial_stats.total_chunks, initial_stats.pending_chunks);
            info!("");
        }

        // Phase 1: Embed chunks
        log_step_start(project_id, component, "Phase 1: Embed SummaryChunks");
        info!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
        info!("🔹 PHASE 1: Embedding SummaryChunks{}", if force { " (FORCE)" } else { "" });
        info!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
        let chunks_start = Instant::now();
        let chunks_embedded = self.embed_chunks(project_id, force).await?;
        let chunks_duration = chunks_start.elapsed();
        log_info(project_id, component, &format!("Phase 1 complete: {} chunks embedded in {:?}", chunks_embedded, chunks_duration));
        log_step_end(project_id, component, "Phase 1: Embed SummaryChunks", true);
        info!("🔹 Phase 1 complete: {} chunks embedded in {:?}", chunks_embedded, chunks_duration);
        info!("");

        // Phase 2: Embed parents
        log_step_start(project_id, component, "Phase 2: Embed Parent Nodes");
        info!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
        info!("🔹 PHASE 2: Embedding Parent Nodes{}", if force { " (FORCE)" } else { "" });
        info!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
        let parents_start = Instant::now();
        let parents_embedded = self.embed_parents(project_id, force).await?;
        let parents_duration = parents_start.elapsed();
        log_info(project_id, component, &format!("Phase 2 complete: {} parents embedded in {:?}", parents_embedded, parents_duration));
        log_step_end(project_id, component, "Phase 2: Embed Parent Nodes", true);
        info!("🔹 Phase 2 complete: {} parents embedded in {:?}", parents_embedded, parents_duration);
        info!("");

        // Get final stats
        let final_stats = self.get_stats(project_id).await?;

        // Final summary
        let total_duration = total_start.elapsed();

        let final_summary = format!(
            "COMPLETE - Duration: {:?}, Chunks: {}, Parents: {}, Total: {}, Failures: {}",
            total_duration,
            chunks_embedded,
            parents_embedded,
            chunks_embedded + parents_embedded,
            (initial_stats.pending_chunks.saturating_sub(chunks_embedded))
                + (initial_stats.pending_parents.saturating_sub(parents_embedded))
        );
        log_info(project_id, component, &final_summary);
        log_info(project_id, component, &format!("Final stats - Chunks: {}/{} ({:.1}%), Parents: {}/{} ({:.1}%)",
            final_stats.embedded_chunks, final_stats.total_chunks,
            if final_stats.total_chunks > 0 { (final_stats.embedded_chunks as f32 / final_stats.total_chunks as f32) * 100.0 } else { 0.0 },
            final_stats.embedded_parents, final_stats.total_parents,
            if final_stats.total_parents > 0 { (final_stats.embedded_parents as f32 / final_stats.total_parents as f32) * 100.0 } else { 0.0 }
        ));

        info!("████████████████████████████████████████████████████████████████");
        info!("█              FULL EMBEDDING PROCESS COMPLETE                  █");
        info!("████████████████████████████████████████████████████████████████");
        info!("");
        info!("📈 Results Summary:");
        info!("   ┌──────────────────────────────────────────────────────────┐");
        info!("   │ Chunks Embedded:  {:>6}                                  │", chunks_embedded);
        info!("   │ Parents Embedded: {:>6}                                  │", parents_embedded);
        info!("   │ Total Embedded:   {:>6}                                  │", chunks_embedded + parents_embedded);
        info!("   └──────────────────────────────────────────────────────────┘");
        info!("");
        info!("⏱️  Timing Breakdown:");
        info!("   - Chunk embedding:  {:?}", chunks_duration);
        info!("   - Parent embedding: {:?}", parents_duration);
        info!("   - Total duration:   {:?}", total_duration);
        info!("");
        info!("📊 Final Statistics:");
        info!("   - Chunks: {}/{} embedded ({:.1}%)",
            final_stats.embedded_chunks,
            final_stats.total_chunks,
            if final_stats.total_chunks > 0 {
                (final_stats.embedded_chunks as f32 / final_stats.total_chunks as f32) * 100.0
            } else { 0.0 }
        );
        info!("   - Parents: {}/{} embedded ({:.1}%)",
            final_stats.embedded_parents,
            final_stats.total_parents,
            if final_stats.total_parents > 0 {
                (final_stats.embedded_parents as f32 / final_stats.total_parents as f32) * 100.0
            } else { 0.0 }
        );

        if final_stats.pending_chunks > 0 || final_stats.pending_parents > 0 {
            log_warn(project_id, component, &format!("Some items not embedded: {} chunks, {} parents pending",
                final_stats.pending_chunks, final_stats.pending_parents));
            warn!("⚠️  Some items were not embedded:");
            if final_stats.pending_chunks > 0 {
                warn!("   - {} chunks still pending", final_stats.pending_chunks);
            }
            if final_stats.pending_parents > 0 {
                warn!("   - {} parents still pending", final_stats.pending_parents);
            }
        }

        info!("████████████████████████████████████████████████████████████████");

        Ok(EmbeddingResult {
            chunks_embedded,
            parents_embedded,
            failures: (initial_stats.pending_chunks.saturating_sub(chunks_embedded))
                    + (initial_stats.pending_parents.saturating_sub(parents_embedded)),
            tokens_used: 0, // TODO: Get from Voyage API response
        })
    }

    /// Get SummaryChunks for embedding
    ///
    /// # Arguments
    /// * `graph_name` - Name of the graph
    /// * `force` - If true, get all chunks; if false, only get chunks without embeddings
    async fn get_chunks_for_embedding(&self, graph_name: &str, force: bool) -> Result<Vec<ChunkInfo>, AppError> {
        // Query chunks and their parent keywords
        // When force=true, get all chunks; when force=false, only get chunks without embeddings
        let where_clause = if force {
            "".to_string()
        } else {
            "WHERE c.embedding IS NULL".to_string()
        };

        let query = format!(
            r#"MATCH (parent)-[:{}]->(c:{})
            {}
            RETURN c.qualified_name, c.chunk_type, c.content, parent.keywords"#,
            RelationshipType::HasSummaryChunk.as_str(),
            NodeType::SummaryChunk.as_str(),
            where_clause
        );

        let result = self.falkordb_client
            .query_with_stats(graph_name, &query)
            .map_err(|e| AppError::InternalError(format!("Failed to get chunks: {}", e)))?;

        let mut chunks = Vec::new();
        for row in result.data.iter().skip(1) { // Skip header
            if row.len() >= 4 {
                chunks.push(ChunkInfo {
                    qualified_name: row[0].clone(),
                    chunk_type: row[1].clone(),
                    content: row[2].clone(),
                    parent_keywords: row[3].clone(),
                });
            }
        }

        Ok(chunks)
    }

    /// Get parent nodes for embedding
    ///
    /// # Arguments
    /// * `graph_name` - Name of the graph
    /// * `force` - If true, get all parents; if false, only get parents without embeddings
    ///
    /// # Description Priority
    /// Uses COALESCE to prefer `description` (synthesized, optimized for search)
    /// over `summary` (raw enrichment output) as fallback.
    async fn get_parents_for_embedding(&self, graph_name: &str, force: bool) -> Result<Vec<ParentInfo>, AppError> {
        // Query all enriched parents with description OR summary
        // Priority: description (synthesized by DescriptionSynthesisService) > summary (raw)
        // When force=true, get all parents; when force=false, only get parents without embeddings
        let embedding_filter = if force {
            ""
        } else {
            "AND n.summary_embedding IS NULL"
        };

        // Use COALESCE to prefer description over summary
        let query = format!(
            r#"MATCH (n)
            WHERE (n.enriched = true OR n.custom_enriched = true)
            AND (n.description IS NOT NULL OR n.summary IS NOT NULL)
            {}
            RETURN n.qualified_name,
                   labels(n)[0] as node_type,
                   COALESCE(n.description, n.summary) as description,
                   n.keywords,
                   n.business_domain"#,
            embedding_filter
        );

        let result = self.falkordb_client
            .query_with_stats(graph_name, &query)
            .map_err(|e| AppError::InternalError(format!("Failed to get parents: {}", e)))?;

        let mut parents = Vec::new();
        for row in result.data.iter().skip(1) { // Skip header
            if row.len() >= 5 {
                parents.push(ParentInfo {
                    qualified_name: row[0].clone(),
                    node_type: row[1].clone(),
                    description: row[2].clone(),
                    keywords: row.get(3).cloned().unwrap_or_default(),
                    business_domain: row.get(4).cloned().unwrap_or_default(),
                });
            }
        }

        Ok(parents)
    }

    /// Update a chunk with its embedding
    async fn update_chunk_embedding(
        &self,
        graph_name: &str,
        qualified_name: &str,
        embedding: &[f32],
    ) -> Result<(), AppError> {
        let now = Utc::now().timestamp();
        let embedding_json = serde_json::to_string(embedding)
            .map_err(|e| AppError::InternalError(format!("Failed to serialize embedding: {}", e)))?;

        let query = format!(
            r#"MATCH (c:{} {{qualified_name: '{}'}})
            SET c.embedding = {},
                c.embedded_at = {}
            RETURN c"#,
            NodeType::SummaryChunk.as_str(),
            escape_cypher_string(qualified_name),
            embedding_json,
            now
        );

        self.falkordb_client
            .query(graph_name, &query)
            .map_err(|e| AppError::InternalError(format!("Failed to update chunk embedding: {}", e)))?;

        Ok(())
    }

    /// Update a parent node with its summary embedding
    async fn update_parent_embedding(
        &self,
        graph_name: &str,
        qualified_name: &str,
        embedding: &[f32],
    ) -> Result<(), AppError> {
        let now = Utc::now().timestamp();
        let embedding_json = serde_json::to_string(embedding)
            .map_err(|e| AppError::InternalError(format!("Failed to serialize embedding: {}", e)))?;

        let query = format!(
            r#"MATCH (n {{qualified_name: '{}'}})
            SET n.summary_embedding = {},
                n.embedded_at = {}
            RETURN n"#,
            escape_cypher_string(qualified_name),
            embedding_json,
            now
        );

        self.falkordb_client
            .query(graph_name, &query)
            .map_err(|e| AppError::InternalError(format!("Failed to update parent embedding: {}", e)))?;

        Ok(())
    }

    /// Embed a single chunk by qualified name
    pub async fn embed_single_chunk(
        &self,
        project_id: &str,
        qualified_name: &str,
    ) -> Result<(), AppError> {
        let graph_name = get_graph_name(project_id);

        // Get chunk data
        let query = format!(
            r#"MATCH (parent)-[:{}]->(c:{} {{qualified_name: '{}'}})
            RETURN c.chunk_type, c.content, parent.keywords"#,
            RelationshipType::HasSummaryChunk.as_str(),
            NodeType::SummaryChunk.as_str(),
            escape_cypher_string(qualified_name)
        );

        let result = self.falkordb_client
            .query_with_stats(&graph_name, &query)
            .map_err(|e| AppError::InternalError(format!("Failed to get chunk: {}", e)))?;

        let row = result.data.iter().skip(1).next()
            .ok_or_else(|| AppError::NotFound(format!("Chunk {} not found", qualified_name)))?;

        let chunk_type = row.get(0).cloned().unwrap_or_default();
        let content = row.get(1).cloned().unwrap_or_default();
        let parent_keywords = row.get(2).cloned().unwrap_or_default();

        // Build embedding text
        let keywords = parse_keywords(&parent_keywords);
        let text = build_chunk_embedding_text(&chunk_type, &content, &keywords, true);

        // Generate embedding
        let embedding = self.voyage_client
            .embed_text(&text, EmbeddingInputType::Document)
            .await
            .map_err(|e| AppError::InternalError(format!("Failed to generate embedding: {:?}", e)))?;

        // Update chunk
        self.update_chunk_embedding(&graph_name, qualified_name, &embedding).await?;

        debug!("Embedded chunk {}", qualified_name);
        Ok(())
    }

    /// Embed a single parent by qualified name
    ///
    /// Uses synthesized `description` if available, otherwise falls back to `summary`.
    pub async fn embed_single_parent(
        &self,
        project_id: &str,
        qualified_name: &str,
    ) -> Result<(), AppError> {
        let graph_name = get_graph_name(project_id);

        // Get parent data with description priority
        // Priority: description (synthesized, optimized for search) > summary (raw enrichment)
        let query = format!(
            r#"MATCH (n {{qualified_name: '{}'}})
            WHERE (n.enriched = true OR n.custom_enriched = true)
            AND (n.description IS NOT NULL OR n.summary IS NOT NULL)
            RETURN COALESCE(n.description, n.summary) as description, n.keywords, n.business_domain"#,
            escape_cypher_string(qualified_name)
        );

        let result = self.falkordb_client
            .query_with_stats(&graph_name, &query)
            .map_err(|e| AppError::InternalError(format!("Failed to get parent: {}", e)))?;

        let row = result.data.iter().skip(1).next()
            .ok_or_else(|| AppError::NotFound(format!("Parent {} not found or not enriched", qualified_name)))?;

        let description = row.get(0).cloned().unwrap_or_default();
        let keywords_json = row.get(1).cloned().unwrap_or_default();
        let business_domain = row.get(2).cloned().unwrap_or_default();

        // Build embedding text using description (or summary fallback)
        let keywords = parse_keywords(&keywords_json);
        let text = build_parent_embedding_text(&description, &keywords, &business_domain);

        // Generate embedding
        let embedding = self.voyage_client
            .embed_text(&text, EmbeddingInputType::Document)
            .await
            .map_err(|e| AppError::InternalError(format!("Failed to generate embedding: {:?}", e)))?;

        // Update parent
        self.update_parent_embedding(&graph_name, qualified_name, &embedding).await?;

        debug!("Embedded parent {}", qualified_name);
        Ok(())
    }
}

/// Escape special characters for Cypher string
fn escape_cypher_string(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('\'', "\\'")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_escape_cypher_string() {
        assert_eq!(escape_cypher_string("test"), "test");
        assert_eq!(escape_cypher_string("it's"), "it\\'s");
        assert_eq!(escape_cypher_string("line\nbreak"), "line\\nbreak");
    }

    #[test]
    fn test_embedding_stats_default() {
        let stats = SummaryEmbeddingStats::default();
        assert_eq!(stats.total_chunks, 0);
        assert_eq!(stats.embedded_chunks, 0);
        assert_eq!(stats.pending_chunks, 0);
        assert_eq!(stats.total_parents, 0);
        assert_eq!(stats.embedded_parents, 0);
        assert_eq!(stats.pending_parents, 0);
    }

    #[test]
    fn test_embedding_result() {
        let result = EmbeddingResult {
            chunks_embedded: 10,
            parents_embedded: 5,
            failures: 1,
            tokens_used: 1000,
        };
        assert_eq!(result.chunks_embedded, 10);
        assert_eq!(result.parents_embedded, 5);
    }
}
