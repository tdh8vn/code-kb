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

        log::info!("Created vector indexes for graph: {}", graph_name);
        Ok(())
    }

    /// Delete a project graph
    pub fn delete_project_graph(&self, project_id: &str) -> Result<(), RedisError> {
        let graph_name = get_graph_name(project_id);
        self.client.delete_graph(&graph_name)?;
        log::info!("Deleted graph for project: {}", project_id);
        Ok(())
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
    pub fn get_nodes_by_type(
        &self,
        graph_name: &str,
        node_type: &NodeType,
        limit: Option<usize>,
    ) -> Result<redis::Value, RedisError> {
        let limit_clause = limit.map(|l| format!(" LIMIT {}", l)).unwrap_or_default();
        let query = format!(
            "MATCH (n:{}) RETURN n{}",
            node_type.as_str(),
            limit_clause
        );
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
