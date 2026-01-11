# Week 1: Setup & Foundation

## Mục tiêu
- Add gitlab-code-parser as git submodule
- Tạo module structure mới
- Define graph schema V2 (8 node types với definition_type field)

## Schema Overview (8 Node Types)

```
STRUCTURAL (3):     DirectoryNode, FileNode, ExternalPackage
CODE DEFINITION (2): DefinitionNode, ImportedSymbolNode
EMBEDDING (3):      Feature, SummaryChunk, CodeChunk
```

**Note:** ProjectNode không cần vì FalkorDB hỗ trợ multi-tenancy qua graph-per-project (`project_{id}`)

---

## Task 1.1: Add Git Submodule

**File:** `backend/`

```bash
cd backend
git submodule add https://gitlab.com/gitlab-org/code-creation/gitlab-code-parser.git gitlab-code-parser
git submodule update --init --recursive
```

**Verify:**
- [ ] `backend/gitlab-code-parser/` exists
- [ ] `backend/gitlab-code-parser/crates/parser-core/` accessible

---

## Task 1.2: Update Cargo.toml

**File:** `backend/Cargo.toml`

```toml
[dependencies]
# Existing dependencies...

# NEW: gitlab-code-parser
parser-core = { path = "./gitlab-code-parser/crates/parser-core" }

# NEW: Memory optimization (from gitlab approach)
internment = "0.8"
```

**Verify:**
- [ ] `cargo check` passes
- [ ] No dependency conflicts

---

## Task 1.3: Create Module Structure

**Create directories:**
```
backend/src/
├── parser_adapter/          # NEW
│   ├── mod.rs
│   ├── gitlab_parser.rs
│   ├── type_mapping.rs
│   ├── fqn_converter.rs
│   └── unified_result.rs
│
├── graph_schema_v2/         # NEW
│   ├── mod.rs
│   ├── node_types.rs
│   └── relationship_types.rs
│
├── analysis/                # NEW
│   ├── mod.rs
│   ├── definition_index.rs
│   ├── containment_analyzer.rs
│   ├── call_resolver.rs
│   └── import_resolver.rs
│
└── indexing_v2/             # NEW
    ├── mod.rs
    ├── pipeline.rs
    ├── phase1_parsing.rs
    └── phase2_analysis.rs
```

**Files to create:**

### parser_adapter/mod.rs
```rust
pub mod gitlab_parser;
pub mod type_mapping;
pub mod fqn_converter;
pub mod unified_result;

pub use gitlab_parser::GitLabParserAdapter;
pub use unified_result::UnifiedParseResult;
```

### graph_schema_v2/mod.rs
```rust
pub mod node_types;
pub mod relationship_types;

pub use node_types::*;
pub use relationship_types::*;
```

### analysis/mod.rs
```rust
pub mod definition_index;
pub mod containment_analyzer;
pub mod call_resolver;
pub mod import_resolver;

pub use definition_index::DefinitionIndex;
```

### indexing_v2/mod.rs
```rust
pub mod pipeline;
pub mod phase1_parsing;
pub mod phase2_analysis;

pub use pipeline::IndexingPipelineV2;
```

---

## Task 1.4: Define Graph Schema V2

### CRITICAL: Compatibility với Enrichment System

**Giải pháp:** Dùng `definition_type` field trong DefinitionNode để giữ compatibility:
- DefinitionNode với `definition_type: "Class"` → Enrichment vẫn hoạt động
- DefinitionNode với `definition_type: "Method"` → Classification vẫn hoạt động
- Frontend filter by `definition_type` → Visualization vẫn hoạt động

**File:** `backend/src/graph_schema_v2/node_types.rs`

```rust
use serde::{Deserialize, Serialize};

/// 8 Node Types
/// - STRUCTURAL (3): DirectoryNode, FileNode, ExternalPackage
/// - CODE DEFINITION (2): DefinitionNode (với definition_type field), ImportedSymbolNode
/// - EMBEDDING (3): Feature, SummaryChunk, CodeChunk
///
/// Note: ProjectNode không cần vì FalkorDB dùng graph-per-project multi-tenancy
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum NodeTypeV2 {
    // STRUCTURAL
    DirectoryNode,
    FileNode,
    ExternalPackage,     // npm, pip, maven packages

    // CODE DEFINITION
    DefinitionNode,      // Unified: Class, Method, Function, etc. via definition_type
    ImportedSymbolNode,

    // EMBEDDING (different embedding models)
    Feature,             // voyage-3.5 (1024-dim)
    SummaryChunk,        // text-embedding-3-large (3072-dim)
    CodeChunk,           // voyage-code-3 (1024-dim)
}

impl NodeTypeV2 {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::DirectoryNode => "DirectoryNode",
            Self::FileNode => "FileNode",
            Self::ExternalPackage => "ExternalPackage",
            Self::DefinitionNode => "DefinitionNode",
            Self::ImportedSymbolNode => "ImportedSymbolNode",
            Self::Feature => "Feature",
            Self::SummaryChunk => "SummaryChunk",
            Self::CodeChunk => "CodeChunk",
        }
    }

    /// Map old NodeType to new NodeTypeV2
    pub fn from_legacy(legacy: &str) -> Self {
        match legacy {
            // Project removed - use FalkorDB multi-tenancy
            "Package" | "Folder" => Self::DirectoryNode,
            "File" => Self::FileNode,
            "ExternalPackage" => Self::ExternalPackage,
            "Class" | "Interface" | "Enum" | "Type" | "Function" | "Method"
            | "Constructor" | "Module" | "ModuleInterface" | "ModuleImplementation"
            | "DynamicNode" | "Property" | "Lambda" | "Trait" => Self::DefinitionNode,
            "Feature" => Self::Feature,
            "SummaryChunk" => Self::SummaryChunk,
            "CodeChunk" => Self::CodeChunk,
            _ => Self::DefinitionNode, // Default
        }
    }

    /// Check if this node type uses vector embeddings
    pub fn has_embedding(&self) -> bool {
        matches!(self,
            Self::DefinitionNode | Self::Feature |
            Self::SummaryChunk | Self::CodeChunk
        )
    }

    /// Get embedding dimension for this node type
    pub fn embedding_dimension(&self) -> Option<usize> {
        match self {
            Self::Feature => Some(1024),        // voyage-3.5
            Self::SummaryChunk => Some(3072),   // text-embedding-3-large
            Self::CodeChunk => Some(1024),      // voyage-code-3
            Self::DefinitionNode => Some(1024), // voyage-code-3 (for code search)
            _ => None,
        }
    }
}

/// Definition types (giữ nguyên semantic của old NodeType)
/// Dùng cho enrichment, classification, và frontend filtering
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum DefinitionType {
    // From Python
    Class,
    Function,
    Method,
    AsyncFunction,
    AsyncMethod,
    Lambda,

    // From Java/Kotlin
    Interface,
    Enum,
    EnumConstant,
    Constructor,
    Field,
    Annotation,

    // From TypeScript
    Type,
    Namespace,

    // From Rust
    Struct,
    Trait,
    Impl,
    Const,
    Static,

    // Generic
    Module,
    Package,

    // Special
    DynamicNode,
    Unknown,
}

impl DefinitionType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Class => "Class",
            Self::Function => "Function",
            Self::Method => "Method",
            Self::AsyncFunction => "AsyncFunction",
            Self::AsyncMethod => "AsyncMethod",
            Self::Lambda => "Lambda",
            Self::Interface => "Interface",
            Self::Enum => "Enum",
            Self::EnumConstant => "EnumConstant",
            Self::Constructor => "Constructor",
            Self::Field => "Field",
            Self::Annotation => "Annotation",
            Self::Type => "Type",
            Self::Namespace => "Namespace",
            Self::Struct => "Struct",
            Self::Trait => "Trait",
            Self::Impl => "Impl",
            Self::Const => "Const",
            Self::Static => "Static",
            Self::Module => "Module",
            Self::Package => "Package",
            Self::DynamicNode => "DynamicNode",
            Self::Unknown => "Unknown",
        }
    }

    /// Check if this type is enrichable (cho enrichment system)
    pub fn is_enrichable(&self) -> bool {
        matches!(self,
            Self::Class | Self::Function | Self::Method |
            Self::Module | Self::Interface | Self::DynamicNode
        )
    }

    /// Check if this type is callable (cho call graph)
    pub fn is_callable(&self) -> bool {
        matches!(self,
            Self::Function | Self::Method | Self::Constructor |
            Self::AsyncFunction | Self::AsyncMethod | Self::Lambda
        )
    }

    /// Map from gitlab-code-parser definition types
    pub fn from_gitlab_python(gitlab_type: &str) -> Self {
        match gitlab_type {
            "class" | "decorated_class" => Self::Class,
            "function" | "decorated_function" | "async_function" | "decorated_async_function" => Self::Function,
            "method" | "decorated_method" | "async_method" | "decorated_async_method" => Self::Method,
            "lambda" => Self::Lambda,
            _ => Self::Unknown,
        }
    }

    pub fn from_gitlab_java(gitlab_type: &str) -> Self {
        match gitlab_type {
            "class" => Self::Class,
            "interface" => Self::Interface,
            "enum" => Self::Enum,
            "enum_constant" => Self::EnumConstant,
            "method" => Self::Method,
            "constructor" => Self::Constructor,
            "field" => Self::Field,
            "annotation" | "annotation_declaration" => Self::Annotation,
            "lambda" => Self::Lambda,
            "package" => Self::Package,
            _ => Self::Unknown,
        }
    }

    // Similar for other languages...
}

/// DirectoryNode properties
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DirectoryNodeProps {
    pub path: String,
    pub name: String,
    pub project_id: String,
    pub indexed_at: i64,
}

/// FileNode properties
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileNodeProps {
    pub path: String,
    pub name: String,
    pub language: String,
    pub project_id: String,
    pub indexed_at: i64,
    pub line_count: Option<i32>,
    pub file_hash: Option<String>,
}

/// DefinitionNode properties
/// CRITICAL: Giữ definition_type để compatible với enrichment/classification
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DefinitionNodeProps {
    // === Identity ===
    pub fqn: String,                      // Fully qualified name (primary key)
    pub name: String,                     // Simple name
    pub definition_type: String,          // "Class", "Method", "Function", etc.
    pub language: String,

    // === Location ===
    pub file_path: String,
    pub start_line: i32,
    pub end_line: i32,
    pub start_byte: i64,
    pub end_byte: i64,

    // === Hierarchy ===
    pub parent_fqn: Option<String>,       // For containment relationships

    // === Type Info ===
    pub return_type: Option<String>,
    pub parameters_json: Option<String>,  // JSON array of parameters
    pub super_types: Option<Vec<String>>, // Inheritance
    pub modifiers: Option<Vec<String>>,   // public, static, async, etc.
    pub decorators: Option<Vec<String>>,

    // === Documentation ===
    pub docstring: Option<String>,
    pub signature: Option<String>,

    // === Metadata ===
    pub project_id: String,
    pub indexed_at: i64,

    // === Enrichment Fields (giữ nguyên từ old schema) ===
    pub summary: Option<String>,
    pub business_purpose: Option<String>,
    pub keywords: Option<Vec<String>>,
    pub feature_code: Option<String>,
    pub node_classification: Option<String>,
    pub enrichment_status: Option<String>,
    pub enriched_at: Option<i64>,

    // === Vector Embedding ===
    pub embedding: Option<Vec<f32>>,
}

/// ImportedSymbolNode properties
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportedSymbolNodeProps {
    pub import_type: String,              // "import", "from_import", "wildcard", etc.
    pub import_path: String,              // The import path as written
    pub name: String,                     // Imported name
    pub alias: Option<String>,            // Alias if using 'as'

    // === Location ===
    pub file_path: String,
    pub start_line: i32,
    pub end_line: i32,
    pub start_byte: i64,
    pub end_byte: i64,

    // === Resolution ===
    pub resolved_fqn: Option<String>,     // Target FQN if resolved
    pub is_resolved: bool,
    pub is_external: bool,                // True if external package

    // === Metadata ===
    pub project_id: String,
    pub indexed_at: i64,
}

/// ExternalPackage properties (npm, pip, maven packages)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExternalPackageProps {
    pub name: String,                     // Package name
    pub version: Option<String>,          // Version constraint
    pub registry: String,                 // "npm", "pip", "maven", "cargo", etc.
    pub is_resolved: bool,                // Could find in registry
    pub homepage: Option<String>,
    pub description: Option<String>,
    pub indexed_at: i64,
}

/// Feature properties (business feature mapping)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeatureProps {
    pub name: String,
    pub description: Option<String>,
    pub feature_code: String,             // Unique code like "AUTH", "PAYMENT"
    pub category: Option<String>,
    pub indexed_at: i64,

    // === Embedding (voyage-3.5, 1024-dim) ===
    pub embedding: Option<Vec<f32>>,
}

/// SummaryChunk properties (for summary embeddings)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SummaryChunkProps {
    pub content: String,                  // Summary text
    pub source_fqn: String,               // FQN of source DefinitionNode
    pub source_type: String,              // "Class", "Method", etc.
    pub chunk_index: i32,                 // For multi-chunk summaries
    pub indexed_at: i64,

    // === Embedding (text-embedding-3-large, 3072-dim) ===
    pub embedding: Option<Vec<f32>>,
}

/// CodeChunk properties (for code embeddings)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CodeChunkProps {
    pub content: String,                  // Code text
    pub file_path: String,
    pub start_line: i32,
    pub end_line: i32,
    pub language: String,
    pub chunk_index: i32,                 // For multi-chunk files
    pub indexed_at: i64,

    // === Embedding (voyage-code-3, 1024-dim) ===
    pub embedding: Option<Vec<f32>>,
}
```

**File:** `backend/src/graph_schema_v2/relationship_types.rs`

```rust
use serde::{Deserialize, Serialize};

/// Relationship types (combined from current + knowledge-graph)
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum RelationshipTypeV2 {
    // === STRUCTURAL ===
    DirContainsDir,
    DirContainsFile,

    // === FILE RELATIONSHIPS ===
    FileDefines,
    FileImports,

    // === DEFINITION CONTAINMENT ===
    // Parent → Child relationships
    ModuleToClass,
    ModuleToFunction,
    ModuleToInterface,
    ClassToMethod,
    ClassToClass,           // Nested class
    ClassToField,
    ClassToConstructor,
    InterfaceToMethod,
    EnumToConstant,
    FunctionToFunction,     // Nested function
    FunctionToLambda,
    MethodToLambda,

    // === CALL RELATIONSHIPS ===
    Calls,                  // Resolved call
    AmbiguouslyCalls,       // Multiple candidates

    // === INHERITANCE ===
    Inherits,               // Class extends Class
    Implements,             // Class implements Interface

    // === IMPORT RESOLUTION ===
    ImportedSymbolToDefinition,
    ImportedSymbolToImportedSymbol,  // Re-export chain
    ImportedSymbolToFile,            // Module import
    ImportedSymbolToExternal,        // External package

    // === TYPE DEPENDENCIES ===
    UsesType,
    ReturnsType,
    ParameterType,

    // === GENERAL REFERENCE ===
    References,

    // === BUSINESS CONTEXT (preserved) ===
    BelongsToFeature,
    HasFeature,

    // === LEGACY COMPATIBILITY ===
    // These map to old relationship types
    Defines,                // FILE_DEFINES equivalent
    DefinesMethod,          // CLASS_TO_METHOD equivalent
    ContainsPackage,
    ContainsFolder,
    ContainsFile,
    ContainsModule,
    DependsOnExternal,
    Overrides,
}

impl RelationshipTypeV2 {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::DirContainsDir => "DIR_CONTAINS_DIR",
            Self::DirContainsFile => "DIR_CONTAINS_FILE",
            Self::FileDefines => "FILE_DEFINES",
            Self::FileImports => "FILE_IMPORTS",
            Self::ModuleToClass => "MODULE_TO_CLASS",
            Self::ModuleToFunction => "MODULE_TO_FUNCTION",
            Self::ModuleToInterface => "MODULE_TO_INTERFACE",
            Self::ClassToMethod => "CLASS_TO_METHOD",
            Self::ClassToClass => "CLASS_TO_CLASS",
            Self::ClassToField => "CLASS_TO_FIELD",
            Self::ClassToConstructor => "CLASS_TO_CONSTRUCTOR",
            Self::InterfaceToMethod => "INTERFACE_TO_METHOD",
            Self::EnumToConstant => "ENUM_TO_CONSTANT",
            Self::FunctionToFunction => "FUNCTION_TO_FUNCTION",
            Self::FunctionToLambda => "FUNCTION_TO_LAMBDA",
            Self::MethodToLambda => "METHOD_TO_LAMBDA",
            Self::Calls => "CALLS",
            Self::AmbiguouslyCalls => "AMBIGUOUSLY_CALLS",
            Self::Inherits => "INHERITS",
            Self::Implements => "IMPLEMENTS",
            Self::ImportedSymbolToDefinition => "IMPORTED_SYMBOL_TO_DEFINITION",
            Self::ImportedSymbolToImportedSymbol => "IMPORTED_SYMBOL_TO_IMPORTED_SYMBOL",
            Self::ImportedSymbolToFile => "IMPORTED_SYMBOL_TO_FILE",
            Self::ImportedSymbolToExternal => "IMPORTED_SYMBOL_TO_EXTERNAL",
            Self::UsesType => "USES_TYPE",
            Self::ReturnsType => "RETURNS_TYPE",
            Self::ParameterType => "PARAMETER_TYPE",
            Self::References => "REFERENCES",
            Self::BelongsToFeature => "BELONGS_TO_FEATURE",
            Self::HasFeature => "HAS_FEATURE",
            Self::Defines => "DEFINES",
            Self::DefinesMethod => "DEFINES_METHOD",
            Self::ContainsPackage => "CONTAINS_PACKAGE",
            Self::ContainsFolder => "CONTAINS_FOLDER",
            Self::ContainsFile => "CONTAINS_FILE",
            Self::ContainsModule => "CONTAINS_MODULE",
            Self::DependsOnExternal => "DEPENDS_ON_EXTERNAL",
            Self::Overrides => "OVERRIDES",
        }
    }

    /// Determine containment relationship from parent/child definition types
    pub fn containment_from_types(parent_type: &str, child_type: &str) -> Option<Self> {
        match (parent_type, child_type) {
            ("Module", "Class") | ("Module", "Interface") => Some(Self::ModuleToClass),
            ("Module", "Function") => Some(Self::ModuleToFunction),
            ("Class", "Method") | ("Class", "Constructor") => Some(Self::ClassToMethod),
            ("Class", "Class") => Some(Self::ClassToClass),
            ("Class", "Field") => Some(Self::ClassToField),
            ("Interface", "Method") => Some(Self::InterfaceToMethod),
            ("Enum", "EnumConstant") => Some(Self::EnumToConstant),
            ("Function", "Function") => Some(Self::FunctionToFunction),
            ("Function", "Lambda") => Some(Self::FunctionToLambda),
            ("Method", "Lambda") => Some(Self::MethodToLambda),
            _ => None,
        }
    }
}
```

---

## Task 1.5: Register New Modules

**File:** `backend/src/lib.rs` hoặc `backend/src/main.rs`

Add:
```rust
pub mod parser_adapter;
pub mod graph_schema_v2;
pub mod analysis;
pub mod indexing_v2;
```

---

## Verification Checklist

- [ ] Git submodule added correctly
- [ ] `cargo check` passes
- [ ] All new modules compile
- [ ] NodeTypeV2 has 8 types:
  - [ ] DirectoryNode, FileNode, ExternalPackage (structural)
  - [ ] DefinitionNode, ImportedSymbolNode (code definition)
  - [ ] Feature, SummaryChunk, CodeChunk (embedding)
- [ ] DefinitionType covers all gitlab-parser types
- [ ] RelationshipTypeV2 covers all needed relationships
- [ ] `definition_type` field preserved for enrichment compatibility
- [ ] Different embedding dimensions per node type configured

---

## Conflict Resolution Notes

### Enrichment System Compatibility ✅
- DefinitionNode.definition_type = "Class" | "Method" | etc.
- Enrichment service queries by definition_type, not node label
- Classification templates work with definition_type field

### Frontend Compatibility ✅
- API returns `definition_type` field
- Frontend filters by `definition_type`
- Visualization colors based on `definition_type`
- NODE_TYPE_COLORS maps to definition_type values

### Call Graph Compatibility ✅
- DefinitionType.is_callable() checks Function/Method/Constructor
- CALLS relationships created between DefinitionNodes
- Call graph API filters by is_callable()

### Dynamic Node Types Compatibility ✅
- DynamicNode is a DefinitionType variant
- Edge rules reference definition_type field
- Target matching uses definition_type
