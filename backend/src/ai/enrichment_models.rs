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

// ============================================================================
// STRUCTURED SUMMARY MODELS (V2 Templates - Phase 3)
// ============================================================================

/// Structured summary for Function/Method (v2 template output)
///
/// Designed for semantic search with detailed pseudo-code.
/// Each section maps to a SummaryChunk node in the graph.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct FunctionStructuredSummary {
    /// Business purpose and what this function does (200-400 words)
    pub overview: String,
    /// Detailed pseudo-code steps (500-1500 words)
    pub logic_steps: String,
    /// Input parameters and return value description
    pub io_description: String,
    /// Error cases, exceptions, edge cases
    pub error_handling: String,
    /// External dependencies, side effects, state modifications
    pub dependencies: String,
    /// Example usage code snippet (optional)
    #[serde(default)]
    pub usage_example: Option<String>,
}

/// Structured summary for Class (v2 template output)
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ClassStructuredSummary {
    /// Class purpose, responsibilities, and role (200-400 words)
    pub overview: String,
    /// Important public methods and their purposes
    pub key_methods: String,
    /// Relationships with other classes (inheritance, composition, dependencies)
    pub relationships: String,
    /// Key fields/properties and state management
    pub state_management: String,
    /// Design patterns used and architectural role (optional)
    #[serde(default)]
    pub design_patterns: Option<String>,
}

/// Structured summary for Module (v2 template output)
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ModuleStructuredSummary {
    /// Module purpose in the system (150-300 words)
    pub overview: String,
    /// Main classes, functions, and sub-modules
    pub key_components: String,
    /// External packages and libraries used
    pub external_dependencies: String,
    /// Role in the architecture
    pub module_role: String,
}

/// Structured summary for DynamicNode (v2 template output)
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DynamicNodeStructuredSummary {
    /// What this node represents and its purpose
    pub overview: String,
    /// Specific details about this node
    pub details: String,
    /// How and where this is used in the system
    pub usage_context: String,
}

/// Complexity indicators for functions/methods
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ComplexityIndicators {
    /// Big-O time complexity (e.g., "O(n)", "O(n log n)")
    pub time_complexity: Option<String>,
    /// Big-O space complexity
    pub space_complexity: Option<String>,
    /// Cognitive complexity level
    pub cognitive_complexity: Option<String>,
}

/// Function/Method enrichment output (v2 template)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FunctionEnrichmentOutputV2 {
    /// Structured summary with sections for chunking
    pub summary: FunctionStructuredSummary,
    /// Keywords for search (15-30 keywords, multi-language)
    #[serde(default)]
    pub keywords: Vec<String>,
    /// Primary business domain classification
    pub business_domain: String,
    /// Complexity analysis (optional)
    #[serde(default)]
    pub complexity_indicators: Option<ComplexityIndicators>,
}

/// Class enrichment output (v2 template)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClassEnrichmentOutputV2 {
    /// Structured summary with sections for chunking
    pub summary: ClassStructuredSummary,
    /// Keywords for search (15-30 keywords)
    #[serde(default)]
    pub keywords: Vec<String>,
    /// Primary business domain
    pub business_domain: String,
    /// Architectural layer
    pub architectural_layer: String,
    /// Class stereotype/type
    pub class_stereotype: String,
}

/// Module enrichment output (v2 template)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModuleEnrichmentOutputV2 {
    /// Structured summary with sections for chunking
    pub summary: ModuleStructuredSummary,
    /// Keywords for search (10-20 keywords)
    #[serde(default)]
    pub keywords: Vec<String>,
    /// Primary business domain
    pub business_domain: String,
    /// Module type classification
    pub module_type: String,
    /// Cohesion level (optional)
    #[serde(default)]
    pub cohesion_level: Option<String>,
}

/// DynamicNode enrichment output (v2 template)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DynamicNodeEnrichmentOutputV2 {
    /// Structured summary
    pub summary: DynamicNodeStructuredSummary,
    /// Keywords for search
    #[serde(default)]
    pub keywords: Vec<String>,
    /// Node category
    pub node_category: String,
}

/// Summary section type for creating SummaryChunk nodes
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SummarySectionType {
    /// Standalone summary field (full summary text)
    Summary,
    Overview,
    LogicSteps,
    IoDescription,
    ErrorHandling,
    Dependencies,
    UsageExample,
    KeyMethods,
    Relationships,
    StateManagement,
    DesignPatterns,
    KeyComponents,
    ExternalDependencies,
    ModuleRole,
    Details,
    UsageContext,
    // Custom enrichment template fields
    BusinessPurpose,
    InputValidation,
    ErrorScenarios,
    TestScenarios,
    EdgeCases,
    SecurityConcerns,
    TimeComplexity,
    SpaceComplexity,
}

impl SummarySectionType {
    /// Convert to string for storage
    pub fn as_str(&self) -> &'static str {
        match self {
            SummarySectionType::Summary => "summary",
            SummarySectionType::Overview => "overview",
            SummarySectionType::LogicSteps => "logic_steps",
            SummarySectionType::IoDescription => "io_description",
            SummarySectionType::ErrorHandling => "error_handling",
            SummarySectionType::Dependencies => "dependencies",
            SummarySectionType::UsageExample => "usage_example",
            SummarySectionType::KeyMethods => "key_methods",
            SummarySectionType::Relationships => "relationships",
            SummarySectionType::StateManagement => "state_management",
            SummarySectionType::DesignPatterns => "design_patterns",
            SummarySectionType::KeyComponents => "key_components",
            SummarySectionType::ExternalDependencies => "external_dependencies",
            SummarySectionType::ModuleRole => "module_role",
            SummarySectionType::Details => "details",
            SummarySectionType::UsageContext => "usage_context",
            // Custom enrichment template fields
            SummarySectionType::BusinessPurpose => "business_purpose",
            SummarySectionType::InputValidation => "input_validation",
            SummarySectionType::ErrorScenarios => "error_scenarios",
            SummarySectionType::TestScenarios => "test_scenarios",
            SummarySectionType::EdgeCases => "edge_cases",
            SummarySectionType::SecurityConcerns => "security_concerns",
            SummarySectionType::TimeComplexity => "time_complexity",
            SummarySectionType::SpaceComplexity => "space_complexity",
        }
    }

    /// Create from string (for JSON parsing)
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "summary" => Some(SummarySectionType::Summary),
            "overview" => Some(SummarySectionType::Overview),
            "logic_steps" => Some(SummarySectionType::LogicSteps),
            "io_description" => Some(SummarySectionType::IoDescription),
            "error_handling" => Some(SummarySectionType::ErrorHandling),
            "dependencies" => Some(SummarySectionType::Dependencies),
            "usage_example" => Some(SummarySectionType::UsageExample),
            "key_methods" => Some(SummarySectionType::KeyMethods),
            "relationships" => Some(SummarySectionType::Relationships),
            "state_management" => Some(SummarySectionType::StateManagement),
            "design_patterns" => Some(SummarySectionType::DesignPatterns),
            "key_components" => Some(SummarySectionType::KeyComponents),
            "external_dependencies" => Some(SummarySectionType::ExternalDependencies),
            "module_role" => Some(SummarySectionType::ModuleRole),
            "details" => Some(SummarySectionType::Details),
            "usage_context" => Some(SummarySectionType::UsageContext),
            // Custom enrichment template fields
            "business_purpose" => Some(SummarySectionType::BusinessPurpose),
            "input_validation" => Some(SummarySectionType::InputValidation),
            "error_scenarios" => Some(SummarySectionType::ErrorScenarios),
            "test_scenarios" => Some(SummarySectionType::TestScenarios),
            "edge_cases" => Some(SummarySectionType::EdgeCases),
            "security_concerns" => Some(SummarySectionType::SecurityConcerns),
            "time_complexity" => Some(SummarySectionType::TimeComplexity),
            "space_complexity" => Some(SummarySectionType::SpaceComplexity),
            _ => None,
        }
    }
}

/// A section of summary for creating SummaryChunk node
#[derive(Debug, Clone)]
pub struct SummarySection {
    /// Section type
    pub section_type: SummarySectionType,
    /// Content text
    pub content: String,
    /// Chunk index within parent
    pub chunk_index: i32,
}

/// Fields that should be extracted for embedding from enrichment JSON
///
/// This list includes both V2 template fields and custom enrichment template fields
/// to ensure comprehensive chunk extraction for semantic search.
pub const EMBEDDABLE_FIELDS: &[&str] = &[
    // Core summary fields
    "summary",
    "overview",
    "logic_steps",
    "io_description",
    "error_handling",
    "dependencies",
    "usage_example",
    // Class-specific fields
    "key_methods",
    "relationships",
    "state_management",
    "design_patterns",
    // Module-specific fields
    "key_components",
    "external_dependencies",
    "module_role",
    // Dynamic node fields
    "details",
    "usage_context",
    // Custom enrichment template fields (MethodEnrichmentOutput, etc.)
    "business_purpose",
    "input_validation",
    "error_scenarios",
    "test_scenarios",
    "edge_cases",
    "security_concerns",
    "time_complexity",
    "space_complexity",
];

/// Extract summary sections from JSON enrichment data
///
/// This function extracts fields that should be embedded from the enrichment JSON.
/// It handles two cases:
/// 1. `summary` is an object with sub-fields (overview, logic_steps, etc.)
/// 2. Individual fields exist at the root level
///
/// Returns a list of SummarySection objects, each representing a field to be chunked and embedded.
pub fn extract_summary_sections_from_json(enrichment_data: &serde_json::Value) -> Vec<SummarySection> {
    use serde_json::Value;

    let mut sections = Vec::new();
    let mut chunk_index = 0;

    if let Value::Object(map) = enrichment_data {
        // Check if summary is an object with nested fields
        if let Some(Value::Object(summary_obj)) = map.get("summary") {
            // Extract fields from nested summary object
            for (field_name, value) in summary_obj {
                if let Some(section_type) = SummarySectionType::from_str(field_name) {
                    if let Some(content) = extract_string_content(value) {
                        if !content.is_empty() {
                            sections.push(SummarySection {
                                section_type,
                                content,
                                chunk_index,
                            });
                            chunk_index += 1;
                        }
                    }
                }
            }
        } else if let Some(Value::String(summary_str)) = map.get("summary") {
            // summary is a plain string
            if !summary_str.is_empty() {
                sections.push(SummarySection {
                    section_type: SummarySectionType::Summary,
                    content: summary_str.clone(),
                    chunk_index,
                });
                chunk_index += 1;
            }
        }

        // Also check for standalone fields at root level (except "summary" which was handled above)
        for field_name in EMBEDDABLE_FIELDS.iter().skip(1) { // Skip "summary"
            if let Some(value) = map.get(*field_name) {
                if let Some(section_type) = SummarySectionType::from_str(field_name) {
                    if let Some(content) = extract_string_content(value) {
                        if !content.is_empty() {
                            // Check if this section already exists (from nested summary)
                            let already_exists = sections.iter().any(|s| s.section_type == section_type);
                            if !already_exists {
                                sections.push(SummarySection {
                                    section_type,
                                    content,
                                    chunk_index,
                                });
                                chunk_index += 1;
                            }
                        }
                    }
                }
            }
        }
    }

    sections
}

/// Extract string content from a JSON value
/// Handles String, Array of strings (joins with newlines), and nested objects
fn extract_string_content(value: &serde_json::Value) -> Option<String> {
    use serde_json::Value;

    match value {
        Value::String(s) => Some(s.clone()),
        Value::Array(arr) => {
            // Join array elements with newlines
            let parts: Vec<String> = arr
                .iter()
                .filter_map(|v| {
                    match v {
                        Value::String(s) => Some(s.clone()),
                        Value::Object(obj) => {
                            // For objects like {"step_number": 1, "description": "...", "pseudo_code": "..."}
                            // Concatenate relevant string fields
                            let mut parts = Vec::new();
                            if let Some(Value::String(desc)) = obj.get("description") {
                                parts.push(desc.clone());
                            }
                            if let Some(Value::String(code)) = obj.get("pseudo_code") {
                                parts.push(code.clone());
                            }
                            if let Some(Value::String(step)) = obj.get("step") {
                                parts.push(step.clone());
                            }
                            if parts.is_empty() {
                                // Fallback: serialize the object
                                Some(serde_json::to_string(obj).unwrap_or_default())
                            } else {
                                Some(parts.join("\n"))
                            }
                        }
                        _ => None,
                    }
                })
                .collect();
            if parts.is_empty() {
                None
            } else {
                Some(parts.join("\n"))
            }
        }
        Value::Object(_) => {
            // For nested objects, serialize to string
            Some(serde_json::to_string_pretty(value).unwrap_or_default())
        }
        _ => None,
    }
}

impl FunctionStructuredSummary {
    /// Convert to list of sections for chunk creation
    pub fn to_sections(&self) -> Vec<SummarySection> {
        let mut sections = Vec::new();
        let mut index = 0;

        if !self.overview.is_empty() {
            sections.push(SummarySection {
                section_type: SummarySectionType::Overview,
                content: self.overview.clone(),
                chunk_index: index,
            });
            index += 1;
        }

        if !self.logic_steps.is_empty() {
            sections.push(SummarySection {
                section_type: SummarySectionType::LogicSteps,
                content: self.logic_steps.clone(),
                chunk_index: index,
            });
            index += 1;
        }

        if !self.io_description.is_empty() {
            sections.push(SummarySection {
                section_type: SummarySectionType::IoDescription,
                content: self.io_description.clone(),
                chunk_index: index,
            });
            index += 1;
        }

        if !self.error_handling.is_empty() {
            sections.push(SummarySection {
                section_type: SummarySectionType::ErrorHandling,
                content: self.error_handling.clone(),
                chunk_index: index,
            });
            index += 1;
        }

        if !self.dependencies.is_empty() {
            sections.push(SummarySection {
                section_type: SummarySectionType::Dependencies,
                content: self.dependencies.clone(),
                chunk_index: index,
            });
            index += 1;
        }

        if let Some(ref usage) = self.usage_example {
            if !usage.is_empty() {
                sections.push(SummarySection {
                    section_type: SummarySectionType::UsageExample,
                    content: usage.clone(),
                    chunk_index: index,
                });
            }
        }

        sections
    }

    /// Combine all sections into a single full summary text
    pub fn to_full_text(&self) -> String {
        let mut parts = Vec::new();

        if !self.overview.is_empty() {
            parts.push(format!("## Overview\n{}", self.overview));
        }
        if !self.logic_steps.is_empty() {
            parts.push(format!("## Logic Steps\n{}", self.logic_steps));
        }
        if !self.io_description.is_empty() {
            parts.push(format!("## Input/Output\n{}", self.io_description));
        }
        if !self.error_handling.is_empty() {
            parts.push(format!("## Error Handling\n{}", self.error_handling));
        }
        if !self.dependencies.is_empty() {
            parts.push(format!("## Dependencies\n{}", self.dependencies));
        }
        if let Some(ref usage) = self.usage_example {
            if !usage.is_empty() {
                parts.push(format!("## Usage Example\n{}", usage));
            }
        }

        parts.join("\n\n")
    }
}

impl ClassStructuredSummary {
    /// Convert to list of sections for chunk creation
    pub fn to_sections(&self) -> Vec<SummarySection> {
        let mut sections = Vec::new();
        let mut index = 0;

        if !self.overview.is_empty() {
            sections.push(SummarySection {
                section_type: SummarySectionType::Overview,
                content: self.overview.clone(),
                chunk_index: index,
            });
            index += 1;
        }

        if !self.key_methods.is_empty() {
            sections.push(SummarySection {
                section_type: SummarySectionType::KeyMethods,
                content: self.key_methods.clone(),
                chunk_index: index,
            });
            index += 1;
        }

        if !self.relationships.is_empty() {
            sections.push(SummarySection {
                section_type: SummarySectionType::Relationships,
                content: self.relationships.clone(),
                chunk_index: index,
            });
            index += 1;
        }

        if !self.state_management.is_empty() {
            sections.push(SummarySection {
                section_type: SummarySectionType::StateManagement,
                content: self.state_management.clone(),
                chunk_index: index,
            });
            index += 1;
        }

        if let Some(ref patterns) = self.design_patterns {
            if !patterns.is_empty() {
                sections.push(SummarySection {
                    section_type: SummarySectionType::DesignPatterns,
                    content: patterns.clone(),
                    chunk_index: index,
                });
            }
        }

        sections
    }

    /// Combine all sections into a single full summary text
    pub fn to_full_text(&self) -> String {
        let mut parts = Vec::new();

        if !self.overview.is_empty() {
            parts.push(format!("## Overview\n{}", self.overview));
        }
        if !self.key_methods.is_empty() {
            parts.push(format!("## Key Methods\n{}", self.key_methods));
        }
        if !self.relationships.is_empty() {
            parts.push(format!("## Relationships\n{}", self.relationships));
        }
        if !self.state_management.is_empty() {
            parts.push(format!("## State Management\n{}", self.state_management));
        }
        if let Some(ref patterns) = self.design_patterns {
            if !patterns.is_empty() {
                parts.push(format!("## Design Patterns\n{}", patterns));
            }
        }

        parts.join("\n\n")
    }
}

impl ModuleStructuredSummary {
    /// Convert to list of sections for chunk creation
    pub fn to_sections(&self) -> Vec<SummarySection> {
        let mut sections = Vec::new();
        let mut index = 0;

        if !self.overview.is_empty() {
            sections.push(SummarySection {
                section_type: SummarySectionType::Overview,
                content: self.overview.clone(),
                chunk_index: index,
            });
            index += 1;
        }

        if !self.key_components.is_empty() {
            sections.push(SummarySection {
                section_type: SummarySectionType::KeyComponents,
                content: self.key_components.clone(),
                chunk_index: index,
            });
            index += 1;
        }

        if !self.external_dependencies.is_empty() {
            sections.push(SummarySection {
                section_type: SummarySectionType::ExternalDependencies,
                content: self.external_dependencies.clone(),
                chunk_index: index,
            });
            index += 1;
        }

        if !self.module_role.is_empty() {
            sections.push(SummarySection {
                section_type: SummarySectionType::ModuleRole,
                content: self.module_role.clone(),
                chunk_index: index,
            });
        }

        sections
    }

    /// Combine all sections into a single full summary text
    pub fn to_full_text(&self) -> String {
        let mut parts = Vec::new();

        if !self.overview.is_empty() {
            parts.push(format!("## Overview\n{}", self.overview));
        }
        if !self.key_components.is_empty() {
            parts.push(format!("## Key Components\n{}", self.key_components));
        }
        if !self.external_dependencies.is_empty() {
            parts.push(format!("## External Dependencies\n{}", self.external_dependencies));
        }
        if !self.module_role.is_empty() {
            parts.push(format!("## Module Role\n{}", self.module_role));
        }

        parts.join("\n\n")
    }
}

impl DynamicNodeStructuredSummary {
    /// Convert to list of sections for chunk creation
    pub fn to_sections(&self) -> Vec<SummarySection> {
        let mut sections = Vec::new();
        let mut index = 0;

        if !self.overview.is_empty() {
            sections.push(SummarySection {
                section_type: SummarySectionType::Overview,
                content: self.overview.clone(),
                chunk_index: index,
            });
            index += 1;
        }

        if !self.details.is_empty() {
            sections.push(SummarySection {
                section_type: SummarySectionType::Details,
                content: self.details.clone(),
                chunk_index: index,
            });
            index += 1;
        }

        if !self.usage_context.is_empty() {
            sections.push(SummarySection {
                section_type: SummarySectionType::UsageContext,
                content: self.usage_context.clone(),
                chunk_index: index,
            });
        }

        sections
    }

    /// Combine all sections into a single full summary text
    pub fn to_full_text(&self) -> String {
        let mut parts = Vec::new();

        if !self.overview.is_empty() {
            parts.push(format!("## Overview\n{}", self.overview));
        }
        if !self.details.is_empty() {
            parts.push(format!("## Details\n{}", self.details));
        }
        if !self.usage_context.is_empty() {
            parts.push(format!("## Usage Context\n{}", self.usage_context));
        }

        parts.join("\n\n")
    }
}

// ============================================================================
// FILE ENRICHMENT MODELS (Two-Phase File Enrichment)
// ============================================================================

use crate::db::graph_schema::RelationshipType;

/// Phase 1 Input: File content for analysis
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileEnrichmentInput {
    /// System prompt (project context)
    pub system_prompt: String,
    /// File qualified name
    pub qualified_name: String,
    /// File name (without path)
    pub file_name: String,
    /// Full file path (relative to project root)
    pub file_path: String,
    /// File extension (e.g., "rs", "ts", "py")
    pub extension: String,
    /// Programming language (if applicable)
    pub language: Option<String>,
    /// File content (source code or text)
    pub content: String,
    /// File size in bytes
    pub size_bytes: i64,
}

/// Phase 1 Output: File analysis results
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct FileEnrichmentOutput {
    /// Description of what type of file this is (e.g., "React component", "REST API controller")
    pub file_type: String,
    /// List of main functions, classes, or components defined in this file
    #[serde(default)]
    pub main_functions: Vec<String>,
    /// Important concepts, algorithms, patterns, or domain-specific logic
    #[serde(default)]
    pub key_concepts: Vec<String>,
    /// External libraries or imports used
    #[serde(default)]
    pub dependencies: Vec<String>,
    /// 2-3 sentence summary of what this file does and its purpose
    pub summary: String,
    /// Keywords for search (can include non-English terms for domain concepts)
    #[serde(default)]
    pub keywords: Vec<String>,
}

/// Phase 2 Input: Relationship discovery between files
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileRelationshipInput {
    /// System prompt (project context)
    pub system_prompt: String,
    /// Source file qualified name
    pub source_qualified_name: String,
    /// Source file path
    pub source_file_path: String,
    /// Phase 1 output for source file
    pub source_analysis: FileEnrichmentOutput,
    /// List of other files in the project (for matching)
    pub project_files: Vec<ProjectFileInfo>,
}

/// Minimal file info for relationship matching
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectFileInfo {
    /// File qualified name
    pub qualified_name: String,
    /// File path
    pub file_path: String,
    /// Summary (from Phase 1 enrichment, if available)
    pub summary: Option<String>,
    /// File type (from Phase 1 enrichment, if available)
    pub file_type: Option<String>,
    /// Key concepts (from Phase 1 enrichment, if available)
    pub key_concepts: Option<Vec<String>>,
}

/// Single file relationship discovered in Phase 2
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileRelationship {
    /// Target file path in project structure
    pub target_file_path: String,
    /// Relationship type: direct_match, partial_match, reference, utility
    pub relationship_type: String,
    /// Confidence score (0.0 - 1.0)
    pub confidence_score: f32,
    /// Specific aspects of the target file that could help
    #[serde(default)]
    pub helpful_aspects: Vec<String>,
    /// How the target file contributes to the source file's functionality
    #[serde(default)]
    pub potential_contributions: Vec<String>,
    /// Detailed suggestion on how to use the target file with the source
    pub usage_suggestions: String,
}

/// Phase 2 Output: Discovered file relationships
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct FileRelationshipOutput {
    /// List of discovered relationships
    #[serde(default)]
    pub relationships: Vec<FileRelationship>,
}

/// Relationship type for files (for edge creation)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FileRelationshipType {
    DirectMatch,
    PartialMatch,
    Reference,
    Utility,
}

impl FileRelationshipType {
    /// Convert to RelationshipType enum for graph storage
    pub fn as_relationship_type(&self) -> RelationshipType {
        match self {
            FileRelationshipType::DirectMatch => RelationshipType::FileDirectMatch,
            FileRelationshipType::PartialMatch => RelationshipType::FilePartialMatch,
            FileRelationshipType::Reference => RelationshipType::FileReferences,
            FileRelationshipType::Utility => RelationshipType::FileUtility,
        }
    }

    /// Parse from string (case-insensitive)
    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "direct_match" | "directmatch" => Some(Self::DirectMatch),
            "partial_match" | "partialmatch" => Some(Self::PartialMatch),
            "reference" | "references" => Some(Self::Reference),
            "utility" => Some(Self::Utility),
            _ => None,
        }
    }

    /// Convert to Cypher relationship label
    pub fn as_str(&self) -> &'static str {
        match self {
            FileRelationshipType::DirectMatch => "FILE_DIRECT_MATCH",
            FileRelationshipType::PartialMatch => "FILE_PARTIAL_MATCH",
            FileRelationshipType::Reference => "FILE_REFERENCES",
            FileRelationshipType::Utility => "FILE_UTILITY",
        }
    }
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

    // ========================================================================
    // Tests for V2 Structured Summary Models
    // ========================================================================

    #[test]
    fn test_function_structured_summary_deserialize() {
        let json = r#"{
            "overview": "Calculates the total amount for products with tax",
            "logic_steps": "1. Initialize total\n2. Loop through products\n3. Apply tax",
            "io_description": "Input: List of products, tax rate\nOutput: Total amount",
            "error_handling": "Throws if list is null",
            "dependencies": "Uses TaxCalculator service"
        }"#;

        let result: FunctionStructuredSummary = serde_json::from_str(json).unwrap();
        assert!(result.overview.contains("Calculates"));
        assert!(result.logic_steps.contains("Initialize"));
        assert!(result.usage_example.is_none());
    }

    #[test]
    fn test_function_structured_summary_to_sections() {
        let summary = FunctionStructuredSummary {
            overview: "Test overview".to_string(),
            logic_steps: "Step 1, Step 2".to_string(),
            io_description: "Input/Output".to_string(),
            error_handling: "".to_string(), // Empty should be skipped
            dependencies: "Dep1".to_string(),
            usage_example: None,
        };

        let sections = summary.to_sections();
        assert_eq!(sections.len(), 4); // overview, logic_steps, io_description, dependencies
        assert_eq!(sections[0].section_type, SummarySectionType::Overview);
        assert_eq!(sections[0].chunk_index, 0);
        assert_eq!(sections[1].section_type, SummarySectionType::LogicSteps);
        assert_eq!(sections[1].chunk_index, 1);
    }

    #[test]
    fn test_function_structured_summary_to_full_text() {
        let summary = FunctionStructuredSummary {
            overview: "Overview text".to_string(),
            logic_steps: "Logic text".to_string(),
            io_description: "".to_string(),
            error_handling: "Error text".to_string(),
            dependencies: "".to_string(),
            usage_example: Some("Example".to_string()),
        };

        let full_text = summary.to_full_text();
        assert!(full_text.contains("## Overview\nOverview text"));
        assert!(full_text.contains("## Logic Steps\nLogic text"));
        assert!(full_text.contains("## Error Handling\nError text"));
        assert!(full_text.contains("## Usage Example\nExample"));
        assert!(!full_text.contains("## Input/Output")); // Empty section skipped
    }

    #[test]
    fn test_function_enrichment_output_v2_deserialize() {
        let json = r#"{
            "summary": {
                "overview": "Main overview",
                "logic_steps": "Steps here",
                "io_description": "IO here",
                "error_handling": "Errors here",
                "dependencies": "Deps here"
            },
            "keywords": ["calculate", "total", "tax", "合計"],
            "business_domain": "calculation",
            "complexity_indicators": {
                "time_complexity": "O(n)",
                "space_complexity": "O(1)"
            }
        }"#;

        let result: FunctionEnrichmentOutputV2 = serde_json::from_str(json).unwrap();
        assert_eq!(result.summary.overview, "Main overview");
        assert_eq!(result.keywords.len(), 4);
        assert!(result.keywords.contains(&"合計".to_string()));
        assert_eq!(result.business_domain, "calculation");
        assert!(result.complexity_indicators.is_some());
        assert_eq!(
            result.complexity_indicators.as_ref().unwrap().time_complexity,
            Some("O(n)".to_string())
        );
    }

    #[test]
    fn test_class_structured_summary_to_sections() {
        let summary = ClassStructuredSummary {
            overview: "Class overview".to_string(),
            key_methods: "Method list".to_string(),
            relationships: "".to_string(), // Empty
            state_management: "State info".to_string(),
            design_patterns: Some("Singleton".to_string()),
        };

        let sections = summary.to_sections();
        assert_eq!(sections.len(), 4); // overview, key_methods, state_management, design_patterns
        assert_eq!(sections[0].section_type, SummarySectionType::Overview);
        assert_eq!(sections[3].section_type, SummarySectionType::DesignPatterns);
    }

    #[test]
    fn test_class_enrichment_output_v2_deserialize() {
        let json = r#"{
            "summary": {
                "overview": "User service class",
                "key_methods": "login(), logout()",
                "relationships": "Extends BaseService",
                "state_management": "Holds user cache"
            },
            "keywords": ["user", "auth", "login"],
            "business_domain": "authentication",
            "architectural_layer": "application",
            "class_stereotype": "service"
        }"#;

        let result: ClassEnrichmentOutputV2 = serde_json::from_str(json).unwrap();
        assert_eq!(result.summary.overview, "User service class");
        assert_eq!(result.business_domain, "authentication");
        assert_eq!(result.architectural_layer, "application");
        assert_eq!(result.class_stereotype, "service");
    }

    #[test]
    fn test_module_structured_summary_to_sections() {
        let summary = ModuleStructuredSummary {
            overview: "Module overview".to_string(),
            key_components: "Components".to_string(),
            external_dependencies: "Deps".to_string(),
            module_role: "Core module".to_string(),
        };

        let sections = summary.to_sections();
        assert_eq!(sections.len(), 4);
        assert_eq!(sections[3].section_type, SummarySectionType::ModuleRole);
    }

    #[test]
    fn test_module_enrichment_output_v2_deserialize() {
        let json = r#"{
            "summary": {
                "overview": "Auth module",
                "key_components": "AuthService, TokenManager",
                "external_dependencies": "jwt, bcrypt",
                "module_role": "Core authentication"
            },
            "keywords": ["auth", "jwt", "token"],
            "business_domain": "authentication",
            "module_type": "core_module",
            "cohesion_level": "high"
        }"#;

        let result: ModuleEnrichmentOutputV2 = serde_json::from_str(json).unwrap();
        assert_eq!(result.summary.overview, "Auth module");
        assert_eq!(result.module_type, "core_module");
        assert_eq!(result.cohesion_level, Some("high".to_string()));
    }

    #[test]
    fn test_summary_section_type_as_str() {
        assert_eq!(SummarySectionType::Overview.as_str(), "overview");
        assert_eq!(SummarySectionType::LogicSteps.as_str(), "logic_steps");
        assert_eq!(SummarySectionType::IoDescription.as_str(), "io_description");
        assert_eq!(SummarySectionType::KeyMethods.as_str(), "key_methods");
        assert_eq!(SummarySectionType::ModuleRole.as_str(), "module_role");
    }

    #[test]
    fn test_dynamic_node_structured_summary() {
        let summary = DynamicNodeStructuredSummary {
            overview: "API endpoint".to_string(),
            details: "POST /api/users".to_string(),
            usage_context: "User registration".to_string(),
        };

        let sections = summary.to_sections();
        assert_eq!(sections.len(), 3);

        let full_text = summary.to_full_text();
        assert!(full_text.contains("## Overview\nAPI endpoint"));
        assert!(full_text.contains("## Details\nPOST /api/users"));
    }

    // ========================================================================
    // Tests for File Enrichment Models
    // ========================================================================

    #[test]
    fn test_file_enrichment_output_deserialize() {
        let json = r#"{
            "file_type": "React Component",
            "main_functions": ["UserProfile", "useUserData"],
            "key_concepts": ["state management", "API integration"],
            "dependencies": ["react", "axios"],
            "summary": "User profile component with data fetching",
            "keywords": ["user", "profile", "react"]
        }"#;

        let result: FileEnrichmentOutput = serde_json::from_str(json).unwrap();
        assert_eq!(result.file_type, "React Component");
        assert_eq!(result.main_functions.len(), 2);
        assert_eq!(result.key_concepts.len(), 2);
        assert!(result.summary.contains("User profile"));
    }

    #[test]
    fn test_file_enrichment_output_default() {
        let json = r#"{
            "file_type": "Config file",
            "summary": "Configuration for the app"
        }"#;

        let result: FileEnrichmentOutput = serde_json::from_str(json).unwrap();
        assert_eq!(result.file_type, "Config file");
        assert!(result.main_functions.is_empty());
        assert!(result.key_concepts.is_empty());
        assert!(result.dependencies.is_empty());
        assert!(result.keywords.is_empty());
    }

    #[test]
    fn test_file_relationship_deserialize() {
        let json = r#"{
            "target_file_path": "src/api/userApi.ts",
            "relationship_type": "reference",
            "confidence_score": 0.85,
            "helpful_aspects": ["API endpoints", "Error handling"],
            "potential_contributions": ["Data fetching"],
            "usage_suggestions": "Use for user data retrieval"
        }"#;

        let result: FileRelationship = serde_json::from_str(json).unwrap();
        assert_eq!(result.target_file_path, "src/api/userApi.ts");
        assert_eq!(result.relationship_type, "reference");
        assert_eq!(result.confidence_score, 0.85);
        assert_eq!(result.helpful_aspects.len(), 2);
    }

    #[test]
    fn test_file_relationship_output_deserialize() {
        let json = r#"{
            "relationships": [
                {
                    "target_file_path": "src/utils/helpers.ts",
                    "relationship_type": "utility",
                    "confidence_score": 0.9,
                    "helpful_aspects": ["Utility functions"],
                    "potential_contributions": ["Common helpers"],
                    "usage_suggestions": "Import helper functions"
                },
                {
                    "target_file_path": "src/types/user.ts",
                    "relationship_type": "direct_match",
                    "confidence_score": 0.95,
                    "helpful_aspects": ["Type definitions"],
                    "potential_contributions": ["User type"],
                    "usage_suggestions": "Import User type"
                }
            ]
        }"#;

        let result: FileRelationshipOutput = serde_json::from_str(json).unwrap();
        assert_eq!(result.relationships.len(), 2);
        assert_eq!(result.relationships[0].relationship_type, "utility");
        assert_eq!(result.relationships[1].relationship_type, "direct_match");
    }

    #[test]
    fn test_file_relationship_type_conversion() {
        assert_eq!(
            FileRelationshipType::DirectMatch.as_relationship_type(),
            RelationshipType::FileDirectMatch
        );
        assert_eq!(
            FileRelationshipType::PartialMatch.as_relationship_type(),
            RelationshipType::FilePartialMatch
        );
        assert_eq!(
            FileRelationshipType::Reference.as_relationship_type(),
            RelationshipType::FileReferences
        );
        assert_eq!(
            FileRelationshipType::Utility.as_relationship_type(),
            RelationshipType::FileUtility
        );
    }

    #[test]
    fn test_file_relationship_type_from_str() {
        assert_eq!(
            FileRelationshipType::from_str("direct_match"),
            Some(FileRelationshipType::DirectMatch)
        );
        assert_eq!(
            FileRelationshipType::from_str("PARTIAL_MATCH"),
            Some(FileRelationshipType::PartialMatch)
        );
        assert_eq!(
            FileRelationshipType::from_str("reference"),
            Some(FileRelationshipType::Reference)
        );
        assert_eq!(
            FileRelationshipType::from_str("references"),
            Some(FileRelationshipType::Reference)
        );
        assert_eq!(
            FileRelationshipType::from_str("utility"),
            Some(FileRelationshipType::Utility)
        );
        assert_eq!(FileRelationshipType::from_str("unknown"), None);
    }

    #[test]
    fn test_file_relationship_type_as_str() {
        assert_eq!(FileRelationshipType::DirectMatch.as_str(), "FILE_DIRECT_MATCH");
        assert_eq!(FileRelationshipType::PartialMatch.as_str(), "FILE_PARTIAL_MATCH");
        assert_eq!(FileRelationshipType::Reference.as_str(), "FILE_REFERENCES");
        assert_eq!(FileRelationshipType::Utility.as_str(), "FILE_UTILITY");
    }

    // ========================================================================
    // Tests for extract_summary_sections_from_json
    // ========================================================================

    #[test]
    fn test_extract_summary_sections_nested_object() {
        use super::extract_summary_sections_from_json;

        let json = serde_json::json!({
            "summary": {
                "overview": "This is an overview",
                "logic_steps": "Step 1, Step 2, Step 3",
                "io_description": "Input: x, Output: y",
                "error_handling": "Throws on null",
                "dependencies": "Uses ServiceA"
            },
            "keywords": ["test", "example"]
        });

        let sections = extract_summary_sections_from_json(&json);
        assert_eq!(sections.len(), 5);

        // Check that all section types are present
        let types: Vec<_> = sections.iter().map(|s| s.section_type).collect();
        assert!(types.contains(&SummarySectionType::Overview));
        assert!(types.contains(&SummarySectionType::LogicSteps));
        assert!(types.contains(&SummarySectionType::IoDescription));
        assert!(types.contains(&SummarySectionType::ErrorHandling));
        assert!(types.contains(&SummarySectionType::Dependencies));
    }

    #[test]
    fn test_extract_summary_sections_string_summary() {
        use super::extract_summary_sections_from_json;

        let json = serde_json::json!({
            "summary": "This is a simple summary text",
            "business_domain": "authentication"
        });

        let sections = extract_summary_sections_from_json(&json);
        assert_eq!(sections.len(), 1);
        assert_eq!(sections[0].section_type, SummarySectionType::Summary);
        assert_eq!(sections[0].content, "This is a simple summary text");
    }

    #[test]
    fn test_extract_summary_sections_root_level_fields() {
        use super::extract_summary_sections_from_json;

        let json = serde_json::json!({
            "overview": "Root level overview",
            "details": "Root level details",
            "usage_context": "Root level usage"
        });

        let sections = extract_summary_sections_from_json(&json);
        assert_eq!(sections.len(), 3);

        let types: Vec<_> = sections.iter().map(|s| s.section_type).collect();
        assert!(types.contains(&SummarySectionType::Overview));
        assert!(types.contains(&SummarySectionType::Details));
        assert!(types.contains(&SummarySectionType::UsageContext));
    }

    #[test]
    fn test_extract_summary_sections_array_of_strings() {
        use super::extract_summary_sections_from_json;

        let json = serde_json::json!({
            "summary": {
                "logic_steps": ["Step 1: Initialize", "Step 2: Process", "Step 3: Return"]
            }
        });

        let sections = extract_summary_sections_from_json(&json);
        assert_eq!(sections.len(), 1);
        assert_eq!(sections[0].section_type, SummarySectionType::LogicSteps);
        assert!(sections[0].content.contains("Step 1: Initialize"));
        assert!(sections[0].content.contains("Step 2: Process"));
    }

    #[test]
    fn test_extract_summary_sections_empty() {
        use super::extract_summary_sections_from_json;

        let json = serde_json::json!({
            "unrelated_field": "value"
        });

        let sections = extract_summary_sections_from_json(&json);
        assert!(sections.is_empty());
    }

    #[test]
    fn test_extract_summary_sections_skips_empty_content() {
        use super::extract_summary_sections_from_json;

        let json = serde_json::json!({
            "summary": {
                "overview": "Non-empty overview",
                "logic_steps": "",
                "io_description": ""
            }
        });

        let sections = extract_summary_sections_from_json(&json);
        assert_eq!(sections.len(), 1);
        assert_eq!(sections[0].section_type, SummarySectionType::Overview);
    }

    #[test]
    fn test_summary_section_type_from_str() {
        assert_eq!(SummarySectionType::from_str("summary"), Some(SummarySectionType::Summary));
        assert_eq!(SummarySectionType::from_str("overview"), Some(SummarySectionType::Overview));
        assert_eq!(SummarySectionType::from_str("logic_steps"), Some(SummarySectionType::LogicSteps));
        assert_eq!(SummarySectionType::from_str("unknown_field"), None);
    }
}
