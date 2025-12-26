//! Node Classification models for Two-Step Enrichment (P9-040)
//!
//! This module defines:
//! - Classification values for different node types (Class, Method, Function, etc.)
//! - Detection rules for pre-LLM classification (heuristics)
//! - Classification result structures
//!
//! NOTE: The ClassClassification and MethodClassification enums are DEPRECATED.
//! Classification values should now be loaded dynamically from each project's
//! Classification Templates stored in the `classification_templates` table.
//! These enums remain for backward compatibility and common default values.
//!
//! Use `ClassificationService::get_available_classifications()` to get
//! the dynamic classification values for a project.

use serde::{Deserialize, Serialize};
use std::fmt;

// ============================================================================
// CLASS CLASSIFICATION (DEPRECATED - Use dynamic classifications)
// ============================================================================

/// Classification values for Class/ClassType nodes
///
/// **DEPRECATED**: This enum contains common defaults only.
/// Use `ClassificationService::get_available_classifications()` to get
/// project-specific classification values from Classification Templates.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub enum ClassClassification {
    /// Persistent domain model mapped to database
    Entity,
    /// Data Transfer Object for API request/response
    #[serde(rename = "DTO")]
    Dto,
    /// Business logic service
    Service,
    /// API endpoint controller
    Controller,
    /// Data access layer
    Repository,
    /// UI component/screen
    View,
    /// Background job/task
    BatchJob,
    /// Custom exception class
    Exception,
    /// Configuration class
    Config,
    /// Helper/utility class
    Utility,
    /// Object factory
    Factory,
    /// Object mapper/converter
    Mapper,
    /// Validation logic
    Validator,
    /// External service client
    Client,
    /// Unclassified
    Unknown,
}

impl fmt::Display for ClassClassification {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ClassClassification::Entity => write!(f, "Entity"),
            ClassClassification::Dto => write!(f, "DTO"),
            ClassClassification::Service => write!(f, "Service"),
            ClassClassification::Controller => write!(f, "Controller"),
            ClassClassification::Repository => write!(f, "Repository"),
            ClassClassification::View => write!(f, "View"),
            ClassClassification::BatchJob => write!(f, "BatchJob"),
            ClassClassification::Exception => write!(f, "Exception"),
            ClassClassification::Config => write!(f, "Config"),
            ClassClassification::Utility => write!(f, "Utility"),
            ClassClassification::Factory => write!(f, "Factory"),
            ClassClassification::Mapper => write!(f, "Mapper"),
            ClassClassification::Validator => write!(f, "Validator"),
            ClassClassification::Client => write!(f, "Client"),
            ClassClassification::Unknown => write!(f, "Unknown"),
        }
    }
}

impl std::str::FromStr for ClassClassification {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "Entity" => Ok(ClassClassification::Entity),
            "DTO" => Ok(ClassClassification::Dto),
            "Service" => Ok(ClassClassification::Service),
            "Controller" => Ok(ClassClassification::Controller),
            "Repository" => Ok(ClassClassification::Repository),
            "View" => Ok(ClassClassification::View),
            "BatchJob" => Ok(ClassClassification::BatchJob),
            "Exception" => Ok(ClassClassification::Exception),
            "Config" => Ok(ClassClassification::Config),
            "Utility" => Ok(ClassClassification::Utility),
            "Factory" => Ok(ClassClassification::Factory),
            "Mapper" => Ok(ClassClassification::Mapper),
            "Validator" => Ok(ClassClassification::Validator),
            "Client" => Ok(ClassClassification::Client),
            "Unknown" => Ok(ClassClassification::Unknown),
            _ => Err(format!("Invalid class classification: {}", s)),
        }
    }
}

// ============================================================================
// METHOD CLASSIFICATION
// ============================================================================

/// Classification values for Method nodes
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub enum MethodClassification {
    /// REST/GraphQL endpoint handler
    #[serde(rename = "APIHandler")]
    ApiHandler,
    /// UI/System event handler
    EventHandler,
    /// Create/Read/Update/Delete operation
    #[serde(rename = "CRUD")]
    Crud,
    /// Validation method
    Validator,
    /// Core business logic
    BusinessLogic,
    /// Property getter
    Getter,
    /// Property setter
    Setter,
    /// Constructor/initializer
    Constructor,
    /// Factory method
    Factory,
    /// Callback/Hook method
    Callback,
    /// Lifecycle method (init, destroy)
    Lifecycle,
    /// Unclassified
    Unknown,
}

impl fmt::Display for MethodClassification {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MethodClassification::ApiHandler => write!(f, "APIHandler"),
            MethodClassification::EventHandler => write!(f, "EventHandler"),
            MethodClassification::Crud => write!(f, "CRUD"),
            MethodClassification::Validator => write!(f, "Validator"),
            MethodClassification::BusinessLogic => write!(f, "BusinessLogic"),
            MethodClassification::Getter => write!(f, "Getter"),
            MethodClassification::Setter => write!(f, "Setter"),
            MethodClassification::Constructor => write!(f, "Constructor"),
            MethodClassification::Factory => write!(f, "Factory"),
            MethodClassification::Callback => write!(f, "Callback"),
            MethodClassification::Lifecycle => write!(f, "Lifecycle"),
            MethodClassification::Unknown => write!(f, "Unknown"),
        }
    }
}

impl std::str::FromStr for MethodClassification {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "APIHandler" => Ok(MethodClassification::ApiHandler),
            "EventHandler" => Ok(MethodClassification::EventHandler),
            "CRUD" => Ok(MethodClassification::Crud),
            "Validator" => Ok(MethodClassification::Validator),
            "BusinessLogic" => Ok(MethodClassification::BusinessLogic),
            "Getter" => Ok(MethodClassification::Getter),
            "Setter" => Ok(MethodClassification::Setter),
            "Constructor" => Ok(MethodClassification::Constructor),
            "Factory" => Ok(MethodClassification::Factory),
            "Callback" => Ok(MethodClassification::Callback),
            "Lifecycle" => Ok(MethodClassification::Lifecycle),
            "Unknown" => Ok(MethodClassification::Unknown),
            _ => Err(format!("Invalid method classification: {}", s)),
        }
    }
}

// ============================================================================
// FUNCTION CLASSIFICATION
// ============================================================================

/// Classification values for Function nodes (standalone functions)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub enum FunctionClassification {
    /// Request/Event handler
    Handler,
    /// Data processor
    Processor,
    /// Validation function
    Validator,
    /// Data transformation
    Transformer,
    /// Batch processing step
    BatchStep,
    /// Helper function
    Utility,
    /// Factory function
    Factory,
    /// Unclassified
    Unknown,
}

impl fmt::Display for FunctionClassification {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FunctionClassification::Handler => write!(f, "Handler"),
            FunctionClassification::Processor => write!(f, "Processor"),
            FunctionClassification::Validator => write!(f, "Validator"),
            FunctionClassification::Transformer => write!(f, "Transformer"),
            FunctionClassification::BatchStep => write!(f, "BatchStep"),
            FunctionClassification::Utility => write!(f, "Utility"),
            FunctionClassification::Factory => write!(f, "Factory"),
            FunctionClassification::Unknown => write!(f, "Unknown"),
        }
    }
}

// ============================================================================
// ENUM CLASSIFICATION
// ============================================================================

/// Classification values for Enum nodes
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub enum EnumClassification {
    /// Status/State values
    StatusEnum,
    /// Type/Category values
    TypeEnum,
    /// Error code definitions
    ErrorCodeEnum,
    /// Configuration options
    ConfigEnum,
    /// Boolean flags
    FlagEnum,
    /// Unclassified
    Unknown,
}

impl fmt::Display for EnumClassification {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EnumClassification::StatusEnum => write!(f, "StatusEnum"),
            EnumClassification::TypeEnum => write!(f, "TypeEnum"),
            EnumClassification::ErrorCodeEnum => write!(f, "ErrorCodeEnum"),
            EnumClassification::ConfigEnum => write!(f, "ConfigEnum"),
            EnumClassification::FlagEnum => write!(f, "FlagEnum"),
            EnumClassification::Unknown => write!(f, "Unknown"),
        }
    }
}

// ============================================================================
// MODULE CLASSIFICATION
// ============================================================================

/// Classification values for Module/Package nodes
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub enum ModuleClassification {
    /// Business domain logic
    DomainModule,
    /// Infrastructure/Technical
    InfraModule,
    /// API/Interface layer
    #[serde(rename = "APIModule")]
    ApiModule,
    /// User interface
    #[serde(rename = "UIModule")]
    UiModule,
    /// Data access layer
    DataModule,
    /// Utilities/Helpers
    UtilModule,
    /// Configuration
    ConfigModule,
    /// Unclassified
    Unknown,
}

impl fmt::Display for ModuleClassification {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ModuleClassification::DomainModule => write!(f, "DomainModule"),
            ModuleClassification::InfraModule => write!(f, "InfraModule"),
            ModuleClassification::ApiModule => write!(f, "APIModule"),
            ModuleClassification::UiModule => write!(f, "UIModule"),
            ModuleClassification::DataModule => write!(f, "DataModule"),
            ModuleClassification::UtilModule => write!(f, "UtilModule"),
            ModuleClassification::ConfigModule => write!(f, "ConfigModule"),
            ModuleClassification::Unknown => write!(f, "Unknown"),
        }
    }
}

// ============================================================================
// DETECTION RULES (Pre-LLM Heuristics)
// ============================================================================

/// Detection conditions for pre-LLM classification
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DetectionConditions {
    /// Markers the entity must have (e.g., ["@Entity", "@Controller"] in Java, ["@dataclass"] in Python)
    /// Also accepts "annotations" as an alias for backward compatibility with existing detection rules
    #[serde(skip_serializing_if = "Option::is_none", alias = "annotations")]
    pub markers: Option<Vec<String>>,

    /// Name patterns to match (regex, e.g., [".*Service$", ".*Controller$"])
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name_patterns: Option<Vec<String>>,

    /// Classes the entity must extend
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extends_classes: Option<Vec<String>>,

    /// Interfaces the entity must implement
    #[serde(skip_serializing_if = "Option::is_none")]
    pub implements_interfaces: Option<Vec<String>>,

    /// File path patterns (glob, e.g., ["**/controllers/**", "**/services/**"])
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path_patterns: Option<Vec<String>>,

    /// For methods: exact parameter count
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parameter_count: Option<usize>,

    /// For methods: maximum line count (for detecting simple getters/setters)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_lines: Option<usize>,

    /// For methods: return type is not void
    #[serde(skip_serializing_if = "Option::is_none")]
    pub return_type_not_void: Option<bool>,
}

/// A single detection rule for classification
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DetectionRule {
    /// Classification value if this rule matches
    pub classification: String,

    /// Conditions that must be met
    pub conditions: DetectionConditions,

    /// Confidence score (0.0-1.0) if this rule matches
    #[serde(default = "default_confidence")]
    pub confidence: f32,
}

fn default_confidence() -> f32 {
    0.85
}

// ============================================================================
// CLASSIFICATION RESULT
// ============================================================================

/// Result of Step 1 classification
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClassificationResult {
    /// The classification values (e.g., ["Entity", "Auditable"] for a class that is both)
    /// Supports multiple classifications for entities that fit multiple categories
    pub node_classifications: Vec<String>,

    /// Confidence score (0.0-1.0)
    pub confidence: f32,

    /// How was this classification determined?
    pub detection_method: DetectionMethod,

    /// If detection_method is Rule, which rule matched?
    #[serde(skip_serializing_if = "Option::is_none")]
    pub matched_rule: Option<String>,

    /// Brief explanation (for LLM detection)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

impl ClassificationResult {
    /// Get the first/primary classification (for backward compatibility)
    pub fn primary_classification(&self) -> &str {
        self.node_classifications.first().map(|s| s.as_str()).unwrap_or("Unknown")
    }

    /// Check if this result contains a specific classification
    pub fn has_classification(&self, classification: &str) -> bool {
        self.node_classifications.iter().any(|c| c.eq_ignore_ascii_case(classification))
    }
}

/// How the classification was determined
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DetectionMethod {
    /// Matched a detection rule (pre-LLM heuristics)
    Rule,
    /// Classified by LLM
    #[serde(rename = "llm")]
    Llm,
    /// Default classification (no match)
    Default,
}

impl fmt::Display for DetectionMethod {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DetectionMethod::Rule => write!(f, "rule"),
            DetectionMethod::Llm => write!(f, "llm"),
            DetectionMethod::Default => write!(f, "default"),
        }
    }
}

// ============================================================================
// NODE METADATA FOR CLASSIFICATION
// ============================================================================

/// Metadata about a node used for classification
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct NodeMetadata {
    /// Node name (class name, method name, etc.)
    pub name: String,

    /// Qualified name (full path)
    pub qualified_name: String,

    /// File path
    pub file_path: String,

    /// Programming language
    pub language: String,

    /// Source code
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_code: Option<String>,

    /// Markers (e.g., Java annotations, Python decorators, Rust attributes)
    #[serde(default)]
    pub markers: Vec<String>,

    /// Parent class (for classes)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extends_class: Option<String>,

    /// Implemented interfaces (for classes)
    #[serde(default)]
    pub implements_interfaces: Vec<String>,

    /// Package/module name
    #[serde(skip_serializing_if = "Option::is_none")]
    pub package_name: Option<String>,

    /// For methods: containing class name
    #[serde(skip_serializing_if = "Option::is_none")]
    pub class_name: Option<String>,

    /// For methods: signature
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signature: Option<String>,

    /// For methods: line count
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line_count: Option<usize>,

    /// For methods: parameter count
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parameter_count: Option<usize>,

    /// For enums: enum values
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enum_values: Option<Vec<String>>,

    /// For modules: exports
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exports: Option<Vec<String>>,
}

// ============================================================================
// TESTS
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_class_classification_display() {
        assert_eq!(ClassClassification::Entity.to_string(), "Entity");
        assert_eq!(ClassClassification::Dto.to_string(), "DTO");
        assert_eq!(ClassClassification::Controller.to_string(), "Controller");
    }

    #[test]
    fn test_class_classification_from_str() {
        assert_eq!(
            "Entity".parse::<ClassClassification>().unwrap(),
            ClassClassification::Entity
        );
        assert_eq!(
            "DTO".parse::<ClassClassification>().unwrap(),
            ClassClassification::Dto
        );
    }

    #[test]
    fn test_method_classification_display() {
        assert_eq!(MethodClassification::ApiHandler.to_string(), "APIHandler");
        assert_eq!(MethodClassification::Crud.to_string(), "CRUD");
        assert_eq!(MethodClassification::Getter.to_string(), "Getter");
    }

    #[test]
    fn test_detection_rule_deserialize() {
        let json = r#"{
            "classification": "Entity",
            "conditions": {
                "markers": ["@Entity", "@Table"],
                "extends_classes": ["BaseEntity"]
            },
            "confidence": 0.95
        }"#;

        let rule: DetectionRule = serde_json::from_str(json).unwrap();
        assert_eq!(rule.classification, "Entity");
        assert_eq!(rule.confidence, 0.95);
        assert_eq!(
            rule.conditions.markers,
            Some(vec!["@Entity".to_string(), "@Table".to_string()])
        );
    }

    #[test]
    fn test_classification_result_serialize() {
        let result = ClassificationResult {
            node_classifications: vec!["Controller".to_string()],
            confidence: 0.95,
            detection_method: DetectionMethod::Rule,
            matched_rule: Some("annotation-controller".to_string()),
            reason: None,
        };

        let json = serde_json::to_string(&result).unwrap();
        assert!(json.contains("\"node_classifications\":[\"Controller\"]"));
        assert!(json.contains("\"detection_method\":\"rule\""));
    }

    #[test]
    fn test_detection_method_display() {
        assert_eq!(DetectionMethod::Rule.to_string(), "rule");
        assert_eq!(DetectionMethod::Llm.to_string(), "llm");
        assert_eq!(DetectionMethod::Default.to_string(), "default");
    }
}
