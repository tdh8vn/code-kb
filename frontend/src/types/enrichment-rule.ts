// P9-020: Enrichment Rule types

export type RuleType = 'path' | 'node_type' | 'combined'
export type ActionType = 'use_template' | 'skip'

export interface EnrichmentRule {
  id: string
  project_id: string
  rule_name: string
  description: string | null
  rule_type: RuleType
  path_pattern: string | null
  node_type: string | null // @deprecated Use definition_type
  definition_type?: string | null // V2: semantic type for code definitions
  /** P9-040: Node classifications to match (e.g., ["Entity", "DTO", "APIHandler"]) */
  node_classifications?: string[] | null
  /** Regex pattern for entity name (e.g., ".*Controller$") - case-sensitive */
  name_pattern?: string | null
  /** Parent class the entity must extend */
  extends_class?: string | null
  /** Interface the entity must implement */
  implements_interface?: string | null
  action_type: ActionType
  template_id: string | null
  template_name: string | null
  priority: number
  is_active: boolean
  created_at: number
  updated_at: number
}

export interface CreateEnrichmentRuleRequest {
  rule_name: string
  description?: string | null
  rule_type?: RuleType
  path_pattern?: string | null
  node_type?: string | null // @deprecated Use definition_type
  definition_type?: string | null // V2: semantic type for code definitions
  /** P9-040: Node classifications to match (e.g., ["Entity", "DTO", "APIHandler"]) */
  node_classifications?: string[] | null
  /** Regex pattern for entity name (e.g., ".*Controller$") - case-sensitive */
  name_pattern?: string | null
  /** Parent class the entity must extend */
  extends_class?: string | null
  /** Interface the entity must implement */
  implements_interface?: string | null
  action_type?: ActionType
  template_id?: string | null
  priority?: number
  is_active?: boolean
}

export interface UpdateEnrichmentRuleRequest {
  rule_name?: string
  description?: string | null
  rule_type?: RuleType
  path_pattern?: string | null
  node_type?: string | null // @deprecated Use definition_type
  definition_type?: string | null // V2: semantic type for code definitions
  /** P9-040: Node classifications to match (e.g., ["Entity", "DTO", "APIHandler"]) */
  node_classifications?: string[] | null
  /** Regex pattern for entity name (e.g., ".*Controller$") - case-sensitive */
  name_pattern?: string | null
  /** Parent class the entity must extend */
  extends_class?: string | null
  /** Interface the entity must implement */
  implements_interface?: string | null
  action_type?: ActionType
  template_id?: string | null
  priority?: number
  is_active?: boolean
}

export interface ListRulesQuery {
  rule_type?: RuleType
  is_active?: boolean
  node_type?: string // @deprecated Use definition_type
  definition_type?: string // V2: filter by semantic type
  /** P9-040: Filter by node classifications */
  node_classifications?: string[]
}

export interface RuleMatchResult {
  matched_rule: EnrichmentRule | null
  template_id: string | null
  should_skip: boolean
}

export interface MatchTestRequest {
  file_path: string
  node_type?: string // @deprecated Use definition_type
  definition_type?: string // V2: semantic type for code definitions
}

/**
 * Get the effective type from an EnrichmentRule (prefers definition_type over node_type)
 */
export function getRuleDefinitionType(rule: EnrichmentRule): string | null {
  return rule.definition_type ?? rule.node_type
}

// Helper functions
export function getRuleTypeLabel(type: RuleType): string {
  switch (type) {
    case 'path':
      return 'Path Pattern'
    case 'node_type':
      return 'Node Type'
    case 'combined':
      return 'Combined'
    default:
      return type
  }
}

export function getActionTypeLabel(type: ActionType): string {
  switch (type) {
    case 'use_template':
      return 'Use Template'
    case 'skip':
      return 'Skip Enrichment'
    default:
      return type
  }
}

export function getRuleTypeColor(type: RuleType): string {
  switch (type) {
    case 'path':
      return 'bg-blue-100 text-blue-800'
    case 'node_type':
      return 'bg-purple-100 text-purple-800'
    case 'combined':
      return 'bg-green-100 text-green-800'
    default:
      return 'bg-gray-100 text-gray-800'
  }
}

export function getActionTypeColor(type: ActionType): string {
  switch (type) {
    case 'use_template':
      return 'bg-emerald-100 text-emerald-800'
    case 'skip':
      return 'bg-orange-100 text-orange-800'
    default:
      return 'bg-gray-100 text-gray-800'
  }
}
