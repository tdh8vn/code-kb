// Enrichment Template Types (P7-035 to P7-038)
// P9-030: Added output_fields and edge_rules for edge creation

// Re-export types from dynamic-node-type for consistency
export type { OutputFieldDef, OutputFieldType, EdgeRule, MatchStrategy } from './dynamic-node-type'
import type { OutputFieldDef, EdgeRule } from './dynamic-node-type'

export type EnrichmentEntityType = 'Class' | 'Method' | 'Module' | 'File'

// Field type for template fields
export type FieldType =
  | string // Simple type: "String", "Integer", "Float", "Boolean"
  | { Enum: string[] } // Enum with allowed values
  | { Array: string } // Array of a type
  | { Object: FieldDefinition[] } // Nested object

export interface FieldDefinition {
  field_name: string
  field_type: FieldType
  description: string
  is_required: boolean
  default_value?: unknown
  example?: unknown
}

export interface ValidationRule {
  field_name: string
  rule_type: ValidationRuleType
  error_message?: string
}

export type ValidationRuleType =
  | { type: 'NotEmpty' }
  | { type: 'OneOf'; params: string[] }
  | { type: 'Length'; params: { min?: number; max?: number } }
  | { type: 'Range'; params: { min?: number; max?: number } }
  | { type: 'Pattern'; params: string }
  | { type: 'ArrayLength'; params: { min?: number; max?: number } }

// API Response types
export interface EnrichmentTemplate {
  id: string
  project_id: string
  entity_type: string
  template_name: string
  template_version: string
  system_prompt: string | null
  prompt_template: string
  required_fields: FieldDefinition[]
  custom_fields: FieldDefinition[] | null
  validation_rules: ValidationRule[] | null
  /** P9-030: Additional output fields for edge creation */
  output_fields: OutputFieldDef[] | null
  /** P9-030: Edge creation rules */
  edge_rules: EdgeRule[] | null
  is_active: boolean
  is_system: boolean
  /** P9-031: Priority for template ordering (higher = higher priority) */
  priority?: number
  /** P9-040: Node classifications this template applies to (e.g., ["Entity", "DTO"]) */
  node_classifications?: string[] | null
  /** Whether to override existing enriched data when running enrichment (default: false) */
  override_existing: boolean
  created_at: string
  updated_at: string
}

export interface DefaultEnrichmentTemplate {
  id: string
  entity_type: string
  template_name: string
  template_version: string
  description: string
  prompt_template: string
  required_fields: FieldDefinition[]
  /** P9-030: Additional output fields for edge creation */
  output_fields?: OutputFieldDef[] | null
  /** P9-030: Edge creation rules */
  edge_rules?: EdgeRule[] | null
  /** P9-040: Node classifications this template applies to */
  node_classifications?: string[] | null
  /** Whether to override existing enriched data when running enrichment (default: false) */
  override_existing: boolean
  display_order: number
}

export interface EnrichmentTemplateInfo {
  id: string
  entity_type: string
  template_name: string
  template_version: string
  is_active: boolean
  is_system: boolean
  field_count: number
  /** Whether to override existing enriched data when running enrichment (default: false) */
  override_existing: boolean
  created_at: string
}

// API Request types
export interface CreateEnrichmentTemplateRequest {
  entity_type: string // Can be EnrichmentEntityType or dynamic node type
  template_name: string
  template_version?: string
  system_prompt?: string
  prompt_template: string
  required_fields: FieldDefinition[]
  custom_fields?: FieldDefinition[]
  validation_rules?: ValidationRule[]
  /** P9-030: Additional output fields for edge creation */
  output_fields?: OutputFieldDef[]
  /** P9-030: Edge creation rules */
  edge_rules?: EdgeRule[]
  is_active?: boolean
  /** P9-040: Node classifications this template applies to */
  node_classifications?: string[]
  /** Whether to override existing enriched data when running enrichment (default: false) */
  override_existing?: boolean
}

export interface UpdateEnrichmentTemplateRequest {
  template_name?: string
  template_version?: string
  system_prompt?: string
  prompt_template?: string
  required_fields?: FieldDefinition[]
  custom_fields?: FieldDefinition[]
  validation_rules?: ValidationRule[]
  /** P9-030: Additional output fields for edge creation */
  output_fields?: OutputFieldDef[]
  /** P9-030: Edge creation rules */
  edge_rules?: EdgeRule[]
  /** P9-031: Priority for template ordering (higher = higher priority) */
  priority?: number
  /** P9-040: Node classifications this template applies to */
  node_classifications?: string[]
  /** Whether to override existing enriched data when running enrichment */
  override_existing?: boolean
}

export interface CreateFromDefaultRequest {
  default_template_id: string
  template_name?: string
  additional_fields?: FieldDefinition[]
  system_prompt?: string
}

export interface ListTemplatesQuery {
  entity_type?: EnrichmentEntityType
  is_active?: boolean
  include_system?: boolean
}

// API Response wrappers
export interface EnrichmentTemplateResponse {
  success: boolean
  data: EnrichmentTemplate
  message?: string
}

export interface EnrichmentTemplateListResponse {
  success: boolean
  data: {
    templates: EnrichmentTemplate[]
    count: number
  }
}

export interface DefaultTemplateListResponse {
  success: boolean
  data: {
    templates: DefaultEnrichmentTemplate[]
    count: number
  }
}

export interface TemplateSchemaResponse {
  success: boolean
  data: {
    template_id: string
    entity_type: string
    json_schema: Record<string, unknown>
  }
}

// Helper to get display name for entity type
export function getEntityTypeDisplayName(type: string): string {
  switch (type) {
    case 'Class':
      return 'Class'
    case 'Method':
      return 'Method / Function'
    case 'Module':
      return 'Module'
    case 'File':
      return 'File'
    default:
      return type
  }
}

// Helper to get field type display name
export function getFieldTypeDisplayName(fieldType: FieldType): string {
  if (typeof fieldType === 'string') {
    return fieldType
  }
  if ('Enum' in fieldType) {
    return `Enum(${fieldType.Enum.join(', ')})`
  }
  if ('Array' in fieldType) {
    return `Array<${fieldType.Array}>`
  }
  if ('Object' in fieldType) {
    return `Object(${fieldType.Object.length} fields)`
  }
  return 'Unknown'
}
