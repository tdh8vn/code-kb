/**
 * Selective Enrichment API Service
 *
 * API client for selective enrichment operations:
 * - Run individual classification templates
 * - Run individual enrichment rules
 * - Re-run all enrichment
 * - Preview affected entities
 * - Job management (list, get, cancel)
 */

import { apiClient } from '@/lib/api'
import type {
  SelectiveEnrichmentJob,
  SelectiveEnrichmentJobInfo,
  EntityFilter,
  RunClassificationTemplateRequest,
  RunEnrichmentRuleRequest,
  RunAllEnrichmentRequest,
  PreviewEnrichmentRequest,
  PreviewEnrichmentResponse,
} from '@/types/selective-enrichment'

// ============================================================================
// RESPONSE TYPES
// ============================================================================

interface JobResponse {
  job: SelectiveEnrichmentJob
}

interface JobListResponse {
  jobs: SelectiveEnrichmentJobInfo[]
  count: number
}

// ============================================================================
// API CLIENT
// ============================================================================

export const selectiveEnrichmentApi = {
  /**
   * Run a specific classification template on matching entities
   *
   * @param projectId - Project ID
   * @param templateId - Classification template ID to run
   * @param options - Filter and execution options
   * @returns The created job (will execute in background)
   */
  async runClassificationTemplate(
    projectId: string,
    templateId: string,
    options?: RunClassificationTemplateRequest
  ): Promise<SelectiveEnrichmentJob> {
    const response = await apiClient.post<JobResponse>(
      `/projects/${projectId}/enrichment/run-classification-template/${templateId}`,
      options || {}
    )
    return response.data.job
  },

  /**
   * Run a specific enrichment rule on matching entities
   *
   * @param projectId - Project ID
   * @param ruleId - Enrichment rule ID to run
   * @param options - Filter and execution options
   * @returns The created job (will execute in background)
   */
  async runEnrichmentRule(
    projectId: string,
    ruleId: string,
    options?: RunEnrichmentRuleRequest
  ): Promise<SelectiveEnrichmentJob> {
    const response = await apiClient.post<JobResponse>(
      `/projects/${projectId}/enrichment/run-enrichment-rule/${ruleId}`,
      options || {}
    )
    return response.data.job
  },

  /**
   * Re-run all enrichment (classification + enrichment) on matching entities
   *
   * @param projectId - Project ID
   * @param options - Filter and execution options
   * @returns The created job (will execute in background)
   */
  async runAll(
    projectId: string,
    options?: RunAllEnrichmentRequest
  ): Promise<SelectiveEnrichmentJob> {
    const response = await apiClient.post<JobResponse>(
      `/projects/${projectId}/enrichment/run-all`,
      options || {}
    )
    return response.data.job
  },

  /**
   * Preview affected entities without executing
   *
   * @param projectId - Project ID
   * @param options - Preview options (job type, template/rule ID, filters)
   * @returns Preview information including entity list and cost estimate
   */
  async preview(
    projectId: string,
    options: PreviewEnrichmentRequest
  ): Promise<PreviewEnrichmentResponse> {
    const response = await apiClient.post<PreviewEnrichmentResponse>(
      `/projects/${projectId}/enrichment/preview`,
      options
    )
    return response.data
  },

  /**
   * List all selective enrichment jobs for a project
   *
   * @param projectId - Project ID
   * @returns List of jobs with basic info
   */
  async listJobs(projectId: string): Promise<SelectiveEnrichmentJobInfo[]> {
    const response = await apiClient.get<JobListResponse>(
      `/projects/${projectId}/enrichment/selective-jobs`
    )
    return response.data.jobs
  },

  /**
   * Get detailed status of a specific job
   *
   * @param projectId - Project ID
   * @param jobId - Job ID
   * @returns Full job details including progress and results
   */
  async getJob(projectId: string, jobId: string): Promise<SelectiveEnrichmentJob> {
    const response = await apiClient.get<JobResponse>(
      `/projects/${projectId}/enrichment/selective-jobs/${jobId}`
    )
    return response.data.job
  },

  /**
   * Cancel a running or pending job
   *
   * @param projectId - Project ID
   * @param jobId - Job ID to cancel
   */
  async cancelJob(projectId: string, jobId: string): Promise<void> {
    await apiClient.post(`/projects/${projectId}/enrichment/selective-jobs/${jobId}/cancel`)
  },

  // ============================================================================
  // CONVENIENCE METHODS
  // ============================================================================

  /**
   * Run classification template with dry-run to preview first
   */
  async previewClassificationTemplate(
    projectId: string,
    templateId: string,
    filter?: EntityFilter
  ): Promise<PreviewEnrichmentResponse> {
    return this.preview(projectId, {
      job_type: 'classification_template',
      template_id: templateId,
      filter,
      force_override: false,
    })
  },

  /**
   * Run enrichment rule with dry-run to preview first
   */
  async previewEnrichmentRule(
    projectId: string,
    ruleId: string,
    filter?: EntityFilter
  ): Promise<PreviewEnrichmentResponse> {
    return this.preview(projectId, {
      job_type: 'enrichment_rule',
      rule_id: ruleId,
      filter,
      force_override: false,
    })
  },

  /**
   * Preview all enrichment
   */
  async previewAll(
    projectId: string,
    filter?: EntityFilter
  ): Promise<PreviewEnrichmentResponse> {
    return this.preview(projectId, {
      job_type: 'all',
      filter,
      force_override: false,
    })
  },

  /**
   * Poll job status until completion
   *
   * @param projectId - Project ID
   * @param jobId - Job ID to poll
   * @param onProgress - Callback for progress updates
   * @param intervalMs - Polling interval in milliseconds (default 2000)
   * @returns Final job status
   */
  async pollJobUntilComplete(
    projectId: string,
    jobId: string,
    onProgress?: (job: SelectiveEnrichmentJob) => void,
    intervalMs: number = 2000
  ): Promise<SelectiveEnrichmentJob> {
    return new Promise((resolve, reject) => {
      const poll = async () => {
        try {
          const job = await this.getJob(projectId, jobId)

          if (onProgress) {
            onProgress(job)
          }

          if (job.status === 'completed' || job.status === 'failed' || job.status === 'cancelled') {
            resolve(job)
            return
          }

          // Continue polling
          setTimeout(poll, intervalMs)
        } catch (error) {
          reject(error)
        }
      }

      poll()
    })
  },
}
