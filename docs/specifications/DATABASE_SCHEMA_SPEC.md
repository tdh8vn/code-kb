# Database Schema Specification

**Version**: 2.1
**Date**: 2025-12-08
**Database**: FalkorDB (RedisGraph fork)
**Status**: Approved
**Authors**: System Architecture Team

---

## 1. EXECUTIVE SUMMARY

### 1.1 Design Philosophy

The database schema is designed to:

1. **Support multiple programming languages** - Java, Python, JavaScript, C++, Rust, Go, TypeScript, Lua
2. **Maintain semantic clarity** - Distinct node labels for different entity types
3. **Enable efficient queries** - Label-based indexing for fast lookups
4. **Provide flexibility** - Language-specific metadata as JSON
5. **Ensure multi-tenancy** - Tenant isolation at graph level

### 1.2 Key Design Decisions

| Decision | Rationale |
|----------|-----------|
| **Multiple node labels** (vs single `CodeEntity`) | 2-5x query performance, semantic clarity, type safety |
| **Shared property schema** | Language-agnostic core, flexible metadata |
| **Graph-per-tenant** | Complete data isolation, independent scaling |
| **JSON metadata** | Language-specific data without schema changes |
| **Typed relationships** | Clear semantics, efficient pattern matching |

---

## 2. NODE SCHEMA

### 2.1 Node Labels (Types)

#### 2.1.1 Structural Nodes

```cypher
(:Project)              // Root of codebase
(:Package)              // Java packages, Python packages
(:Folder)               // File system folders
(:File)                 // Source files
(:Module)               // Language modules (Python, JS, C++)
```

#### 2.1.2 Code Entity Nodes

```cypher
(:Class)                // Classes (Java, Python, JS, C++)
(:Interface)            // Interfaces (Java, TypeScript)
(:Enum)                 // Enumerations
(:Type)                 // Type aliases (TypeScript)
(:Function)             // Top-level functions
(:Method)               // Class methods
(:Constructor)          // Constructors (Java, C++)
```

#### 2.1.3 Special Nodes

```cypher
(:ModuleInterface)      // C++20 module interfaces
(:ModuleImplementation) // C++20 module implementations
(:ExternalPackage)      // External dependencies
```

#### 2.1.4 Business Context Nodes

```cypher
(:Feature)              // Business feature/module for clustering code entities
```

**Total Node Types**: 16

### 2.2 Core Properties (All Nodes)

```cypher
{
    // === IDENTIFICATION (Required) ===
    tenant_id: String,              // UUID of tenant (for multi-tenancy)
    qualified_name: String,         // Unique identifier within project
    name: String,                   // Simple/display name

    // === TIMESTAMPS (Required) ===
    indexed_at: Integer,            // Unix timestamp when indexed
    modified_at: Integer,           // Last modification time

    // === METADATA (Optional) ===
    metadata: String                // JSON blob for extensibility
}
```

### 2.3 Location Properties (Code Entities Only)

Applies to: `Class`, `Interface`, `Enum`, `Type`, `Function`, `Method`, `Constructor`

```cypher
{
    // === SOURCE LOCATION (Required for code entities) ===
    file_path: String,              // Absolute or repo-relative path
    start_line: Integer,            // 1-indexed line number
    end_line: Integer,
    start_byte: Integer,            // Byte offset in file
    end_byte: Integer,

    // === LANGUAGE (Required for code entities) ===
    language: String                // "java"|"python"|"javascript"|etc
}
```

### 2.4 Signature Properties (Functions/Methods)

Applies to: `Function`, `Method`, `Constructor`

```cypher
{
    // === SIGNATURE (Optional) ===
    signature: String,              // Human-readable signature
    parameters_json: String,        // JSON array of Parameter objects
    return_type: String,            // Return type name

    // === MODIFIERS (Optional) ===
    modifiers: [String],            // ["public", "static", "async", "final"]
    decorators: [String],           // ["@Override", "@cached", "@dataclass"]

    // === DOCUMENTATION (Optional) ===
    docstring: String,              // Documentation comment

    // === METRICS (Optional) ===
    lines_of_code: Integer,
    complexity: Integer             // Cyclomatic complexity
}
```

### 2.5 Class Properties

Applies to: `Class`, `Interface`, `Enum`

```cypher
{
    // === CLASS METADATA (Optional) ===
    is_abstract: Boolean,
    is_interface: Boolean,
    is_enum: Boolean,
    parent_classes: [String],       // Qualified names of parents
    implemented_interfaces: [String]
}
```

### 2.6 Module Properties

Applies to: `Module`

```cypher
{
    // === MODULE METADATA (Optional) ===
    module_type: String,            // "commonjs"|"es6"|"c++20"
    exports: [String],              // Exported symbols
    is_entry_point: Boolean
}
```

### 2.7 Feature Properties

Applies to: `Feature`

**Purpose**: Represents a business feature/module for clustering code entities. Each project can define its own set of features to organize code by business functionality.

```cypher
{
    // === IDENTIFICATION (Required) ===
    tenant_id: String,              // UUID of tenant (for multi-tenancy)
    code: String,                   // Unique code within project (e.g., "USER_AUTH", "PAYMENT")
    name: String,                   // Display name (e.g., "User Authentication")

    // === DESCRIPTION (Required) ===
    description: String,            // Detailed description of the feature

    // === BUSINESS CONTEXT (Optional) ===
    criticality: String,            // "Critical"|"High"|"Medium"|"Low"
    owner_team: String,             // Team responsible for this feature

    // === CLUSTERING HINTS (Optional) ===
    package_patterns: [String],     // Package patterns to auto-assign (e.g., ["com.example.auth.*"])
    keywords: [String],             // Keywords for LLM-based assignment

    // === TIMESTAMPS ===
    created_at: Integer,            // Unix timestamp when created
    modified_at: Integer            // Last modification time
}
```

**Example Feature Node:**

```cypher
CREATE (f:Feature {
    tenant_id: "550e8400-e29b-41d4-a716-446655440000",
    code: "USER_AUTH",
    name: "User Authentication",
    description: "Handles user registration, login, logout, password reset, and session management",
    criticality: "Critical",
    owner_team: "Security Team",
    package_patterns: ["com.example.auth.*", "com.example.security.*"],
    keywords: ["login", "logout", "password", "session", "token", "jwt"],
    created_at: 1701432000,
    modified_at: 1701432000
})
```

---

## 3. LANGUAGE-SPECIFIC METADATA

### 3.1 Metadata Structure

All language-specific data is stored in the `metadata` JSON field:

```json
{
    "language": "java",
    "data": {
        // Language-specific fields
    }
}
```

### 3.2 Java Metadata

```json
{
    "language": "java",
    "data": {
        "package": "com.example",
        "generic_params": ["T", "E"],
        "implements": ["Serializable", "Comparable"],
        "extends": "BaseClass",
        "annotations": [
            {
                "name": "Override",
                "parameters": {}
            },
            {
                "name": "Transactional",
                "parameters": {
                    "readOnly": true
                }
            }
        ],
        "is_abstract": false,
        "is_final": false,
        "throws": ["IOException", "SQLException"]
    }
}
```

### 3.3 Python Metadata

```json
{
    "language": "python",
    "data": {
        "module": "myapp.services",
        "decorators": [
            {
                "name": "cached",
                "args": ["ttl=3600"],
                "kwargs": {"backend": "redis"}
            }
        ],
        "is_async": true,
        "is_generator": false,
        "is_magic_method": false,
        "type_hints": {
            "param_types": [
                ["user_id", "int"],
                ["name", "str"]
            ],
            "return_type": "User"
        },
        "base_classes": ["BaseService"]
    }
}
```

### 3.4 JavaScript/TypeScript Metadata

```json
{
    "language": "javascript",
    "data": {
        "module_type": "es6",
        "is_async": true,
        "is_generator": false,
        "is_arrow_function": false,
        "export_type": "default",
        "typescript": {
            "generic_params": ["T", "U"],
            "type_parameters": [
                {
                    "name": "T",
                    "constraint": "object",
                    "default": null
                }
            ],
            "interface_implements": ["Serializable"]
        }
    }
}
```

### 3.5 C++ Metadata

```json
{
    "language": "cpp",
    "data": {
        "namespace": ["std", "chrono"],
        "template_params": [
            {
                "name": "T",
                "kind": "typename",
                "default_value": null
            }
        ],
        "is_template": true,
        "is_const": false,
        "is_constexpr": true,
        "is_virtual": false,
        "is_override": false,
        "access_specifier": "public"
    }
}
```

### 3.6 Rust Metadata

```json
{
    "language": "rust",
    "data": {
        "crate_name": "myapp",
        "module_path": ["services", "user"],
        "generic_params": [
            {
                "name": "T",
                "bounds": ["Clone", "Send"]
            }
        ],
        "trait_bounds": ["Serialize", "Debug"],
        "is_async": true,
        "is_unsafe": false,
        "is_const": false,
        "visibility": "pub",
        "lifetime_params": ["'a", "'b"]
    }
}
```

---

## 4. RELATIONSHIP SCHEMA

### 4.1 Structural Relationships

#### CONTAINS_PACKAGE

```cypher
(parent)-[:CONTAINS_PACKAGE]->(package:Package)
```

**From**: `Project`, `Package`
**To**: `Package`
**Properties**: None
**Semantics**: Hierarchical package containment

---

#### CONTAINS_FOLDER

```cypher
(parent)-[:CONTAINS_FOLDER]->(folder:Folder)
```

**From**: `Project`, `Folder`
**To**: `Folder`
**Properties**: None
**Semantics**: File system folder containment

---

#### CONTAINS_FILE

```cypher
(folder:Folder)-[:CONTAINS_FILE]->(file:File)
```

**From**: `Folder`
**To**: `File`
**Properties**: None
**Semantics**: File located in folder

---

#### CONTAINS_MODULE

```cypher
(parent)-[:CONTAINS_MODULE]->(module:Module)
```

**From**: `File`, `Module`, `Package`
**To**: `Module`
**Properties**: None
**Semantics**: Module containment (supports nesting)

---

### 4.2 Definition Relationships

#### DEFINES

```cypher
(module:Module)-[:DEFINES]->(entity)
```

**From**: `Module`
**To**: `Class`, `Interface`, `Enum`, `Type`, `Function`
**Properties**: None
**Semantics**: Module defines top-level entity

---

#### DEFINES_METHOD

```cypher
(class)-[:DEFINES_METHOD]->(method)
```

**From**: `Class`, `Interface`
**To**: `Method`, `Constructor`
**Properties**:
```cypher
{
    access: String,          // "public"|"private"|"protected"
    definition_order: Integer
}
```
**Semantics**: Class defines method/constructor

---

### 4.3 Inheritance Relationships

#### INHERITS

```cypher
(child)-[:INHERITS]->(parent)
```

**From**: `Class`, `Interface`, `Function` (for prototypes)
**To**: `Class`, `Interface`, `Function`
**Properties**:
```cypher
{
    inheritance_type: String  // "class"|"interface"|"trait"|"protocol"
}
```
**Semantics**: Inheritance hierarchy

---

#### IMPLEMENTS

```cypher
(class:Class)-[:IMPLEMENTS]->(interface:Interface)
```

**From**: `Class`, `ModuleImplementation`
**To**: `Interface`, `ModuleInterface`
**Properties**: None
**Semantics**: Interface implementation

---

### 4.4 Override Relationships

#### OVERRIDES

```cypher
(child:Method)-[:OVERRIDES]->(parent:Method)
```

**From**: `Method`
**To**: `Method`
**Properties**: None
**Semantics**: Method overrides parent method

---

### 4.5 Call Relationships

#### CALLS

```cypher
(caller)-[:CALLS]->(callee)
```

**From**: `Function`, `Method`, `Constructor`
**To**: `Function`, `Method`, `Constructor`
**Properties**:
```cypher
{
    confidence: Float,           // 0.0 - 1.0
    resolution_method: String,   // "import"|"type_inference"|"heuristic"
    line_number: Integer,        // Where call occurs
    call_count: Integer          // Frequency (if tracked)
}
```
**Semantics**: Function/method calls another

**Resolution Methods**:
- `"import"`: Resolved via import statements (95% confidence)
- `"type_inference"`: Resolved via type inference (85% confidence)
- `"heuristic"`: Resolved via heuristics (70% confidence)

---

### 4.6 Import Relationships

#### IMPORTS

```cypher
(module:Module)-[:IMPORTS]->(imported:Module)
```

**From**: `Module`
**To**: `Module`
**Properties**:
```cypher
{
    import_type: String,    // "named"|"default"|"wildcard"|"qualified"
    alias: String,          // Local name if aliased
    imported_names: [String]
}
```
**Semantics**: Module imports another module

---

### 4.7 Export Relationships (C++ Specific)

#### EXPORTS

```cypher
(module:Module)-[:EXPORTS]->(entity)
```

**From**: `Module`
**To**: `Function`, `Class`
**Properties**: None
**Semantics**: C++ module exports symbol

---

#### EXPORTS_MODULE

```cypher
(module:Module)-[:EXPORTS_MODULE]->(interface:ModuleInterface)
```

**From**: `Module`
**To**: `ModuleInterface`
**Properties**: None
**Semantics**: C++20 module exports interface

---

#### IMPLEMENTS_MODULE

```cypher
(module:Module)-[:IMPLEMENTS_MODULE]->(impl:ModuleImplementation)
```

**From**: `Module`
**To**: `ModuleImplementation`
**Properties**: None
**Semantics**: C++20 module implements interface

---

### 4.8 Dependency Relationships

#### DEPENDS_ON_EXTERNAL

```cypher
(project:Project)-[:DEPENDS_ON_EXTERNAL]->(package:ExternalPackage)
```

**From**: `Project`
**To**: `ExternalPackage`
**Properties**:
```cypher
{
    version: String,        // "1.2.3"
    version_spec: String,   // "^1.2.0"
    dependency_type: String // "runtime"|"dev"|"peer"
}
```
**Semantics**: Project depends on external package

---

### 4.9 Business Context Relationships

#### BELONGS_TO_FEATURE

```cypher
(entity)-[:BELONGS_TO_FEATURE]->(feature:Feature)
```

**From**: `Class`, `Interface`, `Enum`, `Function`, `Method`, `Module`
**To**: `Feature`
**Properties**:
```cypher
{
    confidence: Float,           // 0.0 - 1.0 (how confident is the assignment)
    assignment_method: String,   // "manual"|"pattern"|"llm"|"inherited"
    assigned_at: Integer,        // Unix timestamp
    assigned_by: String          // "user"|"system"|"enrichment"
}
```
**Semantics**: Code entity belongs to a business feature

**Assignment Methods**:
- `"manual"`: Explicitly assigned by user (100% confidence)
- `"pattern"`: Auto-assigned via package pattern matching (90% confidence)
- `"llm"`: Assigned by LLM during enrichment (70-95% confidence)
- `"inherited"`: Inherited from parent class/module (85% confidence)

**Example:**
```cypher
// Manual assignment
MATCH (c:Class {qualified_name: "com.example.auth.UserService"})
MATCH (f:Feature {code: "USER_AUTH"})
MERGE (c)-[:BELONGS_TO_FEATURE {
    confidence: 1.0,
    assignment_method: "manual",
    assigned_at: 1701432000,
    assigned_by: "user"
}]->(f)

// LLM-based assignment
MATCH (c:Class {qualified_name: "com.example.payment.StripeClient"})
MATCH (f:Feature {code: "PAYMENT"})
MERGE (c)-[:BELONGS_TO_FEATURE {
    confidence: 0.92,
    assignment_method: "llm",
    assigned_at: 1701432000,
    assigned_by: "enrichment"
}]->(f)
```

#### HAS_FEATURE

```cypher
(project:Project)-[:HAS_FEATURE]->(feature:Feature)
```

**From**: `Project`
**To**: `Feature`
**Properties**:
```cypher
{
    display_order: Integer       // For UI ordering
}
```
**Semantics**: Project defines a business feature

---

## 5. INDEXING STRATEGY

### 5.1 Primary Indexes

```cypher
// Unique constraint indexes (automatic)
CREATE CONSTRAINT ON (n:Project) ASSERT n.name IS UNIQUE;
CREATE CONSTRAINT ON (n:Package) ASSERT n.qualified_name IS UNIQUE;
CREATE CONSTRAINT ON (n:Folder) ASSERT n.path IS UNIQUE;
CREATE CONSTRAINT ON (n:File) ASSERT n.path IS UNIQUE;
CREATE CONSTRAINT ON (n:Module) ASSERT n.qualified_name IS UNIQUE;
CREATE CONSTRAINT ON (n:Class) ASSERT n.qualified_name IS UNIQUE;
CREATE CONSTRAINT ON (n:Interface) ASSERT n.qualified_name IS UNIQUE;
CREATE CONSTRAINT ON (n:Enum) ASSERT n.qualified_name IS UNIQUE;
CREATE CONSTRAINT ON (n:Function) ASSERT n.qualified_name IS UNIQUE;
CREATE CONSTRAINT ON (n:Method) ASSERT n.qualified_name IS UNIQUE;
CREATE CONSTRAINT ON (n:Constructor) ASSERT n.qualified_name IS UNIQUE;
CREATE CONSTRAINT ON (n:ExternalPackage) ASSERT n.name IS UNIQUE;
CREATE CONSTRAINT ON (n:Feature) ASSERT (n.tenant_id, n.code) IS UNIQUE;
```

### 5.2 Secondary Indexes

```cypher
// Composite indexes for common queries
CREATE INDEX FOR (n:Class) ON (n.tenant_id, n.language);
CREATE INDEX FOR (n:Function) ON (n.tenant_id, n.language);
CREATE INDEX FOR (n:Method) ON (n.tenant_id, n.language);

// File path indexes
CREATE INDEX FOR (n:Class) ON (n.file_path);
CREATE INDEX FOR (n:Function) ON (n.file_path);

// Name search indexes
CREATE INDEX FOR (n:Class) ON (n.name);
CREATE INDEX FOR (n:Function) ON (n.name);
CREATE INDEX FOR (n:Method) ON (n.name);

// Feature indexes
CREATE INDEX FOR (n:Feature) ON (n.tenant_id);
CREATE INDEX FOR (n:Feature) ON (n.tenant_id, n.criticality);
```

### 5.3 Full-Text Indexes (Optional)

```cypher
// For semantic search
CALL db.index.fulltext.createNodeIndex(
    'code_entities',
    ['Class', 'Function', 'Method'],
    ['name', 'qualified_name', 'docstring']
);
```

---

## 6. MULTI-TENANCY

### 6.1 Isolation Strategy

Each tenant has:
1. **Dedicated FalkorDB graph**: `graph_{tenant_uuid}`
2. **Tenant metadata in Redis**: `tenant:{tenant_uuid}`
3. **All nodes tagged**: `tenant_id` property

### 6.2 Tenant Metadata

Stored in Redis (not in graph):

```json
{
    "id": "550e8400-e29b-41d4-a716-446655440000",
    "name": "MyProject",
    "graph_name": "graph_550e8400e29b41d4a716446655440000",
    "project_path": "/home/user/projects/myproject",
    "created_at": 1701432000,
    "settings": {
        "languages": ["java", "python"],
        "batch_size": 1000,
        "max_file_size_mb": 10,
        "enable_realtime": true
    }
}
```

### 6.3 Graph Naming Convention

```
graph_{tenant_id_without_hyphens}
```

Example:
- Tenant ID: `550e8400-e29b-41d4-a716-446655440000`
- Graph name: `graph_550e8400e29b41d4a716446655440000`

---

## 7. COMMON QUERY PATTERNS

### 7.1 Find All Callers of a Function

```cypher
MATCH (caller)-[c:CALLS]->(callee:Function)
WHERE callee.qualified_name = $function_qn
  AND callee.tenant_id = $tenant_id
RETURN caller, c
ORDER BY c.confidence DESC
```

### 7.2 Find Class Inheritance Hierarchy

```cypher
MATCH path = (child:Class)-[:INHERITS*]->(parent:Class)
WHERE child.qualified_name = $class_qn
  AND child.tenant_id = $tenant_id
RETURN nodes(path)
```

### 7.3 Find All Methods in a Class

```cypher
MATCH (class:Class)-[:DEFINES_METHOD]->(method:Method)
WHERE class.qualified_name = $class_qn
  AND class.tenant_id = $tenant_id
RETURN method
ORDER BY method.start_line
```

### 7.4 Find Module Dependencies

```cypher
MATCH (module:Module)-[:IMPORTS]->(imported:Module)
WHERE module.qualified_name = $module_qn
  AND module.tenant_id = $tenant_id
RETURN imported, imported.file_path
```

### 7.5 Find Circular Dependencies

```cypher
MATCH path = (m1:Module)-[:IMPORTS*2..]->(m1)
WHERE m1.tenant_id = $tenant_id
RETURN [node IN nodes(path) | node.qualified_name] as cycle
LIMIT 100
```

### 7.6 Find Overridden Methods

```cypher
MATCH (child:Method)-[:OVERRIDES]->(parent:Method)
WHERE child.tenant_id = $tenant_id
RETURN child, parent
```

### 7.7 Find External Dependencies

```cypher
MATCH (project:Project)-[d:DEPENDS_ON_EXTERNAL]->(pkg:ExternalPackage)
WHERE project.name = $project_name
RETURN pkg.name, d.version, d.dependency_type
```

### 7.8 Find All Classes in a Feature

```cypher
MATCH (c:Class)-[r:BELONGS_TO_FEATURE]->(f:Feature)
WHERE f.code = $feature_code
  AND f.tenant_id = $tenant_id
RETURN c, r.confidence, r.assignment_method
ORDER BY r.confidence DESC
```

### 7.9 Find Feature Distribution (Code Clustering Analysis)

```cypher
MATCH (f:Feature)<-[r:BELONGS_TO_FEATURE]-(entity)
WHERE f.tenant_id = $tenant_id
RETURN f.code, f.name,
       count(entity) AS entity_count,
       avg(r.confidence) AS avg_confidence,
       collect(DISTINCT labels(entity)) AS entity_types
ORDER BY entity_count DESC
```

### 7.10 Find Unassigned Classes (No Feature)

```cypher
MATCH (c:Class)
WHERE c.tenant_id = $tenant_id
  AND NOT (c)-[:BELONGS_TO_FEATURE]->(:Feature)
RETURN c.qualified_name, c.name, c.file_path
ORDER BY c.file_path
```

### 7.11 Find Cross-Feature Dependencies

```cypher
MATCH (c1:Class)-[:BELONGS_TO_FEATURE]->(f1:Feature),
      (c2:Class)-[:BELONGS_TO_FEATURE]->(f2:Feature),
      (m1:Method)<-[:DEFINES_METHOD]-(c1),
      (m2:Method)<-[:DEFINES_METHOD]-(c2),
      (m1)-[:CALLS]->(m2)
WHERE f1 <> f2
  AND f1.tenant_id = $tenant_id
RETURN f1.code AS from_feature, f2.code AS to_feature,
       count(*) AS call_count
ORDER BY call_count DESC
```

---

## 8. PERFORMANCE CONSIDERATIONS

### 8.1 Query Optimization

**DO**:
- ✅ Use labels in MATCH clauses: `MATCH (c:Class)` not `MATCH (c)`
- ✅ Filter on indexed properties first
- ✅ Use parameterized queries
- ✅ Limit result sets with `LIMIT`

**DON'T**:
- ❌ Avoid `MATCH (n)` without labels
- ❌ Don't filter on non-indexed properties first
- ❌ Avoid unbounded variable-length paths

### 8.2 Batch Operations

```cypher
// Good: Batch insert with UNWIND
UNWIND $nodes AS node
MERGE (n:Class {qualified_name: node.qualified_name, tenant_id: $tenant_id})
SET n += node

// Bad: Individual inserts
// Multiple CREATE statements
```

### 8.3 Index Usage Verification

```cypher
// Check if index is used
EXPLAIN
MATCH (c:Class {qualified_name: $qn, tenant_id: $tenant_id})
RETURN c
```

---

## 9. SCHEMA EVOLUTION

### 9.1 Adding New Node Labels

When adding a new node type (e.g., `Trait` for Rust):

1. Define in schema spec
2. Add unique constraint
3. Update query patterns
4. Add to migration tool
5. Update documentation

### 9.2 Adding Properties

New properties can be added without migration:

```cypher
// Add new property to existing nodes
MATCH (n:Class)
WHERE n.tenant_id = $tenant_id
SET n.new_property = $default_value
```

### 9.3 Versioning

Schema version is tracked per tenant:

```cypher
// Tenant metadata includes schema_version
{
    "schema_version": "2.0",
    "migrated_at": 1701432000
}
```

---

## 10. EXAMPLES

### 10.1 Complete Java Class Example

```cypher
// Class node
CREATE (c:Class {
    tenant_id: "550e8400-e29b-41d4-a716-446655440000",
    qualified_name: "com.example.UserService",
    name: "UserService",
    file_path: "src/main/java/com/example/UserService.java",
    start_line: 10,
    end_line: 50,
    language: "java",
    metadata: '{"language":"java","data":{"package":"com.example","annotations":[{"name":"Service"}]}}',
    indexed_at: 1701432000,
    modified_at: 1701432000
})

// Method node
CREATE (m:Method {
    tenant_id: "550e8400-e29b-41d4-a716-446655440000",
    qualified_name: "com.example.UserService.findById",
    name: "findById",
    file_path: "src/main/java/com/example/UserService.java",
    start_line: 15,
    end_line: 20,
    language: "java",
    signature: "public User findById(Long id)",
    parameters_json: '[{"name":"id","type":"Long"}]',
    return_type: "User",
    modifiers: ["public"],
    indexed_at: 1701432000,
    modified_at: 1701432000
})

// Relationship
CREATE (c)-[:DEFINES_METHOD {access: "public"}]->(m)
```

### 10.2 Complete Python Function Example

```cypher
CREATE (f:Function {
    tenant_id: "550e8400-e29b-41d4-a716-446655440000",
    qualified_name: "myapp.services.user.create_user",
    name: "create_user",
    file_path: "myapp/services/user.py",
    start_line: 25,
    end_line: 35,
    language: "python",
    signature: "def create_user(name: str, email: str) -> User",
    parameters_json: '[{"name":"name","type":"str"},{"name":"email","type":"str"}]',
    return_type: "User",
    decorators: ["@cached"],
    metadata: '{"language":"python","data":{"is_async":false,"type_hints":{"return_type":"User"}}}',
    indexed_at: 1701432000,
    modified_at: 1701432000
})
```

---

## 11. VALIDATION RULES

### 11.1 Node Validation

- ✅ `tenant_id` must be valid UUID
- ✅ `qualified_name` must be unique per tenant
- ✅ Code entities must have `file_path`, `start_line`, `end_line`, `language`
- ✅ `language` must be one of supported languages
- ✅ Timestamps must be Unix epoch integers

### 11.2 Relationship Validation

- ✅ `CALLS` relationships must have `confidence` (0.0-1.0)
- ✅ Both nodes must belong to same tenant
- ✅ Structural relationships must respect hierarchy
- ✅ No circular `INHERITS` relationships (except for special cases)

---

## 12. REFERENCES

- [FalkorDB Documentation](https://docs.falkordb.com/)
- [Cypher Query Language](https://neo4j.com/docs/cypher-manual/current/)
- [RUST_MIGRATION_SPEC.md](./RUST_MIGRATION_SPEC.md)
- [MULTI_TENANT_ARCHITECTURE_SPEC.md](./MULTI_TENANT_ARCHITECTURE_SPEC.md)
