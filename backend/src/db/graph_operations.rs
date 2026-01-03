/// FalkorDB Graph Operations
///
/// This module provides high-level operations for working with the code graph.
use super::falkordb::FalkorDBClient;
use super::graph_schema::*;
use redis::RedisError;

pub struct GraphOperations {
    client: FalkorDBClient,
}

impl GraphOperations {
    pub fn new(client: FalkorDBClient) -> Self {
        GraphOperations { client }
    }

    /// Initialize a new project graph with indexes
    pub fn initialize_project_graph(&self, project_id: &str) -> Result<(), RedisError> {
        let graph_name = get_graph_name(project_id);

        // Create the graph
        self.client.create_graph(&graph_name)?;

        // Create indexes for common lookups
        self.create_qualified_name_indexes(&graph_name)?;

        // Create vector indexes for embeddings
        self.create_vector_indexes(&graph_name)?;

        // Create indexes for enrichment queries (Phase 4.2)
        self.create_enrichment_indexes(&graph_name)?;

        log::info!("Initialized graph for project: {}", project_id);
        Ok(())
    }

    /// Create indexes on qualified_name for all node types
    fn create_qualified_name_indexes(&self, graph_name: &str) -> Result<(), RedisError> {
        let node_types = vec![
            NodeType::Project,
            NodeType::Package,
            NodeType::Folder,
            NodeType::File,
            NodeType::Module,
            NodeType::Class,
            NodeType::Interface,
            NodeType::Enum,
            NodeType::Type,
            NodeType::Function,
            NodeType::Method,
            NodeType::Constructor,
            NodeType::ExternalPackage,
        ];

        for node_type in node_types {
            let query = create_node_index_query(&node_type, "qualified_name");
            // Note: FalkorDB may automatically create indexes, so we ignore errors
            let _ = self.client.query(graph_name, &query);
        }

        // Create Feature-specific indexes (Feature uses 'code' instead of 'qualified_name')
        let feature_code_index = format!(
            "CREATE INDEX FOR (n:{}) ON (n.code)",
            NodeType::Feature.as_str()
        );
        let _ = self.client.query(graph_name, &feature_code_index);

        // Create composite index for tenant_id + code (unique constraint)
        let feature_composite_index = format!(
            "CREATE INDEX FOR (n:{}) ON (n.tenant_id, n.code)",
            NodeType::Feature.as_str()
        );
        let _ = self.client.query(graph_name, &feature_composite_index);

        // Create index on criticality for Feature nodes
        let feature_criticality_index = format!(
            "CREATE INDEX FOR (n:{}) ON (n.criticality)",
            NodeType::Feature.as_str()
        );
        let _ = self.client.query(graph_name, &feature_criticality_index);

        Ok(())
    }

    /// Create vector indexes for code entities (Function, Class, Module)
    fn create_vector_indexes(&self, graph_name: &str) -> Result<(), RedisError> {
        let dimension = 768; // UniXcoder/CodeBERT embedding dimension
        let similarity = "cosine"; // Cosine similarity for vector search

        // Create vector index for Functions
        let func_query = create_vector_index_query(
            "func_embeddings",
            &NodeType::Function,
            dimension,
            similarity,
        );
        let _ = self.client.query(graph_name, &func_query);

        // Create vector index for Methods
        let method_query = create_vector_index_query(
            "method_embeddings",
            &NodeType::Method,
            dimension,
            similarity,
        );
        let _ = self.client.query(graph_name, &method_query);

        // Create vector index for Classes
        let class_query =
            create_vector_index_query("class_embeddings", &NodeType::Class, dimension, similarity);
        let _ = self.client.query(graph_name, &class_query);

        // Create vector index for Modules
        let module_query = create_vector_index_query(
            "module_embeddings",
            &NodeType::Module,
            dimension,
            similarity,
        );
        let _ = self.client.query(graph_name, &module_query);

        // Create vector index for CodeChunk nodes (1024-dim voyage-code-3)
        let code_chunk_dimension = 1024; // voyage-code-3 embedding dimension
        let code_chunk_query = create_vector_index_query(
            "code_chunk_embeddings",
            &NodeType::CodeChunk,
            code_chunk_dimension,
            similarity,
        );
        let _ = self.client.query(graph_name, &code_chunk_query);

        // Create vector index for SummaryChunk nodes (1024-dim voyage-3.5)
        let summary_chunk_query = create_vector_index_query(
            "summary_chunk_embeddings",
            &NodeType::SummaryChunk,
            code_chunk_dimension, // Same 1024-dim as voyage-3.5
            similarity,
        );
        let _ = self.client.query(graph_name, &summary_chunk_query);

        log::info!("Created vector indexes for graph: {}", graph_name);
        Ok(())
    }

    /// Create indexes for enrichment queries (Phase 4.2)
    ///
    /// These indexes optimize:
    /// - Querying unenriched entities (custom_enriched = false)
    /// - Classification-based filtering (node_classification)
    /// - DynamicNode type queries (node_type)
    fn create_enrichment_indexes(&self, graph_name: &str) -> Result<(), RedisError> {
        let enrichable_types = vec![
            NodeType::Class,
            NodeType::Method,
            NodeType::Function,
            NodeType::Module,
        ];

        // Index for custom_enriched property (used to find unenriched entities)
        for node_type in &enrichable_types {
            let query = format!(
                "CREATE INDEX FOR (n:{}) ON (n.custom_enriched)",
                node_type.as_str()
            );
            let _ = self.client.query(graph_name, &query);
        }

        // Index for node_classifications property (used for classification-based queries)
        for node_type in &enrichable_types {
            let query = format!(
                "CREATE INDEX FOR (n:{}) ON (n.node_classifications)",
                node_type.as_str()
            );
            let _ = self.client.query(graph_name, &query);
        }

        // Index for DynamicNode.dynamic_type (used in edge rule queries)
        // Note: Removed redundant node_type index - only dynamic_type is used
        let dynamic_node_indexes = vec![
            "CREATE INDEX FOR (n:DynamicNode) ON (n.dynamic_type)",
            "CREATE INDEX FOR (n:DynamicNode) ON (n.qualified_name)",
            "CREATE INDEX FOR (n:DynamicNode) ON (n.file_path)",
        ];
        for query in dynamic_node_indexes {
            let _ = self.client.query(graph_name, query);
        }

        // Index for file_path (used for location-based queries)
        for node_type in &enrichable_types {
            let query = format!(
                "CREATE INDEX FOR (n:{}) ON (n.file_path)",
                node_type.as_str()
            );
            let _ = self.client.query(graph_name, &query);
        }

        // Index for feature_code (used for BELONGS_TO_FEATURE queries)
        for node_type in &enrichable_types {
            let query = format!(
                "CREATE INDEX FOR (n:{}) ON (n.feature_code)",
                node_type.as_str()
            );
            let _ = self.client.query(graph_name, &query);
        }

        log::info!("Created enrichment indexes for graph: {}", graph_name);
        Ok(())
    }

    /// Delete a project graph
    pub fn delete_project_graph(&self, project_id: &str) -> Result<(), RedisError> {
        let graph_name = get_graph_name(project_id);
        self.client.delete_graph(&graph_name)?;
        log::info!("Deleted graph for project: {}", project_id);
        Ok(())
    }

    /// Migrate existing graph data for enrichment fixes (Phase 5.3)
    ///
    /// This function performs the following migrations:
    /// 1. Adds secondary labels to DynamicNode based on dynamic_type
    /// 2. Adds node_type property to DynamicNode if missing
    /// 3. Updates file_path on Class/Method from Module if empty
    /// 4. Creates enrichment indexes if they don't exist
    ///
    /// Returns (nodes_updated, errors)
    pub fn migrate_enrichment_data(&self, project_id: &str) -> Result<MigrationResult, RedisError> {
        let graph_name = get_graph_name(project_id);
        let mut result = MigrationResult::default();

        log::info!("Starting enrichment data migration for graph: {}", graph_name);

        // 1. Add View label to DynamicNode where dynamic_type = 'View'
        let add_view_label = r#"
            MATCH (n:DynamicNode)
            WHERE n.dynamic_type = 'View' AND NOT n:View
            SET n:View
            RETURN count(n) as updated
        "#;
        if let Ok(query_result) = self.client.query_with_stats(&graph_name, add_view_label) {
            if let Some(count) = query_result.data.get(1).and_then(|row| row.first()).and_then(|s| s.parse::<usize>().ok()) {
                result.dynamic_nodes_updated += count;
                log::info!("Added View label to {} DynamicNode nodes", count);
            }
        }

        // 2. Add node_type property to DynamicNode if missing
        let add_node_type = r#"
            MATCH (n:DynamicNode)
            WHERE n.node_type IS NULL AND n.dynamic_type IS NOT NULL
            SET n.node_type = n.dynamic_type
            RETURN count(n) as updated
        "#;
        if let Ok(query_result) = self.client.query_with_stats(&graph_name, add_node_type) {
            if let Some(count) = query_result.data.get(1).and_then(|row| row.first()).and_then(|s| s.parse::<usize>().ok()) {
                result.dynamic_nodes_updated += count;
                log::info!("Added node_type to {} DynamicNode nodes", count);
            }
        }

        // 3. Update file_path on Class nodes from Module (if empty)
        // Schema V2: Using DefinitionNode with definition_type property
        let update_class_file_path = r#"
            MATCH (m:DefinitionNode {definition_type: 'Module'})-[:CONTAINS_CLASS]->(c:DefinitionNode {definition_type: 'Class'})
            WHERE (c.file_path IS NULL OR c.file_path = '') AND m.file_path IS NOT NULL
            SET c.file_path = m.file_path
            RETURN count(c) as updated
        "#;
        if let Ok(query_result) = self.client.query_with_stats(&graph_name, update_class_file_path) {
            if let Some(count) = query_result.data.get(1).and_then(|row| row.first()).and_then(|s| s.parse::<usize>().ok()) {
                result.classes_updated += count;
                log::info!("Updated file_path on {} Class nodes", count);
            }
        }

        // Alternative approach: Get file_path from DEFINES relationship
        // Schema V2: Using DefinitionNode with definition_type property
        let update_class_from_defines = r#"
            MATCH (m:DefinitionNode {definition_type: 'Module'})-[:DEFINES]->(c:DefinitionNode {definition_type: 'Class'})
            WHERE (c.file_path IS NULL OR c.file_path = '') AND m.file_path IS NOT NULL
            SET c.file_path = m.file_path
            RETURN count(c) as updated
        "#;
        if let Ok(query_result) = self.client.query_with_stats(&graph_name, update_class_from_defines) {
            if let Some(count) = query_result.data.get(1).and_then(|row| row.first()).and_then(|s| s.parse::<usize>().ok()) {
                result.classes_updated += count;
                log::info!("Updated file_path on {} Class nodes via DEFINES", count);
            }
        }

        // 4. Update file_path on Method nodes from Class or Module
        // Schema V2: Using DefinitionNode with definition_type property
        let update_method_file_path = r#"
            MATCH (c:DefinitionNode {definition_type: 'Class'})-[:DEFINES_METHOD]->(m:DefinitionNode {definition_type: 'Method'})
            WHERE (m.file_path IS NULL OR m.file_path = '') AND c.file_path IS NOT NULL
            SET m.file_path = c.file_path
            RETURN count(m) as updated
        "#;
        if let Ok(query_result) = self.client.query_with_stats(&graph_name, update_method_file_path) {
            if let Some(count) = query_result.data.get(1).and_then(|row| row.first()).and_then(|s| s.parse::<usize>().ok()) {
                result.methods_updated += count;
                log::info!("Updated file_path on {} Method nodes", count);
            }
        }

        // 5. Create enrichment indexes
        if let Err(e) = self.create_enrichment_indexes(&graph_name) {
            result.errors.push(format!("Failed to create enrichment indexes: {}", e));
        } else {
            result.indexes_created = true;
        }

        log::info!(
            "Enrichment migration completed: {} DynamicNode, {} Class, {} Method updated",
            result.dynamic_nodes_updated,
            result.classes_updated,
            result.methods_updated
        );

        Ok(result)
    }

    /// Create a node in the graph
    pub fn create_node(
        &self,
        graph_name: &str,
        node_type: &NodeType,
        properties: &str,
    ) -> Result<(), RedisError> {
        let query = format!(
            "CREATE (n:{} {})",
            node_type.as_str(),
            properties
        );
        self.client.query(graph_name, &query)?;
        Ok(())
    }

    /// Create a relationship between two nodes
    pub fn create_relationship(
        &self,
        graph_name: &str,
        from_qname: &str,
        relationship_type: &RelationshipType,
        to_qname: &str,
        properties: Option<&str>,
    ) -> Result<(), RedisError> {
        let props = properties.unwrap_or("");
        let query = format!(
            "MATCH (a {{qualified_name: '{}'}}), (b {{qualified_name: '{}'}}) CREATE (a)-[:{}{}]->(b)",
            from_qname,
            relationship_type.as_str(),
            props,
            to_qname
        );
        self.client.query(graph_name, &query)?;
        Ok(())
    }

    /// Query nodes by qualified name
    pub fn get_node_by_qualified_name(
        &self,
        graph_name: &str,
        qualified_name: &str,
    ) -> Result<redis::Value, RedisError> {
        let query = format!(
            "MATCH (n {{qualified_name: '{}'}}) RETURN n",
            qualified_name
        );
        self.client.query(graph_name, &query)
    }

    /// Vector similarity search
    pub fn vector_search(
        &self,
        graph_name: &str,
        node_type: &NodeType,
        embedding: &[f32],
        limit: usize,
    ) -> Result<redis::Value, RedisError> {
        let index_name = match node_type {
            NodeType::Function => "func_embeddings",
            NodeType::Method => "method_embeddings",
            NodeType::Class => "class_embeddings",
            NodeType::Module => "module_embeddings",
            NodeType::CodeChunk => "code_chunk_embeddings",
            NodeType::SummaryChunk => "summary_chunk_embeddings",
            _ => return Err(RedisError::from((redis::ErrorKind::TypeError, "Unsupported node type for vector search"))),
        };

        // Convert embedding vector to string
        let embedding_str = embedding
            .iter()
            .map(|f| f.to_string())
            .collect::<Vec<_>>()
            .join(",");

        let query = format!(
            "CALL db.idx.vector.queryNodes('{}', [{}]) YIELD node RETURN node LIMIT {}",
            index_name, embedding_str, limit
        );

        self.client.query(graph_name, &query)
    }

    /// Get all nodes of a specific type
    /// Schema V2: Code entity types (Class, Method, Function, Module, etc.) use DefinitionNode with definition_type
    pub fn get_nodes_by_type(
        &self,
        graph_name: &str,
        node_type: &NodeType,
        limit: Option<usize>,
    ) -> Result<redis::Value, RedisError> {
        let limit_clause = limit.map(|l| format!(" LIMIT {}", l)).unwrap_or_default();
        // Schema V2: Use DefinitionNode with definition_type for code entity types
        let query = if node_type.is_code_entity() {
            format!(
                "MATCH (n:DefinitionNode {{definition_type: '{}'}}) RETURN n{}",
                node_type.as_str(),
                limit_clause
            )
        } else {
            format!(
                "MATCH (n:{}) RETURN n{}",
                node_type.as_str(),
                limit_clause
            )
        };
        self.client.query(graph_name, &query)
    }

    /// Get call graph for a function
    pub fn get_call_graph(
        &self,
        graph_name: &str,
        function_qname: &str,
        depth: usize,
    ) -> Result<redis::Value, RedisError> {
        let query = format!(
            "MATCH path = (f {{qualified_name: '{}'}})-[:CALLS*1..{}]->(called) RETURN path",
            function_qname, depth
        );
        self.client.query(graph_name, &query)
    }

    /// Get all callers of a function
    pub fn get_callers(
        &self,
        graph_name: &str,
        function_qname: &str,
    ) -> Result<redis::Value, RedisError> {
        let query = format!(
            "MATCH (caller)-[:CALLS]->(f {{qualified_name: '{}'}}) RETURN caller",
            function_qname
        );
        self.client.query(graph_name, &query)
    }

    /// Get class hierarchy
    pub fn get_class_hierarchy(
        &self,
        graph_name: &str,
        class_qname: &str,
    ) -> Result<redis::Value, RedisError> {
        let query = format!(
            "MATCH path = (c {{qualified_name: '{}'}})-[:INHERITS|IMPLEMENTS*]->(parent) RETURN path",
            class_qname
        );
        self.client.query(graph_name, &query)
    }
}

/// Result of enrichment data migration
#[derive(Debug, Default)]
pub struct MigrationResult {
    pub dynamic_nodes_updated: usize,
    pub classes_updated: usize,
    pub methods_updated: usize,
    pub indexes_created: bool,
    pub errors: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore] // Run only when FalkorDB is available
    fn test_initialize_and_delete_graph() {
        let redis_url = "redis://127.0.0.1:6379";
        let client = FalkorDBClient::new(redis_url).unwrap();
        let ops = GraphOperations::new(client);

        let project_id = "test_project_123";

        // Initialize
        let init_result = ops.initialize_project_graph(project_id);
        assert!(init_result.is_ok());

        // Delete
        let delete_result = ops.delete_project_graph(project_id);
        assert!(delete_result.is_ok());
    }
}
