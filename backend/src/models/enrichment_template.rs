//! Enrichment Template models (P5-029)
//!
//! Stores customizable enrichment prompt templates for Class, Method, Module entities.
//! These templates define what fields the LLM should extract during code enrichment.
//!
//! P9-030: Added output_fields and edge_rules for edge creation from enriched nodes.
//! P9-031: Added multi-template support with priority and match conditions.

use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use std::collections::HashMap;

// Re-use types from dynamic_node_type for consistency
use crate::models::dynamic_node_type::{OutputFieldDef, EdgeRule};

// ============================================================================
// MATCH CONDITION - Determines which entities a template applies to
// ============================================================================

/// Condition for matching entities to templates
/// Multiple conditions are AND-ed together
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MatchCondition {
    /// Regex pattern for entity name (e.g., ".*Controller$")
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name_pattern: Option<String>,

    /// Glob pattern for file path (e.g., "**/controller/**")
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path_pattern: Option<String>,

    /// Node classifications the entity must have (e.g., ["Entity", "Controller", "Service"])
    /// These are assigned by LLM during classification step
    #[serde(skip_serializing_if = "Option::is_none")]
    pub node_classifications: Option<Vec<String>>,

    /// Parent class the entity must extend
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extends_class: Option<String>,

    /// Interface the entity must implement
    #[serde(skip_serializing_if = "Option::is_none")]
    pub implements_interface: Option<String>,

    /// Custom node properties to match (from graph database)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub node_properties: Option<HashMap<String, String>>,
}

// ============================================================================
// ENTITY TYPE ENUM
// ============================================================================

/// Entity type for enrichment templates
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type, Default)]
#[sqlx(type_name = "ENUM", rename_all = "PascalCase")]
#[serde(rename_all = "PascalCase")]
pub enum EnrichmentEntityType {
    #[default]
    Class,
    Method,
    Module,
    File,
}

impl std::fmt::Display for EnrichmentEntityType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EnrichmentEntityType::Class => write!(f, "Class"),
            EnrichmentEntityType::Method => write!(f, "Method"),
            EnrichmentEntityType::Module => write!(f, "Module"),
            EnrichmentEntityType::File => write!(f, "File"),
        }
    }
}

impl std::str::FromStr for EnrichmentEntityType {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "class" => Ok(EnrichmentEntityType::Class),
            "method" => Ok(EnrichmentEntityType::Method),
            "module" => Ok(EnrichmentEntityType::Module),
            "file" => Ok(EnrichmentEntityType::File),
            _ => Err(format!("Invalid entity type: {}", s)),
        }
    }
}

// ============================================================================
// FIELD DEFINITION - Defines what fields to extract
// ============================================================================

/// Field type enumeration for enrichment output fields
#[derive(Debug, Clone, PartialEq)]
pub enum FieldType {
    /// Simple types: String, Integer, Float, Boolean
    Simple(String),
    /// Enum type with allowed values
    Enum { Enum: Vec<String> },
    /// Array of a type
    Array { Array: String },
    /// Object with nested field definitions
    Object { Object: Vec<FieldDefinition> },
}

// Custom serializer for FieldType
impl Serialize for FieldType {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeMap;

        match self {
            FieldType::Simple(s) => s.serialize(serializer),
            FieldType::Enum { Enum: values } => {
                let mut map = serializer.serialize_map(Some(1))?;
                map.serialize_entry("Enum", values)?;
                map.end()
            }
            FieldType::Array { Array: inner_type } => {
                let mut map = serializer.serialize_map(Some(1))?;
                map.serialize_entry("Array", inner_type)?;
                map.end()
            }
            FieldType::Object { Object: fields } => {
                let mut map = serializer.serialize_map(Some(1))?;
                map.serialize_entry("Object", fields)?;
                map.end()
            }
        }
    }
}

/// Custom deserializer for FieldType that handles multiple formats
mod field_type_deserializer {
    use serde::{self, Deserialize, Deserializer};
    use serde_json::Value;
    use super::FieldType;

    pub fn deserialize<'de, D>(deserializer: D) -> Result<FieldType, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value = Value::deserialize(deserializer)?;

        match value {
            // Simple string format: "String" or "Array"
            Value::String(s) => {
                match s.as_str() {
                    "Array" => Ok(FieldType::Array { Array: "String".to_string() }),
                    _ => Ok(FieldType::Simple(s)),
                }
            }

            // Object format: {"Enum": [...]} or {"Array": "String"} or {"Object": [...]}
            Value::Object(mut map) => {
                if let Some(enum_val) = map.remove("Enum") {
                    match enum_val {
                        Value::Array(arr) => {
                            let strings: Result<Vec<String>, _> = arr
                                .into_iter()
                                .map(|v| match v {
                                    Value::String(s) => Ok(s),
                                    _ => Err(serde::de::Error::custom("Expected string in Enum array")),
                                })
                                .collect();
                            Ok(FieldType::Enum { Enum: strings? })
                        }
                        Value::Object(mut obj) => {
                            // Handle nested case: {"Enum": {"Enum": [...]}}
                            if let Some(nested_val) = obj.remove("Enum") {
                                match nested_val {
                                    Value::Array(arr) => {
                                        let strings: Result<Vec<String>, _> = arr
                                            .into_iter()
                                            .map(|v| match v {
                                                Value::String(s) => Ok(s),
                                                _ => Err(serde::de::Error::custom("Expected string in nested Enum array")),
                                            })
                                            .collect();
                                        Ok(FieldType::Enum { Enum: strings? })
                                    }
                                    _ => Err(serde::de::Error::custom(format!("Expected array in nested Enum, got: {:?}", nested_val))),
                                }
                            } else {
                                Err(serde::de::Error::custom("Invalid nested Enum object format"))
                            }
                        }
                        _ => Err(serde::de::Error::custom("Expected array or object for Enum field")),
                    }
                } else if let Some(array_val) = map.remove("Array") {
                    // Array can be either a string (e.g., "String") or an object (e.g., {"Object": {...}})
                    match array_val {
                        Value::String(s) => Ok(FieldType::Array { Array: s }),
                        Value::Object(mut obj) => {
                            // Handle nested case: {"Array": {"Array": "String"}}
                            if let Some(nested_val) = obj.get("Array") {
                                match nested_val {
                                    Value::String(s) => Ok(FieldType::Array { Array: s.clone() }),
                                    _ => Err(serde::de::Error::custom(format!("Expected string in nested Array, got: {:?}", nested_val))),
                                }
                            } else {
                                // Convert the object to JSON string for storage
                                let json_str = serde_json::to_string(&obj)
                                    .map_err(|e| serde::de::Error::custom(format!("Failed to serialize Array object: {}", e)))?;
                                Ok(FieldType::Array { Array: json_str })
                            }
                        }
                        _ => {
                            // Debug: log the actual value
                            eprintln!("DEBUG: Array field value: {:?}", array_val);
                            Err(serde::de::Error::custom(format!("Expected string or object for Array field, got: {:?}", array_val)))
                        }
                    }
                } else if let Some(object_val) = map.remove("Object") {
                    match object_val {
                        Value::Array(arr) => {
                            // Deserialize nested FieldDefinitions
                            match serde_json::from_value(Value::Array(arr)) {
                                Ok(fields) => Ok(FieldType::Object { Object: fields }),
                                Err(e) => Err(serde::de::Error::custom(format!("Failed to deserialize Object fields: {}", e))),
                            }
                        }
                        Value::Object(_) => {
                            // Object contains a schema definition, convert to JSON string
                            let schema_str = serde_json::to_string(&object_val)
                                .map_err(|e| serde::de::Error::custom(format!("Failed to serialize Object schema: {}", e)))?;
                            Ok(FieldType::Object { Object: vec![
                                super::FieldDefinition {
                                    field_name: "schema".to_string(),
                                    field_type: FieldType::Simple("Object".to_string()),
                                    description: schema_str,
                                    is_required: false,
                                    default_value: None,
                                    example: None,
                                }
                            ]})
                        }
                        _ => {
                            // Debug: log the actual value
                            eprintln!("DEBUG: Object field value: {:?}", object_val);
                            Err(serde::de::Error::custom(format!("Expected array or object for Object field, got: {:?}", object_val)))
                        }
                    }
                } else if let Some(simple_val) = map.remove("Simple") {
                    // Handle wrapped case: {"Simple": "String"}
                    match simple_val {
                        Value::String(s) => Ok(FieldType::Simple(s)),
                        _ => Err(serde::de::Error::custom(format!("Expected string in Simple wrapper, got: {:?}", simple_val))),
                    }
                } else {
                    Err(serde::de::Error::custom(format!("Unknown field type object format. Keys: {:?}", map.keys().collect::<Vec<_>>())))
                }
            }

            _ => Err(serde::de::Error::custom("Invalid field type format")),
        }
    }
}

/// Custom deserializer for field_type that handles both string and object formats
fn deserialize_field_type<'de, D>(deserializer: D) -> Result<FieldType, D::Error>
where
    D: serde::Deserializer<'de>,
{
    field_type_deserializer::deserialize(deserializer)
}

impl Default for FieldType {
    fn default() -> Self {
        FieldType::Simple("String".to_string())
    }
}

/// Defines a single field that the LLM should extract
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct FieldDefinition {
    /// Field name (e.g., "business_purpose", "feature_code")
    pub field_name: String,
    /// Field type (accepts both string and object formats)
    #[serde(default, deserialize_with = "deserialize_field_type")]
    pub field_type: FieldType,
    /// Human-readable description for the LLM
    pub description: String,
    /// Is this field required in the output?
    #[serde(default)]
    pub is_required: bool,
    /// Default value if not extracted
    pub default_value: Option<serde_json::Value>,
    /// Example value for the LLM
    pub example: Option<serde_json::Value>,
}

// ============================================================================
// VALIDATION RULES
// ============================================================================

/// Validation rule for enrichment output
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationRule {
    /// Field this rule applies to
    pub field_name: String,
    /// Validation type
    pub rule_type: ValidationRuleType,
    /// Error message if validation fails
    pub error_message: Option<String>,
}

/// Types of validation rules
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "params")]
pub enum ValidationRuleType {
    /// Field must not be empty
    NotEmpty,
    /// Field must be from a list
    OneOf(Vec<String>),
    /// String length constraints
    Length { min: Option<usize>, max: Option<usize> },
    /// Numeric range
    Range { min: Option<f64>, max: Option<f64> },
    /// Regex pattern match
    Pattern(String),
    /// Array length constraints
    ArrayLength { min: Option<usize>, max: Option<usize> },
}

// ============================================================================
// DATABASE ROW MODELS
// ============================================================================

/// Database row for enrichment_templates table
#[derive(Debug, Clone, FromRow)]
pub struct EnrichmentTemplateRow {
    pub id: String,
    pub project_id: String,
    pub entity_type: String,
    /// JSON array of entity types this template applies to (e.g., ["Function", "Method"])
    pub entity_types: Option<serde_json::Value>,
    pub template_name: String,
    pub template_version: String,
    pub system_prompt: Option<String>,
    pub prompt_template: String,
    pub required_fields: serde_json::Value,
    /// JSON array of field names that cannot be removed when customizing template
    pub system_required_fields: Option<serde_json::Value>,
    pub custom_fields: Option<serde_json::Value>,
    pub validation_rules: Option<serde_json::Value>,
    /// P9-030: Additional output fields for LLM extraction (for edge creation)
    pub output_fields: Option<serde_json::Value>,
    /// P9-030: Edge creation rules
    pub edge_rules: Option<serde_json::Value>,
    pub is_active: bool,
    pub is_system: bool,
    /// P9-031: Priority for template ordering (lower number = process first)
    pub priority: i32,
    /// P9-031: Conditions for matching entities
    pub match_condition: Option<serde_json::Value>,
    /// P9-031: Human-readable description
    pub description: Option<String>,
    /// P9-040: Node classifications this template applies to (e.g., ["Entity", "DTO"])
    pub node_classifications: Option<serde_json::Value>,
    /// Whether to override existing enriched data when running enrichment (default: false)
    pub override_existing: bool,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

/// Database row for default_enrichment_templates table
#[derive(Debug, Clone, FromRow)]
pub struct DefaultEnrichmentTemplateRow {
    pub id: String,
    pub entity_type: String,
    /// JSON array of entity types this template applies to (e.g., ["Function", "Method"])
    pub entity_types: Option<serde_json::Value>,
    pub template_name: String,
    pub template_version: String,
    pub description: String,
    pub prompt_template: String,
    pub required_fields: serde_json::Value,
    /// JSON array of field names that cannot be removed when customizing template
    pub system_required_fields: Option<serde_json::Value>,
    /// Additional output fields for LLM extraction (for edge creation)
    pub output_fields: Option<serde_json::Value>,
    /// Edge creation rules for BELONGS_TO_FEATURE etc.
    pub edge_rules: Option<serde_json::Value>,
    /// P9-040: Node classifications this template applies to (e.g., ["Entity", "DTO"])
    pub node_classifications: Option<serde_json::Value>,
    /// Whether to override existing enriched data when running enrichment (default: false)
    pub override_existing: bool,
    /// Priority for processing order (lower = first). Functions=10, Classes=20, Modules=30
    pub priority: i32,
    pub display_order: i32,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

// ============================================================================
// API RESPONSE MODELS
// ============================================================================

/// Enrichment template response (API format)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnrichmentTemplateResponse {
    pub id: String,
    pub project_id: String,
    pub entity_type: String,
    /// Array of entity types this template applies to (e.g., ["Function", "Method"])
    pub entity_types: Option<Vec<String>>,
    pub template_name: String,
    pub template_version: String,
    pub system_prompt: Option<String>,
    pub prompt_template: String,
    pub required_fields: Vec<FieldDefinition>,
    /// Array of field names that cannot be removed when customizing template
    pub system_required_fields: Option<Vec<String>>,
    pub custom_fields: Option<Vec<FieldDefinition>>,
    pub validation_rules: Option<Vec<ValidationRule>>,
    /// P9-030: Additional output fields for edge creation
    pub output_fields: Option<Vec<OutputFieldDef>>,
    /// P9-030: Edge creation rules
    pub edge_rules: Option<Vec<EdgeRule>>,
    pub is_active: bool,
    pub is_system: bool,
    /// P9-031: Priority for template ordering (lower number = process first)
    pub priority: i32,
    /// P9-031: Conditions for matching entities
    pub match_condition: Option<MatchCondition>,
    /// P9-031: Human-readable description
    pub description: Option<String>,
    /// P9-040: Node classifications this template applies to (e.g., ["Entity", "DTO"])
    pub node_classifications: Option<Vec<String>>,
    /// Whether to override existing enriched data when running enrichment (default: false)
    pub override_existing: bool,
    pub created_at: String,
    pub updated_at: String,
}

impl TryFrom<EnrichmentTemplateRow> for EnrichmentTemplateResponse {
    type Error = serde_json::Error;

    fn try_from(row: EnrichmentTemplateRow) -> Result<Self, Self::Error> {
        let required_fields: Vec<FieldDefinition> = serde_json::from_value(row.required_fields)?;
        // Parse entity_types (JSON array of entity type strings)
        let entity_types: Option<Vec<String>> = row
            .entity_types
            .as_ref()
            .map(|v| serde_json::from_value(v.clone()))
            .transpose()?;
        // Parse system_required_fields (JSON array of field names)
        let system_required_fields: Option<Vec<String>> = row
            .system_required_fields
            .as_ref()
            .map(|v| serde_json::from_value(v.clone()))
            .transpose()?;
        let custom_fields: Option<Vec<FieldDefinition>> = row
            .custom_fields
            .map(|v| serde_json::from_value(v))
            .transpose()?;
        let validation_rules: Option<Vec<ValidationRule>> = row
            .validation_rules
            .map(|v| serde_json::from_value(v))
            .transpose()?;
        // P9-030: Parse output_fields and edge_rules
        let output_fields: Option<Vec<OutputFieldDef>> = row
            .output_fields
            .as_ref()
            .map(|v| serde_json::from_value(v.clone()))
            .transpose()?;
        let edge_rules: Option<Vec<EdgeRule>> = row
            .edge_rules
            .as_ref()
            .map(|v| serde_json::from_value(v.clone()))
            .transpose()?;
        // P9-031: Parse match_condition
        let match_condition: Option<MatchCondition> = row
            .match_condition
            .as_ref()
            .map(|v| serde_json::from_value(v.clone()))
            .transpose()?;
        // P9-040: Parse node_classifications
        let node_classifications: Option<Vec<String>> = row
            .node_classifications
            .as_ref()
            .map(|v| serde_json::from_value(v.clone()))
            .transpose()?;

        Ok(EnrichmentTemplateResponse {
            id: row.id,
            project_id: row.project_id,
            entity_type: row.entity_type,
            entity_types,
            template_name: row.template_name,
            template_version: row.template_version,
            system_prompt: row.system_prompt,
            prompt_template: row.prompt_template,
            required_fields,
            system_required_fields,
            custom_fields,
            validation_rules,
            output_fields,
            edge_rules,
            is_active: row.is_active,
            is_system: row.is_system,
            priority: row.priority,
            match_condition,
            description: row.description,
            node_classifications,
            override_existing: row.override_existing,
            created_at: row.created_at.to_rfc3339(),
            updated_at: row.updated_at.to_rfc3339(),
        })
    }
}

/// Default enrichment template response (API format)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DefaultEnrichmentTemplateResponse {
    pub id: String,
    pub entity_type: String,
    /// Array of entity types this template applies to (e.g., ["Function", "Method"])
    pub entity_types: Option<Vec<String>>,
    pub template_name: String,
    pub template_version: String,
    pub description: String,
    pub prompt_template: String,
    pub required_fields: Vec<FieldDefinition>,
    /// Array of field names that cannot be removed when customizing template
    pub system_required_fields: Option<Vec<String>>,
    /// Additional output fields for LLM extraction (for edge creation)
    pub output_fields: Option<Vec<OutputFieldDef>>,
    /// Edge creation rules for BELONGS_TO_FEATURE etc.
    pub edge_rules: Option<Vec<EdgeRule>>,
    /// P9-040: Node classifications this template applies to (e.g., ["Entity", "DTO"])
    pub node_classifications: Option<Vec<String>>,
    /// Whether to override existing enriched data when running enrichment (default: false)
    pub override_existing: bool,
    /// Priority for processing order (lower = first). Functions=10, Classes=20, Modules=30
    pub priority: i32,
    pub display_order: i32,
}

impl TryFrom<DefaultEnrichmentTemplateRow> for DefaultEnrichmentTemplateResponse {
    type Error = serde_json::Error;

    fn try_from(row: DefaultEnrichmentTemplateRow) -> Result<Self, Self::Error> {
        // Debug log to see what we're trying to parse
        log::debug!("Parsing required_fields for template {}: {:?}", row.id, row.required_fields);

        let required_fields: Vec<FieldDefinition> = serde_json::from_value(row.required_fields)
            .map_err(|e| {
                log::error!("Failed to parse required_fields for template {}: {}", row.id, e);
                e
            })?;
        // Parse entity_types (JSON array of entity type strings)
        let entity_types: Option<Vec<String>> = row
            .entity_types
            .as_ref()
            .map(|v| serde_json::from_value(v.clone()))
            .transpose()?;
        // Parse system_required_fields (JSON array of field names)
        let system_required_fields: Option<Vec<String>> = row
            .system_required_fields
            .as_ref()
            .map(|v| serde_json::from_value(v.clone()))
            .transpose()?;
        let output_fields: Option<Vec<OutputFieldDef>> = row
            .output_fields
            .as_ref()
            .map(|v| serde_json::from_value(v.clone()))
            .transpose()?;
        let edge_rules: Option<Vec<EdgeRule>> = row
            .edge_rules
            .as_ref()
            .map(|v| serde_json::from_value(v.clone()))
            .transpose()?;
        // P9-040: Parse node_classifications
        let node_classifications: Option<Vec<String>> = row
            .node_classifications
            .as_ref()
            .map(|v| serde_json::from_value(v.clone()))
            .transpose()?;

        Ok(DefaultEnrichmentTemplateResponse {
            id: row.id,
            entity_type: row.entity_type,
            entity_types,
            template_name: row.template_name,
            template_version: row.template_version,
            description: row.description,
            prompt_template: row.prompt_template,
            required_fields,
            system_required_fields,
            output_fields,
            edge_rules,
            node_classifications,
            override_existing: row.override_existing,
            priority: row.priority,
            display_order: row.display_order,
        })
    }
}

/// Simplified template info for listing
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnrichmentTemplateInfo {
    pub id: String,
    pub entity_type: String,
    pub template_name: String,
    pub template_version: String,
    pub is_active: bool,
    pub is_system: bool,
    pub field_count: usize,
    /// P9-031: Priority for template ordering
    pub priority: i32,
    /// P9-031: Whether this template has match conditions
    pub has_conditions: bool,
    /// P9-031: Human-readable description
    pub description: Option<String>,
    /// P9-040: Node classifications this template applies to
    pub node_classifications: Option<Vec<String>>,
    /// Whether to override existing enriched data when running enrichment (default: false)
    pub override_existing: bool,
    pub created_at: String,
}

impl TryFrom<EnrichmentTemplateRow> for EnrichmentTemplateInfo {
    type Error = serde_json::Error;

    fn try_from(row: EnrichmentTemplateRow) -> Result<Self, Self::Error> {
        let required_fields: Vec<FieldDefinition> = serde_json::from_value(row.required_fields)?;
        let custom_fields: Option<Vec<FieldDefinition>> = row
            .custom_fields
            .map(|v| serde_json::from_value(v))
            .transpose()?;
        // P9-040: Parse node_classifications
        let node_classifications: Option<Vec<String>> = row
            .node_classifications
            .as_ref()
            .map(|v| serde_json::from_value(v.clone()))
            .transpose()?;

        let field_count = required_fields.len() + custom_fields.map(|f| f.len()).unwrap_or(0);
        let has_conditions = row.match_condition.is_some();

        Ok(EnrichmentTemplateInfo {
            id: row.id,
            entity_type: row.entity_type,
            template_name: row.template_name,
            template_version: row.template_version,
            is_active: row.is_active,
            is_system: row.is_system,
            field_count,
            priority: row.priority,
            has_conditions,
            description: row.description,
            node_classifications,
            override_existing: row.override_existing,
            created_at: row.created_at.to_rfc3339(),
        })
    }
}

// ============================================================================
// API REQUEST MODELS
// ============================================================================

/// Request to create an enrichment template
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateEnrichmentTemplateRequest {
    /// Entity type this template applies to (e.g., "Class", "Method", "Module", "File", or dynamic types like "View")
    pub entity_type: String,
    /// Template name
    pub template_name: String,
    /// Template version (default: "1.0")
    #[serde(default = "default_version")]
    pub template_version: String,
    /// Optional custom system prompt (overrides project system prompt)
    pub system_prompt: Option<String>,
    /// Main prompt template (Handlebars format)
    pub prompt_template: String,
    /// Required output fields
    pub required_fields: Vec<FieldDefinition>,
    /// Custom additional fields
    pub custom_fields: Option<Vec<FieldDefinition>>,
    /// Validation rules
    pub validation_rules: Option<Vec<ValidationRule>>,
    /// P9-030: Additional output fields for edge creation
    pub output_fields: Option<Vec<OutputFieldDef>>,
    /// P9-030: Edge creation rules
    pub edge_rules: Option<Vec<EdgeRule>>,
    /// Should this be the active template?
    #[serde(default = "default_true")]
    pub is_active: bool,
    /// P9-031: Priority for template ordering (higher number = higher priority, default: 50)
    #[serde(default = "default_priority")]
    pub priority: i32,
    /// P9-031: Conditions for matching entities
    pub match_condition: Option<MatchCondition>,
    /// P9-031: Human-readable description
    pub description: Option<String>,
    /// P9-040: Node classifications this template applies to (e.g., ["Entity", "DTO"])
    pub node_classifications: Option<Vec<String>>,
    /// Whether to override existing enriched data when running enrichment (default: false)
    #[serde(default)]
    pub override_existing: bool,
}

fn default_priority() -> i32 {
    50
}

fn default_version() -> String {
    "1.0".to_string()
}

fn default_true() -> bool {
    true
}

/// Request to update an enrichment template
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateEnrichmentTemplateRequest {
    /// Template name
    pub template_name: Option<String>,
    /// Template version
    pub template_version: Option<String>,
    /// Custom system prompt
    pub system_prompt: Option<String>,
    /// Main prompt template
    pub prompt_template: Option<String>,
    /// Required output fields
    pub required_fields: Option<Vec<FieldDefinition>>,
    /// Custom additional fields
    pub custom_fields: Option<Vec<FieldDefinition>>,
    /// Validation rules
    pub validation_rules: Option<Vec<ValidationRule>>,
    /// P9-030: Additional output fields for edge creation
    pub output_fields: Option<Vec<OutputFieldDef>>,
    /// P9-030: Edge creation rules
    pub edge_rules: Option<Vec<EdgeRule>>,
    /// P9-031: Priority for template ordering
    pub priority: Option<i32>,
    /// P9-031: Conditions for matching entities
    pub match_condition: Option<MatchCondition>,
    /// P9-031: Human-readable description
    pub description: Option<String>,
    /// P9-031: Set is_active status
    pub is_active: Option<bool>,
    /// P9-040: Node classifications this template applies to (e.g., ["Entity", "DTO"])
    pub node_classifications: Option<Vec<String>>,
    /// Whether to override existing enriched data when running enrichment
    pub override_existing: Option<bool>,
}

/// Request to create from default template
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateFromDefaultRequest {
    /// Default template ID to use
    pub default_template_id: String,
    /// Optional custom template name
    pub template_name: Option<String>,
    /// Additional custom fields to add
    pub additional_fields: Option<Vec<FieldDefinition>>,
    /// Override system prompt
    pub system_prompt: Option<String>,
}

/// Query parameters for listing templates
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListTemplatesQuery {
    /// Filter by entity type (e.g., "Class", "Method", "Module", "File", or dynamic types like "View")
    pub entity_type: Option<String>,
    /// Filter by active status
    pub is_active: Option<bool>,
    /// Include system templates
    #[serde(default = "default_true")]
    pub include_system: bool,
}

// ============================================================================
// TEMPLATE RENDERING CONTEXT
// ============================================================================

/// Context for rendering a template (Handlebars variables)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TemplateRenderContext {
    /// System prompt (project context)
    pub system_prompt: String,
    /// Available features
    pub features: Vec<FeatureContext>,
    /// Entity-specific context (varies by type)
    #[serde(flatten)]
    pub entity_context: serde_json::Value,
}

/// Feature info for template rendering
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeatureContext {
    pub code: String,
    pub name: String,
    pub description: String,
}


// ============================================================================
// TESTS
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_entity_type_from_str() {
        assert_eq!(
            "Class".parse::<EnrichmentEntityType>().unwrap(),
            EnrichmentEntityType::Class
        );
        assert_eq!(
            "method".parse::<EnrichmentEntityType>().unwrap(),
            EnrichmentEntityType::Method
        );
        assert_eq!(
            "MODULE".parse::<EnrichmentEntityType>().unwrap(),
            EnrichmentEntityType::Module
        );
        assert_eq!(
            "file".parse::<EnrichmentEntityType>().unwrap(),
            EnrichmentEntityType::File
        );
        assert_eq!(
            "FILE".parse::<EnrichmentEntityType>().unwrap(),
            EnrichmentEntityType::File
        );
    }

    #[test]
    fn test_entity_type_display() {
        assert_eq!(format!("{}", EnrichmentEntityType::Class), "Class");
        assert_eq!(format!("{}", EnrichmentEntityType::Method), "Method");
        assert_eq!(format!("{}", EnrichmentEntityType::Module), "Module");
        assert_eq!(format!("{}", EnrichmentEntityType::File), "File");
    }

    #[test]
    fn test_field_definition_deserialize() {
        let json = r#"{
            "field_name": "business_purpose",
            "field_type": "String",
            "description": "Business purpose of the class",
            "is_required": true
        }"#;

        let field: FieldDefinition = serde_json::from_str(json).unwrap();
        assert_eq!(field.field_name, "business_purpose");
        assert!(field.is_required);
    }

    #[test]
    fn test_field_type_enum_deserialize() {
        let json = r#"{
            "field_name": "layer",
            "field_type": {"Enum": ["Presentation", "Business", "DataAccess"]},
            "description": "Architectural layer",
            "is_required": true
        }"#;

        let field: FieldDefinition = serde_json::from_str(json).unwrap();
        if let FieldType::Enum { Enum: values } = field.field_type {
            assert_eq!(values.len(), 3);
            assert!(values.contains(&"Business".to_string()));
        } else {
            panic!("Expected Enum field type");
        }
    }

    #[test]
    fn test_field_type_array_deserialize() {
        let json = r#"{
            "field_name": "design_patterns",
            "field_type": {"Array": "String"},
            "description": "Design patterns used",
            "is_required": false
        }"#;

        let field: FieldDefinition = serde_json::from_str(json).unwrap();
        if let FieldType::Array { Array: inner } = field.field_type {
            assert_eq!(inner, "String");
        } else {
            panic!("Expected Array field type");
        }
    }

    #[test]
    fn test_validation_rule_deserialize() {
        let json = r#"{
            "field_name": "complexity_level",
            "rule_type": {"type": "OneOf", "params": ["Low", "Medium", "High"]},
            "error_message": "Must be one of Low, Medium, High"
        }"#;

        let rule: ValidationRule = serde_json::from_str(json).unwrap();
        assert_eq!(rule.field_name, "complexity_level");
        if let ValidationRuleType::OneOf(values) = rule.rule_type {
            assert_eq!(values.len(), 3);
        } else {
            panic!("Expected OneOf rule type");
        }
    }

    #[test]
    fn test_create_request_defaults() {
        let json = r#"{
            "entity_type": "Class",
            "template_name": "My Template",
            "prompt_template": "Analyze this class...",
            "required_fields": []
        }"#;

        let req: CreateEnrichmentTemplateRequest = serde_json::from_str(json).unwrap();
        assert_eq!(req.template_version, "1.0");
        assert!(req.is_active);
    }
}
