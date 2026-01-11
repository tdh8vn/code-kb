# Database Migration Investigation Report

## Summary
- Total Node Labels: 18 (reducing to 8)
- Total Relationship Types: 24
- Risk Level: MEDIUM
- Estimated Migration Effort: 3-5 days

---

## Current Node Labels (18 total)

| # | Label | Usage | Target |
|---|-------|-------|--------|
| 1 | Project | Rarely used | ❌ Remove (multi-tenancy via graph naming) |
| 2 | Package | CONTAINS_PACKAGE | DirectoryNode (is_package: true) |
| 3 | Folder | CONTAINS_FOLDER | DirectoryNode |
| 4 | File | CONTAINS_FILE | FileNode |
| 5 | Module | CONTAINS_MODULE, DEFINES | DefinitionNode (definition_type: Module) |
| 6 | Class | DEFINES, INHERITS, IMPLEMENTS | DefinitionNode (definition_type: Class) |
| 7 | Interface | IMPLEMENTS, INHERITS | DefinitionNode (definition_type: Interface) |
| 8 | Enum | DEFINES_METHOD | DefinitionNode (definition_type: Enum) |
| 9 | Type | USES_TYPE, RETURNS_TYPE | DefinitionNode (definition_type: Type) |
| 10 | Function | CALLS, DEFINES | DefinitionNode (definition_type: Function) |
| 11 | Method | CALLS, DEFINES_METHOD, OVERRIDES | DefinitionNode (definition_type: Method) |
| 12 | Constructor | DEFINES_METHOD | DefinitionNode (definition_type: Constructor) |
| 13 | ModuleInterface | C++20 specific | DefinitionNode (definition_type: ModuleInterface) |
| 14 | ModuleImplementation | C++20 specific | DefinitionNode (definition_type: ModuleImplementation) |
| 15 | ExternalPackage | DEPENDS_ON_EXTERNAL | ExternalPackage (keep) |
| 16 | Feature | BELONGS_TO_FEATURE | Feature (keep) |
| 17 | DynamicNode | REFERENCES, DEFINED_IN | DefinitionNode (is_dynamic: true) |
| 18 | SummaryChunk | HAS_SUMMARY_CHUNK | SummaryChunk (keep) |
| 19 | CodeChunk | HAS_CODE_CHUNK | CodeChunk (keep) |

---

## Index Definitions Found

### Qualified Name Indexes
```cypher
CREATE INDEX FOR (n:Project) ON (n.qualified_name)
CREATE INDEX FOR (n:Package) ON (n.qualified_name)
CREATE INDEX FOR (n:Folder) ON (n.qualified_name)
CREATE INDEX FOR (n:File) ON (n.qualified_name)
CREATE INDEX FOR (n:Module) ON (n.qualified_name)
CREATE INDEX FOR (n:Class) ON (n.qualified_name)
CREATE INDEX FOR (n:Interface) ON (n.qualified_name)
CREATE INDEX FOR (n:Enum) ON (n.qualified_name)
CREATE INDEX FOR (n:Type) ON (n.qualified_name)
CREATE INDEX FOR (n:Function) ON (n.qualified_name)
CREATE INDEX FOR (n:Method) ON (n.qualified_name)
CREATE INDEX FOR (n:Constructor) ON (n.qualified_name)
CREATE INDEX FOR (n:ExternalPackage) ON (n.qualified_name)
```

### Feature Indexes
```cypher
CREATE INDEX FOR (n:Feature) ON (n.code)
CREATE INDEX FOR (n:Feature) ON (n.tenant_id, n.code)
CREATE INDEX FOR (n:Feature) ON (n.criticality)
```

### Vector Indexes
| Index Name | Node Type | Dimension | Model |
|------------|-----------|-----------|-------|
| func_embeddings | Function | 768 | Current |
| method_embeddings | Method | 768 | Current |
| class_embeddings | Class | 768 | Current |
| module_embeddings | Module | 768 | Current |
| code_chunk_embeddings | CodeChunk | 1024 | voyage-code-3 |
| summary_chunk_embeddings | SummaryChunk | 1024 | voyage-3.5 |

---

## Relationship Types (24 total)

### Structural
- CONTAINS_PACKAGE
- CONTAINS_FOLDER
- CONTAINS_FILE
- CONTAINS_MODULE

### Definition
- DEFINES
- DEFINES_METHOD

### Inheritance
- INHERITS
- IMPLEMENTS
- OVERRIDES

### Calls
- CALLS

### Import/Export
- IMPORTS
- EXPORTS

### Dependencies
- DEPENDS_ON_EXTERNAL
- USES_TYPE
- RETURNS_TYPE
- DEPENDS_ON

### Feature
- BELONGS_TO_FEATURE
- HAS_FEATURE

### Dynamic Nodes
- REFERENCES
- DEFINED_IN

### Embedding Chunks
- HAS_SUMMARY_CHUNK
- HAS_CODE_CHUNK

### File-to-File
- FILE_DIRECT_MATCH
- FILE_PARTIAL_MATCH
- FILE_REFERENCES
- FILE_UTILITY

### File-Module
- BELONGS_TO_MODULE

---

## Multi-Tenancy & Isolation

**Current Pattern:** Graph-per-tenant
- Graph name: `graph_project_{project_id}`
- ProjectNode NOT needed for isolation
- `get_graph_name(project_id)` generates name
- `FalkorDBIngestor.for_project()` creates project-specific ingestor

**Key Files:**
- `backend/src/db/graph_operations.rs`
- `backend/src/indexing/ingestor.rs`

---

## Migration Cypher Scripts

### Phase 1: Add definition_type to existing nodes
```cypher
// Class → DefinitionNode with definition_type
MATCH (n:Class)
SET n:DefinitionNode, n.definition_type = 'Class'
REMOVE n:Class;

// Method → DefinitionNode with definition_type
MATCH (n:Method)
SET n:DefinitionNode, n.definition_type = 'Method'
REMOVE n:Method;

// Function → DefinitionNode with definition_type
MATCH (n:Function)
SET n:DefinitionNode, n.definition_type = 'Function'
REMOVE n:Function;

// Module → DefinitionNode with definition_type
MATCH (n:Module)
SET n:DefinitionNode, n.definition_type = 'Module'
REMOVE n:Module;

// Interface → DefinitionNode with definition_type
MATCH (n:Interface)
SET n:DefinitionNode, n.definition_type = 'Interface'
REMOVE n:Interface;

// Enum → DefinitionNode with definition_type
MATCH (n:Enum)
SET n:DefinitionNode, n.definition_type = 'Enum'
REMOVE n:Enum;

// Constructor → DefinitionNode with definition_type
MATCH (n:Constructor)
SET n:DefinitionNode, n.definition_type = 'Constructor'
REMOVE n:Constructor;

// Type → DefinitionNode with definition_type
MATCH (n:Type)
SET n:DefinitionNode, n.definition_type = 'Type'
REMOVE n:Type;

// DynamicNode → DefinitionNode with is_dynamic
MATCH (n:DynamicNode)
SET n:DefinitionNode, n.is_dynamic = true
REMOVE n:DynamicNode;
```

### Phase 2: Consolidate Directory Nodes
```cypher
// Package → DirectoryNode with is_package
MATCH (n:Package)
SET n:DirectoryNode, n.is_package = true
REMOVE n:Package;

// Folder → DirectoryNode
MATCH (n:Folder)
SET n:DirectoryNode
REMOVE n:Folder;
```

### Phase 3: File Nodes
```cypher
// File → FileNode
MATCH (n:File)
SET n:FileNode
REMOVE n:File;
```

### Phase 4: Remove ProjectNode
```cypher
// Delete ProjectNode (isolation via graph naming)
MATCH (n:Project)
DETACH DELETE n;
```

### Phase 5: Recreate Indexes
```cypher
// Drop old indexes
DROP INDEX FOR (n:Class) ON (n.qualified_name);
DROP INDEX FOR (n:Method) ON (n.qualified_name);
DROP INDEX FOR (n:Function) ON (n.qualified_name);
// ... etc

// Create new indexes
CREATE INDEX FOR (n:DefinitionNode) ON (n.qualified_name);
CREATE INDEX FOR (n:DefinitionNode) ON (n.definition_type);
CREATE INDEX FOR (n:DefinitionNode) ON (n.definition_type, n.qualified_name);
CREATE INDEX FOR (n:DirectoryNode) ON (n.qualified_name);
CREATE INDEX FOR (n:FileNode) ON (n.qualified_name);
```

---

## Rollback Scripts

```cypher
// Restore Class from DefinitionNode
MATCH (n:DefinitionNode {definition_type: 'Class'})
SET n:Class
REMOVE n:DefinitionNode, n.definition_type;

// Restore Method from DefinitionNode
MATCH (n:DefinitionNode {definition_type: 'Method'})
SET n:Method
REMOVE n:DefinitionNode, n.definition_type;

// ... repeat for all types
```

---

## Recommendations

1. **Keep 8 node labels** as planned:
   - DirectoryNode, FileNode, ExternalPackage (structural)
   - DefinitionNode, ImportedSymbolNode (code)
   - Feature, SummaryChunk, CodeChunk (enrichment)

2. **Use definition_type field** for backward compatibility

3. **Create composite indexes** for common query patterns:
   - `(definition_type, qualified_name)`
   - `(definition_type, file_path)`

4. **Run migration per-project** to minimize risk

5. **Keep rollback scripts ready** for emergency recovery
