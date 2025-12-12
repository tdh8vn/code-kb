//! Node Discovery Tools API endpoints (P5-070)
//!
//! This module provides HTTP endpoints for executing node discovery tools:
//! - POST /api/projects/{id}/tools/execute - Execute a single tool
//! - POST /api/projects/{id}/tools/batch - Execute multiple tools in batch

use std::sync::Arc;

use actix_web::{web, HttpResponse, Responder};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::ai::{
    node_discovery_tools::get_node_discovery_tool_definitions,
    NodeDiscoveryToolExecutor, ToolCall, ToolResult,
};
use crate::error::AppError;
use crate::services::NodeDiscoveryService;

/// Request to execute a single tool
#[derive(Debug, Deserialize)]
pub struct ToolExecuteRequest {
    /// Tool name (e.g., "search_nodes", "get_node_by_fqn")
    pub tool: String,
    /// Tool input arguments as JSON
    pub input: serde_json::Value,
}

/// Response from tool execution
#[derive(Debug, Serialize)]
pub struct ToolExecuteResponse {
    /// Tool call ID
    pub tool_call_id: String,
    /// Whether execution was successful
    pub success: bool,
    /// Result content (JSON string)
    pub content: String,
}

impl From<ToolResult> for ToolExecuteResponse {
    fn from(result: ToolResult) -> Self {
        Self {
            tool_call_id: result.tool_call_id,
            success: result.success,
            content: result.content,
        }
    }
}

/// Request to execute multiple tools in batch
#[derive(Debug, Deserialize)]
pub struct BatchToolRequest {
    /// List of tool calls
    pub calls: Vec<ToolExecuteRequest>,
}

/// Response from batch tool execution
#[derive(Debug, Serialize)]
pub struct BatchToolResponse {
    /// Results for each tool call
    pub results: Vec<ToolExecuteResponse>,
    /// Total execution count
    pub total: usize,
    /// Successful executions
    pub success_count: usize,
    /// Failed executions
    pub failure_count: usize,
}

/// Path parameters for tool operations
#[derive(Debug, Deserialize)]
pub struct ProjectPath {
    /// Project ID (maps to {id} in route)
    #[serde(rename = "id")]
    pub project_id: String,
}

/// Execute a single tool
///
/// POST /api/projects/{id}/tools/execute
///
/// # Arguments
///
/// * `path` - Project ID from URL
/// * `body` - Tool name and input arguments
/// * `discovery_service` - Node discovery service
///
/// # Returns
///
/// Tool execution result with JSON content
pub async fn execute_tool(
    path: web::Path<ProjectPath>,
    body: web::Json<ToolExecuteRequest>,
    discovery_service: web::Data<Arc<NodeDiscoveryService>>,
) -> Result<impl Responder, AppError> {
    let project_id = &path.project_id;
    let request = body.into_inner();

    // Validate tool name
    let valid_tools = get_node_discovery_tool_definitions();
    if !valid_tools.iter().any(|t| t.name == request.tool) {
        return Err(AppError::BadRequest(format!(
            "Unknown tool: {}. Valid tools: {}",
            request.tool,
            valid_tools
                .iter()
                .map(|t| t.name.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        )));
    }

    // Create executor
    let executor = NodeDiscoveryToolExecutor::new(discovery_service.get_ref().clone());

    // Create tool call
    let tool_call = ToolCall {
        id: Uuid::new_v4().to_string(),
        name: request.tool,
        arguments: request.input,
    };

    // Execute tool
    let result = executor.execute(project_id, &tool_call).await?;

    Ok(HttpResponse::Ok().json(ToolExecuteResponse::from(result)))
}

/// Execute multiple tools in batch
///
/// POST /api/projects/{id}/tools/batch
///
/// # Arguments
///
/// * `path` - Project ID from URL
/// * `body` - List of tool calls
/// * `discovery_service` - Node discovery service
///
/// # Returns
///
/// Results for all tool executions
pub async fn execute_tools_batch(
    path: web::Path<ProjectPath>,
    body: web::Json<BatchToolRequest>,
    discovery_service: web::Data<Arc<NodeDiscoveryService>>,
) -> Result<impl Responder, AppError> {
    let project_id = &path.project_id;
    let request = body.into_inner();

    // Validate batch size
    if request.calls.is_empty() {
        return Err(AppError::BadRequest("No tool calls provided".to_string()));
    }
    if request.calls.len() > 100 {
        return Err(AppError::BadRequest(
            "Batch size exceeds maximum of 100 tool calls".to_string(),
        ));
    }

    // Create executor
    let executor = NodeDiscoveryToolExecutor::new(discovery_service.get_ref().clone());

    // Execute all tools
    let mut results = Vec::with_capacity(request.calls.len());
    let mut success_count = 0;
    let mut failure_count = 0;

    for call in request.calls {
        let tool_call = ToolCall {
            id: Uuid::new_v4().to_string(),
            name: call.tool,
            arguments: call.input,
        };

        match executor.execute(project_id, &tool_call).await {
            Ok(result) => {
                if result.success {
                    success_count += 1;
                } else {
                    failure_count += 1;
                }
                results.push(ToolExecuteResponse::from(result));
            }
            Err(e) => {
                failure_count += 1;
                results.push(ToolExecuteResponse {
                    tool_call_id: tool_call.id,
                    success: false,
                    content: format!("Error: {}", e),
                });
            }
        }
    }

    Ok(HttpResponse::Ok().json(BatchToolResponse {
        total: results.len(),
        success_count,
        failure_count,
        results,
    }))
}

/// List available node discovery tools
///
/// GET /api/projects/{id}/tools
///
/// Returns the list of available tools with their schemas.
pub async fn list_tools(
    _path: web::Path<ProjectPath>,
) -> Result<impl Responder, AppError> {
    let tools = get_node_discovery_tool_definitions();

    #[derive(Serialize)]
    struct ToolInfo {
        name: String,
        description: String,
        parameters: serde_json::Value,
    }

    let tool_list: Vec<ToolInfo> = tools
        .into_iter()
        .map(|t| ToolInfo {
            name: t.name,
            description: t.description,
            parameters: t.parameters,
        })
        .collect();

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "tools": tool_list,
        "total": tool_list.len()
    })))
}

/// Configure routes for tools API
pub fn configure_routes(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/api/projects/{project_id}/tools")
            .route("", web::get().to(list_tools))
            .route("/execute", web::post().to(execute_tool))
            .route("/batch", web::post().to(execute_tools_batch)),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tool_execute_request_deserialization() {
        let json = r#"{"tool": "search_nodes", "input": {"query": "UserController", "limit": 10}}"#;
        let request: ToolExecuteRequest = serde_json::from_str(json).unwrap();
        assert_eq!(request.tool, "search_nodes");
        assert_eq!(request.input["query"], "UserController");
        assert_eq!(request.input["limit"], 10);
    }

    #[test]
    fn test_batch_tool_request_deserialization() {
        let json = r#"{
            "calls": [
                {"tool": "search_nodes", "input": {"query": "User"}},
                {"tool": "get_node_by_fqn", "input": {"qualified_name": "com.example.User"}}
            ]
        }"#;
        let request: BatchToolRequest = serde_json::from_str(json).unwrap();
        assert_eq!(request.calls.len(), 2);
        assert_eq!(request.calls[0].tool, "search_nodes");
        assert_eq!(request.calls[1].tool, "get_node_by_fqn");
    }

    #[test]
    fn test_tool_execute_response_from_result() {
        let result = ToolResult {
            tool_call_id: "test-id".to_string(),
            success: true,
            content: r#"{"nodes": []}"#.to_string(),
        };
        let response = ToolExecuteResponse::from(result);
        assert_eq!(response.tool_call_id, "test-id");
        assert!(response.success);
        assert!(response.content.contains("nodes"));
    }
}
