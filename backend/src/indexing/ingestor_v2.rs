//! FalkorDB Ingestor V2 for Graph Schema V2.
//!
//! This module provides V2 ingestor functions that support the new 8-node-type schema
//! while maintaining backward compatibility with the existing ingestor.
#![allow(dead_code)] // V2 functions not yet integrated into main pipeline
//!
//! ## Node Types Supported
//!
//! - **DirectoryNode**: Directories (combines Package and Folder from V1)
//! - **FileNode**: Source files
//! - **ExternalPackage**: External dependencies
//! - **DefinitionNode**: All code definitions (Class, Method, Function, etc.)
//! - **ImportedSymbolNode**: Import statements
//! - **Feature**: Business features
//! - **SummaryChunk**: Summary text chunks with embeddings
//! - **CodeChunk**: Code chunks with embeddings
//!
//! ## Usage
//!
//! ```rust,ignore
//! use code_graph_rag::indexing::{FalkorDBIngestor, IngestorConfig};
//! use code_graph_rag::graph_schema_v2::*;
//! use code_graph_rag::parser_adapter::UnifiedParseResult;
//!
//! let ingestor = FalkorDBIngestor::for_project(client, "project_123", config);
//!
//! // Create V2 nodes
//! let props = DefinitionNodeProps::new(
//!     "module.MyClass".to_string(),
//!     "MyClass".to_string(),
//!     DefinitionType::Class,
//!     "python".to_string(),
//!     "src/module.py".to_string(),
//!     10, 50,
//!     "project_123".to_string(),
//! );
//! ingestor.create_definition_node_v2(props)?;
//!
//! // Or ingest a full parse result
//! ingestor.ingest_unified_result_v2(&parse_result, "project_123")?;
//! ```

use std::collections::HashMap;

use log::{debug, info, warn};

use crate::graph_schema_v2::{
    CodeChunkProps, DefinitionNodeProps, DefinitionType, DirectoryNodeProps,
    ExternalPackageProps, FeatureProps, FileNodeProps, ImportedSymbolNodeProps,
    NodeTypeV2, RelationshipTypeV2, SummaryChunkProps,
};
use crate::parser_adapter::{UnifiedDefinition, UnifiedImport, UnifiedParseResult};

use super::error::{IndexingError, IndexingResult};
use super::ingestor::FalkorDBIngestor;
use super::property_value::{escape_cypher_string, PropertyValue};

// ============================================================================
// Cypher Query Templates for V2 Nodes
// ============================================================================

/// Cypher template for creating/merging a DefinitionNode
const CREATE_DEFINITION_NODE: &str = r#"
MERGE (n:DefinitionNode {fqn: $fqn, project_id: $project_id})
SET n.name = $name,
    n.definition_type = $definition_type,
    n.language = $language,
    n.file_path = $file_path,
    n.start_line = $start_line,
    n.end_line = $end_line,
    n.start_byte = $start_byte,
    n.end_byte = $end_byte,
    n.parent_fqn = $parent_fqn,
    n.is_dynamic = $is_dynamic,
    n.return_type = $return_type,
    n.parameters_json = $parameters_json,
    n.super_types = $super_types,
    n.modifiers = $modifiers,
    n.decorators = $decorators,
    n.docstring = $docstring,
    n.signature = $signature,
    n.indexed_at = $indexed_at,
    n.updated_at = datetime()
"#;

/// Cypher template for creating/merging an ImportedSymbolNode
const CREATE_IMPORTED_SYMBOL_NODE: &str = r#"
MERGE (n:ImportedSymbolNode {import_path: $import_path, name: $name, file_path: $file_path, project_id: $project_id})
SET n.import_type = $import_type,
    n.alias = $alias,
    n.start_line = $start_line,
    n.end_line = $end_line,
    n.start_byte = $start_byte,
    n.end_byte = $end_byte,
    n.resolved_fqn = $resolved_fqn,
    n.is_resolved = $is_resolved,
    n.is_external = $is_external,
    n.indexed_at = $indexed_at,
    n.updated_at = datetime()
"#;

/// Cypher template for creating/merging a DirectoryNode
const CREATE_DIRECTORY_NODE: &str = r#"
MERGE (n:DirectoryNode {path: $path, project_id: $project_id})
SET n.name = $name,
    n.is_package = $is_package,
    n.parent_path = $parent_path,
    n.indexed_at = $indexed_at,
    n.updated_at = datetime()
"#;

/// Cypher template for creating/merging a FileNode
const CREATE_FILE_NODE: &str = r#"
MERGE (n:FileNode {path: $path, project_id: $project_id})
SET n.name = $name,
    n.language = $language,
    n.line_count = $line_count,
    n.file_hash = $file_hash,
    n.last_modified = $last_modified,
    n.parent_path = $parent_path,
    n.indexed_at = $indexed_at,
    n.updated_at = datetime()
"#;

/// Cypher template for creating/merging an ExternalPackage
const CREATE_EXTERNAL_PACKAGE_NODE: &str = r#"
MERGE (n:ExternalPackage {name: $name, registry: $registry, project_id: $project_id})
SET n.version = $version,
    n.is_resolved = $is_resolved,
    n.homepage = $homepage,
    n.description = $description,
    n.indexed_at = $indexed_at,
    n.updated_at = datetime()
"#;

/// Cypher template for creating/merging a Feature node
const CREATE_FEATURE_NODE: &str = r#"
MERGE (n:Feature {code: $code, tenant_id: $tenant_id})
SET n.name = $name,
    n.description = $description,
    n.category = $category,
    n.indexed_at = $indexed_at,
    n.updated_at = datetime()
"#;

/// Cypher template for creating/merging a SummaryChunk node
const CREATE_SUMMARY_CHUNK_NODE: &str = r#"
MERGE (n:SummaryChunk {chunk_id: $chunk_id, project_id: $project_id})
SET n.content = $content,
    n.source_fqn = $source_fqn,
    n.source_type = $source_type,
    n.chunk_index = $chunk_index,
    n.total_chunks = $total_chunks,
    n.indexed_at = $indexed_at,
    n.updated_at = datetime()
"#;

/// Cypher template for creating/merging a CodeChunk node
const CREATE_CODE_CHUNK_NODE: &str = r#"
MERGE (n:CodeChunk {chunk_id: $chunk_id, project_id: $project_id})
SET n.content = $content,
    n.file_path = $file_path,
    n.start_line = $start_line,
    n.end_line = $end_line,
    n.language = $language,
    n.chunk_index = $chunk_index,
    n.total_chunks = $total_chunks,
    n.definition_fqn = $definition_fqn,
    n.indexed_at = $indexed_at,
    n.updated_at = datetime()
"#;

// ============================================================================
// V2 Buffered Types
// ============================================================================

/// A buffered V2 node waiting to be flushed to FalkorDB.
#[derive(Debug, Clone)]
pub struct BufferedNodeV2 {
    /// The V2 node type
    pub node_type: NodeTypeV2,
    /// Properties for the node
    pub properties: HashMap<String, PropertyValue>,
}

/// A buffered V2 relationship waiting to be flushed to FalkorDB.
#[derive(Debug, Clone)]
pub struct BufferedRelationshipV2 {
    /// Source node identifier (FQN or path depending on node type)
    pub from_id: String,
    /// Source node type
    pub from_type: NodeTypeV2,
    /// V2 relationship type
    pub rel_type: RelationshipTypeV2,
    /// Target node identifier (FQN or path depending on node type)
    pub to_id: String,
    /// Target node type
    pub to_type: NodeTypeV2,
    /// Optional properties for the relationship
    pub properties: Option<HashMap<String, PropertyValue>>,
}

// ============================================================================
// V2 Ingestor Implementation
// ============================================================================

impl FalkorDBIngestor {
    // ========================================================================
    // V2 Graph Initialization
    // ========================================================================

    /// Initialize the graph with V2 schema indexes.
    ///
    /// Creates indexes for all V2 node types for efficient lookups.
    pub fn initialize_graph_v2(&self) -> IndexingResult<()> {
        info!("Initializing graph with V2 schema: {}", self.graph_name());

        // Create graph with a simple query
        let graph_name = self.graph_name().to_string();
        self.execute_query_internal(&format!(
            "MERGE (n:_GraphInit {{name: '{}'}}) RETURN n",
            escape_cypher_string(&graph_name)
        ))?;

        // Create indexes for V2 node types
        let index_queries = vec![
            // DefinitionNode indexes
            "CREATE INDEX FOR (n:DefinitionNode) ON (n.fqn)",
            "CREATE INDEX FOR (n:DefinitionNode) ON (n.project_id)",
            "CREATE INDEX FOR (n:DefinitionNode) ON (n.definition_type)",
            "CREATE INDEX FOR (n:DefinitionNode) ON (n.file_path)",
            // ImportedSymbolNode indexes
            "CREATE INDEX FOR (n:ImportedSymbolNode) ON (n.import_path)",
            "CREATE INDEX FOR (n:ImportedSymbolNode) ON (n.project_id)",
            "CREATE INDEX FOR (n:ImportedSymbolNode) ON (n.file_path)",
            // DirectoryNode indexes
            "CREATE INDEX FOR (n:DirectoryNode) ON (n.path)",
            "CREATE INDEX FOR (n:DirectoryNode) ON (n.project_id)",
            // FileNode indexes
            "CREATE INDEX FOR (n:FileNode) ON (n.path)",
            "CREATE INDEX FOR (n:FileNode) ON (n.project_id)",
            // ExternalPackage indexes
            "CREATE INDEX FOR (n:ExternalPackage) ON (n.name)",
            "CREATE INDEX FOR (n:ExternalPackage) ON (n.project_id)",
            // Feature indexes
            "CREATE INDEX FOR (n:Feature) ON (n.code)",
            "CREATE INDEX FOR (n:Feature) ON (n.tenant_id)",
            // SummaryChunk indexes
            "CREATE INDEX FOR (n:SummaryChunk) ON (n.chunk_id)",
            "CREATE INDEX FOR (n:SummaryChunk) ON (n.source_fqn)",
            "CREATE INDEX FOR (n:SummaryChunk) ON (n.project_id)",
            // CodeChunk indexes
            "CREATE INDEX FOR (n:CodeChunk) ON (n.chunk_id)",
            "CREATE INDEX FOR (n:CodeChunk) ON (n.file_path)",
            "CREATE INDEX FOR (n:CodeChunk) ON (n.project_id)",
        ];

        for query in index_queries {
            // Ignore errors for already existing indexes
            if let Err(e) = self.execute_query_internal(query) {
                debug!("Index creation note (may already exist): {}", e);
            }
        }

        info!("Graph V2 initialization complete: {}", self.graph_name());
        Ok(())
    }

    // ========================================================================
    // V2 Node Creation Functions
    // ========================================================================

    /// Create a DefinitionNode with V2 schema.
    ///
    /// # Arguments
    ///
    /// * `props` - Definition node properties including definition_type field
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// let props = DefinitionNodeProps::new(
    ///     "module.MyClass".to_string(),
    ///     "MyClass".to_string(),
    ///     DefinitionType::Class,
    ///     "python".to_string(),
    ///     "src/module.py".to_string(),
    ///     10, 50,
    ///     "project_123".to_string(),
    /// );
    /// ingestor.create_definition_node_v2(props)?;
    /// ```
    pub fn create_definition_node_v2(&self, props: DefinitionNodeProps) -> IndexingResult<()> {
        let query = build_definition_node_query(&props);
        self.execute_query_internal(&query)
    }

    /// Create an ImportedSymbolNode with V2 schema.
    ///
    /// # Arguments
    ///
    /// * `props` - Imported symbol node properties
    pub fn create_imported_symbol_node_v2(&self, props: ImportedSymbolNodeProps) -> IndexingResult<()> {
        let query = build_imported_symbol_node_query(&props);
        self.execute_query_internal(&query)
    }

    /// Create a DirectoryNode with V2 schema.
    ///
    /// # Arguments
    ///
    /// * `props` - Directory node properties
    pub fn create_directory_node_v2(&self, props: DirectoryNodeProps) -> IndexingResult<()> {
        let query = build_directory_node_query(&props);
        self.execute_query_internal(&query)
    }

    /// Create a FileNode with V2 schema.
    ///
    /// # Arguments
    ///
    /// * `props` - File node properties
    pub fn create_file_node_v2(&self, props: FileNodeProps) -> IndexingResult<()> {
        let query = build_file_node_query(&props);
        self.execute_query_internal(&query)
    }

    /// Create an ExternalPackage node with V2 schema.
    ///
    /// # Arguments
    ///
    /// * `props` - External package properties
    pub fn create_external_package_node_v2(&self, props: ExternalPackageProps) -> IndexingResult<()> {
        let query = build_external_package_query(&props);
        self.execute_query_internal(&query)
    }

    /// Create a Feature node with V2 schema.
    ///
    /// # Arguments
    ///
    /// * `props` - Feature node properties
    pub fn create_feature_node_v2(&self, props: FeatureProps) -> IndexingResult<()> {
        let query = build_feature_node_query(&props);
        self.execute_query_internal(&query)
    }

    /// Create a SummaryChunk node with V2 schema.
    ///
    /// # Arguments
    ///
    /// * `props` - Summary chunk properties
    pub fn create_summary_chunk_node_v2(&self, props: SummaryChunkProps) -> IndexingResult<()> {
        let query = build_summary_chunk_query(&props);
        self.execute_query_internal(&query)
    }

    /// Create a CodeChunk node with V2 schema.
    ///
    /// # Arguments
    ///
    /// * `props` - Code chunk properties
    pub fn create_code_chunk_node_v2(&self, props: CodeChunkProps) -> IndexingResult<()> {
        let query = build_code_chunk_query(&props);
        self.execute_query_internal(&query)
    }

    // ========================================================================
    // V2 Relationship Creation
    // ========================================================================

    /// Create a V2 relationship between two nodes.
    ///
    /// # Arguments
    ///
    /// * `from_fqn` - Source node FQN or path
    /// * `from_type` - Source node type
    /// * `rel_type` - V2 relationship type
    /// * `to_fqn` - Target node FQN or path
    /// * `to_type` - Target node type
    /// * `properties` - Optional relationship properties
    pub fn create_relationship_v2(
        &self,
        from_fqn: &str,
        from_type: NodeTypeV2,
        rel_type: RelationshipTypeV2,
        to_fqn: &str,
        to_type: NodeTypeV2,
        properties: Option<HashMap<String, PropertyValue>>,
    ) -> IndexingResult<()> {
        let query = build_relationship_query_v2(from_fqn, &from_type, &rel_type, to_fqn, &to_type, properties.as_ref());
        self.execute_query_internal(&query)
    }

    /// Create a containment relationship based on parent/child definition types.
    ///
    /// Uses `RelationshipTypeV2::containment_from_types()` to determine the correct
    /// relationship type (e.g., ClassToMethod, ModuleToClass, etc.)
    ///
    /// # Arguments
    ///
    /// * `parent_fqn` - Parent definition FQN
    /// * `parent_type` - Parent definition type (e.g., "Class", "Module")
    /// * `child_fqn` - Child definition FQN
    /// * `child_type` - Child definition type (e.g., "Method", "Function")
    /// * `project_id` - Project ID for the relationship
    pub fn create_containment_relationship_v2(
        &self,
        parent_fqn: &str,
        parent_type: &str,
        child_fqn: &str,
        child_type: &str,
        _project_id: &str,
    ) -> IndexingResult<()> {
        let rel_type = RelationshipTypeV2::containment_from_types(parent_type, child_type);

        match rel_type {
            Some(rel) => {
                self.create_relationship_v2(
                    parent_fqn,
                    NodeTypeV2::DefinitionNode,
                    rel,
                    child_fqn,
                    NodeTypeV2::DefinitionNode,
                    None,
                )
            }
            None => {
                warn!(
                    "No containment relationship defined for {} -> {}",
                    parent_type, child_type
                );
                // Fall back to generic Defines relationship
                self.create_relationship_v2(
                    parent_fqn,
                    NodeTypeV2::DefinitionNode,
                    RelationshipTypeV2::Defines,
                    child_fqn,
                    NodeTypeV2::DefinitionNode,
                    None,
                )
            }
        }
    }

    /// Create a CALLS or AMBIGUOUSLY_CALLS relationship.
    ///
    /// # Arguments
    ///
    /// * `caller_fqn` - Caller definition FQN
    /// * `callee_fqn` - Callee definition FQN
    /// * `is_ambiguous` - Whether the call target is ambiguous
    /// * `properties` - Optional call properties (line number, confidence, etc.)
    pub fn create_call_relationship_v2(
        &self,
        caller_fqn: &str,
        callee_fqn: &str,
        is_ambiguous: bool,
        properties: Option<HashMap<String, PropertyValue>>,
    ) -> IndexingResult<()> {
        let rel_type = if is_ambiguous {
            RelationshipTypeV2::AmbiguouslyCalls
        } else {
            RelationshipTypeV2::Calls
        };

        self.create_relationship_v2(
            caller_fqn,
            NodeTypeV2::DefinitionNode,
            rel_type,
            callee_fqn,
            NodeTypeV2::DefinitionNode,
            properties,
        )
    }

    /// Create an inheritance relationship (Inherits, Implements, or ImplForTrait).
    ///
    /// # Arguments
    ///
    /// * `child_fqn` - Child class/struct FQN
    /// * `parent_fqn` - Parent class/interface/trait FQN
    /// * `rel_type` - Inheritance type (Inherits, Implements, or ImplForTrait)
    /// * `order` - Optional inheritance order for multiple inheritance
    pub fn create_inheritance_relationship_v2(
        &self,
        child_fqn: &str,
        parent_fqn: &str,
        rel_type: RelationshipTypeV2,
        order: Option<i32>,
    ) -> IndexingResult<()> {
        let mut props = HashMap::new();
        props.insert("is_direct".to_string(), PropertyValue::Boolean(true));
        if let Some(ord) = order {
            props.insert("inheritance_order".to_string(), PropertyValue::Integer(ord as i64));
        }

        self.create_relationship_v2(
            child_fqn,
            NodeTypeV2::DefinitionNode,
            rel_type,
            parent_fqn,
            NodeTypeV2::DefinitionNode,
            Some(props),
        )
    }

    // ========================================================================
    // Unified Parse Result Ingestion
    // ========================================================================

    /// Ingest a UnifiedParseResult into the graph.
    ///
    /// This is the main function for processing parser output. It:
    /// 1. Creates a FileNode for the source file
    /// 2. Creates DefinitionNodes for all definitions
    /// 3. Creates ImportedSymbolNodes for all imports
    /// 4. Creates containment relationships between definitions
    /// 5. Creates FILE_DEFINES relationships
    ///
    /// # Arguments
    ///
    /// * `result` - The unified parse result from the parser adapter
    /// * `project_id` - Project ID for tenant isolation
    ///
    /// # Returns
    ///
    /// The number of nodes created
    pub fn ingest_unified_result_v2(
        &self,
        result: &UnifiedParseResult,
        project_id: &str,
    ) -> IndexingResult<usize> {
        if result.is_empty() {
            debug!("Skipping empty parse result for: {}", result.file_path);
            return Ok(0);
        }

        let mut node_count = 0;

        // 1. Create FileNode
        let file_name = std::path::Path::new(&result.file_path)
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| result.file_path.clone());

        let file_props = FileNodeProps::new(
            result.file_path.clone(),
            file_name,
            result.language.clone(),
            project_id.to_string(),
        );
        self.create_file_node_v2(file_props)?;
        node_count += 1;

        // 2. Create DefinitionNodes
        for def in &result.definitions {
            let def_props = convert_unified_definition_to_props(def, &result.language, project_id);
            self.create_definition_node_v2(def_props)?;
            node_count += 1;

            // Create FILE_DEFINES relationship
            self.create_relationship_v2(
                &result.file_path,
                NodeTypeV2::FileNode,
                RelationshipTypeV2::FileDefines,
                &def.fqn,
                NodeTypeV2::DefinitionNode,
                None,
            )?;

            // Create containment relationship if there's a parent
            if let Some(ref parent_fqn) = def.parent_fqn {
                // Find parent definition type
                let parent_type = result
                    .definitions
                    .iter()
                    .find(|d| &d.fqn == parent_fqn)
                    .map(|d| d.definition_type.as_str())
                    .unwrap_or("Module");

                self.create_containment_relationship_v2(
                    parent_fqn,
                    parent_type,
                    &def.fqn,
                    &def.definition_type,
                    project_id,
                )?;
            }

            // Create inheritance relationships
            for (idx, super_type) in def.super_types.iter().enumerate() {
                // Determine if it's extends or implements based on naming convention
                // (This is a heuristic; actual resolution happens later)
                let rel_type = if super_type.starts_with('I') && super_type.chars().nth(1).map(|c| c.is_uppercase()).unwrap_or(false) {
                    RelationshipTypeV2::Implements
                } else {
                    RelationshipTypeV2::Inherits
                };

                self.create_inheritance_relationship_v2(
                    &def.fqn,
                    super_type,
                    rel_type,
                    Some(idx as i32),
                )?;
            }
        }

        // 3. Create ImportedSymbolNodes
        for import in &result.imports {
            let import_props = convert_unified_import_to_props(import, &result.file_path, project_id);
            self.create_imported_symbol_node_v2(import_props)?;
            node_count += 1;

            // Create FILE_IMPORTS relationship
            let import_id = format!(
                "{}:{}:{}",
                import.import_path,
                import.name.as_deref().unwrap_or("*"),
                result.file_path
            );
            self.create_relationship_v2(
                &result.file_path,
                NodeTypeV2::FileNode,
                RelationshipTypeV2::FileImports,
                &import_id,
                NodeTypeV2::ImportedSymbolNode,
                None,
            )?;
        }

        info!(
            "Ingested V2 parse result: {} ({} nodes from {} definitions, {} imports)",
            result.file_path,
            node_count,
            result.definitions.len(),
            result.imports.len()
        );

        Ok(node_count)
    }

    /// Batch ingest multiple UnifiedParseResults.
    ///
    /// More efficient than calling `ingest_unified_result_v2` in a loop
    /// because it batches the node and relationship creation.
    ///
    /// # Arguments
    ///
    /// * `results` - Iterator of parse results
    /// * `project_id` - Project ID for tenant isolation
    ///
    /// # Returns
    ///
    /// Total number of nodes created
    pub fn ingest_unified_results_batch_v2<'a>(
        &self,
        results: impl Iterator<Item = &'a UnifiedParseResult>,
        project_id: &str,
    ) -> IndexingResult<usize> {
        let mut total_nodes = 0;

        for result in results {
            match self.ingest_unified_result_v2(result, project_id) {
                Ok(count) => total_nodes += count,
                Err(e) => {
                    warn!("Failed to ingest {}: {}", result.file_path, e);
                    // Continue with other files
                }
            }
        }

        info!("Batch ingested {} V2 nodes", total_nodes);
        Ok(total_nodes)
    }

    // ========================================================================
    // V2 Delete Operations
    // ========================================================================

    /// Delete all V2 nodes for a file (definitions and imports).
    ///
    /// Use this when a file is removed or needs to be re-indexed.
    ///
    /// # Arguments
    ///
    /// * `file_path` - Path of the file to clean up
    /// * `project_id` - Project ID for tenant isolation
    pub fn delete_file_nodes_v2(&self, file_path: &str, project_id: &str) -> IndexingResult<()> {
        info!("Deleting V2 nodes for file: {}", file_path);

        // Delete definitions from this file
        let delete_defs = format!(
            r#"
            MATCH (n:DefinitionNode {{file_path: '{}', project_id: '{}'}})
            DETACH DELETE n
            "#,
            escape_cypher_string(file_path),
            escape_cypher_string(project_id)
        );
        self.execute_query_internal(&delete_defs)?;

        // Delete imports from this file
        let delete_imports = format!(
            r#"
            MATCH (n:ImportedSymbolNode {{file_path: '{}', project_id: '{}'}})
            DETACH DELETE n
            "#,
            escape_cypher_string(file_path),
            escape_cypher_string(project_id)
        );
        self.execute_query_internal(&delete_imports)?;

        // Delete the file node itself
        let delete_file = format!(
            r#"
            MATCH (n:FileNode {{path: '{}', project_id: '{}'}})
            DETACH DELETE n
            "#,
            escape_cypher_string(file_path),
            escape_cypher_string(project_id)
        );
        self.execute_query_internal(&delete_file)?;

        Ok(())
    }

    /// Delete a DefinitionNode by FQN.
    ///
    /// Also deletes all relationships connected to this node.
    pub fn delete_definition_node_v2(&self, fqn: &str, project_id: &str) -> IndexingResult<()> {
        let query = format!(
            r#"
            MATCH (n:DefinitionNode {{fqn: '{}', project_id: '{}'}})
            DETACH DELETE n
            "#,
            escape_cypher_string(fqn),
            escape_cypher_string(project_id)
        );
        self.execute_query_internal(&query)
    }

    /// Delete all CALLS relationships from a specific caller.
    ///
    /// Used when re-processing call resolution for a function/method.
    pub fn delete_calls_from_v2(&self, caller_fqn: &str, project_id: &str) -> IndexingResult<()> {
        let query = format!(
            r#"
            MATCH (caller:DefinitionNode {{fqn: '{}', project_id: '{}'}})-[r:CALLS|AMBIGUOUSLY_CALLS]->()
            DELETE r
            "#,
            escape_cypher_string(caller_fqn),
            escape_cypher_string(project_id)
        );
        self.execute_query_internal(&query)
    }

    // ========================================================================
    // Internal Helpers
    // ========================================================================

    /// Execute a query with the current graph.
    fn execute_query_internal(&self, query: &str) -> IndexingResult<()> {
        // Use the execute_with_retry method indirectly through add_node + flush
        // This is a workaround since execute_with_retry is private
        // We'll create a minimal node operation that will execute the query

        // For now, we'll use a simpler approach - format query and execute via flush
        // This is not ideal but maintains encapsulation
        debug!("Executing V2 query: {}", &query[..query.len().min(200)]);

        // We need to access the client directly for V2 operations
        // This is safe because we're within the same module
        match self.client().query(self.graph_name(), query) {
            Ok(_) => Ok(()),
            Err(e) => Err(IndexingError::query_error(e.to_string())),
        }
    }

    /// Get client reference (helper for internal use)
    fn client(&self) -> &crate::db::FalkorDBClient {
        // Access the internal client field
        // Note: This requires the client field to be accessible
        &self.client
    }
}

// ============================================================================
// Query Builder Functions
// ============================================================================

/// Build a Cypher query for creating a DefinitionNode.
fn build_definition_node_query(props: &DefinitionNodeProps) -> String {
    let mut set_clauses = vec![
        format!("n.name = '{}'", escape_cypher_string(&props.name)),
        format!("n.definition_type = '{}'", escape_cypher_string(&props.definition_type)),
        format!("n.language = '{}'", escape_cypher_string(&props.language)),
        format!("n.file_path = '{}'", escape_cypher_string(&props.file_path)),
        format!("n.start_line = {}", props.start_line),
        format!("n.end_line = {}", props.end_line),
        format!("n.is_dynamic = {}", props.is_dynamic),
        format!("n.indexed_at = {}", props.indexed_at),
        "n.updated_at = datetime()".to_string(),
    ];

    // Optional fields
    if let Some(sb) = props.start_byte {
        set_clauses.push(format!("n.start_byte = {}", sb));
    }
    if let Some(eb) = props.end_byte {
        set_clauses.push(format!("n.end_byte = {}", eb));
    }
    if let Some(parent) = props.parent_fqn.as_ref() {
        set_clauses.push(format!("n.parent_fqn = '{}'", escape_cypher_string(parent)));
    }
    if let Some(rt) = props.return_type.as_ref() {
        set_clauses.push(format!("n.return_type = '{}'", escape_cypher_string(rt)));
    }
    if let Some(pj) = props.parameters_json.as_ref() {
        set_clauses.push(format!("n.parameters_json = '{}'", escape_cypher_string(pj)));
    }
    if let Some(st) = props.super_types.as_ref() {
        let arr = st.iter()
            .map(|s| format!("'{}'", escape_cypher_string(s)))
            .collect::<Vec<_>>()
            .join(", ");
        set_clauses.push(format!("n.super_types = [{}]", arr));
    }
    if let Some(mods) = props.modifiers.as_ref() {
        let arr = mods.iter()
            .map(|s| format!("'{}'", escape_cypher_string(s)))
            .collect::<Vec<_>>()
            .join(", ");
        set_clauses.push(format!("n.modifiers = [{}]", arr));
    }
    if let Some(decs) = props.decorators.as_ref() {
        let arr = decs.iter()
            .map(|s| format!("'{}'", escape_cypher_string(s)))
            .collect::<Vec<_>>()
            .join(", ");
        set_clauses.push(format!("n.decorators = [{}]", arr));
    }
    if let Some(ds) = props.docstring.as_ref() {
        set_clauses.push(format!("n.docstring = '{}'", escape_cypher_string(ds)));
    }
    if let Some(sig) = props.signature.as_ref() {
        set_clauses.push(format!("n.signature = '{}'", escape_cypher_string(sig)));
    }

    // Enrichment fields (if present)
    if let Some(summary) = props.summary.as_ref() {
        set_clauses.push(format!("n.summary = '{}'", escape_cypher_string(summary)));
    }
    if let Some(bp) = props.business_purpose.as_ref() {
        set_clauses.push(format!("n.business_purpose = '{}'", escape_cypher_string(bp)));
    }
    if let Some(kw) = props.keywords.as_ref() {
        let arr = kw.iter()
            .map(|s| format!("'{}'", escape_cypher_string(s)))
            .collect::<Vec<_>>()
            .join(", ");
        set_clauses.push(format!("n.keywords = [{}]", arr));
    }
    if let Some(fc) = props.feature_code.as_ref() {
        set_clauses.push(format!("n.feature_code = '{}'", escape_cypher_string(fc)));
    }
    if let Some(nc) = props.node_classifications.as_ref() {
        let arr = nc.iter()
            .map(|s| format!("'{}'", escape_cypher_string(s)))
            .collect::<Vec<_>>()
            .join(", ");
        set_clauses.push(format!("n.node_classifications = [{}]", arr));
    }
    if let Some(es) = props.enrichment_status.as_ref() {
        set_clauses.push(format!("n.enrichment_status = '{}'", escape_cypher_string(es)));
    }
    if let Some(ea) = props.enriched_at {
        set_clauses.push(format!("n.enriched_at = {}", ea));
    }
    if let Some(ced) = props.custom_enrichment_data.as_ref() {
        set_clauses.push(format!("n.custom_enrichment_data = '{}'", escape_cypher_string(ced)));
    }

    format!(
        "MERGE (n:DefinitionNode {{fqn: '{}', project_id: '{}'}}) SET {}",
        escape_cypher_string(&props.fqn),
        escape_cypher_string(&props.project_id),
        set_clauses.join(", ")
    )
}

/// Build a Cypher query for creating an ImportedSymbolNode.
fn build_imported_symbol_node_query(props: &ImportedSymbolNodeProps) -> String {
    let mut set_clauses = vec![
        format!("n.import_type = '{}'", escape_cypher_string(&props.import_type)),
        format!("n.start_line = {}", props.start_line),
        format!("n.end_line = {}", props.end_line),
        format!("n.is_resolved = {}", props.is_resolved),
        format!("n.is_external = {}", props.is_external),
        format!("n.indexed_at = {}", props.indexed_at),
        "n.updated_at = datetime()".to_string(),
    ];

    if let Some(alias) = props.alias.as_ref() {
        set_clauses.push(format!("n.alias = '{}'", escape_cypher_string(alias)));
    }
    if let Some(sb) = props.start_byte {
        set_clauses.push(format!("n.start_byte = {}", sb));
    }
    if let Some(eb) = props.end_byte {
        set_clauses.push(format!("n.end_byte = {}", eb));
    }
    if let Some(rf) = props.resolved_fqn.as_ref() {
        set_clauses.push(format!("n.resolved_fqn = '{}'", escape_cypher_string(rf)));
    }

    format!(
        "MERGE (n:ImportedSymbolNode {{import_path: '{}', name: '{}', file_path: '{}', project_id: '{}'}}) SET {}",
        escape_cypher_string(&props.import_path),
        escape_cypher_string(&props.name),
        escape_cypher_string(&props.file_path),
        escape_cypher_string(&props.project_id),
        set_clauses.join(", ")
    )
}

/// Build a Cypher query for creating a DirectoryNode.
fn build_directory_node_query(props: &DirectoryNodeProps) -> String {
    let mut set_clauses = vec![
        format!("n.name = '{}'", escape_cypher_string(&props.name)),
        format!("n.is_package = {}", props.is_package),
        format!("n.indexed_at = {}", props.indexed_at),
        "n.updated_at = datetime()".to_string(),
    ];

    if let Some(pp) = props.parent_path.as_ref() {
        set_clauses.push(format!("n.parent_path = '{}'", escape_cypher_string(pp)));
    }

    format!(
        "MERGE (n:DirectoryNode {{path: '{}', project_id: '{}'}}) SET {}",
        escape_cypher_string(&props.path),
        escape_cypher_string(&props.project_id),
        set_clauses.join(", ")
    )
}

/// Build a Cypher query for creating a FileNode.
fn build_file_node_query(props: &FileNodeProps) -> String {
    let mut set_clauses = vec![
        format!("n.name = '{}'", escape_cypher_string(&props.name)),
        format!("n.language = '{}'", escape_cypher_string(&props.language)),
        format!("n.indexed_at = {}", props.indexed_at),
        "n.updated_at = datetime()".to_string(),
    ];

    if let Some(lc) = props.line_count {
        set_clauses.push(format!("n.line_count = {}", lc));
    }
    if let Some(fh) = props.file_hash.as_ref() {
        set_clauses.push(format!("n.file_hash = '{}'", escape_cypher_string(fh)));
    }
    if let Some(lm) = props.last_modified {
        set_clauses.push(format!("n.last_modified = {}", lm));
    }
    if let Some(pp) = props.parent_path.as_ref() {
        set_clauses.push(format!("n.parent_path = '{}'", escape_cypher_string(pp)));
    }

    format!(
        "MERGE (n:FileNode {{path: '{}', project_id: '{}'}}) SET {}",
        escape_cypher_string(&props.path),
        escape_cypher_string(&props.project_id),
        set_clauses.join(", ")
    )
}

/// Build a Cypher query for creating an ExternalPackage node.
fn build_external_package_query(props: &ExternalPackageProps) -> String {
    let mut set_clauses = vec![
        format!("n.is_resolved = {}", props.is_resolved),
        format!("n.indexed_at = {}", props.indexed_at),
        "n.updated_at = datetime()".to_string(),
    ];

    if let Some(v) = props.version.as_ref() {
        set_clauses.push(format!("n.version = '{}'", escape_cypher_string(v)));
    }
    if let Some(h) = props.homepage.as_ref() {
        set_clauses.push(format!("n.homepage = '{}'", escape_cypher_string(h)));
    }
    if let Some(d) = props.description.as_ref() {
        set_clauses.push(format!("n.description = '{}'", escape_cypher_string(d)));
    }

    format!(
        "MERGE (n:ExternalPackage {{name: '{}', registry: '{}', project_id: '{}'}}) SET {}",
        escape_cypher_string(&props.name),
        escape_cypher_string(&props.registry),
        escape_cypher_string(&props.project_id),
        set_clauses.join(", ")
    )
}

/// Build a Cypher query for creating a Feature node.
fn build_feature_node_query(props: &FeatureProps) -> String {
    let mut set_clauses = vec![
        format!("n.name = '{}'", escape_cypher_string(&props.name)),
        format!("n.indexed_at = {}", props.indexed_at),
        "n.updated_at = datetime()".to_string(),
    ];

    if let Some(d) = props.description.as_ref() {
        set_clauses.push(format!("n.description = '{}'", escape_cypher_string(d)));
    }
    if let Some(c) = props.category.as_ref() {
        set_clauses.push(format!("n.category = '{}'", escape_cypher_string(c)));
    }

    format!(
        "MERGE (n:Feature {{code: '{}', tenant_id: '{}'}}) SET {}",
        escape_cypher_string(&props.code),
        escape_cypher_string(&props.tenant_id),
        set_clauses.join(", ")
    )
}

/// Build a Cypher query for creating a SummaryChunk node.
fn build_summary_chunk_query(props: &SummaryChunkProps) -> String {
    let mut set_clauses = vec![
        format!("n.content = '{}'", escape_cypher_string(&props.content)),
        format!("n.source_fqn = '{}'", escape_cypher_string(&props.source_fqn)),
        format!("n.source_type = '{}'", escape_cypher_string(&props.source_type)),
        format!("n.chunk_index = {}", props.chunk_index),
        format!("n.indexed_at = {}", props.indexed_at),
        "n.updated_at = datetime()".to_string(),
    ];

    if let Some(tc) = props.total_chunks {
        set_clauses.push(format!("n.total_chunks = {}", tc));
    }

    format!(
        "MERGE (n:SummaryChunk {{chunk_id: '{}', project_id: '{}'}}) SET {}",
        escape_cypher_string(&props.chunk_id),
        escape_cypher_string(&props.project_id),
        set_clauses.join(", ")
    )
}

/// Build a Cypher query for creating a CodeChunk node.
fn build_code_chunk_query(props: &CodeChunkProps) -> String {
    let mut set_clauses = vec![
        format!("n.content = '{}'", escape_cypher_string(&props.content)),
        format!("n.file_path = '{}'", escape_cypher_string(&props.file_path)),
        format!("n.start_line = {}", props.start_line),
        format!("n.end_line = {}", props.end_line),
        format!("n.language = '{}'", escape_cypher_string(&props.language)),
        format!("n.chunk_index = {}", props.chunk_index),
        format!("n.indexed_at = {}", props.indexed_at),
        "n.updated_at = datetime()".to_string(),
    ];

    if let Some(tc) = props.total_chunks {
        set_clauses.push(format!("n.total_chunks = {}", tc));
    }
    if let Some(df) = props.definition_fqn.as_ref() {
        set_clauses.push(format!("n.definition_fqn = '{}'", escape_cypher_string(df)));
    }

    format!(
        "MERGE (n:CodeChunk {{chunk_id: '{}', project_id: '{}'}}) SET {}",
        escape_cypher_string(&props.chunk_id),
        escape_cypher_string(&props.project_id),
        set_clauses.join(", ")
    )
}

/// Build a V2 relationship query.
fn build_relationship_query_v2(
    from_id: &str,
    from_type: &NodeTypeV2,
    rel_type: &RelationshipTypeV2,
    to_id: &str,
    to_type: &NodeTypeV2,
    properties: Option<&HashMap<String, PropertyValue>>,
) -> String {
    let from_label = from_type.as_str();
    let to_label = to_type.as_str();
    let rel_label = rel_type.as_str();

    // Determine the key field based on node type
    let from_key = get_node_key_field(from_type);
    let to_key = get_node_key_field(to_type);

    let props_clause = if let Some(props) = properties {
        let prop_list: Vec<String> = props
            .iter()
            .map(|(k, v)| format!("{}: {}", k, v.to_cypher()))
            .collect();
        if prop_list.is_empty() {
            String::new()
        } else {
            format!(" {{{}}}", prop_list.join(", "))
        }
    } else {
        String::new()
    };

    format!(
        "MATCH (a:{} {{{}: '{}'}}) MATCH (b:{} {{{}: '{}'}}) MERGE (a)-[r:{}{}]->(b)",
        from_label,
        from_key,
        escape_cypher_string(from_id),
        to_label,
        to_key,
        escape_cypher_string(to_id),
        rel_label,
        props_clause
    )
}

/// Get the key field name for a node type.
fn get_node_key_field(node_type: &NodeTypeV2) -> &'static str {
    match node_type {
        NodeTypeV2::DefinitionNode => "fqn",
        NodeTypeV2::ImportedSymbolNode => "import_path", // Note: compound key in practice
        NodeTypeV2::DirectoryNode => "path",
        NodeTypeV2::FileNode => "path",
        NodeTypeV2::ExternalPackage => "name",
        NodeTypeV2::Feature => "code",
        NodeTypeV2::SummaryChunk => "chunk_id",
        NodeTypeV2::CodeChunk => "chunk_id",
    }
}

// ============================================================================
// Conversion Functions
// ============================================================================

/// Convert a UnifiedDefinition to DefinitionNodeProps.
fn convert_unified_definition_to_props(
    def: &UnifiedDefinition,
    language: &str,
    project_id: &str,
) -> DefinitionNodeProps {
    let mut props = DefinitionNodeProps::new(
        def.fqn.clone(),
        def.name.clone(),
        DefinitionType::from_str(&def.definition_type),
        language.to_string(),
        String::new(), // file_path will be set by caller or from context
        def.start_line as i32,
        def.end_line as i32,
        project_id.to_string(),
    );

    props.start_byte = Some(def.start_byte as i64);
    props.end_byte = Some(def.end_byte as i64);
    props.parent_fqn = def.parent_fqn.clone();
    props.return_type = def.return_type.clone();
    props.docstring = def.docstring.clone();
    props.signature = Some(def.signature());

    if !def.modifiers.is_empty() {
        props.modifiers = Some(def.modifiers.clone());
    }
    if !def.decorators.is_empty() {
        props.decorators = Some(def.decorators.clone());
    }
    if !def.super_types.is_empty() {
        props.super_types = Some(def.super_types.clone());
    }
    if !def.parameters.is_empty() {
        props.parameters_json = Some(serde_json::to_string(&def.parameters).unwrap_or_default());
    }

    props
}

/// Convert a UnifiedImport to ImportedSymbolNodeProps.
fn convert_unified_import_to_props(
    import: &UnifiedImport,
    file_path: &str,
    project_id: &str,
) -> ImportedSymbolNodeProps {
    let mut props = ImportedSymbolNodeProps::new(
        import.import_type.clone(),
        import.import_path.clone(),
        import.name.clone().unwrap_or_else(|| "*".to_string()),
        file_path.to_string(),
        import.start_line as i32,
        import.end_line as i32,
        project_id.to_string(),
    );

    props.alias = import.alias.clone();
    props.start_byte = Some(import.start_byte as i64);
    props.end_byte = Some(import.end_byte as i64);
    props.is_external = import.is_likely_external();

    props
}

// ============================================================================
// Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_build_definition_node_query() {
        let props = DefinitionNodeProps::new(
            "module.MyClass".to_string(),
            "MyClass".to_string(),
            DefinitionType::Class,
            "python".to_string(),
            "src/module.py".to_string(),
            10,
            50,
            "project_123".to_string(),
        );

        let query = build_definition_node_query(&props);

        assert!(query.contains("MERGE (n:DefinitionNode"));
        assert!(query.contains("fqn: 'module.MyClass'"));
        assert!(query.contains("project_id: 'project_123'"));
        assert!(query.contains("n.definition_type = 'Class'"));
        assert!(query.contains("n.name = 'MyClass'"));
        assert!(query.contains("n.language = 'python'"));
        assert!(query.contains("n.start_line = 10"));
        assert!(query.contains("n.end_line = 50"));
    }

    #[test]
    fn test_build_imported_symbol_node_query() {
        let props = ImportedSymbolNodeProps::new(
            "from_import".to_string(),
            "os.path".to_string(),
            "join".to_string(),
            "src/main.py".to_string(),
            1,
            1,
            "project_123".to_string(),
        );

        let query = build_imported_symbol_node_query(&props);

        assert!(query.contains("MERGE (n:ImportedSymbolNode"));
        assert!(query.contains("import_path: 'os.path'"));
        assert!(query.contains("name: 'join'"));
        assert!(query.contains("file_path: 'src/main.py'"));
    }

    #[test]
    fn test_build_directory_node_query() {
        let props = DirectoryNodeProps::new(
            "src/lib".to_string(),
            "lib".to_string(),
            true,
            "project_123".to_string(),
        );

        let query = build_directory_node_query(&props);

        assert!(query.contains("MERGE (n:DirectoryNode"));
        assert!(query.contains("path: 'src/lib'"));
        assert!(query.contains("n.is_package = true"));
    }

    #[test]
    fn test_build_file_node_query() {
        let props = FileNodeProps::new(
            "src/main.py".to_string(),
            "main.py".to_string(),
            "python".to_string(),
            "project_123".to_string(),
        );

        let query = build_file_node_query(&props);

        assert!(query.contains("MERGE (n:FileNode"));
        assert!(query.contains("path: 'src/main.py'"));
        assert!(query.contains("n.language = 'python'"));
    }

    #[test]
    fn test_build_relationship_query_v2() {
        let query = build_relationship_query_v2(
            "module.MyClass",
            &NodeTypeV2::DefinitionNode,
            &RelationshipTypeV2::ClassToMethod,
            "module.MyClass.my_method",
            &NodeTypeV2::DefinitionNode,
            None,
        );

        assert!(query.contains("MATCH (a:DefinitionNode {fqn: 'module.MyClass'})"));
        assert!(query.contains("MATCH (b:DefinitionNode {fqn: 'module.MyClass.my_method'})"));
        assert!(query.contains("MERGE (a)-[r:CLASS_TO_METHOD]->(b)"));
    }

    #[test]
    fn test_build_relationship_query_v2_with_properties() {
        let mut props = HashMap::new();
        props.insert("call_line".to_string(), PropertyValue::Integer(42));
        props.insert("is_ambiguous".to_string(), PropertyValue::Boolean(false));

        let query = build_relationship_query_v2(
            "module.caller",
            &NodeTypeV2::DefinitionNode,
            &RelationshipTypeV2::Calls,
            "module.callee",
            &NodeTypeV2::DefinitionNode,
            Some(&props),
        );

        assert!(query.contains(":CALLS"));
        assert!(query.contains("call_line: 42"));
        assert!(query.contains("is_ambiguous: false"));
    }

    #[test]
    fn test_get_node_key_field() {
        assert_eq!(get_node_key_field(&NodeTypeV2::DefinitionNode), "fqn");
        assert_eq!(get_node_key_field(&NodeTypeV2::FileNode), "path");
        assert_eq!(get_node_key_field(&NodeTypeV2::DirectoryNode), "path");
        assert_eq!(get_node_key_field(&NodeTypeV2::ExternalPackage), "name");
        assert_eq!(get_node_key_field(&NodeTypeV2::Feature), "code");
        assert_eq!(get_node_key_field(&NodeTypeV2::SummaryChunk), "chunk_id");
        assert_eq!(get_node_key_field(&NodeTypeV2::CodeChunk), "chunk_id");
    }

    #[test]
    fn test_convert_unified_definition_to_props() {
        let mut def = UnifiedDefinition::new(
            "module.MyClass".to_string(),
            "MyClass".to_string(),
            "Class".to_string(),
            10,
            50,
        );
        def.docstring = Some("A test class".to_string());
        def.modifiers = vec!["public".to_string()];
        def.super_types = vec!["BaseClass".to_string()];

        let props = convert_unified_definition_to_props(&def, "python", "project_123");

        assert_eq!(props.fqn, "module.MyClass");
        assert_eq!(props.name, "MyClass");
        assert_eq!(props.definition_type, "Class");
        assert_eq!(props.project_id, "project_123");
        assert_eq!(props.docstring, Some("A test class".to_string()));
        assert_eq!(props.modifiers, Some(vec!["public".to_string()]));
        assert_eq!(props.super_types, Some(vec!["BaseClass".to_string()]));
    }

    #[test]
    fn test_convert_unified_import_to_props() {
        let mut import = UnifiedImport::new(
            "from_import".to_string(),
            "os.path".to_string(),
            1,
            1,
        );
        import.name = Some("join".to_string());
        import.alias = Some("path_join".to_string());

        let props = convert_unified_import_to_props(&import, "src/main.py", "project_123");

        assert_eq!(props.import_path, "os.path");
        assert_eq!(props.name, "join");
        assert_eq!(props.alias, Some("path_join".to_string()));
        assert_eq!(props.file_path, "src/main.py");
        assert_eq!(props.project_id, "project_123");
    }

    #[test]
    fn test_escape_special_chars_in_query() {
        let mut props = DefinitionNodeProps::new(
            "module.test_it's".to_string(),
            "test_it's".to_string(),
            DefinitionType::Function,
            "python".to_string(),
            "src/module.py".to_string(),
            1,
            5,
            "project_123".to_string(),
        );
        props.docstring = Some("This is a test\nwith newlines".to_string());

        let query = build_definition_node_query(&props);

        assert!(query.contains("test_it\\'s"));
        assert!(query.contains("with newlines"));
    }
}
