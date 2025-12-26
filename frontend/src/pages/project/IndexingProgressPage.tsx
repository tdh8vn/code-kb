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
import { FeatureMappingDialog } from '@/components/features'
import { Skeleton } from '@/components/ui'
import { ArrowLeft, AlertCircle, Settings, Sparkles, Search, Layers } from 'lucide-react'
import { useEffect, useState } from 'react'

// Generate unique log ID to avoid duplicate keys
const generateLogId = (() => {
  let counter = 0
  return () => `${Date.now()}-${++counter}`
})()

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

  // Indexing options - OFF by default, user can enable manually
  const [enableEnrichment, setEnableEnrichment] = useState(false)
  const [enableEmbedding, setEnableEmbedding] = useState(false)
  const [showOptions, setShowOptions] = useState(false)
  const [showFeatureDialog, setShowFeatureDialog] = useState(false)

  // Mock activity logs (in real app, these would come from WebSocket)
  const [logs, setLogs] = useState<LogEntry[]>([])

  // Add log when indexing status changes
  useEffect(() => {
    if (indexingJob) {
      const newLog: LogEntry = {
        id: generateLogId(),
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
          enable_enrichment: enableEnrichment,
          enable_embedding: enableEmbedding,
        },
      })
      setLogs([
        {
          id: generateLogId(),
          timestamp: new Date().toISOString(),
          level: 'info',
          message: `Starting indexing job... (Enrichment: ${enableEnrichment ? 'ON' : 'OFF'}, Embedding: ${enableEmbedding ? 'ON' : 'OFF'})`,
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

        {/* Indexing Options (only show before indexing starts) */}
        {project.status === 'uploaded' && !indexingJob && (
          <div className="mb-6">
            <div className="bg-white dark:bg-gray-800 border border-gray-200 dark:border-gray-700 rounded-lg p-4">
              <button
                onClick={() => setShowOptions(!showOptions)}
                className="flex items-center justify-between w-full text-left"
              >
                <div className="flex items-center gap-2">
                  <Settings className="h-5 w-5 text-gray-500" />
                  <span className="font-medium text-gray-900 dark:text-gray-100">Indexing Options</span>
                </div>
                <span className="text-sm text-gray-500">
                  {showOptions ? 'Hide' : 'Show'}
                </span>
              </button>

              {showOptions && (
                <div className="mt-4 space-y-4">
                  {/* LLM Enrichment Toggle */}
                  <label className="flex items-start gap-3 cursor-pointer">
                    <input
                      type="checkbox"
                      checked={enableEnrichment}
                      onChange={(e) => setEnableEnrichment(e.target.checked)}
                      className="mt-1 h-4 w-4 rounded border-gray-300 text-blue-600 focus:ring-blue-500"
                    />
                    <div className="flex-1">
                      <div className="flex items-center gap-2">
                        <Sparkles className="h-4 w-4 text-purple-500" />
                        <span className="font-medium text-gray-900 dark:text-gray-100">LLM Enrichment</span>
                      </div>
                      <p className="text-sm text-gray-500 dark:text-gray-400 mt-1">
                        Use AI to extract semantic metadata (business purpose, complexity, patterns, etc.).
                        Requires ORCHESTRATOR_API_KEY to be configured.
                      </p>
                    </div>
                  </label>

                  {/* Embedding Toggle */}
                  <label className="flex items-start gap-3 cursor-pointer">
                    <input
                      type="checkbox"
                      checked={enableEmbedding}
                      onChange={(e) => setEnableEmbedding(e.target.checked)}
                      className="mt-1 h-4 w-4 rounded border-gray-300 text-blue-600 focus:ring-blue-500"
                    />
                    <div className="flex-1">
                      <div className="flex items-center gap-2">
                        <Search className="h-4 w-4 text-green-500" />
                        <span className="font-medium text-gray-900 dark:text-gray-100">Vector Embeddings</span>
                      </div>
                      <p className="text-sm text-gray-500 dark:text-gray-400 mt-1">
                        Generate vector embeddings for semantic code search.
                        Enables natural language queries like "find authentication functions".
                      </p>
                    </div>
                  </label>

                  {/* Business Feature Mapping (for enrichment) */}
                  {enableEnrichment && (
                    <div className="pt-4 border-t border-gray-200 dark:border-gray-700">
                      <div className="flex items-start gap-3">
                        <div className="flex-1">
                          <div className="flex items-center gap-2">
                            <Layers className="h-4 w-4 text-purple-500" />
                            <span className="font-medium text-gray-900 dark:text-gray-100">
                              Business Feature Mapping
                            </span>
                            <span className="text-xs px-2 py-0.5 bg-purple-100 text-purple-700 dark:bg-purple-900/30 dark:text-purple-300 rounded">
                              Recommended
                            </span>
                          </div>
                          <p className="text-sm text-gray-500 dark:text-gray-400 mt-1">
                            Define business features (e.g., "Payment", "Auth") to help LLM understand
                            code context during enrichment.
                          </p>
                        </div>
                        <button
                          onClick={() => setShowFeatureDialog(true)}
                          className="px-3 py-1.5 text-sm font-medium text-purple-600 dark:text-purple-400 border border-purple-300 dark:border-purple-700 rounded-lg hover:bg-purple-50 dark:hover:bg-purple-900/20 transition-colors"
                        >
                          Configure
                        </button>
                      </div>
                    </div>
                  )}

                  {/* Info Note */}
                  <div className="bg-blue-50 dark:bg-blue-900/20 border border-blue-200 dark:border-blue-800 rounded-lg p-3 text-sm text-blue-700 dark:text-blue-300">
                    <strong>Note:</strong> Both options can be enabled later by re-indexing.
                    Disabling them will result in faster indexing but reduced search capabilities.
                  </div>
                </div>
              )}
            </div>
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

      {/* Feature Mapping Dialog */}
      {id && (
        <FeatureMappingDialog
          projectId={id}
          open={showFeatureDialog}
          onOpenChange={setShowFeatureDialog}
        />
      )}
    </Layout>
  )
}
