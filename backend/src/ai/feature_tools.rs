//! Feature Discovery Tools for LLM (P5-023)
//!
//! Tool definitions for LLM-assisted feature discovery during enrichment.
//! These tools allow the LLM to search and explore features instead of
//! receiving the entire feature list in the prompt.
//!
//! Available tools:
//! - search_features: Semantic search for features by query
//! - list_features: List features (root-level or children of a parent)
//! - get_feature_details: Get complete details of a specific feature

use serde::{Deserialize, Serialize};
use serde_json::json;

use super::ToolDefinition;

/// Arguments for search_features tool
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchFeaturesArgs {
    /// Search query (keywords, description fragments)
    pub query: String,
    /// Maximum number of results (default: 5)
    #[serde(default = "default_search_limit")]
    pub limit: usize,
}

fn default_search_limit() -> usize {
    5
}

/// Arguments for list_features tool
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListFeaturesArgs {
    /// Parent feature code (None for root-level features)
    #[serde(default)]
    pub parent_code: Option<String>,
    /// Maximum number of results (default: 10)
    #[serde(default = "default_list_limit")]
    pub limit: usize,
}

fn default_list_limit() -> usize {
    10
}

/// Arguments for get_feature_details tool
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetFeatureDetailsArgs {
    /// Feature code to retrieve
    pub code: String,
}

/// Get the names of all feature tools
pub fn get_feature_tool_names() -> Vec<&'static str> {
    vec!["search_features", "list_features", "get_feature_details"]
}

/// Check if a tool name is a feature tool
pub fn is_feature_tool(name: &str) -> bool {
    matches!(name, "search_features" | "list_features" | "get_feature_details")
}

/// Get all feature tool definitions for LLM
///
/// Returns three tools:
/// 1. search_features - Semantic search using embeddings
/// 2. list_features - Browse feature hierarchy
/// 3. get_feature_details - Get full feature information
pub fn get_feature_tool_definitions() -> Vec<ToolDefinition> {
    vec![
        // search_features - Semantic search with embeddings
        ToolDefinition {
            name: "search_features".to_string(),
            description: "Search for features by keywords, description, or semantic similarity. \
                Use this when you have a specific query about what the code does \
                (e.g., 'payment processing', 'user authentication', 'order management'). \
                Returns features ranked by relevance.".to_string(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "query": {
                        "type": "string",
                        "description": "Search query - keywords, phrases, or description of the feature you're looking for"
                    },
                    "limit": {
                        "type": "integer",
                        "description": "Maximum number of results to return (default: 5)",
                        "default": 5,
                        "minimum": 1,
                        "maximum": 20
                    }
                },
                "required": ["query"]
            }),
        },

        // list_features - Browse hierarchy
        ToolDefinition {
            name: "list_features".to_string(),
            description: "List features in the project. Without parent_code, returns root-level features. \
                With parent_code, returns children of that feature. Use this to explore the feature hierarchy \
                when you're not sure what features exist.".to_string(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "parent_code": {
                        "type": "string",
                        "description": "Parent feature code to list children of. If not provided, lists root-level features."
                    },
                    "limit": {
                        "type": "integer",
                        "description": "Maximum number of results to return (default: 10)",
                        "default": 10,
                        "minimum": 1,
                        "maximum": 50
                    }
                },
                "required": []
            }),
        },

        // get_feature_details - Full feature info
        ToolDefinition {
            name: "get_feature_details".to_string(),
            description: "Get complete details of a specific feature by its code. \
                Use this after search_features or list_features to get full information \
                about a feature before assigning code to it. \
                Returns: code, name, description, keywords, package patterns, and parent feature.".to_string(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "code": {
                        "type": "string",
                        "description": "The feature code to retrieve details for"
                    }
                },
                "required": ["code"]
            }),
        },
    ]
}

/// Feature summary returned by search/list tools
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeatureSummary {
    /// Feature code (unique identifier)
    pub code: String,
    /// Human-readable name
    pub name: String,
    /// Brief description
    pub description: String,
    /// Similarity score (only for search results)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub similarity: Option<f32>,
}

/// Full feature details returned by get_feature_details
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeatureDetails {
    /// Feature code (unique identifier)
    pub code: String,
    /// Human-readable name
    pub name: String,
    /// Detailed description
    pub description: String,
    /// Keywords for matching
    pub keywords: Vec<String>,
    /// Package patterns (glob patterns for auto-assignment)
    pub package_patterns: Vec<String>,
    /// Parent feature code (for hierarchical features)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_code: Option<String>,
    /// Number of child features
    pub child_count: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_feature_tool_definitions() {
        let tools = get_feature_tool_definitions();
        assert_eq!(tools.len(), 3);

        let names: Vec<_> = tools.iter().map(|t| t.name.as_str()).collect();
        assert!(names.contains(&"search_features"));
        assert!(names.contains(&"list_features"));
        assert!(names.contains(&"get_feature_details"));
    }

    #[test]
    fn test_search_features_args_default() {
        let args: SearchFeaturesArgs = serde_json::from_str(r#"{"query": "auth"}"#).unwrap();
        assert_eq!(args.query, "auth");
        assert_eq!(args.limit, 5); // default
    }

    #[test]
    fn test_list_features_args_default() {
        let args: ListFeaturesArgs = serde_json::from_str(r#"{}"#).unwrap();
        assert!(args.parent_code.is_none());
        assert_eq!(args.limit, 10); // default
    }

    #[test]
    fn test_get_feature_details_args() {
        let args: GetFeatureDetailsArgs =
            serde_json::from_str(r#"{"code": "FEAT-AUTH"}"#).unwrap();
        assert_eq!(args.code, "FEAT-AUTH");
    }

    #[test]
    fn test_feature_summary_serialization() {
        let summary = FeatureSummary {
            code: "FEAT-001".to_string(),
            name: "Authentication".to_string(),
            description: "User authentication".to_string(),
            similarity: Some(0.95),
        };
        let json = serde_json::to_string(&summary).unwrap();
        assert!(json.contains("FEAT-001"));
        assert!(json.contains("0.95"));
    }

    #[test]
    fn test_feature_details_serialization() {
        let details = FeatureDetails {
            code: "FEAT-001".to_string(),
            name: "Authentication".to_string(),
            description: "User authentication and authorization".to_string(),
            keywords: vec!["login".to_string(), "oauth".to_string()],
            package_patterns: vec!["com.example.auth.*".to_string()],
            parent_code: None,
            child_count: 3,
        };
        let json = serde_json::to_string(&details).unwrap();
        assert!(json.contains("login"));
        assert!(json.contains("child_count"));
        assert!(!json.contains("parent_code")); // skip_serializing_if = None
    }
}
