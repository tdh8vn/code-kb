# Enrichment System Investigation Report

## Summary
- **Total Cypher Queries**: 30+ queries
- **Files Affected**: 11 files
- **Risk Level**: HIGH
- **Estimated Effort**: 3-4 days

---

## Files with Enrichment Queries

| File | Query Count | Complexity |
|------|-------------|------------|
| `ai/enrichment_order.rs` | 6 | HIGH |
| `ai/prompt_generator.rs` | 9 | MEDIUM |
| `services/export_service.rs` | 13 | HIGH |
| `services/enrichment_plan_service.rs` | 3 | LOW |
| `services/feature_service.rs` | 2 | LOW |
| `services/node_discovery_service.rs` | 2 | MEDIUM |
| `services/indexing_worker.rs` | 3 | MEDIUM |
| `services/staleness_service.rs` | 2 | LOW |
| `services/selective_enrichment_service.rs` | 3 | MEDIUM |
| `db/graph_operations.rs` | 5 | HIGH |
| Total | **30+** | |

---

## Query Migration Pattern

### Before (Label-based)
```cypher
MATCH (m:Method)
WHERE m.enriched IS NULL OR m.enriched = false
OPTIONAL MATCH (c:Class)-[:DEFINES_METHOD]->(m)
RETURN m.qualified_name, m.name
```

### After (Property-based)
```cypher
MATCH (m:DefinitionNode {definition_type: 'Method'})
WHERE m.enriched IS NULL OR m.enriched = false
OPTIONAL MATCH (c:DefinitionNode {definition_type: 'Class'})-[:DEFINES_METHOD]->(m)
RETURN m.qualified_name, m.name
```

---

## Detailed Query Locations

### 1. Enrichment Order Service (`enrichment_order.rs`)

| Line | Current Pattern | Node Types |
|------|-----------------|------------|
| 213 | `MATCH (m:Method)` | Method |
| 215 | `OPTIONAL MATCH (c:Class)` | Class |
| 225 | `MATCH (f:Function)` | Function |
| 236 | `MATCH (c:Class)` | Class |
| 247 | `MATCH (m:Module)` | Module |
| 258 | `MATCH (d:DynamicNode)` | DynamicNode |

### 2. Prompt Generator (`prompt_generator.rs`)

| Line | Current Pattern | Purpose |
|------|-----------------|---------|
| 193 | `MATCH (p:Package)` | Count packages |
| 203 | `MATCH (c:Class)` | Count classes |
| 212 | `WHERE f:Function OR f:Method` | Count callables |
| 220 | `MATCH (m:Module)` | Count modules |
| 230 | `MATCH (f:File)` | Count files |
| 253 | `MATCH (p:Package)` | Sample packages |
| 271 | `MATCH (c:Class)` | Sample classes |
| 289 | `MATCH (f:File)` | Get languages |

### 3. Export Service (`export_service.rs`) - HIGHEST COMPLEXITY

| Line | Current Pattern | Purpose |
|------|-----------------|---------|
| 293-296 | `MATCH (n:File/Class/Method/Function)` | Node counts |
| 319-326 | `MATCH (c:Class)`, `MATCH (m:Method)` | Feature analysis |
| 358-363 | `MATCH (d:DynamicNode)` | Dynamic screening |
| 398-412 | `MATCH (c:Class)-[:DEFINES_METHOD]->(m:Method)` | Batch jobs |
| 452-464 | `MATCH (m:Method)` | API endpoints |
| 505-508 | `MATCH (m:Method)` | Database ops |
| 566 | `MATCH (caller)-[:CALLS]->(f:Function)` | Common functions |
| 624 | `MATCH (child:Class)-[:INHERITS]->(parent:Class)` | Inheritance |
| 671 | `MATCH (impl:Class)-[:IMPLEMENTS]->(iface:Interface)` | Interface impl |

### 4. Enrichment Plan Service (`enrichment_plan_service.rs`)

| Line | Current Pattern | Purpose |
|------|-----------------|---------|
| 286 | `MATCH (c:Class) RETURN count(c)` | Class count |
| 296 | `MATCH (m:Method) RETURN count(m)` | Method count |
| 306 | `MATCH (m:Module) RETURN count(m)` | Module count |

---

## Template System Updates

### EnrichmentEntityType Enum
```rust
// backend/src/models/enrichment_template.rs
pub enum EnrichmentEntityType {
    Class,
    Method,
    Module,
    File,
}
```

**Change**: Use `definition_type` field instead of enum matching.

### Classification Template
```rust
// backend/src/models/classification_template.rs
// Uses entity_type for rule matching
```

**Change**: Filter by `definition_type` property.

---

## Dynamic Node Handling

### Current (enrichment_order.rs:258)
```cypher
MATCH (d:DynamicNode)
WHERE d.enriched IS NULL OR d.enriched = false
```

### After
```cypher
MATCH (d:DefinitionNode {is_dynamic: true})
WHERE d.enriched IS NULL OR d.enriched = false
```

---

## Embedding Dimension Updates

| Node Type | Current Dimension | Model |
|-----------|-------------------|-------|
| Function/Method/Class | 768 | UniXcoder |
| CodeChunk | 1024 | voyage-code-3 |
| SummaryChunk | 1024 | voyage-3.5 |
| Feature | 3072 | text-embedding-3-large |

---

## Risk Areas

### High Complexity Queries
1. **Export Service analytics** - 13 multi-step queries
2. **Enrichment Order** - Critical for pipeline ordering
3. **Graph traversal** - Call graph analysis

### Medium Complexity
1. Feature analysis with class/method matching
2. Inheritance and interface queries
3. Prompt generation statistics

---

## Migration Phases

### Phase 1: Core Updates
1. Update `graph_schema.rs` - Add query helpers
2. Update `enrichment_order.rs` - Critical path

### Phase 2: Statistics
1. Update `prompt_generator.rs`
2. Update `enrichment_plan_service.rs`

### Phase 3: Export Service
1. Update all 13 analytics queries
2. Comprehensive testing

### Phase 4: Remaining Services
1. Update feature_service.rs
2. Update node_discovery_service.rs
3. Update staleness_service.rs
4. Update selective_enrichment_service.rs

---

## Query Helper Functions (Recommended)

```rust
// backend/src/db/query_helpers.rs

pub fn match_definition(def_type: &str) -> String {
    format!("MATCH (n:DefinitionNode {{definition_type: '{}'}})", def_type)
}

pub fn match_definition_alias(alias: &str, def_type: &str) -> String {
    format!("MATCH ({}:DefinitionNode {{definition_type: '{}'}})", alias, def_type)
}

pub fn where_definition_type(alias: &str, def_type: &str) -> String {
    format!("WHERE {}.definition_type = '{}'", alias, def_type)
}
```

---

## Testing Checklist

- [ ] Enrichment order returns correct node sequence
- [ ] Prompt generator stats match expected counts
- [ ] Export analytics produce valid reports
- [ ] DynamicNode enrichment works with is_dynamic flag
- [ ] Classification templates apply correctly
- [ ] Embedding queries filter properly
