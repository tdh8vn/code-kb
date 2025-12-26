/**
 * Code Embedding Types
 *
 * Types for code embedding operations using voyage-code-3 model.
 * Code embedding generates embeddings for code snippets (Function/Method bodies)
 * using AST-aware chunking to handle large code.
 */

// ============================================================================
// STATISTICS
// ============================================================================

/**
 * Code embedding statistics for a project
 */
export interface CodeEmbeddingStats {
  /** Total callable entities (Function/Method) in project */
  total_entities: number
  /** Entities with code chunks created */
  chunked_entities: number
  /** Entities waiting for chunking */
  pending_chunk_entities: number
  /** Total CodeChunk nodes created */
  total_chunks: number
  /** CodeChunks with embeddings generated */
  embedded_chunks: number
  /** CodeChunks waiting for embedding */
  pending_chunks: number
}

// ============================================================================
// EMBEDDING RESULTS
// ============================================================================

/**
 * Result of a full code embedding operation
 */
export interface CodeEmbeddingResult {
  /** Number of entities processed for chunking */
  entities_chunked: number
  /** Number of code chunks created */
  chunks_created: number
  /** Number of chunks embedded */
  chunks_embedded: number
  /** Number of failures */
  failures: number
  /** Duration in seconds */
  duration_secs: number
}

/**
 * Result of embedding a single entity
 */
export interface SingleEntityEmbeddingResult {
  /** Qualified name of the entity */
  qualified_name: string
  /** Number of chunks created */
  chunks_created: number
  /** Number of chunks embedded */
  chunks_embedded: number
  /** Status message */
  message: string
}

// ============================================================================
// EMBEDDING STATUS
// ============================================================================

/**
 * Code embedding status for display
 */
export type CodeEmbeddingStatus = 'idle' | 'running' | 'completed' | 'error'

/**
 * Combined code embedding state for UI
 */
export interface CodeEmbeddingState {
  /** Current status */
  status: CodeEmbeddingStatus
  /** Statistics */
  stats: CodeEmbeddingStats | null
  /** Last result */
  lastResult: CodeEmbeddingResult | null
  /** Error message if any */
  error: string | null
  /** Whether embedding is available (VOYAGE_API_KEY configured) */
  isConfigured: boolean
}

// ============================================================================
// PROGRESS
// ============================================================================

/**
 * Code embedding progress information
 */
export interface CodeEmbeddingProgress {
  /** Current phase: "chunking" or "embedding" */
  phase: 'chunking' | 'embedding'
  /** Current item being processed */
  current: number
  /** Total items to process */
  total: number
  /** Percentage complete (0-100) */
  percentage: number
}
