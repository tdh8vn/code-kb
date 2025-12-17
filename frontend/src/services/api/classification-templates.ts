// P9-040: Classification Templates API Service
import { apiClient } from '@/lib/api'
import type {
  ClassificationTemplate,
  ClassificationTemplateInfo,
  CreateClassificationTemplateRequest,
  UpdateClassificationTemplateRequest,
  ListClassificationTemplatesQuery,
  ClassificationTemplateResponse,
  ClassificationTemplateListResponse,
  ClassificationInput,
  ClassificationResult,
  ClassificationResultResponse,
  TestClassificationRequest,
  TestClassificationResponse,
  TestClassificationResultResponse,
  BatchClassifyResponse,
} from '@/types/node-classification'

/** Response for available classifications */
interface AvailableClassificationsResponse {
  success: boolean
  data: {
    classifications: Record<string, string[]>
  }
}

export const classificationTemplatesApi = {
  // ============================================================================
  // DYNAMIC CLASSIFICATION VALUES
  // ============================================================================

  /**
   * Get all available classification values for a project.
   * Returns a map of node_type -> list of classification values from all active templates.
   * Use this to dynamically populate classification dropdowns instead of hardcoding.
   */
  getAvailableClassifications: async (
    projectId: string
  ): Promise<Record<string, string[]>> => {
    const response = await apiClient.get<AvailableClassificationsResponse>(
      `/projects/${projectId}/classifications`
    )
    return response.data.data.classifications
  },

  // ============================================================================
  // CLASSIFICATION TEMPLATES
  // ============================================================================

  /**
   * List all classification templates for a project
   */
  list: async (
    projectId: string,
    query?: ListClassificationTemplatesQuery
  ): Promise<ClassificationTemplateInfo[]> => {
    const response = await apiClient.get<ClassificationTemplateListResponse>(
      `/projects/${projectId}/classification-templates`,
      { params: query }
    )
    return response.data.data.templates
  },

  /**
   * Get a specific classification template by ID
   */
  getById: async (
    projectId: string,
    templateId: string
  ): Promise<ClassificationTemplate> => {
    const response = await apiClient.get<ClassificationTemplateResponse>(
      `/projects/${projectId}/classification-templates/${templateId}`
    )
    return response.data.data
  },

  /**
   * Create a new classification template
   */
  create: async (
    projectId: string,
    data: CreateClassificationTemplateRequest
  ): Promise<ClassificationTemplate> => {
    const response = await apiClient.post<ClassificationTemplateResponse>(
      `/projects/${projectId}/classification-templates`,
      data
    )
    return response.data.data
  },

  /**
   * Update a classification template
   */
  update: async (
    projectId: string,
    templateId: string,
    data: UpdateClassificationTemplateRequest
  ): Promise<ClassificationTemplate> => {
    const response = await apiClient.put<ClassificationTemplateResponse>(
      `/projects/${projectId}/classification-templates/${templateId}`,
      data
    )
    return response.data.data
  },

  /**
   * Delete a classification template
   */
  delete: async (projectId: string, templateId: string): Promise<void> => {
    await apiClient.delete(
      `/projects/${projectId}/classification-templates/${templateId}`
    )
  },

  // ============================================================================
  // CLASSIFICATION OPERATIONS
  // ============================================================================

  /**
   * Test classification on a sample input
   * Uses the specified template or active template for the node type
   */
  testClassification: async (
    projectId: string,
    data: TestClassificationRequest
  ): Promise<TestClassificationResponse> => {
    const response = await apiClient.post<TestClassificationResultResponse>(
      `/projects/${projectId}/classification-templates/test`,
      data
    )
    return response.data.data
  },

  /**
   * Classify a single node
   * Runs Step 1 of the Two-Step Enrichment process
   */
  classifyNode: async (
    projectId: string,
    input: ClassificationInput
  ): Promise<ClassificationResult> => {
    const response = await apiClient.post<ClassificationResultResponse>(
      `/projects/${projectId}/classify`,
      input
    )
    return response.data.data
  },

  /**
   * Classify multiple nodes in batch
   * Runs Step 1 of the Two-Step Enrichment process for multiple nodes
   */
  classifyNodesBatch: async (
    projectId: string,
    inputs: ClassificationInput[]
  ): Promise<BatchClassifyResponse['data']> => {
    const response = await apiClient.post<BatchClassifyResponse>(
      `/projects/${projectId}/classify/batch`,
      { inputs }
    )
    return response.data.data
  },

  // ============================================================================
  // HELPER METHODS
  // ============================================================================

  /**
   * Get the active classification template for a specific node type
   */
  getActiveForNodeType: async (
    projectId: string,
    nodeType: string
  ): Promise<ClassificationTemplate | null> => {
    const templates = await classificationTemplatesApi.list(projectId, {
      node_type: nodeType as any,
      is_active: true,
    })
    if (templates.length === 0) return null

    // Fetch full template details
    return classificationTemplatesApi.getById(projectId, templates[0].id)
  },
}
