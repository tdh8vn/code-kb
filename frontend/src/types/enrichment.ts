// Types for Enrichment Plan feature

export interface EnrichmentPlan {
  project_id: string
  project_name: string
  entity_types: EnrichmentEntityType[]
  file_tree: EnrichmentFileTreeNode
  total_entities: number
  total_cost: number
  estimated_time_minutes: number
  estimated_tokens: number
  enrichment_enabled: boolean
  created_at: string
}

export interface EnrichmentEntityType {
  type: 'Class' | 'Method' | 'Module' | 'File'
  entities_count: number
  entities_with_template: number
  entities_skipped: number
  estimated_cost: number
  estimated_tokens: number
  // Kept for backward compatibility - first active template
  active_template: EnrichmentTemplate | null
  // P9-031: All active templates for this entity type, ordered by priority
  active_templates: EnrichmentTemplate[]
  matched_rules: EnrichmentRuleMatch[]
  rule_conflicts: number
  custom_templates: EnrichmentTemplate[]
}

export interface EnrichmentTemplate {
  id: string
  template_name: string
  template_version: string
  is_active: boolean
  is_system: boolean
  field_count: number
  custom_field_count: number
  custom_fields?: string[]
  description?: string
  // P9-031: Priority for template ordering (higher number = higher priority)
  priority: number
  // P9-031: Whether this template has match conditions
  has_conditions: boolean
  // P9-031: Human-readable summary of match conditions
  condition_summary?: string
}

export interface EnrichmentRuleMatch {
  id: string
  priority: number
  path_pattern?: string
  node_type?: string
  template_id?: string
  template_name?: string
  is_active: boolean
  matches: boolean
  is_selected: boolean
}

export interface EnrichmentFileTreeNode {
  path: string
  name: string
  type: 'folder' | 'file'
  language?: string
  size_bytes?: number
  entities?: EntityInfo[]
  children?: EnrichmentFileTreeNode[]
}

export interface EntityInfo {
  name: string
  type: 'Class' | 'Method' | 'Module' | 'Function' | 'File'
  qualified_name: string
  has_template: boolean
  template_name?: string
  template_id?: string
  // P9-031: All templates that match this entity, ordered by priority
  matched_templates?: MatchedTemplateInfo[]
  estimated_cost?: number
  line_number?: number
  // P9-031: Entity metadata for template matching
  node_classifications?: string[]  // P9-040: LLM-assigned classifications
  extends_class?: string
  implements_interfaces?: string[]
}

// P9-031: Information about a template that matched an entity
export interface MatchedTemplateInfo {
  id: string
  template_name: string
  priority: number
  match_reason: string
  estimated_cost: number
  is_conditional: boolean
}

// API Response Types
export interface EnrichmentPlanResponse {
  success: boolean
  data: EnrichmentPlan
}

export interface CreateEnrichmentTemplateRequest {
  entity_type: string // Can be system types (Class, Method, Module, File) or dynamic node types
  template_name: string
  prompt_template: string
  required_fields: FieldDefinition[]
  custom_fields?: FieldDefinition[]
  is_active?: boolean
  // P9-031: Priority for template ordering (higher number = higher priority, default: 50)
  priority?: number
  // P9-031: Conditions for matching entities
  match_condition?: MatchCondition
  // P9-031: Human-readable description
  description?: string
}

// P9-031: Conditions for matching entities to templates
export interface MatchCondition {
  // Regex pattern for entity name (e.g., ".*Controller$")
  name_pattern?: string
  // Glob pattern for file path (e.g., "**/controller/**")
  path_pattern?: string
  // Node classifications the entity must have (match ANY, not ALL)
  // e.g., ["Entity", "Controller", "Service"] - assigned by LLM during classification step
  node_classifications?: string[]
  // Parent class the entity must extend
  extends_class?: string
  // Interface the entity must implement
  implements_interface?: string
  // Custom node properties to match
  node_properties?: Record<string, string>
}

export interface FieldDefinition {
  field_name: string
  field_type: 'String' | 'Number' | 'Boolean' | 'Array' | 'Object'
  description: string
  is_required: boolean
  default_value?: any
  example?: any
}

export interface EnrichmentCostEstimate {
  total_entities: number
  total_cost: number
  estimated_time_minutes: number
  estimated_tokens: number
  breakdown: {
    by_type: Record<string, {
      count: number
      cost: number
      tokens: number
    }>
    by_template: Record<string, {
      count: number
      cost: number
      tokens: number
    }>
  }
}

export interface StartEnrichmentRequest {
  enrichment_enabled?: boolean
}

// ============================================================================
// FILE ENRICHMENT TYPES (Two-Phase File Enrichment)
// ============================================================================

// File enrichment relationship types
export type FileRelationshipType =
  | 'FILE_DIRECT_MATCH'
  | 'FILE_PARTIAL_MATCH'
  | 'FILE_REFERENCES'
  | 'FILE_UTILITY'

// Request to enrich a single file
export interface EnrichFileRequest {
  qualified_name: string
  file_path: string
  extension: string
  language?: string
  content?: string
  size_bytes?: number
}

// Request to enrich multiple files
export interface EnrichFileBatchRequest {
  files: EnrichFileRequest[]
}

// Phase 1: File analysis output
export interface FileEnrichmentOutput {
  file_type: string
  main_functions: string[]
  key_concepts: string[]
  dependencies: string[]
  summary: string
  keywords: string[]
}

// Single file relationship discovered in Phase 2
export interface FileRelationship {
  target_file_path: string
  relationship_type: string
  confidence_score: number
  helpful_aspects: string[]
  potential_contributions: string[]
  usage_suggestions: string
}

// Edge created from file relationship
export interface FileEdgeCreated {
  source_qualified_name: string
  target_qualified_name: string
  edge_type: string
  confidence_score: number
}

// Result of file enrichment (Phase 1 + Phase 2)
export interface FileEnrichmentResult {
  qualified_name: string
  analysis: FileEnrichmentOutput
  relationships: FileRelationship[]
  edges_created: FileEdgeCreated[]
  processing_time_ms: number
  phase1_success: boolean
  phase2_success: boolean
  errors: string[]
}

// Batch file enrichment result
export interface BatchFileEnrichmentResult {
  results: FileEnrichmentResult[]
  success_count: number
  failed_count: number
  total_processing_time_ms: number
}

// Basic file info
export interface FileInfo {
  qualified_name: string
  file_path: string
  extension: string
  language?: string
  size_bytes: number
}

// Response for unenriched files
export interface UnenrichedFilesResponse {
  files: FileInfo[]
  total: number
}

// Response for file enrichment data
export interface FileEnrichmentDataResponse {
  qualified_name: string
  enriched: boolean
  file_type?: string
  main_functions: string[]
  key_concepts: string[]
  dependencies: string[]
  summary?: string
  keywords: string[]
}

// File relationship info
export interface FileRelationshipInfo {
  file_qualified_name: string
  file_path: string
  relationship_type: string
  confidence_score: number
  helpful_aspects: string[]
  usage_suggestions?: string
}

// Response for file relationships
export interface FileRelationshipsResponse {
  qualified_name: string
  outgoing: FileRelationshipInfo[]
  incoming: FileRelationshipInfo[]
}