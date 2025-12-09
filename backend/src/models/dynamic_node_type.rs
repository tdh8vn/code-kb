//! Dynamic Node Type models (P9-024)
//!
//! Defines custom node types for non-indexed files (e.g., HTML, JSP, config files).
//! These nodes are created via LLM extraction and linked to existing graph nodes.

use serde::{Deserialize, Serialize};
use sqlx::FromRow;

// ============================================================================
// OUTPUT FIELD TYPES
// ============================================================================

/// Type of output field extracted by LLM
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OutputFieldType {
    /// Single string value
    String,
    /// Integer value
    Integer,
    /// Boolean value
    Boolean,
    /// Array of strings
    StringArray,
    /// JSON object
    Object,
}

impl std::fmt::Display for OutputFieldType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            OutputFieldType::String => write!(f, "string"),
            OutputFieldType::Integer => write!(f, "integer"),
            OutputFieldType::Boolean => write!(f, "boolean"),
            OutputFieldType::StringArray => write!(f, "string_array"),
            OutputFieldType::Object => write!(f, "object"),
        }
    }
}

/// Definition of an output field to extract from files
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OutputFieldDef {
    /// Field name (will be stored in extracted_data JSON)
    pub name: String,
    /// Field type
    pub field_type: OutputFieldType,
    /// Description for LLM prompt
    pub description: Option<String>,
    /// Is this field required?
    #[serde(default)]
    pub required: bool,
}

// ============================================================================
// EDGE RULE TYPES
// ============================================================================

/// Strategy for matching extracted values to target nodes
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MatchStrategy {
    /// Match by qualified_name property
    QualifiedName,
    /// Match by simple name property
    SimpleName,
    /// Match by file_path property
    FilePath,
    /// Use regex pattern on target property
    Regex,
}

impl std::fmt::Display for MatchStrategy {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MatchStrategy::QualifiedName => write!(f, "qualified_name"),
            MatchStrategy::SimpleName => write!(f, "simple_name"),
            MatchStrategy::FilePath => write!(f, "file_path"),
            MatchStrategy::Regex => write!(f, "regex"),
        }
    }
}

/// Rule for creating edges from extracted data to existing nodes
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EdgeRule {
    /// Output field to use for matching (e.g., "java_imports")
    pub field: String,
    /// Type of edge to create (e.g., "REFERENCES", "USES", "IMPORTS")
    pub edge_type: String,
    /// Target node type to link to (e.g., "Class", "Function", "Module")
    pub target_node_type: String,
    /// How to match values to target nodes
    #[serde(default = "default_match_strategy")]
    pub match_strategy: MatchStrategy,
    /// Optional: regex pattern for MatchStrategy::Regex
    pub regex_pattern: Option<String>,
    /// Optional: property to match against (default: depends on strategy)
    pub target_property: Option<String>,
}

fn default_match_strategy() -> MatchStrategy {
    MatchStrategy::QualifiedName
}

// ============================================================================
// DATABASE ROW MODEL
// ============================================================================

/// Database row for dynamic_node_types table
#[derive(Debug, Clone, FromRow)]
pub struct DynamicNodeTypeRow {
    pub id: String,
    pub project_id: String,
    pub rule_name: String,
    pub description: Option<String>,
    pub file_patterns: String,        // JSON array
    pub target_node_type: String,
    pub extraction_prompt: String,
    pub output_fields: String,        // JSON array
    pub edge_rules: Option<String>,   // JSON array
    pub priority: i32,
    pub is_active: bool,
    pub created_at: i64,
    pub updated_at: i64,
}

// ============================================================================
// API RESPONSE MODELS
// ============================================================================

/// Dynamic node type response (API format)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DynamicNodeTypeResponse {
    pub id: String,
    pub project_id: String,
    pub rule_name: String,
    pub description: Option<String>,
    pub file_patterns: Vec<String>,
    pub target_node_type: String,
    pub extraction_prompt: String,
    pub output_fields: Vec<OutputFieldDef>,
    pub edge_rules: Vec<EdgeRule>,
    pub priority: i32,
    pub is_active: bool,
    pub created_at: i64,
    pub updated_at: i64,
}

impl TryFrom<DynamicNodeTypeRow> for DynamicNodeTypeResponse {
    type Error = String;

    fn try_from(row: DynamicNodeTypeRow) -> Result<Self, Self::Error> {
        let file_patterns: Vec<String> = serde_json::from_str(&row.file_patterns)
            .map_err(|e| format!("Failed to parse file_patterns: {}", e))?;

        let output_fields: Vec<OutputFieldDef> = serde_json::from_str(&row.output_fields)
            .map_err(|e| format!("Failed to parse output_fields: {}", e))?;

        let edge_rules: Vec<EdgeRule> = row.edge_rules
            .as_ref()
            .map(|s| serde_json::from_str(s))
            .transpose()
            .map_err(|e| format!("Failed to parse edge_rules: {}", e))?
            .unwrap_or_default();

        Ok(DynamicNodeTypeResponse {
            id: row.id,
            project_id: row.project_id,
            rule_name: row.rule_name,
            description: row.description,
            file_patterns,
            target_node_type: row.target_node_type,
            extraction_prompt: row.extraction_prompt,
            output_fields,
            edge_rules,
            priority: row.priority,
            is_active: row.is_active,
            created_at: row.created_at,
            updated_at: row.updated_at,
        })
    }
}

/// Simplified info for listing
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DynamicNodeTypeInfo {
    pub id: String,
    pub rule_name: String,
    pub target_node_type: String,
    pub file_patterns: Vec<String>,
    pub output_field_count: usize,
    pub edge_rule_count: usize,
    pub priority: i32,
    pub is_active: bool,
}

impl TryFrom<DynamicNodeTypeRow> for DynamicNodeTypeInfo {
    type Error = String;

    fn try_from(row: DynamicNodeTypeRow) -> Result<Self, Self::Error> {
        let file_patterns: Vec<String> = serde_json::from_str(&row.file_patterns)
            .map_err(|e| format!("Failed to parse file_patterns: {}", e))?;

        let output_fields: Vec<OutputFieldDef> = serde_json::from_str(&row.output_fields)
            .map_err(|e| format!("Failed to parse output_fields: {}", e))?;

        let edge_rules: Vec<EdgeRule> = row.edge_rules
            .as_ref()
            .map(|s| serde_json::from_str(s))
            .transpose()
            .map_err(|e| format!("Failed to parse edge_rules: {}", e))?
            .unwrap_or_default();

        Ok(DynamicNodeTypeInfo {
            id: row.id,
            rule_name: row.rule_name,
            target_node_type: row.target_node_type,
            file_patterns,
            output_field_count: output_fields.len(),
            edge_rule_count: edge_rules.len(),
            priority: row.priority,
            is_active: row.is_active,
        })
    }
}

// ============================================================================
// API REQUEST MODELS
// ============================================================================

/// Request to create a dynamic node type
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateDynamicNodeTypeRequest {
    /// Rule name for identification
    pub rule_name: String,
    /// Description of what this node type represents
    pub description: Option<String>,
    /// File patterns to match (glob patterns like "*.html", "templates/**/*.hbs")
    pub file_patterns: Vec<String>,
    /// Target node type to create (e.g., "View", "Template", "Page")
    pub target_node_type: String,
    /// LLM prompt for extracting data from files
    pub extraction_prompt: String,
    /// Output field definitions
    pub output_fields: Vec<OutputFieldDef>,
    /// Edge creation rules (optional)
    #[serde(default)]
    pub edge_rules: Vec<EdgeRule>,
    /// Priority (higher = evaluated first)
    #[serde(default)]
    pub priority: i32,
    /// Is this rule active?
    #[serde(default = "default_true")]
    pub is_active: bool,
}

fn default_true() -> bool {
    true
}

/// Request to update a dynamic node type
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateDynamicNodeTypeRequest {
    pub rule_name: Option<String>,
    pub description: Option<String>,
    pub file_patterns: Option<Vec<String>>,
    pub target_node_type: Option<String>,
    pub extraction_prompt: Option<String>,
    pub output_fields: Option<Vec<OutputFieldDef>>,
    pub edge_rules: Option<Vec<EdgeRule>>,
    pub priority: Option<i32>,
    pub is_active: Option<bool>,
}

/// Query parameters for listing dynamic node types
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ListDynamicNodeTypesQuery {
    /// Filter by active status
    pub is_active: Option<bool>,
    /// Filter by target node type
    pub target_node_type: Option<String>,
}

// ============================================================================
// PROCESSING MODELS
// ============================================================================

/// Result of processing a file with a dynamic node type rule
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DynamicNodeResult {
    /// ID of the created dynamic node
    pub node_id: String,
    /// File path that was processed
    pub file_path: String,
    /// Node type created (from target_node_type)
    pub node_type: String,
    /// Qualified name for the node
    pub qualified_name: String,
    /// Extracted data from LLM (as JSON)
    pub extracted_data: serde_json::Value,
    /// Edges created from edge rules
    pub edges_created: Vec<CreatedEdge>,
}

/// Information about an edge created from dynamic node
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreatedEdge {
    pub edge_type: String,
    pub target_qualified_name: String,
    pub target_node_type: String,
    pub source_field: String,
}

/// Request to process files with dynamic node rules
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessDynamicNodesRequest {
    /// Optional: Limit to specific rule IDs
    pub rule_ids: Option<Vec<String>>,
    /// Optional: Limit to specific file paths
    pub file_paths: Option<Vec<String>>,
    /// Overwrite existing dynamic nodes?
    #[serde(default)]
    pub overwrite: bool,
}

/// Progress tracking for dynamic node processing
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DynamicNodeProcessingProgress {
    pub total_files: usize,
    pub processed_files: usize,
    pub nodes_created: usize,
    pub edges_created: usize,
    pub errors: Vec<String>,
    pub current_file: Option<String>,
}

// ============================================================================
// PREVIEW MODELS
// ============================================================================

/// Request to preview matching files for a dynamic node type
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PreviewDynamicNodeMatchesRequest {
    /// File patterns to test
    pub file_patterns: Vec<String>,
    /// Maximum files to return
    #[serde(default = "default_limit")]
    pub limit: usize,
}

fn default_limit() -> usize {
    50
}

/// Response for preview matches
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PreviewDynamicNodeMatchesResponse {
    /// Total matching files
    pub total_matches: usize,
    /// Sample file paths
    pub sample_files: Vec<String>,
}

// ============================================================================
// TESTS
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_output_field_type_display() {
        assert_eq!(format!("{}", OutputFieldType::String), "string");
        assert_eq!(format!("{}", OutputFieldType::StringArray), "string_array");
    }

    #[test]
    fn test_match_strategy_display() {
        assert_eq!(format!("{}", MatchStrategy::QualifiedName), "qualified_name");
        assert_eq!(format!("{}", MatchStrategy::FilePath), "file_path");
    }

    #[test]
    fn test_create_request_serialization() {
        let req = CreateDynamicNodeTypeRequest {
            rule_name: "JSP Views".to_string(),
            description: Some("Extract data from JSP files".to_string()),
            file_patterns: vec!["*.jsp".to_string(), "WEB-INF/**/*.jsp".to_string()],
            target_node_type: "View".to_string(),
            extraction_prompt: "Extract the following from this JSP file...".to_string(),
            output_fields: vec![
                OutputFieldDef {
                    name: "title".to_string(),
                    field_type: OutputFieldType::String,
                    description: Some("Page title".to_string()),
                    required: true,
                },
                OutputFieldDef {
                    name: "java_imports".to_string(),
                    field_type: OutputFieldType::StringArray,
                    description: Some("Java classes imported".to_string()),
                    required: false,
                },
            ],
            edge_rules: vec![
                EdgeRule {
                    field: "java_imports".to_string(),
                    edge_type: "REFERENCES".to_string(),
                    target_node_type: "Class".to_string(),
                    match_strategy: MatchStrategy::QualifiedName,
                    regex_pattern: None,
                    target_property: None,
                },
            ],
            priority: 10,
            is_active: true,
        };

        let json = serde_json::to_string_pretty(&req).unwrap();
        assert!(json.contains("JSP Views"));
        assert!(json.contains("*.jsp"));
        assert!(json.contains("java_imports"));
    }

    #[test]
    fn test_edge_rule_default_strategy() {
        let json = r#"{
            "field": "imports",
            "edge_type": "REFERENCES",
            "target_node_type": "Class"
        }"#;

        let rule: EdgeRule = serde_json::from_str(json).unwrap();
        assert_eq!(rule.match_strategy, MatchStrategy::QualifiedName);
    }

    #[test]
    fn test_create_request_defaults() {
        let json = r#"{
            "rule_name": "HTML Templates",
            "file_patterns": ["*.html"],
            "target_node_type": "Template",
            "extraction_prompt": "Extract data...",
            "output_fields": []
        }"#;

        let req: CreateDynamicNodeTypeRequest = serde_json::from_str(json).unwrap();
        assert!(req.is_active);
        assert_eq!(req.priority, 0);
        assert!(req.edge_rules.is_empty());
    }

    #[test]
    fn test_output_field_serialization() {
        let field = OutputFieldDef {
            name: "routes".to_string(),
            field_type: OutputFieldType::StringArray,
            description: Some("API routes defined in file".to_string()),
            required: true,
        };

        let json = serde_json::to_string(&field).unwrap();
        assert!(json.contains("string_array"));
        assert!(json.contains("routes"));
    }

    #[test]
    fn test_dynamic_node_result() {
        let result = DynamicNodeResult {
            node_id: "node-123".to_string(),
            file_path: "views/home.jsp".to_string(),
            node_type: "View".to_string(),
            qualified_name: "views.home".to_string(),
            extracted_data: serde_json::json!({
                "title": "Home Page",
                "java_imports": ["com.example.User", "com.example.Order"]
            }),
            edges_created: vec![
                CreatedEdge {
                    edge_type: "REFERENCES".to_string(),
                    target_qualified_name: "com.example.User".to_string(),
                    target_node_type: "Class".to_string(),
                    source_field: "java_imports".to_string(),
                },
            ],
        };

        let json = serde_json::to_string_pretty(&result).unwrap();
        assert!(json.contains("home.jsp"));
        assert!(json.contains("com.example.User"));
    }
}
