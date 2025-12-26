//! Node Discovery Models (P5-063)
//!
//! Data models for node discovery tool inputs and outputs.
//! Used by LLM tools to search and retrieve parsed code nodes.

use serde::{Deserialize, Serialize};

// ============================================================================
// Output Models
// ============================================================================

/// Summary of a discovered node (compact format for search results)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NodeSummary {
    /// Fully qualified name (e.g., "com.example.UserController.listUsers")
    pub qualified_name: String,
    /// Node type: "class", "method", "function", "interface", "module"
    pub node_type: String,
    /// Short name (e.g., "listUsers")
    pub name: String,
    /// File path relative to project root
    pub file_path: String,
    /// Programming language
    pub language: String,
    /// AI-enriched description (if available)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Method signature or class declaration
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signature: Option<String>,
    /// Similarity score for semantic search (0.0 - 1.0)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub similarity: Option<f32>,
}

/// Full node details with relationships
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NodeDetails {
    /// Fully qualified name
    pub qualified_name: String,
    /// Node type
    pub node_type: String,
    /// Short name
    pub name: String,
    /// File path
    pub file_path: String,
    /// Starting line number
    pub line_start: i32,
    /// Ending line number
    pub line_end: i32,
    /// Programming language
    pub language: String,

    // Type-specific fields
    /// Method/function signature
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signature: Option<String>,
    /// Return type for methods/functions
    #[serde(skip_serializing_if = "Option::is_none")]
    pub return_type: Option<String>,
    /// Parameters for methods/functions
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub parameters: Vec<NodeParameterInfo>,
    /// Modifiers (public, static, async, etc.)
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub modifiers: Vec<String>,
    /// Parent class for inheritance
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extends_class: Option<String>,
    /// Implemented interfaces
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub implements: Vec<String>,
    /// Markers (Java annotations, Python decorators, Rust attributes, etc.)
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub markers: Vec<String>,

    // Enriched fields (if available)
    /// AI-generated description
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Business purpose
    #[serde(skip_serializing_if = "Option::is_none")]
    pub business_purpose: Option<String>,
    /// Assigned feature code
    #[serde(skip_serializing_if = "Option::is_none")]
    pub feature_code: Option<String>,

    // Relationships
    /// Related nodes (calls, uses, extends, etc.)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub relationships: Option<NodeRelationships>,
    /// Source code (if requested)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_code: Option<String>,
}

/// Relationships of a node
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NodeRelationships {
    /// Methods/functions this node calls
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub calls: Vec<String>,
    /// Methods/functions that call this node
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub called_by: Vec<String>,
    /// Classes/types this node uses
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub uses: Vec<String>,
    /// Nodes that use this node
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub used_by: Vec<String>,
    /// Nested definitions (methods in class, etc.)
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub defines: Vec<String>,
    /// Parent definition (class containing method, etc.)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub defined_in: Option<String>,
}

/// Method summary for list_methods tool
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MethodSummary {
    /// Fully qualified method name
    pub qualified_name: String,
    /// Method name
    pub name: String,
    /// Full method signature
    pub signature: String,
    /// Return type
    pub return_type: String,
    /// Visibility: public, private, protected, package
    pub visibility: String,
    /// Whether method is static
    pub is_static: bool,
    /// Method parameters
    #[serde(default)]
    pub parameters: Vec<NodeParameterInfo>,
    /// Markers (Java annotations, Python decorators, Rust attributes, etc.)
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub markers: Vec<String>,
}

/// Parameter information for node discovery
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NodeParameterInfo {
    /// Parameter name
    pub name: String,
    /// Parameter type
    pub param_type: String,
    /// Default value (if any)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_value: Option<String>,
}

/// Relationship result for get_related_nodes tool
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RelationshipResult {
    /// Relationship type (CALLS, USES, EXTENDS, etc.)
    pub relationship_type: String,
    /// Direction: "outgoing" or "incoming"
    pub direction: String,
    /// Target node
    pub target: NodeSummary,
}

// ============================================================================
// Tool Argument Models
// ============================================================================

/// Arguments for search_nodes tool
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchNodesArgs {
    /// Search query - class name, method name, or description
    pub query: String,
    /// Filter by node type: class, method, function, interface
    #[serde(default)]
    pub node_types: Option<Vec<String>>,
    /// Filter by language: java, typescript, python
    #[serde(default)]
    pub languages: Option<Vec<String>>,
    /// Maximum results (default: 10, max: 50)
    #[serde(default = "default_limit")]
    pub limit: usize,
    /// Include source code in results
    #[serde(default)]
    pub include_code: bool,
}

/// Arguments for get_node_by_fqn tool
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetNodeByFQNArgs {
    /// Fully qualified name of the node
    pub qualified_name: String,
    /// Include source code (default: true)
    #[serde(default = "default_true")]
    pub include_code: bool,
    /// Include relationships (default: true)
    #[serde(default = "default_true")]
    pub include_relationships: bool,
}

/// Arguments for list_methods tool
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListMethodsArgs {
    /// Fully qualified class name
    #[serde(default)]
    pub class_name: Option<String>,
    /// File path (alternative to class_name)
    #[serde(default)]
    pub file_path: Option<String>,
    /// Filter by visibility: public, private, protected
    #[serde(default)]
    pub visibility: Option<Vec<String>>,
    /// Maximum results (default: 50)
    #[serde(default = "default_limit_50")]
    pub limit: usize,
}

/// Arguments for get_node_by_path tool
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetNodeByPathArgs {
    /// File path relative to project root
    pub file_path: String,
    /// Filter by node type
    #[serde(default)]
    pub node_types: Option<Vec<String>>,
}

/// Arguments for find_by_import tool
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FindByImportArgs {
    /// Import pattern (e.g., "com.example.model.User" or "com.example.model.*")
    pub import_pattern: String,
    /// Exact match only (default: false, supports wildcards)
    #[serde(default)]
    pub exact_match: bool,
}

/// Arguments for get_related_nodes tool
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetRelatedNodesArgs {
    /// Starting node's qualified name
    pub qualified_name: String,
    /// Filter by relationship type: CALLS, USES, EXTENDS, IMPLEMENTS
    #[serde(default)]
    pub relationship_types: Option<Vec<String>>,
    /// Direction: "outgoing", "incoming", or "both"
    #[serde(default = "default_direction")]
    pub direction: String,
    /// Traversal depth (default: 1, max: 3)
    #[serde(default = "default_depth")]
    pub depth: usize,
    /// Maximum results (default: 10)
    #[serde(default = "default_limit")]
    pub limit: usize,
}

/// Arguments for search_by_annotation tool
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchByAnnotationArgs {
    /// Annotation name (with or without @)
    pub annotation: String,
    /// Filter by node type: class, method
    #[serde(default)]
    pub node_types: Option<Vec<String>>,
}

// ============================================================================
// Direction Enum
// ============================================================================

/// Direction for relationship traversal
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RelationshipDirection {
    /// Outgoing relationships (this node → others)
    Outgoing,
    /// Incoming relationships (others → this node)
    Incoming,
    /// Both directions
    Both,
}

impl RelationshipDirection {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Outgoing => "outgoing",
            Self::Incoming => "incoming",
            Self::Both => "both",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "outgoing" => Self::Outgoing,
            "incoming" => Self::Incoming,
            _ => Self::Both,
        }
    }
}

// ============================================================================
// Default Functions
// ============================================================================

fn default_limit() -> usize {
    10
}

fn default_limit_50() -> usize {
    50
}

fn default_depth() -> usize {
    1
}

fn default_direction() -> String {
    "both".to_string()
}

fn default_true() -> bool {
    true
}

// ============================================================================
// Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_search_nodes_args_defaults() {
        let args: SearchNodesArgs = serde_json::from_str(r#"{"query": "UserController"}"#).unwrap();
        assert_eq!(args.query, "UserController");
        assert_eq!(args.limit, 10);
        assert!(args.node_types.is_none());
        assert!(!args.include_code);
    }

    #[test]
    fn test_search_nodes_args_full() {
        let args: SearchNodesArgs = serde_json::from_str(
            r#"{"query": "User", "node_types": ["class", "interface"], "languages": ["java"], "limit": 20, "include_code": true}"#
        ).unwrap();
        assert_eq!(args.query, "User");
        assert_eq!(args.node_types, Some(vec!["class".to_string(), "interface".to_string()]));
        assert_eq!(args.languages, Some(vec!["java".to_string()]));
        assert_eq!(args.limit, 20);
        assert!(args.include_code);
    }

    #[test]
    fn test_get_node_by_fqn_args_defaults() {
        let args: GetNodeByFQNArgs =
            serde_json::from_str(r#"{"qualified_name": "com.example.User"}"#).unwrap();
        assert_eq!(args.qualified_name, "com.example.User");
        assert!(args.include_code);
        assert!(args.include_relationships);
    }

    #[test]
    fn test_list_methods_args_defaults() {
        let args: ListMethodsArgs = serde_json::from_str(r#"{}"#).unwrap();
        assert!(args.class_name.is_none());
        assert!(args.file_path.is_none());
        assert_eq!(args.limit, 50);
    }

    #[test]
    fn test_find_by_import_args() {
        let args: FindByImportArgs =
            serde_json::from_str(r#"{"import_pattern": "com.example.model.*"}"#).unwrap();
        assert_eq!(args.import_pattern, "com.example.model.*");
        assert!(!args.exact_match);
    }

    #[test]
    fn test_get_related_nodes_args_defaults() {
        let args: GetRelatedNodesArgs =
            serde_json::from_str(r#"{"qualified_name": "com.example.Service"}"#).unwrap();
        assert_eq!(args.qualified_name, "com.example.Service");
        assert_eq!(args.direction, "both");
        assert_eq!(args.depth, 1);
        assert_eq!(args.limit, 10);
    }

    #[test]
    fn test_search_by_annotation_args() {
        let args: SearchByAnnotationArgs =
            serde_json::from_str(r#"{"annotation": "@Controller", "node_types": ["class"]}"#)
                .unwrap();
        assert_eq!(args.annotation, "@Controller");
        assert_eq!(args.node_types, Some(vec!["class".to_string()]));
    }

    #[test]
    fn test_node_summary_serialization() {
        let summary = NodeSummary {
            qualified_name: "com.example.UserController".to_string(),
            node_type: "class".to_string(),
            name: "UserController".to_string(),
            file_path: "src/main/java/com/example/UserController.java".to_string(),
            language: "java".to_string(),
            description: Some("Handles user-related HTTP requests".to_string()),
            signature: Some("public class UserController".to_string()),
            similarity: Some(0.95),
        };
        let json = serde_json::to_string(&summary).unwrap();
        assert!(json.contains("UserController"));
        assert!(json.contains("0.95"));
    }

    #[test]
    fn test_node_summary_skip_none() {
        let summary = NodeSummary {
            qualified_name: "func".to_string(),
            node_type: "function".to_string(),
            name: "func".to_string(),
            file_path: "main.py".to_string(),
            language: "python".to_string(),
            description: None,
            signature: None,
            similarity: None,
        };
        let json = serde_json::to_string(&summary).unwrap();
        assert!(!json.contains("description"));
        assert!(!json.contains("signature"));
        assert!(!json.contains("similarity"));
    }

    #[test]
    fn test_method_summary_serialization() {
        let method = MethodSummary {
            qualified_name: "com.example.UserController.listUsers".to_string(),
            name: "listUsers".to_string(),
            signature: "public List<User> listUsers()".to_string(),
            return_type: "List<User>".to_string(),
            visibility: "public".to_string(),
            is_static: false,
            parameters: vec![],
            markers: vec!["@GetMapping".to_string()],
        };
        let json = serde_json::to_string(&method).unwrap();
        assert!(json.contains("listUsers"));
        assert!(json.contains("@GetMapping"));
    }

    #[test]
    fn test_relationship_direction() {
        assert_eq!(RelationshipDirection::from_str("outgoing"), RelationshipDirection::Outgoing);
        assert_eq!(RelationshipDirection::from_str("INCOMING"), RelationshipDirection::Incoming);
        assert_eq!(RelationshipDirection::from_str("both"), RelationshipDirection::Both);
        assert_eq!(RelationshipDirection::from_str("invalid"), RelationshipDirection::Both);

        assert_eq!(RelationshipDirection::Outgoing.as_str(), "outgoing");
    }
}
