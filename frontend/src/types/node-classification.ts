// P9-040: Node Classification Types for Two-Step Enrichment

// ============================================================================
// CLASSIFICATION ENUMS (DEPRECATED)
// ============================================================================
// NOTE: These hardcoded types are DEPRECATED. Classification values should now
// be loaded dynamically from the project's Classification Templates using:
//   classificationTemplatesApi.getAvailableClassifications(projectId)
//
// These types remain for backward compatibility but will be removed in future.
// ============================================================================

/**
 * Class classifications
 * @deprecated Use dynamic classifications from classificationTemplatesApi.getAvailableClassifications()
 */
export type ClassClassification =
  | 'Entity'
  | 'DTO'
  | 'Service'
  | 'Controller'
  | 'Repository'
  | 'View'
  | 'BatchJob'
  | 'Exception'
  | 'Config'
  | 'Utility'
  | 'Factory'
  | 'Mapper'
  | 'Validator'
  | 'Client'
  | 'Unknown'

/**
 * Method classifications
 * @deprecated Use dynamic classifications from classificationTemplatesApi.getAvailableClassifications()
 */
export type MethodClassification =
  | 'APIHandler'
  | 'EventHandler'
  | 'CRUD'
  | 'Validator'
  | 'BusinessLogic'
  | 'Getter'
  | 'Setter'
  | 'Constructor'
  | 'Factory'
  | 'Callback'
  | 'Lifecycle'
  | 'Unknown'

// ============================================================================
// DETECTION RULES
// ============================================================================

/** Method for how classification was determined */
export type DetectionMethod = 'rule' | 'llm' | 'default'

/** Conditions for detection rules */
export interface DetectionConditions {
  /** Match nodes with any of these markers (language-agnostic: Java @Entity, Python @dataclass, Rust #[derive]) */
  markers?: string[]
  /** Match nodes with names matching these patterns (regex) */
  name_patterns?: string[]
  /** Match nodes that extend any of these classes */
  extends_classes?: string[]
  /** Match nodes that implement any of these interfaces */
  implements_interfaces?: string[]
  /** Match nodes in files matching these path patterns */
  path_patterns?: string[]
  /** For methods: exact parameter count */
  parameter_count?: number
  /** For methods: maximum line count (for detecting simple getters/setters) */
  max_lines?: number
  /** For methods: return type is not void */
  return_type_not_void?: boolean
}

/** A detection rule for pre-LLM classification */
export interface DetectionRule {
  /** The classification to assign if this rule matches */
  classification: string
  /** Conditions that must be met */
  conditions: DetectionConditions
  /** Confidence level for this rule (0.0 - 1.0) */
  confidence: number
}

// ============================================================================
// CLASSIFICATION RESULT
// ============================================================================

/** Result of classifying a node */
export interface ClassificationResult {
  /** The determined classification (e.g., "Entity", "Service", "APIHandler") */
  node_classification: string
  /** Confidence level (0.0 - 1.0) */
  confidence: number
  /** How the classification was determined */
  detection_method: DetectionMethod
  /** Name of the matched rule (if detection_method is 'rule') */
  matched_rule?: string | null
  /** Reason for the classification */
  reason?: string | null
}

// ============================================================================
// CLASSIFICATION TEMPLATE
// ============================================================================

/** Node types that can be classified */
export type ClassificationNodeType =
  | 'Class'
  | 'Method'
  | 'Module'
  | 'Function'
  | 'Interface'
  | 'Enum'

/** Model configuration for classification LLM calls */
export interface ClassificationModelConfig {
  /** Model provider (e.g., "google", "openai") */
  provider?: string
  /** Model name (e.g., "gemini-2.0-flash") */
  model?: string
  /** Temperature for generation (default: 0.0 for deterministic) */
  temperature?: number
  /** Max tokens for response */
  max_tokens?: number
}

/** Classification template for Step 1 */
export interface ClassificationTemplate {
  id: string
  project_id: string
  /** Node type this template applies to */
  node_type: string
  /** Template name for display */
  template_name: string
  /** Allowed classification values (e.g., ["Entity", "DTO", "Service"]) */
  classification_values: string[]
  /** Pre-LLM detection rules (heuristics) */
  detection_rules: DetectionRule[] | null
  /** Prompt template for LLM classification */
  prompt_template: string
  /** Model configuration overrides */
  model_config: ClassificationModelConfig | null
  /** Whether this template is active */
  is_active: boolean
  created_at: string
  updated_at: string
}

/** Simplified template info for listing */
export interface ClassificationTemplateInfo {
  id: string
  node_type: string
  template_name: string
  /** Number of classification values */
  classification_count: number
  /** Number of detection rules */
  detection_rule_count: number
  is_active: boolean
  created_at: string
}

// ============================================================================
// API REQUESTS
// ============================================================================

/** Request to create a classification template */
export interface CreateClassificationTemplateRequest {
  node_type: ClassificationNodeType
  template_name: string
  classification_values: string[]
  detection_rules?: DetectionRule[]
  prompt_template: string
  model_config?: ClassificationModelConfig
  is_active?: boolean
}

/** Request to update a classification template */
export interface UpdateClassificationTemplateRequest {
  template_name?: string
  classification_values?: string[]
  detection_rules?: DetectionRule[]
  prompt_template?: string
  model_config?: ClassificationModelConfig
  is_active?: boolean
}

/** Query parameters for listing classification templates */
export interface ListClassificationTemplatesQuery {
  node_type?: ClassificationNodeType
  is_active?: boolean
}

// ============================================================================
// CLASSIFICATION INPUT/OUTPUT
// ============================================================================

/** Metadata for classification */
export interface ClassificationMetadata {
  /** Markers on the node (e.g., ["@Entity", "@Table"] in Java, ["@dataclass"] in Python, ["#[derive]"] in Rust) */
  markers: string[]
  /** Modifiers (e.g., ["public", "abstract"]) */
  modifiers: string[]
  /** Parent class/interface name */
  extends?: string
  /** Implemented interfaces */
  implements: string[]
  /** Package/module path */
  package?: string
  /** Method parameters count (for methods) */
  parameter_count?: number
  /** Return type (for methods) */
  return_type?: string
  /** Line count */
  line_count?: number
}

/** Input for classification request */
export interface ClassificationInput {
  /** Node type being classified */
  node_type: string
  /** Fully qualified name of the node */
  qualified_name: string
  /** Simple name of the node */
  name: string
  /** File path containing the node */
  file_path: string
  /** Source code of the node */
  source_code: string
  /** Node metadata (markers, modifiers, etc.) */
  metadata: ClassificationMetadata
}

/** Request to test classification on a sample */
export interface TestClassificationRequest {
  /** Input to classify */
  input: ClassificationInput
  /** Optional template ID to use (if not provided, uses active template) */
  template_id?: string
}

/** Response from test classification */
export interface TestClassificationResponse {
  /** Classification result */
  result: ClassificationResult
  /** Template used for classification */
  template_id: string
  template_name: string
  /** Prompt that was sent to LLM (if LLM was used) */
  rendered_prompt?: string | null
  /** Processing time in milliseconds */
  processing_time_ms: number
}

// ============================================================================
// API RESPONSES
// ============================================================================

export interface ClassificationTemplateResponse {
  success: boolean
  data: ClassificationTemplate
  message?: string
}

export interface ClassificationTemplateListResponse {
  success: boolean
  data: {
    templates: ClassificationTemplateInfo[]
    count: number
  }
}

export interface ClassificationResultResponse {
  success: boolean
  data: ClassificationResult
  message?: string
}

export interface TestClassificationResultResponse {
  success: boolean
  data: TestClassificationResponse
  message?: string
}

export interface BatchClassifyResponse {
  success: boolean
  data: {
    results: Array<{
      qualified_name: string
      result?: ClassificationResult
      error?: string
    }>
    success_count: number
    failed_count: number
  }
}

// ============================================================================
// HELPER FUNCTIONS
// ============================================================================

/** Get display label for detection method */
export function getDetectionMethodLabel(method: DetectionMethod): string {
  switch (method) {
    case 'rule':
      return 'Detection Rule'
    case 'llm':
      return 'LLM Classification'
    case 'default':
      return 'Default'
    default:
      return method
  }
}

/** Get color class for detection method */
export function getDetectionMethodColor(method: DetectionMethod): string {
  switch (method) {
    case 'rule':
      return 'bg-blue-100 text-blue-800'
    case 'llm':
      return 'bg-purple-100 text-purple-800'
    case 'default':
      return 'bg-gray-100 text-gray-800'
    default:
      return 'bg-gray-100 text-gray-800'
  }
}

/** Get color class for confidence level */
export function getConfidenceColor(confidence: number): string {
  if (confidence >= 0.9) return 'bg-green-100 text-green-800'
  if (confidence >= 0.7) return 'bg-yellow-100 text-yellow-800'
  return 'bg-orange-100 text-orange-800'
}

/** Format confidence as percentage */
export function formatConfidence(confidence: number): string {
  return `${Math.round(confidence * 100)}%`
}

/** Get display label for node type */
export function getClassificationNodeTypeLabel(type: string): string {
  switch (type) {
    case 'Class':
      return 'Class'
    case 'Method':
      return 'Method'
    case 'Module':
      return 'Module'
    case 'Function':
      return 'Function'
    case 'Interface':
      return 'Interface'
    case 'Enum':
      return 'Enum'
    default:
      return type
  }
}
