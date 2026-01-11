# Schema Impact Report: NodeType Migration (18 → 8 Node Types)

## Summary
- **Total Rust files analyzed**: 152 files
- **Files with NodeType references**: 28 files
- **Files with Cypher queries**: 22+ files
- **Total NodeType enum usages**: 76+ direct references
- **NodeType helper methods used**: 34 times
- **Risk level**: HIGH
- **Estimated update scope**: 200-300 individual code changes

---

## Current Schema (18 Node Types)

### Active Node Types in Code:
| # | Type | References | Target |
|---|------|------------|--------|
| 1 | Project | 6 | ❌ Remove (multi-tenancy) |
| 2 | Package | 12 | DirectoryNode |
| 3 | Folder | 6 | DirectoryNode |
| 4 | File | 8 | FileNode |
| 5 | Module | 24 | DefinitionNode |
| 6 | Class | 7 | DefinitionNode |
| 7 | Interface | 3 | DefinitionNode |
| 8 | Enum | 3 | DefinitionNode |
| 9 | Type | 3 | DefinitionNode |
| 10 | Function | 18 | DefinitionNode |
| 11 | Method | 11 | DefinitionNode |
| 12 | Constructor | 4 | DefinitionNode |
| 13 | ModuleInterface | 2 | ❌ Remove (unused) |
| 14 | ModuleImplementation | 2 | ❌ Remove (unused) |
| 15 | ExternalPackage | 8 | ExternalPackage (keep) |
| 16 | Feature | 25+ | Feature (keep) |
| 17 | DynamicNode | 15+ | DefinitionNode (is_dynamic) |
| 18 | SummaryChunk | 8+ | SummaryChunk (keep) |
| 19 | CodeChunk | 8+ | CodeChunk (keep) |

---

## NodeType Usage by File (Top 15)

| File | Line Count | Key NodeTypes Used | Reference Count |
|------|------------|--------------------|-----------------|
| `db/graph_schema.rs` | 1,753 | All 18 types | 45+ |
| `db/graph_operations.rs` | 491 | All types | 35+ |
| `indexing/ingestor.rs` | 895 | All types (string-based) | 25+ |
| `ai/enrichment_service.rs` | 1000+ | Function, Method, Class, Module, DynamicNode | 12+ |
| `services/feature_service.rs` | 500+ | Project, Feature, Class, Module, Function | 15+ |
| `services/custom_enrichment_service.rs` | 1000+ | Module, File, Class, Function, Method | 10+ |
| `ai/prompt_generator.rs` | 400+ | Package, Module, File, Function | 8+ |
| `services/node_discovery_service.rs` | 600+ | All code entity types | 12+ |
| `services/selective_enrichment_service.rs` | 500+ | All types (via labels) | 8+ |
| `ai/summary_chunk_service.rs` | 500+ | Module, SummaryChunk, Function, Method, Class | 10+ |
| `services/feature_embedding_service.rs` | 300+ | Feature, Function, Class | 6+ |
| `api/enrichment_rules.rs` | 400+ | All types (via labels) | 8+ |
| `models/classification_template.rs` | 200+ | ClassificationNodeType enum | 8+ |
| `services/tenant_graph_service.rs` | 400+ | File, Module, Package, Folder, Feature | 10+ |
| `indexing/graph_updater.rs` | 600+ | Project, Feature, all code entities | 12+ |

---

## Cypher Queries Found (22+ locations)

### 1. Label-based Type Extraction (MUST UPDATE)
| File | Pattern | Status |
|------|---------|--------|
| `enrichment_rules.rs` | `labels(n)[0] as node_type` | **MUST UPDATE** |
| `feature_service.rs` | `labels(e)[0] as entity_type` | **MUST UPDATE** |
| `node_discovery_service.rs` | `labels(n)[0] as type` | **MUST UPDATE** (5 queries) |
| `selective_enrichment_service.rs` | `labels(n)[0] as entity_type` | **MUST UPDATE** |
| `summary_embedding_service.rs` | `labels(n)[0] as node_type` | **MUST UPDATE** |
| `enrichment_plan_service.rs` | `labels(e)[0] as type` | **MUST UPDATE** |

### 2. CREATE/MERGE Queries
| File | Pattern | Status |
|------|---------|--------|
| `graph_operations.rs:328` | `CREATE (n:{} {})` | **RUNTIME UPDATE** |
| `ingestor.rs:726` | `MERGE (n:{} {})` | **RUNTIME UPDATE** |
| `dynamic_node_processor.rs:628` | `MERGE (n:DynamicNode:{})` | **REVIEW** |

---

## Embedding Configuration Impact

| Node Type | Current Dimension | Model |
|-----------|-------------------|-------|
| Function, Method, Class | 768 | UniXcoder/CodeBERT |
| CodeChunk | 1024 | voyage-code-3 |
| SummaryChunk | 1024 | voyage-3.5 |
| Feature | 3072 | text-embedding-3-large |

---

## Files to Update (Priority Order)

| Priority | File | Changes | LOC |
|----------|------|---------|-----|
| **Critical** | `db/graph_schema.rs` | Remove 3 enum variants | 1,753 |
| **Critical** | `db/graph_operations.rs` | Remove Project from list | 491 |
| **Critical** | `indexing/graph_updater.rs` | Remove Project node creation | 600+ |
| **Critical** | `services/feature_service.rs` | Remove Project node creation | 500+ |
| **High** | `indexing/ingestor.rs` | Update string mapping | 895 |
| **High** | `api/enrichment_rules.rs` | Update label filtering | 400+ |
| **High** | `services/node_discovery_service.rs` | Update label filtering | 600+ |
| **High** | `services/selective_enrichment_service.rs` | Update label filtering | 500+ |
| **Medium** | `ai/prompt_generator.rs` | Type validation | 400+ |
| **Medium** | `ai/summary_chunk_service.rs` | Type validation | 500+ |
| **Low** | `services/feature_embedding_service.rs` | Type filtering | 300+ |

---

## Risks & Mitigation

### High Risk
1. **Type coercion failures** in label-based queries
   - Mitigation: Add validation for supported node types

2. **Missing index creation** for new schema
   - Mitigation: Update graph_operations.rs carefully

3. **Feature assignment breakage** (Project node removal)
   - Mitigation: Update feature_service.rs

### Medium Risk
4. **String-based node type mapping**
   - Mitigation: Create mapping validation function

5. **DynamicNode type handling**
   - Mitigation: Ensure is_dynamic field works correctly

---

## Migration Checklist

- [ ] Update graph_schema.rs enum (remove 3 types)
- [ ] Update graph_operations.rs indexes
- [ ] Update ingestor.rs string mapping
- [ ] Update graph_updater.rs (Project node removal)
- [ ] Update feature_service.rs (Project node removal)
- [ ] Update enrichment_rules.rs (label filtering)
- [ ] Update node_discovery_service.rs (5 queries)
- [ ] Update selective_enrichment_service.rs
- [ ] Update summary_embedding_service.rs
- [ ] Update enrichment_plan_service.rs
- [ ] Add/update unit tests
- [ ] Add/update integration tests
- [ ] Run full test suite

---

## Estimated Effort

- **Development**: 15-25 hours
- **Testing**: 8-12 hours
- **Total**: 3-5 days
