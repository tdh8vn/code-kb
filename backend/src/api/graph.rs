/// Graph Query API endpoints
///
/// This module provides HTTP endpoints for querying the code graph:
/// - GET /api/projects/{id}/graph/nodes - Get nodes by type
/// - GET /api/projects/{id}/graph/node/{qname} - Get single node details
/// - GET /api/projects/{id}/graph/edges - Get relationships
/// - GET /api/projects/{id}/graph/call-graph/{qname} - Get call graph for a node
/// - GET /api/projects/{id}/graph/stats - Get graph statistics
/// - POST /api/projects/{id}/graph/query - Execute custom Cypher query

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

#[derive(Debug, Serialize)]
pub struct GraphNode {
    pub id: String,
    pub node_type: String,
    pub qualified_name: String,
    pub name: String,
    pub file_path: Option<String>,
    pub start_line: Option<i32>,
    pub end_line: Option<i32>,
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

#[derive(Debug, Serialize)]
pub struct NodeStats {
    pub node_type: String,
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

#[derive(Debug, Deserialize)]
pub struct NodesQuery {
    pub node_type: Option<String>,
    pub limit: Option<i32>,
    pub offset: Option<i32>,
    pub search: Option<String>,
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
// Helper Functions
// ============================================================================

fn parse_node_from_result(row: &[String], node_type: &str) -> Option<GraphNode> {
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
        node_type: node_type.to_string(),
        qualified_name: qn,
        name,
        file_path,
        start_line,
        end_line,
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

    // If specific node type is requested, query just that type
    if let Some(ref node_type) = query.node_type {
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
             SKIP {} LIMIT {}",
            node_type, search_clause, offset, limit
        );

        let result = falkordb_client
            .query_with_stats(&graph_name, &cypher)
            .map_err(|e| AppError::InternalError(format!("Graph query failed: {}", e)))?;

        let nodes: Vec<GraphNode> = result
            .data
            .iter()
            .filter_map(|row| parse_node_from_result(row, node_type))
            .collect();

        return Ok(HttpResponse::Ok().json(GraphData {
            nodes,
            edges: vec![],
        }));
    }

    // No type filter - query each type separately to get proper labels
    let node_types = [
        "Function", "Class", "Method", "Module", "File", "Package",
        "Folder", "Interface", "Enum", "Constructor",
    ];

    let mut all_nodes = Vec::new();
    let per_type_limit = (limit as usize / node_types.len()).max(20);

    for node_type in &node_types {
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
            node_type, search_clause, per_type_limit
        );

        match falkordb_client.query_with_stats(&graph_name, &cypher) {
            Ok(result) => {
                for row in &result.data {
                    if let Some(node) = parse_node_from_result(row, node_type) {
                        all_nodes.push(node);
                    }
                }
            }
            Err(e) => {
                log::warn!("Failed to query {} nodes: {}", node_type, e);
            }
        }

        if all_nodes.len() >= limit as usize {
            break;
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

    // Determine node type by trying each type
    let node_types = [
        "Function", "Class", "Method", "Module", "File", "Package",
        "Folder", "Interface", "Enum", "Constructor",
    ];

    let mut found_type = "Unknown".to_string();
    let mut node_data: Option<Vec<String>> = None;

    for nt in &node_types {
        let node_query = format!(
            "MATCH (n:{} {{qualified_name: '{}'}}) \
             RETURN n.qualified_name, n.name, n.file_path, n.start_line, n.end_line, \
                    n.signature, n.docstring, n.language",
            nt,
            escape_cypher(&qname)
        );

        if let Ok(result) = falkordb_client.query_with_stats(&graph_name, &node_query) {
            if !result.data.is_empty() {
                found_type = nt.to_string();
                node_data = Some(result.data[0].clone());
                break;
            }
        }
    }

    let row = node_data.ok_or_else(|| AppError::NotFound(format!("Node not found: {}", qname)))?;
    let node_type = found_type;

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

    let node = GraphNode {
        id: row[0].clone(),
        node_type,
        qualified_name: row[0].clone(),
        name: row.get(1).cloned().unwrap_or_default(),
        file_path: row.get(2).filter(|s| !s.is_empty()).cloned(),
        start_line: row.get(3).and_then(|s| s.parse().ok()),
        end_line: row.get(4).and_then(|s| s.parse().ok()),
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

    // Callable node types (nodes that can have CALLS relationships)
    let callable_types = ["Function", "Method", "Constructor"];

    // Get the root node first - try each callable type
    let mut root_found = false;
    let mut root_type = "Function".to_string();

    for nt in &callable_types {
        let root_query = format!(
            "MATCH (n:{} {{qualified_name: '{}'}}) \
             RETURN n.qualified_name, n.name, n.file_path, n.start_line, n.end_line",
            nt,
            escape_cypher(&qname)
        );

        if let Ok(result) = falkordb_client.query_with_stats(&graph_name, &root_query) {
            if !result.data.is_empty() {
                root_type = nt.to_string();
                for row in &result.data {
                    if let Some(node) = parse_node_from_result(row, nt) {
                        seen_nodes.insert(node.qualified_name.clone());
                        nodes.push(node);
                    }
                }
                root_found = true;
                break;
            }
        }
    }

    if !root_found {
        return Err(AppError::NotFound(format!("Node not found: {}", qname)));
    }

    // Get outgoing calls (what this function calls)
    if direction == "outgoing" || direction == "both" {
        let outgoing_query = format!(
            "MATCH path = (n:{} {{qualified_name: '{}'}})-[:CALLS*1..{}]->(m) \
             UNWIND relationships(path) AS r \
             WITH startNode(r) AS from, endNode(r) AS to \
             RETURN from.qualified_name, to.qualified_name, from.name, to.name, \
                    from.file_path, to.file_path",
            root_type,
            escape_cypher(&qname),
            depth
        );

        if let Ok(result) = falkordb_client.query_with_stats(&graph_name, &outgoing_query) {
            for row in &result.data {
                if row.len() >= 6 {
                    // Add source node if not seen
                    if !seen_nodes.contains(&row[0]) {
                        seen_nodes.insert(row[0].clone());
                        nodes.push(GraphNode {
                            id: row[0].clone(),
                            node_type: "Function".to_string(), // Default to Function for call graph
                            qualified_name: row[0].clone(),
                            name: row[2].clone(),
                            file_path: if row[4].is_empty() { None } else { Some(row[4].clone()) },
                            start_line: None,
                            end_line: None,
                            properties: HashMap::new(),
                        });
                    }

                    // Add target node if not seen
                    if !seen_nodes.contains(&row[1]) {
                        seen_nodes.insert(row[1].clone());
                        nodes.push(GraphNode {
                            id: row[1].clone(),
                            node_type: "Function".to_string(), // Default to Function for call graph
                            qualified_name: row[1].clone(),
                            name: row[3].clone(),
                            file_path: if row[5].is_empty() { None } else { Some(row[5].clone()) },
                            start_line: None,
                            end_line: None,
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
            "MATCH path = (m)-[:CALLS*1..{}]->(n:{} {{qualified_name: '{}'}}) \
             UNWIND relationships(path) AS r \
             WITH startNode(r) AS from, endNode(r) AS to \
             RETURN from.qualified_name, to.qualified_name, from.name, to.name, \
                    from.file_path, to.file_path",
            depth,
            root_type,
            escape_cypher(&qname)
        );

        if let Ok(result) = falkordb_client.query_with_stats(&graph_name, &incoming_query) {
            for row in &result.data {
                if row.len() >= 6 {
                    // Add source node if not seen
                    if !seen_nodes.contains(&row[0]) {
                        seen_nodes.insert(row[0].clone());
                        nodes.push(GraphNode {
                            id: row[0].clone(),
                            node_type: "Function".to_string(), // Default to Function for call graph
                            qualified_name: row[0].clone(),
                            name: row[2].clone(),
                            file_path: if row[4].is_empty() { None } else { Some(row[4].clone()) },
                            start_line: None,
                            end_line: None,
                            properties: HashMap::new(),
                        });
                    }

                    // Add target node if not seen
                    if !seen_nodes.contains(&row[1]) {
                        seen_nodes.insert(row[1].clone());
                        nodes.push(GraphNode {
                            id: row[1].clone(),
                            node_type: "Function".to_string(), // Default to Function for call graph
                            qualified_name: row[1].clone(),
                            name: row[3].clone(),
                            file_path: if row[5].is_empty() { None } else { Some(row[5].clone()) },
                            start_line: None,
                            end_line: None,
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

    // Query ALL nodes by type (no limit)
    let node_types = [
        "Function", "Class", "Method", "Module", "File", "Package",
        "Folder", "Interface", "Enum", "Constructor", "DynamicNode",
    ];

    for node_type in &node_types {
        let cypher = format!(
            "MATCH (n:{}) \
             RETURN n.qualified_name, n.name, n.file_path, n.start_line, n.end_line",
            node_type
        );

        match falkordb_client.query_with_stats(&graph_name, &cypher) {
            Ok(result) => {
                for row in &result.data {
                    if let Some(node) = parse_node_from_result(row, node_type) {
                        all_nodes.push(node);
                    }
                }
            }
            Err(e) => {
                log::warn!("Failed to query {} nodes: {}", node_type, e);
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

    // Get node counts by type
    let node_types = [
        "Function", "Class", "Method", "Module", "File", "Package", "Folder",
        "Interface", "Enum", "Constructor",
    ];

    let mut nodes_by_type = Vec::new();
    let mut total_nodes: i64 = 0;

    for nt in &node_types {
        let query = format!("MATCH (n:{}) RETURN count(n)", nt);
        if let Ok(result) = falkordb_client.query_with_stats(&graph_name, &query) {
            if let Some(row) = result.data.first() {
                if let Some(count_str) = row.first() {
                    if let Ok(count) = count_str.parse::<i64>() {
                        if count > 0 {
                            nodes_by_type.push(NodeStats {
                                node_type: nt.to_string(),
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
