// P7-032: System Prompts API service
import { apiClient } from '@/lib/api'
import type {
  SystemPrompt,
  CreateSystemPromptRequest,
  UpdateSystemPromptRequest,
  SystemPromptTemplateInfo,
  SystemPromptTemplate,
  CreateFromTemplateRequest,
  SystemPromptVersionInfo,
  GeneratePromptRequest,
  GeneratedPromptResponse,
  StalenessReport,
} from '@/types/system-prompt'

interface ApiResponse<T> {
  success: boolean
  data: T
  message?: string
}

export const systemPromptsApi = {
  // Get the active system prompt for a project
  async getActive(projectId: string): Promise<SystemPrompt | null> {
    const response = await apiClient.get<ApiResponse<SystemPrompt | null>>(
      `/projects/${projectId}/system-prompt`
    )
    return response.data.data
  },

  // Get a specific prompt by ID
  async getById(projectId: string, promptId: string): Promise<SystemPrompt> {
    const response = await apiClient.get<ApiResponse<SystemPrompt>>(
      `/projects/${projectId}/system-prompt/${promptId}`
    )
    return response.data.data
  },

  // Create a new system prompt
  async create(projectId: string, data: CreateSystemPromptRequest): Promise<SystemPrompt> {
    const response = await apiClient.post<ApiResponse<SystemPrompt>>(
      `/projects/${projectId}/system-prompt`,
      data
    )
    return response.data.data
  },

  // Update a system prompt
  async update(
    projectId: string,
    promptId: string,
    data: UpdateSystemPromptRequest
  ): Promise<SystemPrompt> {
    const response = await apiClient.put<ApiResponse<SystemPrompt>>(
      `/projects/${projectId}/system-prompt/${promptId}`,
      data
    )
    return response.data.data
  },

  // Delete a system prompt
  async delete(projectId: string, promptId: string): Promise<void> {
    await apiClient.delete(`/projects/${projectId}/system-prompt/${promptId}`)
  },

  // List all versions for a project
  async listVersions(projectId: string): Promise<SystemPromptVersionInfo[]> {
    const response = await apiClient.get<ApiResponse<{ versions: SystemPromptVersionInfo[]; count: number }>>(
      `/projects/${projectId}/system-prompt/versions`
    )
    return response.data.data.versions
  },

  // Activate a specific version
  async activateVersion(projectId: string, promptId: string): Promise<SystemPrompt> {
    const response = await apiClient.post<ApiResponse<SystemPrompt>>(
      `/projects/${projectId}/system-prompt/${promptId}/activate`
    )
    return response.data.data
  },

  // List available templates (no project context needed)
  async listTemplates(): Promise<SystemPromptTemplateInfo[]> {
    const response = await apiClient.get<ApiResponse<{ templates: SystemPromptTemplateInfo[]; count: number }>>(
      '/system-prompt/templates'
    )
    return response.data.data.templates
  },

  // Get a template by ID
  async getTemplate(templateId: string): Promise<SystemPromptTemplate> {
    const response = await apiClient.get<ApiResponse<SystemPromptTemplate>>(
      `/system-prompt/templates/${templateId}`
    )
    return response.data.data
  },

  // Create prompt from template
  async createFromTemplate(
    projectId: string,
    data: CreateFromTemplateRequest
  ): Promise<SystemPrompt> {
    const response = await apiClient.post<ApiResponse<SystemPrompt>>(
      `/projects/${projectId}/system-prompt/from-template`,
      data
    )
    return response.data.data
  },

  // Generate prompt using LLM (P5-023)
  async generatePrompt(
    projectId: string,
    data: GeneratePromptRequest
  ): Promise<GeneratedPromptResponse> {
    const response = await apiClient.post<ApiResponse<GeneratedPromptResponse>>(
      `/projects/${projectId}/system-prompt/generate`,
      data
    )
    return response.data.data
  },

  // Check staleness (P5-025)
  async checkStaleness(projectId: string): Promise<StalenessReport> {
    const response = await apiClient.get<ApiResponse<StalenessReport>>(
      `/projects/${projectId}/system-prompt/staleness`
    )
    return response.data.data
  },
}

export default systemPromptsApi
