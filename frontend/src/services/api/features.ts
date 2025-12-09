// P7-029, P9-008: Features API service
import { apiClient } from '@/lib/api'
import type {
  Feature,
  FeatureListResponse,
  CreateFeatureRequest,
  UpdateFeatureRequest,
  FeatureAssignment,
  AssignFeatureRequest,
  FeatureClusteringReport,
  UnassignedEntity,
  BulkImportFeaturesRequest,
  BulkImportFeaturesResponse,
} from '@/types/feature'

interface ApiResponse<T> {
  success: boolean
  data: T
  message?: string
}

export const featuresApi = {
  // List all features for a project
  async list(projectId: string): Promise<FeatureListResponse> {
    const response = await apiClient.get<FeatureListResponse>(
      `/projects/${projectId}/features`
    )
    return response.data
  },

  // Get a single feature by code
  async getByCode(projectId: string, featureCode: string): Promise<Feature> {
    const response = await apiClient.get<ApiResponse<Feature>>(
      `/projects/${projectId}/features/${featureCode}`
    )
    return response.data.data
  },

  // Create a new feature
  async create(projectId: string, data: CreateFeatureRequest): Promise<Feature> {
    const response = await apiClient.post<ApiResponse<Feature>>(
      `/projects/${projectId}/features`,
      data
    )
    return response.data.data
  },

  // Update a feature
  async update(
    projectId: string,
    featureCode: string,
    data: UpdateFeatureRequest
  ): Promise<Feature> {
    const response = await apiClient.put<ApiResponse<Feature>>(
      `/projects/${projectId}/features/${featureCode}`,
      data
    )
    return response.data.data
  },

  // Delete a feature
  async delete(projectId: string, featureCode: string): Promise<void> {
    await apiClient.delete(`/projects/${projectId}/features/${featureCode}`)
  },

  // Assign an entity to a feature
  async assignEntity(
    projectId: string,
    featureCode: string,
    data: AssignFeatureRequest
  ): Promise<FeatureAssignment> {
    const response = await apiClient.post<ApiResponse<FeatureAssignment>>(
      `/projects/${projectId}/features/${featureCode}/assign`,
      data
    )
    return response.data.data
  },

  // Remove an entity from a feature
  async removeEntity(
    projectId: string,
    featureCode: string,
    entityQualifiedName: string
  ): Promise<void> {
    await apiClient.delete(
      `/projects/${projectId}/features/${featureCode}/assign`,
      { data: { entity_qualified_name: entityQualifiedName } }
    )
  },

  // Get clustering analysis report
  // Returns empty report if endpoint is not available (404)
  async getClusteringReport(projectId: string): Promise<FeatureClusteringReport> {
    try {
      const response = await apiClient.get<FeatureClusteringReport>(
        `/projects/${projectId}/features/analysis`
      )
      return response.data
    } catch (error: any) {
      // Handle 404 gracefully - endpoint not implemented yet
      if (error?.response?.status === 404) {
        return {
          project_id: projectId,
          total_entities: 0,
          assigned_entities: 0,
          unassigned_entities: 0,
          features: [],
          cross_feature_dependencies: [],
        }
      }
      throw error
    }
  },

  // Get unassigned entities
  async getUnassignedEntities(
    projectId: string,
    entityType?: string,
    limit?: number
  ): Promise<{ entities: UnassignedEntity[]; count: number }> {
    const params = new URLSearchParams()
    if (entityType) params.append('entity_type', entityType)
    if (limit) params.append('limit', limit.toString())

    const response = await apiClient.get<{ entities: UnassignedEntity[]; count: number }>(
      `/projects/${projectId}/features/unassigned?${params.toString()}`
    )
    return response.data
  },

  // P9-008: Bulk import features from indented text format
  async bulkImport(
    projectId: string,
    data: BulkImportFeaturesRequest
  ): Promise<BulkImportFeaturesResponse> {
    const response = await apiClient.post<BulkImportFeaturesResponse>(
      `/projects/${projectId}/features/bulk-import`,
      data
    )
    return response.data
  },
}

export default featuresApi
