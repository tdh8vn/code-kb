# Rust Refactor Implementation Requirements Summary

**Document Purpose**: This document consolidates all implementation requirements from weakness analysis of the current Python codebase. Each requirement maps directly to a specific performance or architectural issue.

**Related Documents**:
- Full analysis: [AST_PARSING_AND_EMBEDDING_SPEC.md](AST_PARSING_AND_EMBEDDING_SPEC.md)
- Database schema: [DATABASE_SCHEMA_SPEC.md](DATABASE_SCHEMA_SPEC.md)
- Multi-tenancy: [MULTI_TENANT_ARCHITECTURE_SPEC.md](MULTI_TENANT_ARCHITECTURE_SPEC.md)
- Rust migration: [RUST_MIGRATION_SPEC.md](RUST_MIGRATION_SPEC.md)

---

## Critical Requirements (Must-Have for Phase 1)

### REQ-1: Parallel AST Parsing ⚡ CRITICAL

**Problem**: Single-threaded, 5-10 minutes for 10K files
**Target**: <60 seconds (5-10x speedup)

**Implementation**:
- ✅ Thread-safe parser pool (one parser per thread)
- ✅ Rayon parallel file processing
- ✅ DashMap for concurrent AST cache
- ✅ Zero data races via Rust ownership

**Success Metric**: Parse 10,000 files in <60 seconds

---

### REQ-2: Incremental Parsing ⚡ CRITICAL

**Problem**: Full re-parse on every edit, Tree-sitter incremental API unused
**Target**: <100ms updates (30-100x speedup)

**Implementation**:
- ✅ Use Tree-sitter `tree.edit()` API
- ✅ Track file versions and previous trees
- ✅ Compute minimal InputEdit from diffs
- ✅ Reuse unchanged subtrees

**Success Metric**: Update single function in <100ms (vs 5-15s currently)

---

### REQ-4: Smart Real-Time Updates ⚡ CRITICAL

**Problem**: Deletes ALL CALLS edges on every file change (O(N) cost)
**Target**: <500ms updates (20-30x speedup)

**Implementation**:
- ✅ `AffectedScopeAnalyzer` to detect change scope:
  - Local change (single function) → O(1) update
  - File change → O(F) update (only that file's edges)
  - API change (signature) → O(N) full recalc only when necessary
- ✅ Track function signatures for API-breaking detection

**Success Metric**: Local edits update graph in <500ms (vs 5-15s currently)

---

### REQ-5: Batched Embedding Generation ⚡ CRITICAL

**Problem**: Sequential embedding, 30-60s for 1000 functions on GPU
**Target**: <2 seconds (30-60x speedup)

**Implementation**:
- ✅ Batched inference (batch size 16-32)
- ✅ ONNX Runtime (2-5x faster than PyTorch)
- ✅ GPU acceleration with CPU fallback
- ✅ Parallel batch processing (4 concurrent batches)
- ✅ Auto-tune batch size based on GPU memory

**Success Metric**: Embed 1000 functions in <2s on GPU (vs 30-60s)

---

### REQ-7: Real-Time Embedding Updates ⚡ CRITICAL

**Problem**: Embeddings not updated in real-time, stale search results
**Target**: <1 second update latency

**Implementation**:
- ✅ Background worker queue
- ✅ On file change: enqueue affected entities
- ✅ On delete: remove embeddings
- ✅ Eventually consistent (<1s)
- ✅ Non-blocking (don't delay graph updates)

**Success Metric**: Embeddings updated within 1s of code change

---

### REQ-8: Multi-Tenant Vector Storage ⚡ CRITICAL

**Problem**: Single global collection, no tenant isolation
**Target**: Complete tenant isolation

**Implementation**:
- ✅ Use FalkorDB native vector index (HNSW)
- ✅ Vector index per tenant graph (automatic isolation)
- ✅ Store embeddings as node properties: `n.embedding = [...]`
- ✅ Create vector index on tenant graph creation
- ✅ Clean up on tenant deletion

**Success Metric**: Zero cross-tenant embedding leaks

---

### REQ-12: FalkorDB Vector Integration ⚡ CRITICAL

**Problem**: Separate Qdrant database, dual-system complexity
**Target**: Single unified database

**Implementation**:
- ✅ `CREATE VECTOR INDEX FOR (n:Function) ON (n.embedding) OPTIONS {dimension:768, similarityFunction:'cosine'}`
- ✅ Store embeddings as Float32Array properties
- ✅ Query via `db.idx.vector.queryNodes()` procedure
- ✅ Combine with Cypher for hybrid queries
- ✅ Migrate existing Qdrant embeddings

**Success Metric**: Single database, atomic graph+vector ops, <50ms hybrid search

**Why FalkorDB over Qdrant**:
- 50% latency reduction (20-50ms vs 40-150ms)
- Single query for hybrid search
- Graph-aware filtering (find callers, same module, etc.)
- Atomic transactions
- 1 DB to manage instead of 2

---

## High-Priority Requirements (Phase 2)

### REQ-3: Memory-Efficient AST Caching 📊 HIGH

**Problem**: 500MB+ memory, no disk backing, rough estimation
**Target**: 512MB max, 50-90% faster subsequent runs

**Implementation**:
- ✅ Disk-backed cache with memory tier
- ✅ Accurate memory tracking
- ✅ Serialize AST to disk for persistence
- ✅ Configurable memory budget (default 512MB)
- ✅ LRU eviction with disk fallback

---

### REQ-6: Expanded Embedding Scope 📊 HIGH

**Problem**: Only functions/methods, missing classes/interfaces/modules
**Target**: 3-5x more entities embedded

**Implementation**:
- ✅ Embed Function nodes (existing)
- ✅ Embed Method nodes (existing)
- ✅ Embed Class nodes (signatures + docstrings)
- ✅ Embed Interface nodes (method signatures)
- ✅ Embed Module nodes (exports + docstrings)
- ✅ Include docstrings/comments in input
- ✅ Configurable scope per entity type

---

### REQ-9: Hybrid Search 📊 HIGH

**Problem**: Pure vector, ignores qualified names and exact matches
**Target**: Better precision, handle typos

**Implementation**:
- ✅ Keyword search on qualified_name (fuzzy)
- ✅ Vector similarity via FalkorDB
- ✅ Weighted scoring (70% vector, 30% keyword)
- ✅ Filters: entity type, file path, language
- ✅ Single Cypher query combining all

**Example Cypher**:
```cypher
CALL db.idx.vector.queryNodes($entity_type, 'embedding', $top_k, $query_vector)
YIELD node, score
WHERE node.qualified_name =~ $keyword_pattern
  AND node.file_path = $file_path
RETURN node, score
ORDER BY score DESC
LIMIT $top_k
```

---

### REQ-13: LLM-Based Data Enrichment 📊 HIGH

**Problem**: Embeddings only use raw code, missing business/architectural context
**Target**: 3-5x better semantic search quality

**Implementation**:
- ✅ System Overview extraction (architecture, tech stack, domains)
- ✅ Class enrichment (30+ fields): feature, layer, role, patterns, complexity, code smells
- ✅ Method enrichment (35+ fields): logic steps, error scenarios, performance, test scenarios
- ✅ Module enrichment: business capabilities, cohesion, module role
- ✅ Redis caching (1-week TTL) to reduce costs
- ✅ Batched LLM requests (5 entities per call)
- ✅ Cost estimation before enrichment
- ✅ Store as FalkorDB node properties
- ✅ Use in embedding input (code + enrichment)

**Enrichment Viewpoints**:

Classes:
- Business: feature_code, business_purpose, business_responsibilities
- Architecture: layer, architectural_role, design_patterns
- Technical: category, dependencies, complexity_level, code_smells
- Domain: domain_concepts, domain_events, business_rules
- Quality: test_coverage, improvements, security_concerns

Methods:
- Business: business_purpose, business_value, business_rules
- Functional: input_purpose, output_purpose, side_effects, logic_steps
- Technical: method_type, dependencies, db_operations, external_calls
- Error: error_scenarios, exceptions, error_handling_quality
- Performance: time_complexity, space_complexity, bottlenecks
- Testing: test_scenarios, edge_cases, test_coverage
- Security: input_validation, sanitization

**Success Criteria**: <$100 per 100K LOC, 90% cache hit, 3-5x search quality improvement

**Full Spec**: [DATA_ENRICHMENT_SPEC.md](DATA_ENRICHMENT_SPEC.md)

---

## Medium-Priority Requirements (Phase 3)

### REQ-10: Chunking for Long Functions 🔧 MEDIUM

**Problem**: 512 token limit truncates long functions
**Target**: Support up to 2048 tokens

**Implementation**:
- ✅ Detect functions >512 tokens
- ✅ Split into overlapping chunks (256 tokens, 64 overlap)
- ✅ Store multiple embeddings per function with byte ranges
- ✅ Search uses max-pooling across chunks
- ✅ Configurable chunk size/overlap

---

### REQ-11: Model Optimization 🔧 MEDIUM

**Problem**: 125M params slow on CPU, 500MB RAM
**Target**: 2-5x faster, <300MB RAM

**Implementation**:
- ✅ Export UniXcoder to ONNX format
- ✅ Support ONNX Runtime (primary) + Candle (fallback)
- ✅ Quantize to INT8 for CPU (2-4x faster)
- ✅ Optional distilled model (66M params, 384-dim)
- ✅ Benchmark CPU vs GPU

---

## Performance Targets Summary

| Metric | Current (Python) | Target (Rust) | Improvement |
|--------|------------------|---------------|-------------|
| **Parse 10K files** | 5-10 min | 30-60s | **6-10x** |
| **Incremental update** | 5-15s | <500ms | **20-30x** |
| **Embed 1K funcs (GPU)** | 30-60s | 0.5-2s | **30-60x** |
| **Embed 1K funcs (CPU)** | 5-10 min | 10-30s | **15-30x** |
| **Hybrid search** | 40-150ms | 20-50ms | **2-3x** |
| **Real-time embed** | N/A (manual) | <1s | **∞** |
| **Memory (10K files)** | 1-2 GB | 200-500 MB | **3-5x** |

---

## Architecture Decisions

### 1. FalkorDB Vector Index (Not Qdrant)

**Rationale**:
- ✅ Unified storage (1 DB vs 2)
- ✅ 50% faster hybrid search (single query)
- ✅ Graph-aware filtering (impossible with Qdrant)
- ✅ Atomic transactions
- ✅ Simpler operations (1 system to manage)

**Tradeoffs**:
- ❌ Slightly newer (v4.0 in 2024 vs Qdrant 2019)
- ❌ Smaller ecosystem

**Decision**: Benefits outweigh drawbacks (9 vs 2 in comparison matrix)

### 2. ONNX Runtime (Not Pure PyTorch)

**Rationale**:
- ✅ 2-5x faster inference
- ✅ No Python dependency
- ✅ Easier Rust integration
- ✅ Production-ready

### 3. Rayon for Parallelism (Not Tokio Alone)

**Rationale**:
- ✅ CPU-bound work (parsing)
- ✅ Work-stealing scheduler
- ✅ Automatic load balancing
- ✅ Composable with Tokio for async I/O

---

## Implementation Priority Order

### Phase 1: Core Performance (Weeks 1-3)
1. **REQ-1**: Parallel AST Parsing
2. **REQ-2**: Incremental Parsing
3. **REQ-4**: Smart Real-Time Updates

**Goal**: 5-10x parsing speedup, <500ms updates

### Phase 2: Enrichment & Embedding (Weeks 4-7)
1. **REQ-13**: LLM-Based Data Enrichment (NEW)
   - System overview extraction
   - Class/method/module enrichment
   - Redis caching layer
   - Cost estimation tool
2. **REQ-5**: Batched Embedding
3. **REQ-12**: FalkorDB Vector Integration
4. **REQ-7**: Real-Time Embedding Updates
5. **REQ-8**: Multi-Tenant Storage

**Goal**: 30-60x embedding speedup, 3-5x search quality improvement, tenant isolation

### Phase 3: Enhanced Features (Weeks 8-10)
1. **REQ-6**: Expanded Scope (classes, modules) - Enhanced by enrichment
2. **REQ-9**: Hybrid Search (vector + keyword + enrichment filters)
3. **REQ-3**: Disk-Backed Cache
4. **REQ-10**: Chunking for Long Functions
5. **REQ-11**: Model Optimization

**Goal**: Best-in-class search quality, memory efficiency

### Phase 4: Migration & Cleanup (Week 10)
- Parallel run Python + Rust
- Migrate Qdrant embeddings to FalkorDB
- Deprecate Python embedding code
- Performance benchmarks
- Documentation

---

## Acceptance Criteria

Each requirement is considered **DONE** when:

1. ✅ **Implementation complete** with unit tests
2. ✅ **Integration tests pass** (end-to-end scenarios)
3. ✅ **Performance target met** (benchmarked)
4. ✅ **Documentation updated** (API docs, examples)
5. ✅ **Code reviewed** and merged

---

## Risk Mitigation

### Risk 1: FalkorDB Vector Immaturity

**Mitigation**:
- Keep Qdrant support in Phase 1-2 (dual mode)
- Feature flag to switch between FalkorDB/Qdrant
- Monitor FalkorDB issues/PRs closely
- Contribute fixes upstream if needed

### Risk 2: ONNX Conversion Issues

**Mitigation**:
- Validate ONNX export early (Week 1)
- Fallback to PyTorch via PyO3 if needed
- Test with multiple model versions
- Candle as pure-Rust backup

### Risk 3: Performance Regression

**Mitigation**:
- Continuous benchmarking (CI/CD)
- Track metrics: parse time, memory, search latency
- Regression tests against Python baseline
- Profiling at each phase

---

## Dependencies

### Rust Crates Required

**Core**:
- `tree-sitter = "0.25"`
- `rayon = "1.10"`
- `dashmap = "6.0"`
- `tokio = "1.40"`

**Database**:
- `redis = "0.27"` (FalkorDB client)
- `cypher-dto = "0.4"` (Cypher query builder)

**Embedding**:
- `ort = "2.0"` (ONNX Runtime)
- `tokenizers = "0.20"`
- `candle-core = "0.7"` (optional)

**Serialization**:
- `serde = "1.0"`
- `bincode = "1.3"`
- `serde_json = "1.0"`

**Utilities**:
- `uuid = "1.11"`
- `chrono = "0.4"`
- `anyhow = "1.0"`
- `tracing = "0.1"`

### External Systems

- **FalkorDB 4.0+** with vector index support
- **Redis 7.0+** for tenant metadata
- **UniXcoder ONNX model** (export from HuggingFace)

---

## Success Metrics (Overall)

At completion (Week 10), the system should demonstrate:

1. ✅ **3-5x end-to-end speedup** minimum
2. ✅ **10-100x real-time update speedup**
3. ✅ **2-5x memory reduction**
4. ✅ **Multi-tenant isolation** (zero cross-tenant leaks)
5. ✅ **Single database** (FalkorDB only, no Qdrant)
6. ✅ **100% Rust** (no Python in hot path)
7. ✅ **Production-ready**: Logging, metrics, error handling

**Stretch Goals**:
- Support 100K+ file codebases
- <100ms end-to-end latency for incremental updates
- Support relationship embeddings (not just nodes)

---

## Next Steps

1. ✅ **Review this document** with team
2. ✅ **Prioritize requirements** if needed
3. ✅ **Set up Rust project structure** (see RUST_MIGRATION_SPEC.md)
4. ✅ **Week 1: Start with REQ-1** (Parallel Parsing)
5. ✅ **Weekly demos** to show progress

---

**Last Updated**: 2025-01-XX
**Status**: Requirements Finalized
**Next Review**: After Phase 1 completion
