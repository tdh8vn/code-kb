// Enrichment Templates API Service (P7-035)
import { apiClient } from '@/lib/api'
import type {
  EnrichmentTemplate,
  DefaultEnrichmentTemplate,
  CreateEnrichmentTemplateRequest,
  UpdateEnrichmentTemplateRequest,
  CreateFromDefaultRequest,
  ListTemplatesQuery,
  EnrichmentTemplateResponse,
  EnrichmentTemplateListResponse,
  DefaultTemplateListResponse,
  TemplateSchemaResponse,
  EnrichmentEntityType,
} from '@/types/enrichment-template'

export const enrichmentTemplatesApi = {
  // ============================================================================
  // DEFAULT TEMPLATES
  // ============================================================================

  /**
   * List all default enrichment templates
   */
  listDefaults: async (): Promise<DefaultEnrichmentTemplate[]> => {
    const response = await apiClient.get<DefaultTemplateListResponse>(
      '/enrichment-templates/defaults'
    )
    return response.data.data.templates
  },

  /**
   * Get a default template by ID
   */
  getDefault: async (templateId: string): Promise<DefaultEnrichmentTemplate> => {
    const response = await apiClient.get<{ success: boolean; data: DefaultEnrichmentTemplate }>(
      `/enrichment-templates/defaults/${templateId}`
    )
    return response.data.data
  },

  // ============================================================================
  // PROJECT TEMPLATES
  // ============================================================================

  /**
   * List all templates for a project
   */
  list: async (projectId: string, query?: ListTemplatesQuery): Promise<EnrichmentTemplate[]> => {
    const response = await apiClient.get<EnrichmentTemplateListResponse>(
      `/projects/${projectId}/enrichment-templates`,
      { params: query }
    )
    return response.data.data.templates
  },

  /**
   * Get a specific template by ID
   */
  getById: async (projectId: string, templateId: string): Promise<EnrichmentTemplate> => {
    const response = await apiClient.get<EnrichmentTemplateResponse>(
      `/projects/${projectId}/enrichment-templates/${templateId}`
    )
    return response.data.data
  },

  /**
   * Get the active template for an entity type
   */
  getActive: async (
    projectId: string,
    entityType: EnrichmentEntityType
  ): Promise<EnrichmentTemplate> => {
    const response = await apiClient.get<EnrichmentTemplateResponse>(
      `/projects/${projectId}/enrichment-templates/active/${entityType}`
    )
    return response.data.data
  },

  /**
   * Create a new template
   */
  create: async (
    projectId: string,
    data: CreateEnrichmentTemplateRequest
  ): Promise<EnrichmentTemplate> => {
    const response = await apiClient.post<EnrichmentTemplateResponse>(
      `/projects/${projectId}/enrichment-templates`,
      data
    )
    return response.data.data
  },

  /**
   * Create a template from a default template
   */
  createFromDefault: async (
    projectId: string,
    data: CreateFromDefaultRequest
  ): Promise<EnrichmentTemplate> => {
    const response = await apiClient.post<EnrichmentTemplateResponse>(
      `/projects/${projectId}/enrichment-templates/from-default`,
      data
    )
    return response.data.data
  },

  /**
   * Update a template
   */
  update: async (
    projectId: string,
    templateId: string,
    data: UpdateEnrichmentTemplateRequest
  ): Promise<EnrichmentTemplate> => {
    const response = await apiClient.put<EnrichmentTemplateResponse>(
      `/projects/${projectId}/enrichment-templates/${templateId}`,
      data
    )
    return response.data.data
  },

  /**
   * Delete a template
   */
  delete: async (projectId: string, templateId: string): Promise<void> => {
    await apiClient.delete(`/projects/${projectId}/enrichment-templates/${templateId}`)
  },

  /**
   * Activate a template (deactivates others of same entity type)
   */
  activate: async (projectId: string, templateId: string): Promise<EnrichmentTemplate> => {
    const response = await apiClient.post<EnrichmentTemplateResponse>(
      `/projects/${projectId}/enrichment-templates/${templateId}/activate`
    )
    return response.data.data
  },

  /**
   * Get JSON schema for a template's output
   */
  getSchema: async (
    projectId: string,
    templateId: string
  ): Promise<TemplateSchemaResponse['data']> => {
    const response = await apiClient.get<TemplateSchemaResponse>(
      `/projects/${projectId}/enrichment-templates/${templateId}/schema`
    )
    return response.data.data
  },
}
