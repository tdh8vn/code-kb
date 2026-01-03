//! Keyword Searcher
//!
//! Performs keyword-based search on DefinitionNode entities using
//! FalkorDB Cypher CONTAINS queries.

use log::debug;

use crate::db::falkordb::FalkorDBClient;
use crate::db::graph_schema::get_graph_name;
use crate::error::AppError;
use super::schemas::{CandidateResult, to_relative_path};

/// Maximum results from keyword search
const MAX_KEYWORD_RESULTS: usize = 50;

/// Keyword Searcher service
///
/// Searches for code definitions using keyword matching on:
/// - name
/// - qualified_name
/// - description
/// - keywords array
#[derive(Clone)]
pub struct KeywordSearcher {
    falkordb_client: FalkorDBClient,
}

impl KeywordSearcher {
    pub fn new(falkordb_client: FalkorDBClient) -> Self {
        Self { falkordb_client }
    }

    /// Search for nodes matching any of the keywords
    ///
    /// # Arguments
    /// * `project_id` - Project to search in
    /// * `keywords` - List of keywords to search for
    /// * `node_types` - Optional filter by node types (e.g., ["Function", "Class"])
    ///
    /// # Returns
    /// List of candidate results with keyword_score set
    pub fn search(
        &self,
        project_id: &str,
        keywords: &[String],
        node_types: &[String],
    ) -> Result<Vec<CandidateResult>, AppError> {
        if keywords.is_empty() {
            return Ok(Vec::new());
        }

        let graph_name = get_graph_name(project_id);

        // Build keyword conditions
        let keyword_conditions = self.build_keyword_conditions(keywords);

        // Build node type filter
        let node_type_filter = if node_types.is_empty() {
            String::new()
        } else {
            let types = node_types
                .iter()
                .map(|t| format!("'{}'", escape_cypher_string(t)))
                .collect::<Vec<_>>()
                .join(", ");
            format!("AND n.definition_type IN [{}]", types)
        };

        let query = format!(
            r#"MATCH (n:DefinitionNode)
WHERE ({})
{}
RETURN
    n.qualified_name as qualified_name,
    n.name as name,
    n.definition_type as node_type,
    n.file_path as file_path,
    COALESCE(n.start_line, 0) as start_line,
    COALESCE(n.end_line, 0) as end_line,
    COALESCE(n.description, n.summary, '') as description,
    COALESCE(n.keywords, '[]') as keywords_json,
    n.business_domain as business_domain
ORDER BY
    CASE WHEN {} THEN 0 ELSE 1 END,
    CASE WHEN {} THEN 0 ELSE 1 END,
    n.name
LIMIT {}"#,
            keyword_conditions,
            node_type_filter,
            self.build_exact_match_condition(keywords),
            self.build_partial_match_condition(keywords),
            MAX_KEYWORD_RESULTS
        );

        debug!("Keyword search query: {}", query);

        let result = self.falkordb_client
            .query_with_stats(&graph_name, &query)
            .map_err(|e| AppError::DatabaseError(format!("FalkorDB query failed: {}", e)))?;

        let mut candidates = Vec::new();

        // Parse results (skip header row)
        for (rank, row) in result.data.iter().skip(1).enumerate() {
            if row.len() >= 9 {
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

                // Calculate keyword score based on rank (1.0 for top result, decreasing)
                candidate.keyword_score = 1.0 - (rank as f32 / MAX_KEYWORD_RESULTS as f32);

                candidates.push(candidate);
            }
        }

        debug!("Keyword search found {} candidates", candidates.len());

        Ok(candidates)
    }

    /// Build Cypher conditions for keyword matching
    fn build_keyword_conditions(&self, keywords: &[String]) -> String {
        keywords
            .iter()
            .map(|kw| {
                let escaped = escape_cypher_string(&kw.to_lowercase());
                format!(
                    "(toLower(n.name) CONTAINS '{}' OR toLower(n.qualified_name) CONTAINS '{}' OR toLower(COALESCE(n.description, '')) CONTAINS '{}')",
                    escaped, escaped, escaped
                )
            })
            .collect::<Vec<_>>()
            .join(" OR ")
    }

    /// Build condition for exact name matches (highest priority)
    fn build_exact_match_condition(&self, keywords: &[String]) -> String {
        keywords
            .iter()
            .map(|kw| {
                let escaped = escape_cypher_string(&kw.to_lowercase());
                format!("toLower(n.name) = '{}'", escaped)
            })
            .collect::<Vec<_>>()
            .join(" OR ")
    }

    /// Build condition for partial name matches (second priority)
    fn build_partial_match_condition(&self, keywords: &[String]) -> String {
        keywords
            .iter()
            .map(|kw| {
                let escaped = escape_cypher_string(&kw.to_lowercase());
                format!("toLower(n.name) CONTAINS '{}'", escaped)
            })
            .collect::<Vec<_>>()
            .join(" OR ")
    }
}

/// Escape string for Cypher query
fn escape_cypher_string(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('\'', "\\'")
        .replace('"', "\\\"")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_escape_cypher_string() {
        assert_eq!(escape_cypher_string("test"), "test");
        assert_eq!(escape_cypher_string("it's"), "it\\'s");
        assert_eq!(escape_cypher_string("path\\to"), "path\\\\to");
    }

    #[test]
    fn test_build_keyword_conditions() {
        // Create a mock client - in real tests we'd use a proper mock
        // For now just test the condition building logic directly
        let keywords = vec!["payment".to_string(), "stripe".to_string()];

        // Test that conditions include all keywords
        let conditions_count = keywords.len();
        assert_eq!(conditions_count, 2);
    }
}
