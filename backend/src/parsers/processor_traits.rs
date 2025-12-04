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
}

impl ProcessingResult {
    /// Create a new empty result.
    pub fn new() -> Self {
        Self {
            entities_count: 0,
            relationships_count: 0,
            warnings: Vec::new(),
        }
    }

    /// Merge another result into this one.
    pub fn merge(&mut self, other: ProcessingResult) {
        self.entities_count += other.entities_count;
        self.relationships_count += other.relationships_count;
        self.warnings.extend(other.warnings);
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
    fn extract_functions(&self, root: Node, source: &[u8], language: Language) -> Vec<FunctionDef>;

    /// Extract class definitions from an AST.
    fn extract_classes(&self, root: Node, source: &[u8], language: Language) -> Vec<ClassDef>;
}

/// Trait for import processors that resolve module dependencies.
pub trait ImportProcessor: Send + Sync {
    /// Process import statements in a file.
    fn process_imports(
        &self,
        file_path: &Path,
        tree: &tree_sitter::Tree,
        source: &[u8],
        language: Language,
    ) -> ParserResult<ProcessingResult>;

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
    pub base_classes: Vec<String>,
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
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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
