import { apiClient } from '@/lib/api'

// Types
export interface ProjectToken {
  id: string
  project_id: string
  name: string
  token_value: string | null  // Full token value for display
  created_by: string
  created_at: string
  expires_at: string | null
  last_used_at: string | null
  is_active: boolean
}

export interface CreateTokenRequest {
  name: string
  expires_in_days?: number
}

export interface CreateTokenResponse {
  id: string
  project_id: string
  name: string
  token: string  // The actual token value - only returned once on creation
  expires_at: string | null
  created_at: string
}

export interface TokenListResponse {
  tokens: ProjectToken[]
}

// API client
export const mcpTokensApi = {
  // Create a new project token
  create: async (projectId: string, data: CreateTokenRequest): Promise<CreateTokenResponse> => {
    const response = await apiClient.post<CreateTokenResponse>(`/projects/${projectId}/tokens`, data)
    return response.data
  },

  // List all tokens for a project
  list: async (projectId: string): Promise<ProjectToken[]> => {
    const response = await apiClient.get<ProjectToken[]>(`/projects/${projectId}/tokens`)
    return response.data
  },

  // Revoke a token
  revoke: async (projectId: string, tokenId: string): Promise<void> => {
    await apiClient.delete(`/projects/${projectId}/tokens/${tokenId}`)
  },
}
