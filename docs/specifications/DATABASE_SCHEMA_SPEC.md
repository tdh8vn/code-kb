# Database Schema Specification

**Version**: 2.2
**Date**: 2025-12-09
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

## 12. MYSQL SCHEMA FOR LLM CONFIGURATION

### 12.1 Supported LLM Providers

The system supports multiple LLM providers. Users can configure API keys for each provider and select different providers/models for different tasks.

**Supported Providers:**
| Provider | ID | Description | API Key Required |
|----------|-----|-------------|------------------|
| OpenRouter | `openrouter` | Unified gateway to 100+ models | Yes |
| Google | `google` | Gemini models (2.0 Flash, Pro, etc.) | Yes |
| OpenAI | `openai` | GPT-4o, GPT-4o-mini, o1, etc. | Yes |
| Anthropic | `anthropic` | Claude 3.5 Sonnet, Claude 3 Opus, etc. | Yes |
| Ollama | `ollama` | Local models (Llama, Mistral, etc.) | No (self-hosted) |
| Azure OpenAI | `azure_openai` | Azure-hosted OpenAI models | Yes |

### 12.2 User LLM Provider Configuration

Table to store user's API keys for each LLM provider.

```sql
CREATE TABLE user_llm_providers (
    id CHAR(36) PRIMARY KEY,
    user_id CHAR(36) NOT NULL,

    -- Provider identification
    provider ENUM(
        'openrouter',     -- OpenRouter.ai (unified gateway)
        'google',         -- Google AI (Gemini)
        'openai',         -- OpenAI
        'anthropic',      -- Anthropic (Claude)
        'ollama',         -- Ollama (local)
        'azure_openai'    -- Azure OpenAI
    ) NOT NULL,

    -- Encrypted API key (NULL for Ollama if self-hosted)
    api_key_encrypted VARBINARY(512),              -- AES-256-GCM encrypted
    api_key_hash VARCHAR(64),                      -- SHA-256 hash for lookup

    -- Provider-specific configuration
    base_url VARCHAR(255) DEFAULT NULL,            -- Custom endpoint (e.g., Ollama: http://localhost:11434)
    organization_id VARCHAR(100) DEFAULT NULL,     -- For OpenAI/Azure
    project_id VARCHAR(100) DEFAULT NULL,          -- For Google Cloud

    -- Key metadata
    key_name VARCHAR(100) NOT NULL DEFAULT 'Default',

    -- Usage tracking
    last_used_at TIMESTAMP NULL,
    total_requests INT DEFAULT 0,
    total_cost_usd DECIMAL(12,4) DEFAULT 0.0000,

    -- Status
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    is_default BOOLEAN NOT NULL DEFAULT FALSE,     -- Default provider for this user

    -- Timestamps
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,

    -- Constraints
    FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE,
    UNIQUE INDEX idx_user_provider_name (user_id, provider, key_name),
    INDEX idx_user_default (user_id, is_default),
    INDEX idx_key_hash (api_key_hash)
);
```

### 12.3 Task Model Configuration (Per-Project)

Table to store per-task LLM model configurations for each project.

```sql
CREATE TABLE task_model_configs (
    id CHAR(36) PRIMARY KEY,
    project_id CHAR(36) NOT NULL,

    -- Task type identification
    task_type ENUM(
        'enrichment_class',       -- Class enrichment
        'enrichment_method',      -- Method enrichment
        'enrichment_module',      -- Module enrichment
        'cypher_generation',      -- NL to Cypher query
        'system_prompt_generation', -- Auto-generate system prompt
        'feature_suggestion',     -- AI feature suggestion
        'rule_suggestion'         -- AI enrichment rule suggestion
    ) NOT NULL,

    -- Provider and model configuration
    provider ENUM(
        'openrouter',
        'google',
        'openai',
        'anthropic',
        'ollama',
        'azure_openai'
    ) NOT NULL,

    -- Model ID (format depends on provider)
    -- OpenRouter: "openai/gpt-4o", "anthropic/claude-3.5-sonnet"
    -- Google: "gemini-2.0-flash", "gemini-1.5-pro"
    -- OpenAI: "gpt-4o", "gpt-4o-mini", "o1-preview"
    -- Anthropic: "claude-3-5-sonnet-20241022", "claude-3-opus-20240229"
    -- Ollama: "llama3.1:70b", "mistral:7b"
    model_id VARCHAR(100) NOT NULL,

    -- Fallback configuration (optional)
    fallback_provider ENUM(
        'openrouter', 'google', 'openai', 'anthropic', 'ollama', 'azure_openai'
    ) DEFAULT NULL,
    fallback_model_id VARCHAR(100) DEFAULT NULL,

    -- Generation parameters
    temperature DECIMAL(3,2) DEFAULT 0.10,               -- 0.00 - 2.00
    max_tokens INT DEFAULT 4096,
    top_p DECIMAL(3,2) DEFAULT 0.95,
    frequency_penalty DECIMAL(3,2) DEFAULT 0.00,
    presence_penalty DECIMAL(3,2) DEFAULT 0.00,

    -- Cost control
    max_cost_per_request DECIMAL(10,4) DEFAULT NULL,     -- Max cost per single request (USD)

    -- Status
    is_active BOOLEAN NOT NULL DEFAULT TRUE,

    -- Timestamps
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,

    -- Constraints
    FOREIGN KEY (project_id) REFERENCES projects(id) ON DELETE CASCADE,
    UNIQUE INDEX idx_project_task (project_id, task_type),
    INDEX idx_project_active (project_id, is_active)
);
```

### 12.4 Global LLM Configuration (System-wide defaults)

```sql
CREATE TABLE global_llm_configs (
    id CHAR(36) PRIMARY KEY,

    -- Task type (system-wide default)
    task_type VARCHAR(50) NOT NULL UNIQUE,

    -- Default provider and model
    default_provider ENUM(
        'openrouter', 'google', 'openai', 'anthropic', 'ollama', 'azure_openai'
    ) NOT NULL DEFAULT 'openrouter',
    default_model_id VARCHAR(100) NOT NULL,

    -- Default fallback
    default_fallback_provider ENUM(
        'openrouter', 'google', 'openai', 'anthropic', 'ollama', 'azure_openai'
    ) DEFAULT NULL,
    default_fallback_model_id VARCHAR(100) DEFAULT NULL,

    -- Default generation parameters
    default_temperature DECIMAL(3,2) DEFAULT 0.10,
    default_max_tokens INT DEFAULT 4096,
    default_top_p DECIMAL(3,2) DEFAULT 0.95,

    -- Cost limits
    max_cost_per_request DECIMAL(10,4) DEFAULT NULL,

    -- Timestamps
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP
);

-- Insert default configurations (using OpenRouter as default gateway)
INSERT INTO global_llm_configs (id, task_type, default_provider, default_model_id, default_fallback_provider, default_fallback_model_id, default_temperature) VALUES
    (UUID(), 'enrichment_class', 'openrouter', 'anthropic/claude-3.5-sonnet', 'openrouter', 'openai/gpt-4o-mini', 0.10),
    (UUID(), 'enrichment_method', 'openrouter', 'openai/gpt-4o-mini', 'openrouter', 'google/gemini-2.0-flash', 0.10),
    (UUID(), 'enrichment_module', 'openrouter', 'anthropic/claude-3.5-sonnet', 'openrouter', 'openai/gpt-4o-mini', 0.10),
    (UUID(), 'cypher_generation', 'openrouter', 'openai/gpt-4o', 'openrouter', 'anthropic/claude-3.5-sonnet', 0.05),
    (UUID(), 'system_prompt_generation', 'openrouter', 'anthropic/claude-3.5-sonnet', 'openrouter', 'openai/gpt-4o', 0.30),
    (UUID(), 'feature_suggestion', 'openrouter', 'openai/gpt-4o-mini', 'openrouter', 'google/gemini-2.0-flash', 0.20),
    (UUID(), 'rule_suggestion', 'openrouter', 'openai/gpt-4o-mini', 'openrouter', 'google/gemini-2.0-flash', 0.20);
```

### 12.5 Available Models Registry

```sql
CREATE TABLE available_models (
    id CHAR(36) PRIMARY KEY,

    -- Provider and model identification
    provider ENUM(
        'openrouter', 'google', 'openai', 'anthropic', 'ollama', 'azure_openai'
    ) NOT NULL,
    model_id VARCHAR(100) NOT NULL,
    display_name VARCHAR(150) NOT NULL,

    -- Model capabilities
    context_length INT NOT NULL,                         -- Max context window
    supports_json_mode BOOLEAN DEFAULT FALSE,
    supports_function_calling BOOLEAN DEFAULT FALSE,
    supports_vision BOOLEAN DEFAULT FALSE,

    -- Pricing (per 1M tokens, USD)
    input_price_per_1m DECIMAL(10,4) DEFAULT NULL,
    output_price_per_1m DECIMAL(10,4) DEFAULT NULL,

    -- Recommended use cases
    recommended_for JSON DEFAULT NULL,                   -- ["enrichment_class", "cypher_generation"]

    -- Status
    is_active BOOLEAN NOT NULL DEFAULT TRUE,

    -- Timestamps
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,

    -- Constraints
    UNIQUE INDEX idx_provider_model (provider, model_id),
    INDEX idx_provider_active (provider, is_active)
);

-- ============================================================================
-- COMPREHENSIVE MODEL REGISTRY (Updated: Dec 2025)
-- Sources: OpenRouter API (https://openrouter.ai/api/v1/models), Provider APIs
-- Total Models: 120+ models across 6 providers (OpenRouter, Google, OpenAI, Anthropic, Ollama)
-- Key Updates: Claude 4.x, GPT-4.1, o3, Gemini 3 Pro, Llama 4, DeepSeek V3.2, Qwen3, Grok 4
-- ============================================================================

INSERT INTO available_models (id, provider, model_id, display_name, context_length, supports_json_mode, supports_function_calling, supports_vision, input_price_per_1m, output_price_per_1m, recommended_for) VALUES

    -- =========================================================================
    -- OPENROUTER MODELS (Unified Gateway - 150+ models)
    -- Format: "provider/model-name"
    -- Source: OpenRouter API (https://openrouter.ai/api/v1/models) - Dec 2025
    -- =========================================================================

    -- Anthropic Models (via OpenRouter) - Updated Dec 2025
    (UUID(), 'openrouter', 'anthropic/claude-sonnet-4.5', 'Claude Sonnet 4.5', 1000000, TRUE, TRUE, TRUE, 3.00, 15.00, '["enrichment_class", "enrichment_module", "system_prompt_generation"]'),
    (UUID(), 'openrouter', 'anthropic/claude-sonnet-4', 'Claude Sonnet 4', 1000000, TRUE, TRUE, TRUE, 3.00, 15.00, '["enrichment_class", "enrichment_module", "system_prompt_generation"]'),
    (UUID(), 'openrouter', 'anthropic/claude-opus-4.5', 'Claude Opus 4.5', 200000, TRUE, TRUE, TRUE, 5.00, 25.00, '["enrichment_class", "enrichment_module"]'),
    (UUID(), 'openrouter', 'anthropic/claude-opus-4.1', 'Claude Opus 4.1', 200000, TRUE, TRUE, TRUE, 15.00, 75.00, '["enrichment_class"]'),
    (UUID(), 'openrouter', 'anthropic/claude-opus-4', 'Claude Opus 4', 200000, TRUE, TRUE, TRUE, 15.00, 75.00, '["enrichment_class"]'),
    (UUID(), 'openrouter', 'anthropic/claude-3.7-sonnet', 'Claude 3.7 Sonnet', 200000, TRUE, TRUE, TRUE, 3.00, 15.00, '["enrichment_class", "cypher_generation"]'),
    (UUID(), 'openrouter', 'anthropic/claude-3.7-sonnet:thinking', 'Claude 3.7 Sonnet (Thinking)', 200000, TRUE, TRUE, TRUE, 3.00, 15.00, '["enrichment_class"]'),
    (UUID(), 'openrouter', 'anthropic/claude-3.5-sonnet', 'Claude 3.5 Sonnet', 200000, TRUE, TRUE, TRUE, 6.00, 30.00, '["enrichment_class", "enrichment_module"]'),
    (UUID(), 'openrouter', 'anthropic/claude-3-opus', 'Claude 3 Opus', 200000, TRUE, TRUE, TRUE, 15.00, 75.00, '["enrichment_class"]'),
    (UUID(), 'openrouter', 'anthropic/claude-haiku-4.5', 'Claude Haiku 4.5', 200000, TRUE, TRUE, TRUE, 1.00, 5.00, '["enrichment_method", "feature_suggestion"]'),
    (UUID(), 'openrouter', 'anthropic/claude-3.5-haiku', 'Claude 3.5 Haiku', 200000, TRUE, TRUE, FALSE, 0.80, 4.00, '["enrichment_method", "feature_suggestion"]'),
    (UUID(), 'openrouter', 'anthropic/claude-3-haiku', 'Claude 3 Haiku', 200000, TRUE, TRUE, TRUE, 0.25, 1.25, '["enrichment_method", "rule_suggestion"]'),

    -- OpenAI Models (via OpenRouter) - Updated Dec 2025
    (UUID(), 'openrouter', 'openai/gpt-4.1', 'GPT-4.1', 1047576, TRUE, TRUE, TRUE, 2.00, 8.00, '["cypher_generation", "enrichment_class"]'),
    (UUID(), 'openrouter', 'openai/gpt-4.1-mini', 'GPT-4.1 Mini', 1047576, TRUE, TRUE, TRUE, 0.40, 1.60, '["enrichment_method", "feature_suggestion"]'),
    (UUID(), 'openrouter', 'openai/gpt-4.1-nano', 'GPT-4.1 Nano', 1047576, TRUE, TRUE, TRUE, 0.10, 0.40, '["rule_suggestion"]'),
    (UUID(), 'openrouter', 'openai/gpt-4o', 'GPT-4o', 128000, TRUE, TRUE, TRUE, 2.50, 10.00, '["cypher_generation", "enrichment_class"]'),
    (UUID(), 'openrouter', 'openai/gpt-4o-2024-11-20', 'GPT-4o (Nov 2024)', 128000, TRUE, TRUE, TRUE, 2.50, 10.00, '["cypher_generation"]'),
    (UUID(), 'openrouter', 'openai/gpt-4o-mini', 'GPT-4o Mini', 128000, TRUE, TRUE, TRUE, 0.15, 0.60, '["enrichment_method", "feature_suggestion", "rule_suggestion"]'),
    (UUID(), 'openrouter', 'openai/o3', 'o3', 200000, TRUE, TRUE, TRUE, 2.00, 8.00, '["enrichment_class", "cypher_generation"]'),
    (UUID(), 'openrouter', 'openai/o3-pro', 'o3 Pro', 200000, TRUE, TRUE, TRUE, 20.00, 80.00, '["enrichment_class"]'),
    (UUID(), 'openrouter', 'openai/o3-mini', 'o3 Mini', 200000, TRUE, TRUE, FALSE, 1.10, 4.40, '["cypher_generation", "enrichment_method"]'),
    (UUID(), 'openrouter', 'openai/o3-mini-high', 'o3 Mini High', 200000, TRUE, TRUE, FALSE, 1.10, 4.40, '["cypher_generation"]'),
    (UUID(), 'openrouter', 'openai/o1', 'o1', 200000, TRUE, TRUE, TRUE, 15.00, 60.00, '["enrichment_class", "cypher_generation"]'),
    (UUID(), 'openrouter', 'openai/o1-pro', 'o1 Pro', 200000, TRUE, TRUE, TRUE, 150.00, 600.00, '["enrichment_class"]'),
    (UUID(), 'openrouter', 'openai/gpt-4-turbo', 'GPT-4 Turbo', 128000, TRUE, TRUE, TRUE, 10.00, 30.00, '["enrichment_class"]'),
    (UUID(), 'openrouter', 'openai/gpt-4', 'GPT-4', 8191, TRUE, TRUE, TRUE, 30.00, 60.00, '["enrichment_class"]'),

    -- Google Models (via OpenRouter) - Updated Dec 2025
    (UUID(), 'openrouter', 'google/gemini-3-pro-preview', 'Gemini 3 Pro Preview', 1048576, TRUE, TRUE, TRUE, 2.00, 12.00, '["enrichment_class", "cypher_generation"]'),
    (UUID(), 'openrouter', 'google/gemini-2.5-pro', 'Gemini 2.5 Pro', 1048576, TRUE, TRUE, TRUE, 1.25, 10.00, '["enrichment_class", "cypher_generation"]'),
    (UUID(), 'openrouter', 'google/gemini-2.5-pro-preview', 'Gemini 2.5 Pro Preview', 1048576, TRUE, TRUE, TRUE, 1.25, 10.00, '["enrichment_class"]'),
    (UUID(), 'openrouter', 'google/gemini-2.5-flash', 'Gemini 2.5 Flash', 1048576, TRUE, TRUE, TRUE, 0.30, 2.50, '["enrichment_method", "feature_suggestion"]'),
    (UUID(), 'openrouter', 'google/gemini-2.5-flash-lite', 'Gemini 2.5 Flash Lite', 1048576, TRUE, TRUE, TRUE, 0.10, 0.40, '["rule_suggestion"]'),
    (UUID(), 'openrouter', 'google/gemini-2.0-flash-001', 'Gemini 2.0 Flash', 1048576, TRUE, TRUE, TRUE, 0.10, 0.40, '["enrichment_method"]'),
    (UUID(), 'openrouter', 'google/gemini-2.0-flash-lite-001', 'Gemini 2.0 Flash Lite', 1048576, TRUE, TRUE, TRUE, 0.075, 0.30, '["rule_suggestion"]'),
    (UUID(), 'openrouter', 'google/gemini-2.0-flash-exp:free', 'Gemini 2.0 Flash (Free)', 1048576, TRUE, TRUE, TRUE, 0.00, 0.00, '["enrichment_method"]'),

    -- Meta Llama Models (via OpenRouter) - Updated Dec 2025
    (UUID(), 'openrouter', 'meta-llama/llama-4-maverick', 'Llama 4 Maverick', 1048576, TRUE, TRUE, TRUE, 0.136, 0.68, '["enrichment_method", "cypher_generation"]'),
    (UUID(), 'openrouter', 'meta-llama/llama-4-scout', 'Llama 4 Scout', 327680, TRUE, TRUE, TRUE, 0.08, 0.30, '["enrichment_method"]'),
    (UUID(), 'openrouter', 'meta-llama/llama-3.3-70b-instruct', 'Llama 3.3 70B Instruct', 131072, TRUE, TRUE, FALSE, 0.108, 0.32, '["enrichment_method", "cypher_generation"]'),
    (UUID(), 'openrouter', 'meta-llama/llama-3.3-70b-instruct:free', 'Llama 3.3 70B (Free)', 131072, TRUE, TRUE, FALSE, 0.00, 0.00, '["enrichment_method"]'),
    (UUID(), 'openrouter', 'meta-llama/llama-3.1-405b-instruct', 'Llama 3.1 405B Instruct', 130815, TRUE, TRUE, FALSE, 3.50, 3.50, '["enrichment_class"]'),
    (UUID(), 'openrouter', 'meta-llama/llama-3.1-70b-instruct', 'Llama 3.1 70B Instruct', 131072, TRUE, TRUE, FALSE, 0.40, 0.40, '["enrichment_method"]'),
    (UUID(), 'openrouter', 'meta-llama/llama-3.1-8b-instruct', 'Llama 3.1 8B Instruct', 131072, TRUE, TRUE, FALSE, 0.02, 0.03, '["feature_suggestion", "rule_suggestion"]'),
    (UUID(), 'openrouter', 'meta-llama/llama-3.2-90b-vision-instruct', 'Llama 3.2 90B Vision', 32768, TRUE, TRUE, TRUE, 0.35, 0.40, '["enrichment_class"]'),
    (UUID(), 'openrouter', 'meta-llama/llama-3.2-11b-vision-instruct', 'Llama 3.2 11B Vision', 131072, TRUE, TRUE, TRUE, 0.049, 0.049, '["enrichment_method"]'),
    (UUID(), 'openrouter', 'meta-llama/llama-3.2-3b-instruct:free', 'Llama 3.2 3B (Free)', 131072, TRUE, FALSE, FALSE, 0.00, 0.00, '["feature_suggestion"]'),

    -- Mistral Models (via OpenRouter) - Updated Dec 2025
    (UUID(), 'openrouter', 'mistralai/mistral-large-2512', 'Mistral Large 3', 262144, TRUE, TRUE, FALSE, 0.50, 1.50, '["enrichment_class", "cypher_generation"]'),
    (UUID(), 'openrouter', 'mistralai/mistral-large-2411', 'Mistral Large 2411', 131072, TRUE, TRUE, FALSE, 2.00, 6.00, '["enrichment_class"]'),
    (UUID(), 'openrouter', 'mistralai/mistral-medium-3.1', 'Mistral Medium 3.1', 131072, TRUE, TRUE, FALSE, 0.40, 2.00, '["enrichment_method"]'),
    (UUID(), 'openrouter', 'mistralai/mistral-medium-3', 'Mistral Medium 3', 131072, TRUE, TRUE, FALSE, 0.40, 2.00, '["enrichment_method"]'),
    (UUID(), 'openrouter', 'mistralai/mistral-small-3.2-24b-instruct', 'Mistral Small 3.2 24B', 131072, TRUE, TRUE, TRUE, 0.06, 0.18, '["enrichment_method"]'),
    (UUID(), 'openrouter', 'mistralai/mistral-small-3.1-24b-instruct', 'Mistral Small 3.1 24B', 131072, TRUE, TRUE, TRUE, 0.03, 0.11, '["enrichment_method"]'),
    (UUID(), 'openrouter', 'mistralai/mistral-small-3.1-24b-instruct:free', 'Mistral Small 3.1 24B (Free)', 128000, TRUE, TRUE, TRUE, 0.00, 0.00, '["enrichment_method"]'),
    (UUID(), 'openrouter', 'mistralai/codestral-2508', 'Codestral 2508', 256000, TRUE, TRUE, FALSE, 0.30, 0.90, '["cypher_generation"]'),
    (UUID(), 'openrouter', 'mistralai/devstral-medium', 'Devstral Medium', 131072, TRUE, TRUE, FALSE, 0.40, 2.00, '["cypher_generation"]'),
    (UUID(), 'openrouter', 'mistralai/devstral-small', 'Devstral Small', 128000, TRUE, TRUE, FALSE, 0.07, 0.28, '["cypher_generation"]'),
    (UUID(), 'openrouter', 'mistralai/mixtral-8x22b-instruct', 'Mixtral 8x22B Instruct', 65536, TRUE, TRUE, FALSE, 2.00, 6.00, '["enrichment_method"]'),
    (UUID(), 'openrouter', 'mistralai/mixtral-8x7b-instruct', 'Mixtral 8x7B Instruct', 32768, TRUE, FALSE, FALSE, 0.54, 0.54, '["feature_suggestion"]'),
    (UUID(), 'openrouter', 'mistralai/mistral-nemo', 'Mistral Nemo', 131072, TRUE, TRUE, FALSE, 0.02, 0.04, '["feature_suggestion"]'),
    (UUID(), 'openrouter', 'mistralai/mistral-7b-instruct', 'Mistral 7B Instruct', 32768, TRUE, FALSE, FALSE, 0.028, 0.054, '["feature_suggestion"]'),
    (UUID(), 'openrouter', 'mistralai/mistral-7b-instruct:free', 'Mistral 7B (Free)', 32768, TRUE, FALSE, FALSE, 0.00, 0.00, '["rule_suggestion"]'),
    (UUID(), 'openrouter', 'mistralai/pixtral-large-2411', 'Pixtral Large 2411', 131072, TRUE, TRUE, TRUE, 2.00, 6.00, '["enrichment_class"]'),
    (UUID(), 'openrouter', 'mistralai/pixtral-12b', 'Pixtral 12B', 32768, TRUE, TRUE, TRUE, 0.10, 0.10, '["enrichment_method"]'),

    -- DeepSeek Models (via OpenRouter) - Updated Dec 2025
    (UUID(), 'openrouter', 'deepseek/deepseek-v3.2', 'DeepSeek V3.2', 163840, TRUE, TRUE, FALSE, 0.26, 0.39, '["enrichment_method", "cypher_generation"]'),
    (UUID(), 'openrouter', 'deepseek/deepseek-chat-v3.1', 'DeepSeek V3.1', 163840, TRUE, TRUE, FALSE, 0.20, 0.80, '["enrichment_method"]'),
    (UUID(), 'openrouter', 'deepseek/deepseek-v3.1-terminus', 'DeepSeek V3.1 Terminus', 163840, TRUE, TRUE, FALSE, 0.21, 0.79, '["enrichment_method"]'),
    (UUID(), 'openrouter', 'deepseek/deepseek-chat', 'DeepSeek V3', 163840, TRUE, TRUE, FALSE, 0.30, 1.20, '["enrichment_method"]'),
    (UUID(), 'openrouter', 'deepseek/deepseek-r1', 'DeepSeek R1', 163840, TRUE, TRUE, FALSE, 0.30, 1.20, '["enrichment_class", "cypher_generation"]'),
    (UUID(), 'openrouter', 'deepseek/deepseek-r1-0528', 'DeepSeek R1 0528', 163840, TRUE, TRUE, FALSE, 0.40, 1.75, '["enrichment_class"]'),
    (UUID(), 'openrouter', 'deepseek/deepseek-r1-distill-llama-70b', 'DeepSeek R1 Distill 70B', 131072, TRUE, TRUE, FALSE, 0.03, 0.13, '["enrichment_method"]'),
    (UUID(), 'openrouter', 'deepseek/deepseek-r1-distill-qwen-32b', 'DeepSeek R1 Distill Qwen 32B', 64000, TRUE, TRUE, FALSE, 0.24, 0.24, '["enrichment_method"]'),
    (UUID(), 'openrouter', 'deepseek/deepseek-prover-v2', 'DeepSeek Prover V2', 163840, TRUE, FALSE, FALSE, 0.50, 2.18, '["cypher_generation"]'),

    -- Qwen Models (via OpenRouter) - Updated Dec 2025
    (UUID(), 'openrouter', 'qwen/qwen3-coder', 'Qwen3 Coder 480B', 262144, TRUE, TRUE, FALSE, 0.22, 0.95, '["cypher_generation"]'),
    (UUID(), 'openrouter', 'qwen/qwen3-coder:free', 'Qwen3 Coder 480B (Free)', 262000, TRUE, TRUE, FALSE, 0.00, 0.00, '["cypher_generation"]'),
    (UUID(), 'openrouter', 'qwen/qwen3-coder-flash', 'Qwen3 Coder Flash', 128000, TRUE, TRUE, FALSE, 0.30, 1.50, '["cypher_generation"]'),
    (UUID(), 'openrouter', 'qwen/qwen3-coder-plus', 'Qwen3 Coder Plus', 128000, TRUE, TRUE, FALSE, 1.00, 5.00, '["cypher_generation"]'),
    (UUID(), 'openrouter', 'qwen/qwen3-max', 'Qwen3 Max', 256000, TRUE, TRUE, FALSE, 1.20, 6.00, '["enrichment_class"]'),
    (UUID(), 'openrouter', 'qwen/qwen3-235b-a22b', 'Qwen3 235B', 40960, TRUE, TRUE, FALSE, 0.18, 0.54, '["enrichment_class", "enrichment_method"]'),
    (UUID(), 'openrouter', 'qwen/qwen3-235b-a22b:free', 'Qwen3 235B (Free)', 131072, TRUE, TRUE, FALSE, 0.00, 0.00, '["enrichment_method"]'),
    (UUID(), 'openrouter', 'qwen/qwen3-32b', 'Qwen3 32B', 40960, TRUE, TRUE, FALSE, 0.08, 0.24, '["enrichment_method"]'),
    (UUID(), 'openrouter', 'qwen/qwen3-14b', 'Qwen3 14B', 40960, TRUE, TRUE, FALSE, 0.05, 0.22, '["enrichment_method"]'),
    (UUID(), 'openrouter', 'qwen/qwen3-8b', 'Qwen3 8B', 128000, TRUE, TRUE, FALSE, 0.028, 0.11, '["feature_suggestion"]'),
    (UUID(), 'openrouter', 'qwen/qwen3-4b:free', 'Qwen3 4B (Free)', 40960, TRUE, TRUE, FALSE, 0.00, 0.00, '["feature_suggestion"]'),
    (UUID(), 'openrouter', 'qwen/qwen-2.5-72b-instruct', 'Qwen 2.5 72B Instruct', 32768, TRUE, TRUE, FALSE, 0.07, 0.26, '["enrichment_class", "enrichment_method"]'),
    (UUID(), 'openrouter', 'qwen/qwen-2.5-coder-32b-instruct', 'Qwen 2.5 Coder 32B', 32768, TRUE, TRUE, FALSE, 0.03, 0.11, '["cypher_generation"]'),
    (UUID(), 'openrouter', 'qwen/qwen-2.5-7b-instruct', 'Qwen 2.5 7B Instruct', 32768, TRUE, TRUE, FALSE, 0.04, 0.10, '["feature_suggestion", "rule_suggestion"]'),
    (UUID(), 'openrouter', 'qwen/qwq-32b', 'QwQ 32B', 32768, TRUE, FALSE, FALSE, 0.15, 0.40, '["enrichment_method"]'),
    (UUID(), 'openrouter', 'qwen/qwen-plus', 'Qwen Plus', 131072, TRUE, TRUE, FALSE, 0.40, 1.20, '["enrichment_method"]'),
    (UUID(), 'openrouter', 'qwen/qwen-turbo', 'Qwen Turbo', 1000000, TRUE, TRUE, FALSE, 0.05, 0.20, '["feature_suggestion"]'),
    (UUID(), 'openrouter', 'qwen/qwen3-vl-235b-a22b-instruct', 'Qwen3 VL 235B', 262144, TRUE, TRUE, TRUE, 0.20, 1.20, '["enrichment_class"]'),
    (UUID(), 'openrouter', 'qwen/qwen3-vl-30b-a3b-instruct', 'Qwen3 VL 30B', 131072, TRUE, TRUE, TRUE, 0.14, 1.00, '["enrichment_method"]'),

    -- xAI Grok Models (via OpenRouter) - Updated Dec 2025
    (UUID(), 'openrouter', 'x-ai/grok-4', 'Grok 4', 256000, TRUE, TRUE, TRUE, 3.00, 15.00, '["enrichment_class", "cypher_generation"]'),
    (UUID(), 'openrouter', 'x-ai/grok-4-fast', 'Grok 4 Fast', 2000000, TRUE, TRUE, TRUE, 0.20, 0.50, '["enrichment_method"]'),
    (UUID(), 'openrouter', 'x-ai/grok-4.1-fast', 'Grok 4.1 Fast', 2000000, TRUE, TRUE, TRUE, 0.20, 0.50, '["enrichment_method"]'),
    (UUID(), 'openrouter', 'x-ai/grok-code-fast-1', 'Grok Code Fast 1', 256000, TRUE, TRUE, FALSE, 0.20, 1.50, '["cypher_generation"]'),
    (UUID(), 'openrouter', 'x-ai/grok-3', 'Grok 3', 131072, TRUE, TRUE, TRUE, 3.00, 15.00, '["enrichment_class"]'),
    (UUID(), 'openrouter', 'x-ai/grok-3-beta', 'Grok 3 Beta', 131072, TRUE, TRUE, TRUE, 3.00, 15.00, '["enrichment_class"]'),
    (UUID(), 'openrouter', 'x-ai/grok-3-mini', 'Grok 3 Mini', 131072, TRUE, TRUE, TRUE, 0.30, 0.50, '["enrichment_method"]'),
    (UUID(), 'openrouter', 'x-ai/grok-3-mini-beta', 'Grok 3 Mini Beta', 131072, TRUE, TRUE, TRUE, 0.30, 0.50, '["enrichment_method"]'),

    -- Cohere Models (via OpenRouter) - Updated Dec 2025
    (UUID(), 'openrouter', 'cohere/command-a', 'Command A', 256000, TRUE, TRUE, FALSE, 2.50, 10.00, '["enrichment_class"]'),
    (UUID(), 'openrouter', 'cohere/command-r-plus-08-2024', 'Command R+ (Aug 2024)', 128000, TRUE, TRUE, FALSE, 2.50, 10.00, '["enrichment_class"]'),
    (UUID(), 'openrouter', 'cohere/command-r-08-2024', 'Command R (Aug 2024)', 128000, TRUE, TRUE, FALSE, 0.15, 0.60, '["enrichment_method"]'),
    (UUID(), 'openrouter', 'cohere/command-r7b-12-2024', 'Command R7B (Dec 2024)', 128000, TRUE, TRUE, FALSE, 0.0375, 0.15, '["feature_suggestion"]'),

    -- =========================================================================
    -- DIRECT GOOGLE AI MODELS (via Google AI Studio / Vertex AI) - Updated Dec 2025
    -- =========================================================================
    (UUID(), 'google', 'gemini-2.5-pro-preview-05-06', 'Gemini 2.5 Pro Preview', 1048576, TRUE, TRUE, TRUE, 1.25, 10.00, '["enrichment_class", "cypher_generation"]'),
    (UUID(), 'google', 'gemini-2.5-flash-preview-09-2025', 'Gemini 2.5 Flash Preview', 1048576, TRUE, TRUE, TRUE, 0.30, 2.50, '["enrichment_method", "feature_suggestion"]'),
    (UUID(), 'google', 'gemini-2.5-flash-lite-preview-09-2025', 'Gemini 2.5 Flash Lite', 1048576, TRUE, TRUE, TRUE, 0.10, 0.40, '["rule_suggestion"]'),
    (UUID(), 'google', 'gemini-2.0-flash', 'Gemini 2.0 Flash', 1048576, TRUE, TRUE, TRUE, 0.10, 0.40, '["enrichment_method"]'),
    (UUID(), 'google', 'gemini-2.0-flash-lite', 'Gemini 2.0 Flash Lite', 1048576, TRUE, TRUE, TRUE, 0.075, 0.30, '["rule_suggestion"]'),

    -- =========================================================================
    -- DIRECT OPENAI MODELS (via OpenAI API) - Updated Dec 2025
    -- =========================================================================
    (UUID(), 'openai', 'gpt-4.1', 'GPT-4.1', 1047576, TRUE, TRUE, TRUE, 2.00, 8.00, '["cypher_generation", "enrichment_class"]'),
    (UUID(), 'openai', 'gpt-4.1-mini', 'GPT-4.1 Mini', 1047576, TRUE, TRUE, TRUE, 0.40, 1.60, '["enrichment_method", "feature_suggestion"]'),
    (UUID(), 'openai', 'gpt-4.1-nano', 'GPT-4.1 Nano', 1047576, TRUE, TRUE, TRUE, 0.10, 0.40, '["rule_suggestion"]'),
    (UUID(), 'openai', 'gpt-4o', 'GPT-4o', 128000, TRUE, TRUE, TRUE, 2.50, 10.00, '["cypher_generation", "enrichment_class"]'),
    (UUID(), 'openai', 'gpt-4o-mini', 'GPT-4o Mini', 128000, TRUE, TRUE, TRUE, 0.15, 0.60, '["enrichment_method", "feature_suggestion", "rule_suggestion"]'),
    (UUID(), 'openai', 'o3', 'o3', 200000, TRUE, TRUE, TRUE, 2.00, 8.00, '["enrichment_class", "cypher_generation"]'),
    (UUID(), 'openai', 'o3-mini', 'o3 Mini', 200000, TRUE, TRUE, FALSE, 1.10, 4.40, '["cypher_generation"]'),
    (UUID(), 'openai', 'o1', 'o1', 200000, TRUE, TRUE, TRUE, 15.00, 60.00, '["enrichment_class", "cypher_generation"]'),
    (UUID(), 'openai', 'gpt-4-turbo', 'GPT-4 Turbo', 128000, TRUE, TRUE, TRUE, 10.00, 30.00, '["enrichment_class"]'),

    -- =========================================================================
    -- DIRECT ANTHROPIC MODELS (via Anthropic API) - Updated Dec 2025
    -- Model IDs follow Anthropic API format: claude-{version}-{date}
    -- =========================================================================
    (UUID(), 'anthropic', 'claude-sonnet-4-5-20250514', 'Claude Sonnet 4.5', 1000000, TRUE, TRUE, TRUE, 3.00, 15.00, '["enrichment_class", "enrichment_module", "system_prompt_generation"]'),
    (UUID(), 'anthropic', 'claude-sonnet-4-20250514', 'Claude Sonnet 4', 1000000, TRUE, TRUE, TRUE, 3.00, 15.00, '["enrichment_class", "enrichment_module", "system_prompt_generation"]'),
    (UUID(), 'anthropic', 'claude-opus-4-5-20250514', 'Claude Opus 4.5', 200000, TRUE, TRUE, TRUE, 5.00, 25.00, '["enrichment_class", "enrichment_module"]'),
    (UUID(), 'anthropic', 'claude-opus-4-20250514', 'Claude Opus 4', 200000, TRUE, TRUE, TRUE, 15.00, 75.00, '["enrichment_class"]'),
    (UUID(), 'anthropic', 'claude-3-7-sonnet-20250219', 'Claude 3.7 Sonnet', 200000, TRUE, TRUE, TRUE, 3.00, 15.00, '["enrichment_class", "cypher_generation"]'),
    (UUID(), 'anthropic', 'claude-3-5-sonnet-20241022', 'Claude 3.5 Sonnet', 200000, TRUE, TRUE, TRUE, 6.00, 30.00, '["enrichment_class", "enrichment_module"]'),
    (UUID(), 'anthropic', 'claude-3-opus-20240229', 'Claude 3 Opus', 200000, TRUE, TRUE, TRUE, 15.00, 75.00, '["enrichment_class"]'),
    (UUID(), 'anthropic', 'claude-haiku-4-5-20250514', 'Claude Haiku 4.5', 200000, TRUE, TRUE, TRUE, 1.00, 5.00, '["enrichment_method", "feature_suggestion"]'),
    (UUID(), 'anthropic', 'claude-3-5-haiku-20241022', 'Claude 3.5 Haiku', 200000, TRUE, TRUE, FALSE, 0.80, 4.00, '["enrichment_method", "feature_suggestion"]'),
    (UUID(), 'anthropic', 'claude-3-haiku-20240307', 'Claude 3 Haiku', 200000, TRUE, TRUE, TRUE, 0.25, 1.25, '["enrichment_method", "rule_suggestion"]'),

    -- =========================================================================
    -- OLLAMA MODELS (Local/Self-hosted - No cost) - Updated Dec 2025
    -- =========================================================================
    (UUID(), 'ollama', 'llama4:maverick', 'Llama 4 Maverick', 1048576, TRUE, TRUE, TRUE, NULL, NULL, '["enrichment_class", "cypher_generation"]'),
    (UUID(), 'ollama', 'llama4:scout', 'Llama 4 Scout', 327680, TRUE, TRUE, TRUE, NULL, NULL, '["enrichment_method"]'),
    (UUID(), 'ollama', 'llama3.3:70b', 'Llama 3.3 70B', 131072, TRUE, TRUE, FALSE, NULL, NULL, '["enrichment_method", "cypher_generation"]'),
    (UUID(), 'ollama', 'llama3.1:70b', 'Llama 3.1 70B', 131072, TRUE, TRUE, FALSE, NULL, NULL, '["enrichment_method"]'),
    (UUID(), 'ollama', 'llama3.1:8b', 'Llama 3.1 8B', 131072, TRUE, TRUE, FALSE, NULL, NULL, '["feature_suggestion"]'),
    (UUID(), 'ollama', 'llama3.2:3b', 'Llama 3.2 3B', 131072, TRUE, FALSE, FALSE, NULL, NULL, '["rule_suggestion"]'),
    (UUID(), 'ollama', 'qwen3:235b', 'Qwen3 235B', 40960, TRUE, TRUE, FALSE, NULL, NULL, '["enrichment_class"]'),
    (UUID(), 'ollama', 'qwen3-coder:480b', 'Qwen3 Coder 480B', 262144, TRUE, TRUE, FALSE, NULL, NULL, '["cypher_generation"]'),
    (UUID(), 'ollama', 'qwen2.5:72b', 'Qwen 2.5 72B', 32768, TRUE, TRUE, FALSE, NULL, NULL, '["enrichment_class"]'),
    (UUID(), 'ollama', 'qwen2.5:32b', 'Qwen 2.5 32B', 32768, TRUE, TRUE, FALSE, NULL, NULL, '["enrichment_method"]'),
    (UUID(), 'ollama', 'qwen2.5-coder:32b', 'Qwen 2.5 Coder 32B', 32768, TRUE, TRUE, FALSE, NULL, NULL, '["cypher_generation"]'),
    (UUID(), 'ollama', 'qwen2.5-coder:7b', 'Qwen 2.5 Coder 7B', 32768, TRUE, TRUE, FALSE, NULL, NULL, '["cypher_generation"]'),
    (UUID(), 'ollama', 'deepseek-v3:latest', 'DeepSeek V3', 163840, TRUE, TRUE, FALSE, NULL, NULL, '["enrichment_method"]'),
    (UUID(), 'ollama', 'deepseek-r1:70b', 'DeepSeek R1 70B', 163840, TRUE, TRUE, FALSE, NULL, NULL, '["enrichment_class"]'),
    (UUID(), 'ollama', 'deepseek-r1:32b', 'DeepSeek R1 32B', 64000, TRUE, TRUE, FALSE, NULL, NULL, '["enrichment_method"]'),
    (UUID(), 'ollama', 'mistral-large:latest', 'Mistral Large 3', 262144, TRUE, TRUE, FALSE, NULL, NULL, '["enrichment_class"]'),
    (UUID(), 'ollama', 'mistral-small:latest', 'Mistral Small 3.2', 131072, TRUE, TRUE, TRUE, NULL, NULL, '["enrichment_method"]'),
    (UUID(), 'ollama', 'mistral-nemo:latest', 'Mistral Nemo', 131072, TRUE, TRUE, FALSE, NULL, NULL, '["feature_suggestion"]'),
    (UUID(), 'ollama', 'codestral:latest', 'Codestral 2508', 256000, TRUE, TRUE, FALSE, NULL, NULL, '["cypher_generation"]'),
    (UUID(), 'ollama', 'mixtral:8x22b', 'Mixtral 8x22B', 65536, TRUE, TRUE, FALSE, NULL, NULL, '["enrichment_method"]'),
    (UUID(), 'ollama', 'mixtral:8x7b', 'Mixtral 8x7B', 32768, TRUE, FALSE, FALSE, NULL, NULL, '["feature_suggestion"]'),
    (UUID(), 'ollama', 'phi4:14b', 'Phi-4 14B', 128000, TRUE, FALSE, FALSE, NULL, NULL, '["feature_suggestion"]'),
    (UUID(), 'ollama', 'gemma2:27b', 'Gemma 2 27B', 8192, TRUE, FALSE, FALSE, NULL, NULL, '["enrichment_method"]'),
    (UUID(), 'ollama', 'gemma2:9b', 'Gemma 2 9B', 8192, TRUE, FALSE, FALSE, NULL, NULL, '["feature_suggestion"]');

-- ============================================================================
-- MODEL RECOMMENDATIONS BY TASK TYPE - Updated Dec 2025
-- ============================================================================
-- enrichment_class:    Claude Sonnet 4.5, Claude 3.7 Sonnet, GPT-4.1, Gemini 2.5 Pro, DeepSeek R1
-- enrichment_method:   GPT-4.1 Mini, Gemini 2.5 Flash, Llama 4 Maverick, DeepSeek V3.2, Qwen3 235B
-- enrichment_module:   Claude Sonnet 4.5, Claude 3.7 Sonnet, Gemini 2.5 Pro
-- cypher_generation:   o3, GPT-4.1, Codestral 2508, DeepSeek V3.2, Qwen3 Coder
-- system_prompt_generation: Claude Sonnet 4.5, Claude 3.7 Sonnet
-- feature_suggestion:  GPT-4.1 Mini, Claude Haiku 4.5, Mistral Nemo, Llama 3.1 8B
-- rule_suggestion:     GPT-4.1 Nano, Claude 3 Haiku, Qwen 2.5 7B, Gemini 2.5 Flash Lite
-- ============================================================================
```

### 12.6 LLM Request Logs (for cost tracking)

```sql
CREATE TABLE llm_request_logs (
    id CHAR(36) PRIMARY KEY,
    project_id CHAR(36) NOT NULL,
    user_id CHAR(36) NOT NULL,

    -- Request details
    task_type VARCHAR(50) NOT NULL,
    provider ENUM(
        'openrouter', 'google', 'openai', 'anthropic', 'ollama', 'azure_openai'
    ) NOT NULL,
    model_id VARCHAR(100) NOT NULL,

    -- Token usage
    input_tokens INT NOT NULL,
    output_tokens INT NOT NULL,
    total_tokens INT NOT NULL,

    -- Cost (USD) - NULL for local models like Ollama
    cost_usd DECIMAL(10,6) DEFAULT NULL,

    -- Performance
    latency_ms INT NOT NULL,

    -- Status
    status ENUM('success', 'error', 'timeout', 'rate_limited') NOT NULL,
    error_message TEXT NULL,

    -- Timestamps
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,

    -- Indexes for analytics
    INDEX idx_project_created (project_id, created_at),
    INDEX idx_user_created (user_id, created_at),
    INDEX idx_task_type (task_type, created_at),
    INDEX idx_provider_model (provider, model_id, created_at)
);
```

### 12.7 Example Queries

```sql
-- Get effective model config for a task (with fallback to global defaults)
SELECT
    COALESCE(p.provider, g.default_provider) as provider,
    COALESCE(p.model_id, g.default_model_id) as model_id,
    COALESCE(p.temperature, g.default_temperature) as temperature,
    COALESCE(p.max_tokens, g.default_max_tokens) as max_tokens,
    COALESCE(p.top_p, g.default_top_p) as top_p,
    COALESCE(p.fallback_model_id, g.default_fallback_model_id) as fallback_model_id
FROM global_llm_configs g
LEFT JOIN task_model_configs p
    ON p.task_type = g.task_type
    AND p.project_id = ?
    AND p.is_active = TRUE
WHERE g.task_type = ?;

-- Get monthly cost by project
SELECT
    project_id,
    SUM(cost_usd) as total_cost,
    SUM(total_tokens) as total_tokens,
    COUNT(*) as total_requests
FROM llm_request_logs
WHERE created_at >= DATE_FORMAT(NOW(), '%Y-%m-01')
GROUP BY project_id
ORDER BY total_cost DESC;

-- Get cost breakdown by model
SELECT
    model_id,
    task_type,
    SUM(cost_usd) as total_cost,
    AVG(latency_ms) as avg_latency,
    COUNT(*) as request_count
FROM llm_request_logs
WHERE project_id = ?
    AND created_at >= DATE_SUB(NOW(), INTERVAL 30 DAY)
GROUP BY model_id, task_type
ORDER BY total_cost DESC;
```

---

## 13. REFERENCES

- [FalkorDB Documentation](https://docs.falkordb.com/)
- [Cypher Query Language](https://neo4j.com/docs/cypher-manual/current/)
- [OpenRouter API Documentation](https://openrouter.ai/docs)
- [RUST_MIGRATION_SPEC.md](./RUST_MIGRATION_SPEC.md)
- [MULTI_TENANT_ARCHITECTURE_SPEC.md](./MULTI_TENANT_ARCHITECTURE_SPEC.md)
