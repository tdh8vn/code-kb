import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query'
import { projectsApi } from '@/services/api/projects'
import type {
  CreateProjectRequest,
  UpdateProjectRequest,
  UpdateProjectConfigRequest,
  GitCloneRequest,
  StartIndexingRequest,
} from '@/types/project'

// Query keys
export const projectKeys = {
  all: ['projects'] as const,
  lists: () => [...projectKeys.all, 'list'] as const,
  list: (filters?: Record<string, unknown>) => [...projectKeys.lists(), filters] as const,
  details: () => [...projectKeys.all, 'detail'] as const,
  detail: (id: string) => [...projectKeys.details(), id] as const,
  config: (id: string) => [...projectKeys.detail(id), 'config'] as const,
  indexing: (id: string) => [...projectKeys.detail(id), 'indexing'] as const,
  estimate: (id: string) => [...projectKeys.detail(id), 'estimate'] as const,
  files: (id: string, path?: string) => [...projectKeys.detail(id), 'files', path] as const,
  indexPlan: (id: string) => [...projectKeys.detail(id), 'index-plan'] as const,
  enrichmentPlan: (id: string) => [...projectKeys.detail(id), 'enrichment-plan'] as const,
}

// Get all projects
export function useProjects() {
  return useQuery({
    queryKey: projectKeys.lists(),
    queryFn: projectsApi.getAll,
    staleTime: 5 * 60 * 1000, // 5 minutes
  })
}

// Get single project
export function useProject(id: string) {
  return useQuery({
    queryKey: projectKeys.detail(id),
    queryFn: () => projectsApi.getById(id),
    enabled: !!id,
  })
}

// Get project config
export function useProjectConfig(id: string) {
  return useQuery({
    queryKey: projectKeys.config(id),
    queryFn: () => projectsApi.getConfig(id),
    enabled: !!id,
  })
}

// Get indexing status
export function useIndexingStatus(id: string, enabled = true) {
  return useQuery({
    queryKey: projectKeys.indexing(id),
    queryFn: () => projectsApi.getIndexingStatus(id),
    enabled: !!id && enabled,
    refetchInterval: (query) => {
      // Poll every 2 seconds if job is running
      const data = query.state.data
      if (data && ['queued', 'running', 'parsing', 'enriching', 'embedding', 'finalizing'].includes(data.status)) {
        return 2000
      }
      return false
    },
  })
}

// Get cost estimate
export function useCostEstimate(id: string, enabled = true) {
  return useQuery({
    queryKey: projectKeys.estimate(id),
    queryFn: () => projectsApi.getCostEstimate(id),
    enabled: !!id && enabled,
  })
}

// Get project files
export function useProjectFiles(id: string, path?: string) {
  return useQuery({
    queryKey: projectKeys.files(id, path),
    queryFn: () => projectsApi.listFiles(id, path),
    enabled: !!id,
  })
}

// Get index plan (file tree with processor assignments)
export function useIndexPlan(id: string, enabled = true) {
  return useQuery({
    queryKey: projectKeys.indexPlan(id),
    queryFn: () => projectsApi.getIndexPlan(id),
    enabled: !!id && enabled,
    staleTime: 10 * 60 * 1000, // 10 minutes - plan doesn't change often
  })
}

// Create project mutation
export function useCreateProject() {
  const queryClient = useQueryClient()

  return useMutation({
    mutationFn: (data: CreateProjectRequest) => projectsApi.create(data),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: projectKeys.lists() })
    },
  })
}

// Update project mutation
export function useUpdateProject() {
  const queryClient = useQueryClient()

  return useMutation({
    mutationFn: ({ id, data }: { id: string; data: UpdateProjectRequest }) =>
      projectsApi.update(id, data),
    onSuccess: (_, { id }) => {
      queryClient.invalidateQueries({ queryKey: projectKeys.detail(id) })
      queryClient.invalidateQueries({ queryKey: projectKeys.lists() })
    },
  })
}

// Delete project mutation
export function useDeleteProject() {
  const queryClient = useQueryClient()

  return useMutation({
    mutationFn: (id: string) => projectsApi.delete(id),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: projectKeys.lists() })
    },
  })
}

// Update project config mutation
export function useUpdateProjectConfig() {
  const queryClient = useQueryClient()

  return useMutation({
    mutationFn: ({ id, data }: { id: string; data: UpdateProjectConfigRequest }) =>
      projectsApi.updateConfig(id, data),
    onSuccess: (_, { id }) => {
      queryClient.invalidateQueries({ queryKey: projectKeys.config(id) })
      queryClient.invalidateQueries({ queryKey: projectKeys.detail(id) })
    },
  })
}

// Upload source mutation
export function useUploadSource() {
  const queryClient = useQueryClient()

  return useMutation({
    mutationFn: ({ id, file, onProgress }: { id: string; file: File; onProgress?: (progress: number) => void }) =>
      projectsApi.uploadSource(id, file, onProgress),
    onSuccess: (_, { id }) => {
      queryClient.invalidateQueries({ queryKey: projectKeys.detail(id) })
      queryClient.invalidateQueries({ queryKey: projectKeys.lists() })
    },
  })
}

// Git clone mutation
export function useGitClone() {
  const queryClient = useQueryClient()

  return useMutation({
    mutationFn: ({ id, data }: { id: string; data: GitCloneRequest }) =>
      projectsApi.cloneFromGit(id, data),
    onSuccess: (_, { id }) => {
      queryClient.invalidateQueries({ queryKey: projectKeys.detail(id) })
      queryClient.invalidateQueries({ queryKey: projectKeys.lists() })
    },
  })
}

// Start indexing mutation
export function useStartIndexing() {
  const queryClient = useQueryClient()

  return useMutation({
    mutationFn: ({ id, options }: { id: string; options?: StartIndexingRequest }) =>
      projectsApi.startIndexing(id, options),
    onSuccess: (_, { id }) => {
      queryClient.invalidateQueries({ queryKey: projectKeys.detail(id) })
      queryClient.invalidateQueries({ queryKey: projectKeys.indexing(id) })
      queryClient.invalidateQueries({ queryKey: projectKeys.lists() })
    },
  })
}

// Cancel indexing mutation
export function useCancelIndexing() {
  const queryClient = useQueryClient()

  return useMutation({
    mutationFn: (id: string) => projectsApi.cancelIndexing(id),
    onSuccess: (_, id) => {
      queryClient.invalidateQueries({ queryKey: projectKeys.indexing(id) })
      queryClient.invalidateQueries({ queryKey: projectKeys.detail(id) })
    },
  })
}

// Get enrichment plan
export function useEnrichmentPlan(projectId: string, enabled = true) {
  return useQuery({
    queryKey: projectKeys.enrichmentPlan(projectId),
    queryFn: () => projectsApi.getEnrichmentPlan(projectId),
    enabled: !!projectId && enabled,
    staleTime: 5 * 60 * 1000, // 5 minutes
  })
}

// Hook to start enrichment (standalone enrichment, separate from indexing)
// DEPRECATED: Use useStartEnrichmentJob for background processing
export function useStartEnrichment() {
  const queryClient = useQueryClient()

  return useMutation({
    mutationFn: (data: {
      id: string
      options?: {
        entity_types?: string[]
        only_unenriched?: boolean
        max_entities?: number
        max_cost?: number
        batch_size?: number
      }
    }) => projectsApi.startEnrichment(data.id, data.options),
    onSuccess: (_, variables) => {
      // Invalidate enrichment plan query to refresh data
      queryClient.invalidateQueries({
        queryKey: projectKeys.enrichmentPlan(variables.id)
      })
      // Invalidate project status
      queryClient.invalidateQueries({
        queryKey: projectKeys.detail(variables.id)
      })
      queryClient.invalidateQueries({
        queryKey: projectKeys.indexing(variables.id)
      })
    },
  })
}

// ==========================================================================
// Background Enrichment Job Hooks (P9-035 Enhancement)
// ==========================================================================

// Hook to start enrichment as a background job
export function useStartEnrichmentJob() {
  const queryClient = useQueryClient()

  return useMutation({
    mutationFn: (data: {
      id: string
      options?: {
        entity_types?: string[]
        only_unenriched?: boolean
        max_cost?: number
        batch_size?: number
        enable_embedding?: boolean
      }
    }) => projectsApi.startEnrichmentJob(data.id, data.options),
    onSuccess: (_, variables) => {
      // Invalidate project status and job queries
      queryClient.invalidateQueries({
        queryKey: projectKeys.detail(variables.id)
      })
      queryClient.invalidateQueries({
        queryKey: projectKeys.indexing(variables.id)
      })
      queryClient.invalidateQueries({
        queryKey: projectKeys.lists()
      })
    },
  })
}

// Hook to get enrichment job status (uses same polling as indexing)
export function useEnrichmentStatus(id: string, enabled = true) {
  return useQuery({
    queryKey: [...projectKeys.detail(id), 'enrichment'] as const,
    queryFn: () => projectsApi.getEnrichmentStatus(id),
    enabled: !!id && enabled,
    refetchInterval: (query) => {
      // Poll every 2 seconds if job is running
      const data = query.state.data
      if (data && ['queued', 'running', 'enriching', 'embedding', 'finalizing'].includes(data.status)) {
        return 2000
      }
      return false
    },
  })
}

// Hook to cancel enrichment job
export function useCancelEnrichmentJob() {
  const queryClient = useQueryClient()

  return useMutation({
    mutationFn: (id: string) => projectsApi.cancelEnrichmentJob(id),
    onSuccess: (_, id) => {
      queryClient.invalidateQueries({
        queryKey: projectKeys.detail(id)
      })
      queryClient.invalidateQueries({
        queryKey: projectKeys.indexing(id)
      })
    },
  })
}
