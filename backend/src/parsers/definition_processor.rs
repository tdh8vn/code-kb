//! Definition processor for extracting code entities from AST.
//!
//! This module implements the DefinitionProcessor trait to extract:
//! - Functions (top-level and nested)
//! - Classes and interfaces
//! - Methods and constructors
//! - Enums and type aliases
//!
//! It creates graph nodes and relationships for all extracted entities.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, RwLock};

use tree_sitter::Node;

use super::error::{ParserError, ParserResult};
use super::factory::{SharedFunctionRegistry, SharedIngestor};
use super::language_config::Language;
use super::processor_traits::{ClassDef, DefinitionProcessor, FunctionDef, ProcessingResult};

/// Implementation of DefinitionProcessor with dependency injection.
///
/// This processor extracts code entity definitions from AST trees and creates
/// corresponding graph nodes and relationships.
///
/// # Architecture
///
/// The processor follows a multi-phase approach:
/// 1. Calculate module qualified name from file path
/// 2. Create Module node and link to parent
/// 3. Extract top-level functions and classes
/// 4. Extract methods from classes
/// 5. Create relationships (DEFINES, DEFINES_METHOD, INHERITS, IMPLEMENTS)
/// 6. Update shared registries for O(k) lookup
///
/// # Relationships Created
///
/// - **DEFINES**: Module → Function/Class/Interface/Enum
/// - **DEFINES_METHOD**: Class → Method/Constructor (with access, definition_order)
/// - **INHERITS**: Child Class → Parent Class (with inheritance_type)
/// - **IMPLEMENTS**: Class → Interface
///
/// # Example
///
/// ```rust,ignore
/// let processor = DefinitionProcessorImpl::new(
///     ingestor,
///     repo_path,
///     project_name,
///     function_registry,
///     simple_name_lookup,
///     module_qn_to_file_path,
/// );
///
/// let result = processor.process_file(&file_path, &tree, source, Language::Python)?;
/// println!("Extracted {} entities, created {} relationships", result.entities_count, result.relationships_count);
/// ```
pub struct DefinitionProcessorImpl {
    /// Graph ingestor for batched writes
    ingestor: SharedIngestor,

    /// Repository root path
    repo_path: PathBuf,

    /// Project name (used in qualified names)
    project_name: String,

    /// Function registry trie for O(k) qualified name lookups
    function_registry: SharedFunctionRegistry,

    /// Simple name to qualified names mapping
    /// Used for cross-file inheritance/interface resolution
    simple_name_lookup: Arc<RwLock<HashMap<String, Vec<String>>>>,

    /// Module qualified name to file path mapping
    module_qn_to_file_path: Arc<RwLock<HashMap<String, PathBuf>>>,

    /// Class inheritance tracking (for OVERRIDES in later passes)
    /// Maps child class QN → parent class QNs
    class_inheritance: RwLock<HashMap<String, Vec<String>>>,
}

impl DefinitionProcessorImpl {
    /// Create a new definition processor.
    ///
    /// # Arguments
    ///
    /// * `ingestor` - Shared graph ingestor for batched writes
    /// * `repo_path` - Repository root directory
    /// * `project_name` - Project name (prefix for all qualified names)
    /// * `function_registry` - Shared function registry trie
    /// * `simple_name_lookup` - Shared simple name to QN mapping
    /// * `module_qn_to_file_path` - Shared module QN to file path mapping
    pub fn new(
        ingestor: SharedIngestor,
        repo_path: PathBuf,
        project_name: String,
        function_registry: SharedFunctionRegistry,
        simple_name_lookup: Arc<RwLock<HashMap<String, Vec<String>>>>,
        module_qn_to_file_path: Arc<RwLock<HashMap<String, PathBuf>>>,
    ) -> Self {
        Self {
            ingestor,
            repo_path,
            project_name,
            function_registry,
            simple_name_lookup,
            module_qn_to_file_path,
            class_inheritance: RwLock::new(HashMap::new()),
        }
    }

    /// Calculate module qualified name from file path.
    ///
    /// # Algorithm
    ///
    /// 1. Get relative path from repo root
    /// 2. Strip file extension
    /// 3. Handle special files (__init__.py, mod.rs, index.js) → use parent dir
    /// 4. Build QN as: project_name.path.parts.joined
    ///
    /// # Examples
    ///
    /// ```text
    /// repo/src/services/user.py → myproject.src.services.user
    /// repo/src/services/__init__.py → myproject.src.services
    /// repo/src/utils/mod.rs → myproject.src.utils
    /// repo/index.js → myproject
    /// ```
    fn calculate_module_qn(&self, file_path: &Path) -> ParserResult<String> {
        // Get relative path from repo root
        let relative_path = file_path
            .strip_prefix(&self.repo_path)
            .map_err(|e| {
                ParserError::ast_extraction(format!(
                    "File {} not in repo path: {}",
                    file_path.display(),
                    e
                ))
            })?;

        // Extract file name for special handling
        let file_name = file_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("");

        // Build path components
        let mut components: Vec<String> = relative_path
            .with_extension("") // Strip extension
            .components()
            .filter_map(|c| c.as_os_str().to_str())
            .map(|s| s.to_string())
            .collect();

        // Special handling for module files
        if matches!(file_name, "__init__.py" | "mod.rs" | "index.js" | "index.ts") {
            // Remove the module file name, use parent directory
            if !components.is_empty() {
                components.pop();
            }
        }

        // Build qualified name
        let mut qn_parts = vec![self.project_name.clone()];
        qn_parts.extend(components);

        Ok(qn_parts.join("."))
    }

    /// Extract simple name from module qualified name.
    ///
    /// # Example
    ///
    /// ```text
    /// myproject.src.services.user → user
    /// ```
    fn extract_module_simple_name(&self, module_qn: &str) -> String {
        module_qn
            .split('.')
            .last()
            .unwrap_or(&self.project_name)
            .to_string()
    }

    /// Create Module node in graph.
    fn create_module_node(
        &self,
        module_qn: &str,
        file_path: &Path,
        language: Language,
    ) -> ParserResult<()> {
        let simple_name = self.extract_module_simple_name(module_qn);

        let mut props = HashMap::new();
        props.insert("qualified_name".to_string(), module_qn.to_string());
        props.insert("name".to_string(), simple_name);
        props.insert(
            "file_path".to_string(),
            file_path.display().to_string(),
        );
        props.insert("language".to_string(), language.name().to_string());

        // Add timestamps (Unix timestamp in seconds)
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        props.insert("indexed_at".to_string(), now.to_string());
        props.insert("modified_at".to_string(), now.to_string());

        self.ingestor.add_node("Module", props);

        // Update module QN to file path mapping
        {
            let mut mapping = self.module_qn_to_file_path.write().unwrap();
            mapping.insert(module_qn.to_string(), file_path.to_path_buf());
        }

        // Link Module to parent container (Package, Folder, or Project)
        self.link_module_to_parent(module_qn, file_path)?;

        Ok(())
    }

    /// Link a Module to its parent container via CONTAINS_MODULE relationship.
    ///
    /// Determines the parent type (Package, Folder, or Project) based on the
    /// file's parent directory and creates the appropriate relationship.
    fn link_module_to_parent(&self, module_qn: &str, file_path: &Path) -> ParserResult<()> {
        // Get parent directory
        let parent_dir = match file_path.parent() {
            Some(p) => p,
            None => {
                // File at root - link to Project
                self.ingestor.add_relationship(
                    &format!("Project:qualified_name:{}", self.project_name),
                    "CONTAINS_MODULE",
                    &format!("Module:qualified_name:{}", module_qn),
                );
                return Ok(());
            }
        };

        // Check if parent is the repo root
        if parent_dir == self.repo_path {
            // Link to Project
            self.ingestor.add_relationship(
                &format!("Project:qualified_name:{}", self.project_name),
                "CONTAINS_MODULE",
                &format!("Module:qualified_name:{}", module_qn),
            );
            return Ok(());
        }

        // Check if parent directory is a package (has package indicators)
        if self.is_package_directory(parent_dir) {
            // Calculate parent package QN
            let parent_qn = self.calculate_parent_package_qn(parent_dir)?;
            self.ingestor.add_relationship(
                &format!("Package:qualified_name:{}", parent_qn),
                "CONTAINS_MODULE",
                &format!("Module:qualified_name:{}", module_qn),
            );
        } else {
            // Parent is a regular folder - use path for lookup
            let relative_path = parent_dir
                .strip_prefix(&self.repo_path)
                .unwrap_or(parent_dir)
                .display()
                .to_string();
            self.ingestor.add_relationship(
                &format!("Folder:path:{}", relative_path),
                "CONTAINS_MODULE",
                &format!("Module:qualified_name:{}", module_qn),
            );
        }

        Ok(())
    }

    /// Check if a directory is a package (contains package indicators).
    fn is_package_directory(&self, dir: &Path) -> bool {
        const PACKAGE_INDICATORS: &[&str] = &[
            "__init__.py",     // Python
            "package.json",    // JavaScript/TypeScript
            "pom.xml",         // Java (Maven)
            "build.gradle",    // Java (Gradle)
            "build.gradle.kts",// Kotlin (Gradle)
            "Cargo.toml",      // Rust
            "go.mod",          // Go
            "CMakeLists.txt",  // C/C++
        ];

        for indicator in PACKAGE_INDICATORS {
            if dir.join(indicator).exists() {
                return true;
            }
        }
        false
    }

    /// Calculate the qualified name for a parent package directory.
    fn calculate_parent_package_qn(&self, dir: &Path) -> ParserResult<String> {
        let relative_path = dir
            .strip_prefix(&self.repo_path)
            .map_err(|e| ParserError::ast_extraction(format!("Dir not in repo: {}", e)))?;

        let mut qn_parts = vec![self.project_name.clone()];
        for component in relative_path.components() {
            if let std::path::Component::Normal(name) = component {
                if let Some(name_str) = name.to_str() {
                    qn_parts.push(name_str.to_string());
                }
            }
        }

        Ok(qn_parts.join("."))
    }

    /// Create DEFINES relationship: Module → Entity.
    ///
    /// This relationship links a module to the top-level entities it defines
    /// (functions, classes, interfaces, enums, types).
    fn create_defines_relationship(
        &self,
        module_qn: &str,
        entity_type: &str,
        entity_qn: &str,
    ) -> ParserResult<()> {
        self.ingestor.add_relationship(
            &format!("Module:qualified_name:{}", module_qn),
            "DEFINES",
            &format!("{}:qualified_name:{}", entity_type, entity_qn),
        );
        Ok(())
    }

    /// Create DEFINES_METHOD relationship: Class → Method.
    ///
    /// This relationship links a class to its methods/constructors with metadata:
    /// - access: "public" | "private" | "protected"
    /// - definition_order: Integer (method position in class)
    #[allow(dead_code)]
    fn create_defines_method_relationship(
        &self,
        class_type: &str,
        class_qn: &str,
        method_qn: &str,
        _access: Option<&str>,        // Will be used when GraphIngestor supports properties (P2-017)
        _definition_order: usize,     // Will be used when GraphIngestor supports properties (P2-017)
    ) -> ParserResult<()> {
        // Note: The current GraphIngestor trait doesn't support relationship properties
        // This will be enhanced when FalkorDBIngestor is implemented in P2-017
        // For now, we create the relationship without properties
        self.ingestor.add_relationship(
            &format!("{}:qualified_name:{}", class_type, class_qn),
            "DEFINES_METHOD",
            &format!("Method:qualified_name:{}", method_qn),
        );

        // TODO: Add properties when GraphIngestor supports it
        // props.insert("access".to_string(), access.unwrap_or("public").to_string());
        // props.insert("definition_order".to_string(), definition_order.to_string());

        Ok(())
    }

    /// Build qualified name for a code entity.
    ///
    /// Traverses the AST upward from the given node to build a fully qualified name
    /// by collecting parent scope names (classes, nested functions).
    ///
    /// # Algorithm
    ///
    /// 1. Start from node's parent
    /// 2. Walk up the tree collecting scope names
    /// 3. Stop at module boundary
    /// 4. Build QN: module_qn.scope1.scope2.simple_name
    ///
    /// # Examples
    ///
    /// ```text
    /// Class method: myproject.module.ClassName.methodName
    /// Nested function: myproject.module.outer_func.inner_func
    /// Top-level function: myproject.module.function_name
    /// ```
    fn build_qualified_name(
        &self,
        node: Node,
        module_qn: &str,
        simple_name: &str,
        language: Language,
    ) -> String {
        let mut scope_path = Vec::new();
        let mut current = node.parent();

        // Traverse upward collecting scope names
        while let Some(parent) = current {
            // Stop at module boundary
            if self.is_module_boundary(&parent, language) {
                break;
            }

            // Collect scope names (classes, functions)
            if self.is_scope_node(&parent, language) {
                if let Some(scope_name) = self.extract_scope_name(&parent, language) {
                    scope_path.push(scope_name);
                }
            }

            current = parent.parent();
        }

        // Reverse to get correct order (outermost to innermost)
        scope_path.reverse();

        // Build qualified name
        let mut qn = module_qn.to_string();
        for scope in scope_path {
            qn.push('.');
            qn.push_str(&scope);
        }
        qn.push('.');
        qn.push_str(simple_name);

        qn
    }

    /// Check if a node represents a module boundary.
    fn is_module_boundary(&self, node: &Node, language: Language) -> bool {
        let kind = node.kind();
        match language {
            Language::Python => kind == "module",
            Language::JavaScript | Language::TypeScript => kind == "program",
            Language::Java => kind == "program",
            Language::Cpp | Language::C => kind == "translation_unit",
            Language::Go => kind == "source_file",
            Language::Rust => kind == "source_file",
        }
    }

    /// Check if a node represents a scope (class, function).
    fn is_scope_node(&self, node: &Node, language: Language) -> bool {
        let kind = node.kind();
        match language {
            Language::Python => matches!(
                kind,
                "class_definition" | "function_definition" | "decorated_definition"
            ),
            Language::JavaScript | Language::TypeScript => matches!(
                kind,
                "class_declaration"
                    | "function_declaration"
                    | "method_definition"
                    | "arrow_function"
            ),
            Language::Java => matches!(
                kind,
                "class_declaration" | "interface_declaration" | "method_declaration"
            ),
            Language::Cpp => matches!(
                kind,
                "class_specifier" | "function_definition" | "namespace_definition"
            ),
            Language::Rust => matches!(kind, "struct_item" | "function_item" | "impl_item"),
            Language::Go => matches!(kind, "type_declaration" | "function_declaration"),
            Language::C => matches!(kind, "struct_specifier" | "function_definition"),
        }
    }

    /// Extract scope name from a node.
    fn extract_scope_name(&self, node: &Node, _language: Language) -> Option<String> {
        // Try standard "name" field first
        if let Some(_name_node) = node.child_by_field_name("name") {
            // Note: source is not available here, so we'll need to handle this differently
            // For now, return None and we'll improve this in Phase 3
            return None;
        }

        // Try "identifier" child
        for child in node.children(&mut node.walk()) {
            if child.kind() == "identifier" {
                // Note: source is not available here either
                // This will be fixed in Phase 3 when we implement the full extraction logic
                return None;
            }
        }

        None
    }

    /// Register entity in shared registries.
    ///
    /// Updates:
    /// - FunctionRegistry: Maps qualified name → file path
    /// - SimpleNameLookup: Maps simple name → [qualified names]
    fn register_entity(&self, qualified_name: &str, simple_name: &str, file_path: &Path) {
        // Update function registry
        {
            let mut registry = self.function_registry.write().unwrap();
            registry.register(qualified_name.to_string(), file_path.to_path_buf());
        }

        // Update simple name lookup
        {
            let mut lookup = self.simple_name_lookup.write().unwrap();
            lookup
                .entry(simple_name.to_string())
                .or_insert_with(Vec::new)
                .push(qualified_name.to_string());
        }
    }
}

impl DefinitionProcessor for DefinitionProcessorImpl {
    fn process_file(
        &self,
        file_path: &Path,
        tree: &tree_sitter::Tree,
        source: &[u8],
        language: Language,
    ) -> ParserResult<ProcessingResult> {
        let mut result = ProcessingResult::new();

        // Calculate module qualified name
        let module_qn = self.calculate_module_qn(file_path)?;

        // Create Module node (also links to parent via CONTAINS_MODULE)
        self.create_module_node(&module_qn, file_path, language)?;
        result.entities_count += 1;
        result.relationships_count += 1; // CONTAINS_MODULE relationship

        // Extract top-level functions
        let root = tree.root_node();
        let functions = self.extract_functions(root, source, language);

        for func in functions {
            // Create Function node
            self.ingest_function(&func, &module_qn, &mut result)?;
        }

        // Extract classes
        let classes = self.extract_classes(root, source, language);

        for class in classes {
            // Create Class node
            self.ingest_class(&class, &module_qn, &mut result)?;
        }

        // Extract and ingest methods from classes
        let methods = self.extract_methods(root, source, language);
        for method in methods {
            self.ingest_method(&method, &module_qn, &mut result)?;
        }

        // Process inheritance relationships for classes in this file
        self.process_inheritance_relationships(&mut result)?;

        // TODO: Process interface implementation relationships (requires type resolution)

        Ok(result)
    }

    fn extract_functions(&self, root: Node, source: &[u8], language: Language) -> Vec<FunctionDef> {
        use crate::parsers::definition_extractors::{java, javascript, python, rust_lang};

        // Use language-specific extractor
        match language {
            Language::Python => python::extract_functions(root, source, &PathBuf::from("")),
            Language::JavaScript | Language::TypeScript => {
                javascript::extract_functions(root, source, &PathBuf::from(""), language)
            }
            Language::Java => java::extract_functions(root, source, &PathBuf::from("")),
            Language::Rust => rust_lang::extract_functions(root, source, &PathBuf::from("")),
            _ => {
                // For unsupported languages, return empty vector
                Vec::new()
            }
        }
    }

    fn extract_classes(&self, root: Node, source: &[u8], language: Language) -> Vec<ClassDef> {
        use crate::parsers::definition_extractors::{java, javascript, python, rust_lang};

        // Use language-specific extractor
        match language {
            Language::Python => python::extract_classes(root, source, &PathBuf::from("")),
            Language::JavaScript | Language::TypeScript => {
                javascript::extract_classes(root, source, &PathBuf::from(""))
            }
            Language::Java => java::extract_classes(root, source, &PathBuf::from("")),
            Language::Rust => rust_lang::extract_classes(root, source, &PathBuf::from("")),
            _ => {
                // For unsupported languages, return empty vector
                Vec::new()
            }
        }
    }
}

impl DefinitionProcessorImpl {
    /// Extract methods from all classes.
    fn extract_methods(&self, root: Node, source: &[u8], language: Language) -> Vec<FunctionDef> {
        use crate::parsers::definition_extractors::{java, javascript, python, rust_lang};

        // Use language-specific method extractor
        match language {
            Language::Python => python::extract_methods(root, source, &PathBuf::from("")),
            Language::JavaScript | Language::TypeScript => {
                javascript::extract_methods(root, source, &PathBuf::from(""), language)
            }
            Language::Java => java::extract_methods(root, source, &PathBuf::from("")),
            Language::Rust => rust_lang::extract_methods(root, source, &PathBuf::from("")),
            _ => {
                // For unsupported languages, return empty vector
                Vec::new()
            }
        }
    }


    /// Ingest a function definition to the graph.
    fn ingest_function(
        &self,
        func: &FunctionDef,
        module_qn: &str,
        result: &mut ProcessingResult,
    ) -> ParserResult<()> {
        // Build qualified name:
        // - If extractor provided parent scope (nested function): module.parent_scope.simple_name
        // - Otherwise: module.simple_name
        let qualified_name = if func.qualified_name.is_empty() {
            format!("{}.{}", module_qn, func.simple_name)
        } else {
            // Extractor provided parent scope path
            format!("{}.{}.{}", module_qn, func.qualified_name, func.simple_name)
        };

        let mut props = HashMap::new();
        props.insert("qualified_name".to_string(), qualified_name.clone());
        props.insert("name".to_string(), func.simple_name.clone());
        props.insert(
            "file_path".to_string(),
            func.file_path.display().to_string(),
        );
        props.insert("start_line".to_string(), func.start_line.to_string());
        props.insert("end_line".to_string(), func.end_line.to_string());

        // Serialize parameters as JSON
        if !func.parameters.is_empty() {
            if let Ok(params_json) = serde_json::to_string(&func.parameters) {
                props.insert("parameters_json".to_string(), params_json);
            }
        }

        // Add return type if available
        if let Some(ref return_type) = func.return_type {
            props.insert("return_type".to_string(), return_type.clone());
        }

        // Add flags
        props.insert("is_async".to_string(), func.is_async.to_string());
        props.insert("is_generator".to_string(), func.is_generator.to_string());

        // Add docstring if available
        if let Some(ref docstring) = func.docstring {
            props.insert("docstring".to_string(), docstring.clone());
        }

        // Add timestamps
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        props.insert("indexed_at".to_string(), now.to_string());
        props.insert("modified_at".to_string(), now.to_string());

        // Create Function node
        self.ingestor.add_node("Function", props);

        // Register in shared registries
        self.register_entity(&qualified_name, &func.simple_name, &func.file_path);

        // Create DEFINES relationship
        self.create_defines_relationship(module_qn, "Function", &qualified_name)?;

        result.entities_count += 1;
        result.relationships_count += 1;

        Ok(())
    }

    /// Ingest a class definition to the graph.
    fn ingest_class(
        &self,
        class: &ClassDef,
        module_qn: &str,
        result: &mut ProcessingResult,
    ) -> ParserResult<()> {
        // Build qualified name:
        // - If extractor provided parent scope (nested class): module.parent_scope.simple_name
        // - Otherwise: module.simple_name
        let qualified_name = if class.qualified_name.is_empty() {
            format!("{}.{}", module_qn, class.simple_name)
        } else {
            // Extractor provided parent scope path
            format!("{}.{}.{}", module_qn, class.qualified_name, class.simple_name)
        };

        let mut props = HashMap::new();
        props.insert("qualified_name".to_string(), qualified_name.clone());
        props.insert("name".to_string(), class.simple_name.clone());
        props.insert(
            "file_path".to_string(),
            class.file_path.display().to_string(),
        );
        props.insert("start_line".to_string(), class.start_line.to_string());
        props.insert("end_line".to_string(), class.end_line.to_string());

        // Add class-specific properties
        props.insert("is_abstract".to_string(), class.is_abstract.to_string());

        // Add docstring if available
        if let Some(ref docstring) = class.docstring {
            props.insert("docstring".to_string(), docstring.clone());
        }

        // Add timestamps
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        props.insert("indexed_at".to_string(), now.to_string());
        props.insert("modified_at".to_string(), now.to_string());

        // Create Class node
        self.ingestor.add_node("Class", props);

        // Register in shared registries
        self.register_entity(&qualified_name, &class.simple_name, &class.file_path);

        // Track inheritance for later INHERITS relationship creation
        if !class.base_classes.is_empty() {
            let mut inheritance = self.class_inheritance.write().unwrap();
            inheritance.insert(qualified_name.clone(), class.base_classes.clone());
        }

        // Create DEFINES relationship
        self.create_defines_relationship(module_qn, "Class", &qualified_name)?;

        result.entities_count += 1;
        result.relationships_count += 1;

        Ok(())
    }

    /// Ingest a method definition to the graph.
    ///
    /// Methods are functions that belong to classes. They have a parent class scope
    /// and are linked via DEFINES_METHOD relationships.
    fn ingest_method(
        &self,
        method: &FunctionDef,
        module_qn: &str,
        result: &mut ProcessingResult,
    ) -> ParserResult<()> {
        // Build qualified name: module.class_scope.method_name
        let qualified_name = if method.qualified_name.is_empty() {
            // No parent scope - shouldn't happen for methods
            return Ok(());
        } else {
            // Method has parent class scope
            format!("{}.{}.{}", module_qn, method.qualified_name, method.simple_name)
        };

        // Extract class qualified name from method's parent scope
        let class_qn = format!("{}.{}", module_qn, method.qualified_name);

        let mut props = HashMap::new();
        props.insert("qualified_name".to_string(), qualified_name.clone());
        props.insert("name".to_string(), method.simple_name.clone());
        props.insert(
            "file_path".to_string(),
            method.file_path.display().to_string(),
        );
        props.insert("start_line".to_string(), method.start_line.to_string());
        props.insert("end_line".to_string(), method.end_line.to_string());

        // Serialize parameters as JSON
        if !method.parameters.is_empty() {
            if let Ok(params_json) = serde_json::to_string(&method.parameters) {
                props.insert("parameters_json".to_string(), params_json);
            }
        }

        // Add return type if available
        if let Some(ref return_type) = method.return_type {
            props.insert("return_type".to_string(), return_type.clone());
        }

        // Add flags
        props.insert("is_async".to_string(), method.is_async.to_string());
        props.insert("is_generator".to_string(), method.is_generator.to_string());

        // Add docstring if available
        if let Some(ref docstring) = method.docstring {
            props.insert("docstring".to_string(), docstring.clone());
        }

        // Add timestamps
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        props.insert("indexed_at".to_string(), now.to_string());
        props.insert("modified_at".to_string(), now.to_string());

        // Create Method node
        self.ingestor.add_node("Method", props);

        // Register in shared registries
        self.register_entity(&qualified_name, &method.simple_name, &method.file_path);

        // Create DEFINES_METHOD relationship: Class -> Method
        self.ingestor.add_relationship(
            &format!("Class:qualified_name:{}", class_qn),
            "DEFINES_METHOD",
            &format!("Method:qualified_name:{}", qualified_name),
        );

        result.entities_count += 1;
        result.relationships_count += 1;

        Ok(())
    }

    /// Process inheritance relationships for all tracked classes.
    ///
    /// Creates INHERITS relationships from child classes to parent classes/interfaces.
    /// Note: This only creates relationships within the same file. Cross-file inheritance
    /// will be resolved later when all files are processed.
    fn process_inheritance_relationships(&self, result: &mut ProcessingResult) -> ParserResult<()> {
        let inheritance = self.class_inheritance.read().unwrap();

        for (child_qn, base_classes) in inheritance.iter() {
            for base_class in base_classes {
                // Create INHERITS relationship
                // Note: We use "Class" as the parent type, but it could also be an interface
                // This will be refined when we implement interface detection
                self.ingestor.add_relationship(
                    &format!("Class:qualified_name:{}", child_qn),
                    "INHERITS",
                    &format!("Class:qualified_name:{}", base_class),
                );

                result.relationships_count += 1;
            }
        }

        Ok(())
    }
}
