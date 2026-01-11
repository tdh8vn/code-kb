# Sub-Agent Prompts cho GitLab Parser Integration

## Tổng Quan

Các agent prompts này được thiết kế để chạy song song, mỗi agent phụ trách một phần của migration. **Nguyên tắc quan trọng:** Mỗi agent PHẢI điều tra kỹ ảnh hưởng trước khi implement.

## Cách Sử Dụng

```
Với Claude Code, sử dụng Task tool với subagent_type="general-purpose" hoặc "Explore"
```

---

## Agent 1: Schema Investigation Agent

**Purpose:** Điều tra toàn bộ codebase để tìm tất cả references đến NodeType, chuẩn bị cho migration sang 8 node types.

**Subagent Type:** `Explore`

**Prompt:**
```
# Task: Investigate NodeType References for Schema Migration

## Context
We are migrating from 18 node types to 8 node types:
- STRUCTURAL (3): DirectoryNode, FileNode, ExternalPackage
- CODE DEFINITION (2): DefinitionNode (with definition_type field), ImportedSymbolNode
- EMBEDDING (3): Feature, SummaryChunk, CodeChunk

ProjectNode is removed (FalkorDB multi-tenancy via graph-per-project).

## Investigation Tasks

1. **Find all NodeType enum usages:**
   - Search for `NodeType::` in backend/src/
   - Search for `NodeType` in type annotations
   - List each file and count of usages

2. **Find all Cypher queries with node labels:**
   - Search patterns: `MATCH (n:Class)`, `MATCH (n:Method)`, `MATCH (n:Function)`, etc.
   - Search for `CREATE (n:` patterns
   - Document each query location and the labels used

3. **Find project_id field usages:**
   - Search for `project_id` in node properties
   - Identify if any logic depends on ProjectNode

4. **Find embedding-related code:**
   - Search for `embedding` field usage
   - Identify different embedding dimensions used
   - Find vector search queries

## Output Format
Create a report with:
- Total files affected
- List of files grouped by impact level (HIGH/MEDIUM/LOW)
- Specific code patterns that need changes
- Recommended migration order

Save findings to: docs/plans/investigation/schema-impact-report.md
```

---

## Agent 2: Parser Adapter Investigation Agent

**Purpose:** Điều tra gitlab-code-parser APIs và mapping sang code-kb types.

**Subagent Type:** `Explore`

**Prompt:**
```
# Task: Investigate gitlab-code-parser Integration Points

## Context
We need to integrate gitlab-code-parser as the parsing engine, replacing current parsers in backend/src/parsers/.

## Investigation Tasks

1. **Analyze gitlab-code-parser APIs:**
   - Read gitlab-code-parser-main/crates/parser-core/src/lib.rs
   - Document public APIs for each language (Python, Java, Kotlin, TypeScript, Ruby, C#, Rust)
   - List all definition types returned by each language parser

2. **Map gitlab types to DefinitionType:**
   - For each language, create mapping table:
     | gitlab type | DefinitionType | Notes |
   - Identify any types not covered

3. **Analyze FQN formats:**
   - Compare gitlab-parser FQN format vs current code-kb FQN format
   - Document conversion rules needed

4. **Identify current parser dependencies:**
   - List all files in backend/src/parsers/ that will be replaced
   - Find all imports of these modules throughout codebase
   - Document which services depend on current parsers

5. **Check tree-sitter compatibility:**
   - Compare tree-sitter versions
   - Check grammar versions for each language

## Output Format
Create mapping document at: docs/plans/investigation/parser-adapter-mapping.md

Include:
- API mapping tables
- FQN conversion rules
- Dependency graph
- Risk assessment
```

---

## Agent 3: Enrichment System Investigation Agent

**Purpose:** Điều tra tất cả queries trong enrichment system cần update.

**Subagent Type:** `Explore`

**Prompt:**
```
# Task: Investigate Enrichment System Queries

## Context
Enrichment system queries nodes by label (MATCH (n:Class)).
Need to change to: MATCH (n:DefinitionNode {definition_type: 'Class'})

## Investigation Tasks

1. **Find all enrichment-related queries:**
   - Search in backend/src/ai/enrichment_service.rs
   - Search in backend/src/ai/enrichment_models.rs
   - Search in backend/src/services/enrichment_*.rs
   - Document each Cypher query found

2. **Analyze enrichment templates:**
   - Read backend/src/models/enrichment_template.rs
   - Find query generation logic
   - Document template entity_type usage

3. **Check classification system:**
   - Read backend/src/models/classification_template.rs
   - Find node type references
   - Document classification rules

4. **Analyze embedding queries:**
   - Search for vector similarity queries
   - Find node type filters in embedding code
   - Document embedding dimension requirements

5. **Find dynamic node type handling:**
   - Search for DynamicNode or dynamic type creation
   - Document how custom types are registered

## Output Format
Create report at: docs/plans/investigation/enrichment-queries-report.md

Include:
- List of all queries needing changes
- Before/After query examples
- Template update requirements
- Risk areas (complex queries)
```

---

## Agent 4: Frontend Investigation Agent

**Purpose:** Điều tra frontend code references đến node types.

**Subagent Type:** `Explore`

**Prompt:**
```
# Task: Investigate Frontend Node Type References

## Context
Frontend has hardcoded node types for visualization, filtering, and legends.
Need to make dynamic based on definition_type field.

## Investigation Tasks

1. **Find TypeScript type definitions:**
   - Read frontend/src/types/graph.ts
   - Read frontend/src/types/node-classification.ts
   - Document all NodeType, EntityType definitions

2. **Find visualization components:**
   - Search in frontend/src/components/graph/
   - Find NODE_TYPE_COLORS or similar mappings
   - Document hardcoded node type lists

3. **Find filter components:**
   - Search for node type dropdowns/selects
   - Find filter state management
   - Document filter logic

4. **Find legend components:**
   - Read frontend/src/components/graph/GraphLegend.tsx
   - Document legend generation logic

5. **Check API response handling:**
   - Find where API responses parse node types
   - Document data transformation logic

6. **Find enrichment UI components:**
   - Search in frontend/src/components/enrichment/
   - Document entity type usage

## Output Format
Create report at: docs/plans/investigation/frontend-impact-report.md

Include:
- List of files needing changes
- Component dependency tree
- API contract changes needed
- UI/UX considerations
```

---

## Agent 5: Test Files Investigation Agent

**Purpose:** Điều tra và categorize tất cả test files cần update.

**Subagent Type:** `Explore`

**Prompt:**
```
# Task: Investigate Test Files for Schema Migration

## Context
100+ test files have hardcoded node type expectations.
Need to identify all and create migration patterns.

## Investigation Tasks

1. **Count and categorize test files:**
   - backend/tests/unit/
   - backend/tests/integration/
   - frontend/src/**/*.test.ts
   - frontend/src/**/*.spec.ts

2. **Find node type assertions:**
   - Search for `NodeType::Class`, `NodeType::Method`, etc.
   - Search for `.node_type ==` patterns
   - Search for `type: 'Class'` in test fixtures

3. **Find Cypher queries in tests:**
   - Search for `MATCH (n:Class)` patterns in tests
   - Document test database setup queries

4. **Categorize by change type:**
   - Type A: Simple enum change (NodeType::Class → DefinitionType::Class)
   - Type B: Query change (MATCH (n:Class) → MATCH (n:DefinitionNode...))
   - Type C: Complex logic change
   - Type D: Test fixture update needed

5. **Create search-replace patterns:**
   - Define regex patterns for automated updates
   - Identify manual changes needed

## Output Format
Create report at: docs/plans/investigation/test-migration-report.md

Include:
- Test file count by category
- Search-replace patterns
- Manual change list
- Estimated effort
```

---

## Agent 6: Database Migration Investigation Agent

**Purpose:** Điều tra FalkorDB schema và tạo migration script.

**Subagent Type:** `Explore`

**Prompt:**
```
# Task: Investigate FalkorDB Schema Migration

## Context
Need to migrate existing graph data from 18 node labels to 8 node labels.
ProjectNode will be removed (multi-tenancy via graph names).

## Investigation Tasks

1. **Analyze current schema:**
   - Read backend/src/db/graph_schema.rs
   - Read backend/src/db/graph_operations.rs
   - Document all node labels and their properties

2. **Find index definitions:**
   - Search for CREATE INDEX statements
   - Document vector indexes
   - Find unique constraints

3. **Analyze ingestor logic:**
   - Read backend/src/indexing/ingestor.rs
   - Document node creation patterns
   - Find batch write logic

4. **Check relationship creation:**
   - Find all relationship type usages
   - Document source/target node type requirements

5. **Analyze project isolation:**
   - Find how projects are currently isolated
   - Document project_id usage in queries
   - Check graph naming conventions

## Output Format
Create report at: docs/plans/investigation/database-migration-report.md

Include:
- Current schema documentation
- Migration Cypher scripts
- Index recreation scripts
- Rollback scripts
- Data preservation strategy
```

---

## Agent 7: API Layer Investigation Agent

**Purpose:** Điều tra REST API responses và contracts cần update.

**Subagent Type:** `Explore`

**Prompt:**
```
# Task: Investigate API Layer Changes

## Context
API responses include node_type field which needs to change to support new schema.
Some endpoints may need to return definition_type instead.

## Investigation Tasks

1. **Find all API response structs:**
   - Search in backend/src/api/
   - Find structs with Serialize derive
   - Document node_type or type fields

2. **Check graph API:**
   - Read backend/src/api/graph.rs
   - Document query parameters for node types
   - Find filter logic

3. **Check indexing API:**
   - Read backend/src/api/indexing.rs
   - Find node type reporting
   - Document progress/status responses

4. **Check enrichment API:**
   - Read backend/src/api/enrichment_rules.rs
   - Find entity_type parameters
   - Document request/response schemas

5. **Find OpenAPI/Swagger definitions:**
   - Search for API documentation
   - Document breaking changes

## Output Format
Create report at: docs/plans/investigation/api-changes-report.md

Include:
- List of endpoints affected
- Request/Response schema changes
- Breaking vs non-breaking changes
- Versioning recommendations
```

---

## Agent 8: Implementation - Schema V2 Agent

**Purpose:** Implement new graph schema types sau khi investigation hoàn thành.

**Subagent Type:** `general-purpose`

**Prompt:**
```
# Task: Implement Graph Schema V2

## Prerequisites
- Read docs/plans/investigation/schema-impact-report.md
- Read docs/plans/week1-setup-foundation.md

## Implementation Tasks

1. **Create new module structure:**
   ```
   backend/src/graph_schema_v2/
   ├── mod.rs
   ├── node_types.rs
   └── relationship_types.rs
   ```

2. **Implement NodeTypeV2 enum:**
   - 8 variants as specified
   - Implement as_str(), from_legacy(), has_embedding(), embedding_dimension()

3. **Implement DefinitionType enum:**
   - All variants from spec
   - Implement is_enrichable(), is_callable()
   - Implement from_gitlab_* methods for each language

4. **Implement property structs:**
   - DirectoryNodeProps
   - FileNodeProps
   - ExternalPackageProps
   - DefinitionNodeProps (with all enrichment fields)
   - ImportedSymbolNodeProps
   - FeatureProps
   - SummaryChunkProps
   - CodeChunkProps

5. **Implement RelationshipTypeV2:**
   - All 40+ relationship types
   - Implement containment_from_types()

6. **Write unit tests:**
   - Test all enum conversions
   - Test from_legacy mappings
   - Test is_callable, is_enrichable

## Output
- New files in backend/src/graph_schema_v2/
- Tests in backend/tests/unit/graph_schema_v2/
- Update backend/src/lib.rs to include new module
```

---

## Agent 9: Implementation - Parser Adapter Agent

**Purpose:** Implement GitLabParserAdapter sau khi investigation hoàn thành.

**Subagent Type:** `general-purpose`

**Prompt:**
```
# Task: Implement GitLab Parser Adapter

## Prerequisites
- Read docs/plans/investigation/parser-adapter-mapping.md
- Read docs/plans/week2-parser-adapter.md
- Ensure gitlab-code-parser submodule is added

## Implementation Tasks

1. **Create module structure:**
   ```
   backend/src/parser_adapter/
   ├── mod.rs
   ├── unified_result.rs
   ├── type_mapping.rs
   ├── fqn_converter.rs
   └── gitlab_parser.rs
   ```

2. **Implement UnifiedParseResult:**
   ```rust
   pub struct UnifiedParseResult {
       pub definitions: Vec<UnifiedDefinition>,
       pub imports: Vec<UnifiedImport>,
       pub references: Vec<UnifiedReference>,
   }
   ```

3. **Implement type mapping:**
   - Map PythonDefinitionType → DefinitionType
   - Map JavaDefinitionType → DefinitionType
   - (repeat for all 7 languages)

4. **Implement FQN converter:**
   - Convert gitlab FQN format to code-kb format
   - Handle language-specific FQN rules

5. **Implement GitLabParserAdapter:**
   ```rust
   impl GitLabParserAdapter {
       pub fn parse_file(&self, path: &Path, source: &[u8], language: &str)
           -> Result<UnifiedParseResult>;
   }
   ```

6. **Write tests:**
   - Test each language parsing
   - Test FQN conversion
   - Test type mapping

## Output
- New files in backend/src/parser_adapter/
- Tests in backend/tests/unit/parser_adapter/
```

---

## Agent 10: Implementation - Query Migration Agent

**Purpose:** Update tất cả Cypher queries để dùng schema mới.

**Subagent Type:** `general-purpose`

**Prompt:**
```
# Task: Migrate Cypher Queries to V2 Schema

## Prerequisites
- Read docs/plans/investigation/enrichment-queries-report.md
- Read docs/plans/conflict-resolution.md

## Implementation Tasks

1. **Create query helper module:**
   ```rust
   // backend/src/db/query_helpers.rs
   pub fn match_definition(definition_type: &str) -> String {
       format!("MATCH (n:DefinitionNode {{definition_type: '{}'}})", definition_type)
   }
   ```

2. **Update enrichment service queries:**
   - Replace `MATCH (n:Class)` → `MATCH (n:DefinitionNode {definition_type: 'Class'})`
   - Update all files in backend/src/ai/

3. **Update graph operations:**
   - Update backend/src/db/graph_operations.rs
   - Use new query helpers

4. **Update embedding queries:**
   - Update vector similarity queries
   - Add definition_type filters

5. **Update template query generation:**
   - Modify EnrichmentTemplate.generate_query()
   - Use definition_type instead of node label

6. **Write migration tests:**
   - Test old queries still work (temporary compatibility)
   - Test new queries return correct results

## Output
- Updated query files
- New query helper module
- Migration tests
```

---

## Execution Order

```
Phase 1: Investigation (Parallel)
├── Agent 1: Schema Investigation
├── Agent 2: Parser Adapter Investigation
├── Agent 3: Enrichment System Investigation
├── Agent 4: Frontend Investigation
├── Agent 5: Test Files Investigation
├── Agent 6: Database Migration Investigation
└── Agent 7: API Layer Investigation

Phase 2: Implementation (After Investigation Complete)
├── Agent 8: Schema V2 Implementation
├── Agent 9: Parser Adapter Implementation
└── Agent 10: Query Migration Implementation

Phase 3: Integration (Sequential)
├── Update ingestor
├── Update API layer
├── Update frontend
└── Run full test suite
```

---

## Parallel Execution Example

```bash
# In Claude Code, launch multiple investigation agents simultaneously:

# Terminal 1
Task: Agent 1 - Schema Investigation (subagent_type: Explore)

# Terminal 2
Task: Agent 2 - Parser Adapter Investigation (subagent_type: Explore)

# Terminal 3
Task: Agent 3 - Enrichment Investigation (subagent_type: Explore)

# ... etc
```

---

## Investigation Report Template

Mỗi agent investigation nên output theo format này:

```markdown
# Investigation Report: [Area Name]

## Summary
- Total files affected: X
- Estimated effort: X days
- Risk level: HIGH/MEDIUM/LOW

## Files by Impact Level

### HIGH Impact (requires significant changes)
| File | Changes Needed | Estimated Lines |
|------|----------------|-----------------|

### MEDIUM Impact (moderate changes)
| File | Changes Needed | Estimated Lines |
|------|----------------|-----------------|

### LOW Impact (minor changes)
| File | Changes Needed | Estimated Lines |
|------|----------------|-----------------|

## Code Patterns Found

### Pattern 1: [Name]
- Location: [files]
- Current code: `...`
- New code: `...`
- Count: X occurrences

## Dependencies
- This change depends on: [list]
- This change blocks: [list]

## Risks
1. [Risk description]
   - Mitigation: [how to mitigate]

## Recommended Order
1. [First thing to do]
2. [Second thing to do]
...
```
