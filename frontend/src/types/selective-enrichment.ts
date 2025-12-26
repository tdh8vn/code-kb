/**
 * Selective Enrichment Types
 *
 * Types for running selective enrichment jobs:
 * - Individual classification templates
 * - Individual enrichment rules
 * - Re-run all enrichment
 */

// ============================================================================
// ENUMS
// ============================================================================

/** Type of selective enrichment job */
export type SelectiveJobType = 'classification_template' | 'enrichment_rule' | 'all'

/** Status of a selective enrichment job */
export type SelectiveJobStatus = 'pending' | 'running' | 'completed' | 'failed' | 'cancelled'

// ============================================================================
// FILTER TYPES
// ============================================================================

/** Filter criteria for selecting entities to process */
export interface EntityFilter {
  /** Filter by node types (e.g., ["Class", "Method"]) */
  node_types?: string[]
  /** Filter by file path patterns (glob style, e.g., ["src/controllers/**"]) */
  file_paths?: string[]
  /** Filter by specific qualified names */
  qualified_names?: string[]
}

// ============================================================================
// JOB TYPES
// ============================================================================

/** Selective enrichment job response */
export interface SelectiveEnrichmentJob {
  id: string
  project_id: string
  job_type: SelectiveJobType
  template_id?: string
  template_name?: string
  rule_id?: string
  rule_name?: string
  filter: EntityFilter
  force_override: boolean
  dry_run: boolean
  status: SelectiveJobStatus
  total_entities: number
  processed_entities: number
  enriched_entities: number
  skipped_entities: number
  failed_entities: number
  progress_percentage: number
  estimated_cost: number
  actual_cost: number
  estimated_time_seconds: number
  result_summary?: ResultSummary
  error_message?: string
  /** Unix timestamp in seconds (optional - null if not started) */
  started_at?: number
  /** Unix timestamp in seconds (optional - null if not completed) */
  completed_at?: number
  /** Unix timestamp in seconds */
  created_at: number
}

/** Simplified job info for listing */
export interface SelectiveEnrichmentJobInfo {
  id: string
  job_type: SelectiveJobType
  template_name?: string
  rule_name?: string
  status: SelectiveJobStatus
  total_entities: number
  processed_entities: number
  progress_percentage: number
  estimated_cost: number
  actual_cost: number
  created_at: number
}

// ============================================================================
// REQUEST TYPES
// ============================================================================

/** Request to run a classification template */
export interface RunClassificationTemplateRequest {
  filter?: EntityFilter
  force_override?: boolean
  dry_run?: boolean
}

/** Request to run an enrichment rule */
export interface RunEnrichmentRuleRequest {
  filter?: EntityFilter
  force_override?: boolean
  dry_run?: boolean
}

/** Request to re-run all enrichment */
export interface RunAllEnrichmentRequest {
  filter?: EntityFilter
  force_override?: boolean
  include_classification?: boolean
  include_enrichment?: boolean
  dry_run?: boolean
}

/** Request to preview affected entities */
export interface PreviewEnrichmentRequest {
  job_type: SelectiveJobType
  template_id?: string
  rule_id?: string
  filter?: EntityFilter
  force_override?: boolean
}

// ============================================================================
// PREVIEW TYPES
// ============================================================================

/** Entity preview information */
export interface PreviewEntity {
  qualified_name: string
  entity_name: string
  entity_type: string
  file_path: string
  current_classification?: string
  is_enriched: boolean
  will_be_processed: boolean
  skip_reason?: string
}

/** Preview summary statistics */
export interface PreviewSummary {
  total_matched: number
  will_be_processed: number
  will_be_skipped: number
  skip_reasons?: Record<string, number>
}

/** Preview response */
export interface PreviewEnrichmentResponse {
  affected_entities: PreviewEntity[]
  summary: PreviewSummary
  estimated_cost: number
  estimated_time_seconds: number
}

// ============================================================================
// RESULT TYPES
// ============================================================================

/** Summary of job results */
export interface ResultSummary {
  by_entity_type?: Record<string, EntityTypeStats>
  by_file?: Record<string, number>
  errors?: JobError[]
}

/** Statistics per entity type */
export interface EntityTypeStats {
  total: number
  enriched: number
  skipped: number
  failed: number
}

/** Job error information */
export interface JobError {
  entity_name: string
  qualified_name: string
  error_message: string
}

// ============================================================================
// HELPER FUNCTIONS
// ============================================================================

/** Get human-readable label for job type */
export function getJobTypeLabel(type: SelectiveJobType): string {
  switch (type) {
    case 'classification_template':
      return 'Classification'
    case 'enrichment_rule':
      return 'Enrichment Rule'
    case 'all':
      return 'All Enrichment'
    default:
      return type
  }
}

/** Get human-readable label for job status */
export function getJobStatusLabel(status: SelectiveJobStatus): string {
  switch (status) {
    case 'pending':
      return 'Pending'
    case 'running':
      return 'Running'
    case 'completed':
      return 'Completed'
    case 'failed':
      return 'Failed'
    case 'cancelled':
      return 'Cancelled'
    default:
      return status
  }
}

/** Get color for job status */
export function getJobStatusColor(status: SelectiveJobStatus): string {
  switch (status) {
    case 'pending':
      return 'text-yellow-600'
    case 'running':
      return 'text-blue-600'
    case 'completed':
      return 'text-green-600'
    case 'failed':
      return 'text-red-600'
    case 'cancelled':
      return 'text-gray-600'
    default:
      return 'text-gray-600'
  }
}

/** Get badge color for job status */
export function getJobStatusBadgeColor(status: SelectiveJobStatus): string {
  switch (status) {
    case 'pending':
      return 'bg-yellow-100 text-yellow-800'
    case 'running':
      return 'bg-blue-100 text-blue-800'
    case 'completed':
      return 'bg-green-100 text-green-800'
    case 'failed':
      return 'bg-red-100 text-red-800'
    case 'cancelled':
      return 'bg-gray-100 text-gray-800'
    default:
      return 'bg-gray-100 text-gray-800'
  }
}

/** Get color for job type */
export function getJobTypeColor(type: SelectiveJobType): string {
  switch (type) {
    case 'classification_template':
      return 'bg-purple-100 text-purple-800'
    case 'enrichment_rule':
      return 'bg-indigo-100 text-indigo-800'
    case 'all':
      return 'bg-orange-100 text-orange-800'
    default:
      return 'bg-gray-100 text-gray-800'
  }
}

/** Format cost as USD */
export function formatCost(cost: number): string {
  return `$${cost.toFixed(4)}`
}

/** Format time in seconds to human-readable */
export function formatTime(seconds: number): string {
  if (seconds < 60) {
    return `${Math.round(seconds)}s`
  }
  const minutes = Math.floor(seconds / 60)
  const remainingSeconds = Math.round(seconds % 60)
  if (minutes < 60) {
    return remainingSeconds > 0 ? `${minutes}m ${remainingSeconds}s` : `${minutes}m`
  }
  const hours = Math.floor(minutes / 60)
  const remainingMinutes = minutes % 60
  return `${hours}h ${remainingMinutes}m`
}
