/**
 * Selective Enrichment Hooks
 *
 * React Query hooks for selective enrichment operations:
 * - Run individual classification templates
 * - Run individual enrichment rules
 * - Re-run all enrichment
 * - Preview affected entities
 * - Job management (list, get, cancel)
 */

import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query'
import { selectiveEnrichmentApi } from '@/services/api/selective-enrichment'
import type {
  SelectiveEnrichmentJob,
  EntityFilter,
  RunClassificationTemplateRequest,
  RunEnrichmentRuleRequest,
  RunAllEnrichmentRequest,
  PreviewEnrichmentRequest,
} from '@/types/selective-enrichment'

// ============================================================================
// QUERY KEYS
// ============================================================================

export const selectiveEnrichmentKeys = {
  all: ['selective-enrichment'] as const,
  jobs: (projectId: string) => [...selectiveEnrichmentKeys.all, 'jobs', projectId] as const,
  job: (projectId: string, jobId: string) =>
    [...selectiveEnrichmentKeys.jobs(projectId), jobId] as const,
  preview: (projectId: string) => [...selectiveEnrichmentKeys.all, 'preview', projectId] as const,
}

// ============================================================================
// JOB LIST HOOK
// ============================================================================

/**
 * Hook to fetch all selective enrichment jobs for a project
 */
export function useSelectiveJobs(projectId: string, enabled = true) {
  return useQuery({
    queryKey: selectiveEnrichmentKeys.jobs(projectId),
    queryFn: () => selectiveEnrichmentApi.listJobs(projectId),
    enabled: !!projectId && enabled,
    staleTime: 30 * 1000, // 30 seconds
  })
}

// ============================================================================
// SINGLE JOB HOOK
// ============================================================================

interface UseSelectiveJobOptions {
  /** Refetch interval in milliseconds, or false to disable */
  refetchInterval?: number | false
  /** Whether to enable the query */
  enabled?: boolean
}

/**
 * Hook to fetch a specific job with optional auto-refresh
 */
export function useSelectiveJob(
  projectId: string,
  jobId: string | null,
  options: UseSelectiveJobOptions = {}
) {
  const { refetchInterval = false, enabled = true } = options

  return useQuery({
    queryKey: selectiveEnrichmentKeys.job(projectId, jobId || ''),
    queryFn: () => selectiveEnrichmentApi.getJob(projectId, jobId!),
    enabled: !!projectId && !!jobId && enabled,
    refetchInterval: (query) => {
      // Auto-stop refetching when job is complete
      const job = query.state.data
      if (job && (job.status === 'completed' || job.status === 'failed' || job.status === 'cancelled')) {
        return false
      }
      return refetchInterval
    },
    staleTime: 5 * 1000, // 5 seconds for active jobs
  })
}

// ============================================================================
// RUN CLASSIFICATION TEMPLATE HOOK
// ============================================================================

interface RunClassificationTemplateParams {
  projectId: string
  templateId: string
  options?: RunClassificationTemplateRequest
}

/**
 * Hook to run a classification template
 */
export function useRunClassificationTemplate() {
  const queryClient = useQueryClient()

  return useMutation({
    mutationFn: ({ projectId, templateId, options }: RunClassificationTemplateParams) =>
      selectiveEnrichmentApi.runClassificationTemplate(projectId, templateId, options),
    onSuccess: (job, { projectId }) => {
      // Invalidate jobs list
      queryClient.invalidateQueries({
        queryKey: selectiveEnrichmentKeys.jobs(projectId),
      })
      // Add the new job to the cache
      queryClient.setQueryData(
        selectiveEnrichmentKeys.job(projectId, job.id),
        job
      )
    },
  })
}

// ============================================================================
// RUN ENRICHMENT RULE HOOK
// ============================================================================

interface RunEnrichmentRuleParams {
  projectId: string
  ruleId: string
  options?: RunEnrichmentRuleRequest
}

/**
 * Hook to run an enrichment rule
 */
export function useRunEnrichmentRule() {
  const queryClient = useQueryClient()

  return useMutation({
    mutationFn: ({ projectId, ruleId, options }: RunEnrichmentRuleParams) =>
      selectiveEnrichmentApi.runEnrichmentRule(projectId, ruleId, options),
    onSuccess: (job, { projectId }) => {
      // Invalidate jobs list
      queryClient.invalidateQueries({
        queryKey: selectiveEnrichmentKeys.jobs(projectId),
      })
      // Add the new job to the cache
      queryClient.setQueryData(
        selectiveEnrichmentKeys.job(projectId, job.id),
        job
      )
    },
  })
}

// ============================================================================
// RUN ALL ENRICHMENT HOOK
// ============================================================================

interface RunAllEnrichmentParams {
  projectId: string
  options?: RunAllEnrichmentRequest
}

/**
 * Hook to re-run all enrichment
 */
export function useRunAllEnrichment() {
  const queryClient = useQueryClient()

  return useMutation({
    mutationFn: ({ projectId, options }: RunAllEnrichmentParams) =>
      selectiveEnrichmentApi.runAll(projectId, options),
    onSuccess: (job, { projectId }) => {
      // Invalidate jobs list
      queryClient.invalidateQueries({
        queryKey: selectiveEnrichmentKeys.jobs(projectId),
      })
      // Add the new job to the cache
      queryClient.setQueryData(
        selectiveEnrichmentKeys.job(projectId, job.id),
        job
      )
    },
  })
}

// ============================================================================
// PREVIEW HOOK
// ============================================================================

interface PreviewParams {
  projectId: string
  options: PreviewEnrichmentRequest
}

/**
 * Hook to preview affected entities (mutation for on-demand preview)
 */
export function usePreviewEnrichment() {
  return useMutation({
    mutationFn: ({ projectId, options }: PreviewParams) =>
      selectiveEnrichmentApi.preview(projectId, options),
  })
}

/**
 * Hook to preview classification template (query-based, cached)
 */
export function usePreviewClassificationTemplate(
  projectId: string,
  templateId: string | null,
  filter?: EntityFilter,
  enabled = true
) {
  return useQuery({
    queryKey: [...selectiveEnrichmentKeys.preview(projectId), 'classification', templateId, filter],
    queryFn: () =>
      selectiveEnrichmentApi.previewClassificationTemplate(projectId, templateId!, filter),
    enabled: !!projectId && !!templateId && enabled,
    staleTime: 60 * 1000, // 1 minute
  })
}

/**
 * Hook to preview enrichment rule (query-based, cached)
 */
export function usePreviewEnrichmentRule(
  projectId: string,
  ruleId: string | null,
  filter?: EntityFilter,
  enabled = true
) {
  return useQuery({
    queryKey: [...selectiveEnrichmentKeys.preview(projectId), 'rule', ruleId, filter],
    queryFn: () => selectiveEnrichmentApi.previewEnrichmentRule(projectId, ruleId!, filter),
    enabled: !!projectId && !!ruleId && enabled,
    staleTime: 60 * 1000, // 1 minute
  })
}

// ============================================================================
// CANCEL JOB HOOK
// ============================================================================

interface CancelJobParams {
  projectId: string
  jobId: string
}

/**
 * Hook to cancel a running or pending job
 */
export function useCancelSelectiveJob() {
  const queryClient = useQueryClient()

  return useMutation({
    mutationFn: ({ projectId, jobId }: CancelJobParams) =>
      selectiveEnrichmentApi.cancelJob(projectId, jobId),
    onSuccess: (_, { projectId, jobId }) => {
      // Invalidate the specific job
      queryClient.invalidateQueries({
        queryKey: selectiveEnrichmentKeys.job(projectId, jobId),
      })
      // Invalidate jobs list
      queryClient.invalidateQueries({
        queryKey: selectiveEnrichmentKeys.jobs(projectId),
      })
    },
  })
}

// ============================================================================
// COMBINED HOOK FOR JOB TRACKING
// ============================================================================

interface UseJobTrackingResult {
  /** Current job being tracked */
  currentJob: SelectiveEnrichmentJob | null
  /** Whether a job is currently running */
  isRunning: boolean
  /** Progress percentage (0-100) */
  progress: number
  /** Start tracking a job */
  trackJob: (jobId: string) => void
  /** Stop tracking */
  stopTracking: () => void
}

/**
 * Hook for tracking job progress with auto-refresh
 */
export function useJobTracking(projectId: string): UseJobTrackingResult {
  const [trackedJobId, setTrackedJobId] = React.useState<string | null>(null)

  const { data: job } = useSelectiveJob(projectId, trackedJobId, {
    refetchInterval: 2000, // Poll every 2 seconds while job is running
    enabled: !!trackedJobId,
  })

  // Auto-stop tracking when job completes
  React.useEffect(() => {
    if (job && (job.status === 'completed' || job.status === 'failed' || job.status === 'cancelled')) {
      // Keep showing final state for a moment before clearing
      const timer = setTimeout(() => {
        setTrackedJobId(null)
      }, 3000)
      return () => clearTimeout(timer)
    }
  }, [job?.status])

  return {
    currentJob: job || null,
    isRunning: job?.status === 'running' || job?.status === 'pending',
    progress: job?.progress_percentage || 0,
    trackJob: setTrackedJobId,
    stopTracking: () => setTrackedJobId(null),
  }
}

// React import for useJobTracking hook
import * as React from 'react'
