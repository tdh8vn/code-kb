/**
 * Code Embedding API Service
 *
 * API client for code embedding operations:
 * - Get embedding statistics
 * - Start full embedding process (chunk + embed)
 * - Embed single entity
 */

import { apiClient } from '@/lib/api'
import type {
  CodeEmbeddingStats,
  CodeEmbeddingResult,
  SingleEntityEmbeddingResult,
} from '@/types/code-embedding'

// ============================================================================
// API CLIENT
// ============================================================================

export const codeEmbeddingApi = {
  /**
   * Get code embedding statistics for a project
   *
   * @param projectId - Project ID
   * @returns Code embedding statistics (entities, chunks, embedded counts)
   */
  async getStats(projectId: string): Promise<CodeEmbeddingStats> {
    const response = await apiClient.get<CodeEmbeddingStats>(
      `/projects/${projectId}/embedding/code/stats`
    )
    return response.data
  },

  /**
   * Start full code embedding process (chunking + embedding)
   *
   * This process:
   * 1. Finds Function/Method entities needing chunking
   * 2. Reads source code using file_path + start_line/end_line
   * 3. Chunks code using AST-aware chunking (respects syntax)
   * 4. Generates embeddings using voyage-code-3
   *
   * @param projectId - Project ID
   * @param force - If true, re-chunk and re-embed all entities
   * @returns Result with counts of chunked/embedded items
   * @throws Error if VOYAGE_API_KEY is not configured
   */
  async startEmbedding(projectId: string, force: boolean = false): Promise<CodeEmbeddingResult> {
    const response = await apiClient.post<CodeEmbeddingResult>(
      `/projects/${projectId}/embedding/code/start`,
      null,
      { params: { force } }
    )
    return response.data
  },

  /**
   * Embed a single entity by qualified name
   *
   * @param projectId - Project ID
   * @param qualifiedName - Qualified name of the entity (e.g., "pkg.Class.method")
   * @param force - If true, re-embed even if already embedded
   * @returns Result with entity details
   * @throws Error if entity not found or VOYAGE_API_KEY not configured
   */
  async embedSingleEntity(
    projectId: string,
    qualifiedName: string,
    force: boolean = false
  ): Promise<SingleEntityEmbeddingResult> {
    const response = await apiClient.post<SingleEntityEmbeddingResult>(
      `/projects/${projectId}/embedding/code/entity/${encodeURIComponent(qualifiedName)}`,
      null,
      { params: { force } }
    )
    return response.data
  },

  /**
   * Check if code embedding service is configured
   *
   * @param projectId - Project ID
   * @returns true if service is available, false if VOYAGE_API_KEY is missing
   */
  async isConfigured(projectId: string): Promise<boolean> {
    try {
      await this.getStats(projectId)
      return true
    } catch (error: unknown) {
      // Check if the error is due to service not configured
      if (error && typeof error === 'object' && 'response' in error) {
        const axiosError = error as { response?: { status?: number; data?: { message?: string } } }
        if (axiosError.response?.status === 400) {
          const message = axiosError.response?.data?.message || ''
          if (message.includes('not configured') || message.includes('VOYAGE_API_KEY')) {
            return false
          }
        }
      }
      // For other errors, assume it's configured but had a different issue
      return true
    }
  },

  /**
   * Calculate completion percentage for code embedding
   *
   * @param stats - Code embedding statistics
   * @returns Percentage of chunks embedded (0-100)
   */
  calculateProgress(stats: CodeEmbeddingStats): number {
    if (stats.total_chunks === 0) return 0
    return Math.round((stats.embedded_chunks / stats.total_chunks) * 100)
  },

  /**
   * Calculate chunking progress
   *
   * @param stats - Code embedding statistics
   * @returns Percentage of entities chunked (0-100)
   */
  calculateChunkingProgress(stats: CodeEmbeddingStats): number {
    if (stats.total_entities === 0) return 0
    return Math.round((stats.chunked_entities / stats.total_entities) * 100)
  },

  /**
   * Check if code embedding is complete
   *
   * @param stats - Code embedding statistics
   * @returns true if there are entities AND all chunks are embedded
   */
  isComplete(stats: CodeEmbeddingStats): boolean {
    // Complete when: entities exist, all chunked, and all embedded
    return (
      stats.total_entities > 0 &&
      stats.pending_chunk_entities === 0 &&
      stats.pending_chunks === 0
    )
  },

  /**
   * Check if chunking is complete
   *
   * @param stats - Code embedding statistics
   * @returns true if all entities are chunked
   */
  isChunkingComplete(stats: CodeEmbeddingStats): boolean {
    return stats.total_entities > 0 && stats.pending_chunk_entities === 0
  },

  /**
   * Check if there are entities available to process
   *
   * @param stats - Code embedding statistics
   * @returns true if there are callable entities in the project
   */
  hasEntitiesToProcess(stats: CodeEmbeddingStats): boolean {
    return stats.total_entities > 0
  },

  /**
   * Check if there are pending items (either chunking or embedding)
   *
   * @param stats - Code embedding statistics
   * @returns true if there are pending operations
   */
  hasPendingItems(stats: CodeEmbeddingStats): boolean {
    return stats.pending_chunk_entities > 0 || stats.pending_chunks > 0
  },
}
