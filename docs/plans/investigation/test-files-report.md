# Test Files Schema Migration Investigation Report

## Summary
- **Total test files affected**: 15-20 files
- **Total node type references**: 150-200 instances
- **Lines requiring changes**: 300-400 lines
- **Risk Level**: HIGH
- **Estimated Effort**: 5-7 days

---

## Test File Statistics

### Backend Test Files (24 total)

**Integration Tests (3 files)**
- `test_enrichment_edge_creation.rs` - Tests CustomEnrichmentService edge creation
- `test_two_step_enrichment.rs` - Tests two-step enrichment pipeline
- `test_v2_enrichment_flow.rs` - Tests V2 enrichment flow

**Unit Parser Tests (5 files, 4,984 lines total)**
| File | Lines | Node Type Refs |
|------|-------|----------------|
| `test_definition_processor.rs` | 2,886 | 39 (PRIMARY TARGET) |
| `test_definition_processor_advanced.rs` | 598 | 4 |
| `test_call_processor.rs` | 840 | ~10 |
| `test_structure_processor.rs` | 660 | 12 |
| `mod.rs` | 373 | - |

**Unit Service Tests (6 files)**
- `test_classification_service.rs`
- `test_custom_enrichment_service.rs` - 10 EnrichmentEntityType references
- `test_enrichment_template_service.rs` - 12 assertions
- `test_summary_chunk_service.rs`
- `test_template_validation_service.rs` - 2 assertions
- `mod.rs`

**Unit Indexing & AI Tests (4 files)**
- `test_indexing_worker.rs`
- `test_chunk_splitter.rs`
- Associated `mod.rs` files

**Integration Callback Tests (2 files)**
- `callback_integration_test.rs`
- `callback_body_tracking_test.rs`

**Frontend Tests**
- No dedicated test files found
- Test components embedded in components (e.g., EnrichmentRuleEditor.tsx)

---

## Node Type Assertions Found

### Type A: String Literal Assertions (HIGHEST PRIORITY)

**Pattern**: `n.0 == "ClassName"` or `.filter(|n| n.0 == "Module")`

| File | Count | Examples |
|------|-------|----------|
| `test_definition_processor.rs` | 39 | `n.0 == "Module"`, `n.0 == "Class"`, `n.0 == "Function"` |
| `test_enrichment_edge_creation.rs` | 10 | `node_type: "View".to_string()`, `node_type: "Class".to_string()` |
| `test_two_step_enrichment.rs` | 69+ | `entity_type: "Class".to_string()`, `select_template("Class", ...)` |
| `test_v2_enrichment_flow.rs` | 24 | Similar patterns |

### Type B: Entity Type Enum References

**Pattern**: `EnrichmentEntityType::Class`

| File | Count |
|------|-------|
| `test_custom_enrichment_service.rs` | 10 |
| `test_template_validation_service.rs` | 2 |

### Type C: Node Type Query Methods

**Pattern**: `get_nodes_by_type("ClassName")`

| File | Count | Examples |
|------|-------|----------|
| `test_structure_processor.rs` | 12 | `get_nodes_by_type("Package")`, `get_nodes_by_type("Folder")` |

### Type D: Template Selection by Node Type

**Pattern**: `select_template(node_type, classification)`

| File | Count | Examples |
|------|-------|----------|
| `test_two_step_enrichment.rs` | 4+ | `select_template("Class", "Entity")`, `select_template("Method", "APIHandler")` |

### Type E: Mock Object Node Type Properties

**Pattern**: `node_type: String` fields in mock structures

| File | Impact |
|------|--------|
| `test_enrichment_edge_creation.rs` | MockNode struct |
| `test_two_step_enrichment.rs` | Mock enrichment structures |

---

## Node Types Found in Tests

| Node Type | Frequency |
|-----------|-----------|
| Module | 40+ references |
| Class | 40+ references |
| Function | 20+ references |
| Method | 20+ references |
| ExternalPackage | 4 references |
| Package | 6 references |
| Folder | 6 references |
| File | 4 references |
| Feature | 2 references |
| View | 2 references |

**Total unique types**: 10 distinct node types

---

## Change Categories

### Category A: Simple String Literal Replacements (~60 occurrences)
**From**: String literals in filter/assertion operations
**To**: Replace with enum variants or updated strings

```rust
// Before
let module_node = nodes.iter().find(|n| n.0 == "Module").unwrap();

// After (Option 1: Keep strings, use definition_type)
let module_node = nodes.iter().find(|n| n.definition_type == "Module").unwrap();

// After (Option 2: Use enum)
let module_node = nodes.iter().find(|n| n.definition_type == NodeType::Module).unwrap();
```

**Estimated Effort**: 3-4 hours

### Category B: Query Method Updates (~12 occurrences)
```rust
// Before
get_nodes_by_type("Package")

// After
get_nodes_by_type(NodeType::DirectoryNode)  // or by definition_type
```

**Files**: test_structure_processor.rs
**Estimated Effort**: 1-2 hours

### Category C: Template Selection Updates (~4+ occurrences)
```rust
// Before
select_template("Class", classification)

// After
select_template(NodeType::DefinitionNode, "Class", classification)
```

**Estimated Effort**: 1-2 hours

### Category D: Mock Structure Redesign (~20 occurrences)
**Estimated Effort**: 4-6 hours (may require structural refactoring)

### Category E: Entity Type Enum Updates (~10 occurrences)
**Estimated Effort**: 2-3 hours

---

## Search-Replace Patterns

### Pattern 1: Node Type Assertions
```regex
Find:    \bn\.0 == "Module"\b
Replace: n.definition_type == "Module"

Find:    \bn\.0 == "Class"\b
Replace: n.definition_type == "Class"
```

### Pattern 2: To-String Patterns
```regex
Find:    node_type: "Class"\.to_string\(\)
Replace: definition_type: "Class".to_string()
```

### Pattern 3: Query Methods
```regex
Find:    get_nodes_by_type\("Package"\)
Replace: get_nodes_by_definition_type("Package")
```

### Pattern 4: Template Selection
```regex
Find:    select_template\("(\w+)", (\w+)\)
Replace: select_template("$1", $2)
```

---

## Detailed File-by-File Analysis

| File | Type | Node Type Refs | Change Type | Effort |
|------|------|----------------|-------------|--------|
| `test_definition_processor.rs` | Unit | 39 | A - String literals | 2 hours |
| `test_enrichment_edge_creation.rs` | Integration | 10 | D - Mock redesign | 1.5 hours |
| `test_two_step_enrichment.rs` | Integration | 69+ | A, C, D | 4 hours |
| `test_v2_enrichment_flow.rs` | Integration | 24 | A - String literals | 1 hour |
| `test_structure_processor.rs` | Unit | 12 | B - Query methods | 1 hour |
| `test_custom_enrichment_service.rs` | Unit | 10 | E - Entity types | 1.5 hours |
| `test_enrichment_template_service.rs` | Unit | 12 | A - String literals | 1 hour |
| `test_template_validation_service.rs` | Unit | 2 | A - String literals | 30 min |
| `test_definition_processor_advanced.rs` | Unit | 4 | A - String literals | 30 min |

---

## Execution Plan

### Phase 1: Preparation (Day 1)
1. Define final NodeType enum structure
2. Update GraphIngestor trait
3. Create helper functions for type conversions
4. Set up automated test runner

### Phase 2: Low-Effort Changes (Days 1-2)
1. `test_definition_processor.rs` (39 assertions) - 2 hours
2. `test_v2_enrichment_flow.rs` (24 assertions) - 1 hour
3. `test_structure_processor.rs` (12 queries) - 1 hour
4. `test_definition_processor_advanced.rs` (4 assertions) - 30 min
5. `test_template_validation_service.rs` (2 assertions) - 30 min
6. `test_enrichment_template_service.rs` (12 assertions) - 1 hour

### Phase 3: Complex Changes (Days 2-4)
1. `test_two_step_enrichment.rs` (69+ refs, mock redesign) - 4 hours
2. `test_enrichment_edge_creation.rs` (10 refs + mock redesign) - 1.5 hours
3. `test_custom_enrichment_service.rs` (10 entity type refs) - 1.5 hours
4. Update mock structures and traits - 2 hours

### Phase 4: Testing & Validation (Days 4-5)
1. Run all backend tests: `cargo test`
2. Fix compilation errors
3. Fix logic errors
4. Update frontend tests if necessary

### Phase 5: Integration Testing (Days 5-6)
1. Run integration tests: `cargo test --test integration_tests`
2. Verify database interactions
3. Document final changes

---

## Manual Review Required

1. **Mock Object Design**
   - Files: `test_enrichment_edge_creation.rs`, `test_two_step_enrichment.rs`
   - Issue: MockNode.node_type is String, may need to change

2. **Cypher Query Patterns**
   - Search for: `MATCH (n:Class)`, `MATCH (n:Function)`
   - Check all test files for embedded queries

3. **Fixture Data**
   - Check for hardcoded values in test fixtures

4. **API Contract Tests**
   - Verify test assertions match API behavior

---

## Dependencies

- Changes depend on: Node Type enum definition (IMP-01)
- Changes block: API tests, integration tests
- Parallel work possible: Frontend tests (if any exist)

---

## Migration Checklist

- [ ] Define target NodeType/DefinitionType structure
- [ ] Update trait definitions and APIs
- [ ] Update test helpers and mock structures
- [ ] Bulk replace string literals
- [ ] Fix compilation errors
- [ ] Run tests and fix logic errors
- [ ] Update documentation
