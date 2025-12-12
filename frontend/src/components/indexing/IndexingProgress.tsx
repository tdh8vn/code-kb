import { useEffect, useState } from 'react'
import type { IndexingJob, IndexingProgress as IndexingProgressType } from '@/types/project'
import { StageIndicator } from './StageIndicator'
import { Button } from '@/components/ui'
import { Play, Square, RefreshCw, CheckCircle, AlertCircle, Clock } from 'lucide-react'

interface IndexingProgressProps {
  job: IndexingJob | null
  progress?: IndexingProgressType | null
  onStart: () => void
  onCancel: () => void
  isStarting?: boolean
  isCancelling?: boolean
}

export function IndexingProgress({
  job,
  progress,
  onStart,
  onCancel,
  isStarting,
  isCancelling,
}: IndexingProgressProps) {
  const [elapsedTime, setElapsedTime] = useState(0)

  // Update elapsed time for running jobs
  useEffect(() => {
    if (!job?.started_at || job.status === 'completed' || job.status === 'failed') {
      return
    }

    const startTime = new Date(job.started_at).getTime()
    const interval = setInterval(() => {
      setElapsedTime(Math.floor((Date.now() - startTime) / 1000))
    }, 1000)

    return () => clearInterval(interval)
  }, [job?.started_at, job?.status])

  const formatTime = (seconds: number) => {
    const mins = Math.floor(seconds / 60)
    const secs = seconds % 60
    return `${mins}:${secs.toString().padStart(2, '0')}`
  }

  // No job yet - show start button
  if (!job) {
    return (
      <div className="bg-white rounded-lg border border-gray-200 p-6 text-center">
        <Play className="h-12 w-12 text-gray-400 mx-auto mb-4" />
        <h3 className="text-lg font-medium text-gray-900">Ready to Index</h3>
        <p className="mt-1 text-sm text-gray-500 mb-6">
          Start indexing to analyze your source code and build the knowledge graph.
        </p>
        <Button onClick={onStart} loading={isStarting}>
          <Play className="h-4 w-4 mr-2" />
          Start Indexing
        </Button>
      </div>
    )
  }

  const isRunning = ['queued', 'running', 'parsing', 'dynamic_nodes', 'enriching', 'embedding', 'finalizing'].includes(job.status)
  const progressPercent = job.total_files && job.processed_files
    ? Math.round((job.processed_files / job.total_files) * 100)
    : 0

  // Calculate entity progress for enrichment stage (P9-034)
  const entityProgressPercent = progress?.entity_index != null && job.total_entities
    ? Math.round((progress.entity_index / job.total_entities) * 100)
    : 0

  // Calculate dynamic node progress (P9-033)
  const dynamicNodeProgressPercent = progress?.dynamic_nodes_total
    ? Math.round(((progress.dynamic_nodes_processed || 0) / progress.dynamic_nodes_total) * 100)
    : 0

  return (
    <div className="bg-white rounded-lg border border-gray-200 divide-y divide-gray-200">
      {/* Header */}
      <div className="p-6">
        <div className="flex items-center justify-between mb-4">
          <h3 className="text-lg font-medium text-gray-900">Indexing Progress</h3>
          <div className="flex items-center gap-2">
            {isRunning && (
              <>
                <Clock className="h-4 w-4 text-gray-500" />
                <span className="text-sm text-gray-600">{formatTime(elapsedTime)}</span>
              </>
            )}
          </div>
        </div>

        {/* Stage indicator */}
        <StageIndicator currentStatus={job.status} className="mb-6" />

        {/* Progress bar for parsing */}
        {job.status === 'parsing' && (
          <div className="mb-4">
            <div className="flex justify-between text-sm text-gray-600 mb-1">
              <span className="truncate max-w-[300px]">
                {job.current_file || job.progress_message || progress?.current_file || 'Processing files...'}
              </span>
              <span>{job.progress_percentage?.toFixed(0) || progressPercent}%</span>
            </div>
            <div className="w-full bg-gray-200 rounded-full h-2">
              <div
                className="bg-blue-600 h-2 rounded-full transition-all duration-300"
                style={{ width: `${job.progress_percentage || progressPercent}%` }}
              />
            </div>
            <div className="flex justify-between text-xs text-gray-500 mt-1">
              <span>{job.processed_files || 0} / {job.total_files || 0} files</span>
              {job.processed_entities != null && (
                <span>{job.processed_entities} entities extracted</span>
              )}
            </div>
          </div>
        )}

        {/* Progress bar for dynamic nodes (P9-033) */}
        {job.status === 'dynamic_nodes' && (
          <div className="mb-4">
            <div className="flex justify-between text-sm text-gray-600 mb-1">
              <span className="truncate max-w-[300px]">
                {job.progress_message || progress?.current_dynamic_file || 'Processing non-indexed files...'}
              </span>
              <span>{job.progress_percentage?.toFixed(0) || dynamicNodeProgressPercent}%</span>
            </div>
            <div className="w-full bg-gray-200 rounded-full h-2">
              <div
                className="bg-purple-600 h-2 rounded-full transition-all duration-300"
                style={{ width: `${job.progress_percentage || dynamicNodeProgressPercent}%` }}
              />
            </div>
            <div className="text-xs text-gray-500 mt-1">
              {job.processed_files || progress?.dynamic_nodes_processed || 0} / {job.total_files || progress?.dynamic_nodes_total || 0} dynamic files
            </div>
          </div>
        )}

        {/* Progress bar for enrichment with entity name (P9-034) */}
        {job.status === 'enriching' && (
          <div className="mb-4">
            <div className="flex justify-between text-sm text-gray-600 mb-1">
              <span className="truncate max-w-[300px]">
                {job.progress_message
                  || (progress?.current_entity
                    ? `${progress.current_entity_type || 'Entity'}: ${progress.current_entity}`
                    : 'Enriching entities...')}
              </span>
              <span>{job.progress_percentage?.toFixed(0) || entityProgressPercent}%</span>
            </div>
            <div className="w-full bg-gray-200 rounded-full h-2">
              <div
                className="bg-green-600 h-2 rounded-full transition-all duration-300"
                style={{ width: `${job.progress_percentage || entityProgressPercent}%` }}
              />
            </div>
            <div className="text-xs text-gray-500 mt-1">
              {progress?.entity_index || job.processed_entities || 0} / {job.total_entities || 0} entities enriched
            </div>
          </div>
        )}

        {/* Progress bar for embedding */}
        {job.status === 'embedding' && (
          <div className="mb-4">
            <div className="flex justify-between text-sm text-gray-600 mb-1">
              <span>{job.progress_message || 'Generating embeddings...'}</span>
              <span>{job.progress_percentage?.toFixed(0) || progressPercent}%</span>
            </div>
            <div className="w-full bg-gray-200 rounded-full h-2">
              <div
                className="bg-blue-600 h-2 rounded-full transition-all duration-300"
                style={{ width: `${job.progress_percentage || progressPercent}%` }}
              />
            </div>
          </div>
        )}

        {/* Stats */}
        {job.total_files && (
          <div className="grid grid-cols-3 gap-4 text-center">
            <div className="bg-gray-50 rounded-lg p-3">
              <div className="text-2xl font-bold text-gray-900">{job.total_files}</div>
              <div className="text-xs text-gray-500">Total Files</div>
            </div>
            <div className="bg-gray-50 rounded-lg p-3">
              <div className="text-2xl font-bold text-gray-900">{job.processed_files || 0}</div>
              <div className="text-xs text-gray-500">Processed</div>
            </div>
            <div className="bg-gray-50 rounded-lg p-3">
              <div className="text-2xl font-bold text-gray-900">{job.total_entities || 0}</div>
              <div className="text-xs text-gray-500">Entities</div>
            </div>
          </div>
        )}
      </div>

      {/* Actions */}
      <div className="p-4 bg-gray-50">
        {isRunning && (
          <Button
            variant="danger"
            onClick={onCancel}
            loading={isCancelling}
            className="w-full"
          >
            <Square className="h-4 w-4 mr-2" />
            Cancel Indexing
          </Button>
        )}

        {job.status === 'completed' && (
          <div className="flex items-center justify-between">
            <div className="flex items-center gap-2 text-green-600">
              <CheckCircle className="h-5 w-5" />
              <span className="font-medium">Indexing completed!</span>
            </div>
            <Button variant="outline" onClick={onStart} loading={isStarting}>
              <RefreshCw className="h-4 w-4 mr-2" />
              Re-index
            </Button>
          </div>
        )}

        {job.status === 'failed' && (
          <div className="space-y-4">
            <div className="flex items-start gap-2 p-3 bg-red-50 border border-red-200 rounded-md">
              <AlertCircle className="h-5 w-5 text-red-600 flex-shrink-0 mt-0.5" />
              <div>
                <p className="font-medium text-red-800">Indexing failed</p>
                <p className="text-sm text-red-700 mt-1">{job.error_message || 'An unknown error occurred'}</p>
              </div>
            </div>
            <Button onClick={onStart} loading={isStarting} className="w-full">
              <RefreshCw className="h-4 w-4 mr-2" />
              Retry Indexing
            </Button>
          </div>
        )}
      </div>
    </div>
  )
}
