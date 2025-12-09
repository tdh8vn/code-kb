//! Enrichment data models (P5-006, P5-007, P5-008)
//!
//! Defines the input/output structures for code enrichment with feature assignment.

use serde::{Deserialize, Serialize};

// ============================================================================
// INPUT MODELS - Data sent to LLM for enrichment
// ============================================================================

/// Input data for class enrichment
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClassEnrichmentInput {
    /// System prompt (project context)
    pub system_prompt: String,
    /// Available features to choose from
    pub features: Vec<FeatureInfo>,
    /// Class name
    pub class_name: String,
    /// Qualified name
    pub qualified_name: String,
    /// File path
    pub file_path: String,
    /// Programming language
    pub language: String,
    /// Source code
    pub source_code: String,
    /// Parent class (if any)
    pub parent_class: Option<String>,
    /// Implemented interfaces
    pub interfaces: Vec<String>,
    /// Import statements
    pub imports: Vec<String>,
}

/// Input data for method enrichment
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MethodEnrichmentInput {
    /// System prompt (project context)
    pub system_prompt: String,
    /// Available features
    pub features: Vec<FeatureInfo>,
    /// Method name
    pub method_name: String,
    /// Containing class name
    pub class_name: String,
    /// Qualified name
    pub qualified_name: String,
    /// File path
    pub file_path: String,
    /// Programming language
    pub language: String,
    /// Source code
    pub source_code: String,
    /// Method signature
    pub signature: Option<String>,
    /// Parameters (JSON)
    pub parameters: Vec<ParameterInfo>,
    /// Return type
    pub return_type: Option<String>,
    /// Methods this calls
    pub callees: Vec<String>,
    /// Methods that call this
    pub callers: Vec<String>,
}

/// Input data for module enrichment
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModuleEnrichmentInput {
    /// System prompt (project context)
    pub system_prompt: String,
    /// Available features
    pub features: Vec<FeatureInfo>,
    /// Module name
    pub module_name: String,
    /// Qualified name
    pub qualified_name: String,
    /// File path
    pub file_path: String,
    /// Programming language
    pub language: String,
    /// Exports list
    pub exports: Vec<String>,
    /// Classes defined in this module
    pub classes: Vec<String>,
    /// Functions defined
    pub functions: Vec<String>,
}

/// Feature info for LLM prompt
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeatureInfo {
    /// Feature code (e.g., "USER_AUTH")
    pub code: String,
    /// Display name
    pub name: String,
    /// Description
    pub description: String,
    /// Keywords
    pub keywords: Vec<String>,
}

/// Parameter info for methods
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParameterInfo {
    pub name: String,
    pub param_type: Option<String>,
    pub default_value: Option<String>,
}

// ============================================================================
// OUTPUT MODELS - Data returned by LLM
// ============================================================================

/// Class enrichment output from LLM
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClassEnrichmentOutput {
    // Feature assignment (REQUIRED)
    /// Feature code from the defined list
    pub feature_code: Option<String>,
    /// Confidence score (0.0 - 1.0)
    #[serde(default = "default_confidence")]
    pub feature_confidence: f32,
    /// Reasoning for feature assignment
    pub feature_reasoning: Option<String>,

    // Business context
    /// Business purpose (1-2 sentences)
    pub business_purpose: String,
    /// Short summary for search
    pub summary: String,

    // Architecture
    /// Architectural layer
    pub layer: String,
    /// Primary role
    pub architectural_role: String,
    /// Design patterns used
    #[serde(default)]
    pub design_patterns: Vec<String>,

    // Quality metrics
    /// Complexity level
    pub complexity_level: String,
    /// Code smells detected
    #[serde(default)]
    pub code_smells: Vec<String>,
    /// Security concerns
    #[serde(default)]
    pub security_concerns: Vec<String>,

    // Additional metadata
    /// Cohesion level (High, Medium, Low)
    pub cohesion_level: Option<String>,
    /// Suggested refactorings
    #[serde(default)]
    pub refactoring_suggestions: Vec<String>,
    /// Test coverage recommendations
    #[serde(default)]
    pub test_recommendations: Vec<String>,
}

/// Method enrichment output from LLM
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MethodEnrichmentOutput {
    // Feature assignment (REQUIRED)
    /// Feature code
    pub feature_code: Option<String>,
    /// Confidence score
    #[serde(default = "default_confidence")]
    pub feature_confidence: f32,
    /// Reasoning
    pub feature_reasoning: Option<String>,

    // Business context
    /// Business purpose
    pub business_purpose: String,
    /// Short summary
    pub summary: String,

    // Logic analysis
    /// Step-by-step logic description
    #[serde(default)]
    pub logic_steps: Vec<String>,
    /// Input validation approach
    pub input_validation: Option<String>,
    /// Possible error scenarios
    #[serde(default)]
    pub error_scenarios: Vec<String>,

    // Complexity
    /// Time complexity (Big O)
    pub time_complexity: Option<String>,
    /// Space complexity (Big O)
    pub space_complexity: Option<String>,
    /// Cyclomatic complexity estimate
    pub cyclomatic_complexity: Option<i32>,

    // Testing
    /// Suggested test scenarios
    #[serde(default)]
    pub test_scenarios: Vec<String>,
    /// Edge cases to test
    #[serde(default)]
    pub edge_cases: Vec<String>,

    // Security
    /// Security concerns
    #[serde(default)]
    pub security_concerns: Vec<String>,
}

/// Module enrichment output from LLM
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModuleEnrichmentOutput {
    // Feature assignment (can have multiple)
    /// Feature codes (module can span multiple features)
    #[serde(default)]
    pub feature_codes: Vec<String>,
    /// Confidence scores per feature
    #[serde(default)]
    pub feature_confidences: Vec<f32>,

    // Business context
    /// Business capabilities provided
    #[serde(default)]
    pub business_capabilities: Vec<String>,
    /// Short summary
    pub summary: String,

    // Architecture
    /// Module role in the system
    pub module_role: String,
    /// Cohesion level
    pub cohesion_level: String,
    /// Coupling level
    pub coupling_level: String,

    // Dependencies
    /// Key dependencies
    #[serde(default)]
    pub key_dependencies: Vec<String>,
    /// Suggested improvements
    #[serde(default)]
    pub improvement_suggestions: Vec<String>,
}

fn default_confidence() -> f32 {
    0.85
}

// ============================================================================
// TWO-PHASE ENRICHMENT MODELS (P5-023)
// ============================================================================

/// Output from Phase 1: Feature Discovery
///
/// This is the result of LLM tool-calling to discover the appropriate feature
/// for an entity. Used as input to Phase 2 enrichment.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeatureDiscoveryOutput {
    /// Discovered feature code (from tool-calling)
    pub feature_code: Option<String>,
    /// Confidence score (0.0 - 1.0)
    #[serde(default = "default_confidence")]
    pub feature_confidence: f32,
    /// Reasoning for the feature assignment
    pub feature_reasoning: Option<String>,
}

/// Input for Phase 2 enrichment with pre-discovered feature
///
/// This allows the enrichment prompt to include the discovered feature
/// while keeping full flexibility for custom enrichment prompts.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClassEnrichmentInputWithFeature {
    /// Custom system prompt (project context) - user-defined, no restrictions
    pub system_prompt: String,
    /// Pre-discovered feature from Phase 1 (optional)
    pub discovered_feature: Option<FeatureDiscoveryOutput>,
    /// Class name
    pub class_name: String,
    /// Qualified name
    pub qualified_name: String,
    /// File path
    pub file_path: String,
    /// Programming language
    pub language: String,
    /// Source code
    pub source_code: String,
    /// Parent class (if any)
    pub parent_class: Option<String>,
    /// Implemented interfaces
    pub interfaces: Vec<String>,
    /// Import statements
    pub imports: Vec<String>,
}

/// Input for Phase 2 method enrichment with pre-discovered feature
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MethodEnrichmentInputWithFeature {
    /// Custom system prompt (user-defined)
    pub system_prompt: String,
    /// Pre-discovered feature from Phase 1
    pub discovered_feature: Option<FeatureDiscoveryOutput>,
    /// Method name
    pub method_name: String,
    /// Containing class name
    pub class_name: String,
    /// Qualified name
    pub qualified_name: String,
    /// File path
    pub file_path: String,
    /// Programming language
    pub language: String,
    /// Source code
    pub source_code: String,
    /// Method signature
    pub signature: Option<String>,
    /// Parameters
    pub parameters: Vec<ParameterInfo>,
    /// Return type
    pub return_type: Option<String>,
    /// Methods this calls
    pub callees: Vec<String>,
    /// Methods that call this
    pub callers: Vec<String>,
}

/// Enrichment output without feature fields (Phase 2 output)
///
/// Feature assignment is done in Phase 1, so Phase 2 enrichment output
/// does not include feature_code, feature_confidence, feature_reasoning.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClassEnrichmentOutputNoFeature {
    // Business context
    /// Business purpose (1-2 sentences)
    pub business_purpose: String,
    /// Short summary for search
    pub summary: String,

    // Architecture
    /// Architectural layer
    pub layer: String,
    /// Primary role
    pub architectural_role: String,
    /// Design patterns used
    #[serde(default)]
    pub design_patterns: Vec<String>,

    // Quality metrics
    /// Complexity level
    pub complexity_level: String,
    /// Code smells detected
    #[serde(default)]
    pub code_smells: Vec<String>,
    /// Security concerns
    #[serde(default)]
    pub security_concerns: Vec<String>,

    // Additional metadata
    /// Cohesion level (High, Medium, Low)
    pub cohesion_level: Option<String>,
    /// Suggested refactorings
    #[serde(default)]
    pub refactoring_suggestions: Vec<String>,
    /// Test coverage recommendations
    #[serde(default)]
    pub test_recommendations: Vec<String>,
}

impl ClassEnrichmentOutputNoFeature {
    /// Combine with feature discovery output to create full ClassEnrichmentOutput
    pub fn with_feature(self, feature: Option<FeatureDiscoveryOutput>) -> ClassEnrichmentOutput {
        let (feature_code, feature_confidence, feature_reasoning) = match feature {
            Some(f) => (f.feature_code, f.feature_confidence, f.feature_reasoning),
            None => (None, 0.85, None),
        };

        ClassEnrichmentOutput {
            feature_code,
            feature_confidence,
            feature_reasoning,
            business_purpose: self.business_purpose,
            summary: self.summary,
            layer: self.layer,
            architectural_role: self.architectural_role,
            design_patterns: self.design_patterns,
            complexity_level: self.complexity_level,
            code_smells: self.code_smells,
            security_concerns: self.security_concerns,
            cohesion_level: self.cohesion_level,
            refactoring_suggestions: self.refactoring_suggestions,
            test_recommendations: self.test_recommendations,
        }
    }
}

/// Method enrichment output without feature fields (Phase 2)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MethodEnrichmentOutputNoFeature {
    // Business context
    /// Business purpose
    pub business_purpose: String,
    /// Short summary
    pub summary: String,

    // Logic analysis
    /// Step-by-step logic description
    #[serde(default)]
    pub logic_steps: Vec<String>,
    /// Input validation approach
    pub input_validation: Option<String>,
    /// Possible error scenarios
    #[serde(default)]
    pub error_scenarios: Vec<String>,

    // Complexity
    /// Time complexity (Big O)
    pub time_complexity: Option<String>,
    /// Space complexity (Big O)
    pub space_complexity: Option<String>,
    /// Cyclomatic complexity estimate
    pub cyclomatic_complexity: Option<i32>,

    // Testing
    /// Suggested test scenarios
    #[serde(default)]
    pub test_scenarios: Vec<String>,
    /// Edge cases to test
    #[serde(default)]
    pub edge_cases: Vec<String>,

    // Security
    /// Security concerns
    #[serde(default)]
    pub security_concerns: Vec<String>,
}

impl MethodEnrichmentOutputNoFeature {
    /// Combine with feature discovery output to create full MethodEnrichmentOutput
    pub fn with_feature(self, feature: Option<FeatureDiscoveryOutput>) -> MethodEnrichmentOutput {
        let (feature_code, feature_confidence, feature_reasoning) = match feature {
            Some(f) => (f.feature_code, f.feature_confidence, f.feature_reasoning),
            None => (None, 0.85, None),
        };

        MethodEnrichmentOutput {
            feature_code,
            feature_confidence,
            feature_reasoning,
            business_purpose: self.business_purpose,
            summary: self.summary,
            logic_steps: self.logic_steps,
            input_validation: self.input_validation,
            error_scenarios: self.error_scenarios,
            time_complexity: self.time_complexity,
            space_complexity: self.space_complexity,
            cyclomatic_complexity: self.cyclomatic_complexity,
            test_scenarios: self.test_scenarios,
            edge_cases: self.edge_cases,
            security_concerns: self.security_concerns,
        }
    }
}

// ============================================================================
// ENRICHMENT RESULT - Wrapper with metadata
// ============================================================================

/// Result of enrichment process with metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnrichmentResult<T> {
    /// The enrichment data
    pub data: T,
    /// Entity qualified name
    pub qualified_name: String,
    /// Entity type (Class, Method, Module)
    pub entity_type: String,
    /// Token usage
    pub tokens_used: Option<u32>,
    /// Processing time in ms
    pub processing_time_ms: u64,
    /// Cache status
    pub cache_hit: bool,
}

/// Batch enrichment request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatchEnrichmentRequest {
    /// Project ID
    pub project_id: String,
    /// Entity qualified names to enrich
    pub qualified_names: Vec<String>,
    /// Entity type filter
    pub entity_type: Option<String>,
    /// Force re-enrichment (ignore cache)
    pub force_refresh: bool,
}

/// Batch enrichment response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatchEnrichmentResponse {
    /// Successfully enriched count
    pub success_count: i32,
    /// Failed count
    pub failed_count: i32,
    /// Total tokens used
    pub total_tokens: u32,
    /// Total cost estimate (USD)
    pub estimated_cost: f32,
    /// Failed entities with error messages
    pub failures: Vec<EnrichmentFailure>,
}

/// Enrichment failure info
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnrichmentFailure {
    pub qualified_name: String,
    pub error: String,
}

// ============================================================================
// BATCH ENRICHMENT MODELS (P5-010)
// ============================================================================

/// Batch class enrichment input (multiple classes in one request)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatchClassEnrichmentInput {
    /// System prompt (shared context)
    pub system_prompt: String,
    /// Available features
    pub features: Vec<FeatureInfo>,
    /// Classes to enrich (max 5)
    pub classes: Vec<BatchClassItem>,
}

/// Single class in a batch
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatchClassItem {
    /// Unique index for matching response
    pub index: usize,
    /// Class name
    pub class_name: String,
    /// Qualified name
    pub qualified_name: String,
    /// File path
    pub file_path: String,
    /// Programming language
    pub language: String,
    /// Source code
    pub source_code: String,
}

/// Batch method enrichment input
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatchMethodEnrichmentInput {
    /// System prompt (shared context)
    pub system_prompt: String,
    /// Available features
    pub features: Vec<FeatureInfo>,
    /// Methods to enrich (max 5)
    pub methods: Vec<BatchMethodItem>,
}

/// Single method in a batch
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatchMethodItem {
    /// Unique index for matching response
    pub index: usize,
    /// Method name
    pub method_name: String,
    /// Class name
    pub class_name: String,
    /// Qualified name
    pub qualified_name: String,
    /// File path
    pub file_path: String,
    /// Programming language
    pub language: String,
    /// Source code
    pub source_code: String,
}

/// Batch enrichment output from LLM (array of results)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatchClassEnrichmentOutput {
    /// Results indexed by class position
    pub results: Vec<BatchClassEnrichmentItem>,
}

/// Single class enrichment result in a batch
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatchClassEnrichmentItem {
    /// Index matching input class
    pub index: usize,
    /// Enrichment data
    #[serde(flatten)]
    pub enrichment: ClassEnrichmentOutput,
}

/// Batch method enrichment output
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatchMethodEnrichmentOutput {
    /// Results indexed by method position
    pub results: Vec<BatchMethodEnrichmentItem>,
}

/// Single method enrichment result in a batch
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatchMethodEnrichmentItem {
    /// Index matching input method
    pub index: usize,
    /// Enrichment data
    #[serde(flatten)]
    pub enrichment: MethodEnrichmentOutput,
}

/// Batch enrichment result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatchEnrichmentResult<T> {
    /// Individual results
    pub results: Vec<EnrichmentResult<T>>,
    /// Total tokens used for the batch
    pub total_tokens: u32,
    /// Total processing time ms
    pub total_processing_time_ms: u64,
    /// How many were cache hits
    pub cache_hits: usize,
    /// How many were LLM calls
    pub llm_calls: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_class_enrichment_output_deserialize() {
        let json = r#"{
            "feature_code": "USER_AUTH",
            "feature_confidence": 0.92,
            "feature_reasoning": "Handles user login",
            "business_purpose": "Manages user authentication flow",
            "summary": "Login service for users",
            "layer": "Service",
            "architectural_role": "Service",
            "complexity_level": "Medium"
        }"#;

        let result: ClassEnrichmentOutput = serde_json::from_str(json).unwrap();
        assert_eq!(result.feature_code, Some("USER_AUTH".to_string()));
        assert_eq!(result.feature_confidence, 0.92);
        assert_eq!(result.layer, "Service");
    }

    #[test]
    fn test_default_confidence() {
        let json = r#"{
            "business_purpose": "Test",
            "summary": "Test",
            "layer": "Service",
            "architectural_role": "Service",
            "complexity_level": "Low"
        }"#;

        let result: ClassEnrichmentOutput = serde_json::from_str(json).unwrap();
        assert_eq!(result.feature_confidence, 0.85); // default
    }

    #[test]
    fn test_feature_discovery_output_deserialize() {
        let json = r#"{
            "feature_code": "PAYMENT",
            "feature_confidence": 0.95,
            "feature_reasoning": "Handles payment processing based on method names and Stripe imports"
        }"#;

        let result: FeatureDiscoveryOutput = serde_json::from_str(json).unwrap();
        assert_eq!(result.feature_code, Some("PAYMENT".to_string()));
        assert_eq!(result.feature_confidence, 0.95);
        assert!(result.feature_reasoning.unwrap().contains("Stripe"));
    }

    #[test]
    fn test_feature_discovery_output_null_feature() {
        let json = r#"{
            "feature_code": null,
            "feature_confidence": 0.3,
            "feature_reasoning": "Could not determine a clear feature match"
        }"#;

        let result: FeatureDiscoveryOutput = serde_json::from_str(json).unwrap();
        assert_eq!(result.feature_code, None);
        assert_eq!(result.feature_confidence, 0.3);
    }

    #[test]
    fn test_class_enrichment_no_feature_with_feature() {
        let enrichment_no_feature = ClassEnrichmentOutputNoFeature {
            business_purpose: "Handles user authentication".to_string(),
            summary: "Auth service".to_string(),
            layer: "Service".to_string(),
            architectural_role: "Service".to_string(),
            design_patterns: vec!["Singleton".to_string()],
            complexity_level: "Medium".to_string(),
            code_smells: vec![],
            security_concerns: vec![],
            cohesion_level: Some("High".to_string()),
            refactoring_suggestions: vec![],
            test_recommendations: vec![],
        };

        let feature_discovery = FeatureDiscoveryOutput {
            feature_code: Some("USER_AUTH".to_string()),
            feature_confidence: 0.92,
            feature_reasoning: Some("Clear authentication patterns".to_string()),
        };

        let combined = enrichment_no_feature.with_feature(Some(feature_discovery));

        assert_eq!(combined.feature_code, Some("USER_AUTH".to_string()));
        assert_eq!(combined.feature_confidence, 0.92);
        assert_eq!(combined.business_purpose, "Handles user authentication");
        assert_eq!(combined.layer, "Service");
    }

    #[test]
    fn test_class_enrichment_no_feature_without_feature() {
        let enrichment_no_feature = ClassEnrichmentOutputNoFeature {
            business_purpose: "Utility functions".to_string(),
            summary: "Utils".to_string(),
            layer: "CrossCutting".to_string(),
            architectural_role: "Utility".to_string(),
            design_patterns: vec![],
            complexity_level: "Low".to_string(),
            code_smells: vec![],
            security_concerns: vec![],
            cohesion_level: None,
            refactoring_suggestions: vec![],
            test_recommendations: vec![],
        };

        let combined = enrichment_no_feature.with_feature(None);

        assert_eq!(combined.feature_code, None);
        assert_eq!(combined.feature_confidence, 0.85); // default
        assert_eq!(combined.feature_reasoning, None);
        assert_eq!(combined.business_purpose, "Utility functions");
    }

    #[test]
    fn test_method_enrichment_no_feature_deserialize() {
        let json = r#"{
            "business_purpose": "Process payment",
            "summary": "Processes a payment transaction",
            "logic_steps": ["Validate input", "Call Stripe API", "Return result"],
            "time_complexity": "O(1)",
            "test_scenarios": ["Test success case", "Test failure case"]
        }"#;

        let result: MethodEnrichmentOutputNoFeature = serde_json::from_str(json).unwrap();
        assert_eq!(result.business_purpose, "Process payment");
        assert_eq!(result.logic_steps.len(), 3);
        assert_eq!(result.time_complexity, Some("O(1)".to_string()));
    }
}
