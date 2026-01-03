// P9-020: Enrichment Rules API Service

import { apiClient } from '@/lib/api'
import type {
  EnrichmentRule,
  CreateEnrichmentRuleRequest,
  UpdateEnrichmentRuleRequest,
  ListRulesQuery,
  RuleMatchResult,
  MatchTestRequest,
} from '@/types/enrichment-rule'

interface ListRulesResponse {
  rules: EnrichmentRule[]
  total: number
}

interface RuleResponse {
  rule: EnrichmentRule
}

interface MatchResponse {
  result: RuleMatchResult
}

interface DeleteAllResponse {
  deleted_count: number
}

export const enrichmentRulesApi = {
  /**
   * List all enrichment rules for a project
   */
  async list(projectId: string, query?: ListRulesQuery): Promise<EnrichmentRule[]> {
    const params = new URLSearchParams()
    if (query?.rule_type) params.append('rule_type', query.rule_type)
    if (query?.is_active !== undefined) params.append('is_active', String(query.is_active))
    // V2: Prefer definition_type over node_type
    if (query?.definition_type) {
      params.append('definition_type', query.definition_type)
    } else if (query?.node_type) {
      params.append('node_type', query.node_type)
    }
    // P9-040: Add node_classifications filter (comma-separated)
    if (query?.node_classifications && query.node_classifications.length > 0) {
      params.append('node_classifications', query.node_classifications.join(','))
    }

    const queryString = params.toString()
    const url = `/projects/${projectId}/enrichment-rules${queryString ? `?${queryString}` : ''}`

    const response = await apiClient.get<ListRulesResponse>(url)
    return response.data.rules
  },

  /**
   * Get a single enrichment rule by ID
   */
  async get(projectId: string, ruleId: string): Promise<EnrichmentRule> {
    const response = await apiClient.get<RuleResponse>(
      `/projects/${projectId}/enrichment-rules/${ruleId}`
    )
    return response.data.rule
  },

  /**
   * Create a new enrichment rule
   */
  async create(projectId: string, data: CreateEnrichmentRuleRequest): Promise<EnrichmentRule> {
    const response = await apiClient.post<RuleResponse>(
      `/projects/${projectId}/enrichment-rules`,
      data
    )
    return response.data.rule
  },

  /**
   * Update an existing enrichment rule
   */
  async update(
    projectId: string,
    ruleId: string,
    data: UpdateEnrichmentRuleRequest
  ): Promise<EnrichmentRule> {
    const response = await apiClient.put<RuleResponse>(
      `/projects/${projectId}/enrichment-rules/${ruleId}`,
      data
    )
    return response.data.rule
  },

  /**
   * Delete an enrichment rule
   */
  async delete(projectId: string, ruleId: string): Promise<void> {
    await apiClient.delete(`/projects/${projectId}/enrichment-rules/${ruleId}`)
  },

  /**
   * Delete all enrichment rules for a project
   */
  async deleteAll(projectId: string): Promise<number> {
    const response = await apiClient.delete<DeleteAllResponse>(
      `/projects/${projectId}/enrichment-rules`
    )
    return response.data.deleted_count
  },

  /**
   * Toggle the active status of a rule
   */
  async toggle(projectId: string, ruleId: string): Promise<EnrichmentRule> {
    const response = await apiClient.post<RuleResponse>(
      `/projects/${projectId}/enrichment-rules/${ruleId}/toggle`
    )
    return response.data.rule
  },

  /**
   * Test which rule would match for a given file path and node type
   */
  async testMatch(projectId: string, data: MatchTestRequest): Promise<RuleMatchResult> {
    const response = await apiClient.post<MatchResponse>(
      `/projects/${projectId}/enrichment-rules/match`,
      data
    )
    return response.data.result
  },

  /**
   * Preview which files/entities would match a given pattern (P9-021)
   */
  async previewMatches(
    projectId: string,
    data: {
      path_pattern?: string
      node_type?: string // @deprecated Use definition_type
      definition_type?: string // V2: semantic type filter
      node_classifications?: string[] // P9-040: Changed to array
      limit?: number
    }
  ): Promise<{
    total_matches: number
    sample_paths: string[]
    sample_entities: Array<{
      qualified_name: string
      node_type: string // @deprecated Use definition_type
      definition_type?: string // V2: semantic type
      node_classifications?: string[] // P9-040: Changed to array
      file_path: string
    }>
  }> {
    // V2: Prefer definition_type over node_type
    const requestData = {
      ...data,
      definition_type: data.definition_type ?? data.node_type,
    }
    const response = await apiClient.post(
      `/projects/${projectId}/enrichment-rules/preview`,
      requestData
    )
    return response.data
  },

  /**
   * Get AI-suggested enrichment rules based on project structure (P9-022)
   */
  async suggestRules(
    projectId: string,
    data?: {
      focus_patterns?: string[]
      max_suggestions?: number
    }
  ): Promise<{
    suggestions: Array<{
      rule_name: string
      description: string
      rule_type: string
      path_pattern?: string
      node_type?: string // @deprecated Use definition_type
      definition_type?: string // V2: semantic type
      node_classifications?: string[] // P9-040: Changed to array
      action_type: string
      reasoning: string
      estimated_matches: number
      sample_files: string[]
    }>
    project_summary: {
      total_files: number
      files_by_extension: Record<string, number>
      node_types: string[] // Legacy: consider renaming to definition_types
      common_directories: string[]
    }
  }> {
    const response = await apiClient.post(
      `/projects/${projectId}/enrichment-rules/suggest`,
      data || {}
    )
    return response.data
  },
}
