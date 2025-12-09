//! Feature Embedding Service
//!
//! This service handles embedding generation and semantic search for features.
//! Used for tool-assisted feature discovery during enrichment.
//!
//! # Features
//!
//! - Generate embeddings for features using OpenAI text-embedding-3-large via OpenRouter
//! - Store embeddings in FalkorDB with vector index
//! - Semantic search to find relevant features by query
//! - Auto-embed on feature create/update

use std::sync::Arc;

use chrono::Utc;
use log::{debug, info, warn};
use serde::{Deserialize, Serialize};

use crate::ai::OpenRouterEmbeddingClient;
use crate::db::falkordb::FalkorDBClient;
use crate::db::graph_schema::{get_graph_name, NodeType};
use crate::error::AppError;

/// Result of embedding all features in a project
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmbeddingStats {
    /// Total features processed
    pub total: usize,
    /// Successfully embedded
    pub success: usize,
    /// Failed to embed
    pub failed: usize,
    /// Already had embeddings (skipped)
    pub skipped: usize,
}

/// Feature search result with similarity score
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeatureSearchResult {
    /// Feature code
    pub code: String,
    /// Feature name
    pub name: String,
    /// Feature description
    pub description: String,
    /// Keywords
    pub keywords: Vec<String>,
    /// Similarity score (0.0 - 1.0, higher is more similar)
    pub similarity: f32,
}

/// Feature Embedding Service
///
/// Manages embedding generation and semantic search for features.
#[derive(Clone)]
pub struct FeatureEmbeddingService {
    embedding_client: Arc<OpenRouterEmbeddingClient>,
    falkordb_client: Arc<FalkorDBClient>,
}

impl FeatureEmbeddingService {
    /// Create a new FeatureEmbeddingService
    pub fn new(
        embedding_client: Arc<OpenRouterEmbeddingClient>,
        falkordb_client: Arc<FalkorDBClient>,
    ) -> Self {
        Self {
            embedding_client,
            falkordb_client,
        }
    }

    /// Generate and store embedding for a single feature
    ///
    /// # Arguments
    ///
    /// * `project_id` - Project ID (tenant)
    /// * `feature_code` - Feature code to embed
    ///
    /// # Returns
    ///
    /// Ok(()) on success, or error if embedding fails
    pub async fn embed_feature(
        &self,
        project_id: &str,
        feature_code: &str,
    ) -> Result<(), AppError> {
        let graph_name = get_graph_name(project_id);

        // Get feature details for embedding text
        let query = format!(
            r#"MATCH (f:{} {{code: '{}', tenant_id: '{}'}})
            RETURN f.name as name, f.description as description,
                   f.keywords as keywords, f.package_patterns as patterns"#,
            NodeType::Feature.as_str(),
            escape_cypher_string(feature_code),
            escape_cypher_string(project_id)
        );

        let result = self.falkordb_client
            .query_with_stats(&graph_name, &query)
            .map_err(|e| AppError::InternalError(format!("Failed to get feature: {}", e)))?;

        // Parse result (skip header row)
        let row = result.data
            .iter()
            .skip(1)
            .next()
            .ok_or_else(|| AppError::NotFound(format!("Feature {} not found", feature_code)))?;

        let name = row.get(0).cloned().unwrap_or_default();
        let description = row.get(1).cloned().unwrap_or_default();
        let keywords: Vec<String> = row.get(2)
            .and_then(|s| serde_json::from_str(s).ok())
            .unwrap_or_default();
        let patterns: Vec<String> = row.get(3)
            .and_then(|s| serde_json::from_str(s).ok())
            .unwrap_or_default();

        // Build embedding text
        let embedding_text = build_embedding_text(&name, &description, &keywords, &patterns);

        debug!(
            "Generating embedding for feature {} with text: {}",
            feature_code,
            embedding_text.chars().take(100).collect::<String>()
        );

        // Generate embedding
        let embedding = self.embedding_client
            .embed_text(&embedding_text)
            .await?;

        // Store embedding in FalkorDB
        let now = Utc::now().timestamp();
        let embedding_json = serde_json::to_string(&embedding)
            .map_err(|e| AppError::InternalError(format!("Failed to serialize embedding: {}", e)))?;

        let update_query = format!(
            r#"MATCH (f:{} {{code: '{}', tenant_id: '{}'}})
            SET f.embedding = {},
                f.embedding_text = '{}',
                f.embedded_at = {}"#,
            NodeType::Feature.as_str(),
            escape_cypher_string(feature_code),
            escape_cypher_string(project_id),
            embedding_json,
            escape_cypher_string(&embedding_text),
            now
        );

        self.falkordb_client
            .query(&graph_name, &update_query)
            .map_err(|e| AppError::InternalError(format!("Failed to store embedding: {}", e)))?;

        info!("Successfully embedded feature {} in project {}", feature_code, project_id);
        Ok(())
    }

    /// Generate embeddings for all features in a project
    ///
    /// # Arguments
    ///
    /// * `project_id` - Project ID (tenant)
    /// * `force` - If true, re-embed even if already embedded
    ///
    /// # Returns
    ///
    /// Statistics about the embedding process
    pub async fn embed_all_features(
        &self,
        project_id: &str,
        force: bool,
    ) -> Result<EmbeddingStats, AppError> {
        let graph_name = get_graph_name(project_id);

        // Get all features
        let query = format!(
            r#"MATCH (f:{} {{tenant_id: '{}'}})
            RETURN f.code as code, f.name as name, f.description as description,
                   f.keywords as keywords, f.package_patterns as patterns,
                   f.embedded_at as embedded_at"#,
            NodeType::Feature.as_str(),
            escape_cypher_string(project_id)
        );

        let result = self.falkordb_client
            .query_with_stats(&graph_name, &query)
            .map_err(|e| AppError::InternalError(format!("Failed to list features: {}", e)))?;

        let mut stats = EmbeddingStats {
            total: 0,
            success: 0,
            failed: 0,
            skipped: 0,
        };

        // Process each feature
        for row in result.data.iter().skip(1) {
            stats.total += 1;

            let code = row.get(0).cloned().unwrap_or_default();
            let name = row.get(1).cloned().unwrap_or_default();
            let description = row.get(2).cloned().unwrap_or_default();
            let keywords: Vec<String> = row.get(3)
                .and_then(|s| serde_json::from_str(s).ok())
                .unwrap_or_default();
            let patterns: Vec<String> = row.get(4)
                .and_then(|s| serde_json::from_str(s).ok())
                .unwrap_or_default();
            let embedded_at: Option<i64> = row.get(5)
                .and_then(|s| s.parse().ok());

            // Skip if already embedded (unless force)
            if !force && embedded_at.is_some() {
                stats.skipped += 1;
                continue;
            }

            // Generate embedding
            let embedding_text = build_embedding_text(&name, &description, &keywords, &patterns);

            match self.embedding_client.embed_text(&embedding_text).await {
                Ok(embedding) => {
                    // Store embedding
                    let now = Utc::now().timestamp();
                    let embedding_json = serde_json::to_string(&embedding).unwrap_or_default();

                    let update_query = format!(
                        r#"MATCH (f:{} {{code: '{}', tenant_id: '{}'}})
                        SET f.embedding = {},
                            f.embedding_text = '{}',
                            f.embedded_at = {}"#,
                        NodeType::Feature.as_str(),
                        escape_cypher_string(&code),
                        escape_cypher_string(project_id),
                        embedding_json,
                        escape_cypher_string(&embedding_text),
                        now
                    );

                    match self.falkordb_client.query(&graph_name, &update_query) {
                        Ok(_) => {
                            stats.success += 1;
                            debug!("Embedded feature: {}", code);
                        }
                        Err(e) => {
                            stats.failed += 1;
                            warn!("Failed to store embedding for feature {}: {}", code, e);
                        }
                    }
                }
                Err(e) => {
                    stats.failed += 1;
                    warn!("Failed to generate embedding for feature {}: {}", code, e);
                }
            }
        }

        info!(
            "Embedded features in project {}: {} total, {} success, {} failed, {} skipped",
            project_id, stats.total, stats.success, stats.failed, stats.skipped
        );

        Ok(stats)
    }

    /// Search features by semantic similarity
    ///
    /// Uses vector search to find features most similar to the query.
    ///
    /// # Arguments
    ///
    /// * `project_id` - Project ID (tenant)
    /// * `query` - Search query text
    /// * `limit` - Maximum number of results
    ///
    /// # Returns
    ///
    /// List of features sorted by similarity (highest first)
    pub async fn search_features(
        &self,
        project_id: &str,
        query: &str,
        limit: usize,
    ) -> Result<Vec<FeatureSearchResult>, AppError> {
        let graph_name = get_graph_name(project_id);

        // Generate query embedding
        let query_embedding = self.embedding_client.embed_text(query).await?;

        // Vector search using FalkorDB
        let embedding_json = serde_json::to_string(&query_embedding)
            .map_err(|e| AppError::InternalError(format!("Failed to serialize query embedding: {}", e)))?;

        // Use CALL db.idx.vector.queryNodes for vector similarity search
        let search_query = format!(
            r#"CALL db.idx.vector.queryNodes('feature_embedding_idx', {}, {})
            YIELD node, score
            WHERE node.tenant_id = '{}'
            RETURN node.code as code, node.name as name, node.description as description,
                   node.keywords as keywords, score
            ORDER BY score DESC
            LIMIT {}"#,
            embedding_json,
            limit * 2, // Get extra results for tenant filtering
            escape_cypher_string(project_id),
            limit
        );

        let result = self.falkordb_client
            .query_with_stats(&graph_name, &search_query)
            .map_err(|e| AppError::InternalError(format!("Feature search failed: {}", e)))?;

        // Parse results
        let features: Vec<FeatureSearchResult> = result.data
            .iter()
            .skip(1) // Skip header
            .filter_map(|row| {
                if row.len() < 5 {
                    return None;
                }
                Some(FeatureSearchResult {
                    code: row.get(0)?.clone(),
                    name: row.get(1)?.clone(),
                    description: row.get(2)?.clone(),
                    keywords: row.get(3)
                        .and_then(|s| serde_json::from_str(s).ok())
                        .unwrap_or_default(),
                    similarity: row.get(4)?.parse().unwrap_or(0.0),
                })
            })
            .take(limit)
            .collect();

        debug!(
            "Found {} features for query '{}' in project {}",
            features.len(),
            query.chars().take(50).collect::<String>(),
            project_id
        );

        Ok(features)
    }

    /// Check if a feature has an embedding
    pub async fn has_embedding(
        &self,
        project_id: &str,
        feature_code: &str,
    ) -> Result<bool, AppError> {
        let graph_name = get_graph_name(project_id);

        let query = format!(
            r#"MATCH (f:{} {{code: '{}', tenant_id: '{}'}})
            RETURN f.embedded_at IS NOT NULL as has_embedding"#,
            NodeType::Feature.as_str(),
            escape_cypher_string(feature_code),
            escape_cypher_string(project_id)
        );

        let result = self.falkordb_client
            .query_with_stats(&graph_name, &query)
            .map_err(|e| AppError::InternalError(format!("Failed to check embedding: {}", e)))?;

        let has_embedding = result.data
            .iter()
            .skip(1)
            .next()
            .and_then(|row| row.first())
            .map(|s| s == "true" || s == "1")
            .unwrap_or(false);

        Ok(has_embedding)
    }

    /// Get embedding statistics for a project
    pub async fn get_embedding_stats(
        &self,
        project_id: &str,
    ) -> Result<EmbeddingStats, AppError> {
        let graph_name = get_graph_name(project_id);

        let query = format!(
            r#"MATCH (f:{} {{tenant_id: '{}'}})
            WITH count(f) as total,
                 count(f.embedded_at) as embedded
            RETURN total, embedded"#,
            NodeType::Feature.as_str(),
            escape_cypher_string(project_id)
        );

        let result = self.falkordb_client
            .query_with_stats(&graph_name, &query)
            .map_err(|e| AppError::InternalError(format!("Failed to get stats: {}", e)))?;

        let (total, embedded) = result.data
            .iter()
            .skip(1)
            .next()
            .map(|row| {
                let total: usize = row.get(0).and_then(|s| s.parse().ok()).unwrap_or(0);
                let embedded: usize = row.get(1).and_then(|s| s.parse().ok()).unwrap_or(0);
                (total, embedded)
            })
            .unwrap_or((0, 0));

        Ok(EmbeddingStats {
            total,
            success: embedded,
            failed: 0,
            skipped: total - embedded,
        })
    }
}

/// Build embedding text from feature properties
fn build_embedding_text(
    name: &str,
    description: &str,
    keywords: &[String],
    patterns: &[String],
) -> String {
    let mut parts = vec![
        format!("{}: {}", name, description),
    ];

    if !keywords.is_empty() {
        parts.push(format!("Keywords: {}", keywords.join(", ")));
    }

    if !patterns.is_empty() {
        parts.push(format!("Packages: {}", patterns.join(", ")));
    }

    parts.join(". ")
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
    fn test_build_embedding_text() {
        let text = build_embedding_text(
            "User Authentication",
            "Handles login and registration",
            &["login".to_string(), "oauth".to_string()],
            &["com.example.auth.*".to_string()],
        );

        assert!(text.contains("User Authentication: Handles login"));
        assert!(text.contains("Keywords: login, oauth"));
        assert!(text.contains("Packages: com.example.auth.*"));
    }

    #[test]
    fn test_build_embedding_text_empty() {
        let text = build_embedding_text("Feature", "Description", &[], &[]);
        assert_eq!(text, "Feature: Description");
    }

    #[test]
    fn test_escape_cypher_string() {
        assert_eq!(escape_cypher_string("test"), "test");
        assert_eq!(escape_cypher_string("it's"), "it\\'s");
        assert_eq!(escape_cypher_string("line\nbreak"), "line\\nbreak");
    }

    #[test]
    fn test_embedding_stats() {
        let stats = EmbeddingStats {
            total: 10,
            success: 8,
            failed: 1,
            skipped: 1,
        };

        assert_eq!(stats.total, 10);
        assert_eq!(stats.success, 8);
    }
}
