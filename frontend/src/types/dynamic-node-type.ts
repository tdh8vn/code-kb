// P9-028: Dynamic Node Type types

/**
 * Output field type for LLM extraction
 */
export type OutputFieldType = 'string' | 'integer' | 'boolean' | 'string_array' | 'object'

/**
 * Definition of an output field to extract from files
 */
export interface OutputFieldDef {
  /** Field name */
  name: string
  /** Field type */
  field_type: OutputFieldType
  /** Description for LLM prompt */
  description?: string
  /** Is this field required? */
  required?: boolean
}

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
