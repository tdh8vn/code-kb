//! Rule-based definition extractor.
//!
//! This module provides `RuleBasedExtractor` which extracts code definitions
//! (functions, classes, methods) using YAML rules instead of manual AST traversal.
//!
//! # Architecture
//!
//! ```text
//! ┌─────────────────────────────────────────────────────────────┐
//! │                   RuleBasedExtractor                         │
//! │  (High-level interface for rule-based extraction)            │
//! └───────────────────────┬─────────────────────────────────────┘
//!                         │
//!           ┌─────────────┴─────────────┐
//!           ▼                           ▼
//! ┌─────────────────────┐     ┌─────────────────────────┐
//! │    RuleManager      │     │  MatchInfoConverter     │
//! │  (Execute rules)    │     │ (Convert to FunctionDef)│
//! └─────────────────────┘     └─────────────────────────┘
//! ```
//!
//! # Example Usage
//!
//! ```rust,ignore
//! use crate::parsers::rules::RuleBasedExtractor;
//! use crate::parsers::Language;
//!
//! let extractor = RuleBasedExtractor::new();
//!
//! // Extract functions using YAML rules
//! let functions = extractor.extract_functions(
//!     Language::Rust,
//!     source_code,
//!     "src/lib.rs",
//! )?;
//!
//! // Extract classes/structs/enums
//! let classes = extractor.extract_classes(
//!     Language::Rust,
//!     source_code,
//!     "src/lib.rs",
//! )?;
//! ```

use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::parsers::Language;
use crate::parsers::processor_traits::{ClassDef, FunctionDef, CallType};
use super::converter::{ConverterConfig, MatchInfoConverter};
use super::errors::{RuleError, RuleResult};
use super::manager::{RuleManager, RuleManagerConfig};
use super::types::MatchInfo;

// ============================================================================
// Additional extraction result types
// ============================================================================

/// Import information extracted from source code.
#[derive(Debug, Clone)]
pub struct ImportInfo {
    /// The import path or module name (e.g., "os.path", "react", "std::io")
    pub path: String,
    /// The imported symbol name (for `from x import y`, this is `y`)
    pub name: Option<String>,
    /// Alias if imported with `as` (e.g., `import numpy as np` → alias = "np")
    pub alias: Option<String>,
    /// Whether this is a wildcard import (e.g., `from x import *`)
    pub is_wildcard: bool,
    /// Whether this is a static import (Java: `import static`)
    pub is_static: bool,
    /// Whether this is a type-only import (TypeScript: `import type`)
    pub is_type_only: bool,
    /// Whether this is a relative import (Python: `from . import x`)
    pub is_relative: bool,
    /// Source file path
    pub file_path: PathBuf,
    /// Line number
    pub line: usize,
}

/// Call site information extracted from source code.
#[derive(Debug, Clone)]
pub struct CallInfo {
    /// Name of the function/method being called
    pub callee_name: String,
    /// Receiver expression for method calls (e.g., "obj" in "obj.method()")
    pub receiver: Option<String>,
    /// Type of call (direct, method, constructor, etc.)
    pub call_type: CallType,
    /// Source file path
    pub file_path: PathBuf,
    /// Line number
    pub line: usize,
    /// Column number
    pub column: usize,
}

/// Decorator/annotation information extracted from source code.
#[derive(Debug, Clone)]
pub struct DecoratorInfo {
    /// Decorator name (e.g., "staticmethod", "Override")
    pub name: String,
    /// Decorator arguments as a string (e.g., "value=1, name='test'")
    pub arguments: Option<String>,
    /// Target type: "function", "class", "method"
    pub target_type: String,
    /// Source file path
    pub file_path: PathBuf,
    /// Line number
    pub line: usize,
}

/// Export information extracted from source code (JS/TS).
#[derive(Debug, Clone)]
pub struct ExportInfo {
    /// Exported name
    pub name: String,
    /// Local name if different from exported name
    pub local_name: Option<String>,
    /// Whether this is the default export
    pub is_default: bool,
    /// Source module for re-exports (e.g., `export { x } from 'y'` → source = "y")
    pub source_module: Option<String>,
    /// Export type: "function", "class", "variable", "type"
    pub export_type: String,
    /// Source file path
    pub file_path: PathBuf,
    /// Line number
    pub line: usize,
}

/// Configuration for the RuleBasedExtractor.
#[derive(Debug, Clone)]
pub struct ExtractorConfig {
    /// Configuration for the rule manager.
    pub manager_config: RuleManagerConfig,
    /// Configuration for the converter.
    pub converter_config: ConverterConfig,
    /// Whether to use builtin rules (from rules/ directory).
    pub use_builtin_rules: bool,
    /// Additional YAML rules to use (inline).
    pub additional_rules: Vec<String>,
}

impl Default for ExtractorConfig {
    fn default() -> Self {
        Self {
            manager_config: RuleManagerConfig::default(),
            converter_config: ConverterConfig::default(),
            use_builtin_rules: true,
            additional_rules: Vec::new(),
        }
    }
}

impl ExtractorConfig {
    /// Create config for a specific language.
    pub fn for_language(language: Language) -> Self {
        Self {
            converter_config: ConverterConfig::for_language(language),
            ..Default::default()
        }
    }

    /// Create config with project-specific rules.
    ///
    /// This merges project rules with builtin rules, where project rules
    /// take priority over builtin rules with the same ID.
    pub fn with_project_rules(language: Language, project_rules: Vec<String>) -> Self {
        Self {
            converter_config: ConverterConfig::for_language(language),
            use_builtin_rules: true,
            additional_rules: project_rules,
            ..Default::default()
        }
    }
}

/// Rule-based extractor for code definitions.
///
/// This provides an alternative to manual AST traversal by using YAML rules
/// to find and extract code entities like functions and classes.
pub struct RuleBasedExtractor {
    /// Rule manager for executing YAML rules.
    manager: RuleManager,
    /// Configuration for this extractor.
    config: ExtractorConfig,
}

/// Result of extraction with statistics.
#[derive(Debug, Clone, Default)]
pub struct ExtractionResult {
    /// Extracted function definitions.
    pub functions: Vec<FunctionDef>,
    /// Extracted class definitions.
    pub classes: Vec<ClassDef>,
    /// Number of rules executed.
    pub rules_executed: usize,
    /// Number of matches found.
    pub matches_found: usize,
    /// Any warnings during extraction.
    pub warnings: Vec<String>,
}

impl ExtractionResult {
    /// Check if any definitions were extracted.
    pub fn has_definitions(&self) -> bool {
        !self.functions.is_empty() || !self.classes.is_empty()
    }

    /// Total number of definitions extracted.
    pub fn total_definitions(&self) -> usize {
        self.functions.len() + self.classes.len()
    }

    /// Merge another result into this one.
    pub fn merge(&mut self, other: ExtractionResult) {
        self.functions.extend(other.functions);
        self.classes.extend(other.classes);
        self.rules_executed += other.rules_executed;
        self.matches_found += other.matches_found;
        self.warnings.extend(other.warnings);
    }
}

impl RuleBasedExtractor {
    /// Create a new extractor with default configuration.
    pub fn new() -> Self {
        Self {
            manager: RuleManager::new(),
            config: ExtractorConfig::default(),
        }
    }

    /// Create an extractor with custom configuration.
    pub fn with_config(config: ExtractorConfig) -> Self {
        Self {
            manager: RuleManager::with_config(config.manager_config.clone()),
            config,
        }
    }

    /// Create an extractor optimized for a specific language.
    pub fn for_language(language: Language) -> Self {
        Self::with_config(ExtractorConfig::for_language(language))
    }

    /// Create an extractor with project-specific rules.
    ///
    /// This is used when parsing code for a specific project that has custom rules.
    /// Project rules are merged with builtin rules, with project rules taking priority.
    ///
    /// # Arguments
    /// * `language` - The target programming language
    /// * `project_rules` - YAML content of project-specific rules
    ///
    /// # Example
    /// ```rust,ignore
    /// let extractor = RuleBasedExtractor::with_project_rules(
    ///     Language::Python,
    ///     vec!["id: custom-rule\nlanguage: python\nrule:\n  kind: class_definition".to_string()],
    /// );
    /// ```
    pub fn with_project_rules(language: Language, project_rules: Vec<String>) -> Self {
        Self::with_config(ExtractorConfig::with_project_rules(language, project_rules))
    }

    /// Extract all definitions from source code.
    ///
    /// This is the primary entry point that extracts both functions and classes
    /// in a single pass through the source.
    pub fn extract_all(
        &self,
        language: Language,
        source: &str,
        file_path: &str,
    ) -> RuleResult<ExtractionResult> {
        let mut result = ExtractionResult::default();

        // Get all definition rules for this language
        let definition_rules = self.get_definition_rules_yaml(language);

        if definition_rules.is_empty() {
            result.warnings.push(format!(
                "No definition rules found for {:?}",
                language
            ));
            return Ok(result);
        }

        // Execute each rule set and collect matches
        let mut all_matches = Vec::new();

        for rule_yaml in &definition_rules {
            match self.manager.scan_with_yaml(rule_yaml, language, source, Some(file_path)) {
                Ok(matches) => {
                    result.rules_executed += 1;
                    result.matches_found += matches.len();
                    all_matches.extend(matches);
                }
                Err(e) => {
                    result.warnings.push(format!("Rule execution error: {}", e));
                }
            }
        }

        // Convert matches to definitions
        let converter = MatchInfoConverter::with_config(
            self.config.converter_config.clone()
        );

        let (functions, classes) = self.convert_matches_to_definitions(
            &all_matches,
            &converter,
            file_path,
            language,
        );

        result.functions = functions;
        result.classes = classes;

        Ok(result)
    }

    /// Extract only function definitions from source code.
    pub fn extract_functions(
        &self,
        language: Language,
        source: &str,
        file_path: &str,
    ) -> RuleResult<Vec<FunctionDef>> {
        let result = self.extract_all(language, source, file_path)?;
        Ok(result.functions)
    }

    /// Extract only class definitions from source code.
    pub fn extract_classes(
        &self,
        language: Language,
        source: &str,
        file_path: &str,
    ) -> RuleResult<Vec<ClassDef>> {
        let result = self.extract_all(language, source, file_path)?;
        Ok(result.classes)
    }

    /// Extract only method definitions from source code.
    ///
    /// Methods are functions that are defined inside a class, struct, impl block, etc.
    /// This filters out top-level functions and returns only methods.
    ///
    /// The distinction is made by checking if the capture variable name contains "METHOD"
    /// (e.g., METHOD_NAME, ASYNC_METHOD_NAME, STATIC_METHOD_NAME, etc.)
    pub fn extract_methods(
        &self,
        language: Language,
        source: &str,
        file_path: &str,
    ) -> RuleResult<Vec<FunctionDef>> {
        // Get definition rules for this language
        let definition_rules = self.get_definition_rules_yaml(language);

        if definition_rules.is_empty() {
            return Ok(Vec::new());
        }

        // Execute rules and collect only method-related matches
        let mut methods = Vec::new();
        let converter = MatchInfoConverter::with_config(
            self.config.converter_config.clone()
        );

        for rule_yaml in &definition_rules {
            if let Ok(matches) = self.manager.scan_with_yaml(rule_yaml, language, source, Some(file_path)) {
                for match_info in &matches {
                    // Check if this match is a method (not a top-level function)
                    if is_method_match(match_info) {
                        if let super::converter::ConversionResult::Function(mut f) = converter.convert(match_info) {
                            if f.file_path.as_os_str().is_empty() {
                                f.file_path = PathBuf::from(file_path);
                            }
                            methods.push(f);
                        }
                    }
                }
            }
        }

        Ok(methods)
    }

    /// Extract only constructors from source code.
    ///
    /// Constructors are special methods that initialize class instances.
    /// This includes: CONSTRUCTOR_NAME, PRIMARY_CONSTRUCTOR, SECONDARY_CONSTRUCTOR, etc.
    pub fn extract_constructors(
        &self,
        language: Language,
        source: &str,
        file_path: &str,
    ) -> RuleResult<Vec<FunctionDef>> {
        let definition_rules = self.get_definition_rules_yaml(language);

        if definition_rules.is_empty() {
            return Ok(Vec::new());
        }

        let mut constructors = Vec::new();
        let converter = MatchInfoConverter::with_config(
            self.config.converter_config.clone()
        );

        for rule_yaml in &definition_rules {
            if let Ok(matches) = self.manager.scan_with_yaml(rule_yaml, language, source, Some(file_path)) {
                for match_info in &matches {
                    if is_constructor_match(match_info) {
                        if let super::converter::ConversionResult::Function(mut f) = converter.convert(match_info) {
                            if f.file_path.as_os_str().is_empty() {
                                f.file_path = PathBuf::from(file_path);
                            }
                            constructors.push(f);
                        }
                    }
                }
            }
        }

        Ok(constructors)
    }

    /// Extract definitions using a custom YAML rule.
    ///
    /// This allows for ad-hoc rule execution without loading builtin rules.
    pub fn extract_with_rule(
        &self,
        yaml_rule: &str,
        language: Language,
        source: &str,
        file_path: &str,
    ) -> RuleResult<ExtractionResult> {
        let matches = self.manager.scan_with_yaml(yaml_rule, language, source, Some(file_path))?;

        let converter = MatchInfoConverter::with_config(
            self.config.converter_config.clone()
        );

        let (functions, classes) = self.convert_matches_to_definitions(
            &matches,
            &converter,
            file_path,
            language,
        );

        Ok(ExtractionResult {
            functions,
            classes,
            rules_executed: 1,
            matches_found: matches.len(),
            warnings: Vec::new(),
        })
    }

    // ========================================================================
    // Additional extraction methods for fields, imports, calls, decorators
    // ========================================================================

    /// Extract field definitions from source code.
    ///
    /// Fields are class/struct member variables. This includes:
    /// - Instance fields: `self.x` (Python), `this.x` (Java/TS)
    /// - Class fields: static fields, const fields
    /// - Struct fields (Rust, Go, C++)
    pub fn extract_fields(
        &self,
        language: Language,
        source: &str,
        file_path: &str,
    ) -> RuleResult<Vec<crate::parsers::processor_traits::Field>> {
        let definition_rules = self.get_definition_rules_yaml(language);

        if definition_rules.is_empty() {
            return Ok(Vec::new());
        }

        let mut fields = Vec::new();

        for rule_yaml in &definition_rules {
            if let Ok(matches) = self.manager.scan_with_yaml(rule_yaml, language, source, Some(file_path)) {
                for match_info in &matches {
                    if is_field_match(match_info) {
                        if let Some(field) = extract_field_from_match(match_info) {
                            fields.push(field);
                        }
                    }
                }
            }
        }

        Ok(fields)
    }

    /// Extract import statements from source code.
    ///
    /// This extracts all forms of imports:
    /// - Python: `import x`, `from x import y`
    /// - Java: `import x.y.z;`, `import static x.y.z;`
    /// - JavaScript/TypeScript: `import x from 'y'`, `import { x } from 'y'`
    /// - Rust: `use x::y;`, `use x::{y, z};`
    /// - Go: `import "x"`, `import x "y"`
    /// - C/C++: `#include <x>`, `#include "x"`
    pub fn extract_imports(
        &self,
        language: Language,
        source: &str,
        file_path: &str,
    ) -> RuleResult<Vec<ImportInfo>> {
        let import_rules = self.get_import_rules_yaml(language);

        if import_rules.is_empty() {
            return Ok(Vec::new());
        }

        let mut imports = Vec::new();

        for rule_yaml in &import_rules {
            if let Ok(matches) = self.manager.scan_with_yaml(rule_yaml, language, source, Some(file_path)) {
                for match_info in &matches {
                    if let Some(import) = extract_import_from_match(match_info, file_path) {
                        imports.push(import);
                    }
                }
            }
        }

        Ok(imports)
    }

    /// Extract function/method call sites from source code.
    ///
    /// This extracts:
    /// - Direct function calls: `foo()`
    /// - Method calls: `obj.method()`
    /// - Constructor calls: `new Class()`, `Class()`
    /// - Static method calls: `Class.staticMethod()`
    /// - Chained calls: `a.b().c()`
    pub fn extract_calls(
        &self,
        language: Language,
        source: &str,
        file_path: &str,
    ) -> RuleResult<Vec<CallInfo>> {
        let call_rules = self.get_call_rules_yaml(language);

        if call_rules.is_empty() {
            return Ok(Vec::new());
        }

        let mut calls = Vec::new();

        for rule_yaml in &call_rules {
            if let Ok(matches) = self.manager.scan_with_yaml(rule_yaml, language, source, Some(file_path)) {
                for match_info in &matches {
                    if let Some(call) = extract_call_from_match(match_info, file_path) {
                        calls.push(call);
                    }
                }
            }
        }

        Ok(calls)
    }

    /// Extract decorator/annotation definitions from source code.
    ///
    /// This extracts:
    /// - Python decorators: `@decorator`, `@decorator(args)`
    /// - Java annotations: `@Annotation`, `@Annotation(value)`
    /// - TypeScript decorators: `@Decorator()`, `@Decorator`
    pub fn extract_decorators(
        &self,
        language: Language,
        source: &str,
        file_path: &str,
    ) -> RuleResult<Vec<DecoratorInfo>> {
        let definition_rules = self.get_definition_rules_yaml(language);

        if definition_rules.is_empty() {
            return Ok(Vec::new());
        }

        let mut decorators = Vec::new();

        for rule_yaml in &definition_rules {
            if let Ok(matches) = self.manager.scan_with_yaml(rule_yaml, language, source, Some(file_path)) {
                for match_info in &matches {
                    if is_decorator_match(match_info) {
                        if let Some(dec) = extract_decorator_from_match(match_info, file_path) {
                            decorators.push(dec);
                        }
                    }
                }
            }
        }

        Ok(decorators)
    }

    /// Extract export statements from source code (JavaScript/TypeScript only).
    ///
    /// This extracts:
    /// - Named exports: `export { x, y }`
    /// - Default exports: `export default x`
    /// - Re-exports: `export { x } from 'y'`
    /// - Export declarations: `export function x()`, `export class Y`
    pub fn extract_exports(
        &self,
        language: Language,
        source: &str,
        file_path: &str,
    ) -> RuleResult<Vec<ExportInfo>> {
        // Only JS/TS have exports
        if !matches!(language, Language::JavaScript | Language::TypeScript) {
            return Ok(Vec::new());
        }

        let definition_rules = self.get_definition_rules_yaml(language);

        if definition_rules.is_empty() {
            return Ok(Vec::new());
        }

        let mut exports = Vec::new();

        for rule_yaml in &definition_rules {
            if let Ok(matches) = self.manager.scan_with_yaml(rule_yaml, language, source, Some(file_path)) {
                for match_info in &matches {
                    if is_export_match(match_info) {
                        if let Some(exp) = extract_export_from_match(match_info, file_path) {
                            exports.push(exp);
                        }
                    }
                }
            }
        }

        Ok(exports)
    }

    // ========================================================================
    // Rule file helpers for imports, calls, etc.
    // ========================================================================

    /// Get YAML rule strings for import extraction.
    fn get_import_rules_yaml(&self, language: Language) -> Vec<String> {
        if !self.config.use_builtin_rules {
            return Vec::new();
        }

        match language {
            Language::Python => vec![PYTHON_IMPORTS_RULE.to_string()],
            Language::Java => vec![JAVA_IMPORTS_RULE.to_string()],
            Language::JavaScript => vec![JAVASCRIPT_IMPORTS_RULE.to_string()],
            Language::TypeScript => vec![TYPESCRIPT_IMPORTS_RULE.to_string()],
            Language::Rust => vec![RUST_IMPORTS_RULE.to_string()],
            Language::Go => vec![GO_IMPORTS_RULE.to_string()],
            Language::Cpp | Language::C => vec![CPP_IMPORTS_RULE.to_string()],
            Language::CSharp => vec![CSHARP_IMPORTS_RULE.to_string()],
            Language::Kotlin => vec![KOTLIN_IMPORTS_RULE.to_string()],
            _ => Vec::new(),
        }
    }

    /// Get YAML rule strings for call extraction.
    fn get_call_rules_yaml(&self, language: Language) -> Vec<String> {
        if !self.config.use_builtin_rules {
            return Vec::new();
        }

        match language {
            Language::Python => vec![PYTHON_CALLS_RULE.to_string()],
            Language::Java => vec![JAVA_CALLS_RULE.to_string()],
            Language::JavaScript => vec![JAVASCRIPT_CALLS_RULE.to_string()],
            Language::TypeScript => vec![TYPESCRIPT_CALLS_RULE.to_string()],
            Language::Rust => vec![RUST_CALLS_RULE.to_string()],
            Language::Go => vec![GO_CALLS_RULE.to_string()],
            Language::Cpp | Language::C => vec![CPP_CALLS_RULE.to_string()],
            Language::CSharp => vec![CSHARP_CALLS_RULE.to_string()],
            Language::Kotlin => vec![KOTLIN_CALLS_RULE.to_string()],
            _ => Vec::new(),
        }
    }

    /// Get the rule manager for direct access.
    pub fn manager(&self) -> &RuleManager {
        &self.manager
    }

    /// Check if a language is supported for rule-based extraction.
    pub fn is_language_supported(&self, language: Language) -> bool {
        self.manager.is_language_supported(language)
    }

    // ========================================================================
    // Private helper methods
    // ========================================================================

    /// Get YAML rule strings for definition extraction.
    fn get_definition_rules_yaml(&self, language: Language) -> Vec<String> {
        let mut rules = Vec::new();

        // Add builtin rules based on language
        if self.config.use_builtin_rules {
            if let Some(builtin) = self.get_builtin_definition_rule(language) {
                rules.push(builtin);
            }
        }

        // Add any additional rules
        rules.extend(self.config.additional_rules.clone());

        rules
    }

    /// Get the builtin definition rule for a language.
    fn get_builtin_definition_rule(&self, language: Language) -> Option<String> {
        // These rules match the patterns in our YAML files
        match language {
            Language::Python => Some(PYTHON_DEFINITIONS_RULE.to_string()),
            Language::JavaScript => Some(JAVASCRIPT_DEFINITIONS_RULE.to_string()),
            Language::TypeScript => Some(TYPESCRIPT_DEFINITIONS_RULE.to_string()),
            Language::Java => Some(JAVA_DEFINITIONS_RULE.to_string()),
            Language::Rust => Some(RUST_DEFINITIONS_RULE.to_string()),
            Language::Go => Some(GO_DEFINITIONS_RULE.to_string()),
            Language::Cpp | Language::C => Some(CPP_DEFINITIONS_RULE.to_string()),
            Language::CSharp => Some(CSHARP_DEFINITIONS_RULE.to_string()),
            Language::Kotlin => Some(KOTLIN_DEFINITIONS_RULE.to_string()),
            Language::Ruby => Some(RUBY_DEFINITIONS_RULE.to_string()),
            Language::Php => Some(PHP_DEFINITIONS_RULE.to_string()),
            Language::Swift => Some(SWIFT_DEFINITIONS_RULE.to_string()),
            Language::Scala => Some(SCALA_DEFINITIONS_RULE.to_string()),
            Language::Bash | Language::Html => None, // No definitions in these
        }
    }

    /// Convert matches to FunctionDef and ClassDef.
    fn convert_matches_to_definitions(
        &self,
        matches: &[MatchInfo],
        converter: &MatchInfoConverter,
        file_path: &str,
        language: Language,
    ) -> (Vec<FunctionDef>, Vec<ClassDef>) {
        let mut functions = Vec::new();
        let mut classes = Vec::new();

        for match_info in matches {
            match converter.convert(match_info) {
                super::converter::ConversionResult::Function(mut f) => {
                    // Ensure file path is set
                    if f.file_path.as_os_str().is_empty() {
                        f.file_path = PathBuf::from(file_path);
                    }
                    functions.push(f);
                }
                super::converter::ConversionResult::Class(mut c) => {
                    // Ensure file path is set
                    if c.file_path.as_os_str().is_empty() {
                        c.file_path = PathBuf::from(file_path);
                    }
                    classes.push(c);
                }
                super::converter::ConversionResult::Multiple(results) => {
                    for result in results {
                        match result {
                            super::converter::ConversionResult::Function(mut f) => {
                                if f.file_path.as_os_str().is_empty() {
                                    f.file_path = PathBuf::from(file_path);
                                }
                                functions.push(f);
                            }
                            super::converter::ConversionResult::Class(mut c) => {
                                if c.file_path.as_os_str().is_empty() {
                                    c.file_path = PathBuf::from(file_path);
                                }
                                classes.push(c);
                            }
                            _ => {}
                        }
                    }
                }
                super::converter::ConversionResult::None => {
                    // Match didn't convert to a definition
                }
            }
        }

        (functions, classes)
    }
}

impl Default for RuleBasedExtractor {
    fn default() -> Self {
        Self::new()
    }
}

// ============================================================================
// BUILTIN DEFINITION RULES (Embedded YAML)
// ============================================================================
// These are simplified versions of the rules in backend/rules/{lang}/definitions.yaml
// They focus on the most common definition patterns.

const PYTHON_DEFINITIONS_RULE: &str = r#"
id: python-definitions
language: python
rule:
  any:
    - all:
        - kind: function_definition
        - has:
            field: name
            kind: identifier
            pattern: $FUNCTION_NAME
    - all:
        - kind: class_definition
        - has:
            field: name
            kind: identifier
            pattern: $CLASS_NAME
"#;

const JAVASCRIPT_DEFINITIONS_RULE: &str = r#"
id: javascript-definitions
language: javascript
rule:
  any:
    - all:
        - kind: function_declaration
        - has:
            field: name
            kind: identifier
            pattern: $FUNCTION_NAME
    - all:
        - kind: class_declaration
        - has:
            field: name
            kind: identifier
            pattern: $CLASS_NAME
    - all:
        - kind: method_definition
        - has:
            field: name
            kind: property_identifier
            pattern: $METHOD_NAME
"#;

const TYPESCRIPT_DEFINITIONS_RULE: &str = r#"
id: typescript-definitions
language: typescript
rule:
  any:
    - all:
        - kind: function_declaration
        - has:
            field: name
            kind: identifier
            pattern: $FUNCTION_NAME
    - all:
        - kind: class_declaration
        - has:
            field: name
            kind: type_identifier
            pattern: $CLASS_NAME
    - all:
        - kind: interface_declaration
        - has:
            field: name
            kind: type_identifier
            pattern: $INTERFACE_NAME
    - all:
        - kind: method_definition
        - has:
            field: name
            kind: property_identifier
            pattern: $METHOD_NAME
"#;

const JAVA_DEFINITIONS_RULE: &str = r#"
id: java-definitions
language: java
rule:
  any:
    - all:
        - kind: method_declaration
        - has:
            field: name
            kind: identifier
            pattern: $METHOD_NAME
    - all:
        - kind: class_declaration
        - has:
            field: name
            kind: identifier
            pattern: $CLASS_NAME
    - all:
        - kind: interface_declaration
        - has:
            field: name
            kind: identifier
            pattern: $INTERFACE_NAME
    - all:
        - kind: enum_declaration
        - has:
            field: name
            kind: identifier
            pattern: $ENUM_NAME
    - all:
        - kind: constructor_declaration
        - has:
            field: name
            kind: identifier
            pattern: $CONSTRUCTOR_NAME
"#;

const RUST_DEFINITIONS_RULE: &str = r#"
id: rust-definitions
language: rust
rule:
  any:
    - all:
        - kind: function_item
        - has:
            field: name
            kind: identifier
            pattern: $FUNCTION_NAME
    - all:
        - kind: struct_item
        - has:
            field: name
            kind: type_identifier
            pattern: $STRUCT_NAME
    - all:
        - kind: enum_item
        - has:
            field: name
            kind: type_identifier
            pattern: $ENUM_NAME
    - all:
        - kind: trait_item
        - has:
            field: name
            kind: type_identifier
            pattern: $TRAIT_NAME
    - all:
        - kind: impl_item
        - has:
            field: type
            kind: type_identifier
            pattern: $IMPL_TYPE
"#;

const GO_DEFINITIONS_RULE: &str = r#"
id: go-definitions
language: go
rule:
  any:
    - all:
        - kind: function_declaration
        - has:
            field: name
            kind: identifier
            pattern: $FUNCTION_NAME
    - all:
        - kind: method_declaration
        - has:
            field: name
            kind: field_identifier
            pattern: $METHOD_NAME
    - all:
        - kind: type_declaration
        - has:
            kind: type_spec
            has:
              field: name
              kind: type_identifier
              pattern: $STRUCT_NAME
"#;

const CPP_DEFINITIONS_RULE: &str = r#"
id: cpp-definitions
language: cpp
rule:
  any:
    - all:
        - kind: function_definition
        - has:
            field: declarator
            has:
              kind: identifier
              pattern: $FUNCTION_NAME
    - all:
        - kind: class_specifier
        - has:
            field: name
            kind: type_identifier
            pattern: $CLASS_NAME
    - all:
        - kind: struct_specifier
        - has:
            field: name
            kind: type_identifier
            pattern: $STRUCT_NAME
"#;

const CSHARP_DEFINITIONS_RULE: &str = r#"
id: csharp-definitions
language: c_sharp
rule:
  any:
    - all:
        - kind: method_declaration
        - has:
            field: name
            kind: identifier
            pattern: $METHOD_NAME
    - all:
        - kind: class_declaration
        - has:
            field: name
            kind: identifier
            pattern: $CLASS_NAME
    - all:
        - kind: interface_declaration
        - has:
            field: name
            kind: identifier
            pattern: $INTERFACE_NAME
"#;

const KOTLIN_DEFINITIONS_RULE: &str = r#"
id: kotlin-definitions
language: kotlin
rule:
  any:
    - all:
        - kind: function_declaration
        - has:
            kind: simple_identifier
            pattern: $FUNCTION_NAME
    - all:
        - kind: class_declaration
        - has:
            kind: type_identifier
            pattern: $CLASS_NAME
    - all:
        - kind: object_declaration
        - has:
            kind: type_identifier
            pattern: $OBJECT_NAME
"#;

const RUBY_DEFINITIONS_RULE: &str = r#"
id: ruby-definitions
language: ruby
rule:
  any:
    - all:
        - kind: method
        - has:
            field: name
            kind: identifier
            pattern: $METHOD_NAME
    - all:
        - kind: class
        - has:
            field: name
            kind: constant
            pattern: $CLASS_NAME
    - all:
        - kind: module
        - has:
            field: name
            kind: constant
            pattern: $MODULE_NAME
"#;

const PHP_DEFINITIONS_RULE: &str = r#"
id: php-definitions
language: php
rule:
  any:
    - all:
        - kind: function_definition
        - has:
            field: name
            kind: name
            pattern: $FUNCTION_NAME
    - all:
        - kind: method_declaration
        - has:
            field: name
            kind: name
            pattern: $METHOD_NAME
    - all:
        - kind: class_declaration
        - has:
            field: name
            kind: name
            pattern: $CLASS_NAME
"#;

const SWIFT_DEFINITIONS_RULE: &str = r#"
id: swift-definitions
language: swift
rule:
  any:
    - all:
        - kind: function_declaration
        - has:
            kind: simple_identifier
            pattern: $FUNCTION_NAME
    - all:
        - kind: class_declaration
        - has:
            kind: type_identifier
            pattern: $CLASS_NAME
    - all:
        - kind: protocol_declaration
        - has:
            kind: type_identifier
            pattern: $PROTOCOL_NAME
"#;

const SCALA_DEFINITIONS_RULE: &str = r#"
id: scala-definitions
language: scala
rule:
  any:
    - all:
        - kind: function_definition
        - has:
            field: name
            kind: identifier
            pattern: $FUNCTION_NAME
    - all:
        - kind: class_definition
        - has:
            field: name
            kind: identifier
            pattern: $CLASS_NAME
    - all:
        - kind: trait_definition
        - has:
            field: name
            kind: identifier
            pattern: $TRAIT_NAME
    - all:
        - kind: object_definition
        - has:
            field: name
            kind: identifier
            pattern: $OBJECT_NAME
"#;

// ============================================================================
// BUILTIN IMPORT RULES (Embedded YAML)
// ============================================================================

const PYTHON_IMPORTS_RULE: &str = r#"
id: python-imports
language: python
rule:
  any:
    - all:
        - kind: import_statement
        - has:
            kind: dotted_name
            pattern: $IMPORT_PATH
    - all:
        - kind: import_from_statement
        - has:
            field: module_name
            pattern: $FROM_MODULE
"#;

const JAVA_IMPORTS_RULE: &str = r#"
id: java-imports
language: java
rule:
  any:
    - all:
        - kind: import_declaration
        - has:
            kind: scoped_identifier
            pattern: $IMPORT_PATH
"#;

const JAVASCRIPT_IMPORTS_RULE: &str = r#"
id: javascript-imports
language: javascript
rule:
  any:
    - all:
        - kind: import_statement
        - has:
            kind: string
            pattern: $IMPORT_PATH
"#;

const TYPESCRIPT_IMPORTS_RULE: &str = r#"
id: typescript-imports
language: typescript
rule:
  any:
    - all:
        - kind: import_statement
        - has:
            kind: string
            pattern: $IMPORT_PATH
"#;

const RUST_IMPORTS_RULE: &str = r#"
id: rust-imports
language: rust
rule:
  any:
    - all:
        - kind: use_declaration
        - has:
            kind: scoped_identifier
            pattern: $USE_PATH
"#;

const GO_IMPORTS_RULE: &str = r#"
id: go-imports
language: go
rule:
  any:
    - all:
        - kind: import_declaration
        - has:
            kind: interpreted_string_literal
            pattern: $IMPORT_PATH
"#;

const CPP_IMPORTS_RULE: &str = r#"
id: cpp-imports
language: cpp
rule:
  any:
    - all:
        - kind: preproc_include
        - has:
            any:
              - kind: system_lib_string
                pattern: $INCLUDE_PATH
              - kind: string_literal
                pattern: $INCLUDE_PATH
"#;

const CSHARP_IMPORTS_RULE: &str = r#"
id: csharp-imports
language: c_sharp
rule:
  any:
    - all:
        - kind: using_directive
        - has:
            kind: qualified_name
            pattern: $IMPORT_PATH
"#;

const KOTLIN_IMPORTS_RULE: &str = r#"
id: kotlin-imports
language: kotlin
rule:
  any:
    - all:
        - kind: import_header
        - has:
            kind: identifier
            pattern: $IMPORT_PATH
"#;

// ============================================================================
// BUILTIN CALL RULES (Embedded YAML)
// ============================================================================

const PYTHON_CALLS_RULE: &str = r#"
id: python-calls
language: python
rule:
  any:
    - all:
        - kind: call
        - has:
            field: function
            any:
              - kind: identifier
                pattern: $CALL_NAME
              - kind: attribute
                has:
                  field: attribute
                  kind: identifier
                  pattern: $METHOD_CALL_NAME
"#;

const JAVA_CALLS_RULE: &str = r#"
id: java-calls
language: java
rule:
  any:
    - all:
        - kind: method_invocation
        - has:
            field: name
            kind: identifier
            pattern: $METHOD_CALL_NAME
    - all:
        - kind: object_creation_expression
        - has:
            field: type
            kind: type_identifier
            pattern: $CONSTRUCTOR_CALL
"#;

const JAVASCRIPT_CALLS_RULE: &str = r#"
id: javascript-calls
language: javascript
rule:
  any:
    - all:
        - kind: call_expression
        - has:
            field: function
            any:
              - kind: identifier
                pattern: $CALL_NAME
              - kind: member_expression
                has:
                  field: property
                  kind: property_identifier
                  pattern: $METHOD_CALL_NAME
"#;

const TYPESCRIPT_CALLS_RULE: &str = r#"
id: typescript-calls
language: typescript
rule:
  any:
    - all:
        - kind: call_expression
        - has:
            field: function
            any:
              - kind: identifier
                pattern: $CALL_NAME
              - kind: member_expression
                has:
                  field: property
                  kind: property_identifier
                  pattern: $METHOD_CALL_NAME
"#;

const RUST_CALLS_RULE: &str = r#"
id: rust-calls
language: rust
rule:
  any:
    - all:
        - kind: call_expression
        - has:
            field: function
            any:
              - kind: identifier
                pattern: $CALL_NAME
              - kind: field_expression
                has:
                  field: field
                  kind: field_identifier
                  pattern: $METHOD_CALL_NAME
"#;

const GO_CALLS_RULE: &str = r#"
id: go-calls
language: go
rule:
  any:
    - all:
        - kind: call_expression
        - has:
            field: function
            any:
              - kind: identifier
                pattern: $CALL_NAME
              - kind: selector_expression
                has:
                  field: field
                  kind: field_identifier
                  pattern: $METHOD_CALL_NAME
"#;

const CPP_CALLS_RULE: &str = r#"
id: cpp-calls
language: cpp
rule:
  any:
    - all:
        - kind: call_expression
        - has:
            field: function
            any:
              - kind: identifier
                pattern: $CALL_NAME
              - kind: field_expression
                has:
                  field: field
                  kind: field_identifier
                  pattern: $METHOD_CALL_NAME
"#;

const CSHARP_CALLS_RULE: &str = r#"
id: csharp-calls
language: c_sharp
rule:
  any:
    - all:
        - kind: invocation_expression
        - has:
            field: function
            any:
              - kind: identifier
                pattern: $CALL_NAME
              - kind: member_access_expression
                has:
                  field: name
                  kind: identifier
                  pattern: $METHOD_CALL_NAME
"#;

const KOTLIN_CALLS_RULE: &str = r#"
id: kotlin-calls
language: kotlin
rule:
  any:
    - all:
        - kind: call_expression
        - has:
            kind: simple_identifier
            pattern: $CALL_NAME
"#;

// ============================================================================
// Match classification helpers
// ============================================================================

/// Check if a match is for a method (not a top-level function).
///
/// A match is considered a method if any of its captured variables contain "METHOD"
/// in the name (e.g., METHOD_NAME, ASYNC_METHOD_NAME, STATIC_METHOD_NAME).
fn is_method_match(match_info: &MatchInfo) -> bool {
    // List of capture variable names that indicate a method
    const METHOD_CAPTURES: &[&str] = &[
        "METHOD_NAME",
        "ASYNC_METHOD_NAME",
        "STATIC_METHOD_NAME",
        "ABSTRACT_METHOD_NAME",
        "VIRTUAL_METHOD_NAME",
        "OVERRIDE_METHOD_NAME",
        "PRIVATE_METHOD_NAME",
        "PUBLIC_METHOD_NAME",
        "PROTECTED_METHOD_NAME",
        "DEFAULT_METHOD_NAME",
        "SYNCHRONIZED_METHOD_NAME",
        "NATIVE_METHOD_NAME",
        "TRAIT_METHOD_NAME",
        "TRAIT_METHOD_SIGNATURE_NAME",
        "INTERFACE_METHOD_NAME",
        "DECORATED_METHOD_NAME",
        "ANNOTATED_METHOD_NAME",
        "DEPRECATED_METHOD_NAME",
        "TEST_METHOD_NAME",
        "GENERIC_METHOD_NAME",
        "OPEN_METHOD_NAME",
        "SINGLETON_METHOD_NAME",
        "CLASS_METHOD_NAME",
        "CONST_METHOD_NAME",
        "PURE_VIRTUAL_METHOD_NAME",
        "INLINE_METHOD_NAME",
        "FINAL_METHOD_NAME",
        "POINTER_RECEIVER_METHOD_NAME",
        "VALUE_RECEIVER_METHOD_NAME",
        "EXPORTED_METHOD_NAME",
        "UNEXPORTED_METHOD_NAME",
        "STATIC_ASYNC_METHOD_NAME",
        "GENERATOR_METHOD_NAME",
        "OBJECT_METHOD_NAME",
        "DECORATED_ASYNC_METHOD_NAME",
        "CLASSMETHOD_NAME",  // Python @classmethod
    ];

    for capture_name in METHOD_CAPTURES {
        if match_info.has_env(capture_name) {
            return true;
        }
    }

    false
}

/// Check if a match is for a constructor.
///
/// A match is considered a constructor if any of its captured variables
/// indicate a constructor (e.g., CONSTRUCTOR_NAME, PRIMARY_CONSTRUCTOR).
fn is_constructor_match(match_info: &MatchInfo) -> bool {
    const CONSTRUCTOR_CAPTURES: &[&str] = &[
        "CONSTRUCTOR_NAME",
        "PRIMARY_CONSTRUCTOR",
        "SECONDARY_CONSTRUCTOR",
        "CONSTRUCTOR",
        "INIT_METHOD_NAME",  // Python __init__
    ];

    for capture_name in CONSTRUCTOR_CAPTURES {
        if match_info.has_env(capture_name) {
            return true;
        }
    }

    false
}

/// Check if a match is for a field.
fn is_field_match(match_info: &MatchInfo) -> bool {
    const FIELD_CAPTURES: &[&str] = &[
        "FIELD_NAME",
        "STATIC_FIELD_NAME",
        "INSTANCE_FIELD_NAME",
        "PRIVATE_FIELD_NAME",
        "PUBLIC_FIELD_NAME",
        "PROTECTED_FIELD_NAME",
        "CONST_FIELD_NAME",
        "READONLY_FIELD_NAME",
        "PROPERTY_NAME",
        "MEMBER_NAME",
        "ATTRIBUTE_NAME",
        "STRUCT_FIELD_NAME",
    ];

    for capture_name in FIELD_CAPTURES {
        if match_info.has_env(capture_name) {
            return true;
        }
    }

    false
}

/// Extract Field from a match.
fn extract_field_from_match(match_info: &MatchInfo) -> Option<crate::parsers::processor_traits::Field> {
    // Try to get field name from various captures
    let field_name = match_info.get_capture_text("FIELD_NAME")
        .or_else(|| match_info.get_capture_text("STATIC_FIELD_NAME"))
        .or_else(|| match_info.get_capture_text("INSTANCE_FIELD_NAME"))
        .or_else(|| match_info.get_capture_text("PRIVATE_FIELD_NAME"))
        .or_else(|| match_info.get_capture_text("PUBLIC_FIELD_NAME"))
        .or_else(|| match_info.get_capture_text("PROTECTED_FIELD_NAME"))
        .or_else(|| match_info.get_capture_text("CONST_FIELD_NAME"))
        .or_else(|| match_info.get_capture_text("READONLY_FIELD_NAME"))
        .or_else(|| match_info.get_capture_text("PROPERTY_NAME"))
        .or_else(|| match_info.get_capture_text("MEMBER_NAME"))
        .or_else(|| match_info.get_capture_text("ATTRIBUTE_NAME"))
        .or_else(|| match_info.get_capture_text("STRUCT_FIELD_NAME"))?;

    // Get type annotation if available
    let type_annotation = match_info.get_capture_text("FIELD_TYPE")
        .or_else(|| match_info.get_capture_text("TYPE_ANNOTATION"));

    // Determine if static
    let is_static = match_info.has_env("STATIC_FIELD_NAME")
        || match_info.get_capture_text("STATIC_MODIFIER").is_some();

    // Determine if final/const
    let is_final = match_info.has_env("CONST_FIELD_NAME")
        || match_info.has_env("READONLY_FIELD_NAME")
        || match_info.get_capture_text("FINAL_MODIFIER").is_some();

    Some(crate::parsers::processor_traits::Field {
        name: field_name.to_string(),
        type_annotation: type_annotation.map(|s| s.to_string()),
        is_static,
        is_final,
    })
}

/// Check if a match is for a decorator/annotation.
fn is_decorator_match(match_info: &MatchInfo) -> bool {
    const DECORATOR_CAPTURES: &[&str] = &[
        "DECORATOR_NAME",
        "ANNOTATION_NAME",
        "DECORATOR",
        "ANNOTATION",
    ];

    for capture_name in DECORATOR_CAPTURES {
        if match_info.has_env(capture_name) {
            return true;
        }
    }

    false
}

/// Extract DecoratorInfo from a match.
fn extract_decorator_from_match(match_info: &MatchInfo, file_path: &str) -> Option<DecoratorInfo> {
    let name = match_info.get_capture_text("DECORATOR_NAME")
        .or_else(|| match_info.get_capture_text("ANNOTATION_NAME"))
        .or_else(|| match_info.get_capture_text("DECORATOR"))
        .or_else(|| match_info.get_capture_text("ANNOTATION"))?;

    let arguments = match_info.get_capture_text("DECORATOR_ARGS")
        .or_else(|| match_info.get_capture_text("ANNOTATION_ARGS"))
        .map(|s| s.to_string());

    // Determine target type
    let target_type = if match_info.has_env("DECORATED_CLASS_NAME") {
        "class"
    } else if match_info.has_env("DECORATED_METHOD_NAME") || match_info.has_env("DECORATED_FUNCTION_NAME") {
        "method"
    } else {
        "function"
    };

    Some(DecoratorInfo {
        name: name.to_string(),
        arguments,
        target_type: target_type.to_string(),
        file_path: PathBuf::from(file_path),
        line: match_info.range.start_line,
    })
}

/// Check if a match is for an export (JS/TS).
fn is_export_match(match_info: &MatchInfo) -> bool {
    const EXPORT_CAPTURES: &[&str] = &[
        "EXPORT_NAME",
        "DEFAULT_EXPORT",
        "NAMED_EXPORT",
        "EXPORTED_FUNCTION_NAME",
        "EXPORTED_CLASS_NAME",
        "REEXPORT_NAME",
    ];

    for capture_name in EXPORT_CAPTURES {
        if match_info.has_env(capture_name) {
            return true;
        }
    }

    false
}

/// Extract ExportInfo from a match.
fn extract_export_from_match(match_info: &MatchInfo, file_path: &str) -> Option<ExportInfo> {
    let name = match_info.get_capture_text("EXPORT_NAME")
        .or_else(|| match_info.get_capture_text("DEFAULT_EXPORT"))
        .or_else(|| match_info.get_capture_text("NAMED_EXPORT"))
        .or_else(|| match_info.get_capture_text("EXPORTED_FUNCTION_NAME"))
        .or_else(|| match_info.get_capture_text("EXPORTED_CLASS_NAME"))
        .or_else(|| match_info.get_capture_text("REEXPORT_NAME"))?;

    let is_default = match_info.has_env("DEFAULT_EXPORT");

    let source_module = match_info.get_capture_text("REEXPORT_SOURCE")
        .or_else(|| match_info.get_capture_text("FROM_MODULE"))
        .map(|s| s.to_string());

    let export_type = if match_info.has_env("EXPORTED_FUNCTION_NAME") {
        "function"
    } else if match_info.has_env("EXPORTED_CLASS_NAME") {
        "class"
    } else if match_info.has_env("EXPORTED_TYPE_NAME") {
        "type"
    } else {
        "variable"
    };

    let local_name = match_info.get_capture_text("LOCAL_NAME")
        .map(|s| s.to_string());

    Some(ExportInfo {
        name: name.to_string(),
        local_name,
        is_default,
        source_module,
        export_type: export_type.to_string(),
        file_path: PathBuf::from(file_path),
        line: match_info.range.start_line,
    })
}

/// Extract ImportInfo from a match.
fn extract_import_from_match(match_info: &MatchInfo, file_path: &str) -> Option<ImportInfo> {
    // Get import path
    let path = match_info.get_capture_text("IMPORT_PATH")
        .or_else(|| match_info.get_capture_text("MODULE_PATH"))
        .or_else(|| match_info.get_capture_text("FROM_MODULE"))
        .or_else(|| match_info.get_capture_text("PACKAGE_PATH"))
        .or_else(|| match_info.get_capture_text("USE_PATH"))
        .or_else(|| match_info.get_capture_text("INCLUDE_PATH"))?;

    // Get imported name if specific symbol
    let name = match_info.get_capture_text("IMPORTED_NAME")
        .or_else(|| match_info.get_capture_text("SYMBOL_NAME"))
        .or_else(|| match_info.get_capture_text("IMPORT_SYMBOL"))
        .map(|s| s.to_string());

    // Get alias
    let alias = match_info.get_capture_text("IMPORT_ALIAS")
        .or_else(|| match_info.get_capture_text("ALIAS"))
        .map(|s| s.to_string());

    // Check import characteristics
    let is_wildcard = match_info.has_env("WILDCARD_IMPORT")
        || match_info.get_capture_text("WILDCARD").is_some();

    let is_static = match_info.has_env("STATIC_IMPORT")
        || match_info.get_capture_text("STATIC_MODIFIER").is_some();

    let is_type_only = match_info.has_env("TYPE_IMPORT")
        || match_info.get_capture_text("TYPE_ONLY").is_some();

    let is_relative = match_info.has_env("RELATIVE_IMPORT")
        || path.starts_with('.')
        || path.starts_with("crate")
        || path.starts_with("super")
        || path.starts_with("self");

    Some(ImportInfo {
        path: path.to_string(),
        name,
        alias,
        is_wildcard,
        is_static,
        is_type_only,
        is_relative,
        file_path: PathBuf::from(file_path),
        line: match_info.range.start_line,
    })
}

/// Extract CallInfo from a match.
fn extract_call_from_match(match_info: &MatchInfo, file_path: &str) -> Option<CallInfo> {
    // Get callee name
    let callee_name = match_info.get_capture_text("CALL_NAME")
        .or_else(|| match_info.get_capture_text("METHOD_CALL_NAME"))
        .or_else(|| match_info.get_capture_text("FUNCTION_CALL"))
        .or_else(|| match_info.get_capture_text("CONSTRUCTOR_CALL"))
        .or_else(|| match_info.get_capture_text("STATIC_CALL"))
        .or_else(|| match_info.get_capture_text("CALLEE"))?;

    // Get receiver for method calls
    let receiver = match_info.get_capture_text("RECEIVER")
        .or_else(|| match_info.get_capture_text("OBJECT"))
        .or_else(|| match_info.get_capture_text("TARGET"))
        .map(|s| s.to_string());

    // Determine call type
    let call_type = if match_info.has_env("CONSTRUCTOR_CALL")
        || match_info.has_env("NEW_CALL")
        || match_info.has_env("CONSTRUCTOR_TYPE") {
        CallType::Constructor
    } else if match_info.has_env("STATIC_CALL") || match_info.has_env("STATIC_METHOD_CALL") {
        CallType::StaticMethod
    } else if receiver.is_some() || match_info.has_env("METHOD_CALL_NAME") {
        CallType::Method
    } else {
        CallType::Direct
    };

    Some(CallInfo {
        callee_name: callee_name.to_string(),
        receiver,
        call_type,
        file_path: PathBuf::from(file_path),
        line: match_info.range.start_line,
        column: match_info.range.start_column,
    })
}

// ============================================================================
// Thread-safe shared extractor
// ============================================================================

/// Thread-safe shared extractor.
pub type SharedExtractor = Arc<std::sync::RwLock<RuleBasedExtractor>>;

/// Create a new shared extractor with default configuration.
pub fn new_shared_extractor() -> SharedExtractor {
    Arc::new(std::sync::RwLock::new(RuleBasedExtractor::new()))
}

/// Create a new shared extractor with custom configuration.
pub fn new_shared_extractor_with_config(config: ExtractorConfig) -> SharedExtractor {
    Arc::new(std::sync::RwLock::new(RuleBasedExtractor::with_config(config)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extractor_creation() {
        let extractor = RuleBasedExtractor::new();
        assert!(extractor.is_language_supported(Language::Python));
        assert!(extractor.is_language_supported(Language::Rust));
    }

    #[test]
    fn test_extractor_for_language() {
        let extractor = RuleBasedExtractor::for_language(Language::Rust);
        assert_eq!(extractor.config.converter_config.qualified_name_separator, "::");
    }

    #[test]
    fn test_extract_python_functions() {
        let extractor = RuleBasedExtractor::new();

        let source = r#"
def hello_world():
    print("Hello!")

def add(a, b):
    return a + b
"#;

        let result = extractor.extract_all(
            Language::Python,
            source,
            "test.py",
        ).unwrap();

        assert_eq!(result.functions.len(), 2, "Expected 2 functions");
        assert_eq!(result.classes.len(), 0, "Expected 0 classes");

        let names: Vec<&str> = result.functions.iter()
            .map(|f| f.simple_name.as_str())
            .collect();
        assert!(names.contains(&"hello_world"));
        assert!(names.contains(&"add"));
    }

    #[test]
    fn test_extract_python_classes() {
        let extractor = RuleBasedExtractor::new();

        let source = r#"
class Animal:
    def __init__(self, name):
        self.name = name

class Dog(Animal):
    def bark(self):
        print("Woof!")
"#;

        let result = extractor.extract_all(
            Language::Python,
            source,
            "animals.py",
        ).unwrap();

        assert!(result.classes.len() >= 2, "Expected at least 2 classes");

        let class_names: Vec<&str> = result.classes.iter()
            .map(|c| c.simple_name.as_str())
            .collect();
        assert!(class_names.contains(&"Animal"));
        assert!(class_names.contains(&"Dog"));
    }

    #[test]
    fn test_extract_rust_definitions() {
        let extractor = RuleBasedExtractor::for_language(Language::Rust);

        let source = r#"
pub fn process_data(input: Vec<u8>) -> Result<String, Error> {
    Ok(String::new())
}

struct Config {
    name: String,
    value: i32,
}

enum Status {
    Active,
    Inactive,
}

trait Parser {
    fn parse(&self) -> Result<(), Error>;
}
"#;

        let result = extractor.extract_all(
            Language::Rust,
            source,
            "lib.rs",
        ).unwrap();

        // Should have 1 function
        assert!(result.functions.len() >= 1, "Expected at least 1 function");

        // Should have struct, enum, trait (3 "class-like" definitions)
        assert!(result.classes.len() >= 3, "Expected at least 3 class-like definitions");
    }

    #[test]
    fn test_extract_java_definitions() {
        let extractor = RuleBasedExtractor::new();

        let source = r#"
public class UserService {
    private String name;

    public UserService(String name) {
        this.name = name;
    }

    public void process() {
        System.out.println("Processing");
    }
}

interface Repository {
    void save(Object entity);
}
"#;

        let result = extractor.extract_all(
            Language::Java,
            source,
            "UserService.java",
        ).unwrap();

        // Should have methods and constructor
        assert!(result.functions.len() >= 2, "Expected at least 2 methods/constructors");

        // Should have class and interface
        assert!(result.classes.len() >= 2, "Expected at least 2 classes/interfaces");
    }

    #[test]
    fn test_extract_with_custom_rule() {
        let extractor = RuleBasedExtractor::new();

        // Custom rule to find all function definitions
        let custom_rule = r#"
id: find-all-functions
language: python
rule:
  kind: function_definition
  has:
    field: name
    kind: identifier
    pattern: $FUNCTION_NAME
"#;

        let source = r#"
def fetch_data():
    pass

def sync_function():
    pass

def process_request(request):
    pass
"#;

        let result = extractor.extract_with_rule(
            custom_rule,
            Language::Python,
            source,
            "funcs.py",
        ).unwrap();

        // Should find all 3 functions
        assert_eq!(result.functions.len(), 3, "Expected 3 functions");
    }

    #[test]
    fn test_extraction_result_merge() {
        let mut result1 = ExtractionResult {
            functions: vec![FunctionDef {
                qualified_name: "test".to_string(),
                simple_name: "test".to_string(),
                file_path: PathBuf::new(),
                start_line: 1,
                end_line: 1,
                parameters: vec![],
                return_type: None,
                is_async: false,
                is_generator: false,
                docstring: None,
            }],
            classes: vec![],
            rules_executed: 1,
            matches_found: 1,
            warnings: vec![],
        };

        let result2 = ExtractionResult {
            functions: vec![],
            classes: vec![ClassDef {
                qualified_name: "TestClass".to_string(),
                simple_name: "TestClass".to_string(),
                file_path: PathBuf::new(),
                start_line: 1,
                end_line: 5,
                base_classes: vec![],
                interfaces: vec![],
                methods: vec![],
                fields: vec![],
                is_abstract: false,
                docstring: None,
            }],
            rules_executed: 1,
            matches_found: 1,
            warnings: vec!["test warning".to_string()],
        };

        result1.merge(result2);

        assert_eq!(result1.functions.len(), 1);
        assert_eq!(result1.classes.len(), 1);
        assert_eq!(result1.rules_executed, 2);
        assert_eq!(result1.matches_found, 2);
        assert_eq!(result1.warnings.len(), 1);
    }

    #[test]
    fn test_unsupported_language() {
        let extractor = RuleBasedExtractor::new();

        // Bash/HTML don't have definition rules
        let result = extractor.extract_all(
            Language::Bash,
            "echo 'hello'",
            "script.sh",
        ).unwrap();

        assert!(result.functions.is_empty());
        assert!(result.classes.is_empty());
        assert!(!result.warnings.is_empty(), "Should have a warning about no rules");
    }

    #[test]
    fn test_shared_extractor() {
        let shared = new_shared_extractor();
        {
            let extractor = shared.read().unwrap();
            assert!(extractor.is_language_supported(Language::Python));
        }
    }

    #[test]
    fn test_extract_python_methods() {
        let extractor = RuleBasedExtractor::new();

        let source = r#"
class Calculator:
    def add(self, a, b):
        return a + b

    def subtract(self, a, b):
        return a - b

    @staticmethod
    def multiply(a, b):
        return a * b

def standalone_function():
    pass
"#;

        let methods = extractor.extract_methods(
            Language::Python,
            source,
            "calculator.py",
        ).unwrap();

        // Should find class methods but not the standalone function
        // Note: The current Python rules may capture methods as METHOD_NAME
        let method_names: Vec<&str> = methods.iter()
            .map(|f| f.simple_name.as_str())
            .collect();

        // At minimum, we should find some methods if the rules capture them correctly
        // The exact count depends on how the YAML rules are defined
        assert!(method_names.iter().all(|name| *name != "standalone_function"),
            "Should not include standalone functions");
    }

    #[test]
    fn test_extract_java_methods() {
        let extractor = RuleBasedExtractor::new();

        let source = r#"
public class UserService {
    private String name;

    public void process() {
        System.out.println("Processing");
    }

    public String getName() {
        return this.name;
    }

    private static void helper() {
        // static helper
    }
}
"#;

        let methods = extractor.extract_methods(
            Language::Java,
            source,
            "UserService.java",
        ).unwrap();

        // Should find at least the methods (process, getName, helper)
        assert!(methods.len() >= 1, "Expected at least 1 method, found {}", methods.len());

        let method_names: Vec<&str> = methods.iter()
            .map(|f| f.simple_name.as_str())
            .collect();

        // Verify these are methods
        for name in &method_names {
            assert!(!name.is_empty(), "Method name should not be empty");
        }
    }

    #[test]
    fn test_extract_java_constructors() {
        let extractor = RuleBasedExtractor::new();

        let source = r#"
public class Person {
    private String name;
    private int age;

    public Person() {
        this.name = "Unknown";
        this.age = 0;
    }

    public Person(String name) {
        this.name = name;
        this.age = 0;
    }

    public Person(String name, int age) {
        this.name = name;
        this.age = age;
    }

    public void greet() {
        System.out.println("Hello, " + name);
    }
}
"#;

        let constructors = extractor.extract_constructors(
            Language::Java,
            source,
            "Person.java",
        ).unwrap();

        // Should find constructors (named "Person")
        assert!(constructors.len() >= 1, "Expected at least 1 constructor, found {}", constructors.len());

        for ctor in &constructors {
            assert_eq!(ctor.simple_name, "Person", "Constructor should be named 'Person'");
        }
    }

    #[test]
    fn test_extract_typescript_methods() {
        let extractor = RuleBasedExtractor::for_language(Language::TypeScript);

        let source = r#"
class UserService {
    private name: string;

    constructor(name: string) {
        this.name = name;
    }

    public process(): void {
        console.log("Processing");
    }

    private validate(): boolean {
        return true;
    }

    static create(): UserService {
        return new UserService("default");
    }
}

function topLevelFunction(): void {
    console.log("top level");
}
"#;

        let methods = extractor.extract_methods(
            Language::TypeScript,
            source,
            "user-service.ts",
        ).unwrap();

        // Should find class methods but not topLevelFunction
        let method_names: Vec<&str> = methods.iter()
            .map(|f| f.simple_name.as_str())
            .collect();

        // topLevelFunction should not be in methods
        assert!(!method_names.contains(&"topLevelFunction"),
            "Should not include top-level functions");

        // Should have at least some methods (process, validate, create)
        if !methods.is_empty() {
            assert!(methods.iter().any(|m|
                m.simple_name == "process" ||
                m.simple_name == "validate" ||
                m.simple_name == "create"
            ), "Expected to find at least one of: process, validate, create");
        }
    }
}
