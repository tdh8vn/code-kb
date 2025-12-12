import { apiClient } from '@/lib/api'
import type {
  Project,
  ProjectConfig,
  IndexingJob,
  CostEstimate,
  IndexPlan,
  CreateProjectRequest,
  UpdateProjectRequest,
  UpdateProjectConfigRequest,
  GitCloneRequest,
  StartIndexingRequest,
  ProjectsResponse,
  ProjectResponse,
  IndexingJobResponse,
  CostEstimateResponse,
} from '@/types/project'

export const projectsApi = {
  // List all projects for current user
  getAll: async (): Promise<Project[]> => {
    const response = await apiClient.get<ProjectsResponse>('/projects')
    return response.data.projects
  },

  // Get single project with config and latest job
  getById: async (id: string): Promise<ProjectResponse> => {
    const response = await apiClient.get<ProjectResponse>(`/projects/${id}`)
    return response.data
  },

  // Create new project
  create: async (data: CreateProjectRequest): Promise<Project> => {
    const response = await apiClient.post<{ project: Project }>('/projects', data)
    return response.data.project
  },

  // Update project
  update: async (id: string, data: UpdateProjectRequest): Promise<Project> => {
    const response = await apiClient.put<{ project: Project }>(`/projects/${id}`, data)
    return response.data.project
  },

  // Delete project
  delete: async (id: string): Promise<void> => {
    await apiClient.delete(`/projects/${id}`)
  },

  // Get project config
  getConfig: async (id: string): Promise<ProjectConfig> => {
    const response = await apiClient.get<{ config: ProjectConfig }>(`/projects/${id}/config`)
    return response.data.config
  },

  // Update project config
  updateConfig: async (id: string, data: UpdateProjectConfigRequest): Promise<ProjectConfig> => {
    const response = await apiClient.put<{ config: ProjectConfig }>(`/projects/${id}/config`, data)
    return response.data.config
  },

  // Upload source code (ZIP/tar.gz)
  uploadSource: async (id: string, file: File, onProgress?: (progress: number) => void): Promise<void> => {
    const formData = new FormData()
    formData.append('file', file)

    await apiClient.post(`/projects/${id}/upload`, formData, {
      headers: {
        'Content-Type': 'multipart/form-data',
      },
      onUploadProgress: (progressEvent) => {
        if (onProgress && progressEvent.total) {
          const progress = Math.round((progressEvent.loaded * 100) / progressEvent.total)
          onProgress(progress)
        }
      },
    })
  },

  // Clone from Git repository
  cloneFromGit: async (id: string, data: GitCloneRequest): Promise<void> => {
    await apiClient.post(`/projects/${id}/upload/git`, data)
  },

  // Get cost estimate before indexing
  getCostEstimate: async (id: string): Promise<CostEstimate> => {
    const response = await apiClient.get<CostEstimateResponse>(`/projects/${id}/index/estimate`)
    return response.data.estimate
  },

  // Start indexing
  startIndexing: async (id: string, options?: StartIndexingRequest): Promise<IndexingJob> => {
    const response = await apiClient.post<IndexingJobResponse>(`/projects/${id}/index`, options || {})
    return response.data.job
  },

  // Get current indexing job status
  getIndexingStatus: async (id: string): Promise<IndexingJob | null> => {
    const response = await apiClient.get<{ job: IndexingJob | null }>(`/projects/${id}/indexing/status`)
    return response.data.job
  },

  // Cancel indexing job
  cancelIndexing: async (id: string): Promise<void> => {
    await apiClient.post(`/projects/${id}/indexing/cancel`)
  },

  // List project files
  listFiles: async (id: string, path?: string): Promise<string[]> => {
    const response = await apiClient.get<{ files: string[] }>(`/projects/${id}/files`, {
      params: { path },
    })
    return response.data.files
  },

  // Get index plan (file tree with processor assignments)
  getIndexPlan: async (id: string): Promise<IndexPlan> => {
    const response = await apiClient.get<IndexPlan>(`/projects/${id}/index-plan`)
    return response.data
  },

  // Get enrichment plan for project
  getEnrichmentPlan: async (id: string) => {
    const response = await apiClient.get(`/projects/${id}/enrichment-plan`)
    return response.data.data
  },

  // Get enrichment templates for project
  getEnrichmentTemplates: async (id: string): Promise<Array<{ id: string; template_name: string; entity_type: string }>> => {
    try {
      const response = await apiClient.get<{ templates: Array<{ id: string; template_name: string; entity_type: string }> }>(
        `/projects/${id}/enrichment-templates`
      )
      return response.data.templates
    } catch {
      // Return empty array if templates endpoint doesn't exist
      return []
    }
  },

  // Start enrichment process (standalone enrichment, separate from indexing)
  // DEPRECATED: Use startEnrichmentJob for background processing
  startEnrichment: async (id: string, options?: EnrichmentRequest): Promise<EnrichmentResponse> => {
    const response = await apiClient.post<EnrichmentResponse>(`/projects/${id}/enrich`, options || {})
    return response.data
  },

  // ==========================================================================
  // Background Enrichment Job API (P9-035 Enhancement)
  // ==========================================================================

  // Start enrichment as a background job (like indexing)
  startEnrichmentJob: async (id: string, options?: StartEnrichmentJobRequest): Promise<IndexingJob> => {
    const response = await apiClient.post<IndexingJobResponse>(`/projects/${id}/enrichment/start`, options || {})
    return response.data.job
  },

  // Get current enrichment job status (alias for indexing status)
  getEnrichmentStatus: async (id: string): Promise<IndexingJob | null> => {
    const response = await apiClient.get<{ job: IndexingJob | null }>(`/projects/${id}/enrichment/status`)
    return response.data.job
  },

  // Cancel enrichment job
  cancelEnrichmentJob: async (id: string): Promise<void> => {
    await apiClient.post(`/projects/${id}/enrichment/cancel`)
  },
}

// ==========================================================================
// Request/Response Types
// ==========================================================================

// Request type for standalone enrichment (synchronous - deprecated)
export interface EnrichmentRequest {
  entity_types?: string[]
  only_unenriched?: boolean
  max_entities?: number
  max_cost?: number
  batch_size?: number
}

// Response type for synchronous enrichment (deprecated)
export interface EnrichmentResponse {
  success: boolean
  job_id: string
  message: string
  stats: {
    entities_processed: number
    entities_enriched: number
    entities_skipped: number
    errors: number
    cost_spent: number
  }
}

// Request type for background enrichment job
export interface StartEnrichmentJobRequest {
  /** Entity types to enrich (Class, Method, Module). Empty = all */
  entity_types?: string[]
  /** Only enrich entities that haven't been enriched yet */
  only_unenriched?: boolean
  /** Maximum cost limit in USD */
  max_cost?: number
  /** Batch size for enrichment requests */
  batch_size?: number
  /** Enable embedding generation after enrichment */
  enable_embedding?: boolean
}
