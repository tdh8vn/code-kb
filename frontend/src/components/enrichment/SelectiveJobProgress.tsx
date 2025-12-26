/**
 * SelectiveJobProgress Component
 *
 * Displays progress for a running selective enrichment job:
 * - Progress bar
 * - Statistics (processed/enriched/skipped/failed)
 * - Cost tracking
 * - Cancel button
 * - Completion/failure status
 */

import { useState } from 'react'
import {
  X,
  CheckCircle,
  XCircle,
  AlertCircle,
  Loader2,
  Clock,
  DollarSign,
  FileText,
  ChevronDown,
  ChevronUp,
} from 'lucide-react'
import { Button, Modal } from '@/components/ui'
import {
  useSelectiveJob,
  useCancelSelectiveJob,
} from '@/hooks/useSelectiveEnrichment'
import {
  getJobTypeLabel,
  getJobStatusLabel,
  getJobStatusBadgeColor,
  formatCost,
  formatTime,
} from '@/types/selective-enrichment'
import type { SelectiveEnrichmentJob } from '@/types/selective-enrichment'

interface SelectiveJobProgressProps {
  projectId: string
  jobId: string
  onClose?: () => void
  onComplete?: (job: SelectiveEnrichmentJob) => void
}

export function SelectiveJobProgress({
  projectId,
  jobId,
  onClose,
  onComplete,
}: SelectiveJobProgressProps) {
  const [showDetails, setShowDetails] = useState(false)

  // Fetch job with auto-refresh while running
  const { data: job, isLoading, error } = useSelectiveJob(projectId, jobId, {
    refetchInterval: 2000,
  })

  // Cancel mutation
  const cancelMutation = useCancelSelectiveJob()

  // Handle completion callback
  if (job && (job.status === 'completed' || job.status === 'failed') && onComplete) {
    // Delay the callback slightly to show final state
    setTimeout(() => onComplete(job), 500)
  }

  const handleCancel = async () => {
    if (confirm('Are you sure you want to cancel this job?')) {
      await cancelMutation.mutateAsync({ projectId, jobId })
    }
  }

  if (isLoading) {
    return (
      <div className="bg-white rounded-lg border border-gray-200 p-6">
        <div className="flex items-center justify-center gap-2 text-gray-500">
          <Loader2 className="h-5 w-5 animate-spin" />
          <span>Loading job status...</span>
        </div>
      </div>
    )
  }

  if (error || !job) {
    return (
      <div className="bg-white rounded-lg border border-red-200 p-6">
        <div className="flex items-center gap-2 text-red-600">
          <AlertCircle className="h-5 w-5" />
          <span>Failed to load job status</span>
        </div>
      </div>
    )
  }

  const isRunning = job.status === 'running' || job.status === 'pending'
  const isCompleted = job.status === 'completed'
  const isFailed = job.status === 'failed'
  const isCancelled = job.status === 'cancelled'

  return (
    <div className="bg-white rounded-lg border border-gray-200 overflow-hidden">
      {/* Header */}
      <div className="px-4 py-3 border-b border-gray-200 bg-gray-50 flex items-center justify-between">
        <div className="flex items-center gap-3">
          {isRunning && <Loader2 className="h-5 w-5 text-blue-500 animate-spin" />}
          {isCompleted && <CheckCircle className="h-5 w-5 text-green-500" />}
          {isFailed && <XCircle className="h-5 w-5 text-red-500" />}
          {isCancelled && <AlertCircle className="h-5 w-5 text-gray-500" />}

          <div>
            <h3 className="text-sm font-medium text-gray-900">
              {getJobTypeLabel(job.job_type)}
              {job.template_name && `: ${job.template_name}`}
              {job.rule_name && `: ${job.rule_name}`}
            </h3>
            <span className={`text-xs px-2 py-0.5 rounded-full ${getJobStatusBadgeColor(job.status)}`}>
              {getJobStatusLabel(job.status)}
            </span>
          </div>
        </div>

        {onClose && (
          <button
            onClick={onClose}
            className="text-gray-400 hover:text-gray-600"
          >
            <X className="h-5 w-5" />
          </button>
        )}
      </div>

      {/* Progress Bar */}
      <div className="px-4 py-3">
        <div className="flex items-center justify-between text-sm text-gray-600 mb-1">
          <span>Progress</span>
          <span>{job.progress_percentage.toFixed(0)}%</span>
        </div>
        <div className="h-2 bg-gray-200 rounded-full overflow-hidden">
          <div
            className={`h-full transition-all duration-500 ${
              isFailed ? 'bg-red-500' :
              isCancelled ? 'bg-gray-400' :
              isCompleted ? 'bg-green-500' :
              'bg-blue-500'
            }`}
            style={{ width: `${job.progress_percentage}%` }}
          />
        </div>
      </div>

      {/* Statistics */}
      <div className="px-4 py-3 grid grid-cols-4 gap-4 border-t border-gray-100">
        <StatItem
          label="Processed"
          value={job.processed_entities}
          total={job.total_entities}
          color="blue"
        />
        <StatItem
          label="Enriched"
          value={job.enriched_entities}
          color="green"
        />
        <StatItem
          label="Skipped"
          value={job.skipped_entities}
          color="yellow"
        />
        <StatItem
          label="Failed"
          value={job.failed_entities}
          color="red"
        />
      </div>

      {/* Cost & Time */}
      <div className="px-4 py-3 border-t border-gray-100 flex items-center gap-6 text-sm">
        <div className="flex items-center gap-2 text-gray-600">
          <DollarSign className="h-4 w-4" />
          <span>Cost: {formatCost(job.actual_cost)} / {formatCost(job.estimated_cost)}</span>
        </div>
        {job.started_at && (
          <div className="flex items-center gap-2 text-gray-600">
            <Clock className="h-4 w-4" />
            <span>
              {job.completed_at
                ? `Completed in ${formatTime(job.completed_at - job.started_at)}`
                : `Running for ${formatTime(Math.floor(Date.now() / 1000) - job.started_at)}`
              }
            </span>
          </div>
        )}
      </div>

      {/* Error Message */}
      {job.error_message && (
        <div className="px-4 py-3 border-t border-red-100 bg-red-50">
          <div className="flex items-start gap-2 text-sm text-red-700">
            <AlertCircle className="h-4 w-4 flex-shrink-0 mt-0.5" />
            <span>{job.error_message}</span>
          </div>
        </div>
      )}

      {/* Result Details (expandable) */}
      {job.result_summary && (isCompleted || isFailed) && (
        <div className="border-t border-gray-100">
          <button
            onClick={() => setShowDetails(!showDetails)}
            className="w-full px-4 py-2 flex items-center justify-between text-sm text-gray-600 hover:bg-gray-50"
          >
            <span className="flex items-center gap-2">
              <FileText className="h-4 w-4" />
              View Details
            </span>
            {showDetails ? <ChevronUp className="h-4 w-4" /> : <ChevronDown className="h-4 w-4" />}
          </button>

          {showDetails && (
            <div className="px-4 py-3 bg-gray-50 text-sm space-y-2">
              {/* By Entity Type */}
              {job.result_summary.by_entity_type && (
                <div>
                  <h5 className="font-medium text-gray-700 mb-1">By Entity Type</h5>
                  <div className="grid grid-cols-2 gap-2">
                    {Object.entries(job.result_summary.by_entity_type).map(([type, stats]) => (
                      <div key={type} className="bg-white rounded px-2 py-1 border border-gray-200">
                        <span className="font-medium">{type}</span>
                        <span className="text-gray-500 ml-2">
                          {stats.enriched}/{stats.total}
                          {stats.failed > 0 && <span className="text-red-500 ml-1">({stats.failed} failed)</span>}
                        </span>
                      </div>
                    ))}
                  </div>
                </div>
              )}

              {/* Errors */}
              {job.result_summary.errors && job.result_summary.errors.length > 0 && (
                <div>
                  <h5 className="font-medium text-red-700 mb-1">Errors</h5>
                  <ul className="space-y-1 max-h-32 overflow-y-auto">
                    {job.result_summary.errors.slice(0, 10).map((err, idx) => (
                      <li key={idx} className="text-red-600 text-xs">
                        <span className="font-mono">{err.entity_name}</span>: {err.error_message}
                      </li>
                    ))}
                    {job.result_summary.errors.length > 10 && (
                      <li className="text-gray-500">
                        ... and {job.result_summary.errors.length - 10} more errors
                      </li>
                    )}
                  </ul>
                </div>
              )}
            </div>
          )}
        </div>
      )}

      {/* Actions */}
      <div className="px-4 py-3 border-t border-gray-200 bg-gray-50 flex items-center justify-end gap-2">
        {isRunning && (
          <Button
            variant="outline"
            size="sm"
            onClick={handleCancel}
            loading={cancelMutation.isPending}
          >
            Cancel Job
          </Button>
        )}
        {(isCompleted || isFailed || isCancelled) && onClose && (
          <Button
            variant="outline"
            size="sm"
            onClick={onClose}
          >
            Close
          </Button>
        )}
      </div>
    </div>
  )
}

// ============================================================================
// HELPER COMPONENTS
// ============================================================================

interface StatItemProps {
  label: string
  value: number
  total?: number
  color: 'blue' | 'green' | 'yellow' | 'red'
}

function StatItem({ label, value, total, color }: StatItemProps) {
  const colorClasses = {
    blue: 'text-blue-600',
    green: 'text-green-600',
    yellow: 'text-yellow-600',
    red: 'text-red-600',
  }

  return (
    <div className="text-center">
      <div className={`text-lg font-semibold ${colorClasses[color]}`}>
        {value}
        {total !== undefined && (
          <span className="text-gray-400 font-normal">/{total}</span>
        )}
      </div>
      <div className="text-xs text-gray-500">{label}</div>
    </div>
  )
}

// ============================================================================
// MODAL WRAPPER
// ============================================================================

interface SelectiveJobProgressModalProps {
  projectId: string
  jobId: string | null
  open: boolean
  onOpenChange: (open: boolean) => void
  onComplete?: (job: SelectiveEnrichmentJob) => void
}

export function SelectiveJobProgressModal({
  projectId,
  jobId,
  open,
  onOpenChange,
  onComplete,
}: SelectiveJobProgressModalProps) {
  if (!jobId) return null

  return (
    <Modal
      open={open}
      onOpenChange={onOpenChange}
      title="Enrichment Job Progress"
    >
      <SelectiveJobProgress
        projectId={projectId}
        jobId={jobId}
        onClose={() => onOpenChange(false)}
        onComplete={onComplete}
      />
    </Modal>
  )
}
