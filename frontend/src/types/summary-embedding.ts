/**
 * Summary Embedding Types
 *
 * Types for summary embedding operations using voyage-3.5 model.
 */

// ============================================================================
// STATISTICS
// ============================================================================

/**
 * Summary embedding statistics for a project
 */
export interface SummaryEmbeddingStats {
  /** Total SummaryChunk nodes in project */
  total_chunks: number
  /** SummaryChunks with embeddings generated */
  embedded_chunks: number
  /** SummaryChunks waiting for embedding */
  pending_chunks: number
  /** Total enriched parent nodes (Function, Class, Module, DynamicNode) */
  total_parents: number
  /** Parents with summary embeddings */
  embedded_parents: number
  /** Parents waiting for embedding */
  pending_parents: number
}

// ============================================================================
// EMBEDDING RESULTS
// ============================================================================

/**
 * Result of a full embedding operation
 */
export interface EmbeddingResult {
  /** Number of chunks embedded */
  chunks_embedded: number
  /** Number of parents embedded */
  parents_embedded: number
  /** Number of failures */
  failures: number
  /** Total tokens used (estimated) */
  tokens_used: number
}

/**
 * Result of embedding chunks only
 */
export interface ChunkEmbeddingResult {
  /** Number of chunks embedded */
  chunks_embedded: number
  /** Whether force re-embed was used */
  force: boolean
  /** Status message */
  message: string
}

/**
 * Result of embedding parents only
 */
export interface ParentEmbeddingResult {
  /** Number of parents embedded */
  parents_embedded: number
  /** Whether force re-embed was used */
  force: boolean
  /** Status message */
  message: string
}

// ============================================================================
// EMBEDDING STATUS
// ============================================================================

/**
 * Embedding status for display
 */
export type EmbeddingStatus = 'idle' | 'running' | 'completed' | 'error'

/**
 * Combined embedding state for UI
 */
export interface EmbeddingState {
  /** Current status */
  status: EmbeddingStatus
  /** Statistics */
  stats: SummaryEmbeddingStats | null
  /** Last result */
  lastResult: EmbeddingResult | null
  /** Error message if any */
  error: string | null
  /** Whether embedding is available (VOYAGE_API_KEY configured) */
  isConfigured: boolean
}

// ============================================================================
// PROGRESS
// ============================================================================

/**
 * Embedding progress information
 */
export interface EmbeddingProgress {
  /** Current phase: "chunks" or "parents" */
  phase: 'chunks' | 'parents'
  /** Current item being processed */
  current: number
  /** Total items to process */
  total: number
  /** Percentage complete (0-100) */
  percentage: number
}
