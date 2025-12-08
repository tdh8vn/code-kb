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
}
