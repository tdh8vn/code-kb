// P9-028: Dynamic Node Types API Service

import { apiClient } from '@/lib/api'
import type {
  DynamicNodeType,
  CreateDynamicNodeTypeRequest,
  UpdateDynamicNodeTypeRequest,
  ListDynamicNodeTypesQuery,
  PreviewMatchesRequest,
  PreviewMatchesResponse,
} from '@/types/dynamic-node-type'

interface ListTypesResponse {
  types: DynamicNodeType[]
  total: number
}

interface TypeResponse {
  type: DynamicNodeType
}

interface DeleteAllResponse {
  deleted_count: number
}

export const dynamicNodeTypesApi = {
  /**
   * List all dynamic node types for a project
   */
  async list(projectId: string, query?: ListDynamicNodeTypesQuery): Promise<DynamicNodeType[]> {
    const params = new URLSearchParams()
    if (query?.is_active !== undefined) params.append('is_active', String(query.is_active))
    if (query?.target_node_type) params.append('target_node_type', query.target_node_type)

    const queryString = params.toString()
    const url = `/projects/${projectId}/dynamic-node-types${queryString ? `?${queryString}` : ''}`

    const response = await apiClient.get<ListTypesResponse>(url)
    return response.data.types
  },

  /**
   * Get a single dynamic node type by ID
   */
  async get(projectId: string, typeId: string): Promise<DynamicNodeType> {
    const response = await apiClient.get<TypeResponse>(
      `/projects/${projectId}/dynamic-node-types/${typeId}`
    )
    return response.data.type
  },

  /**
   * Create a new dynamic node type
   */
  async create(projectId: string, data: CreateDynamicNodeTypeRequest): Promise<DynamicNodeType> {
    const response = await apiClient.post<TypeResponse>(
      `/projects/${projectId}/dynamic-node-types`,
      data
    )
    return response.data.type
  },

  /**
   * Update an existing dynamic node type
   */
  async update(
    projectId: string,
    typeId: string,
    data: UpdateDynamicNodeTypeRequest
  ): Promise<DynamicNodeType> {
    const response = await apiClient.put<TypeResponse>(
      `/projects/${projectId}/dynamic-node-types/${typeId}`,
      data
    )
    return response.data.type
  },

  /**
   * Delete a dynamic node type
   */
  async delete(projectId: string, typeId: string): Promise<void> {
    await apiClient.delete(`/projects/${projectId}/dynamic-node-types/${typeId}`)
  },

  /**
   * Delete all dynamic node types for a project
   */
  async deleteAll(projectId: string): Promise<number> {
    const response = await apiClient.delete<DeleteAllResponse>(
      `/projects/${projectId}/dynamic-node-types`
    )
    return response.data.deleted_count
  },

  /**
   * Toggle the active status of a dynamic node type
   */
  async toggle(projectId: string, typeId: string): Promise<DynamicNodeType> {
    const response = await apiClient.post<TypeResponse>(
      `/projects/${projectId}/dynamic-node-types/${typeId}/toggle`
    )
    return response.data.type
  },

  /**
   * Preview which files match given patterns
   */
  async previewMatches(
    projectId: string,
    data: PreviewMatchesRequest
  ): Promise<PreviewMatchesResponse> {
    const response = await apiClient.post<PreviewMatchesResponse>(
      `/projects/${projectId}/dynamic-node-types/preview`,
      data
    )
    return response.data
  },
}
