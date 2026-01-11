// React Query hooks for Project Rules (YAML ast-grep rules management)

import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query'
import { projectRulesApi } from '@/services/api/project-rules'
import type {
  CreateProjectRuleRequest,
  UpdateProjectRuleRequest,
  TestProjectRuleRequest,
  ListProjectRulesQuery,
  ImportProjectRulesRequest,
  ToggleProjectRuleRequest,
} from '@/types/project-rule'

// Query keys
export const projectRuleKeys = {
  all: ['project-rules'] as const,
  lists: () => [...projectRuleKeys.all, 'list'] as const,
  list: (projectId: string, filters?: ListProjectRulesQuery) =>
    [...projectRuleKeys.lists(), projectId, filters] as const,
  grouped: (projectId: string) => [...projectRuleKeys.all, 'grouped', projectId] as const,
  details: () => [...projectRuleKeys.all, 'detail'] as const,
  detail: (projectId: string, ruleId: string) =>
    [...projectRuleKeys.details(), projectId, ruleId] as const,
  builtin: (language?: string) => [...projectRuleKeys.all, 'builtin', language] as const,
  builtinDetail: (language: string, ruleType: string) =>
    [...projectRuleKeys.all, 'builtin', language, ruleType] as const,
}

// ============================================================================
// PROJECT RULES HOOKS
// ============================================================================

/**
 * Get all project rules with optional filters
 */
export function useProjectRules(projectId: string, query?: ListProjectRulesQuery) {
  return useQuery({
    queryKey: projectRuleKeys.list(projectId, query),
    queryFn: () => projectRulesApi.list(projectId, query),
    enabled: !!projectId,
    staleTime: 2 * 60 * 1000, // 2 minutes
  })
}

/**
 * Get rules grouped by language and type
 */
export function useGroupedProjectRules(projectId: string) {
  return useQuery({
    queryKey: projectRuleKeys.grouped(projectId),
    queryFn: () => projectRulesApi.listGrouped(projectId),
    enabled: !!projectId,
    staleTime: 2 * 60 * 1000,
  })
}

/**
 * Get a single project rule
 */
export function useProjectRule(projectId: string, ruleId: string) {
  return useQuery({
    queryKey: projectRuleKeys.detail(projectId, ruleId),
    queryFn: () => projectRulesApi.get(projectId, ruleId),
    enabled: !!projectId && !!ruleId,
  })
}

/**
 * Create a new project rule
 */
export function useCreateProjectRule(projectId: string) {
  const queryClient = useQueryClient()

  return useMutation({
    mutationFn: (data: CreateProjectRuleRequest) =>
      projectRulesApi.create(projectId, data),
    onSuccess: () => {
      // Invalidate all rule lists for this project
      queryClient.invalidateQueries({
        queryKey: projectRuleKeys.list(projectId),
      })
      queryClient.invalidateQueries({
        queryKey: projectRuleKeys.grouped(projectId),
      })
    },
  })
}

/**
 * Update a project rule
 */
export function useUpdateProjectRule(projectId: string, ruleId: string) {
  const queryClient = useQueryClient()

  return useMutation({
    mutationFn: (data: UpdateProjectRuleRequest) =>
      projectRulesApi.update(projectId, ruleId, data),
    onSuccess: (updatedRule) => {
      // Update the cache for this specific rule
      queryClient.setQueryData(
        projectRuleKeys.detail(projectId, ruleId),
        updatedRule
      )
      // Invalidate lists
      queryClient.invalidateQueries({
        queryKey: projectRuleKeys.list(projectId),
      })
      queryClient.invalidateQueries({
        queryKey: projectRuleKeys.grouped(projectId),
      })
    },
  })
}

/**
 * Update a project rule (flexible version - takes ruleId at mutation time)
 */
export function useUpdateProjectRuleById(projectId: string) {
  const queryClient = useQueryClient()

  return useMutation({
    mutationFn: ({ ruleId, data }: { ruleId: string; data: UpdateProjectRuleRequest }) =>
      projectRulesApi.update(projectId, ruleId, data),
    onSuccess: (updatedRule, { ruleId }) => {
      // Update the cache for this specific rule
      queryClient.setQueryData(
        projectRuleKeys.detail(projectId, ruleId),
        updatedRule
      )
      // Invalidate lists
      queryClient.invalidateQueries({
        queryKey: projectRuleKeys.list(projectId),
      })
      queryClient.invalidateQueries({
        queryKey: projectRuleKeys.grouped(projectId),
      })
    },
  })
}

/**
 * Delete a project rule
 */
export function useDeleteProjectRule(projectId: string) {
  const queryClient = useQueryClient()

  return useMutation({
    mutationFn: (ruleId: string) => projectRulesApi.delete(projectId, ruleId),
    onSuccess: (_, ruleId) => {
      // Remove from cache
      queryClient.removeQueries({
        queryKey: projectRuleKeys.detail(projectId, ruleId),
      })
      // Invalidate lists
      queryClient.invalidateQueries({
        queryKey: projectRuleKeys.list(projectId),
      })
      queryClient.invalidateQueries({
        queryKey: projectRuleKeys.grouped(projectId),
      })
    },
  })
}

/**
 * Toggle a rule's enabled status
 */
export function useToggleProjectRule(projectId: string) {
  const queryClient = useQueryClient()

  return useMutation({
    mutationFn: ({ ruleId, data }: { ruleId: string; data: ToggleProjectRuleRequest }) =>
      projectRulesApi.toggle(projectId, ruleId, data),
    onSuccess: (updatedRule, { ruleId }) => {
      // Update cache
      queryClient.setQueryData(
        projectRuleKeys.detail(projectId, ruleId),
        updatedRule
      )
      // Invalidate lists
      queryClient.invalidateQueries({
        queryKey: projectRuleKeys.list(projectId),
      })
      queryClient.invalidateQueries({
        queryKey: projectRuleKeys.grouped(projectId),
      })
    },
  })
}

/**
 * Test a rule against sample code
 */
export function useTestProjectRule(projectId: string) {
  return useMutation({
    mutationFn: (data: TestProjectRuleRequest) =>
      projectRulesApi.test(projectId, data),
  })
}

/**
 * Validate YAML content
 */
export function useValidateYaml(projectId: string) {
  return useMutation({
    mutationFn: ({ yamlContent, language }: { yamlContent: string; language: string }) =>
      projectRulesApi.validate(projectId, yamlContent, language),
  })
}

/**
 * Import rules from YAML
 */
export function useImportProjectRules(projectId: string) {
  const queryClient = useQueryClient()

  return useMutation({
    mutationFn: (data: ImportProjectRulesRequest) =>
      projectRulesApi.import(projectId, data),
    onSuccess: () => {
      // Invalidate all rule queries for this project
      queryClient.invalidateQueries({
        queryKey: projectRuleKeys.list(projectId),
      })
      queryClient.invalidateQueries({
        queryKey: projectRuleKeys.grouped(projectId),
      })
    },
  })
}

/**
 * Export rules to YAML
 */
export function useExportProjectRules(projectId: string) {
  return useMutation({
    mutationFn: (language?: string) => projectRulesApi.export(projectId, language),
  })
}

// ============================================================================
// BUILTIN RULES HOOKS
// ============================================================================

/**
 * Get builtin rules (read-only reference)
 */
export function useBuiltinRules(language?: string) {
  return useQuery({
    queryKey: projectRuleKeys.builtin(language),
    queryFn: () => projectRulesApi.listBuiltin(language),
    staleTime: 30 * 60 * 1000, // 30 minutes (builtin rules don't change)
  })
}

/**
 * Get a specific builtin rule
 */
export function useBuiltinRule(language: string, ruleType: string) {
  return useQuery({
    queryKey: projectRuleKeys.builtinDetail(language, ruleType),
    queryFn: () => projectRulesApi.getBuiltin(language, ruleType),
    enabled: !!language && !!ruleType,
    staleTime: 30 * 60 * 1000,
  })
}
