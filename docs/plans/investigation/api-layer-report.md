# API Layer Investigation Report

## Summary
- **API files analyzed**: 15+ files
- **Endpoints with node_type references**: 20+ endpoints
- **Risk Level**: MEDIUM-HIGH (Breaking changes)
- **Estimated Effort**: 3-4 days

---

## Affected API Endpoints

### 1. Graph API (`backend/src/api/graph.rs`)

| Endpoint | Field | Impact |
|----------|-------|--------|
| `GET /api/projects/{id}/graph/nodes` | `node_type` in response | **BREAKING** |
| `GET /api/projects/{id}/graph/node/{qname}` | `node_type` in response | **BREAKING** |
| `GET /api/projects/{id}/graph/full` | `node_type` in response | **BREAKING** |
| `GET /api/projects/{id}/graph/stats` | `node_type` in response | **BREAKING** |

**Structures Affected**:
```rust
// GraphNode struct (lines 25-34)
pub struct GraphNode {
    pub node_type: String,  // CHANGE: Add definition_type field
    // ... other fields
}

// NodesQuery (lines 76-81)
pub struct NodesQuery {
    pub node_type: Option<String>,  // CHANGE: Support both
}

// NodeStats (lines 52-55)
pub struct NodeStats {
    pub node_type: String,  // CHANGE: Add definition_type
    pub count: i64,
}
```

**Hardcoded Node Type List** (lines 205-220):
- Function, Class, Method, Module, File, Package, Folder, Interface, Enum, Constructor, DynamicNode

### 2. Enrichment Rules API (`backend/src/api/enrichment_rules.rs`)

| Endpoint | Field | Impact |
|----------|-------|--------|
| `POST /api/projects/{id}/rules/test-match` | `node_type` in request | **BREAKING** |
| `POST /api/projects/{id}/rules/preview-matches` | `node_type` filter | **BREAKING** |
| `GET /api/projects/{id}/rules` | `node_type` filter | **BREAKING** |

**Structures Affected**:
```rust
// MatchTestRequest (lines 195-199)
pub struct MatchTestRequest {
    pub node_type: String,  // CHANGE: Accept both node_type and definition_type
}

// PreviewMatchesRequest (line 246)
pub struct PreviewMatchesRequest {
    pub node_type: Option<String>,  // CHANGE: Support both
}

// MatchedEntity (line 324)
pub struct MatchedEntity {
    pub node_type: String,  // CHANGE: Add definition_type
}
```

### 3. Processing API (`backend/src/api/processing.rs`)

| Endpoint | Field | Impact |
|----------|-------|--------|
| `POST /api/projects/{id}/enrich` | `entity_types: Vec<String>` | Non-breaking |

**Note**: Uses `entity_types` instead of `node_type`. Maps to: Class, Method, Module, File

### 4. Dynamic Node Types API (`backend/src/api/dynamic_node_types.rs`)

| Endpoint | Field | Impact |
|----------|-------|--------|
| `POST /api/projects/{id}/dynamic-node-types` | `target_node_type` | Non-breaking |
| `GET /api/projects/{id}/dynamic-node-types` | `target_node_type` filter | Non-breaking |

### 5. Enrichment Templates API (`backend/src/api/enrichment_templates.rs`)

| Endpoint | Field | Impact |
|----------|-------|--------|
| `GET /api/projects/{id}/enrichment-templates/active` | `entity_type` param | Non-breaking |

**Note**: Uses `entity_type` enum (Class, Method, Module, File)

---

## Frontend API Services

### 1. Graph Service (`frontend/src/services/api/graph.ts`)

| Function | Field | Impact |
|----------|-------|--------|
| `getGraphNodes()` | `node_type` param & response | **BREAKING** |
| `getGraphNode()` | `node_type` in response | **BREAKING** |
| `getFullGraph()` | `node_type` in nodes | **BREAKING** |
| `getGraphStats()` | `node_type` in stats | **BREAKING** |

### 2. Enrichment Rules Service (`frontend/src/services/api/enrichment-rules.ts`)

| Function | Field | Impact |
|----------|-------|--------|
| `testMatch()` | `node_type` in request | **BREAKING** |
| `previewMatches()` | `node_type` filter | **BREAKING** |

### 3. Frontend Types (`frontend/src/types/graph.ts`)

```typescript
// NodeType type (lines 3-16)
export type NodeType =
  | 'Project' | 'Package' | 'Folder' | 'File'
  | 'Module' | 'Class' | 'Interface' | 'Enum' | 'Type'
  | 'Function' | 'Method' | 'Constructor' | 'ExternalPackage';

// GraphNode interface (lines 40-49)
export interface GraphNode {
    node_type: string;  // CHANGE: Add definition_type
    // ... other fields
}
```

---

## Field Usage Summary

| Field Name | Backend Usage | Frontend Usage | Recommendation |
|------------|---------------|----------------|----------------|
| `node_type` | Graph API, Rules API | Types, Services | Add `definition_type`, deprecate |
| `entity_type` | Enrichment API, Templates | Types | Keep as is |
| `target_node_type` | Dynamic Node Types API | Types | Keep as is |

---

## Breaking vs Non-Breaking Changes

### Breaking Changes (Client Updates Required)

1. **Graph API Response Fields**
   - `GraphNode.node_type` → Add `GraphNode.definition_type`
   - All graph endpoints return new field

2. **Query Parameter Names**
   - `?node_type=Class` → Accept both `?node_type=Class` and `?definition_type=Class`

3. **Frontend GraphNode Interface**
   - Add optional `definition_type?: string` field
   - Update all consumers

4. **Rules API**
   - `MatchTestRequest.node_type` → Accept both
   - `MatchedEntity.node_type` → Add `definition_type`

### Non-Breaking Changes (Backward Compatible)

1. Adding new fields alongside existing ones
2. Adding new optional query parameters
3. Enrichment API already uses `entity_type`
4. Dynamic Node Types uses `target_node_type`

---

## API Versioning Strategy

### Option 1: Dual Support (Recommended)
- Include both `node_type` and `definition_type` in responses
- Accept both in query parameters
- Deprecation headers on `node_type`

```json
// Response with both fields
{
  "node_type": "Class",          // Deprecated
  "definition_type": "Class",    // New field
  "name": "UserController"
}
```

### Option 2: Version Header
```
Accept: application/vnd.code-kb.v2+json
```

### Option 3: URL Versioning
```
/api/v1/projects/{id}/graph/nodes  // Old
/api/v2/projects/{id}/graph/nodes  // New
```

---

## Migration Path

### Phase 1: Add New Field (Non-Breaking)
1. Add `definition_type` field to all response structs
2. Keep `node_type` populated for backward compatibility
3. Add deprecation warning headers

```rust
// Backend
pub struct GraphNode {
    pub node_type: String,         // Keep for compatibility
    pub definition_type: String,   // Add new field
}

// Populate both in handlers
node.definition_type = node.node_type.clone();
```

### Phase 2: Update Frontend
1. Add `definition_type` to TypeScript interfaces
2. Update components to prefer `definition_type`
3. Add deprecation warnings in development

```typescript
interface GraphNode {
    node_type: string;           // @deprecated
    definition_type?: string;    // New field
}

// Usage
const type = node.definition_type ?? node.node_type;
```

### Phase 3: Deprecate Old Field
1. Add `Deprecation: true` header
2. Add `Sunset` header with removal date
3. Update documentation

### Phase 4: Remove Old Field (Major Version)
1. Remove `node_type` from responses
2. Remove `node_type` query parameter support
3. Update all frontend code

---

## Files to Update

### Backend (Priority Order)

| Priority | File | Changes |
|----------|------|---------|
| **Critical** | `api/graph.rs` | Add definition_type to GraphNode, NodeStats |
| **Critical** | `api/enrichment_rules.rs` | Update MatchTestRequest, MatchedEntity |
| **High** | `api/mod.rs` | Update exports if needed |
| **Medium** | `models/enrichment_rule.rs` | Update related models |
| **Medium** | `models/node_classification.rs` | Update classification models |

### Frontend (Priority Order)

| Priority | File | Changes |
|----------|------|---------|
| **Critical** | `types/graph.ts` | Add definition_type to GraphNode, NodeType |
| **Critical** | `services/api/graph.ts` | Handle new response format |
| **High** | `services/api/enrichment-rules.ts` | Update request/response handling |
| **Medium** | All graph components | Use definition_type preferentially |

---

## Recommendations

### 1. Unified Terminology
```
Current State:
- node_type (Graph API)
- entity_type (Enrichment API)
- target_node_type (Dynamic Node Types)

Proposed:
- definition_type (for code definitions like Class, Method, Function)
- node_label (for graph node labels like DefinitionNode, FileNode)
- Keep entity_type for enrichment (maps to definition_type)
```

### 2. Response Header Strategy
```http
HTTP/1.1 200 OK
Deprecation: true
Sunset: Sat, 1 Jul 2025 00:00:00 GMT
Link: <https://docs.code-kb.io/migration/v2>; rel="deprecation"
```

### 3. Query Parameter Handling
```rust
// Accept both old and new parameter names
pub struct NodesQuery {
    #[serde(alias = "node_type")]
    pub definition_type: Option<String>,
}
```

---

## Migration Checklist

### Backend (IMP-05 Completed)
- [x] Add `definition_type` to GraphNode struct
- [x] Add `definition_type` to NodeStats struct
- [x] Update Cypher queries to return both fields
- [x] Update MatchTestRequest to accept both (via `get_type()`)
- [x] Update MatchedEntity response
- [x] Update NodesQuery to accept both node_type and definition_type
- [x] Add parse_node_from_result_v2 helper for V2 schema
- [x] Update get_nodes endpoint with V2 pattern + V1 fallback
- [x] Update get_node endpoint with V2 pattern + V1 fallback
- [x] Update get_full_graph endpoint with V2 pattern + V1 fallback
- [x] Update get_stats endpoint with V2 pattern + V1 fallback
- [x] Update preview_matches in enrichment_rules.rs
- [x] Update processing.rs enrichment queries with V2 pattern
- [x] Add deprecation headers middleware (IMP-08)
- [x] Create Schema V2 migration guide (IMP-08)
- [ ] Update API documentation/OpenAPI (deferred to IMP-08)

### Frontend (IMP-06 - Completed)
- [x] Update GraphNode interface in types/graph.ts (added definition_type)
- [x] Update NodeType and DefinitionType type definitions
- [x] Update NodeStats interface with definition_type
- [x] Update NodesQuery with definition_type parameter
- [x] Update graph.ts API service (normalizeNode, normalizeGraphData, V2 param preference)
- [x] Update enrichment-rule types with definition_type
- [x] Update enrichment-rules.ts API service (V2 preference)
- [x] Update EnrichmentRuleEditor.tsx (getDefinitionType helper, V2 API calls)
- [x] Update EnrichmentRulesView.tsx (use getRuleDefinitionType)
- [x] Update EnrichmentNodeTypeView.tsx (prefer definition_type in display)
- [x] Add helper functions: getDisplayType, getStatsDisplayType, getRuleDefinitionType
- [x] Verify frontend builds successfully

**Note**: Components using `target_node_type` (DynamicNodeTypeEditor, EdgeRuleBuilder, IndexPlanViewer)
and `template.node_type` (SelectiveEnrichmentPanel) are not Schema V2 migration targets -
these refer to different concepts (dynamic node creation type, template applicability).

### Documentation (IMP-08 - Completed)
- [x] Create Schema V2 migration guide (`docs/migration/schema-v2.md`)
- [x] Create project CHANGELOG.md with Schema V2 changes
- [x] Add deprecation headers middleware (RFC 8594 compliant)
- [N/A] Update API documentation (existing specs don't contain Graph API node_type references)
- [ ] Notify API consumers (when applicable)

---

## ⚠️ CRITICAL GAP: Indexing Layer Still V1

### Current State

The **indexing layer** (`graph_updater.rs`) still uses V1 ingestor (`FalkorDBIngestor`), which creates nodes with type as label:

```cypher
-- V1 (current indexing)
CREATE (n:Class {qualified_name: 'foo.Bar', name: 'Bar', ...})
CREATE (n:Method {qualified_name: 'foo.Bar.baz', name: 'baz', ...})
```

The **V2 ingestor** (`ingestor_v2.rs`) exists but is NOT INTEGRATED:

```cypher
-- V2 (ingestor_v2.rs - not used yet)
CREATE (n:DefinitionNode {definition_type: 'Class', qualified_name: 'foo.Bar', ...})
CREATE (n:DefinitionNode {definition_type: 'Method', qualified_name: 'foo.Bar.baz', ...})
```

### Impact

| Component | Schema | Fallback | Risk |
|-----------|--------|----------|------|
| **API Layer** (graph.rs, enrichment_rules.rs, processing.rs) | V2 first | V1 fallback ✅ | Low |
| **selective_enrichment_service.rs** | V2 only | ❌ None | **HIGH** - returns 0 on V1 data |
| **enrichment_plan_service.rs** | V2 only | ❌ None | **HIGH** - returns 0 on V1 data |
| **feature_service.rs** | V2 only | ❌ None | **HIGH** - returns 0 on V1 data |
| **node_discovery_service.rs** | V2 only | ❌ None | **HIGH** - returns 0 on V1 data |
| **export_service.rs** | V1 only | N/A | Works with current data |
| **indexing_worker.rs** (enrichment queries) | V1 only | N/A | Works with current data |
| **Indexing** (graph_updater.rs) | V1 only | N/A | Creates V1 data |

### Migration Options

1. **IMP-09**: Integrate `ingestor_v2` into `GraphUpdater`
   - Modify `graph_updater.rs` to use V2 ingestor
   - New projects get V2 data immediately

2. **IMP-10**: Migration script for existing data
   - Convert existing V1 nodes to V2 `DefinitionNode`
   - Add `definition_type` property to existing nodes

3. **IMP-11**: Dual-write mode (transitional)
   - Create both V1 labels AND V2 `DefinitionNode`
   - Ensures backward compatibility

### Recommended Path

**URGENT FIX NEEDED**: Services using V2-only pattern are BROKEN with current V1 data.

**Option A (Quick Fix)**: Add V1 fallback to affected services
```
IMP-09a: Add V1 fallback to selective_enrichment_service.rs
IMP-09b: Add V1 fallback to enrichment_plan_service.rs
IMP-09c: Add V1 fallback to feature_service.rs
IMP-09d: Add V1 fallback to node_discovery_service.rs
```

**Option B (Full Migration)**: Switch indexing to V2
```
IMP-09 (Integrate V2 ingestor) → IMP-10 (Migration script) → Remove all V1 code
```

**Recommendation**: Do Option A first (quick fix), then Option B for new projects.

---

## Testing Considerations

1. **API Compatibility Tests**
   - Test both old and new query parameters work
   - Verify both fields in responses

2. **Frontend Integration Tests**
   - Test handling of responses with both fields
   - Test handling of responses with only new field

3. **Deprecation Warning Tests**
   - Verify deprecation headers are sent
   - Verify console warnings in development
