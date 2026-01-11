# Conflict Resolution: gitlab-parser Integration

## Tổng Quan

Document này chi tiết các conflicts giữa schema mới (8 node types) với các tính năng hiện có của code-kb, và cách giải quyết từng conflict.

### Schema Mới (8 Node Types)

```
STRUCTURAL (3):     DirectoryNode, FileNode, ExternalPackage
CODE DEFINITION (2): DefinitionNode (với definition_type field), ImportedSymbolNode
EMBEDDING (3):      Feature, SummaryChunk, CodeChunk
```

**Note:** ProjectNode không cần vì FalkorDB hỗ trợ multi-tenancy qua graph-per-project (`project_{id}`)

---

## 1. Node Type Conflicts

### 1.1 NodeType Enum (18 variants → 8 types)

**Current code-kb schema** ([backend/src/db/graph_schema.rs](backend/src/db/graph_schema.rs)):
```rust
pub enum NodeType {
    Project, Package, Module, Class, Function, Method,
    Folder, File, ExternalPackage, Constructor, Interface,
    Enum, Property, Trait, EnumMember, Lambda, Constant,
    TypeAlias
}
```

**New schema** (8 types):
- **Structural:** DirectoryNode, FileNode, ExternalPackage
- **Code Definition:** DefinitionNode (với `definition_type` field), ImportedSymbolNode
- **Embedding:** Feature, SummaryChunk, CodeChunk

**Conflict**: Tất cả code hiện tại reference trực tiếp các node types cụ thể (Class, Method, Function...).

**Resolution**:
```rust
// NEW: DefinitionType enum giữ nguyên các giá trị cũ
pub enum DefinitionType {
    Class, Interface, Enum, Trait, Struct,
    Method, Function, Constructor, Lambda,
    Property, Field, Module, Constant, TypeAlias,
}

// Schema V2: 8 node labels
pub enum NodeTypeV2 {
    // Structural
    DirectoryNode,
    FileNode,
    ExternalPackage,

    // Code Definition
    DefinitionNode,      // Chứa definition_type field
    ImportedSymbolNode,

    // Embedding (different models)
    Feature,             // voyage-3.5 (1024-dim)
    SummaryChunk,        // text-embedding-3-large (3072-dim)
    CodeChunk,           // voyage-code-3 (1024-dim)
}

// Queries thay đổi từ:
// MATCH (n:Class) ...
// thành:
// MATCH (n:DefinitionNode {definition_type: 'Class'}) ...
```

**Impact**: Low - Queries thay đổi nhưng logic giữ nguyên.

---

## 2. Enrichment System Conflicts

### 2.1 Enrichment Templates

**Current implementation** ([backend/src/models/enrichment_template.rs](backend/src/models/enrichment_template.rs)):
- Templates target specific node types: "Class", "Method", "Function"
- Cypher queries use node labels directly

**Conflict**: Templates assume node labels exist.

**Resolution**:
```rust
impl EnrichmentTemplate {
    // OLD query generation (won't work with V2)
    fn generate_query_v1(&self) -> String {
        format!("MATCH (n:{}) WHERE ...", self.entity_type)
    }

    // NEW query generation
    fn generate_query_v2(&self) -> String {
        format!(
            "MATCH (n:DefinitionNode {{definition_type: '{}'}}) WHERE ...",
            self.entity_type
        )
    }
}
```

**Impact**: Medium - Need to update all template query generation.

### 2.2 Enrichment Service Queries

**Current** ([backend/src/ai/enrichment_service.rs](backend/src/ai/enrichment_service.rs)):
```rust
// Hardcoded node label queries
let query = "MATCH (n:Class) WHERE n.project_id = $id RETURN n";
```

**Resolution**:
```rust
// Query by definition_type field
fn query_for_type(&self, entity_type: &str) -> String {
    format!(
        "MATCH (n:DefinitionNode {{definition_type: '{}'}}) WHERE n.project_id = $id RETURN n",
        entity_type
    )
}
```

**Impact**: Medium - Need to update ~15 query locations.

---

## 3. Embedding System Conflicts

### 3.1 Embedding Input Building

**Current** ([backend/src/ai/embedding_input.rs](backend/src/ai/embedding_input.rs)):
- Builds embedding text based on node type
- Different strategies for Class vs Method vs Function

**Conflict**: Code assumes specific node labels.

**Resolution**:
```rust
impl EmbeddingInputBuilder {
    fn build_for_definition(&self, node: &DefinitionNode) -> String {
        match node.definition_type.as_str() {
            "Class" | "Interface" => self.build_class_input(node),
            "Method" | "Function" => self.build_callable_input(node),
            "Module" => self.build_module_input(node),
            _ => self.build_generic_input(node),
        }
    }
}
```

**Impact**: Low - Same logic, different access pattern.

### 3.2 Vector Search Filtering

**Current**:
```cypher
MATCH (n:Method) WHERE vector.similarity.cosine(...) > 0.7 RETURN n
```

**Resolution**:
```cypher
MATCH (n:DefinitionNode {definition_type: 'Method'})
WHERE vector.similarity.cosine(n.embedding, $query) > 0.7
RETURN n
```

**Impact**: Low - Query syntax change only.

---

## 4. Dynamic Node Types Conflicts

### 4.1 Node Discovery Service

**Current** ([backend/src/services/node_discovery_service.rs](backend/src/services/node_discovery_service.rs)):
- Discovers new node types dynamically
- Creates new node labels in graph

**Conflict**: V2 schema only allows 4 node labels.

**Resolution**:
```rust
// Dynamic types stored as definition_type values, NOT as new node labels
impl NodeDiscoveryService {
    fn register_custom_type(&self, type_name: &str) -> Result<()> {
        // Don't create new node label
        // Instead, register as valid definition_type value

        // Add to allowed types list
        self.definition_types.insert(type_name.to_string());

        // Nodes use: DefinitionNode {definition_type: 'CustomType'}
        Ok(())
    }
}
```

**Impact**: Medium - Changes how dynamic types are stored.

### 4.2 Edge Rule Builder

**Current** ([frontend/src/components/dynamic-node-types/EdgeRuleBuilder.tsx](frontend/src/components/dynamic-node-types/EdgeRuleBuilder.tsx)):
- UI for creating edge rules between node types
- Dropdown lists all available node types

**Conflict**: Need to show definition_type values instead of node labels.

**Resolution**:
```tsx
// Fetch definition types from API
const { data: types } = useQuery({
  queryKey: ['definition-types'],
  queryFn: getDefinitionTypes,
});

// Dropdown shows definition_type values
<Select
  options={types?.map(t => ({ value: t.type, label: t.type }))}
  placeholder="Select source type"
/>
```

**Impact**: Low - UI change only.

---

## 5. Call Graph Conflicts

### 5.1 Callable Type Detection

**Current** ([backend/src/parsers/call_extractors/](backend/src/parsers/call_extractors/)):
- Assumes specific callable node types exist
- Looks for Method, Function, Constructor labels

**Conflict**: V2 has single DefinitionNode type.

**Resolution**:
```rust
impl DefinitionType {
    /// Check if this type represents a callable
    pub fn is_callable(&self) -> bool {
        matches!(
            self,
            DefinitionType::Method
            | DefinitionType::Function
            | DefinitionType::Constructor
            | DefinitionType::Lambda
        )
    }
}

// In CallResolver:
fn find_callable_targets(&self, name: &str) -> Vec<&IndexedDefinition> {
    self.index
        .find_by_simple_name(name)
        .into_iter()
        .filter(|d| d.definition_type.is_callable())
        .collect()
}
```

**Impact**: Low - Logic preserved via is_callable() method.

### 5.2 CALLS Relationship Creation

**Current**: Creates CALLS relationship between callable nodes.

**Conflict**: None - relationship creation logic unchanged.

**Resolution**: No changes needed. Relationships connect DefinitionNode to DefinitionNode.

---

## 6. Frontend Conflicts

### 6.1 Graph Visualization

**Current** ([frontend/src/components/graph/](frontend/src/components/graph/)):
- Hardcoded node type colors (13+ types)
- Legend shows all node type labels
- Filtering by node type label

**Conflict**: V2 has fewer node labels but same number of visual types.

**Resolution**:
```tsx
// Color by definition_type, not node label
const getNodeColor = (node: DefinitionNode): string => {
  const colors: Record<string, string> = {
    Class: '#4A90D9',
    Interface: '#9B59B6',
    Method: '#2ECC71',
    Function: '#3498DB',
    // ...
  };
  return colors[node.definition_type] || '#95A5A6';
};

// Legend fetches definition_type values dynamically
const { data: types } = useQuery(['definition-types'], getDefinitionTypes);
```

**Impact**: Medium - Need to update visualization components.

### 6.2 Node Type Filters

**Current** ([frontend/src/pages/project/GraphPage.tsx](frontend/src/pages/project/GraphPage.tsx)):
- Filter dropdowns with hardcoded node types
- Type definitions reference NodeType

**Resolution**:
```tsx
// Dynamic type fetching
const { data: availableTypes } = useQuery({
  queryKey: ['definition-types', projectId],
  queryFn: () => getDefinitionTypes(projectId),
});

// Filter by definition_type
const filteredNodes = nodes.filter(n =>
  selectedTypes.includes(n.definition_type)
);
```

**Impact**: Medium - Update filter logic in multiple components.

### 6.3 TypeScript Type Definitions

**Current** ([frontend/src/types/graph.ts](frontend/src/types/graph.ts)):
```typescript
export type NodeType = 'Class' | 'Method' | 'Function' | ...;
export interface GraphNode {
  type: NodeType;
  // ...
}
```

**Conflict**: Type system assumes separate node types.

**Resolution**:
```typescript
// New type definition
export type DefinitionType =
  | 'Class' | 'Interface' | 'Enum' | 'Trait'
  | 'Method' | 'Function' | 'Constructor' | 'Lambda'
  | 'Property' | 'Field' | 'Module'
  | string; // Allow custom types

export interface DefinitionNode {
  fqn: string;
  name: string;
  definition_type: DefinitionType;
  // ...
}
```

**Impact**: Low - Type definition update, same values.

---

## 7. Test Conflicts

### 7.1 Unit Tests with Hardcoded Node Types

**Current**: ~100+ test files with hardcoded node type expectations.

**Conflict**: Tests expect specific node labels.

**Resolution**:
```rust
// OLD test
#[test]
fn test_parse_class() {
    let result = parse_file("test.py");
    assert_eq!(result.nodes[0].node_type, NodeType::Class);
}

// NEW test
#[test]
fn test_parse_class() {
    let result = parse_file("test.py");
    // V2: Check DefinitionNode with definition_type
    assert!(matches!(result.definitions[0].definition_type, DefinitionType::Class));
}
```

**Impact**: High - Many test files need updates. Use search-replace patterns.

### 7.2 Integration Tests

**Current** ([backend/tests/integration/](backend/tests/integration/)):
- Tests query specific node labels
- Verify graph structure with label checks

**Resolution**:
```rust
// Update Cypher queries in tests
// FROM: MATCH (n:Class) RETURN n
// TO: MATCH (n:DefinitionNode {definition_type: 'Class'}) RETURN n

#[tokio::test]
async fn test_class_indexing() {
    let db = setup_test_db().await;
    index_test_project(&db).await;

    let classes = db.query(
        "MATCH (n:DefinitionNode {definition_type: 'Class'}) RETURN n"
    ).await.unwrap();

    assert!(!classes.is_empty());
}
```

**Impact**: Medium - Update integration test queries.

---

## 8. API Conflicts

### 8.1 REST API Response Format

**Current**: API returns nodes with `type` field containing node label.

**Resolution**:
```rust
// Response structure unchanged, just different field name
#[derive(Serialize)]
struct NodeResponse {
    fqn: String,
    name: String,
    definition_type: String,  // Was: node_type
    // ...
}
```

**Impact**: Low - API consumers need to use `definition_type` instead of `type`.

### 8.2 Graph Query API

**Current** ([backend/src/api/graph.rs](backend/src/api/graph.rs)):
```rust
pub async fn get_nodes_by_type(node_type: String) -> Result<Vec<Node>> {
    let query = format!("MATCH (n:{}) RETURN n", node_type);
    // ...
}
```

**Resolution**:
```rust
pub async fn get_nodes_by_type(definition_type: String) -> Result<Vec<Node>> {
    let query = format!(
        "MATCH (n:DefinitionNode {{definition_type: '{}'}}) RETURN n",
        definition_type
    );
    // ...
}
```

**Impact**: Low - Query generation update.

---

## 9. Classification System Conflicts

### 9.1 Classification Templates

**Current** ([backend/src/models/classification_template.rs](backend/src/models/classification_template.rs)):
- Templates classify nodes into categories
- Reference specific node types

**Resolution**:
```rust
// Classification works on definition_type values
impl ClassificationTemplate {
    fn applies_to(&self, definition_type: &str) -> bool {
        self.target_types.contains(&definition_type.to_string())
    }
}
```

**Impact**: Low - Same logic, different field access.

### 9.2 Detection Rules

**Current** ([frontend/src/components/classification/DetectionRulesBuilder.tsx](frontend/src/components/classification/DetectionRulesBuilder.tsx)):
- Rules target specific node types

**Resolution**: Update to use definition_type values from API.

**Impact**: Low - UI update only.

---

## 10. Compatibility Matrix

| Feature | V1 (Current) | V2 (New) | Migration Effort |
|---------|--------------|----------|------------------|
| Node Types | 18 labels | 8 labels + definition_type | Medium |
| Enrichment | Query by label | Query by definition_type | Medium |
| Embedding | By node type | By definition_type | Low |
| Dynamic Types | New labels | New definition_type values | Medium |
| Call Graph | Unchanged | Unchanged | None |
| Frontend | Hardcoded types | Dynamic types | Medium |
| Tests | 100+ files | Need updates | High |
| API | Returns type | Returns definition_type | Low |

---

## 11. Migration Strategy

### Phase 1: Parallel Support (Week 5)
- Add V2 pipeline alongside V1
- Feature flag to switch between them
- Both schemas work simultaneously

### Phase 2: Migration (Week 6)
- Migrate existing projects to V2 schema
- Update all queries to use definition_type
- Run both pipelines in production

### Phase 3: Cleanup (Post-release)
- Remove V1 pipeline after 4 weeks stable
- Delete old code
- Update all documentation

---

## 12. Risk Assessment

| Risk | Probability | Impact | Mitigation |
|------|-------------|--------|------------|
| Data loss during migration | Low | High | Backup + dry-run first |
| Performance regression | Medium | Medium | Benchmark before/after |
| API breaking changes | Medium | Medium | Version API, document changes |
| Frontend breakage | Medium | Low | Feature flag + gradual rollout |
| Test failures | High | Low | Update tests incrementally |

---

## 13. Rollback Plan

If V2 causes critical issues:

1. **Immediate**: Disable feature flag → V1 active
2. **Data**: V1 data still accessible (migration doesn't delete)
3. **API**: Version 1 endpoints still work
4. **Frontend**: Falls back to V1 queries

```bash
# Emergency rollback
export USE_V2_PARSER=false
systemctl restart code-kb-backend
```

---

## Summary

**Key insight**: Using `definition_type` field trong DefinitionNode cho phép:
- Giữ nguyên tất cả logic hiện có (enrichment, embedding, classification)
- Chỉ thay đổi cách query (từ node label sang field filter)
- Backward compatible - có thể migrate gradually
- Dynamic types vẫn hoạt động (thêm values mới cho definition_type)

**Effort breakdown**:
- Backend query updates: ~3 days
- Frontend updates: ~2 days
- Test updates: ~3 days
- Migration script: ~1 day
- Testing & verification: ~3 days
- **Total: ~2 weeks**
