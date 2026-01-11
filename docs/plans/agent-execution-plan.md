# Agent Execution Plan

## Dependency Graph

```
                    ┌─────────────────────────────────────────────────────────┐
                    │           PHASE 1: INVESTIGATION (Song Song)            │
                    └─────────────────────────────────────────────────────────┘
                                              │
        ┌─────────────┬─────────────┬─────────┼─────────┬─────────────┬─────────────┐
        ▼             ▼             ▼         ▼         ▼             ▼             ▼
   ┌─────────┐   ┌─────────┐   ┌─────────┐ ┌─────────┐ ┌─────────┐ ┌─────────┐ ┌─────────┐
   │ INV-01  │   │ INV-02  │   │ INV-03  │ │ INV-04  │ │ INV-05  │ │ INV-06  │ │ INV-07  │
   │ Schema  │   │ Parser  │   │Enrichmt │ │Frontend │ │  Tests  │ │Database │ │   API   │
   └────┬────┘   └────┬────┘   └────┬────┘ └────┬────┘ └────┬────┘ └────┬────┘ └────┬────┘
        │             │             │           │           │           │           │
        └─────────────┴─────────────┴───────────┴───────────┴───────────┴───────────┘
                                              │
                                              ▼
                    ┌─────────────────────────────────────────────────────────┐
                    │      PHASE 2: IMPLEMENTATION (Có Dependency)            │
                    └─────────────────────────────────────────────────────────┘
                                              │
                         ┌────────────────────┴────────────────────┐
                         ▼                                         ▼
                    ┌─────────┐                               ┌─────────┐
                    │ IMP-01  │                               │ IMP-02  │
                    │Schema V2│                               │ Parser  │
                    │(depends:│                               │ Adapter │
                    │ INV-01) │                               │(depends:│
                    └────┬────┘                               │INV-01,02│
                         │                                    └────┬────┘
                         │         ┌───────────────────────────────┘
                         ▼         ▼
                    ┌──────────────────┐
                    │      IMP-03      │
                    │  Query Migration │
                    │ (depends: IMP-01,│
                    │  INV-03)         │
                    └────────┬─────────┘
                             │
        ┌────────────────────┼────────────────────┐
        ▼                    ▼                    ▼
   ┌─────────┐          ┌─────────┐          ┌─────────┐
   │ IMP-04  │          │ IMP-05  │          │ IMP-06  │
   │Ingestor │          │   API   │          │Frontend │
   │(depends:│          │(depends:│          │(depends:│
   │IMP-01,03│          │IMP-01,03│          │IMP-05,  │
   └────┬────┘          └────┬────┘          │ INV-04) │
        │                    │               └────┬────┘
        └────────────────────┴────────────────────┘
                             │
                             ▼
                    ┌─────────────────┐
                    │     IMP-07      │
                    │ Test Migration  │
                    │ (depends: ALL)  │
                    └─────────────────┘
```

## Parallel Execution Matrix

| Batch | Agents | Có thể chạy song song | Blocking |
|-------|--------|----------------------|----------|
| **Batch 1** | INV-01, INV-02, INV-03, INV-04, INV-05, INV-06, INV-07 | ✅ Tất cả 7 agents | Chờ tất cả hoàn thành |
| **Batch 2** | IMP-01, IMP-02 | ✅ 2 agents | Chờ cả 2 |
| **Batch 3** | IMP-03 | ❌ Chạy đơn | Chờ hoàn thành |
| **Batch 4** | IMP-04, IMP-05 | ✅ 2 agents | Chờ cả 2 |
| **Batch 5** | IMP-06 | ❌ Chạy đơn | Chờ hoàn thành |
| **Batch 6** | IMP-07 | ❌ Chạy đơn | Final |

---

## Sub-Agent Definitions

### BATCH 1: Investigation Phase (7 agents song song)

---

#### INV-01: Schema Impact Investigation

```yaml
id: INV-01
name: Schema Impact Investigation
type: Explore
parallel_with: [INV-02, INV-03, INV-04, INV-05, INV-06, INV-07]
depends_on: []
output: docs/plans/investigation/schema-impact-report.md
estimated_time: 10-15 minutes
```

**Prompt:**
```
Investigate all NodeType references in the codebase for schema migration from 18 to 8 node types.

TASKS:
1. Search backend/src/ for all `NodeType::` usages - count by file
2. Search for Cypher queries with node labels: MATCH (n:Class), CREATE (n:Method), etc.
3. Search for `project_id` field usage in node creation
4. Search for embedding dimension references
5. List all files that import NodeType enum

OUTPUT FORMAT - Create docs/plans/investigation/schema-impact-report.md:
```markdown
# Schema Impact Report

## Summary
- Total files with NodeType references: X
- Total Cypher queries to update: X
- Risk level: HIGH/MEDIUM/LOW

## NodeType Usage by File
| File | Count | Specific Types Used |
|------|-------|---------------------|

## Cypher Queries Found
| File | Line | Query Pattern | Needs Update |
|------|------|---------------|--------------|

## Recommendations
1. ...
```
```

---

#### INV-02: Parser Adapter Investigation

```yaml
id: INV-02
name: Parser Adapter Investigation
type: Explore
parallel_with: [INV-01, INV-03, INV-04, INV-05, INV-06, INV-07]
depends_on: []
output: docs/plans/investigation/parser-adapter-report.md
estimated_time: 15-20 minutes
```

**Prompt:**
```
Investigate gitlab-code-parser APIs and current parser implementation for adapter design.

TASKS:
1. Read gitlab-code-parser-main/crates/parser-core/src/lib.rs - list all public APIs
2. For each language (Python, Java, Kotlin, TypeScript, Ruby, C#, Rust):
   - Find the definition types returned
   - Find the FQN format used
3. List all files in backend/src/parsers/ that will be replaced
4. Find all imports of backend/src/parsers/ modules in other files
5. Compare tree-sitter versions between projects

OUTPUT FORMAT - Create docs/plans/investigation/parser-adapter-report.md:
```markdown
# Parser Adapter Investigation Report

## gitlab-code-parser Public APIs
| Language | Parse Function | Definition Types | FQN Format |
|----------|---------------|------------------|------------|

## Current Parsers to Replace
| File | Purpose | Replacement Strategy |
|------|---------|---------------------|

## Dependencies on Current Parsers
| File | Imports From | Impact |
|------|--------------|--------|

## Type Mapping
| gitlab type | DefinitionType | Notes |
|-------------|----------------|-------|
```
```

---

#### INV-03: Enrichment System Investigation

```yaml
id: INV-03
name: Enrichment System Investigation
type: Explore
parallel_with: [INV-01, INV-02, INV-04, INV-05, INV-06, INV-07]
depends_on: []
output: docs/plans/investigation/enrichment-system-report.md
estimated_time: 10-15 minutes
```

**Prompt:**
```
Investigate all enrichment-related queries that need migration to definition_type pattern.

TASKS:
1. Search backend/src/ai/ for all Cypher queries (MATCH, CREATE, MERGE patterns)
2. Search backend/src/services/ for enrichment-related queries
3. Read backend/src/models/enrichment_template.rs - find query generation logic
4. Read backend/src/models/classification_template.rs - find entity_type usage
5. Find all places that filter by node type for embedding

OUTPUT FORMAT - Create docs/plans/investigation/enrichment-system-report.md:
```markdown
# Enrichment System Investigation Report

## Queries Needing Migration
| File | Line | Current Query | New Query |
|------|------|---------------|-----------|

## Template Query Generation
- Current pattern: ...
- New pattern: ...

## Classification System
| Template | Entity Types | Changes Needed |
|----------|--------------|----------------|
```
```

---

#### INV-04: Frontend Investigation

```yaml
id: INV-04
name: Frontend Investigation
type: Explore
parallel_with: [INV-01, INV-02, INV-03, INV-05, INV-06, INV-07]
depends_on: []
output: docs/plans/investigation/frontend-report.md
estimated_time: 10-15 minutes
```

**Prompt:**
```
Investigate frontend code for node type references and visualization logic.

TASKS:
1. Read frontend/src/types/graph.ts - find NodeType definitions
2. Read frontend/src/types/node-classification.ts - find entity types
3. Search frontend/src/components/graph/ for node type colors/styling
4. Search for hardcoded node type arrays/lists
5. Find all API response handlers that parse node types

OUTPUT FORMAT - Create docs/plans/investigation/frontend-report.md:
```markdown
# Frontend Investigation Report

## Type Definitions
| File | Type Name | Values | Needs Change |
|------|-----------|--------|--------------|

## Visualization Components
| Component | Node Type Logic | Changes Needed |
|-----------|-----------------|----------------|

## Hardcoded Values
| File | Line | Current Values | Migration |
|------|------|----------------|-----------|
```
```

---

#### INV-05: Test Files Investigation

```yaml
id: INV-05
name: Test Files Investigation
type: Explore
parallel_with: [INV-01, INV-02, INV-03, INV-04, INV-06, INV-07]
depends_on: []
output: docs/plans/investigation/test-files-report.md
estimated_time: 10-15 minutes
```

**Prompt:**
```
Investigate all test files for node type assertions and fixtures.

TASKS:
1. Count test files in backend/tests/unit/ and backend/tests/integration/
2. Search for NodeType:: assertions in tests
3. Search for Cypher queries in test files
4. Find test fixtures with node type data
5. Categorize changes: simple enum change vs query change vs fixture change

OUTPUT FORMAT - Create docs/plans/investigation/test-files-report.md:
```markdown
# Test Files Investigation Report

## Test File Count
- Unit tests: X files
- Integration tests: X files
- Frontend tests: X files

## Changes by Category
| Category | Files | Pattern | Automated? |
|----------|-------|---------|------------|
| Enum change | X | NodeType::Class → DefinitionType::Class | Yes |
| Query change | X | MATCH (n:Class) → MATCH (n:DefinitionNode...) | Regex |
| Fixture change | X | Manual update | No |

## Search-Replace Patterns
| Find | Replace | Count |
|------|---------|-------|
```
```

---

#### INV-06: Database Migration Investigation

```yaml
id: INV-06
name: Database Migration Investigation
type: Explore
parallel_with: [INV-01, INV-02, INV-03, INV-04, INV-05, INV-07]
depends_on: []
output: docs/plans/investigation/database-migration-report.md
estimated_time: 10-15 minutes
```

**Prompt:**
```
Investigate FalkorDB schema and migration requirements.

TASKS:
1. Read backend/src/db/graph_schema.rs - document current schema
2. Read backend/src/db/graph_operations.rs - find node creation/query patterns
3. Read backend/src/indexing/ingestor.rs - find batch write logic
4. Search for CREATE INDEX and vector index definitions
5. Find graph naming conventions (project isolation)

OUTPUT FORMAT - Create docs/plans/investigation/database-migration-report.md:
```markdown
# Database Migration Investigation Report

## Current Schema
| Node Label | Properties | Count in Codebase |
|------------|------------|-------------------|

## Index Definitions
| Index | On Label | Properties |
|-------|----------|------------|

## Migration Scripts Needed
1. Rename node labels
2. Add definition_type property
3. Recreate indexes
4. ...

## Rollback Strategy
...
```
```

---

#### INV-07: API Layer Investigation

```yaml
id: INV-07
name: API Layer Investigation
type: Explore
parallel_with: [INV-01, INV-02, INV-03, INV-04, INV-05, INV-06]
depends_on: []
output: docs/plans/investigation/api-layer-report.md
estimated_time: 10-15 minutes
```

**Prompt:**
```
Investigate REST API endpoints and response schemas.

TASKS:
1. List all files in backend/src/api/
2. Find response structs with node_type or type fields
3. Find query parameters that filter by node type
4. Search for OpenAPI/documentation annotations
5. Identify breaking vs non-breaking changes

OUTPUT FORMAT - Create docs/plans/investigation/api-layer-report.md:
```markdown
# API Layer Investigation Report

## Endpoints Affected
| Endpoint | Method | Changes Needed | Breaking? |
|----------|--------|----------------|-----------|

## Response Schema Changes
| Struct | Field | Current | New |
|--------|-------|---------|-----|

## Query Parameter Changes
| Endpoint | Param | Current | New |
|----------|-------|---------|-----|
```
```

---

### BATCH 2: Core Implementation (2 agents song song)

---

#### IMP-01: Schema V2 Implementation

```yaml
id: IMP-01
name: Schema V2 Implementation
type: general-purpose
parallel_with: [IMP-02]
depends_on: [INV-01]
output: backend/src/graph_schema_v2/
estimated_time: 30-45 minutes
```

**Prompt:**
```
Implement the new Graph Schema V2 based on investigation report.

PREREQUISITES:
- Read docs/plans/investigation/schema-impact-report.md
- Read docs/plans/week1-setup-foundation.md

IMPLEMENTATION TASKS:
1. Create backend/src/graph_schema_v2/mod.rs
2. Create backend/src/graph_schema_v2/node_types.rs with:
   - NodeTypeV2 enum (8 types)
   - DefinitionType enum
   - All property structs (DirectoryNodeProps, FileNodeProps, etc.)
3. Create backend/src/graph_schema_v2/relationship_types.rs with:
   - RelationshipTypeV2 enum (40+ types)
4. Update backend/src/lib.rs to include new module
5. Write unit tests in backend/tests/unit/graph_schema_v2/

DO NOT modify existing code yet - only create new module.
Run `cargo check` to verify compilation.
```

---

#### IMP-02: Parser Adapter Implementation

```yaml
id: IMP-02
name: Parser Adapter Implementation
type: general-purpose
parallel_with: [IMP-01]
depends_on: [INV-01, INV-02]
output: backend/src/parser_adapter/
estimated_time: 45-60 minutes
```

**Prompt:**
```
Implement GitLab Parser Adapter based on investigation reports.

PREREQUISITES:
- Read docs/plans/investigation/parser-adapter-report.md
- Read docs/plans/week2-parser-adapter.md
- Ensure gitlab-code-parser submodule exists

IMPLEMENTATION TASKS:
1. Create backend/src/parser_adapter/mod.rs
2. Create backend/src/parser_adapter/unified_result.rs - UnifiedParseResult struct
3. Create backend/src/parser_adapter/type_mapping.rs - gitlab type → DefinitionType
4. Create backend/src/parser_adapter/fqn_converter.rs - FQN format conversion
5. Create backend/src/parser_adapter/gitlab_parser.rs - GitLabParserAdapter
6. Update backend/src/lib.rs to include new module
7. Write unit tests for Python parsing first

DO NOT replace existing parsers yet - only create new module.
Run `cargo check` to verify compilation.
```

---

### BATCH 3: Query Migration (1 agent)

---

#### IMP-03: Query Migration Implementation

```yaml
id: IMP-03
name: Query Migration Implementation
type: general-purpose
parallel_with: []
depends_on: [IMP-01, INV-03]
output: Updated query files
estimated_time: 30-45 minutes
```

**Prompt:**
```
Migrate all Cypher queries to use new schema pattern.

PREREQUISITES:
- Read docs/plans/investigation/enrichment-system-report.md
- Verify IMP-01 (Schema V2) is complete

IMPLEMENTATION TASKS:
1. Create backend/src/db/query_helpers.rs with helper functions:
   - match_definition(definition_type: &str) -> String
   - match_definition_where(definition_type: &str, where_clause: &str) -> String
2. Update backend/src/ai/enrichment_service.rs - replace MATCH (n:Class) patterns
3. Update backend/src/ai/embedding_input.rs - update type-based logic
4. Update backend/src/services/enrichment_*.rs - update queries
5. Update backend/src/models/enrichment_template.rs - update query generation

Pattern: MATCH (n:Class) → MATCH (n:DefinitionNode {definition_type: 'Class'})

Run `cargo check` and `cargo test` after each file update.
```

---

### BATCH 4: Integration (2 agents song song)

---

#### IMP-04: Ingestor Update

```yaml
id: IMP-04
name: Ingestor Update
type: general-purpose
parallel_with: [IMP-05]
depends_on: [IMP-01, IMP-03]
output: Updated ingestor
estimated_time: 30 minutes
```

**Prompt:**
```
Update FalkorDB Ingestor to use new schema.

PREREQUISITES:
- Verify IMP-01 and IMP-03 are complete

IMPLEMENTATION TASKS:
1. Update backend/src/indexing/ingestor.rs:
   - Use NodeTypeV2 instead of NodeType
   - Add definition_type property when creating DefinitionNode
   - Update batch write logic for new property structs
2. Update backend/src/db/graph_operations.rs:
   - Update node creation functions
   - Update query functions
3. Create migration helper functions for existing data

Run `cargo check` and `cargo test`.
```

---

#### IMP-05: API Layer Update

```yaml
id: IMP-05
name: API Layer Update
type: general-purpose
parallel_with: [IMP-04]
depends_on: [IMP-01, IMP-03]
output: Updated API endpoints
estimated_time: 30 minutes
```

**Prompt:**
```
Update REST API to support new schema.

PREREQUISITES:
- Read docs/plans/investigation/api-layer-report.md
- Verify IMP-01 and IMP-03 are complete

IMPLEMENTATION TASKS:
1. Update response structs in backend/src/api/:
   - Add definition_type field to node responses
   - Keep node_type for backward compatibility (deprecated)
2. Update query parameters to accept definition_type
3. Add new endpoint GET /api/definition-types to list available types
4. Update backend/src/api/graph.rs query logic

Run `cargo check` and `cargo test`.
```

---

### BATCH 5: Frontend (1 agent)

---

#### IMP-06: Frontend Update

```yaml
id: IMP-06
name: Frontend Update
type: general-purpose
parallel_with: []
depends_on: [IMP-05, INV-04]
output: Updated frontend components
estimated_time: 45 minutes
```

**Prompt:**
```
Update frontend to use new schema.

PREREQUISITES:
- Read docs/plans/investigation/frontend-report.md
- Verify IMP-05 (API Update) is complete

IMPLEMENTATION TASKS:
1. Update frontend/src/types/graph.ts:
   - Add DefinitionType type
   - Update node interfaces
2. Update frontend/src/components/graph/GraphLegend.tsx:
   - Fetch types from API dynamically
3. Update frontend/src/components/graph/GraphVisualization.tsx:
   - Color by definition_type
4. Update filter components to use definition_type
5. Update API service clients

Run `npm run build` to verify.
```

---

### BATCH 6: Test Migration (1 agent)

---

#### IMP-07: Test Migration

```yaml
id: IMP-07
name: Test Migration
type: general-purpose
parallel_with: []
depends_on: [IMP-01, IMP-02, IMP-03, IMP-04, IMP-05, IMP-06]
output: Updated test files
estimated_time: 60 minutes
```

**Prompt:**
```
Migrate all test files to use new schema.

PREREQUISITES:
- Read docs/plans/investigation/test-files-report.md
- Verify ALL implementation agents are complete

IMPLEMENTATION TASKS:
1. Apply search-replace patterns from investigation report
2. Update test fixtures with new node structure
3. Update Cypher query assertions
4. Run full test suite and fix failures
5. Update integration tests

Run `cargo test` and `npm test` to verify all pass.
```

---

## Execution Commands

### Batch 1 (7 agents parallel)
```
# Launch all 7 investigation agents in a single message with 7 Task tool calls
Task(subagent_type="Explore", prompt="[INV-01 prompt]")
Task(subagent_type="Explore", prompt="[INV-02 prompt]")
Task(subagent_type="Explore", prompt="[INV-03 prompt]")
Task(subagent_type="Explore", prompt="[INV-04 prompt]")
Task(subagent_type="Explore", prompt="[INV-05 prompt]")
Task(subagent_type="Explore", prompt="[INV-06 prompt]")
Task(subagent_type="Explore", prompt="[INV-07 prompt]")
```

### Batch 2 (2 agents parallel)
```
Task(subagent_type="general-purpose", prompt="[IMP-01 prompt]")
Task(subagent_type="general-purpose", prompt="[IMP-02 prompt]")
```

### Batch 3-6 (sequential or limited parallel as shown)
```
# Follow dependency graph
```
