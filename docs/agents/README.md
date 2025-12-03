# 🎯 Phase 2: Parser & Indexing Engine - Multi-Agent Guide

## 📋 Overview

**Phase**: Phase 2 - Parser & Indexing Engine  
**Total Tasks**: 22 tasks (P2-001 → P2-022)  
**Estimated Duration**: 10-14 days  
**Team Size**: 4 agents working in parallel where possible

---

## 🤖 Agent Assignments

| Agent | Focus Area | Tasks | Dependencies | Duration |
|-------|-----------|-------|--------------|----------|
| **Agent 1** | Tree-sitter Integration | P2-001 → P2-007 (7) | None | 2-3 days |
| **Agent 2** | Processor System | P2-008 → P2-013 (6) | Agent 1 | 3-4 days |
| **Agent 3** | Graph Indexing | P2-014 → P2-019 (6) | Agent 1, 2 | 3-4 days |
| **Agent 4** | Real-time Updates | P2-020 → P2-022 (3) | Agent 1, 2, 3 | 2 days |

---

## 📊 Dependency Graph

```
Agent 1: Tree-sitter Integration
    │
    ├──► Agent 2: Processor System
    │        │
    │        └──► Agent 3: Graph Indexing
    │                  │
    │                  └──► Agent 4: Real-time Updates
    │
    └──► Agent 3: Graph Indexing (partial parallel)
```

---

## 🚀 Execution Strategy

### Phase 2.1: Foundation (Days 1-3)
**Agent 1 works alone**

Tasks:
- P2-001: Tree-sitter Rust Bindings Setup
- P2-002: Language Grammar - Python
- P2-003: Language Grammar - JavaScript/TypeScript
- P2-004: Language Grammar - Java
- P2-005: Language Grammar - C++
- P2-006: Language Grammar - Go, Rust, C
- P2-007: Language Configuration System

**Deliverables**:
- `backend/src/parsers/` module complete
- All language grammars configured
- Parser pool working

---

### Phase 2.2: Processing Layer (Days 3-7)
**Agent 2 starts after P2-007 complete**
**Agent 3 can start P2-014, P2-016 in parallel**

Agent 2 Tasks:
- P2-008: ProcessorFactory Pattern
- P2-009: DefinitionProcessor (Pass 1)
- P2-010: CallProcessor (Pass 2)
- P2-011: ImportProcessor
- P2-012: StructureProcessor
- P2-013: TypeInferenceEngine

Agent 3 Parallel Tasks:
- P2-014: FunctionRegistryTrie (no processor dependency)
- P2-016: AST Cache Implementation (no processor dependency)

**Deliverables**:
- `backend/src/parsers/processors/` complete
- 3-pass pipeline working
- Registry and cache ready

---

### Phase 2.3: Graph Layer (Days 5-9)
**Agent 3 continues after Agent 2 completes P2-009**

Agent 3 Tasks (require processor outputs):
- P2-015: Parallel File Parsing
- P2-017: GraphIngestor - Node Creation
- P2-018: GraphIngestor - Edge Creation
- P2-019: Query Layer

**Deliverables**:
- `backend/src/indexing/` complete
- FalkorDB integration working
- Query service ready

---

### Phase 2.4: Real-time Layer (Days 8-10)
**Agent 4 starts after Agent 3 completes**

Agent 4 Tasks:
- P2-020: AffectedScopeAnalyzer
- P2-021: CALLS Edge Incremental Update
- P2-022: File Watcher Integration

**Deliverables**:
- `backend/src/indexing/realtime/` complete
- File watching working
- Incremental updates working

---

## 📁 Agent Instruction Files

| Agent | Instruction File |
|-------|------------------|
| Agent 1 | [AGENT_1_TREESITTER.md](./AGENT_1_TREESITTER.md) |
| Agent 2 | [AGENT_2_PROCESSORS.md](./AGENT_2_PROCESSORS.md) |
| Agent 3 | [AGENT_3_INDEXING.md](./AGENT_3_INDEXING.md) |
| Agent 4 | [AGENT_4_REALTIME.md](./AGENT_4_REALTIME.md) |

---

## 📚 Reference Documents

### Architecture & Design
- `docs/specifications/STATIC_ANALYSIS_SPECIFICATION.md` - Core architecture
- `docs/specifications/AST_PARSING_AND_EMBEDDING_SPEC.md` - Parsing design
- `docs/specifications/DATABASE_SCHEMA_SPEC.md` - Graph schema

### Implementation Details
- `docs/specifications/ASYNC_SYNC_INTEGRATION.md` - Async patterns
- `docs/specifications/AST_CACHE_DESIGN.md` - Cache design
- `docs/specifications/ERROR_HANDLING_SPEC.md` - Error types
- `docs/specifications/SPECIAL_METHOD_CALLS_ANALYSIS.md` - Call patterns
- `docs/specifications/EDGE_PROCESSING_ANALYSIS.md` - Edge updates

### Python Reference
- `refer_python_source/codebase_rag/` - Reference implementation

---

## 🔧 Shared Dependencies (Cargo.toml)

```toml
[dependencies]
# Tree-sitter
tree-sitter = "0.24"
tree-sitter-python = "0.23"
tree-sitter-javascript = "0.23"
tree-sitter-typescript = "0.23"
tree-sitter-java = "0.23"
tree-sitter-cpp = "0.23"
tree-sitter-c = "0.23"
tree-sitter-go = "0.23"
tree-sitter-rust = "0.23"

# Concurrency
dashmap = "6.0"
parking_lot = "0.12"
rayon = "1.10"

# File watching
notify = "6.0"

# Async
tokio = { version = "1", features = ["full"] }

# Database (FalkorDB via Redis protocol)
redis = { version = "0.24", features = ["tokio-comp"] }

# Error handling
thiserror = "1.0"
anyhow = "1.0"

# Utilities
tracing = "0.1"
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
```

---

## ✅ Acceptance Criteria

### Per-Agent Criteria
Each agent must complete:
- [ ] All assigned tasks implemented
- [ ] Unit tests (≥80% coverage)
- [ ] Integration tests passing
- [ ] No compiler warnings (`cargo clippy`)
- [ ] Documentation for public APIs

### Phase 2 Complete Criteria
- [ ] Parse 8 languages correctly
- [ ] 95% definition extraction accuracy
- [ ] 90% call resolution accuracy
- [ ] Index 10K file project in <5 minutes
- [ ] Real-time update latency <500ms
- [ ] Memory usage within limits

---

## 🧪 Testing Strategy

### Unit Tests
Each module has its own test file:
```
backend/tests/unit/
├── parsers/
│   ├── parser_pool_test.rs
│   └── language_config_test.rs
├── processors/
│   ├── definition_processor_test.rs
│   ├── call_processor_test.rs
│   └── ...
├── indexing/
│   ├── function_registry_test.rs
│   ├── ast_cache_test.rs
│   └── ...
└── realtime/
    ├── affected_scope_test.rs
    └── ...
```

### Integration Tests
```
backend/tests/integration/
├── multi_language_parsing_test.rs
├── pipeline_test.rs
├── full_indexing_test.rs
└── realtime_update_test.rs
```

### Test Fixtures
```
backend/tests/fixtures/
├── python/
├── javascript/
├── typescript/
├── java/
├── cpp/
├── go/
├── rust/
└── c/
```

---

## 🛠️ Development Commands

```bash
# Build
cargo build

# Test specific module
cargo test parsers::

# Test with output
cargo test -- --nocapture

# Lint
cargo clippy

# Format
cargo fmt

# Run
cargo run

# Watch for changes
cargo watch -x test
```

---

## 📞 Communication Protocol

### Handoff Format
When an agent completes, document:
1. Files created/modified
2. Public API summary
3. Known limitations
4. Test coverage report

### Blocking Issues
If blocked, document:
1. What's blocking
2. Which agent's output needed
3. Suggested workaround

---

## 🎯 Success Metrics

| Metric | Target | How to Measure |
|--------|--------|----------------|
| Parse Accuracy | 95% | Unit tests on fixtures |
| Call Resolution | 90% | Integration tests |
| Index Speed | 10K files in 5 min | Benchmark test |
| Update Latency | <500ms | Performance test |
| Memory Usage | <1GB for 100K nodes | Memory profiling |
| Code Coverage | ≥80% | `cargo tarpaulin` |

---

## 📅 Timeline

```
Day 1-2:   Agent 1 starts (Tree-sitter setup)
Day 2-3:   Agent 1 completes language grammars
Day 3:     Agent 2 starts, Agent 3 starts (registry/cache)
Day 4-5:   Agent 2 implements processors
Day 5-7:   Agent 2 completes, Agent 3 implements graph
Day 8-9:   Agent 3 completes, Agent 4 starts
Day 10:    Agent 4 completes, integration testing
Day 11-12: Bug fixes, optimization
Day 13-14: Final testing, documentation
```

---

## ⚠️ Risk Mitigation

| Risk | Mitigation |
|------|------------|
| Tree-sitter version conflicts | Pin exact versions |
| FalkorDB connection issues | Connection pooling, retry logic |
| Memory leaks in cache | Strict memory limits, monitoring |
| Race conditions in watcher | Per-file locks, debouncing |
| Test flakiness | Deterministic tests, proper cleanup |

---

## 🔗 Quick Links

- [BACKLOG.md](../../BACKLOG.md) - Full task list
- [CHANGES.md](../../CHANGES.md) - Changelog
- [CLAUDE.md](../../CLAUDE.md) - AI assistant guide
- [README.md](../../README.md) - Project overview
