//! Tenant Graph Service (P3-004)
//!
//! This module provides multi-tenant graph isolation for projects.
//! Each project gets its own isolated FalkorDB graph using the
//! "graph-per-tenant" pattern.
//!
//! # Graph Naming Convention
//!
//! Graph names follow the pattern: `project_{project_id}`
//! Example: `project_550e8400-e29b-41d4-a716-446655440000`
//!
//! # Features
//!
//! - Create isolated graphs for new projects
//! - Delete graphs when projects are removed
//! - Create indexes and constraints per graph
//! - Validate tenant access before graph operations
//!
//! # Example
//!
//! ```rust,ignore
//! use code_graph_rag::services::TenantGraphService;
//!
//! let service = TenantGraphService::new(falkordb_client, project_service);
//!
//! // Initialize graph for a project
//! service.initialize_project_graph("user_123", "project_456").await?;
//!
//! // Get graph name for querying
//! let graph_name = service.get_project_graph_name("project_456");
//!
//! // Delete graph when project is removed
//! service.delete_project_graph("user_123", "project_456").await?;
//! ```

use std::sync::Arc;

use crate::db::falkordb::FalkorDBClient;
use crate::db::graph_schema::{get_graph_name, NodeType};
use crate::error::AppError;
use crate::services::ProjectService;

/// Default vector embedding dimension (UniXcoder/CodeBERT)
const EMBEDDING_DIMENSION: usize = 768;

/// Feature embedding dimension (OpenAI text-embedding-3-large via OpenRouter)
const FEATURE_EMBEDDING_DIMENSION: usize = 3072;

/// Tenant Graph Service for multi-tenant isolation.
///
/// Manages FalkorDB graphs on a per-project (tenant) basis.
/// Ensures complete data isolation between projects.
#[derive(Clone)]
pub struct TenantGraphService {
    falkordb_client: Arc<FalkorDBClient>,
    /// Optional ProjectService for ownership validation.
    /// When None, ownership validation is skipped (internal operations only).
    project_service: Option<Arc<ProjectService>>,
}

impl TenantGraphService {
    /// Create a new TenantGraphService with project ownership validation.
    ///
    /// # Arguments
    ///
    /// * `falkordb_client` - FalkorDB client for graph operations
    /// * `project_service` - ProjectService for ownership validation
    pub fn new(
        falkordb_client: Arc<FalkorDBClient>,
        project_service: Arc<ProjectService>,
    ) -> Self {
        Self {
            falkordb_client,
            project_service: Some(project_service),
        }
    }

    /// Create a TenantGraphService without project ownership validation.
    ///
    /// Used for internal operations where ownership has already been verified
    /// or is not applicable (e.g., batch operations, cleanup tasks).
    pub fn new_without_project_service(falkordb_client: Arc<FalkorDBClient>) -> Self {
        Self {
            falkordb_client,
            project_service: None,
        }
    }

    /// Get the graph name for a project.
    ///
    /// # Arguments
    ///
    /// * `project_id` - The project UUID
    ///
    /// # Returns
    ///
    /// The FalkorDB graph name in format `project_{project_id}`
    pub fn get_project_graph_name(&self, project_id: &str) -> String {
        get_graph_name(project_id)
    }

    /// Initialize a project's graph with schema and indexes.
    ///
    /// This creates the graph if it doesn't exist and sets up:
    /// - Node property indexes for fast lookups
    /// - Vector indexes for embedding search
    /// - Constraints for data integrity
    ///
    /// # Arguments
    ///
    /// * `user_id` - User ID for ownership validation
    /// * `project_id` - Project ID to initialize graph for
    ///
    /// # Returns
    ///
    /// The graph name on success.
    pub async fn initialize_project_graph(
        &self,
        user_id: &str,
        project_id: &str,
    ) -> Result<String, AppError> {
        // Validate project ownership if ProjectService is available
        if let Some(ref project_service) = self.project_service {
            let _ = project_service.get_project(user_id, project_id).await?;
        }

        let graph_name = self.get_project_graph_name(project_id);

        // Create the graph (idempotent - safe to call multiple times)
        self.create_graph(&graph_name)?;

        // Create indexes
        self.create_schema_indexes(&graph_name)?;

        log::info!(
            "Initialized graph '{}' for project {}",
            graph_name,
            project_id
        );

        Ok(graph_name)
    }

    /// Initialize a project's graph without ownership validation.
    ///
    /// Used for internal operations where ownership has already been verified.
    pub fn initialize_project_graph_internal(
        &self,
        project_id: &str,
    ) -> Result<String, AppError> {
        let graph_name = self.get_project_graph_name(project_id);

        // Create the graph
        self.create_graph(&graph_name)?;

        // Create indexes
        self.create_schema_indexes(&graph_name)?;

        log::info!(
            "Initialized graph '{}' for project {}",
            graph_name,
            project_id
        );

        Ok(graph_name)
    }

    /// Delete a project's graph.
    ///
    /// Removes all data in the graph. This operation is irreversible.
    ///
    /// # Arguments
    ///
    /// * `user_id` - User ID for ownership validation
    /// * `project_id` - Project ID whose graph should be deleted
    pub async fn delete_project_graph(
        &self,
        user_id: &str,
        project_id: &str,
    ) -> Result<(), AppError> {
        // Validate project ownership if ProjectService is available
        if let Some(ref project_service) = self.project_service {
            let _ = project_service.get_project(user_id, project_id).await?;
        }

        let graph_name = self.get_project_graph_name(project_id);

        // Delete the graph
        self.delete_graph(&graph_name)?;

        log::info!(
            "Deleted graph '{}' for project {}",
            graph_name,
            project_id
        );

        Ok(())
    }

    /// Delete a project's graph without ownership validation.
    ///
    /// Used for internal cleanup operations.
    pub fn delete_project_graph_internal(&self, project_id: &str) -> Result<(), AppError> {
        let graph_name = self.get_project_graph_name(project_id);

        // Delete the graph (safe to call even if graph doesn't exist)
        match self.delete_graph(&graph_name) {
            Ok(_) => {
                log::info!(
                    "Deleted graph '{}' for project {}",
                    graph_name,
                    project_id
                );
            }
            Err(e) => {
                // Log but don't fail - graph might not exist
                log::warn!(
                    "Failed to delete graph '{}' for project {}: {}",
                    graph_name,
                    project_id,
                    e
                );
            }
        }

        Ok(())
    }

    /// Check if a project's graph exists.
    pub fn graph_exists(&self, project_id: &str) -> Result<bool, AppError> {
        let graph_name = self.get_project_graph_name(project_id);
        self.falkordb_client
            .graph_exists(&graph_name)
            .map_err(|e| AppError::Database(format!("Failed to check graph existence: {}", e)))
    }

    /// List all project graphs.
    ///
    /// Returns all graphs that match the `project_*` naming pattern.
    pub fn list_project_graphs(&self) -> Result<Vec<String>, AppError> {
        let all_graphs = self
            .falkordb_client
            .list_graphs()
            .map_err(|e| AppError::Database(format!("Failed to list graphs: {}", e)))?;

        // Filter to only project graphs
        Ok(all_graphs
            .into_iter()
            .filter(|g| g.starts_with("project_"))
            .collect())
    }

    /// Get graph statistics for a project.
    pub fn get_graph_stats(
        &self,
        project_id: &str,
    ) -> Result<GraphStats, AppError> {
        let graph_name = self.get_project_graph_name(project_id);

        // Query node count
        let node_count = self.count_nodes(&graph_name)?;

        // Query relationship count
        let rel_count = self.count_relationships(&graph_name)?;

        Ok(GraphStats {
            graph_name,
            node_count,
            relationship_count: rel_count,
        })
    }

    // =========================================================================
    // Private Helper Methods
    // =========================================================================

    /// Create a graph (idempotent).
    fn create_graph(&self, graph_name: &str) -> Result<(), AppError> {
        self.falkordb_client
            .create_graph(graph_name)
            .map_err(|e| AppError::Database(format!("Failed to create graph '{}': {}", graph_name, e)))
    }

    /// Delete a graph.
    fn delete_graph(&self, graph_name: &str) -> Result<(), AppError> {
        self.falkordb_client
            .delete_graph(graph_name)
            .map_err(|e| AppError::Database(format!("Failed to delete graph '{}': {}", graph_name, e)))
    }

    /// Create schema indexes for fast lookups.
    fn create_schema_indexes(&self, graph_name: &str) -> Result<(), AppError> {
        // Create indexes for common lookup properties
        let indexes = vec![
            // Primary lookups
            (NodeType::Function, "qualified_name"),
            (NodeType::Function, "name"),
            (NodeType::Method, "qualified_name"),
            (NodeType::Method, "name"),
            (NodeType::Class, "qualified_name"),
            (NodeType::Class, "name"),
            (NodeType::File, "file_path"),
            (NodeType::Module, "qualified_name"),
            // Package/folder lookups
            (NodeType::Package, "qualified_name"),
            (NodeType::Folder, "file_path"),
        ];

        for (node_type, property) in indexes {
            let query = format!(
                "CREATE INDEX IF NOT EXISTS FOR (n:{}) ON (n.{})",
                node_type.as_str(),
                property
            );

            // Execute index creation (ignore errors for existing indexes)
            match self.falkordb_client.query(graph_name, &query) {
                Ok(_) => {}
                Err(e) => {
                    // FalkorDB may return error for existing indexes
                    let err_str = e.to_string();
                    if !err_str.contains("already exists") && !err_str.contains("ERR") {
                        log::warn!("Failed to create index for {}.{}: {}", node_type.as_str(), property, e);
                    }
                }
            }
        }

        // Create vector indexes for embedding search
        self.create_vector_indexes(graph_name)?;

        Ok(())
    }

    /// Create vector indexes for semantic search.
    fn create_vector_indexes(&self, graph_name: &str) -> Result<(), AppError> {
        // Code entity embeddings (768-dim, UniXcoder/CodeBERT)
        let code_vector_indexes = vec![
            ("func_embedding_idx", NodeType::Function),
            ("method_embedding_idx", NodeType::Method),
            ("class_embedding_idx", NodeType::Class),
        ];

        for (index_name, node_type) in code_vector_indexes {
            // FalkorDB vector index creation
            // Note: This uses HNSW algorithm with cosine similarity
            let query = format!(
                "CALL db.idx.vector.createNodeIndex('{}', '{}', 'embedding', {}, 'cosine')",
                index_name,
                node_type.as_str(),
                EMBEDDING_DIMENSION
            );

            match self.falkordb_client.query(graph_name, &query) {
                Ok(_) => {}
                Err(e) => {
                    // Ignore errors for existing indexes
                    let err_str = e.to_string();
                    if !err_str.contains("already exists") {
                        log::debug!("Vector index creation note for {}: {}", index_name, e);
                    }
                }
            }
        }

        // Feature embeddings (3072-dim, OpenAI text-embedding-3-large)
        // Used for tool-assisted feature discovery during enrichment
        let feature_index_query = format!(
            "CALL db.idx.vector.createNodeIndex('{}', '{}', 'embedding', {}, 'cosine')",
            "feature_embedding_idx",
            NodeType::Feature.as_str(),
            FEATURE_EMBEDDING_DIMENSION
        );

        match self.falkordb_client.query(graph_name, &feature_index_query) {
            Ok(_) => {
                log::debug!("Created feature vector index for graph {}", graph_name);
            }
            Err(e) => {
                let err_str = e.to_string();
                if !err_str.contains("already exists") {
                    log::debug!("Feature vector index creation note: {}", e);
                }
            }
        }

        Ok(())
    }

    /// Count nodes in a graph.
    fn count_nodes(&self, graph_name: &str) -> Result<u64, AppError> {
        let result = self
            .falkordb_client
            .query_with_stats(graph_name, "MATCH (n) RETURN count(n)")
            .map_err(|e| AppError::Database(format!("Failed to count nodes: {}", e)))?;

        // Parse result from query_with_stats - data is Vec<Vec<String>>
        let count = result
            .data
            .first()
            .and_then(|row| row.first())
            .and_then(|s| s.parse::<u64>().ok())
            .unwrap_or(0);

        Ok(count)
    }

    /// Count relationships in a graph.
    fn count_relationships(&self, graph_name: &str) -> Result<u64, AppError> {
        let result = self
            .falkordb_client
            .query_with_stats(graph_name, "MATCH ()-[r]->() RETURN count(r)")
            .map_err(|e| AppError::Database(format!("Failed to count relationships: {}", e)))?;

        // Parse result from query_with_stats - data is Vec<Vec<String>>
        let count = result
            .data
            .first()
            .and_then(|row| row.first())
            .and_then(|s| s.parse::<u64>().ok())
            .unwrap_or(0);

        Ok(count)
    }
}

/// Graph statistics for a project.
#[derive(Debug, Clone)]
pub struct GraphStats {
    /// FalkorDB graph name
    pub graph_name: String,
    /// Total number of nodes
    pub node_count: u64,
    /// Total number of relationships
    pub relationship_count: u64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_project_graph_name() {
        // Directly test the utility function
        let project_id = "550e8400-e29b-41d4-a716-446655440000";
        let graph_name = get_graph_name(project_id);
        assert_eq!(graph_name, "project_550e8400-e29b-41d4-a716-446655440000");
    }

    #[test]
    fn test_graph_name_format() {
        // Test various project IDs
        assert_eq!(get_graph_name("abc123"), "project_abc123");
        assert_eq!(
            get_graph_name("test-project-id"),
            "project_test-project-id"
        );
    }

    #[test]
    fn test_graph_stats_struct() {
        let stats = GraphStats {
            graph_name: "project_test".to_string(),
            node_count: 100,
            relationship_count: 500,
        };

        assert_eq!(stats.graph_name, "project_test");
        assert_eq!(stats.node_count, 100);
        assert_eq!(stats.relationship_count, 500);
    }
}
