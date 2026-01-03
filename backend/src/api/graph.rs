/// Graph Query API endpoints
///
/// This module provides HTTP endpoints for querying the code graph:
/// - GET /api/projects/{id}/graph/nodes - Get nodes by type
/// - GET /api/projects/{id}/graph/node/{qname} - Get single node details
/// - GET /api/projects/{id}/graph/edges - Get relationships
/// - GET /api/projects/{id}/graph/call-graph/{qname} - Get call graph for a node
/// - GET /api/projects/{id}/graph/stats - Get graph statistics
/// - POST /api/projects/{id}/graph/query - Execute custom Cypher query
///
/// ## Schema V2 Migration
/// This module supports both legacy node_type and new definition_type fields.
/// - Response structs include both fields for backward compatibility
/// - Query parameters accept both node_type and definition_type (aliased)
/// - Use definition_type for new implementations

use actix_web::{web, HttpResponse, Responder};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use crate::db::graph_schema::get_graph_name;
use crate::db::FalkorDBClient;
use crate::error::AppError;
use crate::services::ProjectService;

// ============================================================================
// Response Types
// ============================================================================

/// Graph node representation with both legacy and V2 schema support
///
/// ## Schema V2 Migration
/// - `node_type`: Legacy field (V1) - kept for backward compatibility
/// - `definition_type`: New field (V2) - semantic type for code definitions
///
/// For code definitions (Class, Method, Function, etc.):
/// - Both fields will have the same value during transition
/// - Frontend should prefer `definition_type` for new code
///
/// Example: A method node will have:
/// - `node_type: "Method"` (V1 compatibility)
/// - `definition_type: "Method"` (V2 semantic type)
#[derive(Debug, Serialize)]
pub struct GraphNode {
    pub id: String,
    /// Legacy node type (V1) - kept for backward compatibility
    /// @deprecated Use definition_type for code entities
    pub node_type: String,
    /// V2 semantic type for code definitions
    /// Values: Class, Interface, Enum, Function, Method, Constructor, etc.
    pub definition_type: String,
    pub qualified_name: String,
    pub name: String,
    pub file_path: Option<String>,
    pub start_line: Option<i32>,
    pub end_line: Option<i32>,
    /// AI-generated description optimized for semantic search
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Node classifications from enrichment (e.g., ["Entity"], ["Controller"])
    #[serde(skip_serializing_if = "Option::is_none")]
    pub node_classifications: Option<Vec<String>>,
    /// Custom enrichment data as JSON object
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_enrichment_data: Option<serde_json::Value>,
    pub properties: HashMap<String, serde_json::Value>,
}

#[derive(Debug, Serialize)]
pub struct GraphEdge {
    pub id: String,
    pub edge_type: String,
    pub source: String,
    pub target: String,
    pub properties: HashMap<String, serde_json::Value>,
}

#[derive(Debug, Serialize)]
pub struct GraphData {
    pub nodes: Vec<GraphNode>,
    pub edges: Vec<GraphEdge>,
}

/// Node statistics with both legacy and V2 schema support
#[derive(Debug, Serialize)]
pub struct NodeStats {
    /// Legacy node type (V1) - kept for backward compatibility
    /// @deprecated Use definition_type
    pub node_type: String,
    /// V2 semantic type for code definitions
    pub definition_type: String,
    pub count: i64,
}

#[derive(Debug, Serialize)]
pub struct EdgeStats {
    pub edge_type: String,
    pub count: i64,
}

#[derive(Debug, Serialize)]
pub struct GraphStats {
    pub total_nodes: i64,
    pub total_edges: i64,
    pub nodes_by_type: Vec<NodeStats>,
    pub edges_by_type: Vec<EdgeStats>,
}

// ============================================================================
// Query Parameters
// ============================================================================

/// Query parameters for GET /graph/nodes
///
/// ## Schema V2 Migration
/// Accepts both `node_type` (legacy) and `definition_type` (V2) parameters.
/// If both are provided, `definition_type` takes precedence.
#[derive(Debug, Deserialize)]
pub struct NodesQuery {
    /// Legacy node type filter (V1) - kept for backward compatibility
    /// @deprecated Use definition_type
    pub node_type: Option<String>,
    /// V2 semantic type filter
    /// Values: Class, Interface, Enum, Function, Method, Constructor, etc.
    #[serde(alias = "node_type")]
    pub definition_type: Option<String>,
    pub limit: Option<i32>,
    pub offset: Option<i32>,
    pub search: Option<String>,
}

impl NodesQuery {
    /// Get the effective type filter (prefers definition_type over node_type)
    pub fn get_type_filter(&self) -> Option<&String> {
        self.definition_type.as_ref().or(self.node_type.as_ref())
    }
}

#[derive(Debug, Deserialize)]
pub struct EdgesQuery {
    pub edge_type: Option<String>,
    pub limit: Option<i32>,
    pub offset: Option<i32>,
}

#[derive(Debug, Deserialize)]
pub struct CallGraphQuery {
    pub depth: Option<i32>,
    pub direction: Option<String>, // "outgoing", "incoming", "both"
}

#[derive(Debug, Deserialize)]
pub struct CypherQueryRequest {
    pub cypher: String,
}

#[derive(Debug, Serialize)]
pub struct CypherQueryResponse {
    pub data: Vec<Vec<serde_json::Value>>,
    pub columns: Vec<String>,
    pub execution_time_ms: f64,
}

// ============================================================================
// Schema Constants
// ============================================================================

/// Structural node labels in the graph (V2 Schema)
/// - FileNode: individual source files
/// - DirectoryNode: directories/packages/folders
const STRUCTURAL_NODE_LABELS: &[&str] = &["FileNode", "DirectoryNode"];

/// Mapping from user-friendly names to graph labels
/// Used when filtering by type in API queries
const STRUCTURAL_TYPE_MAPPINGS: &[(&str, &str)] = &[
    ("File", "FileNode"),
    ("FileNode", "FileNode"),
    ("Package", "DirectoryNode"),
    ("Folder", "DirectoryNode"),
    ("DirectoryNode", "DirectoryNode"),
];

/// Check if a type is a structural type
fn is_structural_type(type_name: &str) -> bool {
    STRUCTURAL_TYPE_MAPPINGS.iter().any(|(name, _)| *name == type_name)
}

/// Get the graph label for a structural type
fn get_structural_label(type_name: &str) -> Option<&'static str> {
    STRUCTURAL_TYPE_MAPPINGS
        .iter()
        .find(|(name, _)| *name == type_name)
        .map(|(_, label)| *label)
}

// ============================================================================
// Helper Functions
// ============================================================================

/// Parse a node from FalkorDB query result
///
/// ## Schema V2 Migration
/// - `definition_type` parameter: The semantic type (Class, Method, Function, etc.)
/// - Both `node_type` and `definition_type` in response are set to the same value
///   during the transition period for backward compatibility.
/// - New fields (description, node_classifications, custom_enrichment_data) default to None
fn parse_node_from_result(row: &[String], definition_type: &str) -> Option<GraphNode> {
    // FalkorDB returns nodes as formatted strings, we need to parse them
    // Format varies based on query, this is a simplified parser
    if row.is_empty() {
        return None;
    }

    // Try to parse the row data
    let mut properties = HashMap::new();
    let mut qn = String::new();
    let mut name = String::new();
    let mut file_path = None;
    let mut start_line = None;
    let mut end_line = None;

    for (i, val) in row.iter().enumerate() {
        match i {
            0 => qn = val.clone(),
            1 => name = val.clone(),
            2 => file_path = if val.is_empty() { None } else { Some(val.clone()) },
            3 => start_line = val.parse().ok(),
            4 => end_line = val.parse().ok(),
            _ => {
                properties.insert(
                    format!("col_{}", i),
                    serde_json::Value::String(val.clone()),
                );
            }
        }
    }

    Some(GraphNode {
        id: qn.clone(),
        // V1: node_type for backward compatibility
        node_type: definition_type.to_string(),
        // V2: definition_type for semantic type
        definition_type: definition_type.to_string(),
        qualified_name: qn,
        name,
        file_path,
        start_line,
        end_line,
        // New enrichment fields - default to None for legacy queries
        description: None,
        node_classifications: None,
        custom_enrichment_data: None,
        properties,
    })
}

/// Parse a node from FalkorDB query result with definition_type from the row
///
/// ## Schema V2 Support
/// This variant reads definition_type from column index 5 if available.
/// Extended columns (optional):
/// - Column 6: description (AI-generated)
/// - Column 7: node_classifications (JSON array string)
/// - Column 8: custom_enrichment_data (JSON object string)
fn parse_node_from_result_v2(row: &[String]) -> Option<GraphNode> {
    if row.is_empty() {
        return None;
    }

    let mut properties = HashMap::new();
    let qn = row.get(0).cloned().unwrap_or_default();
    let name = row.get(1).cloned().unwrap_or_default();
    let file_path = row.get(2).filter(|s| !s.is_empty()).cloned();
    let start_line = row.get(3).and_then(|s| s.parse().ok());
    let end_line = row.get(4).and_then(|s| s.parse().ok());
    // Column 5: definition_type from query
    let definition_type = row.get(5).cloned().unwrap_or_else(|| "Unknown".to_string());

    // Column 6: description (optional)
    let description = row.get(6)
        .filter(|s| !s.is_empty() && *s != "null")
        .cloned();

    // Column 7: node_classifications (optional, JSON array string)
    let node_classifications: Option<Vec<String>> = row.get(7)
        .filter(|s| !s.is_empty() && *s != "null" && *s != "[]")
        .and_then(|s| serde_json::from_str(s).ok());

    // Column 8: custom_enrichment_data (optional, JSON object string)
    let custom_enrichment_data: Option<serde_json::Value> = row.get(8)
        .filter(|s| !s.is_empty() && *s != "null" && *s != "{}")
        .and_then(|s| serde_json::from_str(s).ok());

    if qn.is_empty() {
        return None;
    }

    // Add any extra columns as properties (starting from index 9)
    for (i, val) in row.iter().enumerate().skip(9) {
        if !val.is_empty() {
            properties.insert(
                format!("col_{}", i),
                serde_json::Value::String(val.clone()),
            );
        }
    }

    Some(GraphNode {
        id: qn.clone(),
        node_type: definition_type.clone(),
        definition_type,
        qualified_name: qn,
        name,
        file_path,
        start_line,
        end_line,
        description,
        node_classifications,
        custom_enrichment_data,
        properties,
    })
}

fn parse_edge_from_result(row: &[String], edge_type: &str) -> Option<GraphEdge> {
    if row.len() < 2 {
        return None;
    }

    Some(GraphEdge {
        id: format!("{}->{}:{}", row[0], row[1], edge_type),
        edge_type: edge_type.to_string(),
        source: row[0].clone(),
        target: row[1].clone(),
        properties: HashMap::new(),
    })
}

// ============================================================================
// API Endpoints
// ============================================================================

/// GET /api/projects/{project_id}/graph/nodes
/// Get nodes from the graph, optionally filtered by type
pub async fn get_nodes(
    project_service: web::Data<ProjectService>,
    falkordb_client: web::Data<FalkorDBClient>,
    path: web::Path<String>,
    query: web::Query<NodesQuery>,
) -> Result<impl Responder, AppError> {
    let project_id = path.into_inner();

    // Verify project exists (use internal method, auth is handled by middleware)
    let _ = project_service.get_project_internal(&project_id).await?;

    let graph_name = get_graph_name(&project_id);

    // Check if graph exists
    let graph_exists = falkordb_client
        .graph_exists(&graph_name)
        .map_err(|e| AppError::InternalError(format!("Failed to check graph: {}", e)))?;

    if !graph_exists {
        // Return empty result if graph doesn't exist yet
        return Ok(HttpResponse::Ok().json(GraphData {
            nodes: vec![],
            edges: vec![],
        }));
    }

    let limit = query.limit.unwrap_or(100).min(1000);
    let offset = query.offset.unwrap_or(0);

    // Get effective type filter (prefers definition_type over node_type for V2)
    let type_filter = query.get_type_filter();

    // If specific definition_type/node_type is requested, query just that type
    if let Some(def_type) = type_filter {
        let search_clause = if let Some(ref search) = query.search {
            format!(
                " WHERE n.name CONTAINS '{}' OR n.qualified_name CONTAINS '{}'",
                escape_cypher(search),
                escape_cypher(search)
            )
        } else {
            String::new()
        };

        // Check if it's a structural type (File, Package, Folder, FileNode, DirectoryNode)
        let cypher = if let Some(label) = get_structural_label(def_type) {
            // Structural types use their graph labels
            format!(
                "MATCH (n:{}){} \
                 RETURN n.qualified_name, n.name, n.file_path, n.start_line, n.end_line \
                 SKIP {} LIMIT {}",
                label, search_clause, offset, limit
            )
        } else {
            // Definition types use DefinitionNode with definition_type property
            format!(
                "MATCH (n:DefinitionNode {{definition_type: '{}'}}){} \
                 RETURN n.qualified_name, n.name, n.file_path, n.start_line, n.end_line \
                 SKIP {} LIMIT {}",
                def_type, search_clause, offset, limit
            )
        };

        let result = falkordb_client
            .query_with_stats(&graph_name, &cypher)
            .map_err(|e| AppError::InternalError(format!("Graph query failed: {}", e)))?;

        let nodes: Vec<GraphNode> = result
            .data
            .iter()
            .filter_map(|row| parse_node_from_result(row, def_type))
            .collect();

        return Ok(HttpResponse::Ok().json(GraphData {
            nodes,
            edges: vec![],
        }));
    }

    // No type filter - query DefinitionNode and structural types
    let mut all_nodes = Vec::new();

    // Query all DefinitionNodes
    let search_clause = if let Some(ref search) = query.search {
        format!(
            " WHERE n.name CONTAINS '{}' OR n.qualified_name CONTAINS '{}'",
            escape_cypher(search),
            escape_cypher(search)
        )
    } else {
        String::new()
    };

    let cypher = format!(
        "MATCH (n:DefinitionNode){} \
         RETURN n.qualified_name, n.name, n.file_path, n.start_line, n.end_line, n.definition_type, \
                n.description, n.node_classifications, n.custom_enrichment_data \
         LIMIT {}",
        search_clause,
        limit / 2 // Reserve half for structural nodes
    );

    if let Ok(result) = falkordb_client.query_with_stats(&graph_name, &cypher) {
        for row in &result.data {
            if let Some(node) = parse_node_from_result_v2(row) {
                all_nodes.push(node);
            }
        }
    }

    // Also query structural nodes (File, Package, Folder)
    for struct_type in STRUCTURAL_NODE_LABELS {
        let search_clause = if let Some(ref search) = query.search {
            format!(
                " WHERE n.name CONTAINS '{}' OR n.qualified_name CONTAINS '{}'",
                escape_cypher(search),
                escape_cypher(search)
            )
        } else {
            String::new()
        };

        let cypher = format!(
            "MATCH (n:{}){} \
             RETURN n.qualified_name, n.name, n.file_path, n.start_line, n.end_line \
             LIMIT {}",
            struct_type, search_clause, 20
        );

        match falkordb_client.query_with_stats(&graph_name, &cypher) {
            Ok(result) => {
                for row in &result.data {
                    if let Some(node) = parse_node_from_result(row, struct_type) {
                        all_nodes.push(node);
                    }
                }
            }
            Err(e) => {
                log::debug!("Failed to query {} nodes: {}", struct_type, e);
            }
        }
    }

    // Apply offset and limit
    let nodes: Vec<GraphNode> = all_nodes
        .into_iter()
        .skip(offset as usize)
        .take(limit as usize)
        .collect();

    Ok(HttpResponse::Ok().json(GraphData {
        nodes,
        edges: vec![],
    }))
}

/// GET /api/projects/{project_id}/graph/node/{qname}
/// Get a single node with its relationships
///
/// ## Schema V2 Support
/// - First tries V2 pattern: Query DefinitionNode by qualified_name
/// - Falls back to legacy V1 pattern if V2 fails
/// - Response includes both node_type and definition_type
pub async fn get_node(
    project_service: web::Data<ProjectService>,
    falkordb_client: web::Data<FalkorDBClient>,
    path: web::Path<(String, String)>,
) -> Result<impl Responder, AppError> {
    let (project_id, qname) = path.into_inner();

    // Verify project exists (use internal method, auth is handled by middleware)
    let _ = project_service.get_project_internal(&project_id).await?;

    let graph_name = get_graph_name(&project_id);

    // Check if graph exists
    let graph_exists = falkordb_client
        .graph_exists(&graph_name)
        .map_err(|e| AppError::InternalError(format!("Failed to check graph: {}", e)))?;

    if !graph_exists {
        return Err(AppError::NotFound(format!("Graph not found for project")));
    }

    let mut found_type = "Unknown".to_string();
    let mut node_data: Option<Vec<String>> = None;

    // Query DefinitionNode (with enrichment fields)
    let query = format!(
        "MATCH (n:DefinitionNode {{qualified_name: '{}'}}) \
         RETURN n.qualified_name, n.name, n.file_path, n.start_line, n.end_line, \
                n.signature, n.docstring, n.language, n.definition_type, \
                n.description, n.node_classifications, n.custom_enrichment_data",
        escape_cypher(&qname)
    );

    if let Ok(result) = falkordb_client.query_with_stats(&graph_name, &query) {
        if !result.data.is_empty() {
            let row = &result.data[0];
            // definition_type is at index 8
            found_type = row.get(8).cloned().unwrap_or_else(|| "Unknown".to_string());
            node_data = Some(row.clone());
        }
    }

    // If not found in DefinitionNode, try structural nodes (File, Package, Folder)
    if node_data.is_none() {
        for struct_type in STRUCTURAL_NODE_LABELS {
            let node_query = format!(
                "MATCH (n:{} {{qualified_name: '{}'}}) \
                 RETURN n.qualified_name, n.name, n.file_path, n.start_line, n.end_line, \
                        n.signature, n.docstring, n.language",
                struct_type,
                escape_cypher(&qname)
            );

            if let Ok(result) = falkordb_client.query_with_stats(&graph_name, &node_query) {
                if !result.data.is_empty() {
                    found_type = struct_type.to_string();
                    node_data = Some(result.data[0].clone());
                    break;
                }
            }
        }
    }

    let row = node_data.ok_or_else(|| AppError::NotFound(format!("Node not found: {}", qname)))?;
    let definition_type = found_type;

    let mut properties = HashMap::new();
    if row.len() > 5 && !row[5].is_empty() {
        properties.insert(
            "signature".to_string(),
            serde_json::Value::String(row[5].clone()),
        );
    }
    if row.len() > 6 && !row[6].is_empty() {
        properties.insert(
            "docstring".to_string(),
            serde_json::Value::String(row[6].clone()),
        );
    }
    if row.len() > 7 && !row[7].is_empty() {
        properties.insert(
            "language".to_string(),
            serde_json::Value::String(row[7].clone()),
        );
    }

    // Parse new enrichment fields (indices 9, 10, 11 in V2 query)
    let description = row.get(9)
        .filter(|s| !s.is_empty() && *s != "null")
        .cloned();

    let node_classifications: Option<Vec<String>> = row.get(10)
        .filter(|s| !s.is_empty() && *s != "null" && *s != "[]")
        .and_then(|s| serde_json::from_str(s).ok());

    let custom_enrichment_data: Option<serde_json::Value> = row.get(11)
        .filter(|s| !s.is_empty() && *s != "null" && *s != "{}")
        .and_then(|s| serde_json::from_str(s).ok());

    let node = GraphNode {
        id: row[0].clone(),
        // V1: node_type for backward compatibility
        node_type: definition_type.clone(),
        // V2: definition_type for semantic type
        definition_type,
        qualified_name: row[0].clone(),
        name: row.get(1).cloned().unwrap_or_default(),
        file_path: row.get(2).filter(|s| !s.is_empty()).cloned(),
        start_line: row.get(3).and_then(|s| s.parse().ok()),
        end_line: row.get(4).and_then(|s| s.parse().ok()),
        description,
        node_classifications,
        custom_enrichment_data,
        properties,
    };

    // Get relationships
    let rel_query = format!(
        "MATCH (n {{qualified_name: '{}'}})-[r]->(m) \
         RETURN n.qualified_name, m.qualified_name, type(r) \
         UNION \
         MATCH (m)-[r]->(n {{qualified_name: '{}'}}) \
         RETURN m.qualified_name, n.qualified_name, type(r)",
        escape_cypher(&qname),
        escape_cypher(&qname)
    );

    let rel_result = falkordb_client
        .query_with_stats(&graph_name, &rel_query)
        .map_err(|e| AppError::InternalError(format!("Graph query failed: {}", e)))?;

    let edges: Vec<GraphEdge> = rel_result
        .data
        .iter()
        .filter_map(|row| {
            if row.len() >= 3 {
                Some(GraphEdge {
                    id: format!("{}->{}:{}", row[0], row[1], row[2]),
                    edge_type: row[2].clone(),
                    source: row[0].clone(),
                    target: row[1].clone(),
                    properties: HashMap::new(),
                })
            } else {
                None
            }
        })
        .collect();

    Ok(HttpResponse::Ok().json(GraphData {
        nodes: vec![node],
        edges,
    }))
}

/// GET /api/projects/{project_id}/graph/edges
/// Get edges from the graph, optionally filtered by type
pub async fn get_edges(
    project_service: web::Data<ProjectService>,
    falkordb_client: web::Data<FalkorDBClient>,
    path: web::Path<String>,
    query: web::Query<EdgesQuery>,
) -> Result<impl Responder, AppError> {
    let project_id = path.into_inner();

    // Verify project exists (use internal method, auth is handled by middleware)
    let _ = project_service.get_project_internal(&project_id).await?;

    let graph_name = get_graph_name(&project_id);

    // Check if graph exists
    let graph_exists = falkordb_client
        .graph_exists(&graph_name)
        .map_err(|e| AppError::InternalError(format!("Failed to check graph: {}", e)))?;

    if !graph_exists {
        return Ok(HttpResponse::Ok().json(GraphData {
            nodes: vec![],
            edges: vec![],
        }));
    }

    let limit = query.limit.unwrap_or(100).min(1000);
    let offset = query.offset.unwrap_or(0);

    // If specific edge type requested
    if let Some(ref edge_type) = query.edge_type {
        let cypher = format!(
            "MATCH (a)-[r:{}]->(b) \
             RETURN a.qualified_name, b.qualified_name \
             SKIP {} LIMIT {}",
            edge_type, offset, limit
        );

        let result = falkordb_client
            .query_with_stats(&graph_name, &cypher)
            .map_err(|e| AppError::InternalError(format!("Graph query failed: {}", e)))?;

        let edges: Vec<GraphEdge> = result
            .data
            .iter()
            .filter_map(|row| {
                if row.len() >= 2 {
                    Some(GraphEdge {
                        id: format!("{}->{}:{}", row[0], row[1], edge_type),
                        edge_type: edge_type.clone(),
                        source: row[0].clone(),
                        target: row[1].clone(),
                        properties: HashMap::new(),
                    })
                } else {
                    None
                }
            })
            .collect();

        return Ok(HttpResponse::Ok().json(GraphData {
            nodes: vec![],
            edges,
        }));
    }

    // No type filter - query each type separately
    let edge_types = [
        "CALLS", "DEFINES", "DEFINES_METHOD", "INHERITS", "IMPLEMENTS",
        "IMPORTS", "CONTAINS_FILE", "CONTAINS_MODULE", "BELONGS_TO_MODULE",
        // File-to-File relationships (File Enrichment Feature)
        "FILE_DIRECT_MATCH", "FILE_PARTIAL_MATCH", "FILE_REFERENCES", "FILE_UTILITY",
    ];

    let mut all_edges = Vec::new();
    let per_type_limit = (limit as usize / edge_types.len()).max(20);

    for edge_type in &edge_types {
        let cypher = format!(
            "MATCH (a)-[r:{}]->(b) \
             RETURN a.qualified_name, b.qualified_name \
             LIMIT {}",
            edge_type, per_type_limit
        );

        match falkordb_client.query_with_stats(&graph_name, &cypher) {
            Ok(result) => {
                for row in &result.data {
                    if row.len() >= 2 {
                        all_edges.push(GraphEdge {
                            id: format!("{}->{}:{}", row[0], row[1], edge_type),
                            edge_type: edge_type.to_string(),
                            source: row[0].clone(),
                            target: row[1].clone(),
                            properties: HashMap::new(),
                        });
                    }
                }
            }
            Err(e) => {
                log::warn!("Failed to query {} edges: {}", edge_type, e);
            }
        }

        if all_edges.len() >= limit as usize {
            break;
        }
    }

    // Apply offset and limit
    let edges: Vec<GraphEdge> = all_edges
        .into_iter()
        .skip(offset as usize)
        .take(limit as usize)
        .collect();

    Ok(HttpResponse::Ok().json(GraphData {
        nodes: vec![],
        edges,
    }))
}

/// GET /api/projects/{project_id}/graph/call-graph/{qname}
/// Get the call graph for a specific function/method
pub async fn get_call_graph(
    project_service: web::Data<ProjectService>,
    falkordb_client: web::Data<FalkorDBClient>,
    path: web::Path<(String, String)>,
    query: web::Query<CallGraphQuery>,
) -> Result<impl Responder, AppError> {
    let (project_id, qname) = path.into_inner();

    // Verify project exists (use internal method, auth is handled by middleware)
    let _ = project_service.get_project_internal(&project_id).await?;

    let graph_name = get_graph_name(&project_id);

    // Check if graph exists
    let graph_exists = falkordb_client
        .graph_exists(&graph_name)
        .map_err(|e| AppError::InternalError(format!("Failed to check graph: {}", e)))?;

    if !graph_exists {
        return Err(AppError::NotFound(format!("Graph not found for project")));
    }

    let depth = query.depth.unwrap_or(2).min(5);
    let direction = query.direction.as_deref().unwrap_or("both");

    let mut nodes = Vec::new();
    let mut edges = Vec::new();
    let mut seen_nodes = std::collections::HashSet::new();

    // Get the root node from DefinitionNode (callable types: Function, Method, Constructor)
    let root_query = format!(
        "MATCH (n:DefinitionNode {{qualified_name: '{}'}}) \
         WHERE n.definition_type IN ['Function', 'Method', 'Constructor', 'AsyncFunction', 'AsyncMethod'] \
         RETURN n.qualified_name, n.name, n.file_path, n.start_line, n.end_line, n.definition_type",
        escape_cypher(&qname)
    );

    let mut root_found = false;
    let mut root_type = "Function".to_string();

    if let Ok(result) = falkordb_client.query_with_stats(&graph_name, &root_query) {
        if !result.data.is_empty() {
            for row in &result.data {
                if let Some(node) = parse_node_from_result_v2(row) {
                    root_type = node.definition_type.clone();
                    seen_nodes.insert(node.qualified_name.clone());
                    nodes.push(node);
                    root_found = true;
                }
            }
        }
    }

    if !root_found {
        return Err(AppError::NotFound(format!("Node not found: {}", qname)));
    }

    // Get outgoing calls (what this function calls)
    if direction == "outgoing" || direction == "both" {
        let outgoing_query = format!(
            "MATCH path = (n:DefinitionNode {{qualified_name: '{}'}})-[:CALLS*1..{}]->(m:DefinitionNode) \
             UNWIND relationships(path) AS r \
             WITH startNode(r) AS from, endNode(r) AS to \
             RETURN from.qualified_name, to.qualified_name, from.name, to.name, \
                    from.file_path, to.file_path, from.definition_type, to.definition_type",
            escape_cypher(&qname),
            depth
        );

        if let Ok(result) = falkordb_client.query_with_stats(&graph_name, &outgoing_query) {
            for row in &result.data {
                if row.len() >= 8 {
                    let from_type = row.get(6).cloned().unwrap_or_else(|| "Function".to_string());
                    let to_type = row.get(7).cloned().unwrap_or_else(|| "Function".to_string());

                    // Add source node if not seen
                    if !seen_nodes.contains(&row[0]) {
                        seen_nodes.insert(row[0].clone());
                        nodes.push(GraphNode {
                            id: row[0].clone(),
                            node_type: from_type.clone(),
                            definition_type: from_type,
                            qualified_name: row[0].clone(),
                            name: row[2].clone(),
                            file_path: if row[4].is_empty() { None } else { Some(row[4].clone()) },
                            start_line: None,
                            end_line: None,
                            description: None,
                            node_classifications: None,
                            custom_enrichment_data: None,
                            properties: HashMap::new(),
                        });
                    }

                    // Add target node if not seen
                    if !seen_nodes.contains(&row[1]) {
                        seen_nodes.insert(row[1].clone());
                        nodes.push(GraphNode {
                            id: row[1].clone(),
                            node_type: to_type.clone(),
                            definition_type: to_type,
                            qualified_name: row[1].clone(),
                            name: row[3].clone(),
                            file_path: if row[5].is_empty() { None } else { Some(row[5].clone()) },
                            start_line: None,
                            end_line: None,
                            description: None,
                            node_classifications: None,
                            custom_enrichment_data: None,
                            properties: HashMap::new(),
                        });
                    }

                    edges.push(GraphEdge {
                        id: format!("{}->{}:CALLS", row[0], row[1]),
                        edge_type: "CALLS".to_string(),
                        source: row[0].clone(),
                        target: row[1].clone(),
                        properties: HashMap::new(),
                    });
                }
            }
        }
    }

    // Get incoming calls (what calls this function)
    if direction == "incoming" || direction == "both" {
        let incoming_query = format!(
            "MATCH path = (m:DefinitionNode)-[:CALLS*1..{}]->(n:DefinitionNode {{qualified_name: '{}'}}) \
             UNWIND relationships(path) AS r \
             WITH startNode(r) AS from, endNode(r) AS to \
             RETURN from.qualified_name, to.qualified_name, from.name, to.name, \
                    from.file_path, to.file_path, from.definition_type, to.definition_type",
            depth,
            escape_cypher(&qname)
        );

        if let Ok(result) = falkordb_client.query_with_stats(&graph_name, &incoming_query) {
            for row in &result.data {
                if row.len() >= 8 {
                    let from_type = row.get(6).cloned().unwrap_or_else(|| "Function".to_string());
                    let to_type = row.get(7).cloned().unwrap_or_else(|| "Function".to_string());

                    // Add source node if not seen
                    if !seen_nodes.contains(&row[0]) {
                        seen_nodes.insert(row[0].clone());
                        nodes.push(GraphNode {
                            id: row[0].clone(),
                            node_type: from_type.clone(),
                            definition_type: from_type,
                            qualified_name: row[0].clone(),
                            name: row[2].clone(),
                            file_path: if row[4].is_empty() { None } else { Some(row[4].clone()) },
                            start_line: None,
                            end_line: None,
                            description: None,
                            node_classifications: None,
                            custom_enrichment_data: None,
                            properties: HashMap::new(),
                        });
                    }

                    // Add target node if not seen
                    if !seen_nodes.contains(&row[1]) {
                        seen_nodes.insert(row[1].clone());
                        nodes.push(GraphNode {
                            id: row[1].clone(),
                            node_type: to_type.clone(),
                            definition_type: to_type,
                            qualified_name: row[1].clone(),
                            name: row[3].clone(),
                            file_path: if row[5].is_empty() { None } else { Some(row[5].clone()) },
                            start_line: None,
                            end_line: None,
                            description: None,
                            node_classifications: None,
                            custom_enrichment_data: None,
                            properties: HashMap::new(),
                        });
                    }

                    edges.push(GraphEdge {
                        id: format!("{}->{}:CALLS", row[0], row[1]),
                        edge_type: "CALLS".to_string(),
                        source: row[0].clone(),
                        target: row[1].clone(),
                        properties: HashMap::new(),
                    });
                }
            }
        }
    }

    Ok(HttpResponse::Ok().json(GraphData { nodes, edges }))
}

/// GET /api/projects/{project_id}/graph/full
/// Get ALL nodes and edges from the graph (no pagination)
///
/// ## Schema V2 Support
/// - First tries V2 pattern: Query DefinitionNode with definition_type
/// - Falls back to V1 pattern if V2 returns no results
/// - Response includes both node_type and definition_type
pub async fn get_full_graph(
    project_service: web::Data<ProjectService>,
    falkordb_client: web::Data<FalkorDBClient>,
    path: web::Path<String>,
) -> Result<impl Responder, AppError> {
    let project_id = path.into_inner();

    // Verify project exists
    let _ = project_service.get_project_internal(&project_id).await?;

    let graph_name = get_graph_name(&project_id);

    // Check if graph exists
    let graph_exists = falkordb_client
        .graph_exists(&graph_name)
        .map_err(|e| AppError::InternalError(format!("Failed to check graph: {}", e)))?;

    if !graph_exists {
        return Ok(HttpResponse::Ok().json(GraphData {
            nodes: vec![],
            edges: vec![],
        }));
    }

    let mut all_nodes = Vec::new();
    let mut all_edges = Vec::new();

    // Query all DefinitionNodes (with enrichment fields)
    let query = "MATCH (n:DefinitionNode) \
         RETURN n.qualified_name, n.name, n.file_path, n.start_line, n.end_line, n.definition_type, \
                n.description, n.node_classifications, n.custom_enrichment_data";

    if let Ok(result) = falkordb_client.query_with_stats(&graph_name, query) {
        for row in &result.data {
            if let Some(node) = parse_node_from_result_v2(row) {
                all_nodes.push(node);
            }
        }
    }

    // Also query structural nodes (File, Package, Folder)
    for struct_type in STRUCTURAL_NODE_LABELS {
        let cypher = format!(
            "MATCH (n:{}) \
             RETURN n.qualified_name, n.name, n.file_path, n.start_line, n.end_line",
            struct_type
        );

        match falkordb_client.query_with_stats(&graph_name, &cypher) {
            Ok(result) => {
                for row in &result.data {
                    if let Some(node) = parse_node_from_result(row, struct_type) {
                        all_nodes.push(node);
                    }
                }
            }
            Err(e) => {
                log::debug!("Failed to query {} nodes: {}", struct_type, e);
            }
        }
    }

    // Query ALL edges by type (no limit)
    let edge_types = [
        "CALLS", "DEFINES", "DEFINES_METHOD", "INHERITS", "IMPLEMENTS",
        "IMPORTS", "EXPORTS", "CONTAINS_PACKAGE", "CONTAINS_FOLDER",
        "CONTAINS_FILE", "CONTAINS_MODULE", "BELONGS_TO_MODULE", "DEPENDS_ON_EXTERNAL",
        "OVERRIDES", "USES_TYPE", "DEPENDS_ON", "BELONGS_TO_FEATURE",
        "HAS_FEATURE", "REFERENCES", "DEFINED_IN",
        // File-to-File relationships (File Enrichment Feature)
        "FILE_DIRECT_MATCH", "FILE_PARTIAL_MATCH", "FILE_REFERENCES", "FILE_UTILITY",
    ];

    for edge_type in &edge_types {
        let cypher = format!(
            "MATCH (a)-[r:{}]->(b) \
             RETURN a.qualified_name, b.qualified_name",
            edge_type
        );

        match falkordb_client.query_with_stats(&graph_name, &cypher) {
            Ok(result) => {
                for row in &result.data {
                    if row.len() >= 2 && !row[0].is_empty() && !row[1].is_empty() {
                        all_edges.push(GraphEdge {
                            id: format!("{}->{}:{}", row[0], row[1], edge_type),
                            edge_type: edge_type.to_string(),
                            source: row[0].clone(),
                            target: row[1].clone(),
                            properties: HashMap::new(),
                        });
                    }
                }
            }
            Err(e) => {
                log::warn!("Failed to query {} edges: {}", edge_type, e);
            }
        }
    }

    log::info!(
        "Full graph query: {} nodes, {} edges for project {}",
        all_nodes.len(),
        all_edges.len(),
        project_id
    );

    Ok(HttpResponse::Ok().json(GraphData {
        nodes: all_nodes,
        edges: all_edges,
    }))
}

/// GET /api/projects/{project_id}/graph/stats
/// Get statistics about the graph
///
/// ## Schema V2 Support
/// - First tries V2 pattern: Query DefinitionNode grouped by definition_type
/// - Falls back to V1 pattern if V2 returns no results
/// - Response NodeStats includes both node_type and definition_type
pub async fn get_stats(
    project_service: web::Data<ProjectService>,
    falkordb_client: web::Data<FalkorDBClient>,
    path: web::Path<String>,
) -> Result<impl Responder, AppError> {
    let project_id = path.into_inner();

    // Verify project exists (use internal method, auth is handled by middleware)
    let _ = project_service.get_project_internal(&project_id).await?;

    let graph_name = get_graph_name(&project_id);

    // Check if graph exists
    let graph_exists = falkordb_client
        .graph_exists(&graph_name)
        .map_err(|e| AppError::InternalError(format!("Failed to check graph: {}", e)))?;

    if !graph_exists {
        // Return empty stats if graph doesn't exist yet
        return Ok(HttpResponse::Ok().json(GraphStats {
            total_nodes: 0,
            total_edges: 0,
            nodes_by_type: vec![],
            edges_by_type: vec![],
        }));
    }

    let mut nodes_by_type = Vec::new();
    let mut total_nodes: i64 = 0;

    // Query DefinitionNode grouped by definition_type
    let query = "MATCH (n:DefinitionNode) \
         RETURN n.definition_type, count(n) as cnt \
         ORDER BY cnt DESC";

    if let Ok(result) = falkordb_client.query_with_stats(&graph_name, query) {
        for row in &result.data {
            if row.len() >= 2 {
                let def_type = row.get(0).cloned().unwrap_or_else(|| "Unknown".to_string());
                if let Ok(count) = row.get(1).map_or(Ok(0), |s| s.parse::<i64>()) {
                    if count > 0 && !def_type.is_empty() {
                        nodes_by_type.push(NodeStats {
                            node_type: def_type.clone(),
                            definition_type: def_type,
                            count,
                        });
                        total_nodes += count;
                    }
                }
            }
        }
    }

    // Also count structural nodes
    for struct_type in STRUCTURAL_NODE_LABELS {
        let query = format!("MATCH (n:{}) RETURN count(n)", struct_type);
        if let Ok(result) = falkordb_client.query_with_stats(&graph_name, &query) {
            if let Some(row) = result.data.first() {
                if let Some(count_str) = row.first() {
                    if let Ok(count) = count_str.parse::<i64>() {
                        if count > 0 {
                            nodes_by_type.push(NodeStats {
                                node_type: struct_type.to_string(),
                                definition_type: struct_type.to_string(),
                                count,
                            });
                            total_nodes += count;
                        }
                    }
                }
            }
        }
    }

    // Get edge counts by type
    let edge_types = [
        "CALLS", "DEFINES", "DEFINES_METHOD", "INHERITS", "IMPLEMENTS",
        "IMPORTS", "CONTAINS_PACKAGE", "CONTAINS_FOLDER", "CONTAINS_FILE",
        "CONTAINS_MODULE", "BELONGS_TO_MODULE",
        // File-to-File relationships (File Enrichment Feature)
        "FILE_DIRECT_MATCH", "FILE_PARTIAL_MATCH", "FILE_REFERENCES", "FILE_UTILITY",
    ];

    let mut edges_by_type = Vec::new();
    let mut total_edges: i64 = 0;

    for et in &edge_types {
        let query = format!("MATCH ()-[r:{}]->() RETURN count(r)", et);
        if let Ok(result) = falkordb_client.query_with_stats(&graph_name, &query) {
            if let Some(row) = result.data.first() {
                if let Some(count_str) = row.first() {
                    if let Ok(count) = count_str.parse::<i64>() {
                        if count > 0 {
                            edges_by_type.push(EdgeStats {
                                edge_type: et.to_string(),
                                count,
                            });
                            total_edges += count;
                        }
                    }
                }
            }
        }
    }

    Ok(HttpResponse::Ok().json(GraphStats {
        total_nodes,
        total_edges,
        nodes_by_type,
        edges_by_type,
    }))
}

// ============================================================================
// Graph Node Types API
// ============================================================================

/// Response for graph-based node types
/// Returns all unique node types from the graph for use in enrichment rules
#[derive(Debug, Serialize)]
pub struct GraphNodeTypesResponse {
    /// All unique definition_type values from DefinitionNode
    pub definition_types: Vec<String>,
    /// All unique node_classifications values (for DynamicNode and classification-based rules)
    pub node_classifications: Vec<String>,
    /// Count of nodes by definition_type
    pub definition_type_counts: std::collections::HashMap<String, i64>,
    /// Count of nodes by classification
    pub classification_counts: std::collections::HashMap<String, i64>,
}

/// GET /api/projects/{project_id}/graph/node-types
/// Get all node types from the graph for enrichment rule configuration
///
/// This endpoint queries the actual graph data to return:
/// 1. All unique definition_type values from DefinitionNode nodes
/// 2. All unique node_classifications values from classified nodes
///
/// This replaces hardcoded node type lists in the frontend.
pub async fn get_node_types(
    project_service: web::Data<ProjectService>,
    falkordb_client: web::Data<FalkorDBClient>,
    path: web::Path<String>,
) -> Result<impl Responder, AppError> {
    let project_id = path.into_inner();

    // Verify project exists
    let _ = project_service.get_project_internal(&project_id).await?;

    let graph_name = get_graph_name(&project_id);

    // Check if graph exists
    let graph_exists = falkordb_client
        .graph_exists(&graph_name)
        .map_err(|e| AppError::InternalError(format!("Failed to check graph: {}", e)))?;

    if !graph_exists {
        return Ok(HttpResponse::Ok().json(GraphNodeTypesResponse {
            definition_types: vec![],
            node_classifications: vec![],
            definition_type_counts: std::collections::HashMap::new(),
            classification_counts: std::collections::HashMap::new(),
        }));
    }

    // 1. Get all unique definition_type values with counts from DefinitionNode
    let mut definition_types: Vec<String> = Vec::new();
    let mut definition_type_counts: std::collections::HashMap<String, i64> = std::collections::HashMap::new();

    let def_type_query = r#"
        MATCH (n:DefinitionNode)
        WHERE n.definition_type IS NOT NULL AND n.definition_type <> ''
        RETURN n.definition_type as def_type, count(n) as cnt
        ORDER BY cnt DESC
    "#;

    if let Ok(result) = falkordb_client.query_with_stats(&graph_name, def_type_query) {
        for row in &result.data {
            if row.len() >= 2 {
                let def_type = row.get(0).cloned().unwrap_or_default();
                if let Ok(count) = row.get(1).map_or(Ok(0), |s| s.parse::<i64>()) {
                    if !def_type.is_empty() && count > 0 {
                        definition_types.push(def_type.clone());
                        definition_type_counts.insert(def_type, count);
                    }
                }
            }
        }
    }

    // Always include structural node types (FileNode, DirectoryNode) for rule creation
    // Users should be able to create rules for these types even before indexing
    for struct_type in STRUCTURAL_NODE_LABELS {
        let mut count: i64 = 0;
        let query = format!("MATCH (n:{}) RETURN count(n)", struct_type);
        if let Ok(result) = falkordb_client.query_with_stats(&graph_name, &query) {
            if let Some(row) = result.data.first() {
                if let Some(count_str) = row.first() {
                    count = count_str.parse::<i64>().unwrap_or(0);
                }
            }
        }
        // Always add structural types to the list (with count = 0 if not indexed yet)
        definition_types.push(struct_type.to_string());
        definition_type_counts.insert(struct_type.to_string(), count);
    }

    // 2. Get all unique node_classifications values with counts
    let mut all_classifications: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut classification_counts: std::collections::HashMap<String, i64> = std::collections::HashMap::new();

    // Helper to parse node_classifications from query result
    let parse_classifications = |result: &crate::db::QueryResult,
                                 all_classifications: &mut std::collections::HashSet<String>,
                                 classification_counts: &mut std::collections::HashMap<String, i64>| {
        for row in &result.data {
            if let Some(classifications_str) = row.get(0) {
                // Parse JSON array string
                if let Ok(classifications) = serde_json::from_str::<Vec<String>>(classifications_str) {
                    for c in classifications {
                        if !c.is_empty() && c != "Unknown" {
                            all_classifications.insert(c.clone());
                            *classification_counts.entry(c).or_insert(0) += 1;
                        }
                    }
                }
            }
        }
    };

    // Query DefinitionNode for node_classifications
    let classifications_query = r#"
        MATCH (n:DefinitionNode)
        WHERE n.node_classifications IS NOT NULL AND n.node_classifications <> '[]' AND n.node_classifications <> ''
        RETURN n.node_classifications as classifications
    "#;

    if let Ok(result) = falkordb_client.query_with_stats(&graph_name, classifications_query) {
        parse_classifications(&result, &mut all_classifications, &mut classification_counts);
    }

    // Also check DynamicNode for custom node classifications
    let dynamic_query = r#"
        MATCH (n:DynamicNode)
        WHERE n.node_classifications IS NOT NULL AND n.node_classifications <> '[]' AND n.node_classifications <> ''
        RETURN n.node_classifications as classifications
    "#;

    if let Ok(result) = falkordb_client.query_with_stats(&graph_name, dynamic_query) {
        parse_classifications(&result, &mut all_classifications, &mut classification_counts);
    }

    // Convert to sorted vectors
    let mut node_classifications: Vec<String> = all_classifications.into_iter().collect();
    node_classifications.sort();

    Ok(HttpResponse::Ok().json(GraphNodeTypesResponse {
        definition_types,
        node_classifications,
        definition_type_counts,
        classification_counts,
    }))
}

// ============================================================================
// Graph Classifications API
// ============================================================================

/// Response for graph-based classifications
#[derive(Debug, Serialize)]
pub struct GraphClassificationsResponse {
    /// All unique node_classifications values found in the graph
    pub classifications: Vec<String>,
    /// Classifications grouped by definition_type
    pub by_definition_type: std::collections::HashMap<String, Vec<String>>,
    /// Total count of classified nodes
    pub classified_count: i64,
    /// Total count of unclassified nodes
    pub unclassified_count: i64,
}

/// GET /api/projects/{project_id}/graph/classifications
/// Get all distinct node_classifications values from the graph
///
/// This endpoint queries the actual graph data to get classifications
/// that have been assigned to nodes, unlike /classifications which
/// returns values from classification templates.
pub async fn get_graph_classifications(
    project_service: web::Data<ProjectService>,
    falkordb_client: web::Data<FalkorDBClient>,
    path: web::Path<String>,
) -> Result<impl Responder, AppError> {
    let project_id = path.into_inner();

    // Verify project exists
    let _ = project_service.get_project_internal(&project_id).await?;

    let graph_name = get_graph_name(&project_id);

    // Check if graph exists
    let graph_exists = falkordb_client
        .graph_exists(&graph_name)
        .map_err(|e| AppError::InternalError(format!("Failed to check graph: {}", e)))?;

    if !graph_exists {
        return Ok(HttpResponse::Ok().json(GraphClassificationsResponse {
            classifications: vec![],
            by_definition_type: std::collections::HashMap::new(),
            classified_count: 0,
            unclassified_count: 0,
        }));
    }

    let mut all_classifications: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut by_definition_type: std::collections::HashMap<String, std::collections::HashSet<String>> =
        std::collections::HashMap::new();

    // Query distinct classifications grouped by definition_type
    // node_classifications is stored as JSON array string like '["Entity", "Auditable"]'
    let query = r#"
        MATCH (n:DefinitionNode)
        WHERE n.node_classifications IS NOT NULL AND n.node_classifications <> '[]' AND n.node_classifications <> ''
        RETURN n.definition_type as def_type, n.node_classifications as classifications
    "#;

    if let Ok(result) = falkordb_client.query_with_stats(&graph_name, query) {
        for row in &result.data {
            if row.len() >= 2 {
                let def_type = row.get(0).cloned().unwrap_or_default();
                let classifications_str = row.get(1).cloned().unwrap_or_default();

                // Parse JSON array string
                if let Ok(classifications) = serde_json::from_str::<Vec<String>>(&classifications_str) {
                    for c in classifications {
                        if !c.is_empty() && c != "Unknown" {
                            all_classifications.insert(c.clone());
                            by_definition_type
                                .entry(def_type.clone())
                                .or_insert_with(std::collections::HashSet::new)
                                .insert(c);
                        }
                    }
                }
            }
        }
    }

    // Count classified vs unclassified nodes
    let classified_query = r#"
        MATCH (n:DefinitionNode)
        WHERE n.node_classifications IS NOT NULL
          AND n.node_classifications <> '[]'
          AND n.node_classifications <> ''
          AND n.node_classifications <> '["Unknown"]'
        RETURN count(n) as cnt
    "#;

    let classified_count = match falkordb_client.query_with_stats(&graph_name, classified_query) {
        Ok(result) => {
            result.data.get(0)
                .and_then(|row| row.get(0))
                .and_then(|s| s.parse::<i64>().ok())
                .unwrap_or(0)
        }
        Err(_) => 0,
    };

    let unclassified_query = r#"
        MATCH (n:DefinitionNode)
        WHERE n.node_classifications IS NULL
           OR n.node_classifications = '[]'
           OR n.node_classifications = ''
           OR n.node_classifications = '["Unknown"]'
        RETURN count(n) as cnt
    "#;

    let unclassified_count = match falkordb_client.query_with_stats(&graph_name, unclassified_query) {
        Ok(result) => {
            result.data.get(0)
                .and_then(|row| row.get(0))
                .and_then(|s| s.parse::<i64>().ok())
                .unwrap_or(0)
        }
        Err(_) => 0,
    };

    // Convert HashSets to sorted Vecs
    let mut classifications: Vec<String> = all_classifications.into_iter().collect();
    classifications.sort();

    let by_def_type_sorted: std::collections::HashMap<String, Vec<String>> = by_definition_type
        .into_iter()
        .map(|(k, v)| {
            let mut sorted: Vec<String> = v.into_iter().collect();
            sorted.sort();
            (k, sorted)
        })
        .collect();

    Ok(HttpResponse::Ok().json(GraphClassificationsResponse {
        classifications,
        by_definition_type: by_def_type_sorted,
        classified_count,
        unclassified_count,
    }))
}

/// POST /api/projects/{project_id}/graph/query
/// Execute a custom Cypher query (read-only)
pub async fn execute_query(
    project_service: web::Data<ProjectService>,
    falkordb_client: web::Data<FalkorDBClient>,
    path: web::Path<String>,
    body: web::Json<CypherQueryRequest>,
) -> Result<impl Responder, AppError> {
    let project_id = path.into_inner();

    // Verify project exists (use internal method, auth is handled by middleware)
    let _ = project_service.get_project_internal(&project_id).await?;

    let graph_name = get_graph_name(&project_id);

    // Validate query is read-only (basic check)
    let query_upper = body.cypher.to_uppercase();
    if query_upper.contains("CREATE")
        || query_upper.contains("DELETE")
        || query_upper.contains("MERGE")
        || query_upper.contains("SET ")
        || query_upper.contains("REMOVE")
        || query_upper.contains("DROP")
    {
        return Err(AppError::BadRequest(
            "Only read-only queries are allowed".to_string(),
        ));
    }

    let result = falkordb_client
        .query_with_stats(&graph_name, &body.cypher)
        .map_err(|e| AppError::InternalError(format!("Query failed: {}", e)))?;

    // Convert data to JSON values
    let data: Vec<Vec<serde_json::Value>> = result
        .data
        .iter()
        .map(|row| {
            row.iter()
                .map(|cell| {
                    // Try to parse as number, fall back to string
                    if let Ok(n) = cell.parse::<i64>() {
                        serde_json::Value::Number(n.into())
                    } else if let Ok(f) = cell.parse::<f64>() {
                        serde_json::json!(f)
                    } else if cell == "true" {
                        serde_json::Value::Bool(true)
                    } else if cell == "false" {
                        serde_json::Value::Bool(false)
                    } else {
                        serde_json::Value::String(cell.clone())
                    }
                })
                .collect()
        })
        .collect();

    // Extract column names from query (simplified)
    let columns = extract_return_columns(&body.cypher);

    Ok(HttpResponse::Ok().json(CypherQueryResponse {
        data,
        columns,
        execution_time_ms: result.stats.execution_time_ms,
    }))
}

/// Extract column names from RETURN clause
fn extract_return_columns(cypher: &str) -> Vec<String> {
    let upper = cypher.to_uppercase();
    if let Some(return_pos) = upper.find("RETURN") {
        let after_return = &cypher[return_pos + 6..];
        let end_pos = after_return
            .find(|c: char| {
                c == '\n' || after_return.to_uppercase()[after_return.find(c).unwrap_or(0)..].starts_with(" ORDER")
                    || after_return.to_uppercase()[after_return.find(c).unwrap_or(0)..].starts_with(" LIMIT")
                    || after_return.to_uppercase()[after_return.find(c).unwrap_or(0)..].starts_with(" SKIP")
            })
            .unwrap_or(after_return.len());

        after_return[..end_pos]
            .split(',')
            .map(|s| s.trim().to_string())
            .collect()
    } else {
        vec![]
    }
}

/// Escape a string for Cypher queries
fn escape_cypher(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('\'', "\\'")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
}

// ============================================================================
// Route Configuration
// ============================================================================

/// Configure graph routes under /projects/{project_id}/graph
pub fn configure_graph(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/graph")
            .route("/nodes", web::get().to(get_nodes))
            .route("/node/{qname:.*}", web::get().to(get_node))
            .route("/edges", web::get().to(get_edges))
            .route("/full", web::get().to(get_full_graph))
            .route("/call-graph/{qname:.*}", web::get().to(get_call_graph))
            .route("/stats", web::get().to(get_stats))
            .route("/query", web::post().to(execute_query)),
    );
}
