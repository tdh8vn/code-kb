/**
 * CodeEmbeddingPanel Component
 *
 * Panel for managing code embeddings using voyage-code-3 model.
 * Allows users to:
 * - View code embedding statistics (entities and chunks)
 * - Start full embedding process (chunk + embed)
 * - Monitor progress
 */

import { useState, useEffect, useCallback } from 'react'
import {
  Code2,
  Boxes,
  FileCode,
  Loader2,
  CheckCircle,
  AlertCircle,
  Play,
  RefreshCw,
} from 'lucide-react'
import { Button } from '@/components/ui'
import { codeEmbeddingApi } from '@/services/api/code-embedding'
import type { CodeEmbeddingStats, CodeEmbeddingResult } from '@/types/code-embedding'

interface CodeEmbeddingPanelProps {
  projectId: string
  projectStatus: string
}

export function CodeEmbeddingPanel({
  projectId,
  projectStatus,
}: CodeEmbeddingPanelProps) {
  // State
  const [stats, setStats] = useState<CodeEmbeddingStats | null>(null)
  const [isLoading, setIsLoading] = useState(true)
  const [isRunning, setIsRunning] = useState(false)
  const [error, setError] = useState<string | null>(null)
  const [lastResult, setLastResult] = useState<CodeEmbeddingResult | null>(null)
  const [isConfigured, setIsConfigured] = useState(true)

  // Load stats
  const loadStats = useCallback(async () => {
    try {
      setIsLoading(true)
      setError(null)
      const data = await codeEmbeddingApi.getStats(projectId)
      setStats(data)
      setIsConfigured(true)
    } catch (err: unknown) {
      if (err && typeof err === 'object' && 'response' in err) {
        const axiosError = err as { response?: { status?: number; data?: { message?: string } } }
        if (axiosError.response?.status === 400) {
          const message = axiosError.response?.data?.message || ''
          if (message.includes('not configured') || message.includes('VOYAGE_API_KEY')) {
            setIsConfigured(false)
            setError('Code embedding service not configured. Set VOYAGE_API_KEY in environment.')
            return
          }
        }
      }
      setError('Failed to load code embedding statistics')
    } finally {
      setIsLoading(false)
    }
  }, [projectId])

  useEffect(() => {
    // Load stats when project is indexed or enriched
    if (projectStatus === 'indexed' || projectStatus === 'enriched') {
      loadStats()
    }
  }, [projectId, projectStatus, loadStats])

  // Run embedding
  const runEmbedding = async (force: boolean = false) => {
    try {
      setIsRunning(true)
      setError(null)

      const result = await codeEmbeddingApi.startEmbedding(projectId, force)
      setLastResult(result)

      // Reload stats after embedding
      await loadStats()
    } catch (err: unknown) {
      if (err && typeof err === 'object' && 'message' in err) {
        setError((err as Error).message)
      } else {
        setError('Failed to run code embedding')
      }
    } finally {
      setIsRunning(false)
    }
  }

  // Calculate progress
  const embeddingProgress = stats ? codeEmbeddingApi.calculateProgress(stats) : 0
  const chunkingProgress = stats ? codeEmbeddingApi.calculateChunkingProgress(stats) : 0
  const isComplete = stats ? codeEmbeddingApi.isComplete(stats) : false
  const hasEntities = stats ? codeEmbeddingApi.hasEntitiesToProcess(stats) : false
  const hasPending = stats ? codeEmbeddingApi.hasPendingItems(stats) : false

  // Only show for indexed/enriched projects
  if (projectStatus !== 'indexed' && projectStatus !== 'enriched') {
    return null
  }

  // Loading state
  if (isLoading) {
    return (
      <div className="bg-white border rounded-lg p-6">
        <div className="flex items-center gap-2">
          <Loader2 className="h-5 w-5 animate-spin text-gray-400" />
          <span className="text-gray-500">Loading code embedding statistics...</span>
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
            <h3 className="font-medium text-amber-800">Code Embedding Not Configured</h3>
            <p className="text-sm text-amber-700 mt-1">
              Set <code className="bg-amber-100 px-1 rounded">VOYAGE_API_KEY</code> environment variable to enable code embeddings.
            </p>
            <p className="text-xs text-amber-600 mt-2">
              voyage-code-3 is used for code-optimized embeddings ($0.18/M tokens).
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
          <Code2 className="h-5 w-5 text-blue-600" />
          <h3 className="font-semibold text-gray-900">Code Embedding</h3>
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

      {/* No entities warning */}
      {stats && !hasEntities && (
        <div className="bg-amber-50 border border-amber-200 rounded-lg p-4 mb-4">
          <div className="flex items-start gap-2">
            <AlertCircle className="h-4 w-4 text-amber-500 flex-shrink-0 mt-0.5" />
            <div>
              <p className="text-sm font-medium text-amber-800">No callable entities found</p>
              <p className="text-xs text-amber-700 mt-1">
                This project has no Function or Method nodes to embed.
                Ensure the project has been properly indexed.
              </p>
            </div>
          </div>
        </div>
      )}

      {/* Stats grid */}
      {stats && hasEntities && (
        <div className="grid grid-cols-2 gap-4 mb-4">
          {/* Entities stats */}
          <div className="bg-gray-50 rounded-lg p-4">
            <div className="flex items-center gap-2 mb-2">
              <Boxes className="h-4 w-4 text-gray-500" />
              <span className="text-sm font-medium text-gray-700">Entities</span>
            </div>
            <div className="flex items-baseline gap-2">
              <span className="text-2xl font-bold text-gray-900">{stats.chunked_entities}</span>
              <span className="text-sm text-gray-500">/ {stats.total_entities}</span>
            </div>
            {stats.pending_chunk_entities > 0 && (
              <p className="text-xs text-amber-600 mt-1">
                {stats.pending_chunk_entities} pending chunking
              </p>
            )}
          </div>

          {/* Chunks stats */}
          <div className="bg-gray-50 rounded-lg p-4">
            <div className="flex items-center gap-2 mb-2">
              <FileCode className="h-4 w-4 text-gray-500" />
              <span className="text-sm font-medium text-gray-700">Code Chunks</span>
            </div>
            <div className="flex items-baseline gap-2">
              <span className="text-2xl font-bold text-gray-900">{stats.embedded_chunks}</span>
              <span className="text-sm text-gray-500">/ {stats.total_chunks}</span>
            </div>
            {stats.pending_chunks > 0 && (
              <p className="text-xs text-amber-600 mt-1">
                {stats.pending_chunks} pending embedding
              </p>
            )}
          </div>
        </div>
      )}

      {/* Progress bars */}
      {stats && hasEntities && !isComplete && (
        <div className="space-y-3 mb-4">
          {/* Chunking progress */}
          {stats.pending_chunk_entities > 0 && (
            <div>
              <div className="flex justify-between text-xs text-gray-500 mb-1">
                <span>Chunking Progress</span>
                <span>{chunkingProgress}%</span>
              </div>
              <div className="h-2 bg-gray-200 rounded-full overflow-hidden">
                <div
                  className="h-full bg-indigo-500 transition-all duration-300"
                  style={{ width: `${chunkingProgress}%` }}
                />
              </div>
            </div>
          )}

          {/* Embedding progress */}
          <div>
            <div className="flex justify-between text-xs text-gray-500 mb-1">
              <span>Embedding Progress</span>
              <span>{embeddingProgress}%</span>
            </div>
            <div className="h-2 bg-gray-200 rounded-full overflow-hidden">
              <div
                className="h-full bg-blue-600 transition-all duration-300"
                style={{ width: `${embeddingProgress}%` }}
              />
            </div>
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
            <div className="text-sm text-green-700">
              <p>
                Processed {lastResult.entities_chunked} entities,
                created {lastResult.chunks_created} chunks,
                embedded {lastResult.chunks_embedded} chunks
              </p>
              <p className="text-xs text-green-600 mt-1">
                Duration: {lastResult.duration_secs.toFixed(2)}s
                {lastResult.failures > 0 && `, ${lastResult.failures} failures`}
              </p>
            </div>
          </div>
        </div>
      )}

      {/* Action buttons */}
      <div className="flex flex-wrap gap-2">
        {/* Primary button: Start embedding when there are pending items */}
        {hasPending && (
          <Button
            onClick={() => runEmbedding(false)}
            disabled={isRunning || !hasEntities}
            className="flex items-center gap-2"
          >
            {isRunning ? (
              <Loader2 className="h-4 w-4 animate-spin" />
            ) : (
              <Play className="h-4 w-4" />
            )}
            {isRunning ? 'Processing...' : 'Start Code Embedding'}
          </Button>
        )}

        {/* Re-embed All button: Always show when there are entities and no pending (complete or partially done) */}
        {hasEntities && !hasPending && (
          <Button
            variant="outline"
            onClick={() => runEmbedding(true)}
            disabled={isRunning}
            className="flex items-center gap-2 border-blue-300 text-blue-700 hover:bg-blue-50"
          >
            {isRunning ? (
              <Loader2 className="h-4 w-4 animate-spin" />
            ) : (
              <RefreshCw className="h-4 w-4" />
            )}
            {isRunning ? 'Re-embedding...' : 'Re-embed All'}
          </Button>
        )}

        {/* Force re-embed button: Always visible when there are chunks (for re-chunking with new config) */}
        {stats && stats.total_chunks > 0 && (
          <Button
            variant="ghost"
            size="sm"
            onClick={() => runEmbedding(true)}
            disabled={isRunning}
            className="flex items-center gap-1 text-xs text-gray-500 hover:text-blue-600"
            title="Delete all existing chunks and re-process with current chunking config"
          >
            <RefreshCw className="h-3 w-3" />
            Force Re-chunk & Re-embed
          </Button>
        )}

        {/* Fallback: If no other buttons show but we have entities, show a start button */}
        {hasEntities && !hasPending && stats && stats.total_chunks === 0 && (
          <Button
            onClick={() => runEmbedding(false)}
            disabled={isRunning}
            className="flex items-center gap-2"
          >
            {isRunning ? (
              <Loader2 className="h-4 w-4 animate-spin" />
            ) : (
              <Play className="h-4 w-4" />
            )}
            {isRunning ? 'Processing...' : 'Start Code Embedding'}
          </Button>
        )}
      </div>

      {/* Help text */}
      <div className="mt-4 space-y-1">
        <p className="text-xs text-gray-500">
          Uses voyage-code-3 model (1024-dim) for code-optimized semantic search.
        </p>
        <p className="text-xs text-gray-400">
          Code is chunked using AST-aware splitting that respects syntax boundaries.
          Large functions are split into multiple chunks while preserving code structure.
        </p>
      </div>
    </div>
  )
}
