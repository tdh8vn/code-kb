//! Unified Parse Result Types
//!
//! This module defines the unified data structures for representing parsed code
//! across all supported languages. These types serve as the common interface
//! between gitlab-code-parser output and code-kb's graph schema.
//!
//! ## Design Philosophy
//!
//! - Language-agnostic: All language-specific types are normalized to common types
//! - Graph-ready: Structures map directly to graph node properties
//! - Complete: Captures all information needed for indexing, enrichment, and search
//!
//! ## Type Mappings
//!
//! | gitlab-parser Type | UnifiedDefinition.definition_type |
//! |--------------------|-----------------------------------|
//! | Class              | "Class"                           |
//! | DecoratedClass     | "Class"                           |
//! | Method             | "Method"                          |
//! | AsyncMethod        | "Method" (async_flag=true)        |
//! | Function           | "Function"                        |
//! | Interface          | "Interface"                       |
//! | ...                | ...                               |

use serde::{Deserialize, Serialize};

/// Unified result from parsing a single file
///
/// This structure represents the complete parse result for a single source file,
/// containing all definitions, imports, and references found in the file.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UnifiedParseResult {
    /// Absolute file path
    pub file_path: String,

    /// Language of the file (e.g., "python", "java", "typescript")
    pub language: String,

    /// All definitions (classes, functions, methods, etc.) found in the file
    pub definitions: Vec<UnifiedDefinition>,

    /// All imports found in the file
    pub imports: Vec<UnifiedImport>,

    /// All references (function calls, attribute accesses, etc.) that need resolution
    pub references: Vec<UnifiedReference>,
}

impl UnifiedParseResult {
    /// Create a new empty parse result
    pub fn new(file_path: String, language: String) -> Self {
        Self {
            file_path,
            language,
            definitions: Vec::new(),
            imports: Vec::new(),
            references: Vec::new(),
        }
    }

    /// Create an empty result for a file that couldn't be parsed
    pub fn empty(file_path: String, language: String) -> Self {
        Self::new(file_path, language)
    }

    /// Check if the result is empty (no definitions, imports, or references)
    pub fn is_empty(&self) -> bool {
        self.definitions.is_empty() && self.imports.is_empty() && self.references.is_empty()
    }

    /// Get count of definitions by type
    pub fn definition_count_by_type(&self) -> std::collections::HashMap<String, usize> {
        let mut counts = std::collections::HashMap::new();
        for def in &self.definitions {
            *counts.entry(def.definition_type.clone()).or_insert(0) += 1;
        }
        counts
    }

    /// Get all callable definitions (functions, methods, constructors)
    pub fn callable_definitions(&self) -> Vec<&UnifiedDefinition> {
        self.definitions
            .iter()
            .filter(|d| d.is_callable())
            .collect()
    }
}

/// A unified definition extracted from source code
///
/// This represents any named code entity: class, function, method, interface, etc.
/// All language-specific definition types are normalized to this common structure.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UnifiedDefinition {
    /// Fully qualified name (e.g., "module.ClassName.method_name")
    pub fqn: String,

    /// Simple name (e.g., "method_name")
    pub name: String,

    /// Definition type: "Class", "Method", "Function", "Interface", etc.
    /// See [`crate::parser_adapter::type_mapping::DefinitionType`] for all values.
    pub definition_type: String,

    /// Start line number (1-based)
    pub start_line: u32,

    /// End line number (1-based)
    pub end_line: u32,

    /// Start byte offset in file
    pub start_byte: u32,

    /// End byte offset in file
    pub end_byte: u32,

    /// Parent definition's FQN (e.g., class FQN for a method)
    pub parent_fqn: Option<String>,

    /// Modifiers like "public", "private", "static", "async", etc.
    pub modifiers: Vec<String>,

    /// Docstring or documentation comment
    pub docstring: Option<String>,

    /// Return type annotation (if available)
    pub return_type: Option<String>,

    /// Function/method parameters
    pub parameters: Vec<ParameterInfo>,

    /// Super types (parent classes, implemented interfaces)
    pub super_types: Vec<String>,

    /// Decorator/annotation names (e.g., "@staticmethod", "@Override")
    pub decorators: Vec<String>,

    /// Whether this definition is async
    pub is_async: bool,

    /// Whether this definition is static
    pub is_static: bool,

    /// Whether this definition is abstract
    pub is_abstract: bool,
}

impl UnifiedDefinition {
    /// Create a new definition with minimal required fields
    pub fn new(
        fqn: String,
        name: String,
        definition_type: String,
        start_line: u32,
        end_line: u32,
    ) -> Self {
        Self {
            fqn,
            name,
            definition_type,
            start_line,
            end_line,
            start_byte: 0,
            end_byte: 0,
            parent_fqn: None,
            modifiers: Vec::new(),
            docstring: None,
            return_type: None,
            parameters: Vec::new(),
            super_types: Vec::new(),
            decorators: Vec::new(),
            is_async: false,
            is_static: false,
            is_abstract: false,
        }
    }

    /// Check if this definition is callable (function, method, constructor, lambda)
    pub fn is_callable(&self) -> bool {
        matches!(
            self.definition_type.as_str(),
            "Function"
                | "Method"
                | "Constructor"
                | "Lambda"
                | "AsyncFunction"
                | "AsyncMethod"
        )
    }

    /// Check if this is a class-like definition
    pub fn is_class_like(&self) -> bool {
        matches!(
            self.definition_type.as_str(),
            "Class" | "Interface" | "Enum" | "Struct" | "Trait" | "Record"
        )
    }

    /// Check if this is a module-level definition
    pub fn is_module_level(&self) -> bool {
        self.parent_fqn.is_none()
    }

    /// Get the simple type (without async/decorated prefix)
    pub fn base_type(&self) -> &str {
        &self.definition_type
    }

    /// Build a signature string for display
    pub fn signature(&self) -> String {
        if self.is_callable() {
            let params = self
                .parameters
                .iter()
                .map(|p| {
                    if let Some(ref t) = p.type_annotation {
                        format!("{}: {}", p.name, t)
                    } else {
                        p.name.clone()
                    }
                })
                .collect::<Vec<_>>()
                .join(", ");

            let ret = self
                .return_type
                .as_ref()
                .map(|t| format!(" -> {}", t))
                .unwrap_or_default();

            format!("{}({}){}", self.name, params, ret)
        } else {
            self.name.clone()
        }
    }
}

/// Information about a function/method parameter
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParameterInfo {
    /// Parameter name
    pub name: String,

    /// Type annotation (if available)
    pub type_annotation: Option<String>,

    /// Default value expression (if available)
    pub default_value: Option<String>,

    /// Whether this is a variadic parameter (*args, **kwargs)
    pub is_variadic: bool,

    /// Whether this is a keyword-only parameter
    pub is_keyword_only: bool,
}

impl ParameterInfo {
    /// Create a new simple parameter
    pub fn new(name: String) -> Self {
        Self {
            name,
            type_annotation: None,
            default_value: None,
            is_variadic: false,
            is_keyword_only: false,
        }
    }

    /// Create a parameter with type annotation
    pub fn with_type(name: String, type_annotation: String) -> Self {
        Self {
            name,
            type_annotation: Some(type_annotation),
            default_value: None,
            is_variadic: false,
            is_keyword_only: false,
        }
    }
}

/// A unified import extracted from source code
///
/// Represents any import statement normalized to a common structure.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UnifiedImport {
    /// Import type string (e.g., "import", "from_import", "wildcard_import")
    pub import_type: String,

    /// The import path/module name (e.g., "os.path", "react")
    pub import_path: String,

    /// The imported symbol name (e.g., "join" from "from os.path import join")
    pub name: Option<String>,

    /// Alias if the import is aliased (e.g., "np" from "import numpy as np")
    pub alias: Option<String>,

    /// Start line number
    pub start_line: u32,

    /// End line number
    pub end_line: u32,

    /// Start byte offset
    pub start_byte: u32,

    /// End byte offset
    pub end_byte: u32,

    /// Whether this is a relative import (starts with .)
    pub is_relative: bool,

    /// Whether this is a wildcard import (* import)
    pub is_wildcard: bool,
}

impl UnifiedImport {
    /// Create a new import
    pub fn new(import_type: String, import_path: String, start_line: u32, end_line: u32) -> Self {
        Self {
            import_type,
            import_path,
            name: None,
            alias: None,
            start_line,
            end_line,
            start_byte: 0,
            end_byte: 0,
            is_relative: false,
            is_wildcard: false,
        }
    }

    /// Get the effective name used in code (alias if present, otherwise name)
    pub fn effective_name(&self) -> Option<&str> {
        self.alias.as_deref().or(self.name.as_deref())
    }

    /// Check if this import likely refers to an external package
    pub fn is_likely_external(&self) -> bool {
        // Relative imports are internal
        if self.is_relative {
            return false;
        }
        // Standard library or third-party packages typically don't start with '.'
        // and don't contain current project's namespace
        true
    }
}

/// A reference that needs to be resolved during indexing
///
/// Represents a call, attribute access, or type reference that points to
/// another definition (either local or imported).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UnifiedReference {
    /// FQN of the caller/referrer (enclosing scope)
    pub from_fqn: String,

    /// Name being referenced (may be simple or qualified)
    pub target_name: String,

    /// For method chains: ["obj", "method1", "method2"]
    pub target_chain: Vec<String>,

    /// Type of reference
    pub reference_type: ReferenceType,

    /// Line number of the reference
    pub line: u32,

    /// Column number of the reference
    pub column: u32,

    /// Scope FQN (enclosing function/method)
    pub scope_fqn: Option<String>,
}

impl UnifiedReference {
    /// Create a new reference
    pub fn new(
        from_fqn: String,
        target_name: String,
        reference_type: ReferenceType,
        line: u32,
        column: u32,
    ) -> Self {
        Self {
            from_fqn,
            target_name,
            target_chain: Vec::new(),
            reference_type,
            line,
            column,
            scope_fqn: None,
        }
    }

    /// Check if this is a simple (non-chained) reference
    pub fn is_simple(&self) -> bool {
        self.target_chain.is_empty() || self.target_chain.len() == 1
    }

    /// Get the base (first) element of a chain
    pub fn chain_base(&self) -> Option<&str> {
        self.target_chain.first().map(|s| s.as_str())
    }

    /// Get the last element of a chain
    pub fn chain_tail(&self) -> Option<&str> {
        self.target_chain.last().map(|s| s.as_str())
    }
}

/// Type of reference/call being made
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReferenceType {
    /// Function or method call: `foo()`, `obj.method()`
    Call,

    /// Attribute/property access: `obj.attr`
    Attribute,

    /// Import reference
    Import,

    /// Type annotation: `x: SomeType`
    Type,

    /// Class inheritance: `class Foo(Bar)`
    Inheritance,

    /// Constructor call: `new Foo()`, `Foo()`
    Constructor,
}

impl ReferenceType {
    /// Convert to string representation
    pub fn as_str(&self) -> &'static str {
        match self {
            ReferenceType::Call => "call",
            ReferenceType::Attribute => "attribute",
            ReferenceType::Import => "import",
            ReferenceType::Type => "type",
            ReferenceType::Inheritance => "inheritance",
            ReferenceType::Constructor => "constructor",
        }
    }
}

impl std::fmt::Display for ReferenceType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_unified_definition_callable() {
        let func = UnifiedDefinition::new(
            "module.my_func".to_string(),
            "my_func".to_string(),
            "Function".to_string(),
            1,
            10,
        );
        assert!(func.is_callable());
        assert!(!func.is_class_like());

        let class = UnifiedDefinition::new(
            "module.MyClass".to_string(),
            "MyClass".to_string(),
            "Class".to_string(),
            1,
            50,
        );
        assert!(!class.is_callable());
        assert!(class.is_class_like());
    }

    #[test]
    fn test_unified_definition_signature() {
        let mut func = UnifiedDefinition::new(
            "module.my_func".to_string(),
            "my_func".to_string(),
            "Function".to_string(),
            1,
            10,
        );
        func.parameters = vec![
            ParameterInfo::with_type("x".to_string(), "int".to_string()),
            ParameterInfo::new("y".to_string()),
        ];
        func.return_type = Some("str".to_string());

        assert_eq!(func.signature(), "my_func(x: int, y) -> str");
    }

    #[test]
    fn test_unified_import_effective_name() {
        let mut import = UnifiedImport::new(
            "import".to_string(),
            "numpy".to_string(),
            1,
            1,
        );
        import.name = Some("numpy".to_string());
        assert_eq!(import.effective_name(), Some("numpy"));

        import.alias = Some("np".to_string());
        assert_eq!(import.effective_name(), Some("np"));
    }

    #[test]
    fn test_parse_result_counts() {
        let mut result = UnifiedParseResult::new("test.py".to_string(), "python".to_string());
        result.definitions.push(UnifiedDefinition::new(
            "test.MyClass".to_string(),
            "MyClass".to_string(),
            "Class".to_string(),
            1,
            20,
        ));
        result.definitions.push(UnifiedDefinition::new(
            "test.my_func".to_string(),
            "my_func".to_string(),
            "Function".to_string(),
            25,
            30,
        ));
        result.definitions.push(UnifiedDefinition::new(
            "test.another_func".to_string(),
            "another_func".to_string(),
            "Function".to_string(),
            35,
            40,
        ));

        let counts = result.definition_count_by_type();
        assert_eq!(counts.get("Class"), Some(&1));
        assert_eq!(counts.get("Function"), Some(&2));
    }

    #[test]
    fn test_reference_chain() {
        let mut ref1 = UnifiedReference::new(
            "module.caller".to_string(),
            "obj.method1.method2".to_string(),
            ReferenceType::Call,
            10,
            5,
        );
        ref1.target_chain = vec![
            "obj".to_string(),
            "method1".to_string(),
            "method2".to_string(),
        ];

        assert!(!ref1.is_simple());
        assert_eq!(ref1.chain_base(), Some("obj"));
        assert_eq!(ref1.chain_tail(), Some("method2"));
    }

    #[test]
    fn test_reference_type_display() {
        assert_eq!(ReferenceType::Call.as_str(), "call");
        assert_eq!(ReferenceType::Inheritance.as_str(), "inheritance");
        assert_eq!(format!("{}", ReferenceType::Type), "type");
    }
}
