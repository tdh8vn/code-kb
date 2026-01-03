//! Graph Schema V2 - Node Types and Property Structures
//!
//! This module defines:
//! - NodeTypeV2: 8 node types for the simplified graph schema
//! - DefinitionType: Semantic types for DefinitionNode (Class, Method, Function, etc.)
//! - Property structs for each node type

use serde::{Deserialize, Serialize};

// ============================================================================
// NODE TYPE ENUM (8 Types)
// ============================================================================

/// 8 Node Types for Graph Schema V2
///
/// Categories:
/// - STRUCTURAL (3): DirectoryNode, FileNode, ExternalPackage
/// - CODE DEFINITION (2): DefinitionNode (with definition_type field), ImportedSymbolNode
/// - EMBEDDING (3): Feature, SummaryChunk, CodeChunk
///
/// Note: ProjectNode is not needed because FalkorDB supports multi-tenancy
/// via graph-per-project (`project_{id}`)
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum NodeTypeV2 {
    // STRUCTURAL
    /// Directory node (combines Package and Folder from V1)
    DirectoryNode,
    /// File node
    FileNode,
    /// External package (npm, pip, maven packages)
    ExternalPackage,

    // CODE DEFINITION
    /// Unified definition node: Class, Method, Function, etc. via definition_type
    DefinitionNode,
    /// Imported symbol node for import tracking
    ImportedSymbolNode,

    // EMBEDDING
    /// Business feature node (voyage-3.5 embedding, 1024-dim)
    Feature,
    /// Summary text chunk (text-embedding-3-large, 3072-dim)
    SummaryChunk,
    /// Code chunk (voyage-code-3, 1024-dim)
    CodeChunk,
}

impl NodeTypeV2 {
    /// Get string representation for Cypher labels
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

    /// Parse from string
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "DirectoryNode" => Some(Self::DirectoryNode),
            "FileNode" => Some(Self::FileNode),
            "ExternalPackage" => Some(Self::ExternalPackage),
            "DefinitionNode" => Some(Self::DefinitionNode),
            "ImportedSymbolNode" => Some(Self::ImportedSymbolNode),
            "Feature" => Some(Self::Feature),
            "SummaryChunk" => Some(Self::SummaryChunk),
            "CodeChunk" => Some(Self::CodeChunk),
            _ => None,
        }
    }

    /// Map old NodeType (V1) to new NodeTypeV2
    pub fn from_legacy(legacy: &str) -> Self {
        match legacy {
            // Project removed - use FalkorDB multi-tenancy
            "Package" | "Folder" => Self::DirectoryNode,
            "File" => Self::FileNode,
            "ExternalPackage" => Self::ExternalPackage,
            "Class" | "Interface" | "Enum" | "Type" | "Function" | "Method"
            | "Constructor" | "Module" | "ModuleInterface" | "ModuleImplementation"
            | "DynamicNode" | "Property" | "Lambda" | "Trait" | "Struct" | "Impl"
            | "Field" => Self::DefinitionNode,
            "Feature" => Self::Feature,
            "SummaryChunk" => Self::SummaryChunk,
            "CodeChunk" => Self::CodeChunk,
            _ => Self::DefinitionNode, // Default for unknown code entities
        }
    }

    /// Check if this node type uses vector embeddings
    pub fn has_embedding(&self) -> bool {
        matches!(
            self,
            Self::DefinitionNode | Self::Feature | Self::SummaryChunk | Self::CodeChunk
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

    /// Check if this is a structural node type
    pub fn is_structural(&self) -> bool {
        matches!(
            self,
            Self::DirectoryNode | Self::FileNode | Self::ExternalPackage
        )
    }

    /// Check if this is a code definition node type
    pub fn is_code_definition(&self) -> bool {
        matches!(self, Self::DefinitionNode | Self::ImportedSymbolNode)
    }

    /// Check if this is an embedding node type
    pub fn is_embedding_node(&self) -> bool {
        matches!(self, Self::Feature | Self::SummaryChunk | Self::CodeChunk)
    }

    /// Get all node types as a list
    pub fn all() -> Vec<Self> {
        vec![
            Self::DirectoryNode,
            Self::FileNode,
            Self::ExternalPackage,
            Self::DefinitionNode,
            Self::ImportedSymbolNode,
            Self::Feature,
            Self::SummaryChunk,
            Self::CodeChunk,
        ]
    }
}

impl std::fmt::Display for NodeTypeV2 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

// ============================================================================
// DEFINITION TYPE ENUM
// ============================================================================

/// Definition types (preserves semantic from old NodeType)
///
/// Used for:
/// - Enrichment system (filters by definition_type)
/// - Classification templates
/// - Frontend filtering and visualization
/// - Call graph (is_callable())
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum DefinitionType {
    // === Classes and Types ===
    Class,
    Interface,
    Enum,
    EnumConstant,
    Type,

    // === Functions and Methods ===
    Function,
    Method,
    AsyncFunction,
    AsyncMethod,
    Constructor,
    Lambda,

    // === Rust-specific ===
    Struct,
    Trait,
    Impl,
    Const,
    Static,

    // === Fields and Properties ===
    Field,
    Property,
    Annotation,

    // === Modules and Packages ===
    Module,
    Package,
    Namespace,

    // === Special ===
    DynamicNode,
    Unknown,
}

impl DefinitionType {
    /// Get string representation
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Class => "Class",
            Self::Interface => "Interface",
            Self::Enum => "Enum",
            Self::EnumConstant => "EnumConstant",
            Self::Type => "Type",
            Self::Function => "Function",
            Self::Method => "Method",
            Self::AsyncFunction => "AsyncFunction",
            Self::AsyncMethod => "AsyncMethod",
            Self::Constructor => "Constructor",
            Self::Lambda => "Lambda",
            Self::Struct => "Struct",
            Self::Trait => "Trait",
            Self::Impl => "Impl",
            Self::Const => "Const",
            Self::Static => "Static",
            Self::Field => "Field",
            Self::Property => "Property",
            Self::Annotation => "Annotation",
            Self::Module => "Module",
            Self::Package => "Package",
            Self::Namespace => "Namespace",
            Self::DynamicNode => "DynamicNode",
            Self::Unknown => "Unknown",
        }
    }

    /// Parse from string
    pub fn from_str(s: &str) -> Self {
        match s {
            "Class" => Self::Class,
            "Interface" => Self::Interface,
            "Enum" => Self::Enum,
            "EnumConstant" => Self::EnumConstant,
            "Type" => Self::Type,
            "Function" => Self::Function,
            "Method" => Self::Method,
            "AsyncFunction" => Self::AsyncFunction,
            "AsyncMethod" => Self::AsyncMethod,
            "Constructor" => Self::Constructor,
            "Lambda" => Self::Lambda,
            "Struct" => Self::Struct,
            "Trait" => Self::Trait,
            "Impl" => Self::Impl,
            "Const" => Self::Const,
            "Static" => Self::Static,
            "Field" => Self::Field,
            "Property" => Self::Property,
            "Annotation" => Self::Annotation,
            "Module" => Self::Module,
            "Package" => Self::Package,
            "Namespace" => Self::Namespace,
            "DynamicNode" => Self::DynamicNode,
            _ => Self::Unknown,
        }
    }

    /// Check if this type is enrichable (for enrichment system)
    pub fn is_enrichable(&self) -> bool {
        matches!(
            self,
            Self::Class
                | Self::Function
                | Self::Method
                | Self::Module
                | Self::Interface
                | Self::DynamicNode
                | Self::Struct
                | Self::Trait
                | Self::AsyncFunction
                | Self::AsyncMethod
        )
    }

    /// Check if this type is callable (for call graph)
    pub fn is_callable(&self) -> bool {
        matches!(
            self,
            Self::Function
                | Self::Method
                | Self::Constructor
                | Self::AsyncFunction
                | Self::AsyncMethod
                | Self::Lambda
        )
    }

    /// Check if this type is a container (can have child definitions)
    pub fn is_container(&self) -> bool {
        matches!(
            self,
            Self::Class
                | Self::Module
                | Self::Interface
                | Self::Enum
                | Self::Struct
                | Self::Trait
                | Self::Impl
                | Self::Namespace
                | Self::Package
        )
    }

    /// Check if this is a class-like type
    pub fn is_class_like(&self) -> bool {
        matches!(
            self,
            Self::Class | Self::Interface | Self::Struct | Self::Trait
        )
    }

    /// Check if this is a function-like type
    pub fn is_function_like(&self) -> bool {
        matches!(
            self,
            Self::Function
                | Self::Method
                | Self::AsyncFunction
                | Self::AsyncMethod
                | Self::Constructor
                | Self::Lambda
        )
    }

    /// Map from gitlab-code-parser Python definition types
    pub fn from_gitlab_python(gitlab_type: &str) -> Self {
        match gitlab_type {
            "class" | "decorated_class" => Self::Class,
            "function" | "decorated_function" => Self::Function,
            "async_function" | "decorated_async_function" => Self::AsyncFunction,
            "method" | "decorated_method" => Self::Method,
            "async_method" | "decorated_async_method" => Self::AsyncMethod,
            "lambda" => Self::Lambda,
            _ => Self::Unknown,
        }
    }

    /// Map from gitlab-code-parser Java definition types
    pub fn from_gitlab_java(gitlab_type: &str) -> Self {
        match gitlab_type {
            "class" | "class_declaration" => Self::Class,
            "interface" | "interface_declaration" => Self::Interface,
            "enum" | "enum_declaration" => Self::Enum,
            "enum_constant" => Self::EnumConstant,
            "method" | "method_declaration" => Self::Method,
            "constructor" | "constructor_declaration" => Self::Constructor,
            "field" | "field_declaration" => Self::Field,
            "annotation" | "annotation_declaration" => Self::Annotation,
            "lambda" | "lambda_expression" => Self::Lambda,
            "package" | "package_declaration" => Self::Package,
            _ => Self::Unknown,
        }
    }

    /// Map from gitlab-code-parser TypeScript definition types
    pub fn from_gitlab_typescript(gitlab_type: &str) -> Self {
        match gitlab_type {
            "class" | "class_declaration" => Self::Class,
            "interface" | "interface_declaration" => Self::Interface,
            "type_alias" | "type_alias_declaration" => Self::Type,
            "enum" | "enum_declaration" => Self::Enum,
            "function" | "function_declaration" => Self::Function,
            "method" | "method_definition" => Self::Method,
            "constructor" => Self::Constructor,
            "property" | "property_signature" => Self::Property,
            "arrow_function" | "lambda" => Self::Lambda,
            "namespace" => Self::Namespace,
            "module" => Self::Module,
            _ => Self::Unknown,
        }
    }

    /// Map from gitlab-code-parser Rust definition types
    pub fn from_gitlab_rust(gitlab_type: &str) -> Self {
        match gitlab_type {
            "struct" | "struct_item" => Self::Struct,
            "enum" | "enum_item" => Self::Enum,
            "trait" | "trait_item" => Self::Trait,
            "impl" | "impl_item" => Self::Impl,
            "function" | "function_item" => Self::Function,
            "method" => Self::Method,
            "const" | "const_item" => Self::Const,
            "static" | "static_item" => Self::Static,
            "type_alias" | "type_item" => Self::Type,
            "field" | "field_declaration" => Self::Field,
            "module" | "mod_item" => Self::Module,
            _ => Self::Unknown,
        }
    }

    /// Map from legacy NodeType string (V1 compatibility)
    pub fn from_legacy_node_type(legacy: &str) -> Self {
        match legacy {
            "Class" => Self::Class,
            "Interface" => Self::Interface,
            "Enum" => Self::Enum,
            "Type" => Self::Type,
            "Function" => Self::Function,
            "Method" => Self::Method,
            "Constructor" => Self::Constructor,
            "Module" | "ModuleInterface" | "ModuleImplementation" => Self::Module,
            "DynamicNode" => Self::DynamicNode,
            _ => Self::Unknown,
        }
    }

    /// Get all definition types as a list
    pub fn all() -> Vec<Self> {
        vec![
            Self::Class,
            Self::Interface,
            Self::Enum,
            Self::EnumConstant,
            Self::Type,
            Self::Function,
            Self::Method,
            Self::AsyncFunction,
            Self::AsyncMethod,
            Self::Constructor,
            Self::Lambda,
            Self::Struct,
            Self::Trait,
            Self::Impl,
            Self::Const,
            Self::Static,
            Self::Field,
            Self::Property,
            Self::Annotation,
            Self::Module,
            Self::Package,
            Self::Namespace,
            Self::DynamicNode,
            Self::Unknown,
        ]
    }
}

impl std::fmt::Display for DefinitionType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

// ============================================================================
// PROPERTY STRUCTS
// ============================================================================

/// DirectoryNode properties
///
/// Represents directories in the project structure.
/// Combines Package and Folder from V1 schema.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DirectoryNodeProps {
    /// Full path relative to project root
    pub path: String,
    /// Directory name
    pub name: String,
    /// Whether this is a package directory (has __init__.py, package.json, etc.)
    pub is_package: bool,
    /// Parent directory path (None for root)
    pub parent_path: Option<String>,
    /// Project ID (tenant isolation)
    pub project_id: String,
    /// Timestamp when indexed
    pub indexed_at: i64,
}

impl DirectoryNodeProps {
    /// Create a new DirectoryNodeProps
    pub fn new(path: String, name: String, is_package: bool, project_id: String) -> Self {
        Self {
            path,
            name,
            is_package,
            parent_path: None,
            project_id,
            indexed_at: chrono::Utc::now().timestamp(),
        }
    }
}

/// FileNode properties
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileNodeProps {
    /// Full path relative to project root
    pub path: String,
    /// File name with extension
    pub name: String,
    /// Programming language
    pub language: String,
    /// Number of lines
    pub line_count: Option<i32>,
    /// File content hash for change detection
    pub file_hash: Option<String>,
    /// Last modification timestamp
    pub last_modified: Option<i64>,
    /// Parent directory path
    pub parent_path: Option<String>,
    /// Project ID (tenant isolation)
    pub project_id: String,
    /// Timestamp when indexed
    pub indexed_at: i64,
}

impl FileNodeProps {
    /// Create a new FileNodeProps
    pub fn new(path: String, name: String, language: String, project_id: String) -> Self {
        Self {
            path,
            name,
            language,
            line_count: None,
            file_hash: None,
            last_modified: None,
            parent_path: None,
            project_id,
            indexed_at: chrono::Utc::now().timestamp(),
        }
    }
}

/// DefinitionNode properties
///
/// CRITICAL: Uses definition_type field to maintain compatibility with:
/// - Enrichment system (filters by definition_type)
/// - Classification templates
/// - Frontend visualization (colors by definition_type)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DefinitionNodeProps {
    // === Identity ===
    /// Fully qualified name (primary key)
    pub fqn: String,
    /// Simple name
    pub name: String,
    /// Semantic type: "Class", "Method", "Function", etc.
    pub definition_type: String,
    /// Programming language
    pub language: String,

    // === Location ===
    /// File path containing this definition
    pub file_path: String,
    /// Start line number (1-indexed)
    pub start_line: i32,
    /// End line number (1-indexed)
    pub end_line: i32,
    /// Start byte offset
    pub start_byte: Option<i64>,
    /// End byte offset
    pub end_byte: Option<i64>,

    // === Hierarchy ===
    /// Parent definition FQN (for containment relationships)
    pub parent_fqn: Option<String>,
    /// Whether this is a dynamic node (user-defined, non-indexed)
    pub is_dynamic: bool,

    // === Type Info ===
    /// Return type for functions/methods
    pub return_type: Option<String>,
    /// Parameters as JSON array
    pub parameters_json: Option<String>,
    /// Super types (inheritance)
    pub super_types: Option<Vec<String>>,
    /// Access modifiers (public, private, static, async, etc.)
    pub modifiers: Option<Vec<String>>,
    /// Decorators/annotations
    pub decorators: Option<Vec<String>>,

    // === Documentation ===
    /// Docstring or comment
    pub docstring: Option<String>,
    /// Full signature for display
    pub signature: Option<String>,

    // === Metadata ===
    /// Project ID (tenant isolation)
    pub project_id: String,
    /// Timestamp when indexed
    pub indexed_at: i64,

    // === Enrichment Fields ===
    /// AI-generated summary
    pub summary: Option<String>,
    /// Business purpose description
    pub business_purpose: Option<String>,
    /// Keywords for search
    pub keywords: Option<Vec<String>>,
    /// Feature code assignment
    pub feature_code: Option<String>,
    /// Node classifications (via classification templates)
    pub node_classifications: Option<Vec<String>>,
    /// Enrichment status: "pending", "in_progress", "completed", "failed"
    pub enrichment_status: Option<String>,
    /// Timestamp when enriched
    pub enriched_at: Option<i64>,
    /// Custom enrichment data (JSON blob from templates)
    pub custom_enrichment_data: Option<String>,

    // === Vector Embedding ===
    /// Embedding vector for semantic search
    pub embedding: Option<Vec<f32>>,
}

impl DefinitionNodeProps {
    /// Create a new DefinitionNodeProps with minimal required fields
    pub fn new(
        fqn: String,
        name: String,
        definition_type: DefinitionType,
        language: String,
        file_path: String,
        start_line: i32,
        end_line: i32,
        project_id: String,
    ) -> Self {
        Self {
            fqn,
            name,
            definition_type: definition_type.as_str().to_string(),
            language,
            file_path,
            start_line,
            end_line,
            start_byte: None,
            end_byte: None,
            parent_fqn: None,
            is_dynamic: false,
            return_type: None,
            parameters_json: None,
            super_types: None,
            modifiers: None,
            decorators: None,
            docstring: None,
            signature: None,
            project_id,
            indexed_at: chrono::Utc::now().timestamp(),
            summary: None,
            business_purpose: None,
            keywords: None,
            feature_code: None,
            node_classifications: None,
            enrichment_status: None,
            enriched_at: None,
            custom_enrichment_data: None,
            embedding: None,
        }
    }

    /// Get the definition type as an enum
    pub fn get_definition_type(&self) -> DefinitionType {
        DefinitionType::from_str(&self.definition_type)
    }

    /// Check if this is a dynamic node
    pub fn is_dynamic_node(&self) -> bool {
        self.is_dynamic || self.definition_type == "DynamicNode"
    }
}

/// ImportedSymbolNode properties
///
/// Represents import statements and their resolution status.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportedSymbolNodeProps {
    /// Import type: "import", "from_import", "wildcard", "default", "named"
    pub import_type: String,
    /// The import path as written in code
    pub import_path: String,
    /// Imported name
    pub name: String,
    /// Alias if using 'as' keyword
    pub alias: Option<String>,

    // === Location ===
    /// File containing this import
    pub file_path: String,
    /// Start line number
    pub start_line: i32,
    /// End line number
    pub end_line: i32,
    /// Start byte offset
    pub start_byte: Option<i64>,
    /// End byte offset
    pub end_byte: Option<i64>,

    // === Resolution ===
    /// Target FQN if resolved to a definition
    pub resolved_fqn: Option<String>,
    /// Whether the import has been resolved
    pub is_resolved: bool,
    /// Whether this imports from an external package
    pub is_external: bool,

    // === Metadata ===
    /// Project ID (tenant isolation)
    pub project_id: String,
    /// Timestamp when indexed
    pub indexed_at: i64,
}

impl ImportedSymbolNodeProps {
    /// Create a new ImportedSymbolNodeProps
    pub fn new(
        import_type: String,
        import_path: String,
        name: String,
        file_path: String,
        start_line: i32,
        end_line: i32,
        project_id: String,
    ) -> Self {
        Self {
            import_type,
            import_path,
            name,
            alias: None,
            file_path,
            start_line,
            end_line,
            start_byte: None,
            end_byte: None,
            resolved_fqn: None,
            is_resolved: false,
            is_external: false,
            project_id,
            indexed_at: chrono::Utc::now().timestamp(),
        }
    }
}

/// ExternalPackage properties
///
/// Represents external dependencies (npm, pip, maven packages).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExternalPackageProps {
    /// Package name
    pub name: String,
    /// Version constraint (e.g., "^1.0.0", ">=2.0")
    pub version: Option<String>,
    /// Package registry: "npm", "pip", "maven", "cargo", "go", etc.
    pub registry: String,
    /// Whether package could be found in registry
    pub is_resolved: bool,
    /// Package homepage URL
    pub homepage: Option<String>,
    /// Package description
    pub description: Option<String>,
    /// Project ID (tenant isolation)
    pub project_id: String,
    /// Timestamp when indexed
    pub indexed_at: i64,
}

impl ExternalPackageProps {
    /// Create a new ExternalPackageProps
    pub fn new(name: String, registry: String, project_id: String) -> Self {
        Self {
            name,
            version: None,
            registry,
            is_resolved: false,
            homepage: None,
            description: None,
            project_id,
            indexed_at: chrono::Utc::now().timestamp(),
        }
    }
}

/// Feature properties
///
/// Represents business features for code organization.
/// Uses voyage-3.5 embedding (1024-dim) for semantic search.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeatureProps {
    /// Feature code (unique identifier like "AUTH", "PAYMENT")
    pub code: String,
    /// Human-readable name
    pub name: String,
    /// Description of the feature
    pub description: Option<String>,
    /// Category/domain
    pub category: Option<String>,
    /// Tenant ID (required for Feature nodes)
    pub tenant_id: String,
    /// Timestamp when indexed
    pub indexed_at: i64,
    /// Embedding vector (voyage-3.5, 1024-dim)
    pub embedding: Option<Vec<f32>>,
}

impl FeatureProps {
    /// Create a new FeatureProps
    pub fn new(code: String, name: String, tenant_id: String) -> Self {
        Self {
            code,
            name,
            description: None,
            category: None,
            tenant_id,
            indexed_at: chrono::Utc::now().timestamp(),
            embedding: None,
        }
    }
}

/// SummaryChunk properties
///
/// Stores chunked summary text with embeddings for semantic search.
/// Uses text-embedding-3-large (3072-dim).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SummaryChunkProps {
    /// Unique chunk identifier
    pub chunk_id: String,
    /// Summary text content
    pub content: String,
    /// FQN of source DefinitionNode
    pub source_fqn: String,
    /// Type of source: "Class", "Method", etc.
    pub source_type: String,
    /// Chunk index for multi-chunk summaries
    pub chunk_index: i32,
    /// Total number of chunks for this source
    pub total_chunks: Option<i32>,
    /// Project ID (tenant isolation)
    pub project_id: String,
    /// Timestamp when indexed
    pub indexed_at: i64,
    /// Embedding vector (text-embedding-3-large, 3072-dim)
    pub embedding: Option<Vec<f32>>,
}

impl SummaryChunkProps {
    /// Create a new SummaryChunkProps
    pub fn new(
        chunk_id: String,
        content: String,
        source_fqn: String,
        source_type: String,
        chunk_index: i32,
        project_id: String,
    ) -> Self {
        Self {
            chunk_id,
            content,
            source_fqn,
            source_type,
            chunk_index,
            total_chunks: None,
            project_id,
            indexed_at: chrono::Utc::now().timestamp(),
            embedding: None,
        }
    }
}

/// CodeChunk properties
///
/// Stores code chunks with embeddings for code search.
/// Uses voyage-code-3 (1024-dim).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CodeChunkProps {
    /// Unique chunk identifier
    pub chunk_id: String,
    /// Code text content
    pub content: String,
    /// File path containing this chunk
    pub file_path: String,
    /// Start line number
    pub start_line: i32,
    /// End line number
    pub end_line: i32,
    /// Programming language
    pub language: String,
    /// Chunk index for multi-chunk files
    pub chunk_index: i32,
    /// Total number of chunks for this file
    pub total_chunks: Option<i32>,
    /// Optional FQN if chunk belongs to a definition
    pub definition_fqn: Option<String>,
    /// Project ID (tenant isolation)
    pub project_id: String,
    /// Timestamp when indexed
    pub indexed_at: i64,
    /// Embedding vector (voyage-code-3, 1024-dim)
    pub embedding: Option<Vec<f32>>,
}

impl CodeChunkProps {
    /// Create a new CodeChunkProps
    pub fn new(
        chunk_id: String,
        content: String,
        file_path: String,
        start_line: i32,
        end_line: i32,
        language: String,
        chunk_index: i32,
        project_id: String,
    ) -> Self {
        Self {
            chunk_id,
            content,
            file_path,
            start_line,
            end_line,
            language,
            chunk_index,
            total_chunks: None,
            definition_fqn: None,
            project_id,
            indexed_at: chrono::Utc::now().timestamp(),
            embedding: None,
        }
    }
}

// ============================================================================
// UNIT TESTS
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_node_type_v2_as_str() {
        assert_eq!(NodeTypeV2::DirectoryNode.as_str(), "DirectoryNode");
        assert_eq!(NodeTypeV2::FileNode.as_str(), "FileNode");
        assert_eq!(NodeTypeV2::ExternalPackage.as_str(), "ExternalPackage");
        assert_eq!(NodeTypeV2::DefinitionNode.as_str(), "DefinitionNode");
        assert_eq!(NodeTypeV2::ImportedSymbolNode.as_str(), "ImportedSymbolNode");
        assert_eq!(NodeTypeV2::Feature.as_str(), "Feature");
        assert_eq!(NodeTypeV2::SummaryChunk.as_str(), "SummaryChunk");
        assert_eq!(NodeTypeV2::CodeChunk.as_str(), "CodeChunk");
    }

    #[test]
    fn test_node_type_v2_from_str() {
        assert_eq!(
            NodeTypeV2::from_str("DirectoryNode"),
            Some(NodeTypeV2::DirectoryNode)
        );
        assert_eq!(
            NodeTypeV2::from_str("DefinitionNode"),
            Some(NodeTypeV2::DefinitionNode)
        );
        assert_eq!(NodeTypeV2::from_str("Unknown"), None);
    }

    #[test]
    fn test_node_type_v2_from_legacy() {
        // Structural mappings
        assert_eq!(
            NodeTypeV2::from_legacy("Package"),
            NodeTypeV2::DirectoryNode
        );
        assert_eq!(NodeTypeV2::from_legacy("Folder"), NodeTypeV2::DirectoryNode);
        assert_eq!(NodeTypeV2::from_legacy("File"), NodeTypeV2::FileNode);

        // Code entity mappings
        assert_eq!(NodeTypeV2::from_legacy("Class"), NodeTypeV2::DefinitionNode);
        assert_eq!(
            NodeTypeV2::from_legacy("Function"),
            NodeTypeV2::DefinitionNode
        );
        assert_eq!(
            NodeTypeV2::from_legacy("Method"),
            NodeTypeV2::DefinitionNode
        );
        assert_eq!(
            NodeTypeV2::from_legacy("DynamicNode"),
            NodeTypeV2::DefinitionNode
        );

        // Embedding mappings
        assert_eq!(NodeTypeV2::from_legacy("Feature"), NodeTypeV2::Feature);
        assert_eq!(
            NodeTypeV2::from_legacy("SummaryChunk"),
            NodeTypeV2::SummaryChunk
        );
        assert_eq!(NodeTypeV2::from_legacy("CodeChunk"), NodeTypeV2::CodeChunk);
    }

    #[test]
    fn test_node_type_v2_embedding_dimension() {
        assert_eq!(NodeTypeV2::Feature.embedding_dimension(), Some(1024));
        assert_eq!(NodeTypeV2::SummaryChunk.embedding_dimension(), Some(3072));
        assert_eq!(NodeTypeV2::CodeChunk.embedding_dimension(), Some(1024));
        assert_eq!(NodeTypeV2::DefinitionNode.embedding_dimension(), Some(1024));
        assert_eq!(NodeTypeV2::DirectoryNode.embedding_dimension(), None);
        assert_eq!(NodeTypeV2::FileNode.embedding_dimension(), None);
    }

    #[test]
    fn test_node_type_v2_all() {
        let all_types = NodeTypeV2::all();
        assert_eq!(all_types.len(), 8);
    }

    #[test]
    fn test_definition_type_as_str() {
        assert_eq!(DefinitionType::Class.as_str(), "Class");
        assert_eq!(DefinitionType::Function.as_str(), "Function");
        assert_eq!(DefinitionType::Method.as_str(), "Method");
        assert_eq!(DefinitionType::Struct.as_str(), "Struct");
        assert_eq!(DefinitionType::Trait.as_str(), "Trait");
    }

    #[test]
    fn test_definition_type_from_str() {
        assert_eq!(DefinitionType::from_str("Class"), DefinitionType::Class);
        assert_eq!(
            DefinitionType::from_str("Function"),
            DefinitionType::Function
        );
        assert_eq!(DefinitionType::from_str("Unknown"), DefinitionType::Unknown);
        assert_eq!(
            DefinitionType::from_str("InvalidType"),
            DefinitionType::Unknown
        );
    }

    #[test]
    fn test_definition_type_is_enrichable() {
        assert!(DefinitionType::Class.is_enrichable());
        assert!(DefinitionType::Function.is_enrichable());
        assert!(DefinitionType::Method.is_enrichable());
        assert!(DefinitionType::Module.is_enrichable());
        assert!(DefinitionType::DynamicNode.is_enrichable());
        assert!(!DefinitionType::Field.is_enrichable());
        assert!(!DefinitionType::EnumConstant.is_enrichable());
    }

    #[test]
    fn test_definition_type_is_callable() {
        assert!(DefinitionType::Function.is_callable());
        assert!(DefinitionType::Method.is_callable());
        assert!(DefinitionType::Constructor.is_callable());
        assert!(DefinitionType::AsyncFunction.is_callable());
        assert!(DefinitionType::AsyncMethod.is_callable());
        assert!(DefinitionType::Lambda.is_callable());
        assert!(!DefinitionType::Class.is_callable());
        assert!(!DefinitionType::Field.is_callable());
    }

    #[test]
    fn test_definition_type_is_container() {
        assert!(DefinitionType::Class.is_container());
        assert!(DefinitionType::Module.is_container());
        assert!(DefinitionType::Interface.is_container());
        assert!(DefinitionType::Struct.is_container());
        assert!(!DefinitionType::Function.is_container());
        assert!(!DefinitionType::Method.is_container());
    }

    #[test]
    fn test_definition_type_from_gitlab_python() {
        assert_eq!(
            DefinitionType::from_gitlab_python("class"),
            DefinitionType::Class
        );
        assert_eq!(
            DefinitionType::from_gitlab_python("decorated_class"),
            DefinitionType::Class
        );
        assert_eq!(
            DefinitionType::from_gitlab_python("function"),
            DefinitionType::Function
        );
        assert_eq!(
            DefinitionType::from_gitlab_python("async_function"),
            DefinitionType::AsyncFunction
        );
        assert_eq!(
            DefinitionType::from_gitlab_python("method"),
            DefinitionType::Method
        );
        assert_eq!(
            DefinitionType::from_gitlab_python("lambda"),
            DefinitionType::Lambda
        );
    }

    #[test]
    fn test_definition_type_from_gitlab_java() {
        assert_eq!(
            DefinitionType::from_gitlab_java("class"),
            DefinitionType::Class
        );
        assert_eq!(
            DefinitionType::from_gitlab_java("interface"),
            DefinitionType::Interface
        );
        assert_eq!(
            DefinitionType::from_gitlab_java("enum"),
            DefinitionType::Enum
        );
        assert_eq!(
            DefinitionType::from_gitlab_java("method"),
            DefinitionType::Method
        );
        assert_eq!(
            DefinitionType::from_gitlab_java("constructor"),
            DefinitionType::Constructor
        );
    }

    #[test]
    fn test_definition_type_from_gitlab_rust() {
        assert_eq!(
            DefinitionType::from_gitlab_rust("struct"),
            DefinitionType::Struct
        );
        assert_eq!(
            DefinitionType::from_gitlab_rust("trait"),
            DefinitionType::Trait
        );
        assert_eq!(
            DefinitionType::from_gitlab_rust("impl"),
            DefinitionType::Impl
        );
        assert_eq!(
            DefinitionType::from_gitlab_rust("function"),
            DefinitionType::Function
        );
    }

    #[test]
    fn test_definition_type_all() {
        let all_types = DefinitionType::all();
        assert_eq!(all_types.len(), 24);
    }

    #[test]
    fn test_directory_node_props_new() {
        let props = DirectoryNodeProps::new(
            "src/lib".to_string(),
            "lib".to_string(),
            true,
            "project_123".to_string(),
        );
        assert_eq!(props.path, "src/lib");
        assert_eq!(props.name, "lib");
        assert!(props.is_package);
        assert_eq!(props.project_id, "project_123");
    }

    #[test]
    fn test_file_node_props_new() {
        let props = FileNodeProps::new(
            "src/main.rs".to_string(),
            "main.rs".to_string(),
            "rust".to_string(),
            "project_123".to_string(),
        );
        assert_eq!(props.path, "src/main.rs");
        assert_eq!(props.name, "main.rs");
        assert_eq!(props.language, "rust");
    }

    #[test]
    fn test_definition_node_props_new() {
        let props = DefinitionNodeProps::new(
            "src.main.MyClass".to_string(),
            "MyClass".to_string(),
            DefinitionType::Class,
            "python".to_string(),
            "src/main.py".to_string(),
            10,
            50,
            "project_123".to_string(),
        );
        assert_eq!(props.fqn, "src.main.MyClass");
        assert_eq!(props.name, "MyClass");
        assert_eq!(props.definition_type, "Class");
        assert!(!props.is_dynamic);
        assert_eq!(props.get_definition_type(), DefinitionType::Class);
    }

    #[test]
    fn test_imported_symbol_node_props_new() {
        let props = ImportedSymbolNodeProps::new(
            "from_import".to_string(),
            "os.path".to_string(),
            "join".to_string(),
            "src/main.py".to_string(),
            1,
            1,
            "project_123".to_string(),
        );
        assert_eq!(props.import_type, "from_import");
        assert_eq!(props.import_path, "os.path");
        assert_eq!(props.name, "join");
        assert!(!props.is_resolved);
        assert!(!props.is_external);
    }

    #[test]
    fn test_feature_props_new() {
        let props =
            FeatureProps::new("AUTH".to_string(), "Authentication".to_string(), "tenant_1".to_string());
        assert_eq!(props.code, "AUTH");
        assert_eq!(props.name, "Authentication");
        assert_eq!(props.tenant_id, "tenant_1");
    }
}
