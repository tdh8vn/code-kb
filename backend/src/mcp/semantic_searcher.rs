//! Semantic Searcher
//!
//! Performs semantic search using vector embeddings.
//! Searches on SummaryChunk and CodeChunk nodes, then returns parent DefinitionNodes.

use std::collections::HashMap;
use log::{debug, warn};

use crate::ai::voyage_client::{VoyageClient, VoyageModel, EmbeddingInputType};
use crate::db::falkordb::FalkorDBClient;
use crate::db::graph_schema::get_graph_name;
use crate::error::AppError;
use super::schemas::{CandidateResult, to_relative_path};

/// Maximum results from semantic search
const MAX_SEMANTIC_RESULTS: usize = 50;

/// Embedding dimension for voyage models
const EMBEDDING_DIMENSION: usize = 1024;

/// Semantic Searcher service
///
/// Searches for code definitions using vector similarity on:
/// - SummaryChunk nodes (for natural language queries)
/// - CodeChunk nodes (for code-like queries)
///
/// Returns parent DefinitionNode for matched chunks.
pub struct SemanticSearcher {
    falkordb_client: FalkorDBClient,
    text_voyage_client: VoyageClient,
    code_voyage_client: VoyageClient,
}

impl SemanticSearcher {
    pub fn new(
        falkordb_client: FalkorDBClient,
        voyage_api_key: String,
    ) -> Self {
        Self {
            falkordb_client,
            text_voyage_client: VoyageClient::new_for_text(voyage_api_key.clone()),
            code_voyage_client: VoyageClient::new_for_code(voyage_api_key),
        }
    }

    /// Create with explicit clients (for testing)
    pub fn with_clients(
        falkordb_client: FalkorDBClient,
        text_voyage_client: VoyageClient,
        code_voyage_client: VoyageClient,
    ) -> Self {
        Self {
            falkordb_client,
            text_voyage_client,
            code_voyage_client,
        }
    }

    /// Perform semantic search
    ///
    /// # Arguments
    /// * `project_id` - Project to search in
    /// * `query` - Search query (natural language or code)
    /// * `node_types` - Optional filter by node types
    /// * `is_code_like` - True if query looks like code
    ///
    /// # Returns
    /// List of candidate results with semantic_score set
    pub async fn search(
        &self,
        project_id: &str,
        query: &str,
        node_types: &[String],
        is_code_like: bool,
    ) -> Result<Vec<CandidateResult>, AppError> {
        let graph_name = get_graph_name(project_id);

        // Generate query embedding
        let (embedding, search_type) = if is_code_like {
            let emb = self.generate_code_embedding(query).await?;
            (emb, "code")
        } else {
            let emb = self.generate_text_embedding(query).await?;
            (emb, "text")
        };

        debug!("Generated {} embedding for query", search_type);

        // Search based on query type
        let candidates = if is_code_like {
            self.search_code_chunks(&graph_name, &embedding, node_types).await?
        } else {
            self.search_summary_chunks(&graph_name, &embedding, node_types).await?
        };

        debug!("Semantic search found {} candidates", candidates.len());

        Ok(candidates)
    }

    /// Generate embedding for natural language query
    async fn generate_text_embedding(&self, text: &str) -> Result<Vec<f32>, AppError> {
        self.text_voyage_client
            .embed_text(text, EmbeddingInputType::Query)
            .await
            .map_err(|e| AppError::InternalError(format!("Failed to generate text embedding: {}", e)))
    }

    /// Generate embedding for code query
    async fn generate_code_embedding(&self, code: &str) -> Result<Vec<f32>, AppError> {
        self.code_voyage_client
            .embed_text(code, EmbeddingInputType::Query)
            .await
            .map_err(|e| AppError::InternalError(format!("Failed to generate code embedding: {}", e)))
    }

    /// Search SummaryChunk nodes (for natural language queries)
    async fn search_summary_chunks(
        &self,
        graph_name: &str,
        embedding: &[f32],
        node_types: &[String],
    ) -> Result<Vec<CandidateResult>, AppError> {
        // Build node type filter
        let node_type_filter = if node_types.is_empty() {
            String::new()
        } else {
            let types = node_types
                .iter()
                .map(|t| format!("'{}'", escape_cypher_string(t)))
                .collect::<Vec<_>>()
                .join(", ");
            format!("AND parent.definition_type IN [{}]", types)
        };

        // Format embedding as array
        let embedding_str = format_embedding(embedding);

        // Query using vector index on SummaryChunk
        let query = format!(
            r#"CALL db.idx.vector.queryNodes(
    'summary_chunk_embedding_idx',
    {},
    {},
    100
) YIELD node as chunk, score
MATCH (parent:DefinitionNode)-[:HAS_SUMMARY_CHUNK]->(chunk)
WHERE parent IS NOT NULL
{}
WITH parent, MAX(score) as semantic_score
RETURN
    parent.qualified_name as qualified_name,
    parent.name as name,
    parent.definition_type as node_type,
    parent.file_path as file_path,
    COALESCE(parent.start_line, 0) as start_line,
    COALESCE(parent.end_line, 0) as end_line,
    COALESCE(parent.description, parent.summary, '') as description,
    COALESCE(parent.keywords, '[]') as keywords_json,
    parent.business_domain as business_domain,
    semantic_score
ORDER BY semantic_score DESC
LIMIT {}"#,
            EMBEDDING_DIMENSION,
            embedding_str,
            node_type_filter,
            MAX_SEMANTIC_RESULTS
        );

        self.execute_vector_search(graph_name, &query).await
    }

    /// Search CodeChunk nodes (for code-like queries)
    async fn search_code_chunks(
        &self,
        graph_name: &str,
        embedding: &[f32],
        node_types: &[String],
    ) -> Result<Vec<CandidateResult>, AppError> {
        // Build node type filter
        let node_type_filter = if node_types.is_empty() {
            String::new()
        } else {
            let types = node_types
                .iter()
                .map(|t| format!("'{}'", escape_cypher_string(t)))
                .collect::<Vec<_>>()
                .join(", ");
            format!("AND parent.definition_type IN [{}]", types)
        };

        // Format embedding as array
        let embedding_str = format_embedding(embedding);

        // Query using vector index on CodeChunk
        let query = format!(
            r#"CALL db.idx.vector.queryNodes(
    'code_chunk_embedding_idx',
    {},
    {},
    100
) YIELD node as chunk, score
MATCH (parent:DefinitionNode)-[:HAS_CODE_CHUNK]->(chunk)
WHERE parent IS NOT NULL
{}
WITH parent, MAX(score) as semantic_score
RETURN
    parent.qualified_name as qualified_name,
    parent.name as name,
    parent.definition_type as node_type,
    parent.file_path as file_path,
    COALESCE(parent.start_line, 0) as start_line,
    COALESCE(parent.end_line, 0) as end_line,
    COALESCE(parent.description, parent.summary, '') as description,
    COALESCE(parent.keywords, '[]') as keywords_json,
    parent.business_domain as business_domain,
    semantic_score
ORDER BY semantic_score DESC
LIMIT {}"#,
            EMBEDDING_DIMENSION,
            embedding_str,
            node_type_filter,
            MAX_SEMANTIC_RESULTS
        );

        self.execute_vector_search(graph_name, &query).await
    }

    /// Execute vector search query and parse results
    async fn execute_vector_search(
        &self,
        graph_name: &str,
        query: &str,
    ) -> Result<Vec<CandidateResult>, AppError> {
        debug!("Executing vector search query");

        let result = self.falkordb_client
            .query_with_stats(graph_name, query)
            .map_err(|e| AppError::DatabaseError(format!("FalkorDB vector query failed: {}", e)))?;

        let mut candidates = Vec::new();

        // Parse results (skip header row)
        for row in result.data.iter().skip(1) {
            if row.len() >= 10 {
                let keywords_json = row.get(7).map(|s| s.as_str()).unwrap_or("[]");
                let keywords: Vec<String> = serde_json::from_str(keywords_json).unwrap_or_default();

                let file_path = row.get(3).cloned().unwrap_or_default();
                let mut candidate = CandidateResult::new(
                    row.get(0).cloned().unwrap_or_default(),
                    row.get(2).cloned().unwrap_or_default(),
                    row.get(1).cloned().unwrap_or_default(),
                    to_relative_path(&file_path),
                    row.get(4).and_then(|s| s.parse().ok()).unwrap_or(0),
                    row.get(5).and_then(|s| s.parse().ok()).unwrap_or(0),
                    row.get(6).cloned().unwrap_or_default(),
                );
                candidate.keywords = keywords;
                candidate.business_domain = row.get(8).and_then(|s| {
                    if s.is_empty() || s == "null" { None } else { Some(s.clone()) }
                });

                // Semantic score from vector similarity
                candidate.semantic_score = row.get(9)
                    .and_then(|s| s.parse::<f32>().ok())
                    .unwrap_or(0.0);

                candidates.push(candidate);
            }
        }

        Ok(candidates)
    }
}

/// Format embedding vector as Cypher array string
fn format_embedding(embedding: &[f32]) -> String {
    let values: Vec<String> = embedding.iter().map(|v| format!("{:.6}", v)).collect();
    format!("[{}]", values.join(", "))
}

/// Escape string for Cypher query
fn escape_cypher_string(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('\'', "\\'")
        .replace('"', "\\\"")
}

/// Check if query looks like code
pub fn is_code_like_query(query: &str) -> bool {
    // Heuristics for detecting code-like queries
    let code_indicators = [
        // Function/method patterns
        "()", "=>", "->", "::",
        // Keywords
        "fn ", "def ", "func ", "function ",
        "class ", "struct ", "interface ",
        "async ", "await ", "pub ", "private ", "public ",
        // Operators
        "==", "!=", "&&", "||",
        // Punctuation patterns
        "{", "}", "[", "]", ";",
        // Variable patterns
        "let ", "var ", "const ",
    ];

    for indicator in &code_indicators {
        if query.contains(indicator) {
            return true;
        }
    }

    // Check for camelCase or PascalCase
    let has_camel_case = query.chars().zip(query.chars().skip(1))
        .any(|(a, b)| a.is_lowercase() && b.is_uppercase());

    // Check for snake_case
    let has_snake_case = query.contains('_') &&
        query.chars().filter(|c| c.is_alphabetic()).count() > 3;

    has_camel_case || has_snake_case
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_code_like_query() {
        // Code-like queries
        assert!(is_code_like_query("async fn process()"));
        assert!(is_code_like_query("StripeService.charge"));
        assert!(is_code_like_query("process_payment"));
        assert!(is_code_like_query("processPayment"));

        // Natural language queries
        assert!(!is_code_like_query("find payment functions"));
        assert!(!is_code_like_query("what handles authentication"));
    }

    #[test]
    fn test_format_embedding() {
        let embedding = vec![0.1, 0.2, 0.3];
        let formatted = format_embedding(&embedding);
        assert!(formatted.starts_with('['));
        assert!(formatted.ends_with(']'));
        assert!(formatted.contains("0.100000"));
    }

    #[test]
    fn test_escape_cypher_string() {
        assert_eq!(escape_cypher_string("test"), "test");
        assert_eq!(escape_cypher_string("it's"), "it\\'s");
    }
}
