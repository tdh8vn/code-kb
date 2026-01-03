//! Graph Schema V2 - Relationship Types
//!
//! This module defines all relationship types for the graph schema.
//! Includes structural, containment, call, inheritance, import, and business relationships.

use serde::{Deserialize, Serialize};

// ============================================================================
// RELATIONSHIP TYPE ENUM
// ============================================================================

/// Relationship types for Graph Schema V2
///
/// Categories:
/// - STRUCTURAL: Directory/file containment
/// - FILE RELATIONSHIPS: File defines/imports
/// - DEFINITION CONTAINMENT: Parent-child definition relationships
/// - CALL RELATIONSHIPS: Function/method calls
/// - INHERITANCE: Class extends/implements
/// - IMPORT RESOLUTION: Import chain resolution
/// - TYPE DEPENDENCIES: Type usage
/// - BUSINESS CONTEXT: Feature assignments
/// - EMBEDDING RELATIONSHIPS: Chunk associations
/// - LEGACY COMPATIBILITY: V1 relationship mappings
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum RelationshipTypeV2 {
    // === STRUCTURAL ===
    /// Directory contains another directory
    DirContainsDir,
    /// Directory contains a file
    DirContainsFile,

    // === FILE RELATIONSHIPS ===
    /// File defines a code entity
    FileDefines,
    /// File imports a symbol
    FileImports,

    // === DEFINITION CONTAINMENT ===
    /// Module contains a class
    ModuleToClass,
    /// Module contains a function
    ModuleToFunction,
    /// Module contains an interface
    ModuleToInterface,
    /// Module contains an enum
    ModuleToEnum,
    /// Class contains a method
    ClassToMethod,
    /// Class contains a nested class
    ClassToClass,
    /// Class contains a field
    ClassToField,
    /// Class contains a constructor
    ClassToConstructor,
    /// Interface contains a method
    InterfaceToMethod,
    /// Enum contains a constant
    EnumToConstant,
    /// Function contains a nested function
    FunctionToFunction,
    /// Function contains a lambda
    FunctionToLambda,
    /// Method contains a lambda
    MethodToLambda,
    /// Struct contains a field (Rust)
    StructToField,
    /// Impl contains a method (Rust)
    ImplToMethod,
    /// Trait contains a method (Rust)
    TraitToMethod,
    /// Namespace contains a definition (TypeScript)
    NamespaceToDefinition,

    // === CALL RELATIONSHIPS ===
    /// Resolved call from one callable to another
    Calls,
    /// Call with multiple possible targets (ambiguous resolution)
    AmbiguouslyCalls,

    // === INHERITANCE ===
    /// Class extends another class
    Inherits,
    /// Class implements an interface
    Implements,
    /// Struct implements a trait (Rust)
    ImplForTrait,
    /// Method overrides parent method
    Overrides,

    // === IMPORT RESOLUTION ===
    /// Imported symbol resolves to a definition
    ImportedSymbolToDefinition,
    /// Imported symbol resolves to another imported symbol (re-export chain)
    ImportedSymbolToImportedSymbol,
    /// Imported symbol resolves to a file (module import)
    ImportedSymbolToFile,
    /// Imported symbol resolves to an external package
    ImportedSymbolToExternal,

    // === TYPE DEPENDENCIES ===
    /// Uses a type (in body, variable, etc.)
    UsesType,
    /// Returns a type
    ReturnsType,
    /// Parameter uses a type
    ParameterType,
    /// Depends on a type (field types)
    DependsOn,

    // === GENERAL REFERENCE ===
    /// General reference (from dynamic nodes, etc.)
    References,
    /// Defined in a file (for dynamic nodes)
    DefinedIn,

    // === BUSINESS CONTEXT ===
    /// Code entity belongs to a feature
    BelongsToFeature,
    /// Project/Module has a feature
    HasFeature,

    // === EMBEDDING CHUNK RELATIONSHIPS ===
    /// Entity has a summary chunk
    HasSummaryChunk,
    /// Entity has a code chunk
    HasCodeChunk,

    // === FILE-TO-FILE RELATIONSHIPS ===
    /// Direct file match (closely related)
    FileDirectMatch,
    /// Partial file match (shared concepts)
    FilePartialMatch,
    /// File references another file
    FileReferences,
    /// Utility relationship between files
    FileUtility,

    // === LEGACY COMPATIBILITY ===
    /// Generic defines relationship (FILE_DEFINES equivalent)
    Defines,
    /// Defines method (CLASS_TO_METHOD equivalent)
    DefinesMethod,
    /// Contains package
    ContainsPackage,
    /// Contains folder
    ContainsFolder,
    /// Contains file
    ContainsFile,
    /// Contains module
    ContainsModule,
    /// Depends on external package
    DependsOnExternal,
    /// Imports
    Imports,
    /// Exports
    Exports,
    /// Belongs to module (file -> module)
    BelongsToModule,
}

impl RelationshipTypeV2 {
    /// Get string representation for Cypher queries
    pub fn as_str(&self) -> &'static str {
        match self {
            // Structural
            Self::DirContainsDir => "DIR_CONTAINS_DIR",
            Self::DirContainsFile => "DIR_CONTAINS_FILE",

            // File relationships
            Self::FileDefines => "FILE_DEFINES",
            Self::FileImports => "FILE_IMPORTS",

            // Definition containment
            Self::ModuleToClass => "MODULE_TO_CLASS",
            Self::ModuleToFunction => "MODULE_TO_FUNCTION",
            Self::ModuleToInterface => "MODULE_TO_INTERFACE",
            Self::ModuleToEnum => "MODULE_TO_ENUM",
            Self::ClassToMethod => "CLASS_TO_METHOD",
            Self::ClassToClass => "CLASS_TO_CLASS",
            Self::ClassToField => "CLASS_TO_FIELD",
            Self::ClassToConstructor => "CLASS_TO_CONSTRUCTOR",
            Self::InterfaceToMethod => "INTERFACE_TO_METHOD",
            Self::EnumToConstant => "ENUM_TO_CONSTANT",
            Self::FunctionToFunction => "FUNCTION_TO_FUNCTION",
            Self::FunctionToLambda => "FUNCTION_TO_LAMBDA",
            Self::MethodToLambda => "METHOD_TO_LAMBDA",
            Self::StructToField => "STRUCT_TO_FIELD",
            Self::ImplToMethod => "IMPL_TO_METHOD",
            Self::TraitToMethod => "TRAIT_TO_METHOD",
            Self::NamespaceToDefinition => "NAMESPACE_TO_DEFINITION",

            // Call relationships
            Self::Calls => "CALLS",
            Self::AmbiguouslyCalls => "AMBIGUOUSLY_CALLS",

            // Inheritance
            Self::Inherits => "INHERITS",
            Self::Implements => "IMPLEMENTS",
            Self::ImplForTrait => "IMPL_FOR_TRAIT",
            Self::Overrides => "OVERRIDES",

            // Import resolution
            Self::ImportedSymbolToDefinition => "IMPORTED_SYMBOL_TO_DEFINITION",
            Self::ImportedSymbolToImportedSymbol => "IMPORTED_SYMBOL_TO_IMPORTED_SYMBOL",
            Self::ImportedSymbolToFile => "IMPORTED_SYMBOL_TO_FILE",
            Self::ImportedSymbolToExternal => "IMPORTED_SYMBOL_TO_EXTERNAL",

            // Type dependencies
            Self::UsesType => "USES_TYPE",
            Self::ReturnsType => "RETURNS_TYPE",
            Self::ParameterType => "PARAMETER_TYPE",
            Self::DependsOn => "DEPENDS_ON",

            // General reference
            Self::References => "REFERENCES",
            Self::DefinedIn => "DEFINED_IN",

            // Business context
            Self::BelongsToFeature => "BELONGS_TO_FEATURE",
            Self::HasFeature => "HAS_FEATURE",

            // Embedding chunks
            Self::HasSummaryChunk => "HAS_SUMMARY_CHUNK",
            Self::HasCodeChunk => "HAS_CODE_CHUNK",

            // File-to-file
            Self::FileDirectMatch => "FILE_DIRECT_MATCH",
            Self::FilePartialMatch => "FILE_PARTIAL_MATCH",
            Self::FileReferences => "FILE_REFERENCES",
            Self::FileUtility => "FILE_UTILITY",

            // Legacy compatibility
            Self::Defines => "DEFINES",
            Self::DefinesMethod => "DEFINES_METHOD",
            Self::ContainsPackage => "CONTAINS_PACKAGE",
            Self::ContainsFolder => "CONTAINS_FOLDER",
            Self::ContainsFile => "CONTAINS_FILE",
            Self::ContainsModule => "CONTAINS_MODULE",
            Self::DependsOnExternal => "DEPENDS_ON_EXTERNAL",
            Self::Imports => "IMPORTS",
            Self::Exports => "EXPORTS",
            Self::BelongsToModule => "BELONGS_TO_MODULE",
        }
    }

    /// Parse from string
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            // Structural
            "DIR_CONTAINS_DIR" => Some(Self::DirContainsDir),
            "DIR_CONTAINS_FILE" => Some(Self::DirContainsFile),

            // File relationships
            "FILE_DEFINES" => Some(Self::FileDefines),
            "FILE_IMPORTS" => Some(Self::FileImports),

            // Definition containment
            "MODULE_TO_CLASS" => Some(Self::ModuleToClass),
            "MODULE_TO_FUNCTION" => Some(Self::ModuleToFunction),
            "MODULE_TO_INTERFACE" => Some(Self::ModuleToInterface),
            "MODULE_TO_ENUM" => Some(Self::ModuleToEnum),
            "CLASS_TO_METHOD" => Some(Self::ClassToMethod),
            "CLASS_TO_CLASS" => Some(Self::ClassToClass),
            "CLASS_TO_FIELD" => Some(Self::ClassToField),
            "CLASS_TO_CONSTRUCTOR" => Some(Self::ClassToConstructor),
            "INTERFACE_TO_METHOD" => Some(Self::InterfaceToMethod),
            "ENUM_TO_CONSTANT" => Some(Self::EnumToConstant),
            "FUNCTION_TO_FUNCTION" => Some(Self::FunctionToFunction),
            "FUNCTION_TO_LAMBDA" => Some(Self::FunctionToLambda),
            "METHOD_TO_LAMBDA" => Some(Self::MethodToLambda),
            "STRUCT_TO_FIELD" => Some(Self::StructToField),
            "IMPL_TO_METHOD" => Some(Self::ImplToMethod),
            "TRAIT_TO_METHOD" => Some(Self::TraitToMethod),
            "NAMESPACE_TO_DEFINITION" => Some(Self::NamespaceToDefinition),

            // Call relationships
            "CALLS" => Some(Self::Calls),
            "AMBIGUOUSLY_CALLS" => Some(Self::AmbiguouslyCalls),

            // Inheritance
            "INHERITS" => Some(Self::Inherits),
            "IMPLEMENTS" => Some(Self::Implements),
            "IMPL_FOR_TRAIT" => Some(Self::ImplForTrait),
            "OVERRIDES" => Some(Self::Overrides),

            // Import resolution
            "IMPORTED_SYMBOL_TO_DEFINITION" => Some(Self::ImportedSymbolToDefinition),
            "IMPORTED_SYMBOL_TO_IMPORTED_SYMBOL" => Some(Self::ImportedSymbolToImportedSymbol),
            "IMPORTED_SYMBOL_TO_FILE" => Some(Self::ImportedSymbolToFile),
            "IMPORTED_SYMBOL_TO_EXTERNAL" => Some(Self::ImportedSymbolToExternal),

            // Type dependencies
            "USES_TYPE" => Some(Self::UsesType),
            "RETURNS_TYPE" => Some(Self::ReturnsType),
            "PARAMETER_TYPE" => Some(Self::ParameterType),
            "DEPENDS_ON" => Some(Self::DependsOn),

            // General reference
            "REFERENCES" => Some(Self::References),
            "DEFINED_IN" => Some(Self::DefinedIn),

            // Business context
            "BELONGS_TO_FEATURE" => Some(Self::BelongsToFeature),
            "HAS_FEATURE" => Some(Self::HasFeature),

            // Embedding chunks
            "HAS_SUMMARY_CHUNK" => Some(Self::HasSummaryChunk),
            "HAS_CODE_CHUNK" => Some(Self::HasCodeChunk),

            // File-to-file
            "FILE_DIRECT_MATCH" => Some(Self::FileDirectMatch),
            "FILE_PARTIAL_MATCH" => Some(Self::FilePartialMatch),
            "FILE_REFERENCES" => Some(Self::FileReferences),
            "FILE_UTILITY" => Some(Self::FileUtility),

            // Legacy compatibility
            "DEFINES" => Some(Self::Defines),
            "DEFINES_METHOD" => Some(Self::DefinesMethod),
            "CONTAINS_PACKAGE" => Some(Self::ContainsPackage),
            "CONTAINS_FOLDER" => Some(Self::ContainsFolder),
            "CONTAINS_FILE" => Some(Self::ContainsFile),
            "CONTAINS_MODULE" => Some(Self::ContainsModule),
            "DEPENDS_ON_EXTERNAL" => Some(Self::DependsOnExternal),
            "IMPORTS" => Some(Self::Imports),
            "EXPORTS" => Some(Self::Exports),
            "BELONGS_TO_MODULE" => Some(Self::BelongsToModule),

            _ => None,
        }
    }

    /// Map from legacy RelationshipType (V1)
    pub fn from_legacy(legacy: &str) -> Option<Self> {
        match legacy {
            "CONTAINS_PACKAGE" => Some(Self::ContainsPackage),
            "CONTAINS_FOLDER" => Some(Self::ContainsFolder),
            "CONTAINS_FILE" => Some(Self::ContainsFile),
            "CONTAINS_MODULE" => Some(Self::ContainsModule),
            "DEFINES" => Some(Self::Defines),
            "DEFINES_METHOD" => Some(Self::DefinesMethod),
            "INHERITS" => Some(Self::Inherits),
            "IMPLEMENTS" => Some(Self::Implements),
            "OVERRIDES" => Some(Self::Overrides),
            "CALLS" => Some(Self::Calls),
            "IMPORTS" => Some(Self::Imports),
            "EXPORTS" => Some(Self::Exports),
            "DEPENDS_ON_EXTERNAL" => Some(Self::DependsOnExternal),
            "USES_TYPE" => Some(Self::UsesType),
            "RETURNS_TYPE" => Some(Self::ReturnsType),
            "DEPENDS_ON" => Some(Self::DependsOn),
            "BELONGS_TO_FEATURE" => Some(Self::BelongsToFeature),
            "HAS_FEATURE" => Some(Self::HasFeature),
            "REFERENCES" => Some(Self::References),
            "DEFINED_IN" => Some(Self::DefinedIn),
            "BELONGS_TO_MODULE" => Some(Self::BelongsToModule),
            "HAS_SUMMARY_CHUNK" => Some(Self::HasSummaryChunk),
            "HAS_CODE_CHUNK" => Some(Self::HasCodeChunk),
            "FILE_DIRECT_MATCH" => Some(Self::FileDirectMatch),
            "FILE_PARTIAL_MATCH" => Some(Self::FilePartialMatch),
            "FILE_REFERENCES" => Some(Self::FileReferences),
            "FILE_UTILITY" => Some(Self::FileUtility),
            _ => None,
        }
    }

    /// Determine containment relationship from parent/child definition types
    pub fn containment_from_types(parent_type: &str, child_type: &str) -> Option<Self> {
        match (parent_type, child_type) {
            // Module containment
            ("Module", "Class") | ("Module", "Interface") => Some(Self::ModuleToClass),
            ("Module", "Function") | ("Module", "AsyncFunction") => Some(Self::ModuleToFunction),
            ("Module", "Enum") => Some(Self::ModuleToEnum),

            // Class containment
            ("Class", "Method")
            | ("Class", "AsyncMethod")
            | ("Class", "Constructor") => Some(Self::ClassToMethod),
            ("Class", "Class") => Some(Self::ClassToClass),
            ("Class", "Field") | ("Class", "Property") => Some(Self::ClassToField),

            // Interface containment
            ("Interface", "Method") => Some(Self::InterfaceToMethod),

            // Enum containment
            ("Enum", "EnumConstant") => Some(Self::EnumToConstant),

            // Function containment
            ("Function", "Function") | ("AsyncFunction", "Function") => {
                Some(Self::FunctionToFunction)
            }
            ("Function", "Lambda") | ("AsyncFunction", "Lambda") => Some(Self::FunctionToLambda),
            ("Method", "Lambda") | ("AsyncMethod", "Lambda") => Some(Self::MethodToLambda),

            // Rust-specific
            ("Struct", "Field") => Some(Self::StructToField),
            ("Impl", "Method") | ("Impl", "Function") => Some(Self::ImplToMethod),
            ("Trait", "Method") | ("Trait", "Function") => Some(Self::TraitToMethod),

            // TypeScript namespace
            ("Namespace", _) => Some(Self::NamespaceToDefinition),

            _ => None,
        }
    }

    /// Check if this is a containment relationship
    pub fn is_containment(&self) -> bool {
        matches!(
            self,
            Self::DirContainsDir
                | Self::DirContainsFile
                | Self::ModuleToClass
                | Self::ModuleToFunction
                | Self::ModuleToInterface
                | Self::ModuleToEnum
                | Self::ClassToMethod
                | Self::ClassToClass
                | Self::ClassToField
                | Self::ClassToConstructor
                | Self::InterfaceToMethod
                | Self::EnumToConstant
                | Self::FunctionToFunction
                | Self::FunctionToLambda
                | Self::MethodToLambda
                | Self::StructToField
                | Self::ImplToMethod
                | Self::TraitToMethod
                | Self::NamespaceToDefinition
                | Self::ContainsPackage
                | Self::ContainsFolder
                | Self::ContainsFile
                | Self::ContainsModule
        )
    }

    /// Check if this is a call relationship
    pub fn is_call(&self) -> bool {
        matches!(self, Self::Calls | Self::AmbiguouslyCalls)
    }

    /// Check if this is an inheritance relationship
    pub fn is_inheritance(&self) -> bool {
        matches!(
            self,
            Self::Inherits | Self::Implements | Self::ImplForTrait | Self::Overrides
        )
    }

    /// Check if this is an import resolution relationship
    pub fn is_import_resolution(&self) -> bool {
        matches!(
            self,
            Self::ImportedSymbolToDefinition
                | Self::ImportedSymbolToImportedSymbol
                | Self::ImportedSymbolToFile
                | Self::ImportedSymbolToExternal
                | Self::Imports
        )
    }

    /// Check if this is a type dependency relationship
    pub fn is_type_dependency(&self) -> bool {
        matches!(
            self,
            Self::UsesType | Self::ReturnsType | Self::ParameterType | Self::DependsOn
        )
    }

    /// Check if this is a business context relationship
    pub fn is_business_context(&self) -> bool {
        matches!(self, Self::BelongsToFeature | Self::HasFeature)
    }

    /// Check if this is an embedding chunk relationship
    pub fn is_chunk_relationship(&self) -> bool {
        matches!(self, Self::HasSummaryChunk | Self::HasCodeChunk)
    }

    /// Check if this is a file-to-file relationship
    pub fn is_file_relationship(&self) -> bool {
        matches!(
            self,
            Self::FileDirectMatch
                | Self::FilePartialMatch
                | Self::FileReferences
                | Self::FileUtility
        )
    }

    /// Check if this is a dynamic node relationship
    pub fn is_dynamic_node_relationship(&self) -> bool {
        matches!(self, Self::References | Self::DefinedIn)
    }

    /// Get all relationship types as a list
    pub fn all() -> Vec<Self> {
        vec![
            Self::DirContainsDir,
            Self::DirContainsFile,
            Self::FileDefines,
            Self::FileImports,
            Self::ModuleToClass,
            Self::ModuleToFunction,
            Self::ModuleToInterface,
            Self::ModuleToEnum,
            Self::ClassToMethod,
            Self::ClassToClass,
            Self::ClassToField,
            Self::ClassToConstructor,
            Self::InterfaceToMethod,
            Self::EnumToConstant,
            Self::FunctionToFunction,
            Self::FunctionToLambda,
            Self::MethodToLambda,
            Self::StructToField,
            Self::ImplToMethod,
            Self::TraitToMethod,
            Self::NamespaceToDefinition,
            Self::Calls,
            Self::AmbiguouslyCalls,
            Self::Inherits,
            Self::Implements,
            Self::ImplForTrait,
            Self::Overrides,
            Self::ImportedSymbolToDefinition,
            Self::ImportedSymbolToImportedSymbol,
            Self::ImportedSymbolToFile,
            Self::ImportedSymbolToExternal,
            Self::UsesType,
            Self::ReturnsType,
            Self::ParameterType,
            Self::DependsOn,
            Self::References,
            Self::DefinedIn,
            Self::BelongsToFeature,
            Self::HasFeature,
            Self::HasSummaryChunk,
            Self::HasCodeChunk,
            Self::FileDirectMatch,
            Self::FilePartialMatch,
            Self::FileReferences,
            Self::FileUtility,
            Self::Defines,
            Self::DefinesMethod,
            Self::ContainsPackage,
            Self::ContainsFolder,
            Self::ContainsFile,
            Self::ContainsModule,
            Self::DependsOnExternal,
            Self::Imports,
            Self::Exports,
            Self::BelongsToModule,
        ]
    }
}

impl std::fmt::Display for RelationshipTypeV2 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

// ============================================================================
// RELATIONSHIP PROPERTIES
// ============================================================================

/// Properties for call relationships
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CallRelationshipProps {
    /// Call type: "direct", "indirect", "method_call", "constructor_call"
    pub call_type: Option<String>,
    /// Line number where call occurs
    pub call_line: Option<i32>,
    /// Byte offset where call occurs
    pub call_byte: Option<i64>,
    /// Whether the call target is ambiguous
    pub is_ambiguous: bool,
    /// Number of candidate targets (for ambiguous calls)
    pub candidate_count: Option<i32>,
    /// Confidence score (0.0 - 1.0)
    pub confidence: Option<f32>,
}

impl Default for CallRelationshipProps {
    fn default() -> Self {
        Self {
            call_type: None,
            call_line: None,
            call_byte: None,
            is_ambiguous: false,
            candidate_count: None,
            confidence: None,
        }
    }
}

/// Properties for inheritance relationships
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InheritanceRelationshipProps {
    /// Whether this is direct inheritance (vs. transitive)
    pub is_direct: bool,
    /// Order in inheritance list (for multiple inheritance)
    pub inheritance_order: Option<i32>,
}

impl Default for InheritanceRelationshipProps {
    fn default() -> Self {
        Self {
            is_direct: true,
            inheritance_order: None,
        }
    }
}

/// Properties for import relationships
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportRelationshipProps {
    /// Import type: "import", "from_import", "wildcard", "default", "named"
    pub import_type: Option<String>,
    /// Alias used in import
    pub alias: Option<String>,
    /// Whether the import is resolved
    pub is_resolved: bool,
    /// Whether this imports from an external package
    pub is_external: bool,
}

impl Default for ImportRelationshipProps {
    fn default() -> Self {
        Self {
            import_type: None,
            alias: None,
            is_resolved: false,
            is_external: false,
        }
    }
}

/// Properties for type dependency relationships
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TypeDependencyProps {
    /// Type name as written in code
    pub type_name: String,
    /// Whether the type is generic
    pub is_generic: bool,
    /// Generic parameters if applicable
    pub generic_params: Option<Vec<String>>,
    /// Usage context: "parameter", "return", "field", "local", "annotation"
    pub usage_context: Option<String>,
}

impl TypeDependencyProps {
    pub fn new(type_name: String) -> Self {
        Self {
            type_name,
            is_generic: false,
            generic_params: None,
            usage_context: None,
        }
    }
}

/// Properties for file-to-file relationships
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileRelationshipProps {
    /// Relationship strength score (0.0 - 1.0)
    pub strength: Option<f32>,
    /// Reason for the relationship
    pub reason: Option<String>,
    /// Discovered by: "llm", "static_analysis", "import_analysis"
    pub discovered_by: Option<String>,
}

impl Default for FileRelationshipProps {
    fn default() -> Self {
        Self {
            strength: None,
            reason: None,
            discovered_by: None,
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
    fn test_relationship_type_v2_as_str() {
        assert_eq!(RelationshipTypeV2::DirContainsDir.as_str(), "DIR_CONTAINS_DIR");
        assert_eq!(RelationshipTypeV2::FileDefines.as_str(), "FILE_DEFINES");
        assert_eq!(RelationshipTypeV2::ClassToMethod.as_str(), "CLASS_TO_METHOD");
        assert_eq!(RelationshipTypeV2::Calls.as_str(), "CALLS");
        assert_eq!(RelationshipTypeV2::Inherits.as_str(), "INHERITS");
    }

    #[test]
    fn test_relationship_type_v2_from_str() {
        assert_eq!(
            RelationshipTypeV2::from_str("DIR_CONTAINS_DIR"),
            Some(RelationshipTypeV2::DirContainsDir)
        );
        assert_eq!(
            RelationshipTypeV2::from_str("CALLS"),
            Some(RelationshipTypeV2::Calls)
        );
        assert_eq!(
            RelationshipTypeV2::from_str("CLASS_TO_METHOD"),
            Some(RelationshipTypeV2::ClassToMethod)
        );
        assert_eq!(RelationshipTypeV2::from_str("UNKNOWN"), None);
    }

    #[test]
    fn test_relationship_type_v2_from_legacy() {
        assert_eq!(
            RelationshipTypeV2::from_legacy("CONTAINS_PACKAGE"),
            Some(RelationshipTypeV2::ContainsPackage)
        );
        assert_eq!(
            RelationshipTypeV2::from_legacy("CALLS"),
            Some(RelationshipTypeV2::Calls)
        );
        assert_eq!(
            RelationshipTypeV2::from_legacy("INHERITS"),
            Some(RelationshipTypeV2::Inherits)
        );
    }

    #[test]
    fn test_containment_from_types() {
        assert_eq!(
            RelationshipTypeV2::containment_from_types("Module", "Class"),
            Some(RelationshipTypeV2::ModuleToClass)
        );
        assert_eq!(
            RelationshipTypeV2::containment_from_types("Module", "Function"),
            Some(RelationshipTypeV2::ModuleToFunction)
        );
        assert_eq!(
            RelationshipTypeV2::containment_from_types("Class", "Method"),
            Some(RelationshipTypeV2::ClassToMethod)
        );
        assert_eq!(
            RelationshipTypeV2::containment_from_types("Class", "Field"),
            Some(RelationshipTypeV2::ClassToField)
        );
        assert_eq!(
            RelationshipTypeV2::containment_from_types("Enum", "EnumConstant"),
            Some(RelationshipTypeV2::EnumToConstant)
        );
        assert_eq!(
            RelationshipTypeV2::containment_from_types("Function", "Lambda"),
            Some(RelationshipTypeV2::FunctionToLambda)
        );
        assert_eq!(
            RelationshipTypeV2::containment_from_types("Struct", "Field"),
            Some(RelationshipTypeV2::StructToField)
        );
        assert_eq!(
            RelationshipTypeV2::containment_from_types("Unknown", "Unknown"),
            None
        );
    }

    #[test]
    fn test_is_containment() {
        assert!(RelationshipTypeV2::DirContainsDir.is_containment());
        assert!(RelationshipTypeV2::DirContainsFile.is_containment());
        assert!(RelationshipTypeV2::ModuleToClass.is_containment());
        assert!(RelationshipTypeV2::ClassToMethod.is_containment());
        assert!(!RelationshipTypeV2::Calls.is_containment());
        assert!(!RelationshipTypeV2::Inherits.is_containment());
    }

    #[test]
    fn test_is_call() {
        assert!(RelationshipTypeV2::Calls.is_call());
        assert!(RelationshipTypeV2::AmbiguouslyCalls.is_call());
        assert!(!RelationshipTypeV2::Inherits.is_call());
        assert!(!RelationshipTypeV2::ClassToMethod.is_call());
    }

    #[test]
    fn test_is_inheritance() {
        assert!(RelationshipTypeV2::Inherits.is_inheritance());
        assert!(RelationshipTypeV2::Implements.is_inheritance());
        assert!(RelationshipTypeV2::ImplForTrait.is_inheritance());
        assert!(RelationshipTypeV2::Overrides.is_inheritance());
        assert!(!RelationshipTypeV2::Calls.is_inheritance());
    }

    #[test]
    fn test_is_import_resolution() {
        assert!(RelationshipTypeV2::ImportedSymbolToDefinition.is_import_resolution());
        assert!(RelationshipTypeV2::ImportedSymbolToExternal.is_import_resolution());
        assert!(RelationshipTypeV2::Imports.is_import_resolution());
        assert!(!RelationshipTypeV2::Calls.is_import_resolution());
    }

    #[test]
    fn test_is_type_dependency() {
        assert!(RelationshipTypeV2::UsesType.is_type_dependency());
        assert!(RelationshipTypeV2::ReturnsType.is_type_dependency());
        assert!(RelationshipTypeV2::ParameterType.is_type_dependency());
        assert!(RelationshipTypeV2::DependsOn.is_type_dependency());
        assert!(!RelationshipTypeV2::Calls.is_type_dependency());
    }

    #[test]
    fn test_is_business_context() {
        assert!(RelationshipTypeV2::BelongsToFeature.is_business_context());
        assert!(RelationshipTypeV2::HasFeature.is_business_context());
        assert!(!RelationshipTypeV2::Calls.is_business_context());
    }

    #[test]
    fn test_is_chunk_relationship() {
        assert!(RelationshipTypeV2::HasSummaryChunk.is_chunk_relationship());
        assert!(RelationshipTypeV2::HasCodeChunk.is_chunk_relationship());
        assert!(!RelationshipTypeV2::Calls.is_chunk_relationship());
    }

    #[test]
    fn test_is_file_relationship() {
        assert!(RelationshipTypeV2::FileDirectMatch.is_file_relationship());
        assert!(RelationshipTypeV2::FilePartialMatch.is_file_relationship());
        assert!(RelationshipTypeV2::FileReferences.is_file_relationship());
        assert!(RelationshipTypeV2::FileUtility.is_file_relationship());
        assert!(!RelationshipTypeV2::Calls.is_file_relationship());
    }

    #[test]
    fn test_all_relationships() {
        let all_rels = RelationshipTypeV2::all();
        // Should have 55 relationship types
        assert_eq!(all_rels.len(), 55);
    }

    #[test]
    fn test_call_relationship_props_default() {
        let props = CallRelationshipProps::default();
        assert!(!props.is_ambiguous);
        assert!(props.call_type.is_none());
    }

    #[test]
    fn test_type_dependency_props_new() {
        let props = TypeDependencyProps::new("String".to_string());
        assert_eq!(props.type_name, "String");
        assert!(!props.is_generic);
    }
}
