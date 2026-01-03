//! MCP API Schemas
//!
//! Input/Output types for the MCP (Model Context Protocol) API.
//! These are used by AI agents like Claude Code to search and explore code.

use serde::{Deserialize, Serialize};

// ============================================================================
// PATH UTILITIES
// ============================================================================

/// Convert storage file path to relative path
///
/// Storage paths look like: `./storage/{project_id}/source/{relative_path}`
/// or with backslashes on Windows: `.\\storage\\{project_id}\\source\\{relative_path}`
///
/// This function extracts only the relative path part.
pub fn to_relative_path(file_path: &str) -> String {
    // Normalize path separators
    let normalized = file_path.replace('\\', "/");

    // Pattern: ./storage/{project_id}/source/{relative_path}
    // or: storage/{project_id}/source/{relative_path}
    if let Some(pos) = normalized.find("/source/") {
        return normalized[pos + 8..].to_string(); // Skip "/source/"
    }

    // Fallback: return as-is if pattern not found
    file_path.to_string()
}

// ============================================================================
// SEARCH TOOL SCHEMAS
// ============================================================================

/// Search request from AI agent
#[derive(Debug, Clone, Deserialize)]
pub struct SearchRequest {
    /// Natural language query or code pattern (any language supported)
    pub query: String,

    /// Filter by node types: "Function", "Class", "Method", "Module", "Interface"
    #[serde(default)]
    pub node_types: Vec<String>,

    /// Maximum results to return (1-50, default: 10)
    #[serde(default = "default_limit")]
    pub limit: usize,

    /// Include source code in results
    #[serde(default)]
    pub include_code: bool,
}

fn default_limit() -> usize {
    10
}

/// Search response to AI agent
#[derive(Debug, Clone, Serialize)]
pub struct SearchResponse {
    /// Ranked search results
    pub results: Vec<SearchResult>,

    /// LLM-generated summary (in user's language)
    pub search_summary: String,

    /// Total candidates found before filtering
    pub total_candidates: usize,

    /// Processing time in milliseconds
    pub processing_time_ms: u64,
}

/// Individual search result
#[derive(Debug, Clone, Serialize)]
pub struct SearchResult {
    /// Fully qualified name (unique identifier)
    pub qualified_name: String,

    /// Node type: Function, Class, Method, Module, Interface
    pub node_type: String,

    /// Short name
    pub name: String,

    /// File path relative to project root
    pub file_path: String,

    /// Start line in file
    pub start_line: u32,

    /// End line in file
    pub end_line: u32,

    /// Description from enrichment (English)
    pub description: String,

    /// LLM explanation of why this result is relevant (in user's language)
    pub relevance_reason: String,

    /// Source code (only if include_code=true)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_code: Option<String>,

    /// Keywords from enrichment
    #[serde(skip_serializing_if = "Vec::is_empty", default)]
    pub keywords: Vec<String>,

    /// Business domain
    #[serde(skip_serializing_if = "Option::is_none")]
    pub business_domain: Option<String>,
}

// ============================================================================
// RELATED NODES TOOL SCHEMAS
// ============================================================================

/// Request to get related nodes
#[derive(Debug, Clone, Deserialize)]
pub struct GetRelatedNodesRequest {
    /// The qualified name of the node to explore from
    pub qualified_name: String,

    /// Types of relationships to follow
    /// Options: "calls", "called_by", "uses_type", "used_by_type", "imports", "imported_by"
    #[serde(default)]
    pub relationship_types: Vec<String>,

    /// How many hops to traverse (1-3, default: 1)
    #[serde(default = "default_depth")]
    pub depth: usize,

    /// Maximum related nodes to return per relationship type
    #[serde(default = "default_related_limit")]
    pub limit: usize,
}

fn default_depth() -> usize {
    1
}

fn default_related_limit() -> usize {
    10
}

/// Response with related nodes
#[derive(Debug, Clone, Serialize)]
pub struct GetRelatedNodesResponse {
    /// The source node
    pub node: NodeSummary,

    /// Related nodes grouped by relationship type
    pub relationships: RelationshipGroups,
}

/// Summary info about a node
#[derive(Debug, Clone, Serialize)]
pub struct NodeSummary {
    pub qualified_name: String,
    pub name: String,
    pub node_type: String,
    pub file_path: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

/// Groups of related nodes by relationship type
#[derive(Debug, Clone, Serialize, Default)]
pub struct RelationshipGroups {
    #[serde(skip_serializing_if = "Vec::is_empty", default)]
    pub calls: Vec<RelatedNode>,

    #[serde(skip_serializing_if = "Vec::is_empty", default)]
    pub called_by: Vec<RelatedNode>,

    #[serde(skip_serializing_if = "Vec::is_empty", default)]
    pub uses_type: Vec<RelatedNode>,

    #[serde(skip_serializing_if = "Vec::is_empty", default)]
    pub used_by_type: Vec<RelatedNode>,

    #[serde(skip_serializing_if = "Vec::is_empty", default)]
    pub imports: Vec<RelatedNode>,

    #[serde(skip_serializing_if = "Vec::is_empty", default)]
    pub imported_by: Vec<RelatedNode>,
}

/// A related node with relationship info
#[derive(Debug, Clone, Serialize)]
pub struct RelatedNode {
    pub qualified_name: String,
    pub name: String,
    pub node_type: String,
    pub file_path: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Distance from source node (1 = direct connection)
    pub depth: usize,
}

// ============================================================================
// INTERNAL SCHEMAS (not exposed in API)
// ============================================================================

/// Internal candidate result during search pipeline
#[derive(Debug, Clone)]
pub struct CandidateResult {
    pub qualified_name: String,
    pub node_type: String,
    pub name: String,
    pub file_path: String,
    pub start_line: u32,
    pub end_line: u32,
    pub description: String,
    pub keywords: Vec<String>,
    pub business_domain: Option<String>,

    /// Score from keyword search (0.0-1.0)
    pub keyword_score: f32,
    /// Score from semantic search (cosine similarity)
    pub semantic_score: f32,
    /// Combined score: 0.3*keyword + 0.7*semantic
    pub combined_score: f32,
}

impl CandidateResult {
    pub fn new(
        qualified_name: String,
        node_type: String,
        name: String,
        file_path: String,
        start_line: u32,
        end_line: u32,
        description: String,
    ) -> Self {
        Self {
            qualified_name,
            node_type,
            name,
            file_path,
            start_line,
            end_line,
            description,
            keywords: Vec::new(),
            business_domain: None,
            keyword_score: 0.0,
            semantic_score: 0.0,
            combined_score: 0.0,
        }
    }

    /// Calculate combined score from keyword and semantic scores
    pub fn calculate_combined_score(&mut self) {
        self.combined_score = 0.3 * self.keyword_score + 0.7 * self.semantic_score;
    }
}

/// LLM reranking response
#[derive(Debug, Clone, Deserialize)]
pub struct LLMRerankResponse {
    pub ranked_results: Vec<RankedItem>,
    pub search_summary: String,
}

/// Single ranked item from LLM
#[derive(Debug, Clone, Deserialize)]
pub struct RankedItem {
    pub qualified_name: String,
    pub relevance_reason: String,
}

// ============================================================================
// MCP TOOL DEFINITIONS
// ============================================================================

/// MCP tool definition for listing available tools
#[derive(Debug, Clone, Serialize)]
pub struct McpToolDefinition {
    pub name: String,
    pub description: String,
    #[serde(rename = "inputSchema")]
    pub input_schema: serde_json::Value,
}

/// Get the search tool definition for MCP clients
pub fn get_search_tool_definition() -> McpToolDefinition {
    McpToolDefinition {
        name: "search".to_string(),
        description: "Search for code definitions (functions, classes, methods) in the project using natural language or code patterns. Supports queries in any language (English, Vietnamese, Japanese, etc.). Returns ranked results with explanations of why each result is relevant.".to_string(),
        input_schema: serde_json::json!({
            "type": "object",
            "properties": {
                "query": {
                    "type": "string",
                    "description": "Natural language query or code pattern to search for. Can be in any language. Examples: 'authentication logic', 'hàm xử lý thanh toán', 'async fn process', 'StripeService'"
                },
                "node_types": {
                    "type": "array",
                    "items": { "type": "string" },
                    "description": "Filter by node types. Options: 'Function', 'Class', 'Method', 'Module', 'Interface'. If empty, searches all types.",
                    "default": []
                },
                "limit": {
                    "type": "integer",
                    "description": "Maximum number of results to return",
                    "default": 10,
                    "minimum": 1,
                    "maximum": 50
                },
                "include_code": {
                    "type": "boolean",
                    "description": "Whether to include source code in results. Set to true when you need to see the actual implementation.",
                    "default": false
                }
            },
            "required": ["query"]
        }),
    }
}

/// Get the related nodes tool definition for MCP clients
pub fn get_related_nodes_tool_definition() -> McpToolDefinition {
    McpToolDefinition {
        name: "get_related_nodes".to_string(),
        description: "Get nodes related to a specific code entity through graph relationships. Use after search to explore call chains, dependencies, or usages.".to_string(),
        input_schema: serde_json::json!({
            "type": "object",
            "properties": {
                "qualified_name": {
                    "type": "string",
                    "description": "The qualified name of the node to explore from"
                },
                "relationship_types": {
                    "type": "array",
                    "items": {
                        "type": "string",
                        "enum": ["calls", "called_by", "uses_type", "used_by_type", "imports", "imported_by"]
                    },
                    "description": "Types of relationships to follow. Default: all types",
                    "default": []
                },
                "depth": {
                    "type": "integer",
                    "description": "How many hops to traverse (1-3). Default: 1",
                    "default": 1,
                    "minimum": 1,
                    "maximum": 3
                },
                "limit": {
                    "type": "integer",
                    "description": "Maximum related nodes to return per relationship type",
                    "default": 10,
                    "maximum": 50
                }
            },
            "required": ["qualified_name"]
        }),
    }
}

/// Get all available MCP tools
pub fn get_all_tool_definitions() -> Vec<McpToolDefinition> {
    vec![
        get_search_tool_definition(),
        get_related_nodes_tool_definition(),
    ]
}
