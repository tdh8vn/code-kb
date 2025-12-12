//! Dynamic Node Type models (P9-024, P9-033)
//!
//! Defines custom node types for non-indexed files (e.g., HTML, JSP, config files).
//! These nodes are created via LLM extraction and linked to existing graph nodes.
//!
//! P9-033: Added nested object schema support for OutputFieldType.
//! Now supports defining complex nested JSON structures with validation.

use serde::{Deserialize, Serialize};
use sqlx::FromRow;

// ============================================================================
// OUTPUT FIELD TYPES (P9-033: Enhanced with nested object support)
// ============================================================================

/// Type of output field extracted by LLM
///
/// # P9-033: Nested Object Support
///
/// The `ObjectWithSchema` variant allows defining nested JSON structures with
/// full field definitions for each nested field. This enables:
/// - Validation of nested fields
/// - LLM prompt generation with nested field descriptions
/// - Type checking at each level of nesting
///
/// ## Example
/// ```json
/// {
///   "field_type": {
///     "object_with_schema": [
///       {"name": "path", "field_type": "string", "required": true},
///       {"name": "method", "field_type": "string", "required": true},
///       {"name": "parameters", "field_type": "string_array"}
///     ]
///   }
/// }
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OutputFieldType {
    /// Single string value
    String,
    /// Integer value
    Integer,
    /// Float/decimal value
    Float,
    /// Boolean value
    Boolean,
    /// Array of strings
    StringArray,
    /// Array of integers
    IntegerArray,
    /// Array of objects (without schema validation)
    ObjectArray,
    /// Generic JSON object (no schema validation)
    Object,
    /// Object with nested field definitions (P9-033)
    /// Allows defining the exact structure of nested objects
    ObjectWithSchema(Vec<OutputFieldDef>),
    /// Array of objects with schema (P9-033)
    /// Each element in the array follows the defined schema
    ObjectArrayWithSchema(Vec<OutputFieldDef>),
}

impl std::fmt::Display for OutputFieldType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            OutputFieldType::String => write!(f, "string"),
            OutputFieldType::Integer => write!(f, "integer"),
            OutputFieldType::Float => write!(f, "float"),
            OutputFieldType::Boolean => write!(f, "boolean"),
            OutputFieldType::StringArray => write!(f, "string_array"),
            OutputFieldType::IntegerArray => write!(f, "integer_array"),
            OutputFieldType::ObjectArray => write!(f, "object_array"),
            OutputFieldType::Object => write!(f, "object"),
            OutputFieldType::ObjectWithSchema(_) => write!(f, "object_with_schema"),
            OutputFieldType::ObjectArrayWithSchema(_) => write!(f, "object_array_with_schema"),
        }
    }
}

impl OutputFieldType {
    /// Check if this type requires nested field definitions
    pub fn has_schema(&self) -> bool {
        matches!(self,
            OutputFieldType::ObjectWithSchema(_) |
            OutputFieldType::ObjectArrayWithSchema(_)
        )
    }

    /// Get nested field definitions if available
    pub fn get_nested_fields(&self) -> Option<&Vec<OutputFieldDef>> {
        match self {
            OutputFieldType::ObjectWithSchema(fields) => Some(fields),
            OutputFieldType::ObjectArrayWithSchema(fields) => Some(fields),
            _ => None,
        }
    }

    /// Check if this is an array type
    pub fn is_array(&self) -> bool {
        matches!(self,
            OutputFieldType::StringArray |
            OutputFieldType::IntegerArray |
            OutputFieldType::ObjectArray |
            OutputFieldType::ObjectArrayWithSchema(_)
        )
    }
}

// Implement Eq manually since Vec doesn't impl Eq but we know our Vec<OutputFieldDef> is comparable
impl Eq for OutputFieldType {}

/// Definition of an output field to extract from files
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct OutputFieldDef {
    /// Field name (will be stored in extracted_data JSON)
    pub name: String,
    /// Field type (can be nested for ObjectWithSchema)
    pub field_type: OutputFieldType,
    /// Description for LLM prompt
    pub description: Option<String>,
    /// Is this field required?
    #[serde(default)]
    pub required: bool,
    /// Default value if not provided by LLM
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_value: Option<serde_json::Value>,
    /// Example value for LLM prompt clarity
    #[serde(skip_serializing_if = "Option::is_none")]
    pub example: Option<serde_json::Value>,
}

impl OutputFieldDef {
    /// Create a simple string field
    pub fn string(name: &str, description: Option<&str>, required: bool) -> Self {
        Self {
            name: name.to_string(),
            field_type: OutputFieldType::String,
            description: description.map(String::from),
            required,
            default_value: None,
            example: None,
        }
    }

    /// Create a string array field
    pub fn string_array(name: &str, description: Option<&str>, required: bool) -> Self {
        Self {
            name: name.to_string(),
            field_type: OutputFieldType::StringArray,
            description: description.map(String::from),
            required,
            default_value: None,
            example: None,
        }
    }

    /// Create an object field with nested schema
    pub fn object_with_schema(name: &str, description: Option<&str>, required: bool, nested_fields: Vec<OutputFieldDef>) -> Self {
        Self {
            name: name.to_string(),
            field_type: OutputFieldType::ObjectWithSchema(nested_fields),
            description: description.map(String::from),
            required,
            default_value: None,
            example: None,
        }
    }

    /// Create an object array field with nested schema
    pub fn object_array_with_schema(name: &str, description: Option<&str>, required: bool, nested_fields: Vec<OutputFieldDef>) -> Self {
        Self {
            name: name.to_string(),
            field_type: OutputFieldType::ObjectArrayWithSchema(nested_fields),
            description: description.map(String::from),
            required,
            default_value: None,
            example: None,
        }
    }

    /// Get maximum nesting depth of this field definition
    pub fn max_depth(&self) -> usize {
        match &self.field_type {
            OutputFieldType::ObjectWithSchema(fields) |
            OutputFieldType::ObjectArrayWithSchema(fields) => {
                1 + fields.iter().map(|f| f.max_depth()).max().unwrap_or(0)
            }
            _ => 1,
        }
    }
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
    pub file_patterns: serde_json::Value,        // JSON array
    pub target_node_type: String,
    pub extraction_prompt: String,
    pub output_fields: serde_json::Value,        // JSON array
    pub edge_rules: Option<serde_json::Value>,   // JSON array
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
        let file_patterns: Vec<String> = serde_json::from_value(row.file_patterns)
            .map_err(|e| format!("Failed to parse file_patterns: {}", e))?;

        let output_fields: Vec<OutputFieldDef> = serde_json::from_value(row.output_fields)
            .map_err(|e| format!("Failed to parse output_fields: {}", e))?;

        let edge_rules: Vec<EdgeRule> = row.edge_rules
            .map(|v| serde_json::from_value(v))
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
        let file_patterns: Vec<String> = serde_json::from_value(row.file_patterns)
            .map_err(|e| format!("Failed to parse file_patterns: {}", e))?;

        let output_fields: Vec<OutputFieldDef> = serde_json::from_value(row.output_fields)
            .map_err(|e| format!("Failed to parse output_fields: {}", e))?;

        let edge_rules: Vec<EdgeRule> = row.edge_rules
            .map(|v| serde_json::from_value(v))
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
                OutputFieldDef::string("title", Some("Page title"), true),
                OutputFieldDef::string_array("java_imports", Some("Java classes imported"), false),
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
        let field = OutputFieldDef::string_array("routes", Some("API routes defined in file"), true);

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

    // =========================================================================
    // P9-033: Nested Object Schema Tests
    // =========================================================================

    #[test]
    fn test_output_field_type_new_types() {
        assert_eq!(format!("{}", OutputFieldType::Float), "float");
        assert_eq!(format!("{}", OutputFieldType::IntegerArray), "integer_array");
        assert_eq!(format!("{}", OutputFieldType::ObjectArray), "object_array");
        assert_eq!(format!("{}", OutputFieldType::ObjectWithSchema(vec![])), "object_with_schema");
        assert_eq!(format!("{}", OutputFieldType::ObjectArrayWithSchema(vec![])), "object_array_with_schema");
    }

    #[test]
    fn test_output_field_type_has_schema() {
        assert!(!OutputFieldType::String.has_schema());
        assert!(!OutputFieldType::Object.has_schema());
        assert!(OutputFieldType::ObjectWithSchema(vec![]).has_schema());
        assert!(OutputFieldType::ObjectArrayWithSchema(vec![]).has_schema());
    }

    #[test]
    fn test_output_field_type_is_array() {
        assert!(!OutputFieldType::String.is_array());
        assert!(!OutputFieldType::Object.is_array());
        assert!(OutputFieldType::StringArray.is_array());
        assert!(OutputFieldType::IntegerArray.is_array());
        assert!(OutputFieldType::ObjectArray.is_array());
        assert!(OutputFieldType::ObjectArrayWithSchema(vec![]).is_array());
    }

    #[test]
    fn test_nested_object_schema_creation() {
        // Create a nested schema for API endpoint
        let endpoint_schema = OutputFieldDef::object_with_schema(
            "endpoint",
            Some("API endpoint details"),
            true,
            vec![
                OutputFieldDef::string("path", Some("URL path"), true),
                OutputFieldDef::string("method", Some("HTTP method"), true),
                OutputFieldDef::string_array("parameters", Some("Query parameters"), false),
            ],
        );

        assert_eq!(endpoint_schema.name, "endpoint");
        assert!(endpoint_schema.field_type.has_schema());

        if let OutputFieldType::ObjectWithSchema(fields) = &endpoint_schema.field_type {
            assert_eq!(fields.len(), 3);
            assert_eq!(fields[0].name, "path");
            assert_eq!(fields[1].name, "method");
            assert_eq!(fields[2].name, "parameters");
        } else {
            panic!("Expected ObjectWithSchema");
        }
    }

    #[test]
    fn test_nested_object_array_schema_creation() {
        // Create a schema for array of API endpoints
        let endpoints_schema = OutputFieldDef::object_array_with_schema(
            "endpoints",
            Some("List of API endpoints"),
            true,
            vec![
                OutputFieldDef::string("path", Some("URL path"), true),
                OutputFieldDef::string("method", Some("HTTP method"), true),
            ],
        );

        assert_eq!(endpoints_schema.name, "endpoints");
        assert!(endpoints_schema.field_type.is_array());
        assert!(endpoints_schema.field_type.has_schema());
    }

    #[test]
    fn test_nested_schema_serialization() {
        let nested_field = OutputFieldDef::object_with_schema(
            "config",
            Some("Configuration object"),
            false,
            vec![
                OutputFieldDef::string("name", None, true),
                OutputFieldDef::string("value", None, true),
            ],
        );

        let json = serde_json::to_string_pretty(&nested_field).unwrap();
        assert!(json.contains("object_with_schema"));
        assert!(json.contains("config"));
        assert!(json.contains("name"));
        assert!(json.contains("value"));
    }

    #[test]
    fn test_nested_schema_deserialization() {
        let json = r#"{
            "name": "api_config",
            "field_type": {
                "object_with_schema": [
                    {"name": "host", "field_type": "string", "required": true},
                    {"name": "port", "field_type": "integer", "required": true},
                    {"name": "ssl", "field_type": "boolean", "required": false}
                ]
            },
            "description": "API configuration",
            "required": true
        }"#;

        let field: OutputFieldDef = serde_json::from_str(json).unwrap();
        assert_eq!(field.name, "api_config");
        assert!(field.required);

        if let OutputFieldType::ObjectWithSchema(nested) = &field.field_type {
            assert_eq!(nested.len(), 3);
            assert_eq!(nested[0].name, "host");
            assert_eq!(nested[0].field_type, OutputFieldType::String);
            assert_eq!(nested[1].name, "port");
            assert_eq!(nested[1].field_type, OutputFieldType::Integer);
            assert_eq!(nested[2].name, "ssl");
            assert_eq!(nested[2].field_type, OutputFieldType::Boolean);
        } else {
            panic!("Expected ObjectWithSchema");
        }
    }

    #[test]
    fn test_deeply_nested_schema() {
        // Create a 3-level nested structure
        let deep_nested = OutputFieldDef::object_with_schema(
            "level1",
            None,
            true,
            vec![
                OutputFieldDef::object_with_schema(
                    "level2",
                    None,
                    true,
                    vec![
                        OutputFieldDef::object_with_schema(
                            "level3",
                            None,
                            true,
                            vec![
                                OutputFieldDef::string("value", None, true),
                            ],
                        ),
                    ],
                ),
            ],
        );

        assert_eq!(deep_nested.max_depth(), 4); // 3 levels of nesting + 1 for the leaf
    }

    #[test]
    fn test_max_depth_calculation() {
        // Simple field
        let simple = OutputFieldDef::string("name", None, false);
        assert_eq!(simple.max_depth(), 1);

        // One level nested
        let one_level = OutputFieldDef::object_with_schema(
            "obj",
            None,
            false,
            vec![OutputFieldDef::string("inner", None, false)],
        );
        assert_eq!(one_level.max_depth(), 2);

        // Two level nested
        let two_level = OutputFieldDef::object_with_schema(
            "outer",
            None,
            false,
            vec![
                OutputFieldDef::object_with_schema(
                    "inner",
                    None,
                    false,
                    vec![OutputFieldDef::string("leaf", None, false)],
                ),
            ],
        );
        assert_eq!(two_level.max_depth(), 3);
    }

    #[test]
    fn test_object_array_with_schema_deserialization() {
        let json = r#"{
            "name": "items",
            "field_type": {
                "object_array_with_schema": [
                    {"name": "id", "field_type": "integer", "required": true},
                    {"name": "name", "field_type": "string", "required": true}
                ]
            },
            "required": true
        }"#;

        let field: OutputFieldDef = serde_json::from_str(json).unwrap();
        assert!(field.field_type.is_array());
        assert!(field.field_type.has_schema());

        let nested = field.field_type.get_nested_fields().unwrap();
        assert_eq!(nested.len(), 2);
    }

    #[test]
    fn test_field_with_default_and_example() {
        let json = r#"{
            "name": "count",
            "field_type": "integer",
            "description": "Number of items",
            "required": false,
            "default_value": 10,
            "example": 42
        }"#;

        let field: OutputFieldDef = serde_json::from_str(json).unwrap();
        assert_eq!(field.name, "count");
        assert_eq!(field.default_value, Some(serde_json::json!(10)));
        assert_eq!(field.example, Some(serde_json::json!(42)));
    }

    #[test]
    fn test_complex_real_world_schema() {
        // Simulate a real-world API controller extraction schema
        let api_controller_schema = vec![
            OutputFieldDef::string("controller_name", Some("Name of the controller"), true),
            OutputFieldDef::string_array("dependencies", Some("Injected services"), false),
            OutputFieldDef::object_array_with_schema(
                "endpoints",
                Some("REST API endpoints"),
                true,
                vec![
                    OutputFieldDef::string("path", Some("URL path"), true),
                    OutputFieldDef::string("method", Some("HTTP method (GET, POST, etc.)"), true),
                    OutputFieldDef::string("description", Some("Endpoint description"), false),
                    OutputFieldDef::object_with_schema(
                        "request_body",
                        Some("Request body schema"),
                        false,
                        vec![
                            OutputFieldDef::string("content_type", None, true),
                            OutputFieldDef::string_array("fields", None, false),
                        ],
                    ),
                    OutputFieldDef::object_with_schema(
                        "response",
                        Some("Response schema"),
                        false,
                        vec![
                            OutputFieldDef::string("status_code", None, true),
                            OutputFieldDef::string("content_type", None, false),
                        ],
                    ),
                ],
            ),
        ];

        assert_eq!(api_controller_schema.len(), 3);

        // Verify the endpoints field has the correct structure
        let endpoints_field = &api_controller_schema[2];
        assert_eq!(endpoints_field.name, "endpoints");
        assert!(endpoints_field.field_type.is_array());

        let endpoint_schema = endpoints_field.field_type.get_nested_fields().unwrap();
        assert_eq!(endpoint_schema.len(), 5);

        // Verify nested request_body
        let request_body = &endpoint_schema[3];
        assert_eq!(request_body.name, "request_body");
        assert!(request_body.field_type.has_schema());
    }
}
