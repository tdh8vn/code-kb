//! Node Discovery Service (P5-062)
//!
//! Provides FalkorDB queries for discovering parsed code nodes.
//! Used by LLM tools during enrichment to find related code entities.
//!
//! # Features
//!
//! - Keyword/semantic search across nodes
//! - Get node details by fully qualified name
//! - List methods in a class or file
//! - Find nodes by file path
//! - Match import patterns
//! - Graph traversal for related nodes
//! - Search by Java annotations

use std::sync::Arc;

use log::debug;

use crate::ai::node_discovery_models::{
    MethodSummary, NodeDetails, NodeRelationships, NodeSummary, NodeParameterInfo, RelationshipResult,
    RelationshipDirection,
};
use crate::db::falkordb::FalkorDBClient;
use crate::db::graph_schema::get_graph_name;
use crate::error::AppError;

/// Node Discovery Service
///
/// Provides methods for discovering and querying parsed code nodes.
#[derive(Clone)]
pub struct NodeDiscoveryService {
    falkordb_client: Arc<FalkorDBClient>,
}

impl NodeDiscoveryService {
    /// Create a new NodeDiscoveryService
    pub fn new(falkordb_client: Arc<FalkorDBClient>) -> Self {
        Self { falkordb_client }
    }

    /// Search nodes by keyword
    ///
    /// Searches across name and qualified_name fields.
    ///
    /// # Arguments
    ///
    /// * `project_id` - Project ID (tenant)
    /// * `query` - Search query (matches name or qualified_name)
    /// * `node_types` - Optional filter by node types
    /// * `languages` - Optional filter by programming language
    /// * `limit` - Maximum results
    pub async fn search_nodes(
        &self,
        project_id: &str,
        query: &str,
        node_types: Option<Vec<String>>,
        languages: Option<Vec<String>>,
        limit: usize,
    ) -> Result<Vec<NodeSummary>, AppError> {
        let graph_name = get_graph_name(project_id);
        let escaped_query = escape_cypher_string(query);

        // Schema V2: Build node type filter using definition_type property
        let type_filter = match &node_types {
            Some(types) if !types.is_empty() => {
                let type_labels: Vec<String> = types
                    .iter()
                    .map(|t| map_node_type_to_label(t))
                    .collect();
                format!(
                    " AND n.definition_type IN [{}]",
                    type_labels
                        .iter()
                        .map(|l| format!("'{}'", l))
                        .collect::<Vec<_>>()
                        .join(", ")
                )
            }
            _ => String::new(),
        };

        // Build language filter
        let lang_filter = match &languages {
            Some(langs) if !langs.is_empty() => {
                let lang_list: String = langs
                    .iter()
                    .map(|l| format!("'{}'", escape_cypher_string(l)))
                    .collect::<Vec<_>>()
                    .join(", ");
                format!(" AND n.language IN [{}]", lang_list)
            }
            _ => String::new(),
        };

        // Note: tenant_id filter removed - graph-per-tenant isolation via graph_name
        // Schema V2: Using DefinitionNode with definition_type property
        let cypher = format!(
            r#"MATCH (n:DefinitionNode)
            WHERE (n.name CONTAINS '{}' OR n.qualified_name CONTAINS '{}'){}{}
            RETURN n.qualified_name as qn, n.definition_type as type, n.name as name,
                   n.file_path as file_path, n.language as lang, n.description as desc,
                   n.signature as sig
            LIMIT {}"#,
            escaped_query,
            escaped_query,
            type_filter,
            lang_filter,
            limit
        );

        debug!("search_nodes query: {}", cypher);

        let result = self
            .falkordb_client
            .query_with_stats(&graph_name, &cypher)
            .map_err(|e| AppError::InternalError(format!("Search nodes failed: {}", e)))?;

        let nodes: Vec<NodeSummary> = result
            .data
            .iter()
            .skip(1) // Skip header row
            .filter_map(|row| parse_node_summary_row(row))
            .collect();

        debug!("search_nodes found {} results for '{}'", nodes.len(), query);
        Ok(nodes)
    }

    /// Get node by fully qualified name
    ///
    /// # Arguments
    ///
    /// * `project_id` - Project ID (tenant)
    /// * `qualified_name` - Fully qualified name
    /// * `include_relationships` - Include CALLS, USES relationships
    pub async fn get_node_by_fqn(
        &self,
        project_id: &str,
        qualified_name: &str,
        include_relationships: bool,
    ) -> Result<Option<NodeDetails>, AppError> {
        let graph_name = get_graph_name(project_id);

        // Main node query
        // Note: tenant_id filter removed - graph-per-tenant isolation via graph_name
        // Schema V2: Using DefinitionNode with definition_type property
        let cypher = format!(
            r#"MATCH (n:DefinitionNode {{qualified_name: '{}'}})
            RETURN n.qualified_name as qn, n.definition_type as type, n.name as name,
                   n.file_path as file_path, n.start_line as start_line, n.end_line as end_line,
                   n.language as lang, n.signature as sig, n.return_type as ret,
                   n.parameters_json as params, n.modifiers as mods,
                   n.parent_classes as extends, n.implemented_interfaces as impl,
                   n.decorators as annotations, n.description as desc,
                   n.business_purpose as purpose, n.feature_code as feature,
                   n.source_code as code"#,
            escape_cypher_string(qualified_name)
        );

        let result = self
            .falkordb_client
            .query_with_stats(&graph_name, &cypher)
            .map_err(|e| AppError::InternalError(format!("Get node failed: {}", e)))?;

        let row = match result.data.iter().skip(1).next() {
            Some(r) => r,
            None => return Ok(None),
        };

        let mut details = parse_node_details_row(row)?;

        // Get relationships if requested
        if include_relationships {
            let relationships = self
                .get_node_relationships(project_id, qualified_name)
                .await?;
            details.relationships = Some(relationships);
        }

        Ok(Some(details))
    }

    /// Get relationships for a node
    async fn get_node_relationships(
        &self,
        project_id: &str,
        qualified_name: &str,
    ) -> Result<NodeRelationships, AppError> {
        let graph_name = get_graph_name(project_id);
        let escaped_qn = escape_cypher_string(qualified_name);
        // Note: tenant_id filter removed - graph-per-tenant isolation via graph_name

        let mut relationships = NodeRelationships {
            calls: vec![],
            called_by: vec![],
            uses: vec![],
            used_by: vec![],
            defines: vec![],
            defined_in: None,
        };

        // Get outgoing CALLS
        let calls_query = format!(
            r#"MATCH (n {{qualified_name: '{}'}})-[:CALLS]->(target)
            RETURN target.qualified_name LIMIT 20"#,
            escaped_qn
        );
        if let Ok(result) = self.falkordb_client.query_with_stats(&graph_name, &calls_query) {
            relationships.calls = result
                .data
                .iter()
                .skip(1)
                .filter_map(|r| r.first().cloned())
                .collect();
        }

        // Get incoming CALLS (called_by)
        let called_by_query = format!(
            r#"MATCH (caller)-[:CALLS]->(n {{qualified_name: '{}'}})
            RETURN caller.qualified_name LIMIT 20"#,
            escaped_qn
        );
        if let Ok(result) = self.falkordb_client.query_with_stats(&graph_name, &called_by_query) {
            relationships.called_by = result
                .data
                .iter()
                .skip(1)
                .filter_map(|r| r.first().cloned())
                .collect();
        }

        // Get USES_TYPE
        let uses_query = format!(
            r#"MATCH (n {{qualified_name: '{}'}})-[:USES_TYPE]->(target)
            RETURN target.qualified_name LIMIT 20"#,
            escaped_qn
        );
        if let Ok(result) = self.falkordb_client.query_with_stats(&graph_name, &uses_query) {
            relationships.uses = result
                .data
                .iter()
                .skip(1)
                .filter_map(|r| r.first().cloned())
                .collect();
        }

        // Get DEFINES (children)
        let defines_query = format!(
            r#"MATCH (n {{qualified_name: '{}'}})-[:DEFINES|DEFINES_METHOD]->(child)
            RETURN child.qualified_name LIMIT 50"#,
            escaped_qn
        );
        if let Ok(result) = self.falkordb_client.query_with_stats(&graph_name, &defines_query) {
            relationships.defines = result
                .data
                .iter()
                .skip(1)
                .filter_map(|r| r.first().cloned())
                .collect();
        }

        // Get parent (defined_in)
        let parent_query = format!(
            r#"MATCH (parent)-[:DEFINES|DEFINES_METHOD]->(n {{qualified_name: '{}'}})
            RETURN parent.qualified_name LIMIT 1"#,
            escaped_qn
        );
        if let Ok(result) = self.falkordb_client.query_with_stats(&graph_name, &parent_query) {
            relationships.defined_in = result
                .data
                .iter()
                .skip(1)
                .next()
                .and_then(|r| r.first().cloned());
        }

        Ok(relationships)
    }

    /// List methods in a class or file
    ///
    /// # Arguments
    ///
    /// * `project_id` - Project ID
    /// * `class_name` - Optional class qualified name
    /// * `file_path` - Optional file path (alternative to class_name)
    /// * `visibility` - Optional filter by visibility
    /// * `limit` - Maximum results
    pub async fn list_methods(
        &self,
        project_id: &str,
        class_name: Option<&str>,
        file_path: Option<&str>,
        visibility: Option<Vec<String>>,
        limit: usize,
    ) -> Result<Vec<MethodSummary>, AppError> {
        let graph_name = get_graph_name(project_id);
        // Note: tenant_id filter removed - graph-per-tenant isolation via graph_name

        // Build query based on class_name or file_path
        // Schema V2: Using DefinitionNode with definition_type property
        let match_clause = if let Some(cn) = class_name {
            format!(
                r#"MATCH (c:DefinitionNode {{qualified_name: '{}'}})-[:DEFINES_METHOD]->(m:DefinitionNode {{definition_type: 'Method'}})"#,
                escape_cypher_string(cn)
            )
        } else if let Some(fp) = file_path {
            format!(
                r#"MATCH (m:DefinitionNode {{definition_type: 'Method', file_path: '{}'}})"#,
                escape_cypher_string(fp)
            )
        } else {
            // List all methods in project (with limit)
            r#"MATCH (m:DefinitionNode {definition_type: 'Method'})"#.to_string()
        };

        // Visibility filter
        let vis_filter = match &visibility {
            Some(vis) if !vis.is_empty() => {
                let vis_list: String = vis
                    .iter()
                    .map(|v| format!("'{}'", escape_cypher_string(v)))
                    .collect::<Vec<_>>()
                    .join(", ");
                format!(" WHERE m.access IN [{}]", vis_list)
            }
            _ => String::new(),
        };

        let cypher = format!(
            r#"{}{}
            RETURN m.qualified_name as qn, m.name as name, m.signature as sig,
                   m.return_type as ret, m.access as vis, m.is_static as static,
                   m.parameters_json as params, m.decorators as annotations
            ORDER BY m.start_line
            LIMIT {}"#,
            match_clause, vis_filter, limit
        );

        debug!("list_methods query: {}", cypher);

        let result = self
            .falkordb_client
            .query_with_stats(&graph_name, &cypher)
            .map_err(|e| AppError::InternalError(format!("List methods failed: {}", e)))?;

        let methods: Vec<MethodSummary> = result
            .data
            .iter()
            .skip(1)
            .filter_map(|row| parse_method_summary_row(row))
            .collect();

        debug!("list_methods found {} methods", methods.len());
        Ok(methods)
    }

    /// Get all nodes defined in a file
    ///
    /// # Arguments
    ///
    /// * `project_id` - Project ID
    /// * `file_path` - File path relative to project root
    /// * `node_types` - Optional filter by node types
    pub async fn get_nodes_by_path(
        &self,
        project_id: &str,
        file_path: &str,
        node_types: Option<Vec<String>>,
    ) -> Result<Vec<NodeSummary>, AppError> {
        let graph_name = get_graph_name(project_id);

        // Schema V2: Build node type filter using definition_type property
        let type_filter = match &node_types {
            Some(types) if !types.is_empty() => {
                let type_labels: Vec<String> = types
                    .iter()
                    .map(|t| map_node_type_to_label(t))
                    .collect();
                format!(
                    " AND n.definition_type IN [{}]",
                    type_labels
                        .iter()
                        .map(|l| format!("'{}'", l))
                        .collect::<Vec<_>>()
                        .join(", ")
                )
            }
            _ => String::new(),
        };

        // Note: tenant_id filter removed - graph-per-tenant isolation via graph_name
        // Schema V2: Using DefinitionNode with definition_type property
        let cypher = format!(
            r#"MATCH (n:DefinitionNode)
            WHERE n.file_path = '{}'{}
            RETURN n.qualified_name as qn, n.definition_type as type, n.name as name,
                   n.file_path as file_path, n.language as lang, n.description as desc,
                   n.signature as sig
            ORDER BY n.start_line"#,
            escape_cypher_string(file_path),
            type_filter
        );

        let result = self
            .falkordb_client
            .query_with_stats(&graph_name, &cypher)
            .map_err(|e| AppError::InternalError(format!("Get nodes by path failed: {}", e)))?;

        let nodes: Vec<NodeSummary> = result
            .data
            .iter()
            .skip(1)
            .filter_map(|row| parse_node_summary_row(row))
            .collect();

        debug!("get_nodes_by_path found {} nodes in {}", nodes.len(), file_path);
        Ok(nodes)
    }

    /// Find nodes matching import pattern
    ///
    /// # Arguments
    ///
    /// * `project_id` - Project ID
    /// * `import_pattern` - Import pattern (supports wildcards with *)
    /// * `exact_match` - If true, exact match only
    pub async fn find_by_import(
        &self,
        project_id: &str,
        import_pattern: &str,
        exact_match: bool,
    ) -> Result<Vec<NodeSummary>, AppError> {
        let graph_name = get_graph_name(project_id);
        // Note: tenant_id filter removed - graph-per-tenant isolation via graph_name

        let where_clause = if exact_match {
            format!(
                "n.qualified_name = '{}'",
                escape_cypher_string(import_pattern)
            )
        } else if import_pattern.ends_with(".*") {
            // Wildcard pattern: com.example.* matches com.example.Foo
            let prefix = &import_pattern[..import_pattern.len() - 2];
            format!(
                "n.qualified_name STARTS WITH '{}'",
                escape_cypher_string(prefix)
            )
        } else if import_pattern.contains('*') {
            // More complex wildcard - use CONTAINS for simple matching
            let parts: Vec<&str> = import_pattern.split('*').collect();
            if parts.len() == 2 {
                format!(
                    "n.qualified_name STARTS WITH '{}' AND n.qualified_name ENDS WITH '{}'",
                    escape_cypher_string(parts[0]),
                    escape_cypher_string(parts[1])
                )
            } else {
                format!(
                    "n.qualified_name CONTAINS '{}'",
                    escape_cypher_string(&import_pattern.replace('*', ""))
                )
            }
        } else {
            // Exact or partial match
            format!(
                "n.qualified_name = '{}' OR n.qualified_name ENDS WITH '.{}'",
                escape_cypher_string(import_pattern),
                escape_cypher_string(import_pattern)
            )
        };

        // Schema V2: Using DefinitionNode with definition_type property
        let cypher = format!(
            r#"MATCH (n:DefinitionNode)
            WHERE {}
            RETURN n.qualified_name as qn, n.definition_type as type, n.name as name,
                   n.file_path as file_path, n.language as lang, n.description as desc,
                   n.signature as sig
            LIMIT 50"#,
            where_clause
        );

        debug!("find_by_import query: {}", cypher);

        let result = self
            .falkordb_client
            .query_with_stats(&graph_name, &cypher)
            .map_err(|e| AppError::InternalError(format!("Find by import failed: {}", e)))?;

        let nodes: Vec<NodeSummary> = result
            .data
            .iter()
            .skip(1)
            .filter_map(|row| parse_node_summary_row(row))
            .collect();

        debug!(
            "find_by_import found {} nodes for pattern '{}'",
            nodes.len(),
            import_pattern
        );
        Ok(nodes)
    }

    /// Get related nodes via graph traversal
    ///
    /// # Arguments
    ///
    /// * `project_id` - Project ID
    /// * `qualified_name` - Starting node's FQN
    /// * `relationship_types` - Optional filter by relationship types
    /// * `direction` - Traversal direction
    /// * `depth` - Traversal depth (max 3)
    pub async fn get_related_nodes(
        &self,
        project_id: &str,
        qualified_name: &str,
        relationship_types: Option<Vec<String>>,
        direction: RelationshipDirection,
        depth: usize,
    ) -> Result<Vec<RelationshipResult>, AppError> {
        let graph_name = get_graph_name(project_id);
        let escaped_qn = escape_cypher_string(qualified_name);
        // Note: tenant_id filter removed - graph-per-tenant isolation via graph_name
        let max_depth = depth.min(3);

        // Build relationship type filter
        let rel_types = match &relationship_types {
            Some(types) if !types.is_empty() => types.join("|"),
            _ => "CALLS|USES_TYPE|INHERITS|IMPLEMENTS|DEPENDS_ON|BELONGS_TO_FEATURE".to_string(),
        };

        let mut results = Vec::new();

        // Outgoing relationships
        // Schema V2: Using DefinitionNode with definition_type property
        if matches!(direction, RelationshipDirection::Outgoing | RelationshipDirection::Both) {
            let cypher = format!(
                r#"MATCH (n:DefinitionNode {{qualified_name: '{}'}})-[r:{}*1..{}]->(target:DefinitionNode)
                RETURN type(r) as rel_type, target.qualified_name as qn, target.definition_type as type,
                       target.name as name, target.file_path as file_path, target.language as lang
                LIMIT 50"#,
                escaped_qn, rel_types, max_depth
            );

            if let Ok(result) = self.falkordb_client.query_with_stats(&graph_name, &cypher) {
                for row in result.data.iter().skip(1) {
                    if let Some(rel) = parse_relationship_result_row(row, "outgoing") {
                        results.push(rel);
                    }
                }
            }
        }

        // Incoming relationships
        // Schema V2: Using DefinitionNode with definition_type property
        if matches!(direction, RelationshipDirection::Incoming | RelationshipDirection::Both) {
            let cypher = format!(
                r#"MATCH (source:DefinitionNode)-[r:{}*1..{}]->(n:DefinitionNode {{qualified_name: '{}'}})
                RETURN type(r) as rel_type, source.qualified_name as qn, source.definition_type as type,
                       source.name as name, source.file_path as file_path, source.language as lang
                LIMIT 50"#,
                rel_types, max_depth, escaped_qn
            );

            if let Ok(result) = self.falkordb_client.query_with_stats(&graph_name, &cypher) {
                for row in result.data.iter().skip(1) {
                    if let Some(rel) = parse_relationship_result_row(row, "incoming") {
                        results.push(rel);
                    }
                }
            }
        }

        debug!(
            "get_related_nodes found {} relationships for '{}'",
            results.len(),
            qualified_name
        );
        Ok(results)
    }

    /// Search nodes by Java annotation
    ///
    /// # Arguments
    ///
    /// * `project_id` - Project ID
    /// * `annotation` - Annotation name (with or without @)
    /// * `node_types` - Optional filter by node types
    pub async fn search_by_annotation(
        &self,
        project_id: &str,
        annotation: &str,
        node_types: Option<Vec<String>>,
    ) -> Result<Vec<NodeSummary>, AppError> {
        let graph_name = get_graph_name(project_id);

        // Normalize annotation (ensure @ prefix)
        let normalized = if annotation.starts_with('@') {
            annotation.to_string()
        } else {
            format!("@{}", annotation)
        };
        let escaped_annotation = escape_cypher_string(&normalized);

        // Schema V2: Build node type filter using definition_type property
        let type_filter = match &node_types {
            Some(types) if !types.is_empty() => {
                let type_labels: Vec<String> = types
                    .iter()
                    .map(|t| map_node_type_to_label(t))
                    .collect();
                format!(
                    " AND n.definition_type IN [{}]",
                    type_labels
                        .iter()
                        .map(|l| format!("'{}'", l))
                        .collect::<Vec<_>>()
                        .join(", ")
                )
            }
            _ => " AND n.definition_type IN ['Class', 'Method']".to_string(), // Default to Class and Method for annotations
        };

        // Search in decorators array (annotations stored as decorators in schema)
        // Note: tenant_id filter removed - graph-per-tenant isolation via graph_name
        // Schema V2: Using DefinitionNode with definition_type property
        let cypher = format!(
            r#"MATCH (n:DefinitionNode)
            WHERE '{}' IN n.decorators{}
            RETURN n.qualified_name as qn, n.definition_type as type, n.name as name,
                   n.file_path as file_path, n.language as lang, n.description as desc,
                   n.signature as sig
            LIMIT 50"#,
            escaped_annotation,
            type_filter
        );

        debug!("search_by_annotation query: {}", cypher);

        let result = self
            .falkordb_client
            .query_with_stats(&graph_name, &cypher)
            .map_err(|e| AppError::InternalError(format!("Search by annotation failed: {}", e)))?;

        let nodes: Vec<NodeSummary> = result
            .data
            .iter()
            .skip(1)
            .filter_map(|row| parse_node_summary_row(row))
            .collect();

        debug!(
            "search_by_annotation found {} nodes with '{}'",
            nodes.len(),
            normalized
        );
        Ok(nodes)
    }
}

// ============================================================================
// Helper Functions
// ============================================================================

/// Map user-friendly node type to FalkorDB label
fn map_node_type_to_label(node_type: &str) -> String {
    match node_type.to_lowercase().as_str() {
        "class" => "Class",
        "interface" => "Interface",
        "method" => "Method",
        "function" => "Function",
        "module" => "Module",
        "enum" => "Enum",
        "type" => "Type",
        "constructor" => "Constructor",
        _ => node_type,
    }
    .to_string()
}

/// Parse a row into NodeSummary
fn parse_node_summary_row(row: &[String]) -> Option<NodeSummary> {
    if row.len() < 5 {
        return None;
    }

    Some(NodeSummary {
        qualified_name: row.get(0).cloned().unwrap_or_default(),
        node_type: row.get(1).cloned().unwrap_or_default().to_lowercase(),
        name: row.get(2).cloned().unwrap_or_default(),
        file_path: row.get(3).cloned().unwrap_or_default(),
        language: row.get(4).cloned().unwrap_or_default(),
        description: row.get(5).and_then(|s| if s.is_empty() || s == "NULL" { None } else { Some(s.clone()) }),
        signature: row.get(6).and_then(|s| if s.is_empty() || s == "NULL" { None } else { Some(s.clone()) }),
        similarity: None,
    })
}

/// Parse a row into NodeDetails
fn parse_node_details_row(row: &[String]) -> Result<NodeDetails, AppError> {
    if row.len() < 10 {
        return Err(AppError::InternalError("Invalid node details row".to_string()));
    }

    Ok(NodeDetails {
        qualified_name: row.get(0).cloned().unwrap_or_default(),
        node_type: row.get(1).cloned().unwrap_or_default().to_lowercase(),
        name: row.get(2).cloned().unwrap_or_default(),
        file_path: row.get(3).cloned().unwrap_or_default(),
        line_start: row.get(4).and_then(|s| s.parse().ok()).unwrap_or(0),
        line_end: row.get(5).and_then(|s| s.parse().ok()).unwrap_or(0),
        language: row.get(6).cloned().unwrap_or_default(),
        signature: row.get(7).and_then(|s| if s.is_empty() || s == "NULL" { None } else { Some(s.clone()) }),
        return_type: row.get(8).and_then(|s| if s.is_empty() || s == "NULL" { None } else { Some(s.clone()) }),
        parameters: row.get(9)
            .and_then(|s| serde_json::from_str::<Vec<serde_json::Value>>(s).ok())
            .map(|params| {
                params.into_iter().filter_map(|p| {
                    Some(NodeParameterInfo {
                        name: p.get("name")?.as_str()?.to_string(),
                        param_type: p.get("type").and_then(|t| t.as_str()).unwrap_or("").to_string(),
                        default_value: p.get("default").and_then(|d| d.as_str().map(|s| s.to_string())),
                    })
                }).collect()
            })
            .unwrap_or_default(),
        modifiers: row.get(10)
            .and_then(|s| serde_json::from_str(s).ok())
            .unwrap_or_default(),
        extends_class: row.get(11)
            .and_then(|s| serde_json::from_str::<Vec<String>>(s).ok())
            .and_then(|v| v.first().cloned()),
        implements: row.get(12)
            .and_then(|s| serde_json::from_str(s).ok())
            .unwrap_or_default(),
        markers: row.get(13)
            .and_then(|s| serde_json::from_str(s).ok())
            .unwrap_or_default(),
        description: row.get(14).and_then(|s| if s.is_empty() || s == "NULL" { None } else { Some(s.clone()) }),
        business_purpose: row.get(15).and_then(|s| if s.is_empty() || s == "NULL" { None } else { Some(s.clone()) }),
        feature_code: row.get(16).and_then(|s| if s.is_empty() || s == "NULL" { None } else { Some(s.clone()) }),
        source_code: row.get(17).and_then(|s| if s.is_empty() || s == "NULL" { None } else { Some(s.clone()) }),
        relationships: None,
    })
}

/// Parse a row into MethodSummary
fn parse_method_summary_row(row: &[String]) -> Option<MethodSummary> {
    if row.len() < 6 {
        return None;
    }

    Some(MethodSummary {
        qualified_name: row.get(0).cloned().unwrap_or_default(),
        name: row.get(1).cloned().unwrap_or_default(),
        signature: row.get(2).cloned().unwrap_or_default(),
        return_type: row.get(3).cloned().unwrap_or_default(),
        visibility: row.get(4).cloned().unwrap_or_else(|| "public".to_string()),
        is_static: row.get(5).map(|s| s == "true" || s == "1").unwrap_or(false),
        parameters: row.get(6)
            .and_then(|s| serde_json::from_str::<Vec<serde_json::Value>>(s).ok())
            .map(|params| {
                params.into_iter().filter_map(|p| {
                    Some(NodeParameterInfo {
                        name: p.get("name")?.as_str()?.to_string(),
                        param_type: p.get("type").and_then(|t| t.as_str()).unwrap_or("").to_string(),
                        default_value: p.get("default").and_then(|d| d.as_str().map(|s| s.to_string())),
                    })
                }).collect()
            })
            .unwrap_or_default(),
        markers: row.get(7)
            .and_then(|s| serde_json::from_str(s).ok())
            .unwrap_or_default(),
    })
}

/// Parse a row into RelationshipResult
fn parse_relationship_result_row(row: &[String], direction: &str) -> Option<RelationshipResult> {
    if row.len() < 5 {
        return None;
    }

    Some(RelationshipResult {
        relationship_type: row.get(0).cloned().unwrap_or_default(),
        direction: direction.to_string(),
        target: NodeSummary {
            qualified_name: row.get(1).cloned().unwrap_or_default(),
            node_type: row.get(2).cloned().unwrap_or_default().to_lowercase(),
            name: row.get(3).cloned().unwrap_or_default(),
            file_path: row.get(4).cloned().unwrap_or_default(),
            language: row.get(5).cloned().unwrap_or_default(),
            description: None,
            signature: None,
            similarity: None,
        },
    })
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
    fn test_map_node_type_to_label() {
        assert_eq!(map_node_type_to_label("class"), "Class");
        assert_eq!(map_node_type_to_label("CLASS"), "Class");
        assert_eq!(map_node_type_to_label("method"), "Method");
        assert_eq!(map_node_type_to_label("function"), "Function");
        assert_eq!(map_node_type_to_label("unknown"), "unknown");
    }

    #[test]
    fn test_escape_cypher_string() {
        assert_eq!(escape_cypher_string("test"), "test");
        assert_eq!(escape_cypher_string("it's"), "it\\'s");
        assert_eq!(escape_cypher_string("line\nbreak"), "line\\nbreak");
        assert_eq!(escape_cypher_string("path\\to\\file"), "path\\\\to\\\\file");
    }

    #[test]
    fn test_parse_node_summary_row() {
        let row = vec![
            "com.example.UserController".to_string(),
            "Class".to_string(),
            "UserController".to_string(),
            "src/main/java/com/example/UserController.java".to_string(),
            "java".to_string(),
            "Handles user requests".to_string(),
            "public class UserController".to_string(),
        ];

        let summary = parse_node_summary_row(&row).unwrap();
        assert_eq!(summary.qualified_name, "com.example.UserController");
        assert_eq!(summary.node_type, "class");
        assert_eq!(summary.name, "UserController");
        assert_eq!(summary.language, "java");
        assert!(summary.description.is_some());
    }

    #[test]
    fn test_parse_node_summary_row_minimal() {
        let row = vec![
            "func".to_string(),
            "Function".to_string(),
            "func".to_string(),
            "main.py".to_string(),
            "python".to_string(),
        ];

        let summary = parse_node_summary_row(&row).unwrap();
        assert_eq!(summary.qualified_name, "func");
        assert!(summary.description.is_none());
    }

    #[test]
    fn test_parse_node_summary_row_empty() {
        let row: Vec<String> = vec![];
        assert!(parse_node_summary_row(&row).is_none());
    }

    #[test]
    fn test_parse_method_summary_row() {
        let row = vec![
            "com.example.UserController.listUsers".to_string(),
            "listUsers".to_string(),
            "public List<User> listUsers()".to_string(),
            "List<User>".to_string(),
            "public".to_string(),
            "false".to_string(),
            "[]".to_string(),
            r#"["@GetMapping"]"#.to_string(),
        ];

        let method = parse_method_summary_row(&row).unwrap();
        assert_eq!(method.name, "listUsers");
        assert_eq!(method.visibility, "public");
        assert!(!method.is_static);
        assert!(method.markers.contains(&"@GetMapping".to_string()));
    }
}
