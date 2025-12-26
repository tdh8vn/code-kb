//! FalkorDB Ingestor for batched graph writes.
//!
//! This module provides the `FalkorDBIngestor` which buffers nodes and
//! relationships in memory and flushes them to FalkorDB in configurable
//! batches using Cypher MERGE queries with UNWIND for optimal performance.

use std::collections::HashMap;
use std::sync::RwLock;
use std::thread;
use std::time::Duration;

use log::{debug, error, info, warn};

use crate::db::graph_schema::{NodeType, RelationshipType};
use crate::db::FalkorDBClient;
use crate::parsers::factory::GraphIngestor;

use super::error::{IndexingError, IndexingResult};
use super::property_value::{escape_cypher_string, PropertyValue};

// ============================================================================
// Configuration
// ============================================================================

/// Configuration for the FalkorDB ingestor.
#[derive(Debug, Clone)]
pub struct IngestorConfig {
    /// Maximum number of items to buffer before auto-flushing.
    /// Default: 1000
    pub batch_size: usize,

    /// Maximum number of retry attempts for transient failures.
    /// Default: 3
    pub max_retry_attempts: u32,

    /// Base delay between retries in milliseconds.
    /// Uses exponential backoff: delay * 2^attempt
    /// Default: 100
    pub retry_delay_ms: u64,

    /// Maximum buffer size before forcing flush.
    /// Default: 10000
    pub max_buffer_size: usize,
}

impl Default for IngestorConfig {
    fn default() -> Self {
        Self {
            batch_size: 1000,
            max_retry_attempts: 3,
            retry_delay_ms: 100,
            max_buffer_size: 10000,
        }
    }
}

impl IngestorConfig {
    /// Create config from environment variables.
    ///
    /// Uses FALKORDB_BATCH_SIZE environment variable if set.
    pub fn from_env() -> Self {
        let batch_size = std::env::var("FALKORDB_BATCH_SIZE")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(1000);

        Self {
            batch_size,
            ..Default::default()
        }
    }
}

// ============================================================================
// Buffered Types
// ============================================================================

/// A buffered node waiting to be flushed to FalkorDB.
#[derive(Debug, Clone)]
pub struct BufferedNode {
    /// The type of node (Function, Class, etc.)
    pub node_type: NodeType,
    /// Properties for the node
    pub properties: HashMap<String, PropertyValue>,
}

/// A buffered relationship waiting to be flushed to FalkorDB.
#[derive(Debug, Clone)]
pub struct BufferedRelationship {
    /// Qualified name of the source node
    pub from_qn: String,
    /// Type of relationship (CALLS, DEFINES, etc.)
    pub rel_type: RelationshipType,
    /// Qualified name of the target node
    pub to_qn: String,
    /// Optional properties for the relationship
    pub properties: Option<HashMap<String, PropertyValue>>,
}

/// Statistics for ingestor operations.
#[derive(Debug, Default, Clone)]
pub struct IngestorStats {
    /// Total number of nodes flushed to database
    pub nodes_flushed: u64,
    /// Total number of relationships flushed to database
    pub relationships_flushed: u64,
    /// Number of flush operations performed
    pub flush_count: u32,
    /// Total time spent flushing (in milliseconds)
    pub total_flush_time_ms: u64,
    /// Number of errors encountered
    pub error_count: u32,
    /// Number of retries performed
    pub retry_count: u32,
}

// ============================================================================
// FalkorDB Ingestor
// ============================================================================

/// Batching ingestor for FalkorDB graph writes.
///
/// Buffers nodes and relationships in memory and flushes them in batches
/// to FalkorDB using efficient UNWIND MERGE queries.
///
/// # Thread Safety
///
/// The ingestor uses RwLock for internal state, making it safe to use
/// from multiple threads. However, flush operations should ideally be
/// coordinated to avoid concurrent flushes.
///
/// # Example
///
/// ```rust,ignore
/// let config = IngestorConfig::default();
/// let ingestor = FalkorDBIngestor::for_project(client, "project_123", config);
///
/// // Add nodes
/// let mut props = HashMap::new();
/// props.insert("name".to_string(), PropertyValue::String("my_func".to_string()));
/// props.insert("qualified_name".to_string(), PropertyValue::String("pkg.module.my_func".to_string()));
/// ingestor.add_node(NodeType::Function, props);
///
/// // Add relationships
/// ingestor.add_relationship("pkg.module.caller", RelationshipType::Calls, "pkg.module.callee", None);
///
/// // Flush to database
/// ingestor.flush_all()?;
/// ```
pub struct FalkorDBIngestor {
    /// FalkorDB client for database operations
    client: FalkorDBClient,
    /// Graph name (project_{project_id})
    graph_name: String,
    /// Configuration
    config: IngestorConfig,
    /// Buffer for nodes
    node_buffer: RwLock<Vec<BufferedNode>>,
    /// Buffer for relationships
    relationship_buffer: RwLock<Vec<BufferedRelationship>>,
    /// Statistics
    stats: RwLock<IngestorStats>,
}

impl FalkorDBIngestor {
    /// Create a new ingestor for a specific project.
    ///
    /// # Arguments
    ///
    /// * `client` - FalkorDB client for database operations
    /// * `project_id` - Project ID (used to create graph name: project_{id})
    /// * `config` - Ingestor configuration
    pub fn for_project(client: FalkorDBClient, project_id: &str, config: IngestorConfig) -> Self {
        let graph_name = format!("project_{}", project_id);
        info!("Creating FalkorDBIngestor for graph: {}", graph_name);

        Self {
            client,
            graph_name,
            config,
            node_buffer: RwLock::new(Vec::new()),
            relationship_buffer: RwLock::new(Vec::new()),
            stats: RwLock::new(IngestorStats::default()),
        }
    }

    /// Create a new ingestor with a custom graph name.
    pub fn with_graph_name(client: FalkorDBClient, graph_name: String, config: IngestorConfig) -> Self {
        Self {
            client,
            graph_name,
            config,
            node_buffer: RwLock::new(Vec::new()),
            relationship_buffer: RwLock::new(Vec::new()),
            stats: RwLock::new(IngestorStats::default()),
        }
    }

    /// Get the graph name.
    pub fn graph_name(&self) -> &str {
        &self.graph_name
    }

    /// Get current statistics.
    pub fn stats(&self) -> IngestorStats {
        self.stats.read().unwrap().clone()
    }

    /// Get the number of buffered nodes.
    pub fn buffered_nodes_count(&self) -> usize {
        self.node_buffer.read().unwrap().len()
    }

    /// Get the number of buffered relationships.
    pub fn buffered_relationships_count(&self) -> usize {
        self.relationship_buffer.read().unwrap().len()
    }

    /// Initialize the graph (create if needed with indexes).
    pub fn initialize_graph(&self) -> IndexingResult<()> {
        info!("Initializing graph: {}", self.graph_name);

        // Create graph with a simple query
        self.client
            .create_graph(&self.graph_name)
            .map_err(|e| IndexingError::connection_error(e.to_string()))?;

        // Create indexes for common lookups
        let index_queries = vec![
            "CREATE INDEX FOR (n:Function) ON (n.qualified_name)",
            "CREATE INDEX FOR (n:Class) ON (n.qualified_name)",
            "CREATE INDEX FOR (n:Method) ON (n.qualified_name)",
            "CREATE INDEX FOR (n:Module) ON (n.qualified_name)",
            "CREATE INDEX FOR (n:Package) ON (n.qualified_name)",
            "CREATE INDEX FOR (n:File) ON (n.path)",
        ];

        for query in index_queries {
            // Ignore errors for already existing indexes
            let _ = self.client.query(&self.graph_name, query);
        }

        Ok(())
    }

    // ========================================================================
    // Node Operations
    // ========================================================================

    /// Add a node to the buffer.
    ///
    /// Auto-flushes if the buffer reaches the configured batch size.
    pub fn add_node_typed(
        &self,
        node_type: NodeType,
        properties: HashMap<String, PropertyValue>,
    ) -> IndexingResult<()> {
        {
            let mut buffer = self.node_buffer.write().unwrap();
            buffer.push(BufferedNode {
                node_type,
                properties,
            });

            // Check if we need to auto-flush
            if buffer.len() >= self.config.batch_size {
                drop(buffer); // Release lock before flushing
                debug!("Auto-flushing nodes (batch size reached)");
                return self.flush_nodes();
            }
        }
        Ok(())
    }

    /// Flush all buffered nodes to FalkorDB.
    pub fn flush_nodes(&self) -> IndexingResult<()> {
        let nodes = {
            let mut buffer = self.node_buffer.write().unwrap();
            std::mem::take(&mut *buffer)
        };

        if nodes.is_empty() {
            return Ok(());
        }

        let start_time = std::time::Instant::now();
        let node_count = nodes.len();
        debug!("Flushing {} nodes to graph {}", node_count, self.graph_name);

        // Group nodes by type for efficient MERGE
        let mut by_type: HashMap<NodeType, Vec<&BufferedNode>> = HashMap::new();
        for node in &nodes {
            by_type
                .entry(node.node_type.clone())
                .or_default()
                .push(node);
        }

        // Flush each type group
        for (node_type, type_nodes) in by_type {
            self.flush_node_batch(&node_type, &type_nodes)?;
        }

        // Update stats
        let elapsed_ms = start_time.elapsed().as_millis() as u64;
        {
            let mut stats = self.stats.write().unwrap();
            stats.nodes_flushed += node_count as u64;
            stats.flush_count += 1;
            stats.total_flush_time_ms += elapsed_ms;
        }

        info!(
            "Flushed {} nodes in {}ms",
            node_count, elapsed_ms
        );

        Ok(())
    }

    /// Flush a batch of nodes of the same type.
    fn flush_node_batch(&self, node_type: &NodeType, nodes: &[&BufferedNode]) -> IndexingResult<()> {
        if nodes.is_empty() {
            return Ok(());
        }

        let query = build_node_merge_query(node_type, nodes);
        self.execute_with_retry(&query)
    }

    // ========================================================================
    // Relationship Operations
    // ========================================================================

    /// Add a relationship to the buffer.
    ///
    /// Auto-flushes if the buffer reaches the configured batch size.
    pub fn add_relationship_typed(
        &self,
        from_qn: &str,
        rel_type: RelationshipType,
        to_qn: &str,
        properties: Option<HashMap<String, PropertyValue>>,
    ) -> IndexingResult<()> {
        {
            let mut buffer = self.relationship_buffer.write().unwrap();
            buffer.push(BufferedRelationship {
                from_qn: from_qn.to_string(),
                rel_type,
                to_qn: to_qn.to_string(),
                properties,
            });

            // Check if we need to auto-flush
            if buffer.len() >= self.config.batch_size {
                drop(buffer); // Release lock before flushing
                debug!("Auto-flushing relationships (batch size reached)");
                return self.flush_relationships();
            }
        }
        Ok(())
    }

    /// Flush all buffered relationships to FalkorDB.
    pub fn flush_relationships(&self) -> IndexingResult<()> {
        let relationships = {
            let mut buffer = self.relationship_buffer.write().unwrap();
            std::mem::take(&mut *buffer)
        };

        if relationships.is_empty() {
            return Ok(());
        }

        let start_time = std::time::Instant::now();
        let rel_count = relationships.len();
        debug!(
            "Flushing {} relationships to graph {}",
            rel_count, self.graph_name
        );

        // Group relationships by type for efficient MERGE
        let mut by_type: HashMap<RelationshipType, Vec<&BufferedRelationship>> = HashMap::new();
        for rel in &relationships {
            by_type.entry(rel.rel_type.clone()).or_default().push(rel);
        }

        // Flush each type group
        for (rel_type, type_rels) in by_type {
            self.flush_relationship_batch(&rel_type, &type_rels)?;
        }

        // Update stats
        let elapsed_ms = start_time.elapsed().as_millis() as u64;
        {
            let mut stats = self.stats.write().unwrap();
            stats.relationships_flushed += rel_count as u64;
            stats.flush_count += 1;
            stats.total_flush_time_ms += elapsed_ms;
        }

        info!(
            "Flushed {} relationships in {}ms",
            rel_count, elapsed_ms
        );

        Ok(())
    }

    /// Flush a batch of relationships of the same type.
    fn flush_relationship_batch(
        &self,
        rel_type: &RelationshipType,
        relationships: &[&BufferedRelationship],
    ) -> IndexingResult<()> {
        if relationships.is_empty() {
            return Ok(());
        }

        let query = build_relationship_merge_query(rel_type, relationships);
        self.execute_with_retry(&query)
    }

    // ========================================================================
    // Combined Operations
    // ========================================================================

    /// Flush all buffered data to FalkorDB.
    ///
    /// Flushes nodes first, then relationships (to ensure nodes exist).
    pub fn flush_all(&self) -> IndexingResult<()> {
        // Flush nodes first (relationships depend on them)
        self.flush_nodes()?;
        // Then flush relationships
        self.flush_relationships()?;
        Ok(())
    }

    /// Clear all buffers without flushing.
    pub fn clear_buffers(&self) {
        self.node_buffer.write().unwrap().clear();
        self.relationship_buffer.write().unwrap().clear();
    }

    // ========================================================================
    // Delete Operations (for real-time updates)
    // ========================================================================

    /// Delete all nodes and relationships where the qualified_name starts with the given prefix.
    ///
    /// This is used when a file is removed or modified to clean up stale data.
    /// Deletes:
    /// 1. Module node with matching qualified_name
    /// 2. All Function/Class/Method nodes under that module
    /// 3. All CALLS relationships where caller or callee matches the prefix
    /// 4. All DEFINES/DEFINES_METHOD relationships from the module
    ///
    /// # Arguments
    /// * `qn_prefix` - Qualified name prefix (e.g., "project.module" removes project.module.*)
    pub fn delete_by_qualified_name_prefix(&self, qn_prefix: &str) -> IndexingResult<()> {
        info!("Deleting nodes and relationships with prefix: {}", qn_prefix);

        // First, delete relationships involving nodes with this prefix
        // Delete CALLS relationships where either side matches
        let delete_calls_query = format!(
            r#"
            MATCH (a)-[r:CALLS]->(b)
            WHERE a.qualified_name STARTS WITH '{}' OR b.qualified_name STARTS WITH '{}'
            DELETE r
            "#,
            escape_cypher_string(qn_prefix),
            escape_cypher_string(qn_prefix)
        );
        self.execute_with_retry(&delete_calls_query)?;

        // Delete DEFINES/DEFINES_METHOD relationships from this module
        let delete_defines_query = format!(
            r#"
            MATCH (m)-[r:DEFINES|DEFINES_METHOD]->(n)
            WHERE m.qualified_name STARTS WITH '{}'
            DELETE r
            "#,
            escape_cypher_string(qn_prefix)
        );
        self.execute_with_retry(&delete_defines_query)?;

        // Delete INHERITS/IMPLEMENTS relationships involving this module's classes
        let delete_inheritance_query = format!(
            r#"
            MATCH (a)-[r:INHERITS|IMPLEMENTS]->(b)
            WHERE a.qualified_name STARTS WITH '{}' OR b.qualified_name STARTS WITH '{}'
            DELETE r
            "#,
            escape_cypher_string(qn_prefix),
            escape_cypher_string(qn_prefix)
        );
        self.execute_with_retry(&delete_inheritance_query)?;

        // Delete IMPORTS relationships from this module
        let delete_imports_query = format!(
            r#"
            MATCH (m)-[r:IMPORTS]->(n)
            WHERE m.qualified_name STARTS WITH '{}'
            DELETE r
            "#,
            escape_cypher_string(qn_prefix)
        );
        self.execute_with_retry(&delete_imports_query)?;

        // Now delete the nodes themselves (Functions, Classes, Methods, Module)
        let delete_nodes_query = format!(
            r#"
            MATCH (n)
            WHERE n.qualified_name STARTS WITH '{}'
            DETACH DELETE n
            "#,
            escape_cypher_string(qn_prefix)
        );
        self.execute_with_retry(&delete_nodes_query)?;

        info!("Deleted all entities with prefix: {}", qn_prefix);
        Ok(())
    }

    /// Delete a specific node by its qualified name.
    ///
    /// Also deletes all relationships connected to this node.
    pub fn delete_node(&self, qualified_name: &str) -> IndexingResult<()> {
        let query = format!(
            r#"
            MATCH (n {{qualified_name: '{}'}})
            DETACH DELETE n
            "#,
            escape_cypher_string(qualified_name)
        );
        self.execute_with_retry(&query)
    }

    /// Delete all CALLS relationships for a specific caller.
    ///
    /// Used when re-processing a function to update its calls.
    pub fn delete_calls_from(&self, caller_qn: &str) -> IndexingResult<()> {
        let query = format!(
            r#"
            MATCH (caller {{qualified_name: '{}'}})-[r:CALLS]->()
            DELETE r
            "#,
            escape_cypher_string(caller_qn)
        );
        self.execute_with_retry(&query)
    }

    /// Delete File node by path.
    pub fn delete_file_by_path(&self, file_path: &str) -> IndexingResult<()> {
        let query = format!(
            r#"
            MATCH (f:File {{path: '{}'}})
            DETACH DELETE f
            "#,
            escape_cypher_string(file_path)
        );
        self.execute_with_retry(&query)
    }

    // ========================================================================
    // Retry Logic
    // ========================================================================

    /// Execute a query with retry logic for transient failures.
    fn execute_with_retry(&self, query: &str) -> IndexingResult<()> {
        let mut last_error = None;

        for attempt in 0..self.config.max_retry_attempts {
            match self.client.query(&self.graph_name, query) {
                Ok(_) => return Ok(()),
                Err(e) => {
                    let error = IndexingError::query_error(e.to_string());
                    if !error.is_recoverable() {
                        return Err(error);
                    }

                    warn!(
                        "Query failed (attempt {}/{}): {}",
                        attempt + 1,
                        self.config.max_retry_attempts,
                        e
                    );

                    // Update retry stats
                    {
                        let mut stats = self.stats.write().unwrap();
                        stats.retry_count += 1;
                    }

                    last_error = Some(e);

                    // Exponential backoff
                    if attempt < self.config.max_retry_attempts - 1 {
                        let delay = self.config.retry_delay_ms * (1 << attempt);
                        thread::sleep(Duration::from_millis(delay));
                    }
                }
            }
        }

        // Update error stats
        {
            let mut stats = self.stats.write().unwrap();
            stats.error_count += 1;
        }

        Err(IndexingError::flush_failed(
            self.config.max_retry_attempts,
            last_error.map(|e| e.to_string()).unwrap_or_default(),
        ))
    }
}

// ============================================================================
// GraphIngestor Trait Implementation
// ============================================================================

impl GraphIngestor for FalkorDBIngestor {
    fn add_node(&self, node_type: &str, properties: HashMap<String, String>) {
        // Convert node type string to enum
        let node_type = match node_type {
            "Function" => NodeType::Function,
            "Class" => NodeType::Class,
            "Method" => NodeType::Method,
            "Module" => NodeType::Module,
            "Package" => NodeType::Package,
            "Folder" => NodeType::Folder,
            "File" => NodeType::File,
            "Interface" => NodeType::Interface,
            "Enum" => NodeType::Enum,
            "Constructor" => NodeType::Constructor,
            "ExternalPackage" => NodeType::ExternalPackage,
            "Project" => NodeType::Project,
            _ => {
                error!("Unknown node type: {}", node_type);
                return;
            }
        };

        // Convert String properties to PropertyValue
        let props: HashMap<String, PropertyValue> = properties
            .into_iter()
            .map(|(k, v)| (k, PropertyValue::String(v)))
            .collect();

        if let Err(e) = self.add_node_typed(node_type, props) {
            error!("Failed to add node: {}", e);
        }
    }

    fn add_relationship(&self, from: &str, rel_type: &str, to: &str) {
        // Convert relationship type string to enum
        let rel_type = match rel_type {
            "CALLS" => RelationshipType::Calls,
            "DEFINES" => RelationshipType::Defines,
            "DEFINES_METHOD" => RelationshipType::DefinesMethod,
            "INHERITS" => RelationshipType::Inherits,
            "IMPLEMENTS" => RelationshipType::Implements,
            "IMPORTS" => RelationshipType::Imports,
            "EXPORTS" => RelationshipType::Exports,
            "DEPENDS_ON_EXTERNAL" => RelationshipType::DependsOnExternal,
            "CONTAINS_PACKAGE" => RelationshipType::ContainsPackage,
            "CONTAINS_FOLDER" => RelationshipType::ContainsFolder,
            "CONTAINS_FILE" => RelationshipType::ContainsFile,
            "CONTAINS_MODULE" => RelationshipType::ContainsModule,
            "BELONGS_TO_MODULE" => RelationshipType::BelongsToModule,
            "OVERRIDES" => RelationshipType::Overrides,
            "USES_TYPE" => RelationshipType::UsesType,
            "RETURNS_TYPE" => RelationshipType::ReturnsType,
            "DEPENDS_ON" => RelationshipType::DependsOn,
            // File-to-File relationships (File Enrichment Feature)
            "FILE_DIRECT_MATCH" => RelationshipType::FileDirectMatch,
            "FILE_PARTIAL_MATCH" => RelationshipType::FilePartialMatch,
            "FILE_REFERENCES" => RelationshipType::FileReferences,
            "FILE_UTILITY" => RelationshipType::FileUtility,
            _ => {
                error!("Unknown relationship type: {}", rel_type);
                return;
            }
        };

        if let Err(e) = self.add_relationship_typed(from, rel_type, to, None) {
            error!("Failed to add relationship: {}", e);
        }
    }

    fn flush(&self) -> Result<(), String> {
        self.flush_all().map_err(|e| e.to_string())
    }
}

// ============================================================================
// Query Builders
// ============================================================================

/// Build a MERGE query for a batch of nodes of the same type.
fn build_node_merge_query(node_type: &NodeType, nodes: &[&BufferedNode]) -> String {
    if nodes.is_empty() {
        return String::new();
    }

    let label = node_type.as_str();

    // Build the list of node data
    let node_data: Vec<String> = nodes
        .iter()
        .map(|node| {
            let props: Vec<String> = node
                .properties
                .iter()
                .map(|(k, v)| format!("{}: {}", k, v.to_cypher()))
                .collect();
            format!("{{{}}}", props.join(", "))
        })
        .collect();

    // Build UNWIND MERGE query
    // Note: qualified_name is the unique key for MERGE
    format!(
        "UNWIND [{}] AS props \
         MERGE (n:{} {{qualified_name: props.qualified_name}}) \
         SET n += props",
        node_data.join(", "),
        label
    )
}

/// Build a MERGE query for a batch of relationships of the same type.
fn build_relationship_merge_query(
    rel_type: &RelationshipType,
    relationships: &[&BufferedRelationship],
) -> String {
    if relationships.is_empty() {
        return String::new();
    }

    let rel_label = rel_type.as_str();

    // Build the list of relationship data
    let rel_data: Vec<String> = relationships
        .iter()
        .map(|rel| {
            let mut parts = vec![
                format!("from_qn: '{}'", escape_cypher(&rel.from_qn)),
                format!("to_qn: '{}'", escape_cypher(&rel.to_qn)),
            ];

            // Add optional properties
            if let Some(props) = &rel.properties {
                for (k, v) in props {
                    parts.push(format!("{}: {}", k, v.to_cypher()));
                }
            }

            format!("{{{}}}", parts.join(", "))
        })
        .collect();

    // Build UNWIND MATCH MERGE query
    format!(
        "UNWIND [{}] AS rel \
         MATCH (a {{qualified_name: rel.from_qn}}) \
         MATCH (b {{qualified_name: rel.to_qn}}) \
         MERGE (a)-[r:{}]->(b)",
        rel_data.join(", "),
        rel_label
    )
}

/// Escape a string for use in Cypher queries.
fn escape_cypher(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('\'', "\\'")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
}

// ============================================================================
// Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_config_default() {
        let config = IngestorConfig::default();
        assert_eq!(config.batch_size, 1000);
        assert_eq!(config.max_retry_attempts, 3);
        assert_eq!(config.retry_delay_ms, 100);
    }

    #[test]
    fn test_build_node_merge_query() {
        let mut props = HashMap::new();
        props.insert("qualified_name".to_string(), PropertyValue::String("pkg.mod.func".to_string()));
        props.insert("name".to_string(), PropertyValue::String("func".to_string()));
        props.insert("start_line".to_string(), PropertyValue::Integer(10));

        let node = BufferedNode {
            node_type: NodeType::Function,
            properties: props,
        };

        let query = build_node_merge_query(&NodeType::Function, &[&node]);

        assert!(query.contains("UNWIND"));
        assert!(query.contains("MERGE"));
        assert!(query.contains(":Function"));
        assert!(query.contains("qualified_name"));
        assert!(query.contains("pkg.mod.func"));
    }

    #[test]
    fn test_build_relationship_merge_query() {
        let rel = BufferedRelationship {
            from_qn: "pkg.caller".to_string(),
            rel_type: RelationshipType::Calls,
            to_qn: "pkg.callee".to_string(),
            properties: None,
        };

        let query = build_relationship_merge_query(&RelationshipType::Calls, &[&rel]);

        assert!(query.contains("UNWIND"));
        assert!(query.contains("MATCH"));
        assert!(query.contains("MERGE"));
        assert!(query.contains(":CALLS"));
        assert!(query.contains("pkg.caller"));
        assert!(query.contains("pkg.callee"));
    }

    #[test]
    fn test_build_relationship_with_properties() {
        let mut props = HashMap::new();
        props.insert("confidence".to_string(), PropertyValue::Float(0.9));
        props.insert("line_number".to_string(), PropertyValue::Integer(42));

        let rel = BufferedRelationship {
            from_qn: "pkg.caller".to_string(),
            rel_type: RelationshipType::Calls,
            to_qn: "pkg.callee".to_string(),
            properties: Some(props),
        };

        let query = build_relationship_merge_query(&RelationshipType::Calls, &[&rel]);

        assert!(query.contains("confidence"));
        assert!(query.contains("0.9"));
        assert!(query.contains("line_number"));
        assert!(query.contains("42"));
    }

    #[test]
    fn test_escape_cypher() {
        assert_eq!(escape_cypher("hello"), "hello");
        assert_eq!(escape_cypher("it's"), "it\\'s");
        assert_eq!(escape_cypher("line1\nline2"), "line1\\nline2");
        assert_eq!(escape_cypher("path\\to"), "path\\\\to");
    }

    #[test]
    fn test_node_type_to_str_mapping() {
        // Verify our string matching works
        let types = vec![
            ("Function", NodeType::Function),
            ("Class", NodeType::Class),
            ("Method", NodeType::Method),
            ("Module", NodeType::Module),
        ];

        for (str_type, enum_type) in types {
            assert_eq!(enum_type.as_str(), str_type);
        }
    }

    #[test]
    fn test_relationship_type_to_str_mapping() {
        let types = vec![
            ("CALLS", RelationshipType::Calls),
            ("DEFINES", RelationshipType::Defines),
            ("INHERITS", RelationshipType::Inherits),
        ];

        for (str_type, enum_type) in types {
            assert_eq!(enum_type.as_str(), str_type);
        }
    }
}
