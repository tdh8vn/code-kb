# Embedding Strategy Specification

## Scope
- **IN SCOPE**: Chunking + Embedding (Summary + Code)
- **OUT OF SCOPE**: Search, Reranking, Query routing

---

## 1. Current State Analysis

### Infrastructure Available
- **SummaryChunk nodes**: Schema + Service implemented, NO embedding yet
- **CodeChunk nodes**: Schema only, NO service, NO embedding
- **FalkorDB vector indexes**: Defined but unused
- **Existing OpenRouter Client**: text-embedding-3-large (will switch to Voyage)

### Existing Schema (graph_schema.rs)

```
┌─────────────────────────────────────────────────────────────┐
│                    Parent Node                               │
│     (Function, Method, Class, Module, DynamicNode)          │
├─────────────────────────────────────────────────────────────┤
│  HAS_SUMMARY_CHUNK           │          HAS_CODE_CHUNK      │
│         ↓                    │                ↓              │
│  ┌──────────────────┐        │    ┌───────────────────┐     │
│  │  SummaryChunk    │        │    │   CodeChunk       │     │
│  ├──────────────────┤        │    ├───────────────────┤     │
│  │ chunk_type       │        │    │ start_line        │     │
│  │ content          │        │    │ end_line          │     │
│  │ embedding        │        │    │ content           │     │
│  │ chunk_index      │        │    │ overlap_prev      │     │
│  │ parent_qn        │        │    │ overlap_next      │     │
│  └──────────────────┘        │    │ embedding         │     │
│                              │    │ parent_qn         │     │
│                              │    └───────────────────┘     │
└─────────────────────────────────────────────────────────────┘
```

### What's Implemented vs Missing

| Component | Status | Notes |
|-----------|--------|-------|
| SummaryChunk schema | ✅ Done | graph_schema.rs |
| SummaryChunkService | ✅ Done | Creates chunks by section type |
| SummaryChunk embedding | ❌ Missing | Need voyage-3 |
| CodeChunk schema | ✅ Done | graph_schema.rs |
| CodeChunkService | ❌ Missing | Need to create |
| CodeChunk embedding | ❌ Missing | Need voyage-code-3 |

---

## 2. Chunking Strategy (From Research Document)

### 2.1 Key Principles

Based on research, chunking code requires different approach than text:

| Principle | Description | Implementation |
|-----------|-------------|----------------|
| **Structure-based** | Chunk by code structure (class, function) not fixed size | ✅ Already done via tree-sitter |
| **Recursive** | Long entities → recursively split | Need for long functions |
| **Overlap** | 10-20% overlap at boundaries | Schema has overlap_prev/next |
| **Parent-Child** | Small chunks for search, large for context | Schema supports via parent_qn |
| **Summary Index** | Embed summaries for semantic bridge | SummaryChunk already does this |

### 2.2 SummaryChunk Strategy (Already Implemented)

SummaryChunkService already chunks by semantic sections:

```
FunctionStructuredSummary (from V2 enrichment):
├── overview        (200-400 words) → SummaryChunk #0
├── logic_steps     (500-1500 words) → SummaryChunk #1
├── io_description  (...)            → SummaryChunk #2
├── error_handling  (...)            → SummaryChunk #3
├── dependencies    (...)            → SummaryChunk #4
└── usage_example   (...)            → SummaryChunk #5
```

**Current**: Chunks created ✅, Embeddings missing ❌

**Action**: Add embedding generation to existing chunks

### 2.3 CodeChunk Strategy (Need to Implement)

**Techniques to Implement:**

| # | Technique | Description | Status |
|---|-----------|-------------|--------|
| C1 | Token Estimation | Estimate tokens from char count (code.len() / 4) | ❌ Implement |
| C2 | Short Code Path | Single chunk for ≤512 tokens | ❌ Implement |
| C3 | Long Code Path | Multiple overlapping chunks for >512 tokens | ❌ Implement |
| C4 | Overlap Calculation | 64-token overlap (12.5%) between chunks | ❌ Implement |
| C5 | Natural Boundary Split | Split at empty lines, comments, braces, semicolons | ❌ Implement |
| C6 | Line Number Tracking | Track start_line, end_line for each chunk | ❌ Implement |
| C7 | Overlap Metadata | Store overlap_prev, overlap_next values | ❌ Implement |

For source code, need smart chunking with overlap:

```
┌─────────────────────────────────────────────────────────────────────┐
│                     CODE CHUNKING ALGORITHM                          │
├─────────────────────────────────────────────────────────────────────┤
│                                                                      │
│  INPUT: Function/Method source_code                                  │
│                                                                      │
│  CASE 1: Short code (≤512 tokens / ~2000 chars)                     │
│  ┌─────────────────────────────────────────────────────────────┐    │
│  │  → Single CodeChunk                                          │    │
│  │  → No overlap needed                                         │    │
│  │  → chunk_index = 0                                           │    │
│  └─────────────────────────────────────────────────────────────┘    │
│                                                                      │
│  CASE 2: Long code (>512 tokens)                                    │
│  ┌─────────────────────────────────────────────────────────────┐    │
│  │  → Split into multiple chunks                                │    │
│  │  → Max chunk size: 512 tokens (~2000 chars)                  │    │
│  │  → Overlap: 64 tokens (~256 chars / 10-15%)                  │    │
│  │  → Split at natural boundaries (empty lines, comments)       │    │
│  │                                                               │    │
│  │  Example: 1500 token function                                │    │
│  │                                                               │    │
│  │  ┌────────────────┐                                          │    │
│  │  │ Chunk 0        │ lines 1-50                               │    │
│  │  │ (512 tokens)   │ overlap_next = 64                        │    │
│  │  └────────────────┘                                          │    │
│  │         ↓ overlap                                            │    │
│  │  ┌────────────────┐                                          │    │
│  │  │ Chunk 1        │ lines 45-95                              │    │
│  │  │ (512 tokens)   │ overlap_prev = 64, overlap_next = 64     │    │
│  │  └────────────────┘                                          │    │
│  │         ↓ overlap                                            │    │
│  │  ┌────────────────┐                                          │    │
│  │  │ Chunk 2        │ lines 90-120                             │    │
│  │  │ (476 tokens)   │ overlap_prev = 64                        │    │
│  │  └────────────────┘                                          │    │
│  └─────────────────────────────────────────────────────────────┘    │
│                                                                      │
└─────────────────────────────────────────────────────────────────────┘
```

### 2.4 Token Estimation

```rust
// Simple approximation for code
fn estimate_tokens(code: &str) -> usize {
    // Code averages ~4 chars per token
    code.len() / 4
}

// More accurate: use tiktoken or similar
// voyage-code-3 uses similar tokenization to GPT
```

### 2.5 Split at Natural Boundaries (C5 Detail)

When splitting long code, prefer to split at:
1. **Empty lines** (between logical blocks) - Priority 1
2. **Comments** (indicates new section) - Priority 2
3. **Closing braces `}`** (end of block) - Priority 3
4. **After semicolons/statements `;`** (complete expression) - Priority 4

**Algorithm:**

```rust
/// Configuration for boundary detection
struct BoundaryConfig {
    search_window: usize,  // Characters to search around target (default: 256)
}

/// Boundary types with priority scores
enum BoundaryType {
    EmptyLine,      // Score: 100 (best)
    Comment,        // Score: 80
    ClosingBrace,   // Score: 60
    Semicolon,      // Score: 40
    FallbackTarget, // Score: 0 (use target_pos if nothing found)
}

/// Find best split point near target position
fn find_split_point(code: &str, target_pos: usize, config: &BoundaryConfig) -> SplitResult {
    let start = target_pos.saturating_sub(config.search_window);
    let end = (target_pos + config.search_window).min(code.len());
    let search_region = &code[start..end];

    // Search for boundaries in order of priority
    let mut best_boundary: Option<(usize, BoundaryType)> = None;

    // 1. Find empty lines (highest priority)
    if let Some(pos) = find_empty_line(search_region, target_pos - start) {
        best_boundary = Some((start + pos, BoundaryType::EmptyLine));
    }

    // 2. Find comment start (if no empty line)
    if best_boundary.is_none() {
        if let Some(pos) = find_comment_start(search_region, target_pos - start) {
            best_boundary = Some((start + pos, BoundaryType::Comment));
        }
    }

    // 3. Find closing brace
    if best_boundary.is_none() {
        if let Some(pos) = find_closing_brace(search_region, target_pos - start) {
            best_boundary = Some((start + pos + 1, BoundaryType::ClosingBrace)); // After brace
        }
    }

    // 4. Find semicolon
    if best_boundary.is_none() {
        if let Some(pos) = find_semicolon(search_region, target_pos - start) {
            best_boundary = Some((start + pos + 1, BoundaryType::Semicolon)); // After semicolon
        }
    }

    // 5. Fallback to target position
    best_boundary.unwrap_or((target_pos, BoundaryType::FallbackTarget))
}

/// Detect empty lines (two consecutive newlines with only whitespace)
fn find_empty_line(region: &str, near_pos: usize) -> Option<usize> {
    // Look for \n\s*\n pattern closest to near_pos
    // Return position after the empty line
}

/// Detect comment start (// or /* depending on language)
fn find_comment_start(region: &str, near_pos: usize) -> Option<usize> {
    // Look for // or /* closest to near_pos
    // Return position at start of comment line
}
```

**Language-Aware Considerations:**

| Language | Comment Style | Block End | Statement End |
|----------|---------------|-----------|---------------|
| Rust/Java/C++ | `//`, `/* */` | `}` | `;` |
| Python | `#` | dedent | newline |
| JavaScript | `//`, `/* */` | `}` | `;` or newline |
| Go | `//`, `/* */` | `}` | newline |

**Implementation Note:** Start with language-agnostic approach (detect common patterns), refine for language-specific handling in future iterations.

### 2.6 Parent-Child Retrieval Pattern

Research recommends:
- **Child chunks**: 200-400 tokens (for precise search)
- **Parent context**: 3-5x larger (600-1000 tokens)

Our design:
- **SummaryChunk**: Child for semantic search (each section ~200-500 tokens)
- **CodeChunk**: Child for code search (max 512 tokens each)
- **Parent**: Full Function/Class node (retrieve via parent_qualified_name)

```
Search Flow (future):
1. Vector search on SummaryChunk/CodeChunk (children)
2. Get parent_qualified_name from matched chunks
3. Retrieve full parent node for complete context
4. Pass to LLM with full context
```

### 2.7 Chunking Techniques Summary

| Category | Technique | Status | Implementation Location |
|----------|-----------|--------|------------------------|
| **SummaryChunk** | | | |
| S1 | Section-based chunking | ✅ Done | `summary_chunk_service.rs` |
| S2 | Add embedding to chunks | ❌ TODO | `embedding_service.rs` |
| **CodeChunk** | | | |
| C1 | Token estimation | ❌ TODO | `code_chunk_service.rs` |
| C2 | Short code (single chunk) | ❌ TODO | `code_chunk_service.rs` |
| C3 | Long code (multiple chunks) | ❌ TODO | `code_chunk_service.rs` |
| C4 | Overlap calculation (64 tokens) | ❌ TODO | `code_chunk_service.rs` |
| C5 | Natural boundary split | ❌ TODO | `code_chunk_service.rs` |
| C6 | Line number tracking | ❌ TODO | `code_chunk_service.rs` |
| C7 | Overlap metadata | ❌ TODO | `code_chunk_service.rs` |
| C8 | Add embedding to chunks | ❌ TODO | `embedding_service.rs` |

**Total: 2 techniques done, 8 techniques to implement**

---

## 3. Embedding Approaches Analysis

### Approach 1: Summary-Only Embedding (User suggestion #1)
**Description**: Embed only enrichment data (summary, business_purpose, etc.) using multilingual model

| Aspect | Rating | Notes |
|--------|--------|-------|
| Cost | ⭐⭐⭐⭐⭐ | Shortest text, lowest cost |
| Code Search | ⭐⭐ | Cannot search by code patterns |
| Semantic Search | ⭐⭐⭐⭐ | Good for business queries |
| Coverage | ⭐⭐ | Only enriched nodes have useful embedding |
| Complexity | ⭐⭐⭐⭐⭐ | Simple implementation |

**Verdict**: Good for semantic/business queries only. Poor for code-pattern search.

---

### Approach 2: File Fallback with voyage-code-3 (User suggestion #2)
**Description**: Enriched nodes use multilingual, unenriched files use voyage-code-3

| Aspect | Rating | Notes |
|--------|--------|-------|
| Cost | ⭐⭐⭐ | Two models, moderate cost |
| Code Search | ⭐⭐⭐⭐ | voyage-code-3 excellent for code |
| Semantic Search | ⭐⭐⭐ | Mixed quality |
| Coverage | ⭐⭐⭐⭐⭐ | All entities covered |
| Complexity | ⭐⭐ | Two embedding spaces, need normalization |

**Problems**:
- Different embedding spaces (3072-dim vs voyage dim)
- Inconsistent search quality
- Need separate indexes or normalization

**Verdict**: Coverage is good but inconsistent quality problematic.

---

### Approach 3: Combined Summary + Code with voyage-code-3 (User suggestion #3)
**Description**: Create embed text = Summary + Code, use voyage-code-3

| Aspect | Rating | Notes |
|--------|--------|-------|
| Cost | ⭐⭐⭐⭐ | $0.22/1M tokens, 200M free |
| Code Search | ⭐⭐⭐⭐⭐ | voyage-code-3 is #1 for code |
| Semantic Search | ⭐⭐⭐⭐ | Summary provides semantic context |
| Coverage | ⭐⭐⭐⭐ | Works for both enriched/unenriched |
| Complexity | ⭐⭐⭐⭐ | Single model, existing builder supports |

**Advantages**:
- voyage-code-3 understands both code AND natural language
- 13.8% better than text-embedding-3-large on code retrieval
- Existing `EmbeddingInputBuilder` already supports this format
- Single embedding space, consistent search
- Matryoshka learning supports dimension reduction

**Verdict**: Best balance of quality, cost, and simplicity.

---

### Approach 4: Dual Embedding (User suggestion #4) - SELECTED
**Description**: Two embeddings per entity - one for summary, one for code

| Aspect | Rating | Notes |
|--------|--------|-------|
| Cost | ⭐⭐ | 2x storage, 2x API calls |
| Code Search | ⭐⭐⭐⭐⭐ | Dedicated code embedding |
| Semantic Search | ⭐⭐⭐⭐⭐ | Dedicated semantic embedding |
| Coverage | ⭐⭐⭐⭐⭐ | Full coverage |
| Complexity | ⭐⭐ | Query routing, result merging |

**Implementation Options**:
```
Option A: Two separate indexes (SELECTED)
- summary_embedding (voyage-3)
- code_embedding (voyage-code-3)

Option B: Concatenated vector
- [summary_vec | code_vec] = higher dimension
```

**Verdict**: Maximum flexibility but 2x cost and complexity.

---

### Approach 5: voyage-code-3 Only (Additional)
**Description**: Use voyage-code-3 for raw code only, ignore enrichment in embedding

| Aspect | Rating | Notes |
|--------|--------|-------|
| Cost | ⭐⭐⭐⭐ | Code-only, shorter tokens |
| Code Search | ⭐⭐⭐⭐⭐ | Best for code patterns |
| Semantic Search | ⭐⭐⭐ | Limited without enrichment |
| Coverage | ⭐⭐⭐⭐⭐ | All code entities covered |
| Complexity | ⭐⭐⭐⭐⭐ | Very simple |

**Verdict**: Simple and effective for code-centric use cases.

---

### Approach 6: ColBERT Late Interaction (Additional)
**Description**: Multi-vector token-level embeddings for fine-grained matching

| Aspect | Rating | Notes |
|--------|--------|-------|
| Cost | ⭐ | Multi-vector storage 10-50x |
| Code Search | ⭐⭐⭐⭐⭐ | Most precise |
| Semantic Search | ⭐⭐⭐⭐⭐ | Token-level matching |
| Coverage | ⭐⭐⭐⭐ | All entities |
| Complexity | ⭐ | Not supported by FalkorDB natively |

**Verdict**: Overkill for this project. Not recommended.

---

### Approach 7: Hybrid with Reranking (Additional)
**Description**: Fast vector retrieval + voyage-rerank-2 for precision

| Aspect | Rating | Notes |
|--------|--------|-------|
| Cost | ⭐⭐⭐ | Embedding + reranking cost |
| Code Search | ⭐⭐⭐⭐⭐ | Reranker improves precision |
| Semantic Search | ⭐⭐⭐⭐⭐ | High quality |
| Coverage | ⭐⭐⭐⭐ | Depends on base embedding |
| Complexity | ⭐⭐⭐ | Two-stage pipeline |

**Architecture**:
```
Query → Vector Search (top-50) → Rerank (voyage-rerank-2) → Top-10 results
```

**Verdict**: Best quality but added latency. Good for production.

---

## 4. voyage-code-3 Deep Dive

### Performance Benchmarks
- **13.8%** better than OpenAI text-embedding-3-large
- **16.8%** better than CodeSage-large
- Tested on **238 code retrieval datasets**
- Supports **300+ programming languages**

### Pricing
| Tier | Cost |
|------|------|
| First 200M tokens | FREE |
| After 200M | $0.22/1M tokens |

### Specifications
| Spec | Value |
|------|-------|
| Max tokens | 16,000 |
| Dimensions | 1024 (default), supports reduction |
| Quantization | int8, binary supported |
| Latency | ~90ms per query |

### Key Capability
> "A good code-specific embedding model, like voyage-code-3, recognizes functions as semantically similar because they both calculate an average, even though they use different languages, variable names, and approaches."

---

## 5. FINAL APPROACH: Dual Embedding (Summary + Code)

### Architecture Overview

```
┌─────────────────────────────────────────────────────────────────────┐
│                    EMBEDDING PIPELINE (No Search)                    │
├─────────────────────────────────────────────────────────────────────┤
│                                                                      │
│  STEP 1: CHUNKING                                                    │
│  ┌─────────────────────────────────────────────────────────────┐    │
│  │  SummaryChunk (Already done by enrichment)                   │    │
│  │  ├── overview, logic_steps, io_description...               │    │
│  │  └── Content: Natural language descriptions                  │    │
│  │                                                               │    │
│  │  CodeChunk (Need to create)                                   │    │
│  │  ├── Split long code with 64-token overlap                   │    │
│  │  ├── Max 512 tokens per chunk                                │    │
│  │  └── Content: Raw source code                                │    │
│  └─────────────────────────────────────────────────────────────┘    │
│                                                                      │
│  STEP 2: EMBEDDING                                                   │
│  ┌─────────────────────────────────────────────────────────────┐    │
│  │                                                               │    │
│  │  SummaryChunk → voyage-3 (1024-dim)                          │    │
│  │  ├── Best for: Natural language → Natural language match    │    │
│  │  └── All enrichment info in summaries                        │    │
│  │                                                               │    │
│  │  CodeChunk → voyage-code-3 (1024-dim)                        │    │
│  │  ├── Best for: Code pattern matching                         │    │
│  │  └── 13-16% better than text-embedding-3-large on code      │    │
│  │                                                               │    │
│  └─────────────────────────────────────────────────────────────┘    │
│                                                                      │
│  STEP 3: STORE IN FALKORDB                                          │
│  ┌─────────────────────────────────────────────────────────────┐    │
│  │  SummaryChunk.embedding = [1024 floats]                      │    │
│  │  CodeChunk.embedding = [1024 floats]                         │    │
│  │  Index: summary_embeddings, code_embeddings (HNSW)           │    │
│  └─────────────────────────────────────────────────────────────┘    │
│                                                                      │
└─────────────────────────────────────────────────────────────────────┘
```

### Why Dual Embedding?

| Aspect | SummaryChunk | CodeChunk |
|--------|--------------|-----------|
| **Content** | LLM-generated summaries | Raw source code |
| **Model** | voyage-3 (multilingual) | voyage-code-3 (code-specialized) |
| **Future Use** | Semantic/business queries | Code pattern search |
| **Already Have** | Chunks from enrichment | Need to create chunks |

### Model Selection

| Target | Model | Dimension | Why |
|--------|-------|-----------|-----|
| SummaryChunk | voyage-3 | 1024 | Multilingual, understands business language |
| CodeChunk | voyage-code-3 | 1024 | Best code embedding, 300+ languages |

**Note**: Unified 1024-dim (Matryoshka) for:
- Consistent storage
- Good quality vs cost balance
- Can reduce to 512 if needed later

---

## 6. Implementation Plan

### Phase 1: Voyage Client
**Files**:
- Create `backend/src/ai/voyage_client.rs`
- Modify `backend/src/ai/mod.rs`
- Modify `backend/src/config.rs`

**Tasks**:
1. Create VoyageClient with voyage-3 and voyage-code-3 support
2. Implement batched embedding (max 100 items per batch)
3. Add retry logic with exponential backoff
4. Add VOYAGE_API_KEY config

```rust
pub struct VoyageClient {
    api_key: String,
    http_client: reqwest::Client,
}

impl VoyageClient {
    /// Embed text with voyage-3 (for summaries)
    pub async fn embed_text(
        &self,
        texts: &[String],
        dimension: usize,  // 1024
    ) -> Result<Vec<Vec<f32>>>

    /// Embed code with voyage-code-3
    pub async fn embed_code(
        &self,
        codes: &[String],
        dimension: usize,  // 1024
    ) -> Result<Vec<Vec<f32>>>
}
```

---

### Phase 2: CodeChunk Service
**Files**:
- Create `backend/src/ai/code_chunk_service.rs`
- Modify `backend/src/ai/mod.rs`

**Tasks**:
1. Implement smart code chunking algorithm
2. Create CodeChunk nodes in FalkorDB
3. Handle short code (single chunk) vs long code (multiple overlapping chunks)

```rust
pub struct CodeChunkService {
    falkordb_client: FalkorDBClient,
}

/// Chunking configuration
pub struct ChunkConfig {
    max_tokens: usize,      // 512
    overlap_tokens: usize,  // 64 (12.5%)
    chars_per_token: usize, // 4 (approximation)
}

impl CodeChunkService {
    /// Create code chunks for a function/method
    pub async fn create_code_chunks(
        &self,
        project_id: &str,
        parent_qualified_name: &str,
        source_code: &str,
        start_line: i32,
    ) -> Result<Vec<CodeChunkInfo>>

    /// Smart chunking with overlap
    fn chunk_code(&self, code: &str, config: &ChunkConfig) -> Vec<CodeChunkData> {
        let estimated_tokens = code.len() / config.chars_per_token;

        if estimated_tokens <= config.max_tokens {
            // Single chunk
            return vec![single_chunk];
        }

        // Multiple chunks with overlap
        // Split at natural boundaries (empty lines, comments, braces)
        // Each chunk ~512 tokens with 64 token overlap
    }

    /// Find best split point near target position
    fn find_split_point(&self, code: &str, target: usize, window: usize) -> usize {
        // Priority: empty_line > comment > } > ;
    }
}
```

---

### Phase 3: Update Schema Constants
**Files**:
- Modify `backend/src/db/graph_schema.rs`
- Modify `backend/src/db/graph_operations.rs`

**Tasks**:
1. Change `DEFAULT_EMBEDDING_DIMENSION` = 1024 (from 3072)
2. Change `CODE_EMBEDDING_DIMENSION` = 1024 (from 768)
3. Update vector index creation queries
4. Add `embedded_at` timestamp field if missing

---

### Phase 4: Embedding Service
**Files**:
- Create `backend/src/services/embedding_service.rs`
- Modify `backend/src/services/mod.rs`

**Tasks**:
1. Create unified EmbeddingService
2. Implement SummaryChunk embedding (fetch existing → embed → store)
3. Implement CodeChunk creation + embedding

```rust
pub struct EmbeddingService {
    voyage_client: VoyageClient,
    summary_chunk_service: SummaryChunkService,
    code_chunk_service: CodeChunkService,
    falkordb_client: FalkorDBClient,
}

pub struct EmbeddingStats {
    summary_chunks_embedded: usize,
    code_chunks_created: usize,
    code_chunks_embedded: usize,
    total_tokens_used: usize,
    duration_ms: u64,
}

impl EmbeddingService {
    /// Embed existing SummaryChunks
    pub async fn embed_summary_chunks(
        &self,
        project_id: &str,
    ) -> Result<EmbeddingStats> {
        // 1. Query SummaryChunks without embeddings
        // 2. Batch by 100
        // 3. Call voyage_client.embed_text()
        // 4. Update nodes with embeddings
    }

    /// Create and embed CodeChunks
    pub async fn create_and_embed_code_chunks(
        &self,
        project_id: &str,
    ) -> Result<EmbeddingStats> {
        // 1. Query Function/Method nodes with source_code
        // 2. For each: create code chunks
        // 3. Batch embed with voyage_client.embed_code()
        // 4. Store embeddings
    }

    /// Full embedding job
    pub async fn run_embedding_job(
        &self,
        project_id: &str,
    ) -> Result<EmbeddingStats> {
        let summary_stats = self.embed_summary_chunks(project_id).await?;
        let code_stats = self.create_and_embed_code_chunks(project_id).await?;
        // Combine stats
    }
}
```

---

### Phase 5: Embedding API
**Files**:
- Create `backend/src/api/embedding.rs`
- Modify `backend/src/api/mod.rs`
- Modify `backend/src/main.rs`

**Tasks**:
1. Create API endpoints (separate job trigger)
2. Background job processing
3. Progress via WebSocket

**Endpoints**:
```
POST /api/projects/{project_id}/embedding/start
  → Start embedding job
  → Returns: { job_id, status: "started" }

GET /api/projects/{project_id}/embedding/status
  → Get job status
  → Returns: { status, progress, stats }

GET /api/projects/{project_id}/embedding/stats
  → Get embedding statistics
  → Returns: { summary_chunks, code_chunks, ... }
```

---

### Phase 6: Handle Unenriched Entities
**Files**:
- Modify `backend/src/services/embedding_service.rs`

**Tasks**:
1. For entities without SummaryChunks (not enriched):
   - Still create CodeChunks from source_code
   - Embed CodeChunks normally
2. This ensures ALL code is searchable via code embeddings
3. Only enriched entities have SummaryChunks

---

## 7. Cost Estimation (Dual Embedding)

### Voyage AI Pricing
| Model | Cost | Free Tier |
|-------|------|-----------|
| voyage-3 | $0.06/1M tokens | First 200M free |
| voyage-code-3 | $0.22/1M tokens | First 200M free |
| voyage-rerank-2 | $0.05/1M tokens | First 200M free |

### For 10,000 code entities:

| Component | Items | Avg Tokens | Total Tokens | Cost |
|-----------|-------|------------|--------------|------|
| SummaryChunks | ~30,000 (3/entity) | ~200 | ~6M | FREE |
| CodeChunks | ~20,000 (2/entity) | ~400 | ~8M | FREE |
| Rerank queries | 1,000/day | ~500 | ~15M/month | FREE |
| **Total** | | | **~29M** | **FREE** |

### For 100,000 code entities:

| Component | Items | Avg Tokens | Total Tokens | Cost |
|-----------|-------|------------|--------------|------|
| SummaryChunks | ~300,000 | ~200 | ~60M | FREE |
| CodeChunks | ~200,000 | ~400 | ~80M | FREE |
| Rerank queries | 5,000/day | ~500 | ~75M/month | FREE |
| **Total Initial** | | | **~140M** | **FREE** |

### When paid kicks in (>200M tokens per model):
- voyage-3: $0.06/1M → 1M entities ≈ $36
- voyage-code-3: $0.22/1M → 1M entities ≈ $176
- Total for 1M entities: ~$212

---

## 8. Files to Create/Modify

### New Files
| File | Purpose |
|------|---------|
| `backend/src/ai/voyage_client.rs` | Voyage API client (embed text + code) |
| `backend/src/ai/code_chunk_service.rs` | Create CodeChunk nodes with overlap |
| `backend/src/services/embedding_service.rs` | Orchestrate dual embedding |
| `backend/src/api/embedding.rs` | Embedding job endpoints |

### Modified Files
| File | Changes |
|------|---------|
| `backend/src/ai/mod.rs` | Export voyage_client, code_chunk_service |
| `backend/src/db/graph_schema.rs` | Change dimensions to 1024 |
| `backend/src/db/graph_operations.rs` | Update vector index creation |
| `backend/src/config.rs` | Add VoyageConfig |
| `backend/src/services/mod.rs` | Export embedding_service |
| `backend/src/api/mod.rs` | Export embedding routes |
| `backend/src/main.rs` | Register embedding routes |
| `.env` | VOYAGE_API_KEY |

---

## 9. Summary

### What We're Building

```
┌─────────────────────────────────────────────────────────────────────┐
│                    EMBEDDING PIPELINE (Scope)                        │
├─────────────────────────────────────────────────────────────────────┤
│                                                                      │
│  TRIGGER: POST /api/projects/{id}/embedding/start                   │
│                                                                      │
│  ┌─────────────────────────────────────────────────────────────┐    │
│  │ 1. SUMMARY EMBEDDING                                         │    │
│  │    Input: Existing SummaryChunk nodes (from enrichment)     │    │
│  │    Model: voyage-3 (1024-dim)                                │    │
│  │    Output: SummaryChunk.embedding = [1024 floats]           │    │
│  └─────────────────────────────────────────────────────────────┘    │
│                                                                      │
│  ┌─────────────────────────────────────────────────────────────┐    │
│  │ 2. CODE CHUNKING + EMBEDDING                                 │    │
│  │    Input: Function/Method.source_code                        │    │
│  │    Chunking: Max 512 tokens, 64 overlap, smart split        │    │
│  │    Model: voyage-code-3 (1024-dim)                           │    │
│  │    Output: CodeChunk nodes with embeddings                   │    │
│  └─────────────────────────────────────────────────────────────┘    │
│                                                                      │
│  RESULT: Ready for future semantic search                           │
│                                                                      │
└─────────────────────────────────────────────────────────────────────┘
```

### Key Decisions
| Decision | Choice |
|----------|--------|
| Dimension | 1024 (unified, Matryoshka) |
| Summary Model | voyage-3 (multilingual) |
| Code Model | voyage-code-3 (code-specialized) |
| Trigger | Separate job (manual API) |
| Code Chunking | 512 tokens max, 64 overlap |
| Split Strategy | Natural boundaries |

### Out of Scope (Future)
- Search API
- Query routing (semantic/code/hybrid)
- Reranking (voyage-rerank-2)
- Result aggregation

---

## 10. Sources

- [voyage-code-3 Blog](https://blog.voyageai.com/2024/12/04/voyage-code-3/)
- [Voyage AI Embeddings Documentation](https://docs.voyageai.com/docs/embeddings)
- [Modal: 6 Best Code Embedding Models](https://modal.com/blog/6-best-code-embedding-models-compared)
- User's Chunking Research Document (RAG for Large Codebases)
