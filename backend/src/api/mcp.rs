//! MCP (Model Context Protocol) API endpoints
//!
//! Provides MCP server with Streamable HTTP transport (MCP spec 2025-03-26):
//! - POST /api/mcp - Main MCP endpoint (JSON-RPC 2.0 messages)
//!
//! Also provides REST API fallback endpoints:
//! - POST /api/mcp/search - Hybrid search (keyword + semantic + LLM rerank)
//! - POST /api/mcp/related - Graph traversal for related nodes
//! - GET /api/mcp/tools - List available MCP tools

use std::sync::Arc;
use actix_web::{web, HttpRequest, HttpResponse, Responder};
use log::{info, error};

use crate::api::middleware::extract_mcp_context;
use crate::error::AppError;
use crate::mcp::{
    GetRelatedNodesRequest, RelatedNodesService,
    SearchRequest, SearchService,
    get_all_tool_definitions, McpToolDefinition,
    JsonRpcRequest, McpServer,
};

// ============================================================================
// SEARCH ENDPOINT
// ============================================================================

/// Search for code definitions
///
/// POST /api/mcp/search
///
/// # Request Body
/// ```json
/// {
///     "query": "hàm xử lý thanh toán",
///     "node_types": ["Function", "Method"],  // optional
///     "limit": 10,  // optional, default 10
///     "include_code": false  // optional, default false
/// }
/// ```
///
/// # Response
/// ```json
/// {
///     "results": [
///         {
///             "qualified_name": "payment.StripeService.charge",
///             "node_type": "Method",
///             "name": "charge",
///             "file_path": "src/payment/stripe.rs",
///             "start_line": 45,
///             "end_line": 89,
///             "description": "Processes credit card payments via Stripe API",
///             "relevance_reason": "Hàm chính xử lý thanh toán thẻ",
///             "source_code": "...",  // only if include_code=true
///             "keywords": ["payment", "stripe"],
///             "business_domain": "payment-processing"
///         }
///     ],
///     "search_summary": "Tìm thấy 5 kết quả liên quan đến thanh toán...",
///     "total_candidates": 75,
///     "processing_time_ms": 450
/// }
/// ```
pub async fn search(
    req: HttpRequest,
    body: web::Json<SearchRequest>,
    search_service: web::Data<Option<Arc<SearchService>>>,
) -> Result<impl Responder, AppError> {
    // Check if search service is available
    let search_service = search_service.as_ref().as_ref()
        .ok_or_else(|| AppError::ServiceUnavailable(
            "MCP search service is not available. Ensure LLM and VOYAGE_API_KEY are configured.".to_string()
        ))?;

    // Extract project_id from auth context (set by ProjectTokenAuth middleware)
    let auth_context = extract_mcp_context(&req)
        .ok_or_else(|| AppError::Unauthorized("Missing auth context".to_string()))?;

    let project_id = &auth_context.project_id;
    let request = body.into_inner();

    info!(
        "MCP search request: project={}, query='{}', limit={}",
        project_id, request.query, request.limit
    );

    // Validate limit
    let limit = request.limit.max(1).min(50);
    let request = SearchRequest {
        limit,
        ..request
    };

    // Execute search
    let response = search_service.search(project_id, request).await?;

    Ok(HttpResponse::Ok().json(response))
}

// ============================================================================
// RELATED NODES ENDPOINT
// ============================================================================

/// Get related nodes for a code entity
///
/// POST /api/mcp/related
///
/// # Request Body
/// ```json
/// {
///     "qualified_name": "payment.StripeService.charge",
///     "relationship_types": ["calls", "called_by"],  // optional, default all
///     "depth": 2,  // optional, default 1, max 3
///     "limit": 10  // optional, default 10
/// }
/// ```
///
/// # Response
/// ```json
/// {
///     "node": {
///         "qualified_name": "payment.StripeService.charge",
///         "name": "charge",
///         "node_type": "Method",
///         "file_path": "src/payment/stripe.rs",
///         "description": "..."
///     },
///     "relationships": {
///         "calls": [
///             {
///                 "qualified_name": "payment.StripeClient.create_intent",
///                 "name": "create_intent",
///                 "node_type": "Method",
///                 "file_path": "src/payment/client.rs",
///                 "depth": 1
///             }
///         ],
///         "called_by": [...]
///     }
/// }
/// ```
pub async fn get_related_nodes(
    req: HttpRequest,
    body: web::Json<GetRelatedNodesRequest>,
    related_service: web::Data<Option<Arc<RelatedNodesService>>>,
) -> Result<impl Responder, AppError> {
    // Check if related nodes service is available
    let related_service = related_service.as_ref().as_ref()
        .ok_or_else(|| AppError::ServiceUnavailable(
            "MCP related nodes service is not available.".to_string()
        ))?;

    // Extract project_id from auth context
    let auth_context = extract_mcp_context(&req)
        .ok_or_else(|| AppError::Unauthorized("Missing auth context".to_string()))?;

    let project_id = &auth_context.project_id;
    let request = body.into_inner();

    info!(
        "MCP related nodes request: project={}, qname='{}'",
        project_id, request.qualified_name
    );

    // Validate depth and limit
    let request = GetRelatedNodesRequest {
        depth: request.depth.max(1).min(3),
        limit: request.limit.max(1).min(50),
        ..request
    };

    // Get related nodes
    let response = related_service.get_related_nodes(project_id, request)?;

    Ok(HttpResponse::Ok().json(response))
}

// ============================================================================
// TOOLS LIST ENDPOINT
// ============================================================================

/// Response for listing available tools
#[derive(serde::Serialize)]
pub struct ToolsListResponse {
    pub tools: Vec<McpToolDefinition>,
}

/// List available MCP tools
///
/// GET /api/mcp/tools
///
/// Returns tool definitions that AI agents can use to understand
/// available capabilities.
pub async fn list_tools(
    req: HttpRequest,
) -> Result<impl Responder, AppError> {
    // This endpoint also requires authentication to prevent enumeration
    let _auth_context = extract_mcp_context(&req)
        .ok_or_else(|| AppError::Unauthorized("Missing auth context".to_string()))?;

    let tools = get_all_tool_definitions();

    Ok(HttpResponse::Ok().json(ToolsListResponse { tools }))
}

// ============================================================================
// MAIN MCP ENDPOINT (Streamable HTTP Transport)
// ============================================================================

/// Main MCP endpoint for JSON-RPC 2.0 messages
///
/// POST /api/mcp
///
/// This implements the "Streamable HTTP" transport from MCP spec 2025-03-26.
/// The endpoint handles JSON-RPC 2.0 requests including:
/// - initialize: Server capability negotiation
/// - notifications/initialized: Client ready notification
/// - tools/list: List available tools
/// - tools/call: Execute a tool
/// - ping: Health check
///
/// # Request Headers
/// - Content-Type: application/json
/// - Accept: application/json, text/event-stream
/// - Authorization: Bearer pkt_xxx...
///
/// # Request Body
/// ```json
/// {
///     "jsonrpc": "2.0",
///     "method": "tools/list",
///     "id": 1
/// }
/// ```
///
/// # Response
/// ```json
/// {
///     "jsonrpc": "2.0",
///     "result": { ... },
///     "id": 1
/// }
/// ```
pub async fn mcp_endpoint(
    req: HttpRequest,
    body: web::Json<JsonRpcRequest>,
    search_service: web::Data<Option<Arc<SearchService>>>,
    related_service: web::Data<Option<Arc<RelatedNodesService>>>,
) -> Result<impl Responder, AppError> {
    // Extract project_id from auth context (set by ProjectTokenAuth middleware)
    let auth_context = extract_mcp_context(&req)
        .ok_or_else(|| AppError::Unauthorized("Missing auth context".to_string()))?;

    let project_id = &auth_context.project_id;
    let request = body.into_inner();

    info!(
        "MCP endpoint: method={}, project={}",
        request.method, project_id
    );

    // Create MCP server with available services
    let mcp_server = McpServer::new(
        search_service.as_ref().clone(),
        related_service.as_ref().clone(),
    );

    // Handle the request
    let response = mcp_server.handle_request(request, project_id).await;

    Ok(HttpResponse::Ok()
        .content_type("application/json")
        .json(response))
}

// ============================================================================
// ROUTE CONFIGURATION
// ============================================================================

/// Configure MCP routes
///
/// All routes require ProjectTokenAuth middleware for authentication.
/// Note: This is called inside a /mcp scope from main.rs, so routes here
/// are relative to /api/mcp/
pub fn configure_mcp_routes(cfg: &mut web::ServiceConfig) {
    // Main MCP endpoint (Streamable HTTP transport)
    cfg.route("", web::post().to(mcp_endpoint))
        // REST API fallback endpoints
        .route("/search", web::post().to(search))
        .route("/related", web::post().to(get_related_nodes))
        .route("/tools", web::get().to(list_tools));
}
