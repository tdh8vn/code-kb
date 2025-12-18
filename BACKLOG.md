# 📋 BACKLOG - Graph-Code Project

**Last Updated**: 2025-12-17 (Graph visualization rebuild: react-force-graph-2d, full graph API endpoint)
**Project**: Graph-Code - Multi-language Code Analysis System
**Status**: Phase 3 Complete → Phase 5, 7, 9 In Progress (Phase 4, 6 PAUSED)

---

## 📊 Progress Overview

| Phase | Status | Progress | Tasks Done/Total |
|-------|--------|----------|------------------|
| Phase 1: Foundation | ✅ Complete | 100% | 25/25 |
| Phase 2: Parser & Indexing | ✅ Complete | 100% | 22/22 |
| Phase 3: Project Management | ✅ Complete | 100% | 15/15 |
| Phase 4: Embedding & Vector | ⏸️ PAUSED | 0% | 0/14 |
| Phase 5: LLM Integration | 🔄 In Progress | 34% | 24/70 |
| Phase 6: Query & Search | ⏸️ PAUSED | 0% | 0/10 |
| Phase 7: Frontend | 🔄 In Progress | 94% | 32/34 |
| Phase 8: Testing & Optimization | 🔴 Not Started | 0% | 0/14 |
| Phase 9: Enhanced Project Workflow | ✅ Complete | 100% | 39/39 |
| **Total** | 🔄 In Progress | **63%** | **153/243** |

---

## 🎯 Requirements Mapping (from REFACTOR_REQUIREMENTS_SUMMARY.md)

| Requirement | Priority | Related Tasks | Status |
|-------------|----------|---------------|--------|
| REQ-1: Parallel AST Parsing | ⚡ CRITICAL | P2-012, P2-013, P2-015 | ✅ Complete |
| REQ-2: Incremental Parsing | ⚡ CRITICAL | P2-019 | ✅ Complete |
| REQ-3: Memory-Efficient AST Caching | 📊 HIGH | P8-008 | ⬜ |
| REQ-4: Smart Real-Time Updates | ⚡ CRITICAL | P2-017, P2-018, P2-020 | ✅ Complete (P2-017, P2-018, P2-020 ✅) |
| REQ-5: Batched Embedding Generation | ⚡ CRITICAL | P4-003 | ⬜ |
| REQ-6: Expanded Embedding Scope | 📊 HIGH | P4-009, P4-010 | ⬜ |
| REQ-7: Real-Time Embedding Updates | ⚡ CRITICAL | P4-005 | ⬜ |
| REQ-8: Multi-Tenant Vector Storage | ⚡ CRITICAL | P3-004, P4-006 | ⬜ |
| REQ-9: Hybrid Search | 📊 HIGH | P4-008, P6-005 | ⬜ |
| REQ-10: Chunking for Long Functions | 🔧 MEDIUM | P4-011 | ⬜ |
| REQ-11: Model Optimization | 🔧 MEDIUM | P8-009 | ⬜ |
| REQ-12: FalkorDB Vector Integration | ⚡ CRITICAL | P4-006, P4-007 | ⬜ |
| REQ-13: LLM-Based Data Enrichment | 📊 HIGH | P5-005 to P5-011 | 🔄 (P5-006/007/008/009 ✅) |
| REQ-14: Generic Type Tracking | ⚡ CRITICAL | P2-013-A | ✅ Complete |
| REQ-15: Method Reference Support | 📊 HIGH | P2-013-B | ✅ Complete |
| REQ-16: Callback Body Call Tracking | ⚡ CRITICAL | P2-013-C | ✅ Complete |
| REQ-17: Feature-based Code Clustering | ⚡ CRITICAL | P5-017, P5-018, P5-006/007/008, P5-026 to P5-028 | ✅ Complete |
| REQ-18: Project System Prompt | ⚡ CRITICAL | P5-021 to P5-025 | ✅ Complete |
| REQ-19: Custom Enrichment Templates | 📊 HIGH | P5-029 to P5-035 | ✅ Complete |
| REQ-20: Index Plan Preview | 📊 HIGH | P9-001 to P9-005 | ✅ Complete |
| REQ-21: Hierarchical Feature Management | 📊 HIGH | P9-006 to P9-009 | ✅ Complete |
| REQ-22: Agent.md Configuration | 📊 HIGH | P9-010 to P9-014 | ✅ Complete |
| REQ-23: Enrichment Rules Engine | ⚡ CRITICAL | P9-015 to P9-022 | ✅ Complete |
| REQ-24: Dynamic Node Types | ⚡ CRITICAL | P9-023 to P9-030 | ✅ Complete |
| REQ-25: Leaf-First Enrichment Order | 📊 HIGH | P9-031 to P9-035 | ✅ Complete |
| REQ-26: Multi-Provider LLM & Per-Task Models | 📊 HIGH | P5-036 to P5-053 | ⬜ (NEW) |
| REQ-27: Tool-Assisted Feature Discovery | ⚡ CRITICAL | P5-054 to P5-060 | ⬜ (NEW) |
| REQ-28: Node Discovery Tools & AI File Processing | ⚡ CRITICAL | P5-061 to P5-071 | ⬜ (NEW) |

---

## 📅 PHASE 0: Preparation (Before Phase 2)

**Purpose**: Create essential Rust-specific specifications and test infrastructure before starting Phase 2 implementation.

**Duration**: 3 days

**Prerequisites**: Phase 1 complete ✅

| ID | Task | Priority | Status | Dependencies | Notes |
|----|------|----------|--------|--------------|-------|
| P2-000 | Create ERROR_HANDLING_SPEC.md | 🔴 CRITICAL | ✅ | Phase 1 | Define Rust error types hierarchy (ParserError, IndexingError, CodeAnalysisError) |
| P2-000-A | Create ASYNC_SYNC_INTEGRATION.md | 🔴 CRITICAL | ✅ | Phase 1 | Document spawn_blocking patterns for CPU-intensive parsing |
| P2-000-B | Create AST_CACHE_DESIGN.md | 🔴 CRITICAL | ✅ | Phase 1 | LRU cache design with DashMap and memory estimation |
| P2-000-C | Setup test framework & fixtures | 🔴 CRITICAL | ✅ | Phase 1 | Add criterion, tempfile to Cargo.toml; create test structure |

**Deliverables**:
- ✅ 3 new specification files with complete Rust implementations
- ✅ Test framework configured (criterion for benchmarks, tempfile for integration tests)
- ✅ Test directory structure created (unit/, integration/, benchmarks/, fixtures/)
- ✅ Test fixtures for multiple languages (Java, Python, JavaScript samples)

---

## 📅 PHASE 1: Foundation & Infrastructure

### 1.1 Project Setup & DevOps

| ID | Task | Priority | Status | Dependencies | Notes |
|----|------|----------|--------|--------------|-------|
| P1-001 | Setup Rust backend project (Actix-web, Cargo workspace) | 🔴 CRITICAL | ✅ | - | Created `backend/` structure |
| P1-002 | Setup React frontend (Vite, TypeScript, Tailwind) | 🔴 CRITICAL | ✅ | - | Created `frontend/` structure |
| P1-003 | Docker Compose (FalkorDB + MySQL + Redis) | 🔴 CRITICAL | ✅ | - | See DATABASE_SCHEMA_SPEC.md |
| P1-004 | Environment configuration (.env, config.rs) | 🔴 CRITICAL | ✅ | P1-001, P1-002 | See CLAUDE.md#Configuration |
| P1-005 | GitHub Actions CI/CD pipeline | 🟡 MEDIUM | ✅ | P1-001 | Created .github/workflows/ci.yml |

### 1.2 Database Schema & Migrations

| ID | Task | Priority | Status | Dependencies | Notes |
|----|------|----------|--------|--------------|-------|
| P1-006 | MySQL schema: users table | 🔴 CRITICAL | ✅ | P1-003 | Created migrations/001_create_users_table.sql |
| P1-007 | MySQL schema: projects table | 🔴 CRITICAL | ✅ | P1-006 | Created migrations/002_create_projects_table.sql |
| P1-008 | MySQL schema: project_configs table | 🔴 CRITICAL | ✅ | P1-007 | Created migrations/003_create_project_configs_table.sql |
| P1-009 | MySQL schema: indexing_jobs table | 🔴 CRITICAL | ✅ | P1-007 | Created migrations/004_create_indexing_jobs_table.sql |
| P1-010 | MySQL schema: api_keys table | 🟡 HIGH | ✅ | P1-006 | Created migrations/005_create_api_keys_table.sql |
| P1-011 | SQLx models & database connections | 🔴 CRITICAL | ✅ | P1-006 | Models in src/models/, DB in src/db/ |
| P1-012 | FalkorDB graph schema: Node types | 🔴 CRITICAL | ✅ | P1-003 | Created db/graph_schema.rs with 15 node types |
| P1-013 | FalkorDB graph schema: Relationships | 🔴 CRITICAL | ✅ | P1-012 | Relationship types in graph_schema.rs |
| P1-014 | FalkorDB vector index setup (HNSW, 768-dim) | 🟡 HIGH | ✅ | P1-012 | Vector index in db/graph_operations.rs |

### 1.3 Authentication System

| ID | Task | Priority | Status | Dependencies | Notes |
|----|------|----------|--------|--------------|-------|
| P1-015 | User registration endpoint | 🔴 CRITICAL | ✅ | P1-011 | Created api/auth.rs with register endpoint |
| P1-016 | Argon2 password hashing | 🔴 CRITICAL | ✅ | P1-015 | Created utils/password.rs with Argon2 |
| P1-017 | User login endpoint + JWT generation | 🔴 CRITICAL | ✅ | P1-015 | Login endpoint + utils/jwt.rs |
| P1-018 | JWT middleware for protected routes | 🔴 CRITICAL | ✅ | P1-017 | Created api/middleware.rs with JwtAuth |
| P1-019 | Token refresh mechanism | 🟡 HIGH | ✅ | P1-018 | refresh_token support in services/auth_service.rs |
| P1-020 | Token blacklist (Redis) | 🟡 HIGH | ✅ | P1-019, P1-003 | Created services/token_blacklist_service.rs |
| P1-021 | Frontend: Auth context provider | 🔴 CRITICAL | ✅ | P1-002 | Created stores/authStore.ts with Zustand |
| P1-022 | Frontend: Login form component | 🔴 CRITICAL | ✅ | P1-021 | Created components/auth/LoginForm.tsx |
| P1-023 | Frontend: Register form component | 🔴 CRITICAL | ✅ | P1-021 | Created components/auth/RegisterForm.tsx |
| P1-024 | Frontend: ProtectedRoute component | 🔴 CRITICAL | ✅ | P1-021 | Created components/auth/ProtectedRoute.tsx |
| P1-025 | Rate limiting middleware | 🟡 HIGH | ✅ | P1-018 | Created services/rate_limiter_service.rs + middleware |

---

## 📅 PHASE 2: Parser & Indexing Engine

### 2.1 Tree-sitter Integration

| ID | Task | Priority | Status | Dependencies | Notes |
|----|------|----------|--------|--------------|-------|
| P2-001 | Tree-sitter Rust bindings setup | 🔴 CRITICAL | ✅ | P1-001 | Created parsers/parser_pool.rs with thread-local parsers |
| P2-002 | Language grammars: Python | 🔴 CRITICAL | ✅ | P2-001 | tree-sitter-python integrated |
| P2-003 | Language grammars: JavaScript/TypeScript | 🔴 CRITICAL | ✅ | P2-001 | tree-sitter-javascript, tree-sitter-typescript (incl TSX) |
| P2-004 | Language grammars: Java | 🔴 CRITICAL | ✅ | P2-001 | tree-sitter-java integrated |
| P2-005 | Language grammars: C++ | 🟡 HIGH | ✅ | P2-001 | tree-sitter-cpp, tree-sitter-c integrated |
| P2-006 | Language grammars: Go, Rust, C | 🟡 HIGH | ✅ | P2-001 | tree-sitter-go, tree-sitter-rust integrated |
| P2-007 | Language configuration system | 🔴 CRITICAL | ✅ | P2-002 | Created parsers/language_config.rs with 8 languages |

### 2.2 Processor System

| ID | Task | Priority | Status | Dependencies | Notes |
|----|------|----------|--------|--------------|-------|
| P2-008 | ProcessorFactory with DI | 🔴 CRITICAL | ✅ | P2-007 | Ref: parsers/factory.py |
| P2-009 | DefinitionProcessor | 🔴 CRITICAL | ✅ | P2-008 | Functions, classes, methods - 35 tests passing |
| P2-010 | ImportProcessor | 🔴 CRITICAL | ✅ | P2-008 | Module resolution - 24 import tests passing |
| P2-011 | StructureProcessor | 🔴 CRITICAL | ✅ | P2-008 | Packages, folders, files - 5 tests passing + factory integration |
| P2-012 | CallProcessor | 🔴 CRITICAL | ✅ | P2-009, P2-010 | CALLS relationships - 4 language extractors + 5-phase resolution |
| P2-013 | TypeInferenceEngine | 🟡 HIGH | ✅ | P2-012 | Cross-language type inference with generic tracking |
| P2-013-A | Generic Type Tracker (REQ-14) | 🔴 CRITICAL | ✅ | P2-013 | Track List<User>, Map<K,V> type parameters - 13 tests passing |
| P2-013-B | Method Reference Support (REQ-15) | 🟡 HIGH | ✅ | P2-012, P2-013 | Java 8+ Class::method resolution - 13 unit tests, 6 integration tests |
| P2-013-C | Callback Body Call Tracking (REQ-16) | 🔴 CRITICAL | ✅ | P2-012 | Track calls inside lambdas/arrows - 48 tests (JS, Python, Java) |

### 2.3 Graph Indexing (REQ-1, REQ-2)

| ID | Task | Priority | Status | Dependencies | Notes |
|----|------|----------|--------|--------------|-------|
| P2-014 | FunctionRegistryTrie | 🔴 CRITICAL | ✅ | P2-009 | O(k) qualified name lookup - 11 tests passing |
| P2-015 | Parallel AST parsing (Rayon) | 🔴 CRITICAL | ✅ | P2-008 | **REQ-1**: 5-10x speedup - 4 tests passing |
| P2-016 | DashMap concurrent AST cache | 🔴 CRITICAL | ✅ | P2-015 | DashMap + BTreeMap LRU + staleness detection - 10 tests passing |
| P2-017 | FalkorDBIngestor: batched writes | 🔴 CRITICAL | ✅ | P1-012 | Batched MERGE queries with UNWIND |
| P2-018 | GraphUpdater orchestration | 🔴 CRITICAL | ✅ | P2-017 | 4-pass pipeline: Structure→Definitions→Calls→Flush |
| P2-019 | Incremental parsing (Tree-sitter edit API) | 🟡 HIGH | ✅ | P2-015 | **REQ-2**: 30-100x speedup - IncrementalParser with InputEdit computation, 19 tests |

### 2.4 Real-time Updates (REQ-4)

| ID | Task | Priority | Status | Dependencies | Notes |
|----|------|----------|--------|--------------|-------|
| P2-020 | AffectedScopeAnalyzer | 🔴 CRITICAL | ✅ | P2-018 | **REQ-4**: Detect change scope - 15 tests, smart_update_file() |
| P2-021 | Smart CALLS edge update | 🔴 CRITICAL | ✅ | P2-020 | **REQ-4**: O(1) CALLS update for LocalOnly - SmartCallsUpdater, call diffing, 8 tests |
| P2-022 | File watcher (notify-rs) | 🟡 HIGH | ✅ | P2-021 | RealtimeUpdater with debouncing, 7 tests |

---

## 📅 PHASE 3: Project Management & Upload

### 3.1 Project CRUD

| ID | Task | Priority | Status | Dependencies | Notes |
|----|------|----------|--------|--------------|-------|
| P3-001 | ProjectService: create, update, delete, list | 🔴 CRITICAL | ✅ | P1-011 | CRUD + status validation, 8 tests |
| P3-002 | Project API endpoints | 🔴 CRITICAL | ✅ | P3-001 | REST API: POST/GET/PUT/DELETE /api/projects, 5 tests |
| P3-003 | Project status state machine | 🔴 CRITICAL | ✅ | P3-001 | 7 states with validate_status_transition (in P3-001) |
| P3-004 | Multi-tenant isolation (graph-per-tenant) | 🔴 CRITICAL | ✅ | P3-001, P1-012 | **REQ-8**: TenantGraphService, 3 tests |

### 3.2 Source Upload & Storage

| ID | Task | Priority | Status | Dependencies | Notes |
|----|------|----------|--------|--------------|-------|
| P3-005 | File upload endpoint (multipart) | 🔴 CRITICAL | ✅ | P3-002 | POST /api/projects/{id}/upload with actix-multipart, 1 test |
| P3-006 | ZIP/tar.gz extraction | 🔴 CRITICAL | ✅ | P3-005 | zip, tar, flate2 crates with security checks |
| P3-007 | Git repository cloning | 🟡 HIGH | ✅ | P3-005 | git2 crate, POST /api/projects/{id}/upload/git, 8 tests |
| P3-008 | Storage service (local filesystem) | 🔴 CRITICAL | ✅ | P3-006 | StorageService with STORAGE_PATH, 19 tests |
| P3-009 | File validation & sanitization | 🟡 HIGH | ✅ | P3-005 | Size limits, path sanitization, archive bomb protection |

### 3.3 Indexing Job System

| ID | Task | Priority | Status | Dependencies | Notes |
|----|------|----------|--------|--------------|-------|
| P3-010 | Job queue (Redis) | 🔴 CRITICAL | ✅ | P1-003 | IndexingJobService with FIFO queue (RPUSH/LPOP), 9 tests |
| P3-011 | Background worker for indexing | 🔴 CRITICAL | ✅ | P3-010 | IndexingWorker with Tokio, 4-stage pipeline |
| P3-012 | Job status tracking (8 stages) | 🔴 CRITICAL | ✅ | P3-011 | 8 stages: queued→running→parsing→enriching→embedding→finalizing→completed/failed |
| P3-013 | WebSocket server (real-time progress) | 🔴 CRITICAL | ✅ | P3-012 | actix-ws, /ws/projects/{id}/indexing, heartbeat + events |
| P3-014 | Redis pub/sub for job events | 🔴 CRITICAL | ✅ | P3-013 | IndexingPubSubService, 9 event types, broadcast channels |
| P3-015 | Cost estimation before indexing | 🟡 HIGH | ✅ | P3-012 | estimate_cost(), GET /api/projects/{id}/index/estimate |

---

## 📅 PHASE 4: Embedding & Vector Search

### 4.1 Embedding Generation (REQ-5, REQ-7)

| ID | Task | Priority | Status | Dependencies | Notes |
|----|------|----------|--------|--------------|-------|
| P4-001 | ONNX Runtime integration | 🔴 CRITICAL | ⬜ | P1-001 | ort = "2.0" |
| P4-002 | UniXcoder model loading | 🔴 CRITICAL | ⬜ | P4-001 | unixcoder-base.onnx |
| P4-003 | Batched embedding (batch 16-32) | 🔴 CRITICAL | ⬜ | P4-002 | **REQ-5**: 30-60x speedup |
| P4-004 | GPU acceleration (CUDA) | 🟡 HIGH | ⬜ | P4-003 | Optional fallback |
| P4-005 | Real-time embedding update queue | 🔴 CRITICAL | ⬜ | P4-003 | **REQ-7**: <1s latency |

### 4.2 FalkorDB Vector Integration (REQ-12)

| ID | Task | Priority | Status | Dependencies | Notes |
|----|------|----------|--------|--------------|-------|
| P4-006 | Store embeddings as node properties | 🔴 CRITICAL | ⬜ | P4-003, P1-014 | **REQ-12** |
| P4-007 | Vector search (db.idx.vector.queryNodes) | 🔴 CRITICAL | ⬜ | P4-006 | FalkorDB native |
| P4-008 | Hybrid search: vector + keyword | 🟡 HIGH | ⬜ | P4-007 | **REQ-9**: 70/30 weight |

### 4.3 Expanded Embedding Scope (REQ-6)

| ID | Task | Priority | Status | Dependencies | Notes |
|----|------|----------|--------|--------------|-------|
| P4-009 | Embed Class nodes | 🟡 HIGH | ⬜ | P4-003 | **REQ-6** |
| P4-010 | Embed Module nodes | 🟡 HIGH | ⬜ | P4-003 | **REQ-6** |
| P4-011 | Chunking for long functions | 🟢 MEDIUM | ⬜ | P4-003 | **REQ-10**: 2048 tokens |

---

## 📅 PHASE 5: LLM Integration & Enrichment

### 5.1 LLM Provider Abstraction

| ID | Task | Priority | Status | Dependencies | Notes |
|----|------|----------|--------|--------------|-------|
| P5-001 | LLMProvider trait | 🔴 CRITICAL | ✅ | P1-001 | Async trait, object-safe with generate_json free function |
| P5-002 | Gemini API client | 🔴 CRITICAL | ✅ | P5-001 | GeminiClient with async_trait |
| P5-003 | OpenRouter API client | 🔴 CRITICAL | ⬜ | P5-001 | Unified access to 100+ LLM models (OpenAI, Anthropic, Google, etc.) |
| P5-004 | Rate limiting & retry logic | 🔴 CRITICAL | ✅ | P5-001 | RateLimitedProvider with token bucket + exponential backoff |

### 5.1.5 Feature Management (NEW - REQ-17)

| ID | Task | Priority | Status | Dependencies | Notes |
|----|------|----------|--------|--------------|-------|
| P5-017 | Feature node schema in FalkorDB | 🔴 CRITICAL | ✅ | P1-012 | Create :Feature node, BELONGS_TO_FEATURE relationship |
| P5-018 | Feature CRUD API endpoints | 🔴 CRITICAL | ✅ | P3-002, P5-017 | POST/GET/PUT/DELETE /api/projects/{id}/features |
| P5-019 | ~~Pattern matching~~ → **LLM assigns in enrichment** | 🟢 LOW | ❌ REMOVED | - | Feature assignment done by LLM during enrichment (P5-006/007/008) |
| P5-020 | Feature clustering report API | 🟡 HIGH | ✅ | P5-006 | GET /api/projects/{id}/features/analysis - Enhanced parsing |

### 5.1.6 Project System Prompt (NEW - REQ-18)

| ID | Task | Priority | Status | Dependencies | Notes |
|----|------|----------|--------|--------------|-------|
| P5-021 | ProjectSystemPrompt schema (MySQL) | 🔴 CRITICAL | ✅ | P1-006 | Table: project_system_prompts |
| P5-022 | System prompt templates (5 types) | 🔴 CRITICAL | ✅ | P5-021 | Web app, Backend service, Library, Microservices, Monolith |
| P5-023 | LLM-assisted prompt generation | 🟡 HIGH | ✅ | P5-002, P5-021 | PromptGenerator + POST .../generate endpoint |
| P5-024 | System prompt CRUD API | 🔴 CRITICAL | ✅ | P5-021 | GET/PUT /api/projects/{id}/system-prompt |
| P5-025 | Staleness detection for prompts | 🟢 MEDIUM | ✅ | P5-024 | StalenessService + GET .../staleness endpoint |

### 5.2 Data Enrichment Pipeline (REQ-13) - **WITH FEATURE ASSIGNMENT**

> **Key Change**: LLM assigns feature_code during enrichment. Each enrichment prompt includes:
> 1. Project System Prompt (context)
> 2. Feature List (USER_AUTH, PAYMENT, etc.)
> 3. Entity code + surrounding context
>
> LLM outputs: enrichment fields + `feature_code` + `feature_confidence` + `feature_reasoning`

| ID | Task | Priority | Status | Dependencies | Notes |
|----|------|----------|--------|--------------|-------|
| P5-005 | System overview extraction | 🟡 HIGH | ⬜ | P5-002 | Architecture, tech stack |
| P5-006 | Class enrichment (30+ fields + feature) | 🔴 CRITICAL | ✅ | P5-002, P5-018, P5-024 | EnrichmentService.enrich_class() with feature assignment |
| P5-007 | Method enrichment (35+ fields + feature) | 🔴 CRITICAL | ✅ | P5-002, P5-018, P5-024 | EnrichmentService.enrich_method() with feature assignment |
| P5-008 | Module enrichment (+ feature) | 🟡 HIGH | ✅ | P5-002, P5-018, P5-024 | EnrichmentService.enrich_module() with feature assignment |
| P5-009 | Redis caching (1-week TTL) | 🔴 CRITICAL | ✅ | P5-006, P1-003 | EnrichmentCache with content-hash keys, CacheMetrics |
| P5-010 | Batched LLM requests (5 entities/call) | 🟡 HIGH | ✅ | P5-006 | enrich_classes_batch, enrich_methods_batch |
| P5-011 | Cost estimation tool | 🟡 HIGH | ⬜ | P5-010 | <$100 per 100K LOC |

### 5.2.5 Enrichment Post-Processing (Feature + Validation)

| ID | Task | Priority | Status | Dependencies | Notes |
|----|------|----------|--------|--------------|-------|
| P5-026 | Enrichment prompt templates (Class/Method/Module) | 🔴 CRITICAL | ✅ | P5-002 | Prompts in EnrichmentService with system_prompt + features |
| P5-027 | Enrichment output validation | 🔴 CRITICAL | ✅ | P5-026 | Serde defaults + required field validation in models |
| P5-028 | BELONGS_TO_FEATURE + node property update | 🔴 CRITICAL | ✅ | P5-027, P5-017 | create_feature_relationship() + update_*_properties() |

### 5.3 Cypher Generation & RAG

| ID | Task | Priority | Status | Dependencies | Notes |
|----|------|----------|--------|--------------|-------|
| P5-012 | CypherGenerator | 🔴 CRITICAL | ⬜ | P5-002 | NL → Cypher |
| P5-013 | RAGOrchestrator | 🔴 CRITICAL | ⬜ | P5-012 | Main agent |
| P5-014 | Query response formatting | 🔴 CRITICAL | ⬜ | P5-013 | Markdown output |
| P5-015 | Tool definitions for agent | 🟡 HIGH | ⬜ | P5-013 | Ref: tools/*.py |
| P5-016 | Prompt templates | 🟡 HIGH | ⬜ | P5-013 | Ref: prompts.py |

### 5.4 Custom Enrichment Templates (NEW - REQ-19)

| ID | Task | Priority | Status | Dependencies | Notes |
|----|------|----------|--------|--------------|-------|
| P5-029 | EnrichmentPromptTemplate schema (MySQL) | 🔴 CRITICAL | ✅ | P1-006 | Table: enrichment_templates with FieldDefinition JSON |
| P5-030 | Default templates (Class/Method/Module) | 🔴 CRITICAL | ✅ | P5-029 | 3 default templates với required_fields |
| P5-031 | Custom template CRUD API | 🔴 CRITICAL | ✅ | P5-029 | POST/GET/PUT/DELETE /api/projects/{id}/enrichment-templates |
| P5-032 | Template validation service | 🔴 CRITICAL | ✅ | P5-030 | TemplateValidationService with Handlebars validation |
| P5-033 | LLM output validation against schema | 🔴 CRITICAL | ✅ | P5-032, P5-006 | LLMOutputValidator with type/enum/rule validation |
| P5-034 | Store custom fields in FalkorDB | 🟡 HIGH | ✅ | P5-033 | CustomEnrichmentProperties, CustomEnrichmentService, FalkorDB storage |
| P5-035 | Custom fields in embedding input | 🟡 HIGH | ✅ | P5-034, P4-003 | EmbeddingInputBuilder with custom_enrichment_text support |

### 5.5 Multi-Provider LLM Integration & Per-Task Model Selection (NEW)

> **Purpose**: Enable users to select different LLM providers AND models for different tasks
> - **6 Supported Providers**: OpenRouter, Google (Gemini), OpenAI, Anthropic (Claude), Ollama (local), Azure OpenAI
> - OpenRouter provides unified gateway to 100+ models; other providers allow direct API access
> - Users can store API keys for multiple providers and choose provider+model per task
> - Optimize for cost, speed, quality, or privacy (Ollama for local/self-hosted)
> - See: DATABASE_SCHEMA_SPEC.md Section 12, USER_WORKFLOW_AND_API_SPEC.md Section 10

| ID | Task | Priority | Status | Dependencies | Notes |
|----|------|----------|--------|--------------|-------|
| P5-036 | LLMProviderClient implementations | 🔴 CRITICAL | ⬜ | P5-001 | Implement LLMProvider for OpenRouter, Google, OpenAI, Anthropic, Ollama, Azure |
| P5-037 | user_llm_providers schema (MySQL) | 🔴 CRITICAL | ✅ | P1-006 | Migration 012: user_llm_providers (encrypted API keys per provider) |
| P5-038 | task_model_configs schema (MySQL) | 🔴 CRITICAL | ✅ | P1-006 | Migration 013: task_model_configs with provider + model per task type |
| P5-039 | global_llm_configs schema (MySQL) | 🟡 HIGH | ✅ | P5-038 | Migration 014: global_llm_configs (7 default configs) |
| P5-040 | available_models schema (MySQL) | 🟡 HIGH | ✅ | P5-037 | Migration 015: available_models (120+ models with pricing) |
| P5-041 | llm_request_logs schema (MySQL) | 🟡 HIGH | ✅ | P5-038 | Migration 016: llm_request_logs + analytics views |
| P5-042 | UserLLMProviderService | 🔴 CRITICAL | ⬜ | P5-037 | Encrypted key storage, multi-provider management |
| P5-043 | TaskModelConfigService | 🔴 CRITICAL | ⬜ | P5-038, P5-039 | CRUD + get_effective_config() with provider+model fallback |
| P5-044 | LLMUsageService | 🟡 HIGH | ⬜ | P5-041 | Request logging, cost calculation, analytics |
| P5-045 | LLM Provider API endpoints | 🔴 CRITICAL | ⬜ | P5-042 | POST/GET/DELETE /api/user/llm-providers |
| P5-046 | Task Model Config API endpoints | 🔴 CRITICAL | ⬜ | P5-043 | GET/PUT/DELETE /api/projects/{id}/task-models/{type} |
| P5-047 | Available Models API endpoint | 🟡 HIGH | ⬜ | P5-040 | GET /api/llm/models (grouped by provider) |
| P5-048 | LLM Usage API endpoints | 🟡 HIGH | ⬜ | P5-044 | GET /api/projects/{id}/llm-usage, GET /api/user/llm-usage |
| P5-049 | LLMProviderFactory | 🔴 CRITICAL | ⬜ | P5-036, P5-042 | Factory to get provider client by enum |
| P5-050 | Update EnrichmentService for multi-provider | 🔴 CRITICAL | ⬜ | P5-043, P5-049 | Use TaskModelConfigService + LLMProviderFactory |
| P5-051 | Frontend: Provider Key Management UI | 🔴 CRITICAL | ⬜ | P5-045, P7-013 | Multi-provider API key CRUD |
| P5-052 | Frontend: Task Model Config UI | 🟡 HIGH | ⬜ | P5-046, P7-013 | Provider + model selection per task type |
| P5-053 | Frontend: LLM Usage Dashboard | 🟢 MEDIUM | ⬜ | P5-048, P7-012 | Cost tracking, breakdown by provider/model/task |

### 5.6 Tool-Assisted Feature Discovery for Enrichment (NEW - REQ-27)

> **Problem**: Khi enrichment class/method/file, cần xác định entity thuộc feature nào trong danh sách features.
> Nếu danh sách features quá dài (100+ features), việc truyền toàn bộ vào prompt sẽ:
> - Tốn context window
> - Giảm chất lượng clustering do LLM bị overwhelm
>
> **Solution**: Cung cấp Tools/MCP để LLM tự search/discover features thay vì truyền toàn bộ list vào prompt.
> - LLM gọi tool để search feature theo keyword/semantic
> - LLM có thể browse feature hierarchy từng phần
> - Giảm context, tăng độ chính xác clustering

| ID | Task | Priority | Status | Dependencies | Notes |
|----|------|----------|--------|--------------|-------|
| P5-054 | Feature Discovery Tools Specification | 🔴 CRITICAL | ⬜ | P5-017, P9-006 | Design tool interfaces: search, list, hierarchy, get_details |
| P5-055 | FeatureSearchTool implementation | 🔴 CRITICAL | ⬜ | P5-054 | Semantic search features by description/keywords |
| P5-056 | FeatureListTool implementation | 🔴 CRITICAL | ⬜ | P5-054 | Paginated list, filter by parent/level, max 20 items |
| P5-057 | FeatureHierarchyTool implementation | 🟡 HIGH | ⬜ | P5-054 | Browse feature tree, expand/collapse branches |
| P5-058 | Feature vector embedding | 🟡 HIGH | ⬜ | P5-055, P4-003 | Embed feature name+description for semantic search |
| P5-059 | Tool-enabled enrichment prompts | 🔴 CRITICAL | ⬜ | P5-055, P5-056, P5-026 | Update prompts to use tools instead of full feature list |
| P5-060 | EnrichmentService tool integration | 🔴 CRITICAL | ⬜ | P5-059, P5-049 | Run enrichment with tool calling, handle tool responses |

### 5.7 Node Discovery Tools & AI File Processing (NEW - REQ-28)

> **Problem**: Non-parseable files (JSP, HTML templates, config files) cần được xử lý bằng AI.
> LLM cần tools để discover các nodes đã parse (Java classes, methods) để:
> - Tạo relationships cross-language (JSP → Java Controller)
> - Enrich dựa trên context của related nodes
>
> **Use Cases**:
> - JSP files cần link tới Java Controllers/Models
> - Angular templates cần link tới TypeScript components
> - Spring XML configs cần link tới Java beans
> - GraphQL schemas cần link tới resolvers
>
> **See**: [NODE_DISCOVERY_TOOLS_SPEC.md](docs/specifications/NODE_DISCOVERY_TOOLS_SPEC.md)

| ID | Task | Priority | Status | Dependencies | Notes |
|----|------|----------|--------|--------------|-------|
| P5-061 | Node Discovery Tools Specification | 🔴 CRITICAL | ✅ | P5-054, P2-018 | See NODE_DISCOVERY_TOOLS_SPEC.md |
| P5-062 | SearchNodesTool implementation | 🔴 CRITICAL | ⬜ | P5-061 | Semantic/keyword search nodes by name, type, language |
| P5-063 | GetNodeByFQNTool implementation | 🔴 CRITICAL | ⬜ | P5-061 | Get detailed node by qualified name |
| P5-064 | ListMethodsTool implementation | 🟡 HIGH | ⬜ | P5-061 | List methods in class/file with signatures |
| P5-065 | GetNodeByPathTool implementation | 🟡 HIGH | ⬜ | P5-061 | Get all nodes in a specific file |
| P5-066 | FindByImportTool implementation | 🔴 CRITICAL | ⬜ | P5-061 | Find nodes matching import pattern |
| P5-067 | GetRelatedNodesTool implementation | 🟡 HIGH | ⬜ | P5-061 | Find nodes related via CALLS/USES/EXTENDS |
| P5-068 | SearchByAnnotationTool (Java) | 🟢 MEDIUM | ⬜ | P5-061 | Find nodes by annotation (@Controller, @GetMapping) |
| P5-069 | AIFileProcessor service | 🔴 CRITICAL | ⬜ | P5-062-068 | Process non-parseable files with LLM + tools |
| P5-070 | Non-parseable file enrichment flow | 🔴 CRITICAL | ⬜ | P5-069, P5-060 | Integration in enrichment pipeline |
| P5-071 | Cross-language relationship creation | 🔴 CRITICAL | ⬜ | P5-070 | Create RENDERS_FROM, LINKS_TO, USES relationships |

---

## 📅 PHASE 6: Query & Search APIs

### 6.1 Query Endpoints

| ID | Task | Priority | Status | Dependencies | Notes |
|----|------|----------|--------|--------------|-------|
| P6-001 | Natural language query endpoint | 🔴 CRITICAL | ⬜ | P5-013 | POST /api/projects/{id}/query |
| P6-002 | Semantic search endpoint | 🔴 CRITICAL | ⬜ | P4-007 | POST /api/projects/{id}/search |
| P6-003 | Graph traversal query endpoint | 🟡 HIGH | ⬜ | P2-018 | Graph exploration |
| P6-004 | Code retrieval by qualified name | 🔴 CRITICAL | ⬜ | P2-014 | FQN lookup |
| P6-005 | Hybrid search endpoint | 🟡 HIGH | ⬜ | P4-008 | 70% semantic + 30% keyword |

### 6.2 Search Filters & Ranking

| ID | Task | Priority | Status | Dependencies | Notes |
|----|------|----------|--------|--------------|-------|
| P6-006 | Filters: entity type, file path, language | 🟡 HIGH | ⬜ | P6-002 | Query parameters |
| P6-007 | Weighted scoring system | 🟡 HIGH | ⬜ | P6-005 | Configurable weights |
| P6-008 | Pagination | 🔴 CRITICAL | ⬜ | P6-002 | limit, offset |
| P6-009 | Search suggestions/autocomplete | 🟢 MEDIUM | ⬜ | P6-002 | Qualified name prefix |
| P6-010 | Search history | 🟢 MEDIUM | ⬜ | P6-002 | Per-user |

---

## 📅 PHASE 7: Frontend Development

### 7.1 Core UI Components

| ID | Task | Priority | Status | Dependencies | Notes |
|----|------|----------|--------|--------------|-------|
| P7-001 | Layout: Header, Sidebar, Footer | 🔴 CRITICAL | ✅ | P1-002 | Header.tsx, Sidebar.tsx, Layout.tsx |
| P7-002 | UI primitives: Button, Input, Modal | 🔴 CRITICAL | ✅ | P7-001 | Radix UI + Tailwind |
| P7-003 | Form components (React Hook Form + Zod) | 🔴 CRITICAL | ✅ | P7-002 | Validation with Zod |
| P7-004 | Toast notifications | 🟡 HIGH | ✅ | P7-002 | Radix Toast + ToastContextProvider |
| P7-005 | Loading skeletons | 🟡 HIGH | ✅ | P7-002 | Skeleton, SkeletonCard, SkeletonTable |

### 7.2 Authentication Pages

| ID | Task | Priority | Status | Dependencies | Notes |
|----|------|----------|--------|--------------|-------|
| P7-006 | LoginPage | 🔴 CRITICAL | ✅ | P1-022 | Already existed from P1 |
| P7-007 | RegisterPage | 🔴 CRITICAL | ✅ | P1-023 | Already existed from P1 |
| P7-008 | Password reset flow | 🟡 HIGH | ⬜ | P7-006 | Email verification (deferred) |

### 7.3 Project Management Pages

| ID | Task | Priority | Status | Dependencies | Notes |
|----|------|----------|--------|--------------|-------|
| P7-009 | DashboardPage | 🔴 CRITICAL | ✅ | P1-024 | Project list with create modal |
| P7-010 | ProjectCard component | 🔴 CRITICAL | ✅ | P7-009 | Status badge, time ago |
| P7-011 | CreateProjectModal | 🔴 CRITICAL | ✅ | P7-009 | Name, description form |
| P7-012 | ProjectDetailPage | 🔴 CRITICAL | ✅ | P7-009 | Project overview, stats, actions |
| P7-013 | ProjectConfigPage | 🟡 HIGH | ✅ | P7-012 | View/edit config, status indicator |
| P7-014 | SystemOverviewWizard | 🟡 HIGH | ✅ | P7-013 | 5-step wizard: overview, tech, domains, components, review |

### 7.4 Upload & Indexing Pages

| ID | Task | Priority | Status | Dependencies | Notes |
|----|------|----------|--------|--------------|-------|
| P7-015 | FileUploader (drag-and-drop) | 🔴 CRITICAL | ✅ | P7-012 | react-dropzone, ZIP/tar.gz upload |
| P7-016 | GitCloneForm | 🟡 HIGH | ✅ | P7-012 | Git URL, branch, auth token |
| P7-017 | IndexingProgressPage | 🔴 CRITICAL | ✅ | P3-013 | Progress tracking (mock WS) |
| P7-018 | StageIndicator (8 stages) | 🔴 CRITICAL | ✅ | P7-017 | Visual + compact variant |
| P7-019 | ActivityLog component | 🟡 HIGH | ✅ | P7-017 | Collapsible, auto-scroll |
| P7-020 | CostEstimate component | 🟡 HIGH | ✅ | P7-017 | Files, entities, time, cost display |

### 7.5 Query & Search Pages

| ID | Task | Priority | Status | Dependencies | Notes |
|----|------|----------|--------|--------------|-------|
| P7-021 | QueryPage | 🔴 CRITICAL | ⬜ | P6-001 | Natural language input |
| P7-022 | SearchBar with suggestions | 🔴 CRITICAL | ⬜ | P6-002 | Autocomplete |
| P7-023 | SearchResults + ResultCard | 🔴 CRITICAL | ⬜ | P7-022 | Result display |
| P7-024 | FilterPanel | 🟡 HIGH | ⬜ | P7-023 | Type, language filters |
| P7-025 | CodeViewer (syntax highlighting) | 🔴 CRITICAL | ⬜ | P7-023 | Monaco or Prism |

### 7.6 Graph Visualization

| ID | Task | Priority | Status | Dependencies | Notes |
|----|------|----------|--------|--------------|-------|
| P7-026 | GraphViewer (react-force-graph) | 🟡 HIGH | ✅ | P7-012 | Interactive force-directed graph with react-force-graph-2d |
| P7-027 | NodeDetails panel | 🟡 HIGH | ✅ | P7-026 | Node properties, relationships, call graph navigation |
| P7-028 | Full Graph API Endpoint | 🟡 HIGH | ✅ | P7-026 | GET /graph/full returns all nodes and edges |

### 7.7 Feature & System Prompt UI (NEW)

| ID | Task | Priority | Status | Dependencies | Notes |
|----|------|----------|--------|--------------|-------|
| P7-029 | FeatureListPage | 🔴 CRITICAL | ✅ | P5-018 | CRUD danh sách features |
| P7-030 | FeatureForm (create/edit) | 🔴 CRITICAL | ✅ | P7-029 | code, name, description, criticality, package_patterns |
| P7-031 | FeatureClusteringView | 🟡 HIGH | ✅ | P7-029 | Hiển thị classes grouped by feature |
| P7-032 | SystemPromptEditor | 🔴 CRITICAL | ✅ | P5-024 | Markdown editor with preview |
| P7-033 | SystemPromptTemplateSelector | 🔴 CRITICAL | ✅ | P7-032 | Select from 5 templates |
| P7-034 | LLMGeneratePromptButton | 🟡 HIGH | ✅ | P5-023, P7-032 | Generate with LLM + loading state |

### 7.8 Custom Enrichment Template UI (NEW)

| ID | Task | Priority | Status | Dependencies | Notes |
|----|------|----------|--------|--------------|-------|
| P7-035 | EnrichmentTemplateListPage | 🟡 HIGH | ✅ | P5-031 | List templates per entity type |
| P7-036 | TemplateEditor (JSON/Visual) | 🟡 HIGH | ✅ | P7-035 | Edit required_fields, custom_fields |
| P7-037 | FieldDefinitionBuilder | 🟡 HIGH | ✅ | P7-036 | Visual builder for field schema |
| P7-038 | TemplatePreviewPanel | 🟢 MEDIUM | ✅ | P7-036 | Preview generated prompt |

---

## 📅 PHASE 8: Testing & Optimization

### 8.1 Backend Testing

| ID | Task | Priority | Status | Dependencies | Notes |
|----|------|----------|--------|--------------|-------|
| P8-001 | Unit tests: parsers | 🔴 CRITICAL | ⬜ | P2-012 | cargo test |
| P8-002 | Unit tests: services | 🔴 CRITICAL | ⬜ | P3-001 | Mocking |
| P8-003 | Integration tests: API endpoints | 🔴 CRITICAL | ⬜ | P6-005 | End-to-end |
| P8-004 | Performance benchmarks | 🟡 HIGH | ⬜ | P2-015 | Parse 10K files <60s |
| P8-005 | Multi-language parser tests | 🟡 HIGH | ⬜ | P2-006 | Port from Python tests |

### 8.2 Frontend Testing

| ID | Task | Priority | Status | Dependencies | Notes |
|----|------|----------|--------|--------------|-------|
| P8-006 | Unit tests (Vitest) | 🟡 HIGH | ⬜ | P7-025 | Component tests |
| P8-007 | Integration tests | 🟡 HIGH | ⬜ | P7-021 | Hook testing |
| P8-008 | E2E tests (Cypress) | 🟢 MEDIUM | ⬜ | P7-021 | User flows |

### 8.3 Performance Optimization

| ID | Task | Priority | Status | Dependencies | Notes |
|----|------|----------|--------|--------------|-------|
| P8-009 | AST cache with disk backing | 🟡 HIGH | ⬜ | P2-016 | **REQ-3** |
| P8-010 | Model optimization: INT8 quantization | 🟢 MEDIUM | ⬜ | P4-002 | **REQ-11** |
| P8-011 | Frontend code splitting | 🟡 HIGH | ⬜ | P7-001 | Lazy loading |
| P8-012 | WebSocket reconnection (exponential backoff) | 🟡 HIGH | ⬜ | P7-017 | Reliability |
| P8-013 | API response caching | 🟡 HIGH | ⬜ | P6-001 | Redis/memory |
| P8-014 | Database query optimization | 🟡 HIGH | ⬜ | P6-002 | Indexes, EXPLAIN |

---

## 📅 PHASE 9: Enhanced Project Workflow (NEW)

**Purpose**: Redesign project workflow với Index Plan Preview, Post-Index Configuration, Dynamic Node Types, và Leaf-First Enrichment.

**New Workflow**:
```
1. Create Project → 2. Upload Source → 3. Show Index Plan [NEW] → 4. Start Index
→ 5. Post-Index Config [NEW] → 6. Enrichment (Leaf-first) → 7. Embedding & Complete
```

**Dependencies**: Phase 3 Complete, Phase 5 Partial (Enrichment Service)

### 9.1 Index Plan Preview (REQ-20)

| ID | Task | Priority | Status | Dependencies | Notes |
|----|------|----------|--------|--------------|-------|
| P9-001 | IndexPlanService: generate plan from storage path | 🔴 CRITICAL | ✅ | P3-008 | Walk dir, detect language/processor |
| P9-002 | Index Plan API: GET /api/projects/{id}/index-plan | 🔴 CRITICAL | ✅ | P9-001 | Return tree with stats |
| P9-003 | IndexPlanViewer component (file tree) | 🔴 CRITICAL | ✅ | P9-002 | Tree view with processor icons |
| P9-004 | IndexPlanPage: /projects/:id/index-plan | 🔴 CRITICAL | ✅ | P9-003 | Stats + tree + start button |
| P9-005 | Update ProjectDetailPage: Add "Show Index Plan" | 🔴 CRITICAL | ✅ | P9-004, P7-012 | After upload, before index |

### 9.2 Hierarchical Features (REQ-21)

| ID | Task | Priority | Status | Dependencies | Notes |
|----|------|----------|--------|--------------|-------|
| P9-006 | Modify Feature model: parent_code, depth | 🟡 HIGH | ✅ | P5-017 | MySQL migration |
| P9-007 | Feature parser utility (parse indented text) | 🟡 HIGH | ✅ | P9-006 | Parse "- " or indentation |
| P9-008 | Feature API: bulk import from text | 🟡 HIGH | ✅ | P9-007 | POST /features/import |
| P9-009 | FeatureListEditor component (textarea + preview) | 🟡 HIGH | ✅ | P9-008 | Live preview, drag-drop |

### 9.3 Agent.md Configuration (REQ-22)

| ID | Task | Priority | Status | Dependencies | Notes |
|----|------|----------|--------|--------------|-------|
| P9-010 | MySQL: project_agent_configs table | 🟡 HIGH | ✅ | P1-006 | agent_md_content, features_raw, features_parsed |
| P9-011 | AgentConfig model & service | 🟡 HIGH | ✅ | P9-010 | CRUD operations |
| P9-012 | Agent Config API: GET/PUT /api/projects/{id}/agent-config | 🟡 HIGH | ✅ | P9-011 | REST endpoints |
| P9-013 | AgentMdEditor component (markdown editor) | 🟡 HIGH | ✅ | P9-012 | Monaco/CodeMirror |
| P9-014 | AgentMdPreview component | 🟢 MEDIUM | ✅ | P9-013 | Render markdown (combined with P9-013) |

### 9.4 Enrichment Rules Engine (REQ-23)

| ID | Task | Priority | Status | Dependencies | Notes |
|----|------|----------|--------|--------------|-------|
| P9-015 | MySQL: enrichment_rules table | 🔴 CRITICAL | ✅ | P1-006 | path_pattern, node_type, action_type, template_id |
| P9-016 | EnrichmentRule model & CRUD service | 🔴 CRITICAL | ✅ | P9-015 | priority ordering |
| P9-017 | Pattern matching (globset crate) | 🔴 CRITICAL | ✅ | P9-016 | Git-ignore style patterns |
| P9-018 | Template selection by rules | 🔴 CRITICAL | ✅ | P9-017, P5-031 | get_template_for_entity() |
| P9-019 | Enrichment Rules API: CRUD endpoints | 🔴 CRITICAL | ✅ | P9-016 | /api/projects/{id}/enrichment-rules |
| P9-020 | EnrichmentRuleEditor component (text-based) | 🟡 HIGH | ✅ | P9-019 | Like .gitignore editor |
| P9-021 | Rule preview matches | 🟡 HIGH | ✅ | P9-020 | Test pattern against files |
| P9-022 | AI rule suggestion | 🟢 MEDIUM | ✅ | P9-020, P5-002 | LLM suggests rules from codebase |

### 9.5 Dynamic Node Types (REQ-24)

| ID | Task | Priority | Status | Dependencies | Notes |
|----|------|----------|--------|--------------|-------|
| P9-023 | MySQL: dynamic_node_types table | 🔴 CRITICAL | ✅ | P1-006 | file_patterns, target_node_type, extraction_prompt |
| P9-024 | DynamicNodeType model & service | 🔴 CRITICAL | ✅ | P9-023 | CRUD + edge_rules JSON |
| P9-025 | FalkorDB: DynamicNode schema | 🔴 CRITICAL | ✅ | P1-012 | node_type, file_path, extracted_data |
| P9-026 | DynamicNodeProcessor: LLM extraction | 🔴 CRITICAL | ✅ | P9-024, P5-002 | Process *.html, *.jsp, etc. |
| P9-027 | Edge creation from extracted data | 🔴 CRITICAL | ✅ | P9-026 | REFERENCES edges to Class nodes |
| P9-028 | Dynamic Node Types API | 🟡 HIGH | ✅ | P9-024 | /api/projects/{id}/dynamic-node-types |
| P9-029 | DynamicNodeTypeEditor component | 🟡 HIGH | ✅ | P9-028 | Pattern, prompt, field builder |
| P9-030 | EdgeRuleBuilder component | 🟡 HIGH | ✅ | P9-029 | Visual edge rule config |

### 9.6 Enrichment Order & Progress (REQ-25)

| ID | Task | Priority | Status | Dependencies | Notes |
|----|------|----------|--------|--------------|-------|
| P9-031 | Leaf-first ordering algorithm | 🔴 CRITICAL | ✅ | P5-006 | Topological sort: methods→classes→modules |
| P9-032 | Modify IndexingWorker: ordered enrichment | 🔴 CRITICAL | ✅ | P9-031, P3-011 | Process in dependency order |
| P9-033 | Dynamic node processing stage | 🟡 HIGH | ✅ | P9-026, P9-032 | After indexed, before embedding |
| P9-034 | Entity-level progress tracking | 🟡 HIGH | ✅ | P9-032, P3-013 | WS events: current_entity |
| P9-035 | Update IndexingProgressPage: entity display | 🟡 HIGH | ✅ | P9-034, P7-017 | Show current entity name |

### 9.7 Integration & UI

| ID | Task | Priority | Status | Dependencies | Notes |
|----|------|----------|--------|--------------|-------|
| P9-036 | PostIndexConfigPage: tabbed UI | 🔴 CRITICAL | ✅ | P9-009, P9-013, P9-020, P9-029 | Features | Agent.md | Rules | Dynamic |
| P9-037 | Update ProjectDetailPage: new workflow steps | 🔴 CRITICAL | ✅ | P9-005, P9-036 | 5-step workflow |
| P9-038 | Project status: add 'configured' state | 🟡 HIGH | ✅ | P3-003, P9-036 | Between 'indexed' and 'enriching' |
| P9-039 | Workflow documentation | 🟢 MEDIUM | ✅ | P9-037 | Update USER_WORKFLOW_AND_API_SPEC.md |

---

## 🐛 ISSUES & BUGS (To Be Added During Development)

| ID | Issue | Priority | Status | Related Task | Notes |
|----|-------|----------|--------|--------------|-------|
| BUG-001 | Docker build fails on Windows (missing .dockerignore) | 🟡 HIGH | ✅ | P1-001 | Fixed: Created `backend/.dockerignore` |
| BUG-002 | Rust nightly "never type fallback" warnings | 🟢 MEDIUM | ✅ | P1-001 | Fixed with `[lints.rust] dependency_on_unit_never_type_fallback = "allow"` in Cargo.toml |
| BUG-003 | Class/Method nodes missing file_path (empty string) | 🔴 CRITICAL | ✅ | P2-009 | Fixed: definition_processor.rs now propagates file_path correctly |
| BUG-004 | Enrichment queries fail to match nodes (tenant_id issue) | 🔴 CRITICAL | ✅ | P9-018 | Fixed: Removed incorrect tenant_id requirement from enrichment queries |

---

## 💡 ENHANCEMENTS (Future/Nice-to-Have)

| ID | Enhancement | Priority | Status | Notes |
|----|-------------|----------|--------|-------|
| E-001 | S3 storage support | 🟢 MEDIUM | ⬜ | Alternative to local |
| E-002 | OAuth2 login (Google, GitHub) | 🟢 MEDIUM | ⬜ | Social login |
| E-003 | Team collaboration | 🟢 MEDIUM | ⬜ | Share projects |
| E-004 | Export/Import projects | 🟢 MEDIUM | ⬜ | Backup/restore |
| E-005 | Custom LLM models | 🟢 MEDIUM | ✅ | Ollama now included in 6 supported providers (P5-036) |
| E-006 | Relationship embeddings | 🟢 MEDIUM | ⬜ | Beyond nodes |
| E-007 | Code diff visualization | 🟢 MEDIUM | ⬜ | Git integration |
| E-008 | API documentation (OpenAPI) | 🟡 HIGH | ⬜ | Swagger UI |
| E-009 | Metrics dashboard | 🟢 MEDIUM | ⬜ | Prometheus/Grafana |
| E-010 | Multi-language UI | 🟢 LOW | ⬜ | i18n support |
| E-011 | User-configurable stdlib lists | 🟢 MEDIUM | ⬜ | P2-010 | Allow users to define custom stdlib modules per project |
| E-012 | Override existing enrichment | 🟡 HIGH | ✅ | P5-029 | Added override_existing flag to re-enrich already-processed entities |
| E-013 | Per-project logging | 🟡 HIGH | ✅ | P9-032 | Added project_logger.rs for detailed per-project log files |
| E-014 | Enhanced Export Analysis Report | 🟡 HIGH | ⬜ | Improve export data: add LOC to all entities, improve batch job detection (check annotations/interfaces), add call chain depth analysis, database operations parsing, better common function/class detection |

---

## 📖 Legend

**Status**:
- ⬜ Not Started
- 🔄 In Progress
- ✅ Completed
- ⏸️ Blocked
- ❌ Cancelled

**Priority**:
- 🔴 CRITICAL - Must have for MVP
- 🟡 HIGH - Important for complete experience
- 🟢 MEDIUM - Nice to have

---

## 🔀 Git Flow

### Branch Naming Convention

```
feature/<task-id>-<short-description>
```

**Examples**:
- `feature/P1-001-setup-rust-backend`
- `feature/P2-009-definition-processor`
- `feature/P7-015-file-uploader`

### Workflow Per Task

```bash
# 1. Start from main
git checkout main && git pull origin main

# 2. Create feature branch
git checkout -b feature/P1-001-setup-rust-backend

# 3. Work & commit
git add .
git commit -m "P1-001: feat: Setup Actix-web project structure"

# 4. Push & merge when done
git push origin feature/P1-001-setup-rust-backend
git checkout main
git merge feature/P1-001-setup-rust-backend
git push origin main

# 5. Update BACKLOG.md status to ✅
```

### Commit Message Format

```
<task-id>: <type>: <description>

Types: feat | fix | refactor | test | docs | chore
```

**Examples**:
```
P1-001: feat: Setup Actix-web project with Cargo workspace
P2-009: feat: Implement DefinitionProcessor for functions
P8-001: test: Add unit tests for parser module
P1-006: fix: Correct foreign key in MySQL schema
P5-012: refactor: Extract LLM client to separate module
```

### When to Commit

- ✅ After completing a logical unit of work
- ✅ Before switching to a different sub-task
- ✅ After passing tests
- ✅ End of work session

### Multi-Task Branch (Optional)

For related tasks that make sense together:
```bash
git checkout -b feature/P1-006-to-P1-009-mysql-schema
```

---

## 📝 Notes

1. **Reference Implementation**: Always check `refer_python_source/` for logic reference
2. **Specs**: Each task maps to specifications in `docs/specifications/`
3. **Dependencies**: Complete tasks in order (check Dependencies column)
4. **Testing**: Write tests immediately after implementation
5. **Commits**: Small, focused commits for each task
6. **Git Flow**: One feature branch per task, merge to main when done

---

**Created**: 2025-12-02
**Maintainer**: Solo Dev + AI Agent
