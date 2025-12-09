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
