# Plan: Tích hợp gitlab-code-parser vào code-kb

## Tổng Quan

Tích hợp gitlab-code-parser làm parsing engine cho code-kb, chuyển từ schema 18+ node types sang 8 node types, focus vào 7 ngôn ngữ được hỗ trợ.

## Quyết Định Thiết Kế

| Quyết định | Lựa chọn |
|------------|----------|
| Graph Schema | 8 node types (xem chi tiết bên dưới) |
| Multi-tenancy | FalkorDB graph-per-project (`project_{id}`) - không cần ProjectNode |
| Languages | 7 (Python, Ruby, Java, Kotlin, TypeScript, C#, Rust) - bỏ C, C++, Go, PHP, Swift, Scala |
| Integration | Git submodule |

### Lý do bỏ ProjectNode

FalkorDB hỗ trợ multi-tenancy qua graph isolation:
- Mỗi project có graph riêng: `project_{project_id}`
- Project metadata lưu trong MySQL `projects` table
- Project settings lưu trong MySQL `project_configs` table
- Tất cả nodes trong graph implicitly thuộc về project đó
- Entry point cho traversal: Root DirectoryNode (path = "/")

---

## Architecture Mới

```
┌─────────────────────────────────────────────────────────────────────────┐
│  PHASE 1: PARSING (gitlab-code-parser)                                  │
│  ┌─────────────────────────────────────────────────────────────────┐   │
│  │ GitLabParserAdapter                                              │   │
│  │ ├── parse_python() → UnifiedParseResult                         │   │
│  │ ├── parse_java() → UnifiedParseResult                           │   │
│  │ └── ... (7 languages)                                            │   │
│  └─────────────────────────────────────────────────────────────────┘   │
│  Output: definitions[], imports[], references[] (per file)              │
└─────────────────────────────────────────────────────────────────────────┘
                                    │
                                    ▼
┌─────────────────────────────────────────────────────────────────────────┐
│  PHASE 2: ANALYSIS                                                      │
│  ┌─────────────────────────────────────────────────────────────────┐   │
│  │ DefinitionIndex (thay thế FunctionRegistryTrie)                 │   │
│  │ ├── by_fqn: HashMap<String, IndexedDefinition>                  │   │
│  │ ├── by_simple_name: HashMap<String, HashSet<String>>            │   │
│  │ └── by_file: HashMap<String, HashSet<String>>                   │   │
│  └─────────────────────────────────────────────────────────────────┘   │
│  ┌─────────────────────────────────────────────────────────────────┐   │
│  │ Relationship Building                                            │   │
│  │ ├── Containment (CLASS_TO_METHOD, MODULE_TO_CLASS, ...)         │   │
│  │ ├── Import Resolution (IMPORTED_SYMBOL_TO_DEFINITION)           │   │
│  │ └── Call Resolution (CALLS, AMBIGUOUSLY_CALLS)                  │   │
│  └─────────────────────────────────────────────────────────────────┘   │
└─────────────────────────────────────────────────────────────────────────┘
                                    │
                                    ▼
┌─────────────────────────────────────────────────────────────────────────┐
│  FalkorDB Ingestor (giữ nguyên, update schema)                         │
└─────────────────────────────────────────────────────────────────────────┘
```

---

## Graph Schema V2

### 8 Node Types

```
┌─────────────────────────────────────────────────────────────────┐
│  STRUCTURAL (3)                                                 │
│  ├── DirectoryNode     (path, name)                            │
│  ├── FileNode          (path, name, language, line_count)      │
│  └── ExternalPackage   (name, version, registry, is_resolved)  │
└─────────────────────────────────────────────────────────────────┘

┌─────────────────────────────────────────────────────────────────┐
│  CODE DEFINITION (2)                                            │
│  ├── DefinitionNode    (fqn, name, definition_type, ...)       │
│  │   └── definition_type: Class, Method, Function, Interface,  │
│  │       Enum, Property, Constructor, Lambda, Module, etc.     │
│  │   └── is_dynamic: true for LLM-discovered types             │
│  └── ImportedSymbolNode (import_path, name, alias, resolved)   │
└─────────────────────────────────────────────────────────────────┘

┌─────────────────────────────────────────────────────────────────┐
│  ENRICHMENT & EMBEDDING (3)                                     │
│  ├── Feature           (name, description, embedding_1024)     │
│  ├── SummaryChunk      (content, embedding_3072)               │
│  └── CodeChunk         (content, embedding_1024)               │
└─────────────────────────────────────────────────────────────────┘
```

| Node Type | Properties | Purpose |
|-----------|------------|---------|
| **DirectoryNode** | path, name | Folder structure |
| **FileNode** | path, name, language, line_count | Source files |
| **ExternalPackage** | name, version, registry, is_resolved | npm, pip, maven packages |
| **DefinitionNode** | fqn, name, definition_type, is_dynamic, file_path, start_line, end_line, parent_fqn, modifiers, docstring, return_type, parameters_json, super_types, enrichment fields... | All code definitions (Class, Method, Function, etc.) |
| **ImportedSymbolNode** | import_type, import_path, name, alias, file_path, resolved_fqn, is_resolved | Import statements |
| **Feature** | name, description, embedding (voyage-3.5, 1024-dim) | Business features |
| **SummaryChunk** | content, source_fqn, embedding (text-embedding-3-large, 3072-dim) | Summary embeddings |
| **CodeChunk** | content, file_path, start_line, end_line, embedding (voyage-code-3, 1024-dim) | Code embeddings |

### Node Type Comparison: Old vs New

| Old (18 types) | New (8 types) | Notes |
|----------------|---------------|-------|
| Project | ❌ Removed | FalkorDB multi-tenancy |
| Package | DirectoryNode | With `is_package: true` |
| Folder | DirectoryNode | Standard folder |
| File | FileNode | Same |
| Module | DefinitionNode | `definition_type: "Module"` |
| Class | DefinitionNode | `definition_type: "Class"` |
| Interface | DefinitionNode | `definition_type: "Interface"` |
| Enum | DefinitionNode | `definition_type: "Enum"` |
| Function | DefinitionNode | `definition_type: "Function"` |
| Method | DefinitionNode | `definition_type: "Method"` |
| Constructor | DefinitionNode | `definition_type: "Constructor"` |
| Property | DefinitionNode | `definition_type: "Property"` |
| Lambda | DefinitionNode | `definition_type: "Lambda"` |
| TypeAlias | DefinitionNode | `definition_type: "TypeAlias"` |
| Trait | DefinitionNode | `definition_type: "Trait"` |
| ExternalPackage | ExternalPackage | Same |
| DynamicNode | DefinitionNode | `is_dynamic: true` |
| Feature | Feature | Same (separate for embedding) |
| SummaryChunk | SummaryChunk | Same (different embedding model) |
| CodeChunk | CodeChunk | Same (different embedding model) |

### Relationship Types (40+)

```
Structural:
- DIR_CONTAINS_DIR, DIR_CONTAINS_FILE
- FILE_DEFINES, FILE_IMPORTS

Containment:
- MODULE_TO_CLASS, MODULE_TO_FUNCTION
- CLASS_TO_METHOD, CLASS_TO_CLASS, CLASS_TO_FIELD
- FUNCTION_TO_FUNCTION, FUNCTION_TO_LAMBDA
- METHOD_TO_LAMBDA

Calls:
- CALLS (resolved)
- AMBIGUOUSLY_CALLS (multiple candidates)

Import:
- IMPORTED_SYMBOL_TO_DEFINITION

Inheritance:
- INHERITS, IMPLEMENTS
```

---

## Detailed Task Files

Chi tiết implementation cho từng week được tách ra các file riêng:

| Week | File | Nội dung |
|------|------|----------|
| Week 1 | [week1-setup-foundation.md](week1-setup-foundation.md) | Git submodule setup, Cargo.toml, module structure, NodeTypeV2, RelationshipTypeV2 |
| Week 2 | [week2-parser-adapter.md](week2-parser-adapter.md) | UnifiedParseResult, FQN converter, type mapping, GitLabParserAdapter, DefinitionIndex |
| Week 3-4 | [week3-4-languages-and-analysis.md](week3-4-languages-and-analysis.md) | Java/Kotlin/TypeScript/Ruby/C#/Rust adapters, Phase1Parsing, ContainmentAnalyzer, ImportResolver, CallResolver |
| Week 5 | [week5-integration-testing.md](week5-integration-testing.md) | FalkorDB Ingestor update, DB migration, Enrichment/Embedding service updates, API layer, integration tests, benchmarks |
| Week 6 | [week6-migration-cleanup.md](week6-migration-cleanup.md) | Feature flag, frontend updates, data migration, cleanup old code, documentation |

---

## Conflict Analysis

Phân tích chi tiết các conflicts với tính năng hiện có: [conflict-resolution.md](conflict-resolution.md)

### Summary of Key Conflicts & Resolutions

| Conflict | Impact | Resolution |
|----------|--------|------------|
| **NodeType enum (18 → 8)** | High | Sử dụng `definition_type` field trong DefinitionNode để lưu "Class", "Method", etc. |
| **Enrichment queries by label** | Medium | Thay `MATCH (n:Class)` → `MATCH (n:DefinitionNode {definition_type: 'Class'})` |
| **Embedding filter by type** | Low | Filter by `definition_type` field thay vì node label |
| **Dynamic node types** | Medium | Thêm values mới vào `definition_type`, không tạo node labels mới |
| **Call graph callable detection** | Low | Sử dụng `DefinitionType.is_callable()` method |
| **Frontend hardcoded types** | Medium | Fetch definition types từ API, dynamic legend/filters |
| **100+ test files** | High | Search-replace pattern để update queries |

### Key Insight

**`definition_type` field là chìa khóa để backward compatible:**
- Giữ nguyên logic hiện có (enrichment, embedding, classification)
- Chỉ thay đổi cách query
- Dynamic types vẫn hoạt động
- Migration có thể thực hiện gradually

---

## Timeline Overview

```
Week 1: Setup & Foundation
├── Task 1.1-1.2: Git submodule, Cargo.toml
├── Task 1.3-1.4: Module structure
└── Task 1.5: Schema V2 types

Week 2: Parser Adapter
├── Task 2.1: UnifiedParseResult
├── Task 2.2-2.3: FQN converter, type mapping
├── Task 2.4: GitLabParserAdapter
├── Task 2.5: DefinitionIndex
└── Task 2.6: Python tests

Week 3-4: Languages & Analysis
├── Task 3.1-3.2: Java, Kotlin adapters
├── Task 3.3-3.4: TypeScript, Ruby adapters
├── Task 3.5-3.6: C#, Rust adapters
├── Task 4.1: Phase1Parsing
├── Task 4.2: ContainmentAnalyzer
├── Task 4.3: ImportResolver
├── Task 4.4: CallResolver
└── Task 4.5: IndexingPipelineV2

Week 5: Integration & Testing
├── Task 5.1: FalkorDB Ingestor V2
├── Task 5.2: Database migration script
├── Task 5.3: Enrichment service update
├── Task 5.4: Embedding service update
├── Task 5.5: API layer update
├── Task 5.6: Integration tests
└── Task 5.7: Performance benchmarks

Week 6: Migration & Cleanup
├── Task 6.1: Feature flag
├── Task 6.2: Frontend updates
├── Task 6.3: Enrichment template queries
├── Task 6.4: Data migration script
├── Task 6.5: Cleanup old code (docs only)
├── Task 6.6: Documentation update
└── Task 6.7: Final verification
```

---

## Success Criteria

- [ ] Parse 10K files < 60s (REQ-1)
- [ ] 7 languages fully supported
- [ ] All relationship types working
- [ ] Enrichment fields preserved
- [ ] Tests passing
- [ ] No regression in existing features

---

## Risk Mitigation

| Risk | Mitigation |
|------|------------|
| gitlab-parser breaking changes | Pin to specific commit |
| Performance regression | Benchmark before/after |
| Enrichment data loss | Preserve all fields in new schema |
| Schema migration failures | Backup + rollback plan |
