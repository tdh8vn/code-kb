import { useParams, Link } from 'react-router-dom'
import { Layout } from '@/components/layout'
import {
  useProject,
  useIndexingStatus,
  useStartIndexing,
  useCancelIndexing,
  useCostEstimate,
} from '@/hooks/useProjects'
import { IndexingProgress, ActivityLog, CostEstimate, type LogEntry } from '@/components/indexing'
import { Skeleton } from '@/components/ui'
import { ArrowLeft, AlertCircle } from 'lucide-react'
import { useEffect, useState } from 'react'

export function IndexingProgressPage() {
  const { id } = useParams<{ id: string }>()
  const { data: projectData, isLoading: projectLoading } = useProject(id!)
  const { data: indexingJob, refetch: refetchJob } = useIndexingStatus(id!, true)
  const { data: estimate, isLoading: estimateLoading, error: estimateError } = useCostEstimate(
    id!,
    projectData?.project?.status === 'uploaded'
  )
  const startIndexing = useStartIndexing()
  const cancelIndexing = useCancelIndexing()

  // Mock activity logs (in real app, these would come from WebSocket)
  const [logs, setLogs] = useState<LogEntry[]>([])

  // Add log when indexing status changes
  useEffect(() => {
    if (indexingJob) {
      const newLog: LogEntry = {
        id: Date.now().toString(),
        timestamp: new Date().toISOString(),
        level: indexingJob.status === 'failed' ? 'error' : 'info',
        message: `Status changed to: ${indexingJob.status}${indexingJob.current_stage ? ` (${indexingJob.current_stage})` : ''}`,
      }
      setLogs((prev) => [...prev, newLog])
    }
  }, [indexingJob?.status, indexingJob?.current_stage])

  const handleStartIndexing = async () => {
    try {
      await startIndexing.mutateAsync({
        id: id!,
        options: {
          enable_enrichment: false, // Skip LLM enrichment for testing
          enable_embedding: false, // Skip embedding for testing
        },
      })
      setLogs([
        {
          id: Date.now().toString(),
          timestamp: new Date().toISOString(),
          level: 'info',
          message: 'Starting indexing job...',
        },
      ])
      await refetchJob()
    } catch (error) {
      console.error('Failed to start indexing:', error)
    }
  }

  const handleCancelIndexing = async () => {
    try {
      await cancelIndexing.mutateAsync(id!)
      await refetchJob()
    } catch (error) {
      console.error('Failed to cancel indexing:', error)
    }
  }

  if (projectLoading) {
    return (
      <Layout>
        <div className="max-w-3xl mx-auto space-y-6">
          <Skeleton className="h-8 w-48" />
          <Skeleton className="h-64 w-full" />
        </div>
      </Layout>
    )
  }

  if (!projectData?.project) {
    return (
      <Layout>
        <div className="max-w-3xl mx-auto">
          <div className="bg-red-50 border border-red-200 rounded-lg p-6 text-center">
            <AlertCircle className="h-10 w-10 text-red-500 mx-auto mb-3" />
            <h3 className="text-lg font-medium text-red-800">Project not found</h3>
          </div>
        </div>
      </Layout>
    )
  }

  const { project } = projectData

  return (
    <Layout>
      <div className="max-w-3xl mx-auto">
        {/* Back button */}
        <Link
          to={`/projects/${id}`}
          className="inline-flex items-center text-sm text-gray-500 hover:text-gray-700 mb-4"
        >
          <ArrowLeft className="h-4 w-4 mr-1" />
          Back to Project
        </Link>

        {/* Header */}
        <div className="mb-6">
          <h1 className="text-2xl font-bold text-gray-900">Indexing</h1>
          <p className="mt-1 text-gray-500">
            Parse and analyze source code for <strong>{project.name}</strong>
          </p>
        </div>

        {/* Cost Estimate (only show before indexing starts) */}
        {project.status === 'uploaded' && !indexingJob && (
          <div className="mb-6">
            <CostEstimate
              estimate={estimate || null}
              isLoading={estimateLoading}
              error={estimateError as Error | null}
            />
          </div>
        )}

        {/* Indexing Progress */}
        <div className="mb-6">
          <IndexingProgress
            job={indexingJob || null}
            onStart={handleStartIndexing}
            onCancel={handleCancelIndexing}
            isStarting={startIndexing.isPending}
            isCancelling={cancelIndexing.isPending}
          />
        </div>

        {/* Activity Log */}
        {logs.length > 0 && (
          <ActivityLog logs={logs} maxHeight={300} />
        )}

        {/* Help text */}
        {!indexingJob && (
          <div className="mt-6 bg-gray-50 rounded-lg p-4">
            <h4 className="text-sm font-medium text-gray-700 mb-2">What happens during indexing?</h4>
            <ol className="text-sm text-gray-600 space-y-2">
              <li><strong>1. Parsing:</strong> Analyze source code using Tree-sitter AST parser</li>
              <li><strong>2. Enriching:</strong> (Optional) Add semantic metadata using LLM</li>
              <li><strong>3. Embedding:</strong> (Optional) Generate vector embeddings for semantic search</li>
              <li><strong>4. Finalizing:</strong> Build graph indexes and prepare for querying</li>
            </ol>
          </div>
        )}
      </div>
    </Layout>
  )
}
