//! Code Chunk Service for managing CodeChunk nodes in FalkorDB
//!
//! This service handles:
//! - Creating CodeChunk nodes from AST-chunked source code
//! - Managing HAS_CODE_CHUNK relationships
//! - Updating code_chunk_count on parent nodes
//! - Retrieving and counting code chunks

use chrono::Utc;
use log::debug;

use crate::db::falkordb::{FalkorDBClient, QueryResult};
use crate::db::graph_schema::{get_graph_name, NodeType, RelationshipType};
use crate::error::AppError;
use super::ast_code_chunker::AstChunk;

// ============================================================================
// CODE CHUNK INFO (for retrieval)
// ============================================================================

/// Information about a code chunk retrieved from the database.
#[derive(Debug, Clone)]
pub struct CodeChunkInfo {
    /// Qualified name of the chunk
    pub qualified_name: String,
    /// Parent entity qualified name
    pub parent_qualified_name: String,
    /// Chunk index within parent
    pub chunk_index: i32,
    /// Start line (0-indexed)
    pub start_line: i32,
    /// End line (0-indexed)
    pub end_line: i32,
    /// Chunk content
    pub content: String,
    /// Whether this chunk has embedding
    pub has_embedding: bool,
}

// ============================================================================
// CODE CHUNK SERVICE
// ============================================================================

/// Service for managing CodeChunk nodes in the graph
#[derive(Clone)]
pub struct CodeChunkService {
    falkordb_client: FalkorDBClient,
}

impl CodeChunkService {
    /// Create a new CodeChunkService
    pub fn new(falkordb_client: FalkorDBClient) -> Self {
        Self { falkordb_client }
    }

    /// Store code chunks for a function/method
    ///
    /// # Arguments
    /// * `project_id` - Project ID
    /// * `parent_qualified_name` - Qualified name of parent Function/Method
    /// * `chunks` - AST chunks to store
    /// * `embedding_model` - Model name for metadata
    ///
    /// # Returns
    /// Number of chunks stored
    pub async fn store_code_chunks(
        &self,
        project_id: &str,
        parent_qualified_name: &str,
        chunks: &[AstChunk],
        embedding_model: Option<&str>,
    ) -> Result<usize, AppError> {
        let graph_name = get_graph_name(project_id);

        // 1. Delete existing code chunks for this entity
        self.delete_existing_chunks(&graph_name, parent_qualified_name).await?;

        // 2. Update parent node with code_chunk_count
        self.update_parent_code_chunk_count(
            &graph_name,
            parent_qualified_name,
            chunks.len(),
        ).await?;

        // 3. Create CodeChunk nodes
        for chunk in chunks {
            self.create_code_chunk(
                &graph_name,
                parent_qualified_name,
                chunk,
                embedding_model,
            ).await?;
        }

        debug!(
            "Stored {} code chunks for {}",
            chunks.len(), parent_qualified_name
        );

        Ok(chunks.len())
    }

    /// Delete existing code chunks for an entity
    pub async fn delete_existing_chunks(
        &self,
        graph_name: &str,
        parent_qualified_name: &str,
    ) -> Result<(), AppError> {
        let escaped_qn = escape_cypher_string(parent_qualified_name);

        let query = format!(
            r#"MATCH (n {{qualified_name: '{}'}})-[:{}]->(chunk:{})
            DETACH DELETE chunk"#,
            escaped_qn,
            RelationshipType::HasCodeChunk.as_str(),
            NodeType::CodeChunk.as_str()
        );

        self.falkordb_client
            .query(graph_name, &query)
            .map_err(|e| AppError::InternalError(format!("Failed to delete code chunks: {}", e)))?;

        Ok(())
    }

    /// Update parent node with code chunk count
    async fn update_parent_code_chunk_count(
        &self,
        graph_name: &str,
        qualified_name: &str,
        count: usize,
    ) -> Result<(), AppError> {
        let escaped_qn = escape_cypher_string(qualified_name);

        let query = format!(
            r#"MATCH (n {{qualified_name: '{}'}})
            SET n.code_chunk_count = {}
            RETURN n.qualified_name"#,
            escaped_qn,
            count
        );

        self.falkordb_client
            .query(graph_name, &query)
            .map_err(|e| AppError::InternalError(format!(
                "Failed to update code_chunk_count: {}", e
            )))?;

        Ok(())
    }

    /// Create a single CodeChunk node
    async fn create_code_chunk(
        &self,
        graph_name: &str,
        parent_qualified_name: &str,
        chunk: &AstChunk,
        embedding_model: Option<&str>,
    ) -> Result<(), AppError> {
        let now = Utc::now().timestamp();

        // Build chunk qualified name
        let chunk_qn = format!(
            "{}::code_chunk_{}",
            parent_qualified_name, chunk.chunk_index
        );

        let escaped_parent_qn = escape_cypher_string(parent_qualified_name);
        let escaped_chunk_qn = escape_cypher_string(&chunk_qn);
        let escaped_content = escape_cypher_string(&chunk.content);

        // Overlap values (1 = has overlap, 0 = no overlap)
        let overlap_prev = if chunk.has_overlap_prev { 1 } else { 0 };
        let overlap_next = if chunk.has_overlap_next { 1 } else { 0 };

        // Build optional embedding_model field
        let model_set = embedding_model
            .map(|m| format!(", embedding_model: '{}'", escape_cypher_string(m)))
            .unwrap_or_default();

        let query = format!(
            r#"MATCH (parent {{qualified_name: '{}'}})
            CREATE (chunk:{} {{
                qualified_name: '{}',
                parent_qualified_name: '{}',
                chunk_index: {},
                start_line: {},
                end_line: {},
                content: '{}',
                overlap_prev: {},
                overlap_next: {},
                indexed_at: {}{}
            }})
            CREATE (parent)-[:{}]->(chunk)
            RETURN chunk.qualified_name"#,
            escaped_parent_qn,
            NodeType::CodeChunk.as_str(),
            escaped_chunk_qn,
            escaped_parent_qn,
            chunk.chunk_index,
            chunk.start_line,
            chunk.end_line,
            escaped_content,
            overlap_prev,
            overlap_next,
            now,
            model_set,
            RelationshipType::HasCodeChunk.as_str()
        );

        self.falkordb_client
            .query(graph_name, &query)
            .map_err(|e| AppError::InternalError(format!(
                "Failed to create code chunk: {}", e
            )))?;

        Ok(())
    }

    /// Get all code chunks for an entity
    pub async fn get_code_chunks(
        &self,
        project_id: &str,
        qualified_name: &str,
    ) -> Result<Vec<CodeChunkInfo>, AppError> {
        let graph_name = get_graph_name(project_id);
        let escaped_qn = escape_cypher_string(qualified_name);

        let query = format!(
            r#"MATCH (n {{qualified_name: '{}'}})-[:{}]->(chunk:{})
            RETURN chunk.qualified_name, chunk.parent_qualified_name,
                   chunk.chunk_index, chunk.start_line, chunk.end_line,
                   chunk.content, chunk.embedding IS NOT NULL as has_embedding
            ORDER BY chunk.chunk_index"#,
            escaped_qn,
            RelationshipType::HasCodeChunk.as_str(),
            NodeType::CodeChunk.as_str()
        );

        let result = self.falkordb_client
            .query_with_stats(&graph_name, &query)
            .map_err(|e| AppError::InternalError(format!(
                "Failed to get code chunks: {}", e
            )))?;

        let chunks = parse_code_chunk_results(&result);
        Ok(chunks)
    }

    /// Count code chunks that need embedding (no embedding field)
    pub async fn count_chunks_needing_embedding(
        &self,
        project_id: &str,
    ) -> Result<usize, AppError> {
        let graph_name = get_graph_name(project_id);

        let query = format!(
            r#"MATCH (chunk:{})
            WHERE chunk.embedding IS NULL
            RETURN count(chunk) as count"#,
            NodeType::CodeChunk.as_str()
        );

        let result = self.falkordb_client
            .query_with_stats(&graph_name, &query)
            .map_err(|e| AppError::InternalError(format!(
                "Failed to count chunks: {}", e
            )))?;

        // Parse count from result
        let count = parse_count_result(&result);
        Ok(count)
    }

    /// Count total code chunks
    pub async fn count_total_chunks(
        &self,
        project_id: &str,
    ) -> Result<usize, AppError> {
        let graph_name = get_graph_name(project_id);

        let query = format!(
            r#"MATCH (chunk:{})
            RETURN count(chunk) as count"#,
            NodeType::CodeChunk.as_str()
        );

        let result = self.falkordb_client
            .query_with_stats(&graph_name, &query)
            .map_err(|e| AppError::InternalError(format!(
                "Failed to count total chunks: {}", e
            )))?;

        let count = parse_count_result(&result);
        Ok(count)
    }

    /// Count chunks with embeddings
    pub async fn count_embedded_chunks(
        &self,
        project_id: &str,
    ) -> Result<usize, AppError> {
        let graph_name = get_graph_name(project_id);

        let query = format!(
            r#"MATCH (chunk:{})
            WHERE chunk.embedding IS NOT NULL
            RETURN count(chunk) as count"#,
            NodeType::CodeChunk.as_str()
        );

        let result = self.falkordb_client
            .query_with_stats(&graph_name, &query)
            .map_err(|e| AppError::InternalError(format!(
                "Failed to count embedded chunks: {}", e
            )))?;

        let count = parse_count_result(&result);
        Ok(count)
    }

    /// Get code chunks needing embeddings (for batch processing)
    pub async fn get_chunks_for_embedding(
        &self,
        project_id: &str,
        limit: usize,
    ) -> Result<Vec<CodeChunkInfo>, AppError> {
        let graph_name = get_graph_name(project_id);

        let query = format!(
            r#"MATCH (chunk:{})
            WHERE chunk.embedding IS NULL
            RETURN chunk.qualified_name, chunk.parent_qualified_name,
                   chunk.chunk_index, chunk.start_line, chunk.end_line,
                   chunk.content, false as has_embedding
            ORDER BY chunk.qualified_name
            LIMIT {}"#,
            NodeType::CodeChunk.as_str(),
            limit
        );

        let result = self.falkordb_client
            .query_with_stats(&graph_name, &query)
            .map_err(|e| AppError::InternalError(format!(
                "Failed to get chunks for embedding: {}", e
            )))?;

        let chunks = parse_code_chunk_results(&result);
        Ok(chunks)
    }

    /// Update chunk with embedding
    pub async fn update_chunk_embedding(
        &self,
        project_id: &str,
        chunk_qualified_name: &str,
        embedding: &[f32],
        embedding_model: &str,
    ) -> Result<(), AppError> {
        let graph_name = get_graph_name(project_id);
        let escaped_qn = escape_cypher_string(chunk_qualified_name);
        let escaped_model = escape_cypher_string(embedding_model);
        let now = Utc::now().timestamp();

        // Format embedding as array
        let embedding_str = format!(
            "[{}]",
            embedding.iter()
                .map(|v| v.to_string())
                .collect::<Vec<_>>()
                .join(", ")
        );

        let query = format!(
            r#"MATCH (chunk:{} {{qualified_name: '{}'}})
            SET chunk.embedding = {},
                chunk.embedded_at = {},
                chunk.embedding_model = '{}'
            RETURN chunk.qualified_name"#,
            NodeType::CodeChunk.as_str(),
            escaped_qn,
            embedding_str,
            now,
            escaped_model
        );

        self.falkordb_client
            .query(&graph_name, &query)
            .map_err(|e| AppError::InternalError(format!(
                "Failed to update chunk embedding: {}", e
            )))?;

        Ok(())
    }

    /// Batch update chunks with embeddings
    pub async fn batch_update_chunk_embeddings(
        &self,
        project_id: &str,
        updates: &[(String, Vec<f32>)],
        embedding_model: &str,
    ) -> Result<usize, AppError> {
        let mut updated = 0;

        for (qn, embedding) in updates {
            self.update_chunk_embedding(project_id, qn, embedding, embedding_model).await?;
            updated += 1;
        }

        Ok(updated)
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

/// Parse code chunk results from query response
fn parse_code_chunk_results(result: &QueryResult) -> Vec<CodeChunkInfo> {
    let mut chunks = Vec::new();

    // Skip header row (first row) if data has more than one row
    let rows_to_parse = if result.data.len() > 1 {
        &result.data[1..]
    } else {
        &result.data[..]
    };

    for row in rows_to_parse {
        if row.len() >= 7 {
            let qualified_name = row[0].clone();
            let parent_qualified_name = row[1].clone();
            let chunk_index = row[2].parse::<i32>().unwrap_or(0);
            let start_line = row[3].parse::<i32>().unwrap_or(0);
            let end_line = row[4].parse::<i32>().unwrap_or(0);
            let content = row[5].clone();
            let has_embedding = row[6].to_lowercase() == "true" || row[6] == "1";

            chunks.push(CodeChunkInfo {
                qualified_name,
                parent_qualified_name,
                chunk_index,
                start_line,
                end_line,
                content,
                has_embedding,
            });
        }
    }

    chunks
}

/// Parse count result from query response
fn parse_count_result(result: &QueryResult) -> usize {
    // Skip header row (first row) if present
    let data_rows = if result.data.len() > 1 {
        &result.data[1..]
    } else {
        &result.data[..]
    };

    if let Some(first_row) = data_rows.first() {
        if let Some(count_str) = first_row.first() {
            return count_str.parse::<usize>().unwrap_or(0);
        }
    }
    0
}

// ============================================================================
// TESTS
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::falkordb::QueryStats;

    #[test]
    fn test_escape_cypher_string() {
        assert_eq!(escape_cypher_string("hello"), "hello");
        assert_eq!(escape_cypher_string("it's"), "it\\'s");
        assert_eq!(escape_cypher_string("line\nnew"), "line\\nnew");
        assert_eq!(escape_cypher_string("tab\there"), "tab\\there");
    }

    #[test]
    fn test_code_chunk_info() {
        let info = CodeChunkInfo {
            qualified_name: "test::code_chunk_0".to_string(),
            parent_qualified_name: "test".to_string(),
            chunk_index: 0,
            start_line: 10,
            end_line: 30,
            content: "function body".to_string(),
            has_embedding: false,
        };

        assert_eq!(info.chunk_index, 0);
        assert!(!info.has_embedding);
    }

    #[test]
    fn test_parse_count_result_empty() {
        let result = QueryResult {
            data: vec![],
            stats: QueryStats::default(),
        };
        assert_eq!(parse_count_result(&result), 0);
    }

    #[test]
    fn test_parse_count_result_valid() {
        let result = QueryResult {
            data: vec![
                vec!["count".to_string()],  // Header row
                vec!["42".to_string()],     // Data row
            ],
            stats: QueryStats::default(),
        };
        assert_eq!(parse_count_result(&result), 42);
    }

    #[test]
    fn test_parse_code_chunk_results_empty() {
        let result = QueryResult {
            data: vec![],
            stats: QueryStats::default(),
        };
        let chunks = parse_code_chunk_results(&result);
        assert!(chunks.is_empty());
    }

    #[test]
    fn test_parse_code_chunk_results_valid() {
        let result = QueryResult {
            data: vec![
                vec!["qn".to_string(), "parent_qn".to_string(), "idx".to_string(),
                     "start".to_string(), "end".to_string(), "content".to_string(), "has_emb".to_string()],  // Header
                vec!["pkg.Class.method::code_chunk_0".to_string(), "pkg.Class.method".to_string(),
                     "0".to_string(), "10".to_string(), "30".to_string(), "code content".to_string(), "false".to_string()],
            ],
            stats: QueryStats::default(),
        };
        let chunks = parse_code_chunk_results(&result);
        assert_eq!(chunks.len(), 1);
        assert_eq!(chunks[0].chunk_index, 0);
        assert_eq!(chunks[0].content, "code content");
    }
}
