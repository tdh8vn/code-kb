// Project Rules API Service for YAML ast-grep rules management

import { apiClient } from '@/lib/api'
import type {
  ProjectRule,
  CreateProjectRuleRequest,
  UpdateProjectRuleRequest,
  TestProjectRuleRequest,
  TestProjectRuleResponse,
  ListProjectRulesQuery,
  GroupedRulesResponse,
  ImportProjectRulesRequest,
  ImportProjectRulesResult,
  ValidationResult,
  BuiltinRuleInfo,
  ToggleProjectRuleRequest,
} from '@/types/project-rule'

interface ListRulesResponse {
  rules: ProjectRule[]
  total: number
}

interface RuleResponse {
  rule: ProjectRule
  message?: string
}

interface BuiltinRulesResponse {
  rules: BuiltinRuleInfo[]
  total: number
}

interface BuiltinRuleResponse {
  rule: BuiltinRuleInfo
}

interface ImportResponse {
  result: ImportProjectRulesResult
  message: string
}

export const projectRulesApi = {
  /**
   * List all project rules with optional filters
   */
  async list(projectId: string, query?: ListProjectRulesQuery): Promise<ProjectRule[]> {
    const params = new URLSearchParams()
    if (query?.language) params.append('language', query.language)
    if (query?.rule_type) params.append('rule_type', query.rule_type)
    if (query?.is_enabled !== undefined) params.append('is_enabled', String(query.is_enabled))

    const queryString = params.toString()
    const url = `/projects/${projectId}/rules${queryString ? `?${queryString}` : ''}`

    const response = await apiClient.get<ListRulesResponse>(url)
    return response.data.rules
  },

  /**
   * List rules grouped by language and type
   */
  async listGrouped(projectId: string): Promise<GroupedRulesResponse> {
    const response = await apiClient.get<GroupedRulesResponse>(
      `/projects/${projectId}/rules/grouped`
    )
    return response.data
  },

  /**
   * Get a single project rule by ID
   */
  async get(projectId: string, ruleId: string): Promise<ProjectRule> {
    const response = await apiClient.get<RuleResponse>(
      `/projects/${projectId}/rules/${ruleId}`
    )
    return response.data.rule
  },

  /**
   * Create a new project rule
   */
  async create(projectId: string, data: CreateProjectRuleRequest): Promise<ProjectRule> {
    const response = await apiClient.post<RuleResponse>(
      `/projects/${projectId}/rules`,
      data
    )
    return response.data.rule
  },

  /**
   * Update an existing project rule
   */
  async update(
    projectId: string,
    ruleId: string,
    data: UpdateProjectRuleRequest
  ): Promise<ProjectRule> {
    const response = await apiClient.put<RuleResponse>(
      `/projects/${projectId}/rules/${ruleId}`,
      data
    )
    return response.data.rule
  },

  /**
   * Delete a project rule
   */
  async delete(projectId: string, ruleId: string): Promise<void> {
    await apiClient.delete(`/projects/${projectId}/rules/${ruleId}`)
  },

  /**
   * Toggle a rule's enabled status
   */
  async toggle(
    projectId: string,
    ruleId: string,
    data: ToggleProjectRuleRequest
  ): Promise<ProjectRule> {
    const response = await apiClient.patch<RuleResponse>(
      `/projects/${projectId}/rules/${ruleId}/toggle`,
      data
    )
    return response.data.rule
  },

  /**
   * Test a rule against sample code
   */
  async test(projectId: string, data: TestProjectRuleRequest): Promise<TestProjectRuleResponse> {
    const response = await apiClient.post<TestProjectRuleResponse>(
      `/projects/${projectId}/rules/test`,
      data
    )
    return response.data
  },

  /**
   * Validate YAML content
   */
  async validate(
    projectId: string,
    yamlContent: string,
    language: string
  ): Promise<ValidationResult> {
    const response = await apiClient.post<ValidationResult>(
      `/projects/${projectId}/rules/validate`,
      { yaml_content: yamlContent, language }
    )
    return response.data
  },

  /**
   * Import rules from YAML content
   */
  async import(
    projectId: string,
    data: ImportProjectRulesRequest
  ): Promise<ImportProjectRulesResult> {
    const response = await apiClient.post<ImportResponse>(
      `/projects/${projectId}/rules/import`,
      data
    )
    return response.data.result
  },

  /**
   * Export rules to YAML format
   */
  async export(projectId: string, language?: string): Promise<string> {
    const params = language ? `?language=${language}` : ''
    const response = await apiClient.get<string>(
      `/projects/${projectId}/rules/export${params}`,
      { responseType: 'text' as any }
    )
    return response.data
  },

  /**
   * List builtin rules (read-only reference)
   */
  async listBuiltin(language?: string): Promise<BuiltinRuleInfo[]> {
    const params = language ? `?language=${language}` : ''
    const response = await apiClient.get<BuiltinRulesResponse>(
      `/rules/builtin${params}`
    )
    return response.data.rules
  },

  /**
   * Get a specific builtin rule
   */
  async getBuiltin(language: string, ruleType: string): Promise<BuiltinRuleInfo> {
    const response = await apiClient.get<BuiltinRuleResponse>(
      `/rules/builtin/${language}/${ruleType}`
    )
    return response.data.rule
  },
}
