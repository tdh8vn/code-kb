# Graph-Code Architecture Specifications

This directory contains detailed technical specifications for the Graph-Code system architecture, including current implementation analysis, future Rust migration plans, and enhancement strategies.

## 📋 Quick Navigation

### Start Here

- **[REFACTOR_REQUIREMENTS_SUMMARY.md](REFACTOR_REQUIREMENTS_SUMMARY.md)** ⭐ **START HERE**
  - Consolidated list of all 13 implementation requirements
  - Performance targets and success metrics
  - 4-phase implementation roadmap (11 weeks)
  - Architecture decisions and risk mitigation

## 🏗️ Core System Specifications

### Pipeline Architecture

- **[AST_PARSING_AND_EMBEDDING_SPEC.md](AST_PARSING_AND_EMBEDDING_SPEC.md)** - 3-Step Processing Pipeline
  - **Step 1**: AST Parsing with Tree-sitter (parallel processing)
  - **Step 2**: Data Enrichment with LLM APIs (NEW)
  - **Step 3**: Semantic Embedding with vector generation
  - Current implementation analysis and weaknesses
  - Rust migration design for 5-10x parsing speedup
  - FalkorDB vector integration strategy
  - 13 implementation requirements (REQ-1 to REQ-13)

- **[DATA_ENRICHMENT_SPEC.md](DATA_ENRICHMENT_SPEC.md)** - LLM-Based Data Enrichment Layer (NEW)
  - System overview extraction (architecture, tech stack, domains)
  - **Class enrichment**: 30+ fields including feature mapping, layer identification, design patterns, complexity analysis
  - **Method enrichment**: 35+ fields including logic steps, error scenarios, performance characteristics, test cases
  - **Module enrichment**: Business capabilities, cohesion metrics, module roles
  - Custom prompt template system with validation
  - Multi-provider support (OpenAI, Anthropic, Google, Azure)
  - Redis caching for cost optimization (<$100 per 100K LOC)
  - Target: 3-5x semantic search quality improvement

### Database & Schema

- **[DATABASE_SCHEMA_SPEC.md](DATABASE_SCHEMA_SPEC.md)** - Complete Database Schema Design
  - Node types: Project, Package, Module, Class, Function, Method, Folder, File
  - Relationship types: CONTAINS_*, DEFINES, CALLS, DEPENDS_ON_EXTERNAL
  - Multi-language metadata structure
  - Indexing strategy and optimization
  - Query patterns and best practices

### Static Analysis

- **[STATIC_ANALYSIS_SPECIFICATION.md](STATIC_ANALYSIS_SPECIFICATION.md)** - Static Analysis Engine Design
  - AST processing pipeline (4-pass architecture)
  - Multi-phase call resolution
  - Type inference engine
  - Language-specific patterns (C++, Java, JavaScript, TypeScript, Python, Go, Rust)
  - AST caching architecture
  - Performance optimization strategies

- **[SPECIAL_METHOD_CALLS_ANALYSIS.md](SPECIAL_METHOD_CALLS_ANALYSIS.md)** - Advanced Call Pattern Handling
  - Constructor chaining (`new Class().method()`)
  - Method references (Java 8+)
  - Lambda expressions and callbacks
  - Generic types and templates
  - Operator overloading
  - Coverage matrix by language

## 🦀 Future Architecture (Rust Migration)

- **[RUST_MIGRATION_SPEC.md](RUST_MIGRATION_SPEC.md)** - Rust Backend Migration Plan
  - Performance targets: 3-5x overall improvement, 30-60x embedding speedup
  - Project structure and component organization
  - Migration strategy: incremental, parallel-run approach
  - Benchmark specifications and acceptance criteria
  - Deployment configuration

- **[MULTI_TENANT_ARCHITECTURE_SPEC.md](MULTI_TENANT_ARCHITECTURE_SPEC.md)** - Multi-Tenancy Design
  - Tenant isolation strategy (graph-per-tenant in FalkorDB)
  - Resource management and quotas
  - Authentication and authorization
  - Monitoring and observability
  - Vector index isolation

## 🔍 Analysis Documents

- **[AST_ISSUES_ANALYSIS.md](AST_ISSUES_ANALYSIS.md)** - AST Processing Issues and Solutions
  - Known parsing challenges
  - Edge case handling
  - Language-specific quirks
  - Workarounds and fixes

- **[EDGE_PROCESSING_ANALYSIS.md](EDGE_PROCESSING_ANALYSIS.md)** - Edge Case Handling in Parsing
  - Boundary conditions
  - Error recovery strategies
  - Malformed code handling

## 📊 Implementation Requirements Summary

| Requirement | Priority | Description | Target Improvement |
|-------------|----------|-------------|-------------------|
| REQ-1 | ⚡ CRITICAL | Parallel AST Parsing | 6-10x (5-10min → <60s) |
| REQ-2 | ⚡ CRITICAL | Incremental Parsing | 20-30x (5-15s → <500ms) |
| REQ-4 | ⚡ CRITICAL | Smart Real-Time Updates | 20-30x (5-15s → <500ms) |
| REQ-5 | ⚡ CRITICAL | Batched Embedding Generation | 30-60x (30-60s → <2s) |
| REQ-7 | ⚡ CRITICAL | Real-Time Embedding Updates | <1s update latency |
| REQ-8 | ⚡ CRITICAL | Multi-Tenant Vector Storage | Complete isolation |
| REQ-12 | ⚡ CRITICAL | FalkorDB Vector Integration | 50% latency reduction |
| REQ-13 | 📊 HIGH | LLM-Based Data Enrichment | 3-5x search quality |
| REQ-3 | 📊 HIGH | Memory-Efficient AST Caching | 50-90% faster reruns |
| REQ-6 | 📊 HIGH | Expanded Embedding Scope | 3-5x more entities |
| REQ-9 | 📊 HIGH | Hybrid Search | Better precision |
| REQ-10 | 🔧 MEDIUM | Chunking for Long Functions | Support 2048 tokens |
| REQ-11 | 🔧 MEDIUM | Model Optimization | 2-5x faster, <300MB |

## 🎯 Performance Targets

| Metric | Current (Python) | Target (Rust) | Improvement |
|--------|------------------|---------------|-------------|
| Parse 10K files | 5-10 min | 30-60s | **6-10x** |
| Incremental update | 5-15s | <500ms | **20-30x** |
| Embed 1K funcs (GPU) | 30-60s | 0.5-2s | **30-60x** |
| Embed 1K funcs (CPU) | 5-10 min | 10-30s | **15-30x** |
| Hybrid search | 40-150ms | 20-50ms | **2-3x** |
| Real-time embed | N/A (manual) | <1s | **∞** |
| Memory (10K files) | 1-2 GB | 200-500 MB | **3-5x** |

## 🗺️ Implementation Roadmap

### Phase 1: Core Performance (Weeks 1-3)
- REQ-1: Parallel AST Parsing
- REQ-2: Incremental Parsing
- REQ-4: Smart Real-Time Updates

**Goal**: 5-10x parsing speedup, <500ms updates

### Phase 2: Enrichment & Embedding (Weeks 4-7)
- REQ-13: LLM-Based Data Enrichment (NEW)
  - System overview extraction
  - Class/method/module enrichment
  - Redis caching layer
  - Cost estimation tool
- REQ-5: Batched Embedding
- REQ-12: FalkorDB Vector Integration
- REQ-7: Real-Time Embedding Updates
- REQ-8: Multi-Tenant Storage

**Goal**: 30-60x embedding speedup, 3-5x search quality, tenant isolation

### Phase 3: Enhanced Features (Weeks 8-10)
- REQ-6: Expanded Scope (classes, modules)
- REQ-9: Hybrid Search (vector + keyword + enrichment)
- REQ-3: Disk-Backed Cache
- REQ-10: Chunking for Long Functions
- REQ-11: Model Optimization

**Goal**: Best-in-class search quality, memory efficiency

### Phase 4: Migration & Cleanup (Week 11)
- Parallel run Python + Rust
- Migrate Qdrant embeddings to FalkorDB
- Deprecate Python embedding code
- Performance benchmarks
- Documentation

## 🔑 Key Architecture Decisions

### 1. FalkorDB Vector Index (Not Qdrant)
**Decision**: Use FalkorDB native vector index instead of separate Qdrant database

**Rationale** (9-2 in comparison):
- ✅ Unified storage (1 DB vs 2)
- ✅ 50% faster hybrid search (single query)
- ✅ Graph-aware filtering (impossible with Qdrant)
- ✅ Atomic transactions
- ✅ Simpler operations

### 2. ONNX Runtime (Not Pure PyTorch)
**Decision**: Use ONNX Runtime for embedding inference

**Rationale**:
- ✅ 2-5x faster inference
- ✅ No Python dependency
- ✅ Easier Rust integration
- ✅ Production-ready

### 3. Rayon for Parallelism (Not Tokio Alone)
**Decision**: Use Rayon for CPU-bound parsing tasks

**Rationale**:
- ✅ Work-stealing scheduler
- ✅ Automatic load balancing
- ✅ Composable with Tokio for async I/O

### 4. LLM-Based Enrichment (NEW)
**Decision**: Add LLM enrichment layer between parsing and embedding

**Rationale**:
- ✅ Extract business context (feature mapping, layer identification)
- ✅ Capture architectural insights (design patterns, roles)
- ✅ Improve semantic search quality (3-5x better)
- ✅ Enable domain-specific searches
- ✅ Cost-effective with Redis caching (<$100 per 100K LOC)

## 📚 Related Documentation

- **[../../CLAUDE.md](../../CLAUDE.md)** - Main project documentation and development guide
- **[../../README.md](../../README.md)** - Project overview and quick start
- **[../../CONTRIBUTING.md](../../CONTRIBUTING.md)** - Contribution guidelines

## 🚀 Getting Started with Specifications

1. **New to the project?** Start with [REFACTOR_REQUIREMENTS_SUMMARY.md](REFACTOR_REQUIREMENTS_SUMMARY.md) for the big picture
2. **Working on parsing?** Read [AST_PARSING_AND_EMBEDDING_SPEC.md](AST_PARSING_AND_EMBEDDING_SPEC.md)
3. **Implementing enrichment?** See [DATA_ENRICHMENT_SPEC.md](DATA_ENRICHMENT_SPEC.md)
4. **Database design?** Check [DATABASE_SCHEMA_SPEC.md](DATABASE_SCHEMA_SPEC.md)
5. **Starting Rust migration?** Review [RUST_MIGRATION_SPEC.md](RUST_MIGRATION_SPEC.md)

## 📝 Document Status

All specifications are **finalized** and ready for implementation as of 2025-01-XX.

Next review scheduled after Phase 1 completion.

---

**Last Updated**: 2025-01-XX
**Maintained By**: Graph-Code Development Team
