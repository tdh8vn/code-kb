//! MCP Server Handler
//!
//! Handles MCP protocol messages and routes to appropriate services.
//! Implements the "Streamable HTTP" transport (MCP spec 2025-03-26).

use std::sync::Arc;
use log::{info, error, warn};
use serde_json::{json, Value};

use crate::error::AppError;
use super::protocol::*;
use super::{
    SearchService, RelatedNodesService,
    SearchRequest, GetRelatedNodesRequest,
    get_search_tool_definition, get_related_nodes_tool_definition,
};

/// MCP Server that handles protocol messages
pub struct McpServer {
    search_service: Option<Arc<SearchService>>,
    related_service: Option<Arc<RelatedNodesService>>,
}

impl McpServer {
    pub fn new(
        search_service: Option<Arc<SearchService>>,
        related_service: Option<Arc<RelatedNodesService>>,
    ) -> Self {
        Self {
            search_service,
            related_service,
        }
    }

    /// Handle an incoming JSON-RPC request
    pub async fn handle_request(
        &self,
        request: JsonRpcRequest,
        project_id: &str,
    ) -> JsonRpcResponse {
        let request_id = request.id.clone().unwrap_or(Value::Null);

        info!("MCP request: method={}, project={}", request.method, project_id);

        match request.method.as_str() {
            "initialize" => self.handle_initialize(request_id, request.params),
            "notifications/initialized" => {
                // This is a notification, no response needed
                // But we return a success response anyway for HTTP
                JsonRpcResponse::success(request_id, json!({}))
            }
            "tools/list" => self.handle_tools_list(request_id),
            "tools/call" => self.handle_tools_call(request_id, request.params, project_id).await,
            "ping" => JsonRpcResponse::success(request_id, json!({})),
            method => {
                warn!("MCP unknown method: {}", method);
                JsonRpcResponse::error(
                    request_id,
                    METHOD_NOT_FOUND,
                    format!("Method not found: {}", method),
                    None,
                )
            }
        }
    }

    /// Handle initialize request
    fn handle_initialize(&self, id: Value, params: Option<Value>) -> JsonRpcResponse {
        // Parse params (optional validation)
        if let Some(params) = params {
            match serde_json::from_value::<InitializeParams>(params) {
                Ok(init_params) => {
                    info!(
                        "MCP initialize from client: {} v{}",
                        init_params.client_info.name, init_params.client_info.version
                    );
                }
                Err(e) => {
                    warn!("Failed to parse initialize params: {}", e);
                    // Continue anyway, params are optional
                }
            }
        }

        let result = InitializeResult {
            protocol_version: MCP_PROTOCOL_VERSION.to_string(),
            capabilities: ServerCapabilities {
                tools: Some(ToolsCapability {
                    list_changed: Some(false),
                }),
            },
            server_info: ServerInfo {
                name: "code-kb".to_string(),
                version: env!("CARGO_PKG_VERSION").to_string(),
            },
        };

        match serde_json::to_value(result) {
            Ok(value) => JsonRpcResponse::success(id, value),
            Err(e) => JsonRpcResponse::error(
                id,
                INTERNAL_ERROR,
                format!("Failed to serialize response: {}", e),
                None,
            ),
        }
    }

    /// Handle tools/list request
    fn handle_tools_list(&self, id: Value) -> JsonRpcResponse {
        let search_tool = get_search_tool_definition();
        let related_tool = get_related_nodes_tool_definition();

        let tools = vec![
            ToolDefinition {
                name: search_tool.name,
                description: search_tool.description,
                input_schema: search_tool.input_schema,
            },
            ToolDefinition {
                name: related_tool.name,
                description: related_tool.description,
                input_schema: related_tool.input_schema,
            },
        ];

        let result = ToolsListResult { tools };

        match serde_json::to_value(result) {
            Ok(value) => JsonRpcResponse::success(id, value),
            Err(e) => JsonRpcResponse::error(
                id,
                INTERNAL_ERROR,
                format!("Failed to serialize response: {}", e),
                None,
            ),
        }
    }

    /// Handle tools/call request
    async fn handle_tools_call(
        &self,
        id: Value,
        params: Option<Value>,
        project_id: &str,
    ) -> JsonRpcResponse {
        let params = match params {
            Some(p) => p,
            None => {
                return JsonRpcResponse::error(
                    id,
                    INVALID_PARAMS,
                    "Missing params".to_string(),
                    None,
                );
            }
        };

        let call_params: ToolCallParams = match serde_json::from_value(params) {
            Ok(p) => p,
            Err(e) => {
                return JsonRpcResponse::error(
                    id,
                    INVALID_PARAMS,
                    format!("Invalid params: {}", e),
                    None,
                );
            }
        };

        info!("MCP tools/call: tool={}", call_params.name);

        match call_params.name.as_str() {
            "search" => self.call_search_tool(id, call_params.arguments, project_id).await,
            "get_related_nodes" => self.call_related_nodes_tool(id, call_params.arguments, project_id).await,
            tool_name => {
                JsonRpcResponse::error(
                    id,
                    METHOD_NOT_FOUND,
                    format!("Unknown tool: {}", tool_name),
                    None,
                )
            }
        }
    }

    /// Execute the search tool
    async fn call_search_tool(
        &self,
        id: Value,
        arguments: Option<Value>,
        project_id: &str,
    ) -> JsonRpcResponse {
        let search_service = match &self.search_service {
            Some(s) => s,
            None => {
                return self.tool_error_response(
                    id,
                    "Search service is not available. Ensure LLM and VOYAGE_API_KEY are configured.",
                );
            }
        };

        let request: SearchRequest = match arguments {
            Some(args) => match serde_json::from_value(args) {
                Ok(r) => r,
                Err(e) => {
                    return self.tool_error_response(id, &format!("Invalid arguments: {}", e));
                }
            },
            None => {
                return self.tool_error_response(id, "Missing arguments");
            }
        };

        // Validate limit
        let request = SearchRequest {
            limit: request.limit.max(1).min(50),
            ..request
        };

        match search_service.search(project_id, request).await {
            Ok(response) => {
                let text = serde_json::to_string_pretty(&response)
                    .unwrap_or_else(|_| "Failed to serialize response".to_string());

                let result = ToolCallResult {
                    content: vec![ContentBlock::text(text)],
                    is_error: None,
                };

                match serde_json::to_value(result) {
                    Ok(value) => JsonRpcResponse::success(id, value),
                    Err(e) => JsonRpcResponse::error(
                        id,
                        INTERNAL_ERROR,
                        format!("Failed to serialize response: {}", e),
                        None,
                    ),
                }
            }
            Err(e) => {
                error!("Search tool error: {:?}", e);
                self.tool_error_response(id, &format!("Search failed: {}", e))
            }
        }
    }

    /// Execute the get_related_nodes tool
    async fn call_related_nodes_tool(
        &self,
        id: Value,
        arguments: Option<Value>,
        project_id: &str,
    ) -> JsonRpcResponse {
        let related_service = match &self.related_service {
            Some(s) => s,
            None => {
                return self.tool_error_response(id, "Related nodes service is not available.");
            }
        };

        let request: GetRelatedNodesRequest = match arguments {
            Some(args) => match serde_json::from_value(args) {
                Ok(r) => r,
                Err(e) => {
                    return self.tool_error_response(id, &format!("Invalid arguments: {}", e));
                }
            },
            None => {
                return self.tool_error_response(id, "Missing arguments");
            }
        };

        // Validate depth and limit
        let request = GetRelatedNodesRequest {
            depth: request.depth.max(1).min(3),
            limit: request.limit.max(1).min(50),
            ..request
        };

        match related_service.get_related_nodes(project_id, request) {
            Ok(response) => {
                let text = serde_json::to_string_pretty(&response)
                    .unwrap_or_else(|_| "Failed to serialize response".to_string());

                let result = ToolCallResult {
                    content: vec![ContentBlock::text(text)],
                    is_error: None,
                };

                match serde_json::to_value(result) {
                    Ok(value) => JsonRpcResponse::success(id, value),
                    Err(e) => JsonRpcResponse::error(
                        id,
                        INTERNAL_ERROR,
                        format!("Failed to serialize response: {}", e),
                        None,
                    ),
                }
            }
            Err(e) => {
                error!("Related nodes tool error: {:?}", e);
                self.tool_error_response(id, &format!("Get related nodes failed: {}", e))
            }
        }
    }

    /// Create an error response for tool calls
    fn tool_error_response(&self, id: Value, message: &str) -> JsonRpcResponse {
        let result = ToolCallResult {
            content: vec![ContentBlock::text(format!("Error: {}", message))],
            is_error: Some(true),
        };

        match serde_json::to_value(result) {
            Ok(value) => JsonRpcResponse::success(id, value),
            Err(e) => JsonRpcResponse::error(
                id,
                INTERNAL_ERROR,
                format!("Failed to serialize error: {}", e),
                None,
            ),
        }
    }
}
