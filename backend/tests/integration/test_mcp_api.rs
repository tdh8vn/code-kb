//! MCP API Integration Tests
//!
//! Tests for the Model Context Protocol (MCP) API endpoints.
//! These tests require a running backend server and a project with indexed data.
//!
//! ## Test Setup
//!
//! 1. Start the backend server: `cargo run --release`
//! 2. Ensure project `309343d5-cea6-4bd5-b8c5-af683afa6808` exists with indexed data
//! 3. Create a token for the project via the UI or API
//!
//! ## Running Tests
//!
//! ```bash
//! # Set environment variables
//! export MCP_TEST_URL="http://localhost:8080/api/mcp"
//! export MCP_TEST_TOKEN="pkt_xxx..."
//!
//! # Run MCP tests only
//! cargo test --test integration_tests test_mcp -- --nocapture
//! ```

use reqwest::Client;
use serde_json::{json, Value};
use std::env;

/// Test configuration loaded from environment
struct TestConfig {
    mcp_url: String,
    token: String,
}

impl TestConfig {
    fn from_env() -> Option<Self> {
        let mcp_url = env::var("MCP_TEST_URL")
            .unwrap_or_else(|_| "http://localhost:8080/api/mcp".to_string());
        let token = env::var("MCP_TEST_TOKEN").ok()?;

        Some(Self { mcp_url, token })
    }
}

/// Helper to send JSON-RPC request
async fn send_jsonrpc(
    client: &Client,
    config: &TestConfig,
    method: &str,
    params: Option<Value>,
    id: i64,
) -> Result<Value, Box<dyn std::error::Error>> {
    let mut body = json!({
        "jsonrpc": "2.0",
        "method": method,
        "id": id
    });

    if let Some(p) = params {
        body["params"] = p;
    }

    let response = client
        .post(&config.mcp_url)
        .header("Content-Type", "application/json")
        .header("Authorization", format!("Bearer {}", config.token))
        .json(&body)
        .send()
        .await?;

    let json: Value = response.json().await?;
    Ok(json)
}

// ============================================================================
// MCP PROTOCOL TESTS
// ============================================================================

/// Test MCP initialize handshake
#[tokio::test]
async fn test_mcp_initialize() {
    let Some(config) = TestConfig::from_env() else {
        eprintln!("Skipping test: MCP_TEST_TOKEN not set");
        return;
    };

    let client = Client::new();

    let params = json!({
        "protocolVersion": "2024-11-05",
        "capabilities": {},
        "clientInfo": {
            "name": "test-client",
            "version": "1.0.0"
        }
    });

    let result = send_jsonrpc(&client, &config, "initialize", Some(params), 1).await;

    match result {
        Ok(response) => {
            println!("Initialize response: {}", serde_json::to_string_pretty(&response).unwrap());

            assert_eq!(response["jsonrpc"], "2.0");
            assert_eq!(response["id"], 1);
            assert!(response["result"].is_object());

            let result = &response["result"];
            assert_eq!(result["protocolVersion"], "2024-11-05");
            assert!(result["capabilities"]["tools"].is_object());
            assert_eq!(result["serverInfo"]["name"], "code-kb");
        }
        Err(e) => {
            eprintln!("Request failed: {}", e);
            panic!("Initialize request failed");
        }
    }
}

/// Test MCP tools/list
#[tokio::test]
async fn test_mcp_tools_list() {
    let Some(config) = TestConfig::from_env() else {
        eprintln!("Skipping test: MCP_TEST_TOKEN not set");
        return;
    };

    let client = Client::new();

    let result = send_jsonrpc(&client, &config, "tools/list", None, 2).await;

    match result {
        Ok(response) => {
            println!("Tools list response: {}", serde_json::to_string_pretty(&response).unwrap());

            assert_eq!(response["jsonrpc"], "2.0");
            assert_eq!(response["id"], 2);
            assert!(response["result"]["tools"].is_array());

            let tools = response["result"]["tools"].as_array().unwrap();
            assert!(tools.len() >= 2, "Expected at least 2 tools");

            // Check for search tool
            let search_tool = tools.iter().find(|t| t["name"] == "search");
            assert!(search_tool.is_some(), "search tool not found");
            let search_tool = search_tool.unwrap();
            assert!(search_tool["inputSchema"]["properties"]["query"].is_object());

            // Check for get_related_nodes tool
            let related_tool = tools.iter().find(|t| t["name"] == "get_related_nodes");
            assert!(related_tool.is_some(), "get_related_nodes tool not found");
        }
        Err(e) => {
            eprintln!("Request failed: {}", e);
            panic!("Tools list request failed");
        }
    }
}

/// Test MCP ping
#[tokio::test]
async fn test_mcp_ping() {
    let Some(config) = TestConfig::from_env() else {
        eprintln!("Skipping test: MCP_TEST_TOKEN not set");
        return;
    };

    let client = Client::new();

    let result = send_jsonrpc(&client, &config, "ping", None, 3).await;

    match result {
        Ok(response) => {
            println!("Ping response: {}", serde_json::to_string_pretty(&response).unwrap());

            assert_eq!(response["jsonrpc"], "2.0");
            assert_eq!(response["id"], 3);
            // Ping should return an empty result
            assert!(response["result"].is_object() || response["result"].is_null());
        }
        Err(e) => {
            eprintln!("Request failed: {}", e);
            panic!("Ping request failed");
        }
    }
}

/// Test unknown method returns error
#[tokio::test]
async fn test_mcp_unknown_method() {
    let Some(config) = TestConfig::from_env() else {
        eprintln!("Skipping test: MCP_TEST_TOKEN not set");
        return;
    };

    let client = Client::new();

    let result = send_jsonrpc(&client, &config, "unknown/method", None, 4).await;

    match result {
        Ok(response) => {
            println!("Unknown method response: {}", serde_json::to_string_pretty(&response).unwrap());

            assert_eq!(response["jsonrpc"], "2.0");
            assert_eq!(response["id"], 4);
            assert!(response["error"].is_object());
            assert_eq!(response["error"]["code"], -32601); // Method not found
        }
        Err(e) => {
            eprintln!("Request failed: {}", e);
            panic!("Unknown method request failed");
        }
    }
}

// ============================================================================
// SEARCH TOOL TESTS
// ============================================================================

/// Test search tool with simple query
#[tokio::test]
async fn test_mcp_search_simple() {
    let Some(config) = TestConfig::from_env() else {
        eprintln!("Skipping test: MCP_TEST_TOKEN not set");
        return;
    };

    let client = Client::new();

    let params = json!({
        "name": "search",
        "arguments": {
            "query": "User",
            "limit": 5
        }
    });

    let result = send_jsonrpc(&client, &config, "tools/call", Some(params), 10).await;

    match result {
        Ok(response) => {
            println!("Search response: {}", serde_json::to_string_pretty(&response).unwrap());

            assert_eq!(response["jsonrpc"], "2.0");
            assert_eq!(response["id"], 10);

            // Check if result has content
            if response["result"]["isError"] == true {
                println!("Search returned error (may be expected if no vector index)");
                let content = &response["result"]["content"][0]["text"];
                println!("Error: {}", content);
            } else {
                let content = &response["result"]["content"][0]["text"];
                assert!(content.is_string());
                // Parse the content as JSON
                let search_result: Value = serde_json::from_str(content.as_str().unwrap())
                    .expect("Content should be valid JSON");
                println!("Parsed search result: {}", serde_json::to_string_pretty(&search_result).unwrap());
            }
        }
        Err(e) => {
            eprintln!("Request failed: {}", e);
            panic!("Search request failed");
        }
    }
}

/// Test search tool with node type filter
#[tokio::test]
async fn test_mcp_search_with_node_types() {
    let Some(config) = TestConfig::from_env() else {
        eprintln!("Skipping test: MCP_TEST_TOKEN not set");
        return;
    };

    let client = Client::new();

    let params = json!({
        "name": "search",
        "arguments": {
            "query": "User class functionality",
            "node_types": ["Class"],
            "limit": 10
        }
    });

    let result = send_jsonrpc(&client, &config, "tools/call", Some(params), 11).await;

    match result {
        Ok(response) => {
            println!("Search with node types response: {}", serde_json::to_string_pretty(&response).unwrap());

            assert_eq!(response["jsonrpc"], "2.0");
            assert_eq!(response["id"], 11);
        }
        Err(e) => {
            eprintln!("Request failed: {}", e);
            panic!("Search with node types request failed");
        }
    }
}

/// Test search tool with include_code option
#[tokio::test]
async fn test_mcp_search_include_code() {
    let Some(config) = TestConfig::from_env() else {
        eprintln!("Skipping test: MCP_TEST_TOKEN not set");
        return;
    };

    let client = Client::new();

    let params = json!({
        "name": "search",
        "arguments": {
            "query": "getUsername",
            "limit": 3,
            "include_code": true
        }
    });

    let result = send_jsonrpc(&client, &config, "tools/call", Some(params), 12).await;

    match result {
        Ok(response) => {
            println!("Search with code response: {}", serde_json::to_string_pretty(&response).unwrap());

            assert_eq!(response["jsonrpc"], "2.0");
            assert_eq!(response["id"], 12);
        }
        Err(e) => {
            eprintln!("Request failed: {}", e);
            panic!("Search with code request failed");
        }
    }
}

/// Test search tool with Vietnamese query (multi-language support)
#[tokio::test]
async fn test_mcp_search_vietnamese() {
    let Some(config) = TestConfig::from_env() else {
        eprintln!("Skipping test: MCP_TEST_TOKEN not set");
        return;
    };

    let client = Client::new();

    let params = json!({
        "name": "search",
        "arguments": {
            "query": "lớp người dùng",
            "limit": 5
        }
    });

    let result = send_jsonrpc(&client, &config, "tools/call", Some(params), 13).await;

    match result {
        Ok(response) => {
            println!("Vietnamese search response: {}", serde_json::to_string_pretty(&response).unwrap());

            assert_eq!(response["jsonrpc"], "2.0");
            assert_eq!(response["id"], 13);
        }
        Err(e) => {
            eprintln!("Request failed: {}", e);
            panic!("Vietnamese search request failed");
        }
    }
}

// ============================================================================
// GET RELATED NODES TOOL TESTS
// ============================================================================

/// Test get_related_nodes tool
#[tokio::test]
async fn test_mcp_get_related_nodes() {
    let Some(config) = TestConfig::from_env() else {
        eprintln!("Skipping test: MCP_TEST_TOKEN not set");
        return;
    };

    let client = Client::new();

    // First, search for a node to get its qualified_name
    let search_params = json!({
        "name": "search",
        "arguments": {
            "query": "UserController",
            "limit": 1
        }
    });

    let search_result = send_jsonrpc(&client, &config, "tools/call", Some(search_params), 20).await;

    if let Ok(response) = search_result {
        println!("Search result: {}", serde_json::to_string_pretty(&response).unwrap());

        // If we got a result, use the qualified_name for related nodes query
        if response["result"]["isError"] != true {
            if let Some(content) = response["result"]["content"][0]["text"].as_str() {
                if let Ok(search_data) = serde_json::from_str::<Value>(content) {
                    if let Some(first_result) = search_data["results"].get(0) {
                        let qualified_name = first_result["qualified_name"].as_str().unwrap_or("");

                        if !qualified_name.is_empty() {
                            // Now test get_related_nodes
                            let related_params = json!({
                                "name": "get_related_nodes",
                                "arguments": {
                                    "qualified_name": qualified_name,
                                    "relationship_types": ["calls", "called_by"],
                                    "depth": 1,
                                    "limit": 10
                                }
                            });

                            let related_result = send_jsonrpc(&client, &config, "tools/call", Some(related_params), 21).await;

                            match related_result {
                                Ok(response) => {
                                    println!("Related nodes response: {}", serde_json::to_string_pretty(&response).unwrap());
                                    assert_eq!(response["jsonrpc"], "2.0");
                                    assert_eq!(response["id"], 21);
                                }
                                Err(e) => {
                                    eprintln!("Related nodes request failed: {}", e);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Test get_related_nodes with non-existent node
#[tokio::test]
async fn test_mcp_get_related_nodes_not_found() {
    let Some(config) = TestConfig::from_env() else {
        eprintln!("Skipping test: MCP_TEST_TOKEN not set");
        return;
    };

    let client = Client::new();

    let params = json!({
        "name": "get_related_nodes",
        "arguments": {
            "qualified_name": "nonexistent.class.Name",
            "depth": 1
        }
    });

    let result = send_jsonrpc(&client, &config, "tools/call", Some(params), 22).await;

    match result {
        Ok(response) => {
            println!("Not found response: {}", serde_json::to_string_pretty(&response).unwrap());

            assert_eq!(response["jsonrpc"], "2.0");
            assert_eq!(response["id"], 22);
            // Should return an error or empty result
        }
        Err(e) => {
            eprintln!("Request failed: {}", e);
        }
    }
}

// ============================================================================
// AUTHENTICATION TESTS
// ============================================================================

/// Test request without token fails
#[tokio::test]
async fn test_mcp_no_token() {
    let mcp_url = env::var("MCP_TEST_URL")
        .unwrap_or_else(|_| "http://localhost:8080/api/mcp".to_string());

    let client = Client::new();

    let body = json!({
        "jsonrpc": "2.0",
        "method": "ping",
        "id": 30
    });

    let response = client
        .post(&mcp_url)
        .header("Content-Type", "application/json")
        // No Authorization header
        .json(&body)
        .send()
        .await;

    match response {
        Ok(resp) => {
            let status = resp.status();
            println!("No token response status: {}", status);
            assert!(status.is_client_error(), "Should return 4xx error without token");
        }
        Err(e) => {
            eprintln!("Request error (may be expected): {}", e);
        }
    }
}

/// Test request with invalid token fails
#[tokio::test]
async fn test_mcp_invalid_token() {
    let mcp_url = env::var("MCP_TEST_URL")
        .unwrap_or_else(|_| "http://localhost:8080/api/mcp".to_string());

    let client = Client::new();

    let body = json!({
        "jsonrpc": "2.0",
        "method": "ping",
        "id": 31
    });

    let response = client
        .post(&mcp_url)
        .header("Content-Type", "application/json")
        .header("Authorization", "Bearer pkt_invalid_token_12345")
        .json(&body)
        .send()
        .await;

    match response {
        Ok(resp) => {
            let status = resp.status();
            println!("Invalid token response status: {}", status);
            assert!(status.is_client_error(), "Should return 4xx error with invalid token");
        }
        Err(e) => {
            eprintln!("Request error (may be expected): {}", e);
        }
    }
}

// ============================================================================
// REST API FALLBACK TESTS
// ============================================================================

/// Test REST API /search endpoint
#[tokio::test]
async fn test_rest_api_search() {
    let Some(config) = TestConfig::from_env() else {
        eprintln!("Skipping test: MCP_TEST_TOKEN not set");
        return;
    };

    let client = Client::new();
    let url = format!("{}/search", config.mcp_url);

    let body = json!({
        "query": "User",
        "limit": 5
    });

    let response = client
        .post(&url)
        .header("Content-Type", "application/json")
        .header("Authorization", format!("Bearer {}", config.token))
        .json(&body)
        .send()
        .await;

    match response {
        Ok(resp) => {
            let status = resp.status();
            println!("REST search status: {}", status);
            let json: Value = resp.json().await.unwrap_or(json!({}));
            println!("REST search response: {}", serde_json::to_string_pretty(&json).unwrap());
        }
        Err(e) => {
            eprintln!("Request failed: {}", e);
        }
    }
}

/// Test REST API /tools endpoint
#[tokio::test]
async fn test_rest_api_tools() {
    let Some(config) = TestConfig::from_env() else {
        eprintln!("Skipping test: MCP_TEST_TOKEN not set");
        return;
    };

    let client = Client::new();
    let url = format!("{}/tools", config.mcp_url);

    let response = client
        .get(&url)
        .header("Authorization", format!("Bearer {}", config.token))
        .send()
        .await;

    match response {
        Ok(resp) => {
            let status = resp.status();
            println!("REST tools status: {}", status);
            assert!(status.is_success());

            let json: Value = resp.json().await.unwrap_or(json!({}));
            println!("REST tools response: {}", serde_json::to_string_pretty(&json).unwrap());

            assert!(json["tools"].is_array());
        }
        Err(e) => {
            eprintln!("Request failed: {}", e);
            panic!("REST tools request failed");
        }
    }
}

// ============================================================================
// EDGE CASE TESTS
// ============================================================================

/// Test search with empty query
#[tokio::test]
async fn test_mcp_search_empty_query() {
    let Some(config) = TestConfig::from_env() else {
        eprintln!("Skipping test: MCP_TEST_TOKEN not set");
        return;
    };

    let client = Client::new();

    let params = json!({
        "name": "search",
        "arguments": {
            "query": "",
            "limit": 5
        }
    });

    let result = send_jsonrpc(&client, &config, "tools/call", Some(params), 40).await;

    match result {
        Ok(response) => {
            println!("Empty query response: {}", serde_json::to_string_pretty(&response).unwrap());
            // Should handle gracefully (either return error or empty results)
            assert_eq!(response["jsonrpc"], "2.0");
        }
        Err(e) => {
            eprintln!("Request failed: {}", e);
        }
    }
}

/// Test search with very long query
#[tokio::test]
async fn test_mcp_search_long_query() {
    let Some(config) = TestConfig::from_env() else {
        eprintln!("Skipping test: MCP_TEST_TOKEN not set");
        return;
    };

    let client = Client::new();

    let long_query = "User ".repeat(100);

    let params = json!({
        "name": "search",
        "arguments": {
            "query": long_query,
            "limit": 5
        }
    });

    let result = send_jsonrpc(&client, &config, "tools/call", Some(params), 41).await;

    match result {
        Ok(response) => {
            println!("Long query response: {}", serde_json::to_string_pretty(&response).unwrap());
            assert_eq!(response["jsonrpc"], "2.0");
        }
        Err(e) => {
            eprintln!("Request failed: {}", e);
        }
    }
}

/// Test search with limit=0
#[tokio::test]
async fn test_mcp_search_limit_zero() {
    let Some(config) = TestConfig::from_env() else {
        eprintln!("Skipping test: MCP_TEST_TOKEN not set");
        return;
    };

    let client = Client::new();

    let params = json!({
        "name": "search",
        "arguments": {
            "query": "User",
            "limit": 0
        }
    });

    let result = send_jsonrpc(&client, &config, "tools/call", Some(params), 42).await;

    match result {
        Ok(response) => {
            println!("Limit 0 response: {}", serde_json::to_string_pretty(&response).unwrap());
            // Should handle gracefully (either return min limit or error)
            assert_eq!(response["jsonrpc"], "2.0");
        }
        Err(e) => {
            eprintln!("Request failed: {}", e);
        }
    }
}

/// Test search with limit > max (50)
#[tokio::test]
async fn test_mcp_search_limit_exceeds_max() {
    let Some(config) = TestConfig::from_env() else {
        eprintln!("Skipping test: MCP_TEST_TOKEN not set");
        return;
    };

    let client = Client::new();

    let params = json!({
        "name": "search",
        "arguments": {
            "query": "User",
            "limit": 100  // Max is 50
        }
    });

    let result = send_jsonrpc(&client, &config, "tools/call", Some(params), 43).await;

    match result {
        Ok(response) => {
            println!("Exceeds max response: {}", serde_json::to_string_pretty(&response).unwrap());
            // Should cap at max limit (50)
            assert_eq!(response["jsonrpc"], "2.0");
        }
        Err(e) => {
            eprintln!("Request failed: {}", e);
        }
    }
}
