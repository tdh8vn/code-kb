// P9-028: Dynamic Node Type types
// P9-033: Added nested object schema support

/**
 * Simple output field types (non-nested)
 */
export type SimpleOutputFieldType =
  | 'string'
  | 'integer'
  | 'float'           // P9-033: Added
  | 'boolean'
  | 'string_array'
  | 'integer_array'   // P9-033: Added
  | 'object_array'    // P9-033: Added
  | 'object'

/**
 * Output field type with nested schema support (P9-033)
 *
 * Can be either a simple type string or an object with nested fields:
 * - Simple: 'string', 'integer', 'float', 'boolean', 'string_array', etc.
 * - Nested object: { object_with_schema: OutputFieldDef[] }
 * - Nested array: { object_array_with_schema: OutputFieldDef[] }
 */
export type OutputFieldType =
  | SimpleOutputFieldType
  | { object_with_schema: OutputFieldDef[] }
  | { object_array_with_schema: OutputFieldDef[] }

/**
 * Definition of an output field to extract from files
 * P9-033: Added default_value, example, and nested schema support
 */
export interface OutputFieldDef {
  /** Field name */
  name: string
  /** Field type (can be nested for ObjectWithSchema) */
  field_type: OutputFieldType
  /** Description for LLM prompt */
  description?: string
  /** Is this field required? */
  required?: boolean
  /** Default value if not provided by LLM (P9-033) */
  default_value?: unknown
  /** Example value for LLM prompt clarity (P9-033) */
  example?: unknown
}

// ============================================================================
// P9-033: Utility functions for OutputFieldType
// ============================================================================

/**
 * Check if a field type has a nested schema
 */
export function hasSchema(fieldType: OutputFieldType): boolean {
  return typeof fieldType === 'object' && (
    'object_with_schema' in fieldType ||
    'object_array_with_schema' in fieldType
  )
}

/**
 * Get nested fields from a schema type, or undefined if not a schema type
 */
export function getNestedFields(fieldType: OutputFieldType): OutputFieldDef[] | undefined {
  if (typeof fieldType === 'object') {
    if ('object_with_schema' in fieldType) {
      return fieldType.object_with_schema
    }
    if ('object_array_with_schema' in fieldType) {
      return fieldType.object_array_with_schema
    }
  }
  return undefined
}

/**
 * Check if a field type is an array type
 */
export function isArrayType(fieldType: OutputFieldType): boolean {
  if (typeof fieldType === 'string') {
    return fieldType === 'string_array' ||
           fieldType === 'integer_array' ||
           fieldType === 'object_array'
  }
  return 'object_array_with_schema' in fieldType
}

/**
 * Get display name for a field type
 */
export function getFieldTypeDisplayName(fieldType: OutputFieldType): string {
  if (typeof fieldType === 'string') {
    return fieldType.replace(/_/g, ' ')
  }
  if ('object_with_schema' in fieldType) {
    return 'object with schema'
  }
  if ('object_array_with_schema' in fieldType) {
    return 'object array with schema'
  }
  return 'unknown'
}

/**
 * Calculate maximum nesting depth of a field definition
 */
export function maxDepth(field: OutputFieldDef): number {
  const nested = getNestedFields(field.field_type)
  if (!nested || nested.length === 0) {
    return 1
  }
  return 1 + Math.max(...nested.map(maxDepth))
}

/**
 * Maximum allowed nesting depth (matches backend)
 */
export const MAX_NESTING_DEPTH = 5

/**
 * Strategy for matching extracted values to target nodes
 */
export type MatchStrategy = 'qualified_name' | 'simple_name' | 'file_path' | 'regex'

/**
 * Rule for creating edges from extracted data to existing nodes
 */
export interface EdgeRule {
  /** Output field to use for matching */
  field: string
  /** Type of edge to create */
  edge_type: string
  /** Target node type to link to */
  target_node_type: string
  /** How to match values to target nodes */
  match_strategy: MatchStrategy
  /** Optional regex pattern for regex strategy */
  regex_pattern?: string
  /** Optional property to match against */
  target_property?: string
}

/**
 * Dynamic node type response
 */
export interface DynamicNodeType {
  id: string
  project_id: string
  rule_name: string
  description?: string
  file_patterns: string[]
  target_node_type: string
  extraction_prompt: string
  output_fields: OutputFieldDef[]
  edge_rules: EdgeRule[]
  priority: number
  is_active: boolean
  created_at: number
  updated_at: number
}

/**
 * Simplified info for listing
 */
export interface DynamicNodeTypeInfo {
  id: string
  rule_name: string
  target_node_type: string
  file_patterns: string[]
  output_field_count: number
  edge_rule_count: number
  priority: number
  is_active: boolean
}

/**
 * Request to create a dynamic node type
 */
export interface CreateDynamicNodeTypeRequest {
  rule_name: string
  description?: string
  file_patterns: string[]
  target_node_type: string
  extraction_prompt: string
  output_fields: OutputFieldDef[]
  edge_rules?: EdgeRule[]
  priority?: number
  is_active?: boolean
}

/**
 * Request to update a dynamic node type
 */
export interface UpdateDynamicNodeTypeRequest {
  rule_name?: string
  description?: string
  file_patterns?: string[]
  target_node_type?: string
  extraction_prompt?: string
  output_fields?: OutputFieldDef[]
  edge_rules?: EdgeRule[]
  priority?: number
  is_active?: boolean
}

/**
 * Query parameters for listing
 */
export interface ListDynamicNodeTypesQuery {
  is_active?: boolean
  target_node_type?: string
}

/**
 * Request to preview matching files
 */
export interface PreviewMatchesRequest {
  file_patterns: string[]
  limit?: number
}

/**
 * Response for preview matches
 */
export interface PreviewMatchesResponse {
  total_matches: number
  sample_files: string[]
}
