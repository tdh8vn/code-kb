//! Classification Template models (P9-040)
//!
//! Stores classification prompt templates for Step 1 of the Two-Step Enrichment Process.
//! These templates define how to classify nodes (e.g., Class → Entity/DTO/Service).
//! Classification uses a small model for cost-effective initial categorization.

use serde::{Deserialize, Serialize};
use sqlx::FromRow;

use crate::models::node_classification::{DetectionRule, ClassificationResult};

// ============================================================================
// NODE TYPE ENUM (for classification)
// ============================================================================

/// Node types that can be classified
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "ENUM", rename_all = "PascalCase")]
#[serde(rename_all = "PascalCase")]
pub enum ClassificationNodeType {
    Class,
    Method,
    Module,
    Function,
    Interface,
    Enum,
}

impl std::fmt::Display for ClassificationNodeType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ClassificationNodeType::Class => write!(f, "Class"),
            ClassificationNodeType::Method => write!(f, "Method"),
            ClassificationNodeType::Module => write!(f, "Module"),
            ClassificationNodeType::Function => write!(f, "Function"),
            ClassificationNodeType::Interface => write!(f, "Interface"),
            ClassificationNodeType::Enum => write!(f, "Enum"),
        }
    }
}

impl std::str::FromStr for ClassificationNodeType {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "class" => Ok(ClassificationNodeType::Class),
            "method" => Ok(ClassificationNodeType::Method),
            "module" => Ok(ClassificationNodeType::Module),
            "function" => Ok(ClassificationNodeType::Function),
            "interface" => Ok(ClassificationNodeType::Interface),
            "enum" => Ok(ClassificationNodeType::Enum),
            _ => Err(format!("Invalid classification node type: {}", s)),
        }
    }
}

// ============================================================================
// MODEL CONFIG
// ============================================================================

/// Model configuration for classification LLM calls
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ClassificationModelConfig {
    /// Model provider (e.g., "google", "openai")
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provider: Option<String>,
    /// Model name (e.g., "gemini-2.0-flash")
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    /// Temperature for generation (default: 0.0 for deterministic)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f32>,
    /// Max tokens for response
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_tokens: Option<i32>,
}

// ============================================================================
// DATABASE ROW MODELS
// ============================================================================

/// Database row for classification_templates table
#[derive(Debug, Clone, FromRow)]
pub struct ClassificationTemplateRow {
    pub id: String,
    pub project_id: String,
    pub node_type: String,
    pub template_name: String,
    /// Allowed classification values (e.g., ["Entity", "DTO", "Service"])
    pub classification_values: serde_json::Value,
    /// Pre-LLM detection rules (heuristics)
    pub detection_rules: Option<serde_json::Value>,
    /// Prompt template for LLM classification
    pub prompt_template: String,
    /// Model configuration overrides
    pub model_config: Option<serde_json::Value>,
    pub is_active: bool,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

// ============================================================================
// API RESPONSE MODELS
// ============================================================================

/// Classification template response (API format)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClassificationTemplateResponse {
    pub id: String,
    pub project_id: String,
    pub node_type: String,
    pub template_name: String,
    /// Allowed classification values (e.g., ["Entity", "DTO", "Service"])
    pub classification_values: Vec<String>,
    /// Pre-LLM detection rules (heuristics)
    pub detection_rules: Option<Vec<DetectionRule>>,
    /// Prompt template for LLM classification
    pub prompt_template: String,
    /// Model configuration overrides
    pub model_config: Option<ClassificationModelConfig>,
    pub is_active: bool,
    pub created_at: String,
    pub updated_at: String,
}

impl TryFrom<ClassificationTemplateRow> for ClassificationTemplateResponse {
    type Error = serde_json::Error;

    fn try_from(row: ClassificationTemplateRow) -> Result<Self, Self::Error> {
        let classification_values: Vec<String> = serde_json::from_value(row.classification_values)?;
        let detection_rules: Option<Vec<DetectionRule>> = row
            .detection_rules
            .as_ref()
            .map(|v| serde_json::from_value(v.clone()))
            .transpose()?;
        let model_config: Option<ClassificationModelConfig> = row
            .model_config
            .as_ref()
            .map(|v| serde_json::from_value(v.clone()))
            .transpose()?;

        Ok(ClassificationTemplateResponse {
            id: row.id,
            project_id: row.project_id,
            node_type: row.node_type,
            template_name: row.template_name,
            classification_values,
            detection_rules,
            prompt_template: row.prompt_template,
            model_config,
            is_active: row.is_active,
            created_at: row.created_at.to_rfc3339(),
            updated_at: row.updated_at.to_rfc3339(),
        })
    }
}

/// Simplified classification template info for listing
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClassificationTemplateInfo {
    pub id: String,
    pub node_type: String,
    pub template_name: String,
    /// Number of classification values
    pub classification_count: usize,
    /// Number of detection rules
    pub detection_rule_count: usize,
    pub is_active: bool,
    pub created_at: String,
}

impl TryFrom<ClassificationTemplateRow> for ClassificationTemplateInfo {
    type Error = serde_json::Error;

    fn try_from(row: ClassificationTemplateRow) -> Result<Self, Self::Error> {
        let classification_values: Vec<String> = serde_json::from_value(row.classification_values)?;
        let detection_rules: Option<Vec<DetectionRule>> = row
            .detection_rules
            .as_ref()
            .map(|v| serde_json::from_value(v.clone()))
            .transpose()?;

        Ok(ClassificationTemplateInfo {
            id: row.id,
            node_type: row.node_type,
            template_name: row.template_name,
            classification_count: classification_values.len(),
            detection_rule_count: detection_rules.map(|r| r.len()).unwrap_or(0),
            is_active: row.is_active,
            created_at: row.created_at.to_rfc3339(),
        })
    }
}

// ============================================================================
// API REQUEST MODELS
// ============================================================================

/// Request to create a classification template
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateClassificationTemplateRequest {
    /// Node type this template applies to
    pub node_type: ClassificationNodeType,
    /// Template name
    pub template_name: String,
    /// Allowed classification values (e.g., ["Entity", "DTO", "Service"])
    pub classification_values: Vec<String>,
    /// Pre-LLM detection rules (heuristics)
    pub detection_rules: Option<Vec<DetectionRule>>,
    /// Prompt template for LLM classification
    pub prompt_template: String,
    /// Model configuration overrides
    pub model_config: Option<ClassificationModelConfig>,
    /// Should this be the active template?
    #[serde(default = "default_true")]
    pub is_active: bool,
}

fn default_true() -> bool {
    true
}

/// Request to update a classification template
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateClassificationTemplateRequest {
    /// Template name
    pub template_name: Option<String>,
    /// Allowed classification values
    pub classification_values: Option<Vec<String>>,
    /// Pre-LLM detection rules
    pub detection_rules: Option<Vec<DetectionRule>>,
    /// Prompt template
    pub prompt_template: Option<String>,
    /// Model configuration
    pub model_config: Option<ClassificationModelConfig>,
    /// Set is_active status
    pub is_active: Option<bool>,
}

/// Query parameters for listing classification templates
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListClassificationTemplatesQuery {
    /// Filter by node type
    pub node_type: Option<ClassificationNodeType>,
    /// Filter by active status
    pub is_active: Option<bool>,
}

// ============================================================================
// CLASSIFICATION INPUT/OUTPUT
// ============================================================================

/// Input for classification request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClassificationInput {
    /// Node type being classified
    pub node_type: String,
    /// Fully qualified name of the node
    pub qualified_name: String,
    /// Simple name of the node
    pub name: String,
    /// File path containing the node
    pub file_path: String,
    /// Source code of the node
    pub source_code: String,
    /// Node metadata (annotations, modifiers, etc.)
    pub metadata: ClassificationMetadata,
}

/// Metadata for classification
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ClassificationMetadata {
    /// Markers on the node (e.g., ["@Entity", "@Table"] in Java, ["@dataclass"] in Python, ["#[derive]"] in Rust)
    #[serde(default)]
    pub markers: Vec<String>,
    /// Modifiers (e.g., ["public", "abstract"])
    #[serde(default)]
    pub modifiers: Vec<String>,
    /// Parent class/interface names
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extends: Option<String>,
    /// Implemented interfaces
    #[serde(default)]
    pub implements: Vec<String>,
    /// Package/module path
    #[serde(skip_serializing_if = "Option::is_none")]
    pub package: Option<String>,
    /// Method parameters count (for methods)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parameter_count: Option<usize>,
    /// Return type (for methods)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub return_type: Option<String>,
    /// Line count
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line_count: Option<usize>,
}

/// Request to test classification on a sample
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestClassificationRequest {
    /// Input to classify
    pub input: ClassificationInput,
    /// Optional template ID to use (if not provided, uses active template)
    pub template_id: Option<String>,
}

/// Response from test classification
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestClassificationResponse {
    /// Classification result
    pub result: ClassificationResult,
    /// Template used for classification
    pub template_id: String,
    pub template_name: String,
    /// Prompt that was sent to LLM (if LLM was used)
    pub rendered_prompt: Option<String>,
    /// Processing time in milliseconds
    pub processing_time_ms: u64,
}

// ============================================================================
// TEMPLATE RENDERING CONTEXT
// ============================================================================

/// Context for rendering a classification template (Handlebars variables)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClassificationTemplateContext {
    /// Node type being classified
    pub node_type: String,
    /// Fully qualified name
    pub qualified_name: String,
    /// Simple name
    pub name: String,
    /// File path
    pub file_path: String,
    /// Source code
    pub source_code: String,
    /// Markers as comma-separated string (e.g., "@Entity, @Table" in Java)
    pub markers: String,
    /// Markers as list
    pub marker_list: Vec<String>,
    /// Parent class
    pub extends: String,
    /// Implemented interfaces as comma-separated string
    pub implements: String,
    /// Implemented interfaces as list
    pub implements_list: Vec<String>,
    /// Package/module path
    pub package: String,
    /// Available classification values as comma-separated string
    pub classification_values: String,
    /// Available classification values as list
    pub classification_value_list: Vec<String>,
}

impl ClassificationTemplateContext {
    pub fn from_input(input: &ClassificationInput, classification_values: &[String]) -> Self {
        ClassificationTemplateContext {
            node_type: input.node_type.clone(),
            qualified_name: input.qualified_name.clone(),
            name: input.name.clone(),
            file_path: input.file_path.clone(),
            source_code: input.source_code.clone(),
            markers: input.metadata.markers.join(", "),
            marker_list: input.metadata.markers.clone(),
            extends: input.metadata.extends.clone().unwrap_or_default(),
            implements: input.metadata.implements.join(", "),
            implements_list: input.metadata.implements.clone(),
            package: input.metadata.package.clone().unwrap_or_default(),
            classification_values: classification_values.join(", "),
            classification_value_list: classification_values.to_vec(),
        }
    }
}

// ============================================================================
// TESTS
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_node_type_from_str() {
        assert_eq!(
            "Class".parse::<ClassificationNodeType>().unwrap(),
            ClassificationNodeType::Class
        );
        assert_eq!(
            "method".parse::<ClassificationNodeType>().unwrap(),
            ClassificationNodeType::Method
        );
        assert_eq!(
            "ENUM".parse::<ClassificationNodeType>().unwrap(),
            ClassificationNodeType::Enum
        );
    }

    #[test]
    fn test_node_type_display() {
        assert_eq!(format!("{}", ClassificationNodeType::Class), "Class");
        assert_eq!(format!("{}", ClassificationNodeType::Function), "Function");
    }

    #[test]
    fn test_classification_metadata_default() {
        let metadata = ClassificationMetadata::default();
        assert!(metadata.markers.is_empty());
        assert!(metadata.modifiers.is_empty());
        assert!(metadata.extends.is_none());
    }

    #[test]
    fn test_classification_template_context() {
        let input = ClassificationInput {
            node_type: "Class".to_string(),
            qualified_name: "com.example.UserEntity".to_string(),
            name: "UserEntity".to_string(),
            file_path: "src/main/java/com/example/UserEntity.java".to_string(),
            source_code: "@Entity\npublic class UserEntity {}".to_string(),
            metadata: ClassificationMetadata {
                markers: vec!["@Entity".to_string(), "@Table".to_string()],
                modifiers: vec!["public".to_string()],
                extends: None,
                implements: vec!["Serializable".to_string()],
                package: Some("com.example".to_string()),
                parameter_count: None,
                return_type: None,
                line_count: Some(50),
            },
        };

        let classification_values = vec![
            "Entity".to_string(),
            "DTO".to_string(),
            "Service".to_string(),
        ];

        let context = ClassificationTemplateContext::from_input(&input, &classification_values);

        assert_eq!(context.name, "UserEntity");
        assert_eq!(context.markers, "@Entity, @Table");
        assert_eq!(context.implements, "Serializable");
        assert_eq!(context.classification_values, "Entity, DTO, Service");
    }
}
