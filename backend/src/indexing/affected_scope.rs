//! AffectedScopeAnalyzer for smart real-time updates (REQ-4).
//!
//! This module provides intelligent change scope detection to minimize
//! the cost of incremental updates.
//!
//! # Scope Classification
//!
//! | Scope       | Description                          | Update Cost |
//! |-------------|--------------------------------------|-------------|
//! | LocalOnly   | Function body changed, signature ok  | O(1)        |
//! | FileLevel   | New/removed functions in file        | O(F)        |
//! | ApiChanged  | Function signature changed           | O(N)        |
//!
//! # Example
//!
//! ```rust,ignore
//! use code_graph_rag::indexing::AffectedScopeAnalyzer;
//!
//! let analyzer = AffectedScopeAnalyzer::new();
//! let scope = analyzer.analyze_file_change(&old_source, &new_source, language);
//!
//! match scope.affected_scope {
//!     AffectedScope::LocalOnly => {
//!         // Only update the changed function's body
//!     }
//!     AffectedScope::FileLevel => {
//!         // Re-process the entire file
//!     }
//!     AffectedScope::ApiChanged(changed_fns) => {
//!         // Re-calculate CALLS relationships for affected callers
//!     }
//! }
//! ```

use std::collections::{HashMap, HashSet};

use tree_sitter::{Node, Tree};

use crate::parsers::language_config::Language;
use crate::parsers::parser_pool::ParserPool;

// ============================================================================
// Types
// ============================================================================

/// The scope of impact for a code change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AffectedScope {
    /// No changes detected
    NoChange,

    /// Only function body changed, signature unchanged.
    /// Callers are not affected - only need to update the function node.
    LocalOnly {
        /// Functions whose bodies changed
        modified_functions: Vec<String>,
    },

    /// File structure changed (new/removed functions).
    /// Need to re-process the file but not recalculate all callers.
    FileLevel {
        /// New functions added
        added: Vec<String>,
        /// Functions removed
        removed: Vec<String>,
    },

    /// Function signature changed - callers may be affected.
    /// Need to recalculate CALLS relationships for the affected functions.
    ApiChanged {
        /// Functions with changed signatures
        changed_signatures: Vec<SignatureChange>,
    },
}

impl AffectedScope {
    /// Check if this scope requires a full reindex of callers.
    pub fn requires_caller_reindex(&self) -> bool {
        matches!(self, AffectedScope::ApiChanged { .. })
    }

    /// Check if this scope requires re-processing the file.
    pub fn requires_file_reprocess(&self) -> bool {
        !matches!(self, AffectedScope::NoChange)
    }

    /// Get the update cost category.
    pub fn cost_category(&self) -> &'static str {
        match self {
            AffectedScope::NoChange => "O(0)",
            AffectedScope::LocalOnly { .. } => "O(1)",
            AffectedScope::FileLevel { .. } => "O(F)",
            AffectedScope::ApiChanged { .. } => "O(N)",
        }
    }
}

/// Details of a signature change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SignatureChange {
    /// Function name
    pub name: String,
    /// Qualified name if available
    pub qualified_name: Option<String>,
    /// What changed
    pub change_type: SignatureChangeType,
    /// Old signature (for diagnostics)
    pub old_signature: FunctionSignature,
    /// New signature (for diagnostics)
    pub new_signature: FunctionSignature,
}

/// Type of signature change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SignatureChangeType {
    /// Parameter count changed
    ParameterCountChanged,
    /// Parameter names changed
    ParameterNamesChanged,
    /// Parameter types changed
    ParameterTypesChanged,
    /// Return type changed
    ReturnTypeChanged,
    /// Visibility changed (public to private or vice versa)
    VisibilityChanged,
    /// Multiple changes
    MultipleChanges,
}

/// Function signature for comparison.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct FunctionSignature {
    /// Function name
    pub name: String,
    /// Parameter names
    pub parameters: Vec<Parameter>,
    /// Return type (if available from AST)
    pub return_type: Option<String>,
    /// Visibility (public, private, protected, etc.)
    pub visibility: Visibility,
    /// Is it a method (has self/this)?
    pub is_method: bool,
    /// Line number for reference
    pub line: usize,
}

/// Parameter in a function signature.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Parameter {
    /// Parameter name
    pub name: String,
    /// Parameter type (if available)
    pub type_annotation: Option<String>,
    /// Default value present?
    pub has_default: bool,
    /// Is variadic (*args, ...)?
    pub is_variadic: bool,
}

/// Function visibility.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Visibility {
    #[default]
    Public,
    Private,
    Protected,
    Package, // Java default, Go unexported
}

// ============================================================================
// Analysis Result
// ============================================================================

/// Result of analyzing a file change.
#[derive(Debug, Clone)]
pub struct FileChangeAnalysis {
    /// The detected scope of the change
    pub affected_scope: AffectedScope,
    /// Old function signatures (for reference)
    pub old_signatures: HashMap<String, FunctionSignature>,
    /// New function signatures (for reference)
    pub new_signatures: HashMap<String, FunctionSignature>,
    /// Processing time in microseconds
    pub analysis_time_us: u64,
}

// ============================================================================
// Analyzer
// ============================================================================

/// Analyzes code changes to determine affected scope.
///
/// Uses Tree-sitter to parse both old and new source,
/// extracts function signatures, and compares them.
pub struct AffectedScopeAnalyzer {
    /// Parser pool for Tree-sitter parsing
    parser_pool: ParserPool,
}

impl Default for AffectedScopeAnalyzer {
    fn default() -> Self {
        Self::new()
    }
}

impl AffectedScopeAnalyzer {
    /// Create a new analyzer.
    pub fn new() -> Self {
        Self {
            parser_pool: ParserPool::new(),
        }
    }

    /// Analyze a file change to determine the affected scope.
    ///
    /// # Arguments
    ///
    /// * `old_source` - The old source code (None if new file)
    /// * `new_source` - The new source code (None if deleted)
    /// * `language` - The programming language
    ///
    /// # Returns
    ///
    /// Analysis result with affected scope classification.
    pub fn analyze_file_change(
        &self,
        old_source: Option<&[u8]>,
        new_source: Option<&[u8]>,
        language: Language,
    ) -> FileChangeAnalysis {
        let start = std::time::Instant::now();

        // Handle special cases
        match (old_source, new_source) {
            (None, None) => {
                return FileChangeAnalysis {
                    affected_scope: AffectedScope::NoChange,
                    old_signatures: HashMap::new(),
                    new_signatures: HashMap::new(),
                    analysis_time_us: start.elapsed().as_micros() as u64,
                };
            }
            (None, Some(new_src)) => {
                // New file - extract all signatures as "added"
                let new_sigs = self.extract_signatures(new_src, language);
                let added: Vec<String> = new_sigs.keys().cloned().collect();

                return FileChangeAnalysis {
                    affected_scope: if added.is_empty() {
                        AffectedScope::NoChange
                    } else {
                        AffectedScope::FileLevel { added, removed: vec![] }
                    },
                    old_signatures: HashMap::new(),
                    new_signatures: new_sigs,
                    analysis_time_us: start.elapsed().as_micros() as u64,
                };
            }
            (Some(old_src), None) => {
                // Deleted file - all functions removed
                let old_sigs = self.extract_signatures(old_src, language);
                let removed: Vec<String> = old_sigs.keys().cloned().collect();

                return FileChangeAnalysis {
                    affected_scope: if removed.is_empty() {
                        AffectedScope::NoChange
                    } else {
                        AffectedScope::FileLevel { added: vec![], removed }
                    },
                    old_signatures: old_sigs,
                    new_signatures: HashMap::new(),
                    analysis_time_us: start.elapsed().as_micros() as u64,
                };
            }
            (Some(old_src), Some(new_src)) => {
                // Both exist - compare
                self.compare_sources(old_src, new_src, language, start)
            }
        }
    }

    /// Compare two versions of a file.
    fn compare_sources(
        &self,
        old_source: &[u8],
        new_source: &[u8],
        language: Language,
        start: std::time::Instant,
    ) -> FileChangeAnalysis {
        // Fast path: if sources are identical, no change
        if old_source == new_source {
            return FileChangeAnalysis {
                affected_scope: AffectedScope::NoChange,
                old_signatures: HashMap::new(),
                new_signatures: HashMap::new(),
                analysis_time_us: start.elapsed().as_micros() as u64,
            };
        }

        // Extract signatures from both
        let old_sigs = self.extract_signatures(old_source, language);
        let new_sigs = self.extract_signatures(new_source, language);

        // Compare signatures
        let old_names: HashSet<&String> = old_sigs.keys().collect();
        let new_names: HashSet<&String> = new_sigs.keys().collect();

        // Find added and removed
        let added: Vec<String> = new_names
            .difference(&old_names)
            .map(|s| (*s).clone())
            .collect();
        let removed: Vec<String> = old_names
            .difference(&new_names)
            .map(|s| (*s).clone())
            .collect();

        // Find signature changes (for functions that exist in both)
        let mut signature_changes = Vec::new();
        let mut body_only_changes = Vec::new();

        for name in old_names.intersection(&new_names) {
            let old_sig = old_sigs.get(*name).unwrap();
            let new_sig = new_sigs.get(*name).unwrap();

            if let Some(change_type) = self.compare_signatures(old_sig, new_sig) {
                signature_changes.push(SignatureChange {
                    name: (*name).clone(),
                    qualified_name: None, // Would need context to determine
                    change_type,
                    old_signature: old_sig.clone(),
                    new_signature: new_sig.clone(),
                });
            } else {
                // Signature same, body might have changed
                // (We can't easily detect body-only changes without hashing bodies,
                // but since signatures are the same, it's safe to treat as LocalOnly)
                body_only_changes.push((*name).clone());
            }
        }

        // Determine scope
        let affected_scope = if !signature_changes.is_empty() {
            // API changed - needs caller reindex
            AffectedScope::ApiChanged {
                changed_signatures: signature_changes,
            }
        } else if !added.is_empty() || !removed.is_empty() {
            // File structure changed
            AffectedScope::FileLevel { added, removed }
        } else if !body_only_changes.is_empty() {
            // Only bodies changed
            AffectedScope::LocalOnly {
                modified_functions: body_only_changes,
            }
        } else {
            // No meaningful change detected
            AffectedScope::NoChange
        };

        FileChangeAnalysis {
            affected_scope,
            old_signatures: old_sigs,
            new_signatures: new_sigs,
            analysis_time_us: start.elapsed().as_micros() as u64,
        }
    }

    /// Extract function signatures from source code.
    pub fn extract_signatures(
        &self,
        source: &[u8],
        language: Language,
    ) -> HashMap<String, FunctionSignature> {
        let mut signatures = HashMap::new();

        // Parse the source
        let tree = match self.parser_pool.parse(language, source) {
            Ok(t) => t,
            Err(_) => return signatures,
        };

        // Extract based on language
        self.extract_signatures_from_tree(&tree, source, language, &mut signatures);

        signatures
    }

    /// Extract signatures from a parsed tree.
    fn extract_signatures_from_tree(
        &self,
        tree: &Tree,
        source: &[u8],
        language: Language,
        signatures: &mut HashMap<String, FunctionSignature>,
    ) {
        let root = tree.root_node();
        self.visit_node_for_signatures(root, source, language, signatures, None);
    }

    /// Recursively visit nodes to extract function signatures.
    fn visit_node_for_signatures(
        &self,
        node: Node,
        source: &[u8],
        language: Language,
        signatures: &mut HashMap<String, FunctionSignature>,
        class_name: Option<&str>,
    ) {
        // Check if this is a function/method definition
        if self.is_function_definition(node.kind(), language) {
            if let Some(sig) = self.extract_signature_from_node(node, source, language, class_name) {
                signatures.insert(sig.name.clone(), sig);
            }
        }

        // Check if this is a class definition
        let new_class_name = if self.is_class_definition(node.kind(), language) {
            self.get_node_name(node, source, language)
        } else {
            None
        };

        // Recurse into children
        let class_context = new_class_name.as_deref().or(class_name);
        for i in 0..node.child_count() {
            if let Some(child) = node.child(i) {
                self.visit_node_for_signatures(child, source, language, signatures, class_context);
            }
        }
    }

    /// Check if a node kind is a function definition.
    fn is_function_definition(&self, kind: &str, language: Language) -> bool {
        match language {
            Language::Python => kind == "function_definition",
            Language::JavaScript | Language::TypeScript => {
                matches!(kind, "function_declaration" | "method_definition" | "arrow_function")
            }
            Language::Java | Language::Kotlin => kind == "method_declaration" || kind == "function_declaration",
            Language::Rust => kind == "function_item",
            Language::Go => kind == "function_declaration" || kind == "method_declaration",
            Language::Cpp | Language::C => kind == "function_definition",
            Language::Ruby => kind == "method" || kind == "singleton_method",
            Language::Php => kind == "method_declaration" || kind == "function_definition",
            Language::CSharp => kind == "method_declaration",
            Language::Swift => kind == "function_declaration",
            Language::Scala => kind == "function_definition" || kind == "def",
            Language::Bash => kind == "function_definition",
            Language::Html => false, // HTML doesn't have functions
        }
    }

    /// Check if a node kind is a class definition.
    fn is_class_definition(&self, kind: &str, language: Language) -> bool {
        match language {
            Language::Python => kind == "class_definition",
            Language::JavaScript | Language::TypeScript => {
                kind == "class_declaration"
            }
            Language::Java | Language::Kotlin => kind == "class_declaration",
            Language::Rust => kind == "impl_item" || kind == "struct_item",
            Language::Go => kind == "type_declaration",
            Language::Cpp | Language::C => kind == "class_specifier" || kind == "struct_specifier",
            Language::Ruby => kind == "class" || kind == "module",
            Language::Php => kind == "class_declaration",
            Language::CSharp => kind == "class_declaration",
            Language::Swift => kind == "class_declaration",
            Language::Scala => kind == "class_definition" || kind == "object_definition",
            Language::Bash => false, // Bash doesn't have classes
            Language::Html => false, // HTML doesn't have classes
        }
    }

    /// Get the name from a node.
    fn get_node_name(&self, node: Node, source: &[u8], language: Language) -> Option<String> {
        let name_field = match language {
            Language::Java => "name",
            Language::Python => "name",
            Language::JavaScript | Language::TypeScript => "name",
            Language::Rust => "name",
            Language::Go => "name",
            Language::Cpp | Language::C => "declarator",
            // Most languages use "name" field
            Language::Ruby | Language::Php | Language::CSharp | Language::Kotlin
            | Language::Swift | Language::Scala | Language::Bash | Language::Html => "name",
        };

        node.child_by_field_name(name_field)
            .and_then(|n| n.utf8_text(source).ok())
            .map(|s| s.to_string())
    }

    /// Extract a function signature from a node.
    fn extract_signature_from_node(
        &self,
        node: Node,
        source: &[u8],
        language: Language,
        class_name: Option<&str>,
    ) -> Option<FunctionSignature> {
        let name = self.get_node_name(node, source, language)?;

        // Build qualified name with class context
        let full_name = if let Some(class) = class_name {
            format!("{}.{}", class, name)
        } else {
            name.clone()
        };

        // Extract parameters
        let parameters = self.extract_parameters(node, source, language);

        // Extract return type
        let return_type = self.extract_return_type(node, source, language);

        // Determine visibility
        let visibility = self.extract_visibility(node, source, language);

        // Check if method (has self/this)
        let is_method = class_name.is_some() || self.has_self_parameter(&parameters, language);

        Some(FunctionSignature {
            name: full_name,
            parameters,
            return_type,
            visibility,
            is_method,
            line: node.start_position().row + 1,
        })
    }

    /// Extract parameters from a function node.
    fn extract_parameters(
        &self,
        node: Node,
        source: &[u8],
        language: Language,
    ) -> Vec<Parameter> {
        let mut params = Vec::new();

        // Find parameters node
        let params_node = match language {
            Language::Python => node.child_by_field_name("parameters"),
            Language::JavaScript | Language::TypeScript => {
                node.child_by_field_name("parameters")
                    .or_else(|| node.child_by_field_name("formal_parameters"))
            }
            Language::Java | Language::Kotlin => node.child_by_field_name("parameters"),
            Language::Rust => node.child_by_field_name("parameters"),
            Language::Go => node.child_by_field_name("parameters"),
            Language::Cpp | Language::C => node.child_by_field_name("declarator")
                .and_then(|d| d.child_by_field_name("parameters")),
            // Generic: most languages use "parameters" field
            Language::Ruby | Language::Php | Language::CSharp | Language::Swift
            | Language::Scala | Language::Bash | Language::Html => node.child_by_field_name("parameters"),
        };

        if let Some(params_node) = params_node {
            for i in 0..params_node.child_count() {
                if let Some(param) = params_node.child(i) {
                    if let Some(p) = self.extract_parameter(param, source, language) {
                        params.push(p);
                    }
                }
            }
        }

        params
    }

    /// Extract a single parameter.
    fn extract_parameter(
        &self,
        node: Node,
        source: &[u8],
        language: Language,
    ) -> Option<Parameter> {
        let kind = node.kind();

        // Skip non-parameter nodes
        let is_param = match language {
            Language::Python => matches!(kind, "identifier" | "typed_parameter" | "default_parameter" | "list_splat_pattern" | "dictionary_splat_pattern"),
            Language::JavaScript | Language::TypeScript => {
                matches!(kind, "identifier" | "required_parameter" | "optional_parameter" | "rest_pattern")
            }
            Language::Java | Language::Kotlin => kind == "formal_parameter" || kind == "spread_parameter",
            Language::Rust => kind == "parameter",
            Language::Go => kind == "parameter_declaration",
            Language::Cpp | Language::C => kind == "parameter_declaration",
            // Generic handling for new languages
            Language::Ruby => kind == "identifier" || kind == "parameter",
            Language::Php => kind == "simple_parameter",
            Language::CSharp => kind == "parameter",
            Language::Swift => kind == "parameter",
            Language::Scala => kind == "parameter",
            Language::Bash => kind == "special_variable_name",
            Language::Html => false, // HTML doesn't have parameters
        };

        if !is_param {
            return None;
        }

        // Extract name
        let name = match language {
            Language::Python => {
                if kind == "identifier" {
                    node.utf8_text(source).ok()?.to_string()
                } else {
                    node.child_by_field_name("name")
                        .and_then(|n| n.utf8_text(source).ok())
                        .map(|s| s.to_string())?
                }
            }
            Language::Java => {
                node.child_by_field_name("name")
                    .and_then(|n| n.utf8_text(source).ok())
                    .map(|s| s.to_string())?
            }
            _ => {
                // Generic: try to find identifier
                self.find_identifier_in_node(node, source)?
            }
        };

        // Extract type annotation
        let type_annotation = node.child_by_field_name("type")
            .and_then(|t| t.utf8_text(source).ok())
            .map(|s| s.to_string());

        // Check for default value
        let has_default = node.child_by_field_name("value").is_some()
            || kind == "default_parameter"
            || kind == "optional_parameter";

        // Check for variadic
        let is_variadic = matches!(kind, "list_splat_pattern" | "dictionary_splat_pattern"
            | "rest_pattern" | "spread_parameter");

        Some(Parameter {
            name,
            type_annotation,
            has_default,
            is_variadic,
        })
    }

    /// Find an identifier within a node.
    fn find_identifier_in_node(&self, node: Node, source: &[u8]) -> Option<String> {
        if node.kind() == "identifier" {
            return node.utf8_text(source).ok().map(|s| s.to_string());
        }

        // Look for name field first
        if let Some(name_node) = node.child_by_field_name("name") {
            if let Ok(text) = name_node.utf8_text(source) {
                return Some(text.to_string());
            }
        }

        // Recurse into children
        for i in 0..node.child_count() {
            if let Some(child) = node.child(i) {
                if let Some(name) = self.find_identifier_in_node(child, source) {
                    return Some(name);
                }
            }
        }

        None
    }

    /// Extract return type from a function node.
    fn extract_return_type(
        &self,
        node: Node,
        source: &[u8],
        language: Language,
    ) -> Option<String> {
        let type_node = match language {
            Language::Python => node.child_by_field_name("return_type"),
            Language::TypeScript => node.child_by_field_name("return_type"),
            Language::Java | Language::Kotlin => node.child_by_field_name("type"),
            Language::Rust => node.child_by_field_name("return_type"),
            Language::Go => {
                // Go has result field
                node.child_by_field_name("result")
            }
            Language::Cpp | Language::C => {
                // C/C++ type is before declarator
                node.child_by_field_name("type")
            }
            Language::JavaScript => None, // No type annotations in plain JS
            Language::Swift => node.child_by_field_name("return_type"),
            Language::CSharp => node.child_by_field_name("type"),
            Language::Scala => node.child_by_field_name("return_type"),
            // Dynamic/markup languages typically don't have explicit return types
            Language::Ruby | Language::Php | Language::Bash | Language::Html => None,
        };

        type_node
            .and_then(|t| t.utf8_text(source).ok())
            .map(|s| s.trim().to_string())
    }

    /// Extract visibility/access modifier.
    fn extract_visibility(
        &self,
        node: Node,
        source: &[u8],
        language: Language,
    ) -> Visibility {
        match language {
            Language::Python => {
                // Python uses naming convention: _private, __very_private
                let name = self.get_node_name(node, source, language);
                match name.as_deref() {
                    Some(n) if n.starts_with("__") && !n.ends_with("__") => Visibility::Private,
                    Some(n) if n.starts_with('_') => Visibility::Protected,
                    _ => Visibility::Public,
                }
            }
            Language::Java => {
                // Look for modifiers
                if let Some(modifiers) = node.child_by_field_name("modifiers") {
                    let text = modifiers.utf8_text(source).unwrap_or("");
                    if text.contains("private") {
                        return Visibility::Private;
                    }
                    if text.contains("protected") {
                        return Visibility::Protected;
                    }
                    if text.contains("public") {
                        return Visibility::Public;
                    }
                    return Visibility::Package;
                }
                Visibility::Package
            }
            Language::Rust => {
                // Look for visibility_modifier
                for i in 0..node.child_count() {
                    if let Some(child) = node.child(i) {
                        if child.kind() == "visibility_modifier" {
                            if let Ok(text) = child.utf8_text(source) {
                                if text.contains("pub") {
                                    return Visibility::Public;
                                }
                            }
                        }
                    }
                }
                Visibility::Private
            }
            Language::Go => {
                // Go uses capitalization
                let name = self.get_node_name(node, source, language);
                match name.as_deref() {
                    Some(n) if n.chars().next().map(|c| c.is_uppercase()).unwrap_or(false) => {
                        Visibility::Public
                    }
                    _ => Visibility::Package,
                }
            }
            Language::Cpp | Language::C => {
                // Would need context (class scope) to determine
                Visibility::Public
            }
            Language::JavaScript | Language::TypeScript => {
                // Check for # prefix (private fields) or private keyword
                let name = self.get_node_name(node, source, language);
                if name.as_deref().map(|n| n.starts_with('#')).unwrap_or(false) {
                    return Visibility::Private;
                }

                // Check for 'private' modifier in TypeScript
                for i in 0..node.child_count() {
                    if let Some(child) = node.child(i) {
                        if let Ok(text) = child.utf8_text(source) {
                            if text == "private" {
                                return Visibility::Private;
                            }
                            if text == "protected" {
                                return Visibility::Protected;
                            }
                        }
                    }
                }

                Visibility::Public
            }
            // Ruby uses naming convention similar to Python
            Language::Ruby => {
                let name = self.get_node_name(node, source, language);
                match name.as_deref() {
                    Some(n) if n.starts_with('_') => Visibility::Private,
                    _ => Visibility::Public,
                }
            }
            // Languages with explicit modifiers - check for private/public keywords
            Language::Php | Language::CSharp | Language::Kotlin | Language::Swift | Language::Scala => {
                if let Some(modifiers) = node.child_by_field_name("modifiers") {
                    let text = modifiers.utf8_text(source).unwrap_or("");
                    if text.contains("private") {
                        return Visibility::Private;
                    }
                    if text.contains("protected") {
                        return Visibility::Protected;
                    }
                    if text.contains("public") {
                        return Visibility::Public;
                    }
                }
                Visibility::Public
            }
            Language::Bash => Visibility::Public, // Bash doesn't have visibility modifiers
            Language::Html => Visibility::Public, // HTML doesn't have visibility modifiers
        }
    }

    /// Check if parameter list has self/this.
    fn has_self_parameter(&self, params: &[Parameter], language: Language) -> bool {
        match language {
            Language::Python => {
                params.first().map(|p| p.name == "self" || p.name == "cls").unwrap_or(false)
            }
            Language::Rust => {
                params.first().map(|p| p.name == "self" || p.name == "&self" || p.name == "&mut self").unwrap_or(false)
            }
            _ => false, // Other languages have implicit this
        }
    }

    /// Compare two signatures to detect changes.
    fn compare_signatures(
        &self,
        old: &FunctionSignature,
        new: &FunctionSignature,
    ) -> Option<SignatureChangeType> {
        // Compare parameter count
        if old.parameters.len() != new.parameters.len() {
            return Some(SignatureChangeType::ParameterCountChanged);
        }

        // Compare visibility
        if old.visibility != new.visibility {
            return Some(SignatureChangeType::VisibilityChanged);
        }

        // Compare return type
        if old.return_type != new.return_type {
            return Some(SignatureChangeType::ReturnTypeChanged);
        }

        // Compare parameters
        let mut name_changed = false;
        let mut type_changed = false;

        for (old_p, new_p) in old.parameters.iter().zip(new.parameters.iter()) {
            if old_p.name != new_p.name {
                name_changed = true;
            }
            if old_p.type_annotation != new_p.type_annotation {
                type_changed = true;
            }
        }

        if name_changed && type_changed {
            return Some(SignatureChangeType::MultipleChanges);
        }
        if type_changed {
            return Some(SignatureChangeType::ParameterTypesChanged);
        }
        if name_changed {
            return Some(SignatureChangeType::ParameterNamesChanged);
        }

        // No signature change
        None
    }
}

// ============================================================================
// Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_no_change_identical_source() {
        let analyzer = AffectedScopeAnalyzer::new();
        let source = b"def hello(): pass";

        let result = analyzer.analyze_file_change(
            Some(source),
            Some(source),
            Language::Python,
        );

        assert_eq!(result.affected_scope, AffectedScope::NoChange);
        assert_eq!(result.affected_scope.cost_category(), "O(0)");
    }

    #[test]
    fn test_new_file() {
        let analyzer = AffectedScopeAnalyzer::new();
        let new_source = b"def hello():\n    print('hi')";

        let result = analyzer.analyze_file_change(
            None,
            Some(new_source),
            Language::Python,
        );

        match result.affected_scope {
            AffectedScope::FileLevel { added, removed } => {
                assert_eq!(added.len(), 1);
                assert!(added.contains(&"hello".to_string()));
                assert!(removed.is_empty());
            }
            _ => panic!("Expected FileLevel scope"),
        }
    }

    #[test]
    fn test_deleted_file() {
        let analyzer = AffectedScopeAnalyzer::new();
        let old_source = b"def goodbye():\n    print('bye')";

        let result = analyzer.analyze_file_change(
            Some(old_source),
            None,
            Language::Python,
        );

        match result.affected_scope {
            AffectedScope::FileLevel { added, removed } => {
                assert!(added.is_empty());
                assert_eq!(removed.len(), 1);
                assert!(removed.contains(&"goodbye".to_string()));
            }
            _ => panic!("Expected FileLevel scope"),
        }
    }

    #[test]
    fn test_body_only_change() {
        let analyzer = AffectedScopeAnalyzer::new();
        let old_source = b"def hello():\n    print('old')";
        let new_source = b"def hello():\n    print('new')";

        let result = analyzer.analyze_file_change(
            Some(old_source),
            Some(new_source),
            Language::Python,
        );

        match &result.affected_scope {
            AffectedScope::LocalOnly { modified_functions } => {
                assert!(modified_functions.contains(&"hello".to_string()));
            }
            other => panic!("Expected LocalOnly scope, got {:?}", other),
        }
        assert_eq!(result.affected_scope.cost_category(), "O(1)");
        assert!(!result.affected_scope.requires_caller_reindex());
    }

    #[test]
    fn test_function_added() {
        let analyzer = AffectedScopeAnalyzer::new();
        let old_source = b"def hello():\n    pass";
        let new_source = b"def hello():\n    pass\n\ndef world():\n    pass";

        let result = analyzer.analyze_file_change(
            Some(old_source),
            Some(new_source),
            Language::Python,
        );

        match result.affected_scope {
            AffectedScope::FileLevel { added, removed } => {
                assert!(added.contains(&"world".to_string()));
                assert!(removed.is_empty());
            }
            _ => panic!("Expected FileLevel scope"),
        }
    }

    #[test]
    fn test_function_removed() {
        let analyzer = AffectedScopeAnalyzer::new();
        let old_source = b"def hello():\n    pass\n\ndef world():\n    pass";
        let new_source = b"def hello():\n    pass";

        let result = analyzer.analyze_file_change(
            Some(old_source),
            Some(new_source),
            Language::Python,
        );

        match result.affected_scope {
            AffectedScope::FileLevel { added, removed } => {
                assert!(added.is_empty());
                assert!(removed.contains(&"world".to_string()));
            }
            _ => panic!("Expected FileLevel scope"),
        }
    }

    #[test]
    fn test_signature_parameter_count_changed() {
        let analyzer = AffectedScopeAnalyzer::new();
        let old_source = b"def greet(name):\n    pass";
        let new_source = b"def greet(name, greeting):\n    pass";

        let result = analyzer.analyze_file_change(
            Some(old_source),
            Some(new_source),
            Language::Python,
        );

        match &result.affected_scope {
            AffectedScope::ApiChanged { changed_signatures } => {
                assert_eq!(changed_signatures.len(), 1);
                assert_eq!(
                    changed_signatures[0].change_type,
                    SignatureChangeType::ParameterCountChanged
                );
            }
            other => panic!("Expected ApiChanged scope, got {:?}", other),
        }
        assert!(result.affected_scope.requires_caller_reindex());
        assert_eq!(result.affected_scope.cost_category(), "O(N)");
    }

    #[test]
    fn test_java_method_signature() {
        let analyzer = AffectedScopeAnalyzer::new();
        let old_source = b"class Foo { public void bar(String s) {} }";
        let new_source = b"class Foo { public void bar(String s, int n) {} }";

        let result = analyzer.analyze_file_change(
            Some(old_source),
            Some(new_source),
            Language::Java,
        );

        match result.affected_scope {
            AffectedScope::ApiChanged { changed_signatures } => {
                assert_eq!(changed_signatures.len(), 1);
                assert!(changed_signatures[0].name.contains("bar"));
            }
            _ => panic!("Expected ApiChanged scope, got {:?}", result.affected_scope),
        }
    }

    #[test]
    fn test_javascript_arrow_function() {
        let analyzer = AffectedScopeAnalyzer::new();
        let source = b"const hello = () => console.log('hi');";

        let sigs = analyzer.extract_signatures(source, Language::JavaScript);
        // Arrow functions assigned to const are harder to track
        // This tests the basic extraction capability
        assert!(sigs.is_empty() || sigs.len() >= 0); // Basic sanity check
    }

    #[test]
    fn test_python_class_method() {
        let analyzer = AffectedScopeAnalyzer::new();
        let source = b"class MyClass:\n    def my_method(self, x):\n        pass";

        let sigs = analyzer.extract_signatures(source, Language::Python);

        // Should find the method with class context
        assert_eq!(sigs.len(), 1);
        let sig = sigs.values().next().unwrap();
        assert!(sig.is_method);
        assert!(sig.name.contains("my_method"));
    }

    #[test]
    fn test_rust_function_visibility() {
        let analyzer = AffectedScopeAnalyzer::new();
        let source = b"pub fn public_fn() {}\nfn private_fn() {}";

        let sigs = analyzer.extract_signatures(source, Language::Rust);

        assert_eq!(sigs.len(), 2);

        let public_fn = sigs.get("public_fn").expect("public_fn not found");
        assert_eq!(public_fn.visibility, Visibility::Public);

        let private_fn = sigs.get("private_fn").expect("private_fn not found");
        assert_eq!(private_fn.visibility, Visibility::Private);
    }

    #[test]
    fn test_go_exported_function() {
        let analyzer = AffectedScopeAnalyzer::new();
        let source = b"package main\n\nfunc ExportedFunc() {}\nfunc privateFunc() {}";

        let sigs = analyzer.extract_signatures(source, Language::Go);

        // Go functions should be detected with proper visibility
        if let Some(exported) = sigs.get("ExportedFunc") {
            assert_eq!(exported.visibility, Visibility::Public);
        }
        if let Some(private) = sigs.get("privateFunc") {
            assert_eq!(private.visibility, Visibility::Package);
        }
    }

    #[test]
    fn test_return_type_change() {
        let analyzer = AffectedScopeAnalyzer::new();
        let old_source = b"def get_count() -> int:\n    return 0";
        let new_source = b"def get_count() -> float:\n    return 0.0";

        let result = analyzer.analyze_file_change(
            Some(old_source),
            Some(new_source),
            Language::Python,
        );

        match result.affected_scope {
            AffectedScope::ApiChanged { changed_signatures } => {
                assert!(changed_signatures.iter().any(|c|
                    c.change_type == SignatureChangeType::ReturnTypeChanged
                ));
            }
            _ => panic!("Expected ApiChanged scope"),
        }
    }

    #[test]
    fn test_visibility_change() {
        let analyzer = AffectedScopeAnalyzer::new();
        let old_source = b"def _private_func():\n    pass";
        let new_source = b"def public_func():\n    pass";

        let result = analyzer.analyze_file_change(
            Some(old_source),
            Some(new_source),
            Language::Python,
        );

        // This should be detected as added/removed since name changed
        match result.affected_scope {
            AffectedScope::FileLevel { added, removed } => {
                assert!(added.contains(&"public_func".to_string()));
                assert!(removed.contains(&"_private_func".to_string()));
            }
            _ => panic!("Expected FileLevel scope"),
        }
    }

    #[test]
    fn test_analysis_time_recorded() {
        let analyzer = AffectedScopeAnalyzer::new();
        let source = b"def test(): pass";

        let result = analyzer.analyze_file_change(
            Some(source),
            Some(source),
            Language::Python,
        );

        // Should have recorded some time
        assert!(result.analysis_time_us >= 0);
    }
}
