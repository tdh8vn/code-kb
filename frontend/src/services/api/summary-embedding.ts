/**
 * Summary Embedding API Service
 *
 * API client for summary embedding operations:
 * - Get embedding statistics
 * - Start full embedding process
 * - Embed chunks only
 * - Embed parents only
 */

import { apiClient } from '@/lib/api'
import type {
  SummaryEmbeddingStats,
  EmbeddingResult,
  ChunkEmbeddingResult,
  ParentEmbeddingResult,
} from '@/types/summary-embedding'

// ============================================================================
// API CLIENT
// ============================================================================

export const summaryEmbeddingApi = {
  /**
   * Get embedding statistics for a project
   *
   * @param projectId - Project ID
   * @returns Embedding statistics (total/embedded/pending counts for chunks and parents)
   */
  async getStats(projectId: string): Promise<SummaryEmbeddingStats> {
    const response = await apiClient.get<SummaryEmbeddingStats>(
      `/projects/${projectId}/embedding/summary/stats`
    )
    return response.data
  },

  /**
   * Start full embedding process (chunks + parents)
   *
   * @param projectId - Project ID
   * @param force - If true, re-embed all entities regardless of existing embeddings
   * @returns Result with counts of embedded items
   * @throws Error if VOYAGE_API_KEY is not configured
   */
  async startFullEmbedding(projectId: string, force: boolean = false): Promise<EmbeddingResult> {
    const response = await apiClient.post<EmbeddingResult>(
      `/projects/${projectId}/embedding/summary/start`,
      null,
      { params: { force } }
    )
    return response.data
  },

  /**
   * Embed only SummaryChunk nodes
   *
   * @param projectId - Project ID
   * @param force - If true, re-embed all chunks regardless of existing embeddings
   * @returns Result with count of chunks embedded
   * @throws Error if VOYAGE_API_KEY is not configured
   */
  async embedChunks(projectId: string, force: boolean = false): Promise<ChunkEmbeddingResult> {
    const response = await apiClient.post<ChunkEmbeddingResult>(
      `/projects/${projectId}/embedding/summary/chunks`,
      null,
      { params: { force } }
    )
    return response.data
  },

  /**
   * Embed only parent nodes
   *
   * @param projectId - Project ID
   * @param force - If true, re-embed all parents regardless of existing embeddings
   * @returns Result with count of parents embedded
   * @throws Error if VOYAGE_API_KEY is not configured
   */
  async embedParents(projectId: string, force: boolean = false): Promise<ParentEmbeddingResult> {
    const response = await apiClient.post<ParentEmbeddingResult>(
      `/projects/${projectId}/embedding/summary/parents`,
      null,
      { params: { force } }
    )
    return response.data
  },

  /**
   * Check if embedding service is configured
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
   * Calculate completion percentage for embedding
   *
   * @param stats - Embedding statistics
   * @returns Percentage of completion (0-100)
   */
  calculateProgress(stats: SummaryEmbeddingStats): number {
    const totalItems = stats.total_chunks + stats.total_parents
    const embeddedItems = stats.embedded_chunks + stats.embedded_parents

    if (totalItems === 0) return 0 // No items means 0% progress, not 100%
    return Math.round((embeddedItems / totalItems) * 100)
  },

  /**
   * Check if embedding is complete
   *
   * @param stats - Embedding statistics
   * @returns true if there are items AND all are embedded
   */
  isComplete(stats: SummaryEmbeddingStats): boolean {
    const totalItems = stats.total_chunks + stats.total_parents
    // Only complete if there are items AND all are embedded
    return totalItems > 0 && stats.pending_chunks === 0 && stats.pending_parents === 0
  },

  /**
   * Check if there are items available to embed
   *
   * @param stats - Embedding statistics
   * @returns true if there are chunks or parents in the project
   */
  hasItemsToEmbed(stats: SummaryEmbeddingStats): boolean {
    return stats.total_chunks > 0 || stats.total_parents > 0
  },
}
