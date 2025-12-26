/**
 * SummaryEmbeddingPanel Component
 *
 * Panel for managing summary embeddings using voyage-3.5 model.
 * Allows users to:
 * - View embedding statistics (chunks and parents)
 * - Start full embedding process
 * - Embed chunks or parents separately
 */

import { useState, useEffect, useCallback } from 'react'
import {
  Sparkles,
  Database,
  FileText,
  Loader2,
  CheckCircle,
  AlertCircle,
  Play,
  RefreshCw,
} from 'lucide-react'
import { Button } from '@/components/ui'
import { summaryEmbeddingApi } from '@/services/api/summary-embedding'
import type { SummaryEmbeddingStats, EmbeddingResult } from '@/types/summary-embedding'

interface SummaryEmbeddingPanelProps {
  projectId: string
  projectStatus: string
}

type EmbeddingMode = 'full' | 'chunks' | 'parents'

interface EmbeddingOptions {
  mode: EmbeddingMode
  force: boolean
}

export function SummaryEmbeddingPanel({
  projectId,
  projectStatus,
}: SummaryEmbeddingPanelProps) {
  // State
  const [stats, setStats] = useState<SummaryEmbeddingStats | null>(null)
  const [isLoading, setIsLoading] = useState(true)
  const [isRunning, setIsRunning] = useState(false)
  const [error, setError] = useState<string | null>(null)
  const [lastResult, setLastResult] = useState<EmbeddingResult | null>(null)
  const [isConfigured, setIsConfigured] = useState(true)

  // Load stats
  const loadStats = useCallback(async () => {
    try {
      setIsLoading(true)
      setError(null)
      const data = await summaryEmbeddingApi.getStats(projectId)
      setStats(data)
      setIsConfigured(true)
    } catch (err: unknown) {
      if (err && typeof err === 'object' && 'response' in err) {
        const axiosError = err as { response?: { status?: number; data?: { message?: string } } }
        if (axiosError.response?.status === 400) {
          const message = axiosError.response?.data?.message || ''
          if (message.includes('not configured') || message.includes('VOYAGE_API_KEY')) {
            setIsConfigured(false)
            setError('Summary embedding service not configured. Set VOYAGE_API_KEY in environment.')
            return
          }
        }
      }
      setError('Failed to load embedding statistics')
    } finally {
      setIsLoading(false)
    }
  }, [projectId])

  useEffect(() => {
    if (projectStatus === 'enriched') {
      loadStats()
    }
  }, [projectId, projectStatus, loadStats])

  // Run embedding
  const runEmbedding = async (options: EmbeddingOptions) => {
    const { mode, force } = options
    try {
      setIsRunning(true)
      setError(null)

      let result: EmbeddingResult

      switch (mode) {
        case 'chunks': {
          const chunkResult = await summaryEmbeddingApi.embedChunks(projectId, force)
          result = {
            chunks_embedded: chunkResult.chunks_embedded,
            parents_embedded: 0,
            failures: 0,
            tokens_used: 0,
          }
          break
        }
        case 'parents': {
          const parentResult = await summaryEmbeddingApi.embedParents(projectId, force)
          result = {
            chunks_embedded: 0,
            parents_embedded: parentResult.parents_embedded,
            failures: 0,
            tokens_used: 0,
          }
          break
        }
        default:
          result = await summaryEmbeddingApi.startFullEmbedding(projectId, force)
      }

      setLastResult(result)
      // Reload stats after embedding
      await loadStats()
    } catch (err: unknown) {
      if (err && typeof err === 'object' && 'message' in err) {
        setError((err as Error).message)
      } else {
        setError('Failed to run embedding')
      }
    } finally {
      setIsRunning(false)
    }
  }

  // Calculate progress
  const progress = stats ? summaryEmbeddingApi.calculateProgress(stats) : 0
  const isComplete = stats ? summaryEmbeddingApi.isComplete(stats) : false
  const hasItems = stats ? summaryEmbeddingApi.hasItemsToEmbed(stats) : false

  // Only show for enriched projects
  if (projectStatus !== 'enriched') {
    return null
  }

  // Loading state
  if (isLoading) {
    return (
      <div className="bg-white border rounded-lg p-6">
        <div className="flex items-center gap-2">
          <Loader2 className="h-5 w-5 animate-spin text-gray-400" />
          <span className="text-gray-500">Loading embedding statistics...</span>
        </div>
      </div>
    )
  }

  // Not configured state
  if (!isConfigured) {
    return (
      <div className="bg-amber-50 border border-amber-200 rounded-lg p-6">
        <div className="flex items-start gap-3">
          <AlertCircle className="h-5 w-5 text-amber-600 flex-shrink-0 mt-0.5" />
          <div>
            <h3 className="font-medium text-amber-800">Summary Embedding Not Configured</h3>
            <p className="text-sm text-amber-700 mt-1">
              Set <code className="bg-amber-100 px-1 rounded">VOYAGE_API_KEY</code> environment variable to enable summary embeddings.
            </p>
            <p className="text-xs text-amber-600 mt-2">
              voyage-3.5 is used for multilingual text embeddings ($0.06/M tokens, 200M free tier).
            </p>
          </div>
        </div>
      </div>
    )
  }

  return (
    <div className="bg-white border rounded-lg p-6">
      {/* Header */}
      <div className="flex items-center justify-between mb-4">
        <div className="flex items-center gap-2">
          <Sparkles className="h-5 w-5 text-purple-600" />
          <h3 className="font-semibold text-gray-900">Summary Embedding</h3>
          {isComplete && (
            <span className="flex items-center gap-1 text-xs text-green-600 bg-green-50 px-2 py-0.5 rounded-full">
              <CheckCircle className="h-3 w-3" />
              Complete
            </span>
          )}
        </div>
        <Button
          variant="ghost"
          size="sm"
          onClick={loadStats}
          disabled={isRunning}
        >
          <RefreshCw className={`h-4 w-4 ${isRunning ? 'animate-spin' : ''}`} />
        </Button>
      </div>

      {/* No items warning */}
      {stats && !hasItems && (
        <div className="bg-amber-50 border border-amber-200 rounded-lg p-4 mb-4">
          <div className="flex items-start gap-2">
            <AlertCircle className="h-4 w-4 text-amber-500 flex-shrink-0 mt-0.5" />
            <div>
              <p className="text-sm font-medium text-amber-800">No items available for embedding</p>
              <p className="text-xs text-amber-700 mt-1">
                This usually means:
              </p>
              <ul className="text-xs text-amber-700 mt-1 list-disc ml-4 space-y-0.5">
                <li>SummaryChunk nodes have not been created during enrichment</li>
                <li>No enriched parent nodes (Function, Class, Module) exist</li>
              </ul>
              <p className="text-xs text-amber-600 mt-2">
                Try re-running enrichment or check enrichment templates.
              </p>
            </div>
          </div>
        </div>
      )}

      {/* Stats grid */}
      {stats && hasItems && (
        <div className="grid grid-cols-2 gap-4 mb-4">
          {/* Chunks stats */}
          <div className="bg-gray-50 rounded-lg p-4">
            <div className="flex items-center gap-2 mb-2">
              <FileText className="h-4 w-4 text-gray-500" />
              <span className="text-sm font-medium text-gray-700">Summary Chunks</span>
            </div>
            <div className="flex items-baseline gap-2">
              <span className="text-2xl font-bold text-gray-900">{stats.embedded_chunks}</span>
              <span className="text-sm text-gray-500">/ {stats.total_chunks}</span>
            </div>
            {stats.pending_chunks > 0 && (
              <p className="text-xs text-amber-600 mt-1">
                {stats.pending_chunks} pending
              </p>
            )}
          </div>

          {/* Parents stats */}
          <div className="bg-gray-50 rounded-lg p-4">
            <div className="flex items-center gap-2 mb-2">
              <Database className="h-4 w-4 text-gray-500" />
              <span className="text-sm font-medium text-gray-700">Parent Nodes</span>
            </div>
            <div className="flex items-baseline gap-2">
              <span className="text-2xl font-bold text-gray-900">{stats.embedded_parents}</span>
              <span className="text-sm text-gray-500">/ {stats.total_parents}</span>
            </div>
            {stats.pending_parents > 0 && (
              <p className="text-xs text-amber-600 mt-1">
                {stats.pending_parents} pending
              </p>
            )}
          </div>
        </div>
      )}

      {/* Progress bar */}
      {stats && hasItems && !isComplete && (
        <div className="mb-4">
          <div className="flex justify-between text-xs text-gray-500 mb-1">
            <span>Progress</span>
            <span>{progress}%</span>
          </div>
          <div className="h-2 bg-gray-200 rounded-full overflow-hidden">
            <div
              className="h-full bg-purple-600 transition-all duration-300"
              style={{ width: `${progress}%` }}
            />
          </div>
        </div>
      )}

      {/* Error display */}
      {error && (
        <div className="bg-red-50 border border-red-200 rounded-lg p-3 mb-4">
          <div className="flex items-start gap-2">
            <AlertCircle className="h-4 w-4 text-red-500 flex-shrink-0 mt-0.5" />
            <p className="text-sm text-red-700">{error}</p>
          </div>
        </div>
      )}

      {/* Last result display */}
      {lastResult && !error && (
        <div className="bg-green-50 border border-green-200 rounded-lg p-3 mb-4">
          <div className="flex items-start gap-2">
            <CheckCircle className="h-4 w-4 text-green-500 flex-shrink-0 mt-0.5" />
            <p className="text-sm text-green-700">
              Embedded {lastResult.chunks_embedded} chunks and {lastResult.parents_embedded} parents
            </p>
          </div>
        </div>
      )}

      {/* Action buttons */}
      <div className="flex flex-wrap gap-2">
        {/* Primary button: Start embedding or show complete status */}
        {!isComplete && (
          <Button
            onClick={() => runEmbedding({ mode: 'full', force: false })}
            disabled={isRunning || !hasItems}
            className="flex items-center gap-2"
          >
            {isRunning ? (
              <Loader2 className="h-4 w-4 animate-spin" />
            ) : (
              <Play className="h-4 w-4" />
            )}
            {isRunning ? 'Running...' : 'Start Full Embedding'}
          </Button>
        )}

        {/* Re-embed button: Shows when embedding is complete */}
        {isComplete && hasItems && (
          <Button
            variant="outline"
            onClick={() => runEmbedding({ mode: 'full', force: true })}
            disabled={isRunning}
            className="flex items-center gap-2 border-purple-300 text-purple-700 hover:bg-purple-50"
          >
            {isRunning ? (
              <Loader2 className="h-4 w-4 animate-spin" />
            ) : (
              <RefreshCw className="h-4 w-4" />
            )}
            {isRunning ? 'Re-embedding...' : 'Re-embed All'}
          </Button>
        )}

        {/* Partial embedding buttons */}
        {stats && stats.pending_chunks > 0 && (
          <Button
            variant="outline"
            onClick={() => runEmbedding({ mode: 'chunks', force: false })}
            disabled={isRunning}
            className="flex items-center gap-2"
          >
            <FileText className="h-4 w-4" />
            Embed Chunks ({stats.pending_chunks})
          </Button>
        )}

        {stats && stats.pending_parents > 0 && (
          <Button
            variant="outline"
            onClick={() => runEmbedding({ mode: 'parents', force: false })}
            disabled={isRunning}
            className="flex items-center gap-2"
          >
            <Database className="h-4 w-4" />
            Embed Parents ({stats.pending_parents})
          </Button>
        )}

        {/* Force re-embed individual buttons when complete */}
        {isComplete && stats && stats.total_chunks > 0 && (
          <Button
            variant="ghost"
            size="sm"
            onClick={() => runEmbedding({ mode: 'chunks', force: true })}
            disabled={isRunning}
            className="flex items-center gap-1 text-xs text-gray-500 hover:text-purple-600"
          >
            <RefreshCw className="h-3 w-3" />
            Re-embed Chunks
          </Button>
        )}

        {isComplete && stats && stats.total_parents > 0 && (
          <Button
            variant="ghost"
            size="sm"
            onClick={() => runEmbedding({ mode: 'parents', force: true })}
            disabled={isRunning}
            className="flex items-center gap-1 text-xs text-gray-500 hover:text-purple-600"
          >
            <RefreshCw className="h-3 w-3" />
            Re-embed Parents
          </Button>
        )}
      </div>

      {/* Help text */}
      <p className="text-xs text-gray-500 mt-4">
        Uses voyage-3.5 model (1024-dim) for semantic search over code documentation.
        Embedding enables natural language queries on enriched summaries.
      </p>
    </div>
  )
}
