//! Traits for code processors.
//!
//! This module defines the interfaces for different processor types
//! that analyze source code and extract entities/relationships.

use std::path::{Path, PathBuf};
use tree_sitter::Node;

use super::error::ParserResult;
use super::language_config::Language;

/// Result of processing a file.
#[derive(Debug, Clone)]
pub struct ProcessingResult {
    /// Entities extracted (functions, classes, etc.)
    pub entities_count: usize,
    /// Relationships created (calls, imports, etc.)
    pub relationships_count: usize,
    /// Processing errors (non-fatal)
    pub warnings: Vec<String>,
    /// Additional metadata counts (e.g., packages, folders, files)
    pub metadata: ProcessingMetadata,
}

/// Additional metadata for processing results.
#[derive(Debug, Clone, Default)]
pub struct ProcessingMetadata {
    /// Number of packages found (for structure processing)
    pub packages_count: usize,
    /// Number of folders found (for structure processing)
    pub folders_count: usize,
    /// Number of files found (for structure processing)
    pub files_count: usize,
    /// Number of modules found
    pub modules_count: usize,
    /// Number of functions found
    pub functions_count: usize,
    /// Number of classes found
    pub classes_count: usize,
    /// Number of methods found
    pub methods_count: usize,
}

impl ProcessingResult {
    /// Create a new empty result.
    pub fn new() -> Self {
        Self {
            entities_count: 0,
            relationships_count: 0,
            warnings: Vec::new(),
            metadata: ProcessingMetadata::default(),
        }
    }

    /// Create a result with structure counts.
    pub fn with_structure(packages: usize, folders: usize, files: usize) -> Self {
        Self {
            entities_count: packages + folders + files,
            relationships_count: 0,
            warnings: Vec::new(),
            metadata: ProcessingMetadata {
                packages_count: packages,
                folders_count: folders,
                files_count: files,
                ..Default::default()
            },
        }
    }

    /// Merge another result into this one.
    pub fn merge(&mut self, other: ProcessingResult) {
        self.entities_count += other.entities_count;
        self.relationships_count += other.relationships_count;
        self.warnings.extend(other.warnings);
        self.metadata.packages_count += other.metadata.packages_count;
        self.metadata.folders_count += other.metadata.folders_count;
        self.metadata.files_count += other.metadata.files_count;
        self.metadata.modules_count += other.metadata.modules_count;
        self.metadata.functions_count += other.metadata.functions_count;
        self.metadata.classes_count += other.metadata.classes_count;
        self.metadata.methods_count += other.metadata.methods_count;
    }
}

impl Default for ProcessingResult {
    fn default() -> Self {
        Self::new()
    }
}

/// Trait for structure processors that create project hierarchy.
///
/// Processes folders, packages, and file structures.
pub trait StructureProcessor: Send + Sync {
    /// Process project structure and create hierarchy nodes.
    fn process_structure(&self, repo_path: &Path) -> ParserResult<ProcessingResult>;

    /// Process a single folder.
    fn process_folder(&self, folder_path: &Path) -> ParserResult<ProcessingResult>;
}

/// Trait for definition processors that extract code entities.
///
/// Extracts functions, classes, methods, fields, and other definitions.
pub trait DefinitionProcessor: Send + Sync {
    /// Process a file and extract all definitions.
    fn process_file(
        &self,
        file_path: &Path,
        tree: &tree_sitter::Tree,
        source: &[u8],
        language: Language,
    ) -> ParserResult<ProcessingResult>;

    /// Extract function definitions from an AST.
    fn extract_functions(&self, root: Node, source: &[u8], language: Language, file_path: &Path) -> Vec<FunctionDef>;

    /// Extract class definitions from an AST.
    fn extract_classes(&self, root: Node, source: &[u8], language: Language, file_path: &Path) -> Vec<ClassDef>;

    /// Resolve external packages after all files have been processed.
    ///
    /// Creates ExternalPackage nodes for types that were referenced in
    /// USES_TYPE, DEPENDS_ON, or INHERITS relationships but are not
    /// defined in the codebase.
    ///
    /// Returns the number of external packages created.
    fn resolve_external_packages(&self) -> usize;

    /// Flush pending type relationships after all files have been processed.
    ///
    /// This creates all USES_TYPE and DEPENDS_ON relationships that were
    /// collected during `process_file` calls. The relationships are deferred
    /// to ensure SimpleNameLookup is fully populated, enabling proper
    /// type resolution from simple names to fully qualified names.
    ///
    /// # Returns
    ///
    /// The number of relationships created.
    fn flush_type_relationships(&self) -> usize;
}

/// Trait for import processors that resolve module dependencies.
pub trait ImportProcessor: Send + Sync {
    /// Process import statements in a file.
    ///
    /// This method extracts imports, registers them in the ImportRegistry,
    /// and creates IMPORTS/DEPENDS_ON_EXTERNAL relationships in the graph.
    fn process_imports(
        &self,
        file_path: &Path,
        tree: &tree_sitter::Tree,
        source: &[u8],
        language: Language,
    ) -> ParserResult<ProcessingResult>;

    /// Extract and register imports WITHOUT creating graph relationships.
    ///
    /// This is used in Pass 1.5 to populate the ImportRegistry before
    /// DefinitionProcessor runs in Pass 2. This allows DefinitionProcessor
    /// to resolve type names to fully qualified names when creating
    /// USES_TYPE and DEPENDS_ON relationships.
    ///
    /// The actual IMPORTS relationships are created later in Pass 3
    /// via `process_imports`.
    fn extract_and_register_imports(
        &self,
        file_path: &Path,
        tree: &tree_sitter::Tree,
        source: &[u8],
        language: Language,
    ) -> ParserResult<()>;

    /// Resolve an import path to a qualified name.
    fn resolve_import(&self, import_path: &str, file_path: &Path) -> Option<String>;
}

/// Trait for call processors that create function call relationships.
pub trait CallProcessor: Send + Sync {
    /// Process a file and extract all function calls.
    fn process_calls(
        &self,
        file_path: &Path,
        tree: &tree_sitter::Tree,
        source: &[u8],
        language: Language,
    ) -> ParserResult<ProcessingResult>;

    /// Extract call expressions from an AST.
    fn extract_calls(&self, root: Node, source: &[u8], language: Language) -> Vec<CallSite>;
}

/// Trait for type inference engines.
pub trait TypeInferenceEngine: Send + Sync {
    /// Infer the type of an expression at a specific node.
    fn infer_type(
        &self,
        node: Node,
        source: &[u8],
        file_path: &Path,
        language: Language,
    ) -> Option<TypeInfo>;

    /// Get the qualified name of a type.
    fn resolve_type_qualified_name(&self, type_name: &str, file_path: &Path) -> Option<String>;
}

// ========================================================================
// Data Structures
// ========================================================================

/// Function definition metadata.
#[derive(Debug, Clone)]
pub struct FunctionDef {
    pub qualified_name: String,
    pub simple_name: String,
    pub file_path: PathBuf,
    pub start_line: usize,
    pub end_line: usize,
    pub parameters: Vec<Parameter>,
    pub return_type: Option<String>,
    pub is_async: bool,
    pub is_generator: bool,
    pub docstring: Option<String>,
}

/// Class definition metadata.
#[derive(Debug, Clone)]
pub struct ClassDef {
    pub qualified_name: String,
    pub simple_name: String,
    pub file_path: PathBuf,
    pub start_line: usize,
    pub end_line: usize,
    /// Parent classes (extends relationship) - creates INHERITS edges
    pub base_classes: Vec<String>,
    /// Implemented interfaces (implements relationship) - creates IMPLEMENTS edges
    /// Separated from base_classes to distinguish inheritance types
    pub interfaces: Vec<String>,
    pub methods: Vec<String>, // Method qualified names
    pub fields: Vec<Field>,
    pub is_abstract: bool,
    pub docstring: Option<String>,
}

/// Function parameter metadata.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Parameter {
    pub name: String,
    pub type_annotation: Option<String>,
    pub default_value: Option<String>,
    pub is_variadic: bool,
}

/// Class field metadata.
#[derive(Debug, Clone)]
pub struct Field {
    pub name: String,
    pub type_annotation: Option<String>,
    pub is_static: bool,
    pub is_final: bool,
}

/// Call site metadata.
#[derive(Debug, Clone)]
pub struct CallSite {
    pub caller_qualified_name: String,
    pub callee_simple_name: String,
    pub file_path: PathBuf,
    pub line: usize,
    pub column: usize,
    pub call_type: CallType,
}

/// Type of function call.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CallType {
    /// Direct function call: foo()
    Direct,
    /// Method call: obj.method()
    Method,
    /// Constructor call: new Class()
    Constructor,
    /// Static method: Class.staticMethod()
    StaticMethod,
}

/// Type information.
#[derive(Debug, Clone)]
pub struct TypeInfo {
    pub qualified_name: String,
    pub is_builtin: bool,
    pub generic_params: Vec<TypeInfo>,
    pub confidence: f32, // 0.0 to 1.0
}

impl TypeInfo {
    /// Create a new type info with high confidence.
    pub fn certain(qualified_name: String) -> Self {
        Self {
            qualified_name,
            is_builtin: false,
            generic_params: Vec::new(),
            confidence: 1.0,
        }
    }

    /// Create a new type info with low confidence (inferred).
    pub fn inferred(qualified_name: String, confidence: f32) -> Self {
        Self {
            qualified_name,
            is_builtin: false,
            generic_params: Vec::new(),
            confidence,
        }
    }

    /// Create a builtin type.
    pub fn builtin(name: &str) -> Self {
        Self {
            qualified_name: name.to_string(),
            is_builtin: true,
            generic_params: Vec::new(),
            confidence: 1.0,
        }
    }
}
