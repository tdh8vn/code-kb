//! ImportProcessor - Handles parsing and resolution of import statements.
//!
//! This module provides functionality to:
//! - Parse import statements from AST using YAML rules via RuleBasedExtractor
//! - Resolve module paths (local, stdlib, external)
//! - Build import mappings: local_name → full_qualified_name
//! - Create IMPORTS relationships in the graph
//!
//! # Migration Status: COMPLETED
//!
//! This module now uses `crate::parsers::rules::RuleBasedExtractor` for declarative
//! YAML-based import extraction. The legacy language-specific extractors in
//! `import_extractors/` are deprecated but kept for reference.
//!
//! Architecture:
//! ```text
//! ImportProcessor (Orchestrator)
//! ├── ImportExtractor (trait, per-language)
//! │   ├── JavaImportExtractor
//! │   ├── PythonImportExtractor
//! │   └── ...
//! ├── ModuleResolver (shared logic)
//! └── ImportRegistry (storage)
//! ```

#![allow(deprecated)]

pub mod import_extractors;

use std::collections::HashMap;
use std::path::PathBuf;
use tree_sitter::Node;

use crate::parsers::language_config::Language;
use crate::parsers::rules::{RuleBasedExtractor, ImportInfo};

pub use import_extractors::{JavaImportExtractor, PythonImportExtractor};

/// Represents a single import statement.
///
/// Example:
/// ```python
/// from os.path import join as path_join
/// ```
/// Creates an Import:
/// - local_name: "path_join"
/// - full_qualified_name: "os.path.join"
/// - import_type: ImportType::Function
/// - source_module: "os.path"
/// - is_wildcard: false
/// - alias: Some("path_join")
#[derive(Debug, Clone, PartialEq)]
pub struct Import {
    /// The local name used in the importing module.
    /// Example: "join" in `from os.path import join`
    pub local_name: String,

    /// The fully qualified name of the imported entity.
    /// Example: "os.path.join" for `from os.path import join`
    pub full_qualified_name: String,

    /// The type of import (Module, Class, Function, etc.)
    pub import_type: ImportType,

    /// The source module this import comes from.
    /// Example: "os.path" for `from os.path import join`
    pub source_module: String,

    /// Whether this is a wildcard import (e.g., `from module import *`)
    pub is_wildcard: bool,

    /// Optional alias for the import.
    /// Example: "np" in `import numpy as np`
    pub alias: Option<String>,

    /// Line number where the import appears
    pub line_number: usize,
}

/// Type of import statement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImportType {
    /// Module import: `import os`
    Module,

    /// Class import: `from module import ClassName`
    Class,

    /// Function import: `from module import function_name`
    Function,

    /// Static import (Java): `import static java.lang.Math.PI`
    Static,

    /// Wildcard import: `from module import *`
    Wildcard,

    /// Side-effect import (JS): `import './styles.css'`
    SideEffect,

    /// Default export import (JS/TS): `import x from 'y'`
    Default,

    /// Namespace import (JS/TS): `import * as x from 'y'`
    Namespace,

    /// Named import (JS/TS): `import { x } from 'y'`
    Named,

    /// CommonJS require (JS): `const x = require('y')`
    CommonJS,

    /// Re-export (JS/TS): `export { x } from 'y'`
    ReExport,

    /// Wildcard re-export (JS/TS): `export * from 'y'`
    WildcardReExport,

    /// Extern crate (Rust): `extern crate x`
    ExternCrate,

    /// Crate-local import (Rust): `use crate::...`
    CrateLocal,

    /// Super-relative import (Rust): `use super::...`
    SuperRelative,

    /// Self-relative import (Rust): `use self::...`
    SelfRelative,

    /// Standard library import (Rust): `use std::...`
    Std,

    /// External crate import (Rust)
    External,

    /// Unknown type (fallback)
    Unknown,
}

/// Mapping of imports for a single module/file.
///
/// Contains all imports that a module makes, along with metadata.
#[derive(Debug, Clone)]
pub struct ImportMapping {
    /// The qualified name of the module making the imports.
    /// Example: "myproject.services.payment_service"
    pub module_qn: String,

    /// The file path of the module.
    pub file_path: PathBuf,

    /// Language of the module.
    pub language: Language,

    /// List of all imports in this module.
    pub imports: Vec<Import>,

    /// Package/module context (for resolving relative imports).
    /// Example: "myproject.services" for a file in services/payment_service.py
    pub package_context: Option<String>,
}

impl ImportMapping {
    /// Create a new ImportMapping.
    pub fn new(module_qn: String, file_path: PathBuf, language: Language) -> Self {
        Self {
            module_qn,
            file_path,
            language,
            imports: Vec::new(),
            package_context: None,
        }
    }

    /// Add an import to this mapping.
    pub fn add_import(&mut self, import: Import) {
        self.imports.push(import);
    }

    /// Get all imports for this module.
    pub fn get_imports(&self) -> &[Import] {
        &self.imports
    }

    /// Check if this module imports a specific entity.
    pub fn imports_entity(&self, entity_qn: &str) -> bool {
        self.imports
            .iter()
            .any(|imp| imp.full_qualified_name == entity_qn)
    }

    /// Get the local name for an imported entity.
    ///
    /// Example: If `import numpy as np`, then `get_local_name("numpy")` returns `Some("np")`
    pub fn get_local_name(&self, full_qn: &str) -> Option<&str> {
        self.imports
            .iter()
            .find(|imp| imp.full_qualified_name == full_qn)
            .map(|imp| imp.local_name.as_str())
    }

    /// Check if this module has wildcard imports.
    pub fn has_wildcard_imports(&self) -> bool {
        self.imports.iter().any(|imp| imp.is_wildcard)
    }
}

/// Trait for language-specific import extraction.
///
/// Each language implements this trait to handle its specific import syntax.
pub trait ImportExtractor {
    /// Extract imports from an AST node.
    ///
    /// # Arguments
    /// * `root` - The root AST node (typically the entire file)
    /// * `source` - The source code bytes
    /// * `file_path` - The path to the source file
    /// * `module_qn` - The qualified name of the module being parsed
    ///
    /// # Returns
    /// A vector of Import structs representing all imports found in the file.
    fn extract_imports(
        &self,
        root: Node,
        source: &[u8],
        file_path: &PathBuf,
        module_qn: &str,
    ) -> Vec<Import>;

    /// Get the language this extractor handles.
    fn language(&self) -> Language;
}

/// Module resolver for determining module types and paths.
///
/// Handles:
/// - Local module detection (filesystem-based)
/// - Standard library detection (using stdlib_lists)
/// - External package detection
/// - Relative import resolution
pub struct ModuleResolver {
    /// Root path of the repository/project
    repo_path: PathBuf,

    /// Project name for prefixing local modules
    project_name: String,

    /// Cache of resolved modules to avoid repeated filesystem checks
    resolution_cache: HashMap<String, ModuleResolution>,
}

/// Result of module resolution.
#[derive(Debug, Clone, PartialEq)]
pub enum ModuleResolution {
    /// Local module within the project (qualified name)
    Local(String),

    /// Standard library module
    Stdlib,

    /// External package (third-party)
    External,

    /// Unknown/unresolved
    Unknown,
}

impl ModuleResolver {
    /// Create a new ModuleResolver.
    pub fn new(repo_path: PathBuf, project_name: String) -> Self {
        Self {
            repo_path,
            project_name,
            resolution_cache: HashMap::new(),
        }
    }

    /// Resolve a module name to determine its type.
    ///
    /// # Arguments
    /// * `module_name` - The module name to resolve (e.g., "os", "./utils", "numpy")
    /// * `language` - The language of the importing module
    /// * `current_module_qn` - The qualified name of the module making the import
    ///
    /// # Returns
    /// A ModuleResolution indicating whether the module is Local, Stdlib, External, or Unknown.
    pub fn resolve_module(
        &mut self,
        module_name: &str,
        language: Language,
        current_module_qn: &str,
    ) -> ModuleResolution {
        // Check cache first
        let cache_key = format!("{}:{}:{}", module_name, language.name(), current_module_qn);
        if let Some(resolution) = self.resolution_cache.get(&cache_key) {
            return resolution.clone();
        }

        // Perform resolution
        let resolution = self.resolve_module_internal(module_name, language, current_module_qn);

        // Cache result
        self.resolution_cache.insert(cache_key, resolution.clone());

        resolution
    }

    /// Internal resolution logic.
    fn resolve_module_internal(
        &self,
        module_name: &str,
        language: Language,
        current_module_qn: &str,
    ) -> ModuleResolution {
        // Check if it's a standard library module
        if crate::parsers::stdlib_lists::is_stdlib_module(module_name, language) {
            return ModuleResolution::Stdlib;
        }

        // Check if it's a relative import
        if self.is_relative_import(module_name, language) {
            return self.resolve_relative_import(module_name, current_module_qn, language);
        }

        // Check if it's a local module
        if self.is_local_module(module_name, language) {
            let local_qn = self.build_local_qualified_name(module_name, language);
            return ModuleResolution::Local(local_qn);
        }

        // Otherwise, treat as external package
        ModuleResolution::External
    }

    /// Check if a module name represents a relative import.
    fn is_relative_import(&self, module_name: &str, language: Language) -> bool {
        match language {
            Language::Python => {
                // Python: starts with . or ..
                module_name.starts_with('.')
            }
            Language::JavaScript | Language::TypeScript => {
                // JavaScript/TypeScript: starts with ./ or ../
                module_name.starts_with("./") || module_name.starts_with("../")
            }
            Language::Rust => {
                // Rust: super, self, crate keywords
                module_name.starts_with("super::")
                    || module_name.starts_with("self::")
                    || module_name.starts_with("crate::")
            }
            _ => false,
        }
    }

    /// Resolve a relative import to an absolute qualified name.
    fn resolve_relative_import(
        &self,
        relative_path: &str,
        current_module_qn: &str,
        language: Language,
    ) -> ModuleResolution {
        match language {
            Language::Python => self.resolve_python_relative(relative_path, current_module_qn),
            Language::JavaScript | Language::TypeScript => {
                self.resolve_js_relative(relative_path, current_module_qn)
            }
            Language::Rust => self.resolve_rust_relative(relative_path, current_module_qn),
            _ => ModuleResolution::Unknown,
        }
    }

    /// Resolve Python relative imports.
    ///
    /// Examples:
    /// - `from . import module` (current package)
    /// - `from .. import parent` (parent package)
    /// - `from ...grandparent import foo` (grandparent package)
    fn resolve_python_relative(
        &self,
        relative_path: &str,
        current_module_qn: &str,
    ) -> ModuleResolution {
        // Count leading dots
        let dots = relative_path.chars().take_while(|&c| c == '.').count();

        if dots == 0 {
            return ModuleResolution::Unknown;
        }

        // Split current module into parts
        let mut parts: Vec<&str> = current_module_qn.split('.').collect();

        // Remove filename (last part) to get package
        if !parts.is_empty() {
            parts.pop();
        }

        // Go up the hierarchy based on dot count
        for _ in 1..dots {
            if parts.is_empty() {
                return ModuleResolution::Unknown;
            }
            parts.pop();
        }

        // Add the rest of the import path
        let rest = relative_path.trim_start_matches('.');
        if !rest.is_empty() {
            for part in rest.split('.') {
                if !part.is_empty() {
                    parts.push(part);
                }
            }
        }

        let resolved_qn = parts.join(".");
        ModuleResolution::Local(resolved_qn)
    }

    /// Resolve JavaScript/TypeScript relative imports.
    fn resolve_js_relative(
        &self,
        relative_path: &str,
        current_module_qn: &str,
    ) -> ModuleResolution {
        // JavaScript relative imports like "./utils" or "../services/payment"
        let mut parts: Vec<&str> = current_module_qn.split('.').collect();

        // Remove filename to get directory
        if !parts.is_empty() {
            parts.pop();
        }

        // Process path segments
        let path_parts: Vec<&str> = relative_path.split('/').collect();
        for part in path_parts {
            match part {
                "." => {
                    // Current directory, do nothing
                }
                ".." => {
                    // Parent directory
                    if !parts.is_empty() {
                        parts.pop();
                    }
                }
                "" => {
                    // Empty part (from leading ./ or trailing /), skip
                }
                _ => {
                    // Add to path, removing file extension
                    let clean_part = part
                        .trim_end_matches(".js")
                        .trim_end_matches(".ts")
                        .trim_end_matches(".jsx")
                        .trim_end_matches(".tsx");
                    parts.push(clean_part);
                }
            }
        }

        let resolved_qn = parts.join(".");
        ModuleResolution::Local(resolved_qn)
    }

    /// Resolve Rust relative imports.
    fn resolve_rust_relative(
        &self,
        relative_path: &str,
        current_module_qn: &str,
    ) -> ModuleResolution {
        if relative_path.starts_with("crate::") {
            // Crate-relative: starts from crate root
            let path = relative_path.strip_prefix("crate::").unwrap_or(relative_path);
            let qn = format!("{}.{}", self.project_name, path.replace("::", "."));
            return ModuleResolution::Local(qn);
        }

        if relative_path.starts_with("self::") {
            // Self-relative: current module
            let path = relative_path.strip_prefix("self::").unwrap_or(relative_path);
            let qn = format!("{}.{}", current_module_qn, path.replace("::", "."));
            return ModuleResolution::Local(qn);
        }

        if relative_path.starts_with("super::") {
            // Super-relative: parent module
            let mut parts: Vec<String> = current_module_qn.split('.').map(|s| s.to_string()).collect();
            if !parts.is_empty() {
                parts.pop();
            }
            let path = relative_path.strip_prefix("super::").unwrap_or(relative_path);
            let path_normalized = path.replace("::", ".");
            parts.push(path_normalized);
            let qn = parts.join(".");
            return ModuleResolution::Local(qn);
        }

        ModuleResolution::Unknown
    }

    /// Check if a module exists locally in the filesystem.
    fn is_local_module(&self, module_name: &str, language: Language) -> bool {
        match language {
            Language::Python => self.check_python_module(module_name),
            Language::JavaScript | Language::TypeScript => self.check_js_module(module_name),
            Language::Java => self.check_java_module(module_name),
            _ => false,
        }
    }

    /// Check if a Python module exists in the project.
    fn check_python_module(&self, module_name: &str) -> bool {
        // Convert module name to file path: os.path → os/path.py or os/path/__init__.py
        let path_parts: Vec<&str> = module_name.split('.').collect();
        let file_path = path_parts.join("/");

        // Check for .py file
        let py_file = self.repo_path.join(format!("{}.py", file_path));
        if py_file.exists() {
            return true;
        }

        // Check for __init__.py in directory
        let init_file = self.repo_path.join(&file_path).join("__init__.py");
        init_file.exists()
    }

    /// Check if a JavaScript/TypeScript module exists in the project.
    fn check_js_module(&self, module_name: &str) -> bool {
        let path_parts: Vec<&str> = module_name.split('.').collect();
        let file_path = path_parts.join("/");

        // Check for various JavaScript file extensions
        let extensions = [".js", ".ts", ".jsx", ".tsx", "/index.js", "/index.ts"];
        for ext in &extensions {
            let full_path = self.repo_path.join(format!("{}{}", file_path, ext));
            if full_path.exists() {
                return true;
            }
        }

        false
    }

    /// Check if a Java module (class) exists in the project.
    fn check_java_module(&self, module_name: &str) -> bool {
        // Convert package.Class to package/Class.java
        let path = module_name.replace('.', "/");
        let java_file = self.repo_path.join(format!("{}.java", path));
        java_file.exists()
    }

    /// Build a local qualified name by prefixing with project name.
    fn build_local_qualified_name(&self, module_name: &str, _language: Language) -> String {
        format!("{}.{}", self.project_name, module_name)
    }

    /// Clear the resolution cache (useful for testing or when filesystem changes).
    pub fn clear_cache(&mut self) {
        self.resolution_cache.clear();
    }
}

/// Storage and registry for import mappings.
///
/// Manages import information for all modules in the project.
pub struct ImportRegistry {
    /// Map of module qualified name → ImportMapping
    mappings: HashMap<String, ImportMapping>,
}

impl ImportRegistry {
    /// Create a new ImportRegistry.
    pub fn new() -> Self {
        Self {
            mappings: HashMap::new(),
        }
    }

    /// Register imports for a module.
    pub fn register(&mut self, mapping: ImportMapping) {
        self.mappings.insert(mapping.module_qn.clone(), mapping);
    }

    /// Get import mapping for a module.
    pub fn get(&self, module_qn: &str) -> Option<&ImportMapping> {
        self.mappings.get(module_qn)
    }

    /// Get all import mappings.
    pub fn get_all(&self) -> &HashMap<String, ImportMapping> {
        &self.mappings
    }

    /// Remove imports for a module (used when file is deleted or modified).
    pub fn remove(&mut self, module_qn: &str) -> Option<ImportMapping> {
        self.mappings.remove(module_qn)
    }

    /// Get all modules that import a specific entity.
    ///
    /// Example: Find all modules that import "os.path.join"
    pub fn get_importers(&self, entity_qn: &str) -> Vec<&str> {
        self.mappings
            .values()
            .filter(|mapping| mapping.imports_entity(entity_qn))
            .map(|mapping| mapping.module_qn.as_str())
            .collect()
    }

    /// Check if a module imports another module.
    pub fn imports(&self, importer: &str, imported: &str) -> bool {
        self.mappings
            .get(importer)
            .map(|mapping| mapping.imports_entity(imported))
            .unwrap_or(false)
    }

    /// Resolve a local symbol name to its fully qualified name in a module.
    ///
    /// Example: In a module that has `from os.path import join`,
    /// `resolve_symbol("module.main", "join")` returns `Some("os.path.join")`
    pub fn resolve_symbol(&self, module_qn: &str, symbol_name: &str) -> Option<String> {
        let mapping = self.mappings.get(module_qn)?;
        for import in &mapping.imports {
            if import.local_name == symbol_name {
                return Some(import.full_qualified_name.clone());
            }
            // Check if alias matches
            if let Some(alias) = &import.alias {
                if alias == symbol_name {
                    return Some(import.full_qualified_name.clone());
                }
            }
        }
        None
    }

    /// Get import mapping by file path.
    pub fn get_by_file(&self, file_path: &std::path::Path) -> Option<&ImportMapping> {
        self.mappings.values().find(|m| m.file_path == file_path)
    }

    /// Clear all import mappings.
    pub fn clear(&mut self) {
        self.mappings.clear();
    }

    /// Get total number of import mappings.
    pub fn len(&self) -> usize {
        self.mappings.len()
    }

    /// Check if registry is empty.
    pub fn is_empty(&self) -> bool {
        self.mappings.is_empty()
    }
}

impl Default for ImportRegistry {
    fn default() -> Self {
        Self::new()
    }
}

// ============================================================================
// ImportProcessorImpl
// ============================================================================

use std::path::Path;
use std::sync::{Arc, RwLock};

use crate::parsers::error::ParserResult;
use crate::parsers::factory::SharedIngestor;
use crate::parsers::processor_traits::{ImportProcessor, ProcessingResult};

/// Shared import registry for cross-file import resolution.
pub type SharedImportRegistry = Arc<RwLock<ImportRegistry>>;

/// Implementation of ImportProcessor.
///
/// Processes import statements and creates IMPORTS relationships in the graph.
pub struct ImportProcessorImpl {
    /// Graph ingestor for creating relationships.
    ingestor: SharedIngestor,

    /// Repository root path.
    repo_path: PathBuf,

    /// Project name for qualified name prefix.
    project_name: String,

    /// Module resolver for determining import types.
    module_resolver: RwLock<ModuleResolver>,

    /// Import registry for storing parsed imports.
    import_registry: SharedImportRegistry,

    /// Rule-based extractor for YAML-based import extraction.
    rule_extractor: RuleBasedExtractor,
}

impl ImportProcessorImpl {
    /// Create a new ImportProcessorImpl.
    pub fn new(
        ingestor: SharedIngestor,
        repo_path: PathBuf,
        project_name: String,
    ) -> Self {
        let module_resolver = ModuleResolver::new(repo_path.clone(), project_name.clone());

        Self {
            ingestor,
            repo_path,
            project_name,
            module_resolver: RwLock::new(module_resolver),
            import_registry: Arc::new(RwLock::new(ImportRegistry::new())),
            rule_extractor: RuleBasedExtractor::new(),
        }
    }

    /// Create with a shared import registry.
    pub fn with_registry(
        ingestor: SharedIngestor,
        repo_path: PathBuf,
        project_name: String,
        import_registry: SharedImportRegistry,
    ) -> Self {
        let module_resolver = ModuleResolver::new(repo_path.clone(), project_name.clone());

        Self {
            ingestor,
            repo_path,
            project_name,
            module_resolver: RwLock::new(module_resolver),
            import_registry,
            rule_extractor: RuleBasedExtractor::new(),
        }
    }

    /// Get the import registry.
    pub fn import_registry(&self) -> SharedImportRegistry {
        Arc::clone(&self.import_registry)
    }

    /// Calculate the module qualified name from file path.
    fn calculate_module_qn(&self, file_path: &Path) -> Option<String> {
        let relative = file_path.strip_prefix(&self.repo_path).ok()?;

        let mut parts: Vec<String> = Vec::new();
        parts.push(self.project_name.clone());

        for component in relative.components() {
            if let std::path::Component::Normal(os_str) = component {
                if let Some(s) = os_str.to_str() {
                    // Handle special file names
                    let name = s
                        .trim_end_matches(".py")
                        .trim_end_matches(".java")
                        .trim_end_matches(".js")
                        .trim_end_matches(".ts")
                        .trim_end_matches(".jsx")
                        .trim_end_matches(".tsx")
                        .trim_end_matches(".rs")
                        .trim_end_matches(".c")
                        .trim_end_matches(".h")
                        .trim_end_matches(".cpp")
                        .trim_end_matches(".hpp")
                        .trim_end_matches(".cc")
                        .trim_end_matches(".hh")
                        .trim_end_matches(".cxx")
                        .trim_end_matches(".hxx");

                    // Skip __init__.py, mod.rs, index.js - use parent as module
                    if name == "__init__" || name == "mod" || name == "index" {
                        continue;
                    }

                    parts.push(name.to_string());
                }
            }
        }

        Some(parts.join("."))
    }

    /// Extract imports using the rule-based extractor.
    ///
    /// Uses YAML rules via RuleBasedExtractor for declarative import extraction,
    /// then converts ImportInfo to the Import struct used by this processor.
    fn extract_imports(
        &self,
        _root: tree_sitter::Node,
        source: &[u8],
        file_path: &Path,
        _module_qn: &str,
        language: Language,
    ) -> Vec<Import> {
        let source_str = std::str::from_utf8(source).unwrap_or("");
        let file_path_str = file_path.to_string_lossy();

        match self.rule_extractor.extract_imports(language, source_str, &file_path_str) {
            Ok(import_infos) => {
                import_infos
                    .into_iter()
                    .map(|info| convert_import_info_to_import(info, language))
                    .collect()
            }
            Err(e) => {
                log::debug!(
                    "Rule-based import extraction failed for {:?} in {}: {}",
                    language,
                    file_path_str,
                    e
                );
                Vec::new()
            }
        }
    }

    /// Resolve imports and create IMPORTS relationships.
    fn process_imports_internal(
        &self,
        imports: &[Import],
        module_qn: &str,
        language: Language,
    ) -> ProcessingResult {
        let mut result = ProcessingResult::new();
        let mut resolver = self.module_resolver.write().unwrap();

        for import in imports {
            // Resolve the import to determine if it's local, stdlib, or external
            let resolution = resolver.resolve_module(
                &import.source_module,
                language,
                module_qn,
            );

            // Create IMPORTS relationship for local modules only
            if let ModuleResolution::Local(ref target_qn) = resolution {
                // Create IMPORTS relationship: this_module -> imported_module
                // Note: properties are not used in current GraphIngestor interface
                // but kept for future use when relationship properties are supported

                self.ingestor.add_relationship(
                    module_qn,
                    "IMPORTS",
                    target_qn,
                );

                result.relationships_count += 1;
            }

            // For external packages, create DEPENDS_ON_EXTERNAL relationship
            if matches!(&resolution, ModuleResolution::External) {
                // Extract package name (first part of import path)
                let package_name = import.source_module.split('.').next()
                    .unwrap_or(&import.source_module);

                self.ingestor.add_relationship(
                    module_qn,
                    "DEPENDS_ON_EXTERNAL",
                    package_name,
                );

                result.relationships_count += 1;
            }
        }

        result
    }
}

impl ImportProcessor for ImportProcessorImpl {
    fn process_imports(
        &self,
        file_path: &Path,
        tree: &tree_sitter::Tree,
        source: &[u8],
        language: Language,
    ) -> ParserResult<ProcessingResult> {
        // Calculate module QN
        let module_qn = self.calculate_module_qn(file_path)
            .ok_or_else(|| crate::parsers::error::ParserError::AstExtractionError(
                format!("Cannot calculate module QN for: {:?}", file_path)
            ))?;

        // Check if imports are already registered (from Pass 1.5)
        let imports = {
            let registry = self.import_registry.read().unwrap();
            if let Some(mapping) = registry.get(&module_qn) {
                // Imports already registered, reuse them
                mapping.imports.clone()
            } else {
                // Not registered yet, extract now
                drop(registry);
                let extracted = self.extract_imports(
                    tree.root_node(),
                    source,
                    file_path,
                    &module_qn,
                    language,
                );

                // Create import mapping and register
                let mut mapping = ImportMapping::new(
                    module_qn.clone(),
                    file_path.to_path_buf(),
                    language,
                );
                for import in &extracted {
                    mapping.add_import(import.clone());
                }

                // Register in import registry
                {
                    let mut registry_mut = self.import_registry.write().unwrap();
                    registry_mut.register(mapping);
                }

                extracted
            }
        };

        // Process imports and create relationships
        let result = self.process_imports_internal(&imports, &module_qn, language);

        Ok(result)
    }

    fn extract_and_register_imports(
        &self,
        file_path: &Path,
        tree: &tree_sitter::Tree,
        source: &[u8],
        language: Language,
    ) -> ParserResult<()> {
        // Calculate module QN
        let module_qn = self.calculate_module_qn(file_path)
            .ok_or_else(|| crate::parsers::error::ParserError::AstExtractionError(
                format!("Cannot calculate module QN for: {:?}", file_path)
            ))?;

        // Extract imports using language-specific extractor
        let imports = self.extract_imports(
            tree.root_node(),
            source,
            file_path,
            &module_qn,
            language,
        );

        // Create import mapping with package context for Java
        let mut mapping = ImportMapping::new(
            module_qn.clone(),
            file_path.to_path_buf(),
            language,
        );

        // Extract package context based on language
        match language {
            Language::Java => {
                // For Java, extract package context from the package declaration
                // The JavaImportExtractor stores package context internally
                let mut java_extractor = import_extractors::JavaImportExtractor::new();
                java_extractor.extract_imports(tree.root_node(), source, &file_path.to_path_buf(), &module_qn);
                if let Some(pkg_ctx) = java_extractor.get_package_context() {
                    mapping.package_context = Some(pkg_ctx.to_string());
                }
            }
            Language::Python => {
                // For Python, package context is the parent module
                // e.g., "myproject.services.user" -> package_context = "myproject.services"
                // This enables same-package type resolution without explicit imports
                if let Some(last_dot) = module_qn.rfind('.') {
                    mapping.package_context = Some(module_qn[..last_dot].to_string());
                }
            }
            Language::JavaScript | Language::TypeScript => {
                // For JS/TS, package context is the directory path
                // e.g., "src.components.Button" -> package_context = "src.components"
                // This enables relative import resolution within the same directory
                if let Some(last_dot) = module_qn.rfind('.') {
                    mapping.package_context = Some(module_qn[..last_dot].to_string());
                }
            }
            Language::Rust => {
                // For Rust, package context is the parent module
                // e.g., "crate.services.auth" -> package_context = "crate.services"
                if let Some(last_dot) = module_qn.rfind('.') {
                    mapping.package_context = Some(module_qn[..last_dot].to_string());
                }
            }
            Language::Cpp | Language::C => {
                // For C/C++, package context is based on directory structure
                // e.g., "src.utils.helpers" -> package_context = "src.utils"
                if let Some(last_dot) = module_qn.rfind('.') {
                    mapping.package_context = Some(module_qn[..last_dot].to_string());
                }
            }
            _ => {
                // For other languages, try to derive package context from module_qn
                if let Some(last_dot) = module_qn.rfind('.') {
                    mapping.package_context = Some(module_qn[..last_dot].to_string());
                }
            }
        }

        for import in &imports {
            mapping.add_import(import.clone());
        }

        // Register in import registry (no relationships created)
        {
            let mut registry = self.import_registry.write().unwrap();
            registry.register(mapping);
        }

        Ok(())
    }

    fn resolve_import(&self, import_path: &str, file_path: &Path) -> Option<String> {
        // Get the module QN for the file
        let module_qn = self.calculate_module_qn(file_path)?;

        // Check import registry for the mapping
        let registry = self.import_registry.read().unwrap();
        if let Some(mapping) = registry.get(&module_qn) {
            // Find the import that matches
            for import in &mapping.imports {
                if import.local_name == import_path {
                    return Some(import.full_qualified_name.clone());
                }
            }
        }

        None
    }
}

// ============================================================================
// Conversion function: ImportInfo → Import
// ============================================================================

/// Convert ImportInfo (from RuleBasedExtractor) to Import (used by ImportProcessor).
///
/// This conversion maps the declarative YAML extraction result to the richer
/// Import struct used for import processing and relationship creation.
fn convert_import_info_to_import(info: ImportInfo, language: Language) -> Import {
    // Determine import type from flags
    let import_type = if info.is_wildcard {
        ImportType::Wildcard
    } else if info.is_static {
        ImportType::Static
    } else if info.is_type_only {
        // TypeScript/Flow type-only imports
        ImportType::Named
    } else if info.is_relative {
        // Relative imports: determine based on language
        match language {
            Language::Rust => {
                if info.path.starts_with("crate") {
                    ImportType::CrateLocal
                } else if info.path.starts_with("super") {
                    ImportType::SuperRelative
                } else if info.path.starts_with("self") {
                    ImportType::SelfRelative
                } else {
                    ImportType::Module
                }
            }
            _ => ImportType::Module,
        }
    } else if info.path.starts_with("std::") || info.path.starts_with("std.") {
        ImportType::Std
    } else if info.name.is_some() {
        // Has a specific name - likely a named import
        ImportType::Function // Default to function, actual type determined elsewhere
    } else {
        ImportType::Module
    };

    // Determine local_name: alias > name > last part of path
    let local_name = info.alias.clone()
        .or_else(|| info.name.clone())
        .unwrap_or_else(|| {
            // Extract last part of the path as the local name
            info.path
                .split(&[':', '.', '/'][..])
                .filter(|s| !s.is_empty())
                .last()
                .unwrap_or(&info.path)
                .to_string()
        });

    // Build full_qualified_name: path + name (if present)
    let full_qualified_name = if let Some(ref name) = info.name {
        let separator = match language {
            Language::Rust => "::",
            Language::Java | Language::Python | Language::Kotlin | Language::Scala => ".",
            _ => ".",
        };
        format!("{}{}{}", info.path, separator, name)
    } else {
        info.path.clone()
    };

    // Source module is the path (without the specific symbol)
    let source_module = info.path.clone();

    Import {
        local_name,
        full_qualified_name,
        import_type,
        source_module,
        is_wildcard: info.is_wildcard,
        alias: info.alias,
        line_number: info.line,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_import_creation() {
        let import = Import {
            local_name: "join".to_string(),
            full_qualified_name: "os.path.join".to_string(),
            import_type: ImportType::Function,
            source_module: "os.path".to_string(),
            is_wildcard: false,
            alias: None,
            line_number: 1,
        };

        assert_eq!(import.local_name, "join");
        assert_eq!(import.full_qualified_name, "os.path.join");
        assert_eq!(import.import_type, ImportType::Function);
        assert!(!import.is_wildcard);
    }

    #[test]
    fn test_import_mapping() {
        let mut mapping = ImportMapping::new(
            "myproject.services.payment".to_string(),
            PathBuf::from("services/payment.py"),
            Language::Python,
        );

        let import = Import {
            local_name: "join".to_string(),
            full_qualified_name: "os.path.join".to_string(),
            import_type: ImportType::Function,
            source_module: "os.path".to_string(),
            is_wildcard: false,
            alias: None,
            line_number: 1,
        };

        mapping.add_import(import);

        assert_eq!(mapping.imports.len(), 1);
        assert!(mapping.imports_entity("os.path.join"));
        assert!(!mapping.imports_entity("sys.exit"));
    }

    #[test]
    fn test_module_resolver_python_relative() {
        let resolver = ModuleResolver::new(
            PathBuf::from("/project"),
            "myproject".to_string(),
        );

        // Test single dot (current package)
        let result = resolver.resolve_python_relative(".utils", "myproject.services.payment");
        assert_eq!(result, ModuleResolution::Local("myproject.services.utils".to_string()));

        // Test double dot (parent package)
        let result = resolver.resolve_python_relative("..config", "myproject.services.payment");
        assert_eq!(result, ModuleResolution::Local("myproject.config".to_string()));

        // Test triple dot (grandparent package)
        let result = resolver.resolve_python_relative("...shared", "myproject.services.api.handlers");
        assert_eq!(result, ModuleResolution::Local("myproject.shared".to_string()));
    }

    #[test]
    fn test_import_registry() {
        let mut registry = ImportRegistry::new();

        let mut mapping = ImportMapping::new(
            "myproject.services.payment".to_string(),
            PathBuf::from("services/payment.py"),
            Language::Python,
        );

        let import = Import {
            local_name: "Request".to_string(),
            full_qualified_name: "flask.Request".to_string(),
            import_type: ImportType::Class,
            source_module: "flask".to_string(),
            is_wildcard: false,
            alias: None,
            line_number: 1,
        };

        mapping.add_import(import);
        registry.register(mapping);

        assert_eq!(registry.len(), 1);
        assert!(registry.get("myproject.services.payment").is_some());
        assert!(registry.imports("myproject.services.payment", "flask.Request"));
    }
}
