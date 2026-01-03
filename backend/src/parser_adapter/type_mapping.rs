//! Type Mapping Module
//!
//! This module provides type mappings from gitlab-code-parser's language-specific
//! definition types to our unified DefinitionType enum.
//!
//! ## Coverage Analysis
//!
//! | Category           | Coverage |
//! |--------------------|----------|
//! | 1:1 Mapping        | 65-75%   |
//! | Semantic Mapping   | 15-20%   |
//! | Skipped (Lambdas)  | 10-15%   |
//!
//! ## Mapping Strategy
//!
//! 1. **1:1 Mapping**: Direct equivalents (Class -> Class, Method -> Method)
//! 2. **Semantic Mapping**: Types that map to similar concepts
//!    - DecoratedClass -> Class
//!    - AsyncMethod -> Method (with async flag)
//!    - Record -> Class
//! 3. **Skip**: Types not needed for indexing (Lambda, LocalVariable, etc.)

use serde::{Deserialize, Serialize};

/// Unified definition type for all languages
///
/// This enum represents all the definition types we track in the code graph.
/// Language-specific types from gitlab-code-parser are mapped to these values.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub enum DefinitionType {
    // === CLASS-LIKE TYPES ===
    /// Class definition
    Class,
    /// Interface (Java, TypeScript, C#, etc.)
    Interface,
    /// Struct (Rust, C#, Go)
    Struct,
    /// Trait (Rust)
    Trait,
    /// Enum type
    Enum,
    /// Enum constant/variant
    EnumConstant,
    /// Type alias (TypeScript type, Rust type alias)
    Type,
    /// Annotation type (Java)
    Annotation,

    // === CALLABLE TYPES ===
    /// Top-level function
    Function,
    /// Async function
    AsyncFunction,
    /// Method inside a class/struct
    Method,
    /// Async method
    AsyncMethod,
    /// Constructor
    Constructor,
    /// Lambda/anonymous function (optionally tracked)
    Lambda,

    // === STRUCTURAL TYPES ===
    /// Module (Python, Rust, Ruby)
    Module,
    /// Namespace (TypeScript, C#)
    Namespace,
    /// Package (Java, Kotlin)
    Package,
    /// Impl block (Rust)
    Impl,

    // === DATA TYPES ===
    /// Property/Field
    Field,
    /// Property accessor
    Property,
    /// Constant
    Const,
    /// Static variable
    Static,
}

impl DefinitionType {
    /// Convert to string representation for storage
    pub fn as_str(&self) -> &'static str {
        match self {
            DefinitionType::Class => "Class",
            DefinitionType::Interface => "Interface",
            DefinitionType::Struct => "Struct",
            DefinitionType::Trait => "Trait",
            DefinitionType::Enum => "Enum",
            DefinitionType::EnumConstant => "EnumConstant",
            DefinitionType::Type => "Type",
            DefinitionType::Annotation => "Annotation",
            DefinitionType::Function => "Function",
            DefinitionType::AsyncFunction => "AsyncFunction",
            DefinitionType::Method => "Method",
            DefinitionType::AsyncMethod => "AsyncMethod",
            DefinitionType::Constructor => "Constructor",
            DefinitionType::Lambda => "Lambda",
            DefinitionType::Module => "Module",
            DefinitionType::Namespace => "Namespace",
            DefinitionType::Package => "Package",
            DefinitionType::Impl => "Impl",
            DefinitionType::Field => "Field",
            DefinitionType::Property => "Property",
            DefinitionType::Const => "Const",
            DefinitionType::Static => "Static",
        }
    }

    /// Parse from string
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "Class" => Some(DefinitionType::Class),
            "Interface" => Some(DefinitionType::Interface),
            "Struct" => Some(DefinitionType::Struct),
            "Trait" => Some(DefinitionType::Trait),
            "Enum" => Some(DefinitionType::Enum),
            "EnumConstant" => Some(DefinitionType::EnumConstant),
            "Type" => Some(DefinitionType::Type),
            "Annotation" => Some(DefinitionType::Annotation),
            "Function" => Some(DefinitionType::Function),
            "AsyncFunction" => Some(DefinitionType::AsyncFunction),
            "Method" => Some(DefinitionType::Method),
            "AsyncMethod" => Some(DefinitionType::AsyncMethod),
            "Constructor" => Some(DefinitionType::Constructor),
            "Lambda" => Some(DefinitionType::Lambda),
            "Module" => Some(DefinitionType::Module),
            "Namespace" => Some(DefinitionType::Namespace),
            "Package" => Some(DefinitionType::Package),
            "Impl" => Some(DefinitionType::Impl),
            "Field" => Some(DefinitionType::Field),
            "Property" => Some(DefinitionType::Property),
            "Const" => Some(DefinitionType::Const),
            "Static" => Some(DefinitionType::Static),
            _ => None,
        }
    }

    /// Check if this is a callable type
    pub fn is_callable(&self) -> bool {
        matches!(
            self,
            DefinitionType::Function
                | DefinitionType::AsyncFunction
                | DefinitionType::Method
                | DefinitionType::AsyncMethod
                | DefinitionType::Constructor
                | DefinitionType::Lambda
        )
    }

    /// Check if this is a class-like type
    pub fn is_class_like(&self) -> bool {
        matches!(
            self,
            DefinitionType::Class
                | DefinitionType::Interface
                | DefinitionType::Struct
                | DefinitionType::Trait
                | DefinitionType::Enum
        )
    }

    /// Check if this is a container type (can contain other definitions)
    pub fn is_container(&self) -> bool {
        matches!(
            self,
            DefinitionType::Class
                | DefinitionType::Interface
                | DefinitionType::Struct
                | DefinitionType::Trait
                | DefinitionType::Enum
                | DefinitionType::Module
                | DefinitionType::Namespace
                | DefinitionType::Package
                | DefinitionType::Impl
        )
    }
}

impl std::fmt::Display for DefinitionType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

/// Result of mapping a gitlab-parser type
#[derive(Debug, Clone)]
pub struct MappedType {
    /// The unified definition type
    pub definition_type: DefinitionType,
    /// Whether this definition is async
    pub is_async: bool,
    /// Whether to skip/ignore this definition
    pub skip: bool,
}

impl MappedType {
    /// Create a new mapped type
    pub fn new(definition_type: DefinitionType) -> Self {
        Self {
            definition_type,
            is_async: false,
            skip: false,
        }
    }

    /// Create an async mapped type
    pub fn async_type(definition_type: DefinitionType) -> Self {
        Self {
            definition_type,
            is_async: true,
            skip: false,
        }
    }

    /// Create a skipped type
    pub fn skipped() -> Self {
        Self {
            definition_type: DefinitionType::Lambda, // placeholder
            is_async: false,
            skip: true,
        }
    }
}

// =============================================================================
// Python Type Mapping
// =============================================================================

/// Map Python definition type string to unified type
///
/// Python types from gitlab-parser:
/// - Class, DecoratedClass
/// - Function, AsyncFunction, DecoratedFunction, DecoratedAsyncFunction
/// - Method, AsyncMethod, DecoratedMethod, DecoratedAsyncMethod
/// - Lambda
pub fn map_python_definition_type(py_type: &str) -> MappedType {
    match py_type {
        "Class" | "DecoratedClass" => MappedType::new(DefinitionType::Class),
        "Function" | "DecoratedFunction" => MappedType::new(DefinitionType::Function),
        "AsyncFunction" | "DecoratedAsyncFunction" => {
            MappedType::async_type(DefinitionType::AsyncFunction)
        }
        "Method" | "DecoratedMethod" => MappedType::new(DefinitionType::Method),
        "AsyncMethod" | "DecoratedAsyncMethod" => {
            MappedType::async_type(DefinitionType::AsyncMethod)
        }
        "Lambda" => MappedType::new(DefinitionType::Lambda),
        _ => MappedType::skipped(),
    }
}

// =============================================================================
// Java Type Mapping
// =============================================================================

/// Map Java definition type string to unified type
///
/// Java types from gitlab-parser:
/// - Class, Interface, Enum, EnumConstant, Record
/// - Method, Constructor, Lambda
/// - Annotation, AnnotationDeclaration
/// - Field, Parameter, LocalVariable
/// - Package
pub fn map_java_definition_type(java_type: &str) -> MappedType {
    match java_type {
        "Class" => MappedType::new(DefinitionType::Class),
        "Interface" => MappedType::new(DefinitionType::Interface),
        "Enum" => MappedType::new(DefinitionType::Enum),
        "EnumConstant" => MappedType::new(DefinitionType::EnumConstant),
        "Record" => MappedType::new(DefinitionType::Class), // Record maps to Class
        "Method" => MappedType::new(DefinitionType::Method),
        "Constructor" => MappedType::new(DefinitionType::Constructor),
        "Lambda" => MappedType::new(DefinitionType::Lambda),
        "Annotation" | "AnnotationDeclaration" => MappedType::new(DefinitionType::Annotation),
        "Field" => MappedType::new(DefinitionType::Field),
        "Package" => MappedType::new(DefinitionType::Package),
        // Skip LocalVariable, Parameter
        "Parameter" | "LocalVariable" => MappedType::skipped(),
        _ => MappedType::skipped(),
    }
}

// =============================================================================
// Kotlin Type Mapping
// =============================================================================

/// Map Kotlin definition type string to unified type
///
/// Kotlin types from gitlab-parser:
/// - Class, DataClass, EnumClass, ObjectDeclaration, CompanionObject
/// - Interface
/// - Function, Property, Constructor, Lambda
/// - EnumEntry
/// - Package
pub fn map_kotlin_definition_type(kotlin_type: &str) -> MappedType {
    match kotlin_type {
        "Class" | "DataClass" | "EnumClass" | "ObjectDeclaration" | "CompanionObject" => {
            MappedType::new(DefinitionType::Class)
        }
        "Interface" => MappedType::new(DefinitionType::Interface),
        "Function" => MappedType::new(DefinitionType::Function),
        "Property" => MappedType::new(DefinitionType::Property),
        "Constructor" => MappedType::new(DefinitionType::Constructor),
        "Lambda" => MappedType::new(DefinitionType::Lambda),
        "EnumEntry" => MappedType::new(DefinitionType::EnumConstant),
        "Package" => MappedType::new(DefinitionType::Package),
        _ => MappedType::skipped(),
    }
}

// =============================================================================
// TypeScript/JavaScript Type Mapping
// =============================================================================

/// Map TypeScript definition type string to unified type
///
/// TypeScript types from gitlab-parser:
/// - Class, NamedClassExpression
/// - Interface
/// - Function, NamedFunctionExpression, NamedArrowFunction, NamedGeneratorFunctionExpression, NamedGeneratorFunctionDeclaration
/// - Method
/// - Enum, Type
/// - Namespace
/// - NamedCallExpression
pub fn map_typescript_definition_type(ts_type: &str) -> MappedType {
    match ts_type {
        "Class" | "NamedClassExpression" => MappedType::new(DefinitionType::Class),
        "Interface" => MappedType::new(DefinitionType::Interface),
        "Function"
        | "NamedFunctionExpression"
        | "NamedArrowFunction"
        | "NamedGeneratorFunctionExpression"
        | "NamedGeneratorFunctionDeclaration"
        | "NamedCallExpression" => MappedType::new(DefinitionType::Function),
        "Method" => MappedType::new(DefinitionType::Method),
        "Enum" => MappedType::new(DefinitionType::Enum),
        "Type" => MappedType::new(DefinitionType::Type),
        "Namespace" => MappedType::new(DefinitionType::Namespace),
        _ => MappedType::skipped(),
    }
}

// =============================================================================
// Ruby Type Mapping
// =============================================================================

/// Map Ruby definition type string to unified type
///
/// Ruby types from gitlab-parser:
/// - Module
/// - Class, SingletonClass
/// - Method, InstanceMethod, ClassMethod, SingletonMethod
/// - Lambda, Proc, Block
pub fn map_ruby_definition_type(ruby_type: &str) -> MappedType {
    match ruby_type {
        "Module" => MappedType::new(DefinitionType::Module),
        "Class" | "SingletonClass" => MappedType::new(DefinitionType::Class),
        "Method" | "InstanceMethod" | "ClassMethod" | "SingletonMethod" => {
            MappedType::new(DefinitionType::Method)
        }
        "Lambda" | "Proc" | "Block" => MappedType::new(DefinitionType::Lambda),
        _ => MappedType::skipped(),
    }
}

// =============================================================================
// C# Type Mapping
// =============================================================================

/// Map C# definition type string to unified type
///
/// C# types from gitlab-parser:
/// - Class, Record
/// - Interface, Struct
/// - Enum
/// - Method, Constructor
/// - Property, Field
/// - Namespace
/// - Lambda
pub fn map_csharp_definition_type(csharp_type: &str) -> MappedType {
    match csharp_type {
        "Class" | "Record" => MappedType::new(DefinitionType::Class),
        "Interface" => MappedType::new(DefinitionType::Interface),
        "Struct" => MappedType::new(DefinitionType::Struct),
        "Enum" => MappedType::new(DefinitionType::Enum),
        "Method" => MappedType::new(DefinitionType::Method),
        "Constructor" => MappedType::new(DefinitionType::Constructor),
        "Property" => MappedType::new(DefinitionType::Property),
        "Field" => MappedType::new(DefinitionType::Field),
        "Namespace" => MappedType::new(DefinitionType::Namespace),
        "Lambda" => MappedType::new(DefinitionType::Lambda),
        _ => MappedType::skipped(),
    }
}

// =============================================================================
// Rust Type Mapping
// =============================================================================

/// Map Rust definition type string to unified type
///
/// Rust types from gitlab-parser:
/// - Module
/// - Struct, Enum, Trait
/// - Function, Method
/// - Impl
/// - Type
/// - Const, Static
pub fn map_rust_definition_type(rust_type: &str) -> MappedType {
    match rust_type {
        "Module" => MappedType::new(DefinitionType::Module),
        "Struct" => MappedType::new(DefinitionType::Struct),
        "Enum" => MappedType::new(DefinitionType::Enum),
        "Trait" => MappedType::new(DefinitionType::Trait),
        "Function" => MappedType::new(DefinitionType::Function),
        "Method" => MappedType::new(DefinitionType::Method),
        "Impl" => MappedType::new(DefinitionType::Impl),
        "Type" => MappedType::new(DefinitionType::Type),
        "Const" => MappedType::new(DefinitionType::Const),
        "Static" => MappedType::new(DefinitionType::Static),
        _ => MappedType::skipped(),
    }
}

// =============================================================================
// Generic Mapping Function
// =============================================================================

/// Map any definition type based on language
pub fn map_definition_type(language: &str, type_name: &str) -> MappedType {
    match language.to_lowercase().as_str() {
        "python" => map_python_definition_type(type_name),
        "java" => map_java_definition_type(type_name),
        "kotlin" => map_kotlin_definition_type(type_name),
        "typescript" | "javascript" => map_typescript_definition_type(type_name),
        "ruby" => map_ruby_definition_type(type_name),
        "csharp" | "c#" => map_csharp_definition_type(type_name),
        "rust" => map_rust_definition_type(type_name),
        _ => MappedType::skipped(),
    }
}

// =============================================================================
// Import Type Mapping
// =============================================================================

/// Map import type to string representation
pub fn map_import_type(language: &str, import_type: &str) -> String {
    // Normalize import types to a common format
    match language.to_lowercase().as_str() {
        "python" => match import_type {
            "Import" => "import".to_string(),
            "AliasedImport" => "aliased_import".to_string(),
            "FromImport" => "from_import".to_string(),
            "AliasedFromImport" => "aliased_from_import".to_string(),
            "WildcardImport" => "wildcard_import".to_string(),
            "RelativeWildcardImport" => "relative_wildcard_import".to_string(),
            "RelativeImport" => "relative_import".to_string(),
            "AliasedRelativeImport" => "aliased_relative_import".to_string(),
            "FutureImport" => "future_import".to_string(),
            "AliasedFutureImport" => "aliased_future_import".to_string(),
            _ => import_type.to_lowercase(),
        },
        "java" | "kotlin" => match import_type {
            "Import" => "import".to_string(),
            "StaticImport" => "static_import".to_string(),
            "WildcardImport" => "wildcard_import".to_string(),
            _ => import_type.to_lowercase(),
        },
        "typescript" | "javascript" => match import_type {
            "DefaultImport" => "default_import".to_string(),
            "NamedImport" => "named_import".to_string(),
            "NamespaceImport" => "namespace_import".to_string(),
            "SideEffectImport" => "side_effect_import".to_string(),
            "DynamicImport" => "dynamic_import".to_string(),
            "ReExport" => "re_export".to_string(),
            _ => import_type.to_lowercase(),
        },
        _ => import_type.to_lowercase(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_definition_type_conversion() {
        assert_eq!(DefinitionType::Class.as_str(), "Class");
        assert_eq!(DefinitionType::from_str("Class"), Some(DefinitionType::Class));
        assert_eq!(DefinitionType::from_str("Invalid"), None);
    }

    #[test]
    fn test_definition_type_properties() {
        assert!(DefinitionType::Function.is_callable());
        assert!(DefinitionType::Method.is_callable());
        assert!(!DefinitionType::Class.is_callable());

        assert!(DefinitionType::Class.is_class_like());
        assert!(DefinitionType::Interface.is_class_like());
        assert!(!DefinitionType::Function.is_class_like());

        assert!(DefinitionType::Class.is_container());
        assert!(DefinitionType::Module.is_container());
        assert!(!DefinitionType::Function.is_container());
    }

    #[test]
    fn test_python_type_mapping() {
        let result = map_python_definition_type("Class");
        assert_eq!(result.definition_type, DefinitionType::Class);
        assert!(!result.is_async);
        assert!(!result.skip);

        let result = map_python_definition_type("DecoratedClass");
        assert_eq!(result.definition_type, DefinitionType::Class);

        let result = map_python_definition_type("AsyncMethod");
        assert_eq!(result.definition_type, DefinitionType::AsyncMethod);
        assert!(result.is_async);

        let result = map_python_definition_type("Unknown");
        assert!(result.skip);
    }

    #[test]
    fn test_java_type_mapping() {
        let result = map_java_definition_type("Interface");
        assert_eq!(result.definition_type, DefinitionType::Interface);

        let result = map_java_definition_type("Record");
        assert_eq!(result.definition_type, DefinitionType::Class); // Record -> Class

        let result = map_java_definition_type("LocalVariable");
        assert!(result.skip);
    }

    #[test]
    fn test_typescript_type_mapping() {
        let result = map_typescript_definition_type("NamedArrowFunction");
        assert_eq!(result.definition_type, DefinitionType::Function);

        let result = map_typescript_definition_type("Namespace");
        assert_eq!(result.definition_type, DefinitionType::Namespace);
    }

    #[test]
    fn test_rust_type_mapping() {
        let result = map_rust_definition_type("Trait");
        assert_eq!(result.definition_type, DefinitionType::Trait);

        let result = map_rust_definition_type("Impl");
        assert_eq!(result.definition_type, DefinitionType::Impl);
    }

    #[test]
    fn test_generic_mapping() {
        let result = map_definition_type("python", "Class");
        assert_eq!(result.definition_type, DefinitionType::Class);

        let result = map_definition_type("Java", "Interface");
        assert_eq!(result.definition_type, DefinitionType::Interface);

        let result = map_definition_type("unknown_language", "Class");
        assert!(result.skip);
    }

    #[test]
    fn test_import_type_mapping() {
        assert_eq!(map_import_type("python", "FromImport"), "from_import");
        assert_eq!(map_import_type("java", "StaticImport"), "static_import");
        assert_eq!(map_import_type("typescript", "DefaultImport"), "default_import");
    }
}
