//! Converter for transforming MatchInfo into definition types.
//!
//! This module provides the `MatchInfoConverter` which converts ast-grep match results
//! (MatchInfo) into the existing definition types (FunctionDef, ClassDef) used by
//! the parsing system.
//!
//! # Architecture
//!
//! The converter bridges between:
//! - **Input**: MatchInfo with captured metavariables from YAML rules
//! - **Output**: FunctionDef, ClassDef that integrate with existing processors
//!
//! # Metavariable Mapping
//!
//! The converter uses captured metavariable names to determine what type of
//! definition was matched:
//!
//! | Metavariable | Definition Type |
//! |--------------|-----------------|
//! | FUNCTION_NAME | FunctionDef (standalone function) |
//! | METHOD_NAME | FunctionDef (method in class/impl) |
//! | CLASS_NAME | ClassDef (class) |
//! | STRUCT_NAME | ClassDef (struct, treated as class) |
//! | INTERFACE_NAME | ClassDef (interface) |
//! | TRAIT_NAME | ClassDef (trait) |
//! | ENUM_NAME | ClassDef (enum) |

use std::path::{Path, PathBuf};

use super::types::{MatchInfo, MetaVarNode};
use crate::parsers::language_config::Language;
use crate::parsers::processor_traits::{ClassDef, Field, FunctionDef, Parameter};

/// Configuration for the MatchInfoConverter.
#[derive(Debug, Clone)]
pub struct ConverterConfig {
    /// Whether to include the file stem in qualified names.
    pub include_file_stem: bool,
    /// Separator for qualified name parts (e.g., "." for Python, "::" for Rust).
    pub qualified_name_separator: String,
    /// Whether to extract parameters from captures.
    pub extract_parameters: bool,
}

impl Default for ConverterConfig {
    fn default() -> Self {
        Self {
            include_file_stem: true,
            qualified_name_separator: ".".to_string(),
            extract_parameters: true,
        }
    }
}

impl ConverterConfig {
    /// Create config for a specific language.
    pub fn for_language(language: Language) -> Self {
        let separator = match language {
            Language::Rust | Language::Cpp | Language::CSharp => "::".to_string(),
            Language::Java | Language::Kotlin | Language::Scala => ".".to_string(),
            Language::Python | Language::Ruby => ".".to_string(),
            Language::JavaScript | Language::TypeScript => ".".to_string(),
            Language::Go => ".".to_string(),
            Language::Php => "\\".to_string(),
            Language::Swift => ".".to_string(),
            Language::C => "::".to_string(),
            Language::Bash | Language::Html => ".".to_string(),
        };

        Self {
            include_file_stem: true,
            qualified_name_separator: separator,
            extract_parameters: true,
        }
    }
}

/// Converter that transforms MatchInfo into FunctionDef or ClassDef.
///
/// This is the primary interface for converting ast-grep match results into
/// the definition types used throughout the parsing system.
#[derive(Debug)]
pub struct MatchInfoConverter {
    config: ConverterConfig,
}

/// Result of attempting to convert a MatchInfo.
#[derive(Debug, Clone)]
pub enum ConversionResult {
    /// Converted to a function definition.
    Function(FunctionDef),
    /// Converted to a class definition.
    Class(ClassDef),
    /// Multiple definitions extracted from a single match.
    Multiple(Vec<ConversionResult>),
    /// No definition could be extracted (not an error, just not a definition match).
    None,
}

impl ConversionResult {
    /// Check if this result contains any definitions.
    pub fn has_definitions(&self) -> bool {
        !matches!(self, ConversionResult::None)
    }

    /// Get all functions from this result.
    pub fn into_functions(self) -> Vec<FunctionDef> {
        match self {
            ConversionResult::Function(f) => vec![f],
            ConversionResult::Multiple(results) => {
                results.into_iter().flat_map(|r| r.into_functions()).collect()
            }
            _ => vec![],
        }
    }

    /// Get all classes from this result.
    pub fn into_classes(self) -> Vec<ClassDef> {
        match self {
            ConversionResult::Class(c) => vec![c],
            ConversionResult::Multiple(results) => {
                results.into_iter().flat_map(|r| r.into_classes()).collect()
            }
            _ => vec![],
        }
    }
}

impl MatchInfoConverter {
    /// Create a new converter with default configuration.
    pub fn new() -> Self {
        Self {
            config: ConverterConfig::default(),
        }
    }

    /// Create a new converter with custom configuration.
    pub fn with_config(config: ConverterConfig) -> Self {
        Self { config }
    }

    /// Create a converter for a specific language.
    pub fn for_language(language: Language) -> Self {
        Self {
            config: ConverterConfig::for_language(language),
        }
    }

    /// Convert a MatchInfo to a definition type.
    ///
    /// Analyzes the captured metavariables to determine what type of definition
    /// was matched and converts accordingly.
    pub fn convert(&self, match_info: &MatchInfo) -> ConversionResult {
        // Determine the type of definition based on captured variables
        if let Some(result) = self.try_convert_to_function(match_info) {
            return result;
        }

        if let Some(result) = self.try_convert_to_class(match_info) {
            return result;
        }

        ConversionResult::None
    }

    /// Convert multiple MatchInfo results.
    pub fn convert_all(&self, matches: &[MatchInfo]) -> Vec<ConversionResult> {
        matches.iter().map(|m| self.convert(m)).collect()
    }

    /// Extract all functions from a list of matches.
    pub fn extract_functions(&self, matches: &[MatchInfo]) -> Vec<FunctionDef> {
        matches
            .iter()
            .filter_map(|m| match self.convert(m) {
                ConversionResult::Function(f) => Some(f),
                _ => None,
            })
            .collect()
    }

    /// Extract all classes from a list of matches.
    pub fn extract_classes(&self, matches: &[MatchInfo]) -> Vec<ClassDef> {
        matches
            .iter()
            .filter_map(|m| match self.convert(m) {
                ConversionResult::Class(c) => Some(c),
                _ => None,
            })
            .collect()
    }

    // ========================================================================
    // Private conversion methods
    // ========================================================================

    /// Try to convert the match to a FunctionDef.
    fn try_convert_to_function(&self, match_info: &MatchInfo) -> Option<ConversionResult> {
        // Check for function-related captures
        let name_capture = self.find_function_name_capture(match_info)?;
        let simple_name = name_capture.text.clone();

        // Build file path
        let file_path = match_info
            .file
            .as_ref()
            .map(|f| PathBuf::from(f.as_ref()))
            .unwrap_or_default();

        // Build qualified name
        let qualified_name = self.build_qualified_name(
            &simple_name,
            &file_path,
            match_info,
        );

        // Extract position information (convert 0-indexed to 1-indexed for FunctionDef)
        let start_line = match_info.range.start_line + 1;
        let end_line = match_info.range.end_line + 1;

        // Extract parameters if available
        let parameters = self.extract_parameters_from_match(match_info);

        // Extract return type
        let return_type = match_info
            .get_capture_text("RETURN_TYPE")
            .or_else(|| match_info.get_capture_text("TYPE"))
            .map(|s| s.to_string());

        // Check for async/generator markers
        let is_async = self.check_async_marker(match_info);
        let is_generator = self.check_generator_marker(match_info);

        // Extract docstring if captured
        let docstring = match_info
            .get_capture_text("DOCSTRING")
            .or_else(|| match_info.get_capture_text("DOC"))
            .map(|s| s.to_string());

        let func_def = FunctionDef {
            qualified_name,
            simple_name,
            file_path,
            start_line,
            end_line,
            parameters,
            return_type,
            is_async,
            is_generator,
            docstring,
        };

        Some(ConversionResult::Function(func_def))
    }

    /// Try to convert the match to a ClassDef.
    fn try_convert_to_class(&self, match_info: &MatchInfo) -> Option<ConversionResult> {
        // Check for class-related captures
        let name_capture = self.find_class_name_capture(match_info)?;
        let simple_name = name_capture.text.clone();

        // Build file path
        let file_path = match_info
            .file
            .as_ref()
            .map(|f| PathBuf::from(f.as_ref()))
            .unwrap_or_default();

        // Build qualified name
        let qualified_name = self.build_qualified_name(
            &simple_name,
            &file_path,
            match_info,
        );

        // Extract position information
        let start_line = match_info.range.start_line + 1;
        let end_line = match_info.range.end_line + 1;

        // Extract base classes (extends - INHERITS relationship)
        let base_classes = self.extract_base_classes(match_info);

        // Extract interfaces (implements - IMPLEMENTS relationship)
        let interfaces = self.extract_interfaces(match_info);

        // Extract fields if available
        let fields = self.extract_fields_from_match(match_info);

        // Check if abstract
        let is_abstract = self.check_abstract_marker(match_info);

        // Extract docstring
        let docstring = match_info
            .get_capture_text("DOCSTRING")
            .or_else(|| match_info.get_capture_text("DOC"))
            .map(|s| s.to_string());

        let class_def = ClassDef {
            qualified_name,
            simple_name,
            file_path,
            start_line,
            end_line,
            base_classes,
            interfaces,
            methods: Vec::new(), // Methods are extracted separately
            fields,
            is_abstract,
            docstring,
        };

        Some(ConversionResult::Class(class_def))
    }

    /// Find a function name capture in the match.
    fn find_function_name_capture<'a>(&self, match_info: &'a MatchInfo) -> Option<&'a MetaVarNode> {
        // Priority order for function name captures
        // This list covers all capture variable names used in YAML rules that represent
        // functions, methods, or callable entities.
        const FUNCTION_NAME_CAPTURES: &[&str] = &[
            // Top-level functions
            "FUNCTION_NAME",
            "ASYNC_FUNCTION_NAME",
            "GENERATOR_FUNCTION_NAME",
            "PUB_FUNCTION_NAME",
            "PUB_CRATE_FUNCTION_NAME",
            "GENERIC_FUNCTION_NAME",
            "UNSAFE_FUNCTION_NAME",
            "EXTERN_FUNCTION_NAME",
            "ATTRIBUTED_FUNCTION_NAME",
            "SUSPEND_FUNCTION_NAME",  // Kotlin
            "EXPORTED_FUNCTION_NAME",  // TypeScript
            // Methods (inside classes/structs/traits/impl blocks)
            "METHOD_NAME",
            "ASYNC_METHOD_NAME",
            "STATIC_METHOD_NAME",
            "STATIC_ASYNC_METHOD_NAME",
            "ABSTRACT_METHOD_NAME",
            "VIRTUAL_METHOD_NAME",
            "OVERRIDE_METHOD_NAME",
            "PRIVATE_METHOD_NAME",
            "PUBLIC_METHOD_NAME",
            "PROTECTED_METHOD_NAME",
            "DEFAULT_METHOD_NAME",  // Java interface default methods
            "SYNCHRONIZED_METHOD_NAME",  // Java
            "NATIVE_METHOD_NAME",  // Java
            "TRAIT_METHOD_NAME",  // Rust trait methods
            "TRAIT_METHOD_SIGNATURE_NAME",  // Rust
            "ASSOCIATED_FUNCTION_NAME",  // Rust
            "INTERFACE_METHOD_NAME",  // Go/TypeScript
            "DECORATED_METHOD_NAME",  // Python/TypeScript
            "DECORATED_ASYNC_METHOD_NAME",  // Python
            "ANNOTATED_METHOD_NAME",  // Java
            "DEPRECATED_METHOD_NAME",  // Java
            "TEST_METHOD_NAME",  // Java @Test / Rust #[test]
            "TEST_FUNCTION_NAME",  // Rust #[test]
            "CFG_FUNCTION_NAME",  // Rust #[cfg]
            "GENERIC_METHOD_NAME",  // Java
            "OPEN_METHOD_NAME",  // Kotlin
            "SINGLETON_METHOD_NAME",  // Ruby
            "CLASS_METHOD_NAME",  // Ruby/Python/Swift
            "CLASSMETHOD_NAME",  // Python @classmethod
            "CONST_METHOD_NAME",  // C++
            "PURE_VIRTUAL_METHOD_NAME",  // C++
            "INLINE_METHOD_NAME",  // C++
            "FINAL_METHOD_NAME",  // C++
            "POINTER_RECEIVER_METHOD_NAME",  // Go
            "VALUE_RECEIVER_METHOD_NAME",  // Go
            "EXPORTED_METHOD_NAME",  // Go
            "UNEXPORTED_METHOD_NAME",  // Go
            "GENERATOR_METHOD_NAME",  // JavaScript/Python
            "OBJECT_METHOD_NAME",  // JavaScript object method shorthand
            // Constructors
            "CONSTRUCTOR_NAME",
            "CONSTRUCTOR",
            // Lambdas/Closures
            "LAMBDA_NAME",
            "LAMBDA_VAL_NAME",  // Kotlin
            "LAMBDA_FIELD_NAME",  // Java
            "LAMBDA_VAR_NAME",  // Java
            "ARROW_FUNC_NAME",  // JavaScript/TypeScript
            "CLOSURE_VAR_NAME",  // Rust
            "MUT_CLOSURE_VAR_NAME",  // Rust
            // Getters/Setters (treated as methods)
            "GETTER_NAME",
            "SETTER_NAME",
        ];

        for capture_name in FUNCTION_NAME_CAPTURES {
            if let Some(node) = match_info.get_env(capture_name) {
                return Some(node);
            }
        }
        None
    }

    /// Find a class name capture in the match.
    fn find_class_name_capture<'a>(&self, match_info: &'a MatchInfo) -> Option<&'a MetaVarNode> {
        // Priority order for class name captures
        const CLASS_NAME_CAPTURES: &[&str] = &[
            "CLASS_NAME",
            "STRUCT_NAME",
            "INTERFACE_NAME",
            "TRAIT_NAME",
            "ENUM_NAME",
            "UNION_NAME",
            "PUB_STRUCT_NAME",
            "PUB_ENUM_NAME",
            "PUB_TRAIT_NAME",
            "GENERIC_STRUCT_NAME",
            "GENERIC_ENUM_NAME",
            "GENERIC_TRAIT_NAME",
            "ATTRIBUTED_STRUCT_NAME",
            "ATTRIBUTED_ENUM_NAME",
            "TYPE_ALIAS_NAME",
            "RECORD_NAME",
            "OBJECT_NAME",
            "PROTOCOL_NAME",
        ];

        for capture_name in CLASS_NAME_CAPTURES {
            if let Some(node) = match_info.get_env(capture_name) {
                return Some(node);
            }
        }
        None
    }

    /// Build a qualified name for a definition.
    fn build_qualified_name(
        &self,
        simple_name: &str,
        file_path: &Path,
        match_info: &MatchInfo,
    ) -> String {
        let mut parts = Vec::new();

        // Add file stem if configured
        if self.config.include_file_stem {
            if let Some(stem) = file_path.file_stem() {
                parts.push(stem.to_string_lossy().to_string());
            }
        }

        // Check for parent scope captures
        if let Some(parent) = match_info.get_capture_text("PARENT_NAME") {
            parts.push(parent.to_string());
        }

        if let Some(class_name) = match_info.get_capture_text("IMPL_TYPE") {
            parts.push(class_name.to_string());
        } else if let Some(class_name) = match_info.get_capture_text("IMPL_FOR_TYPE") {
            parts.push(class_name.to_string());
        }

        // Check for module/package scope
        if let Some(module) = match_info.get_capture_text("MODULE_NAME") {
            parts.push(module.to_string());
        }

        // Add the simple name
        parts.push(simple_name.to_string());

        parts.join(&self.config.qualified_name_separator)
    }

    /// Extract parameters from match captures.
    fn extract_parameters_from_match(&self, match_info: &MatchInfo) -> Vec<Parameter> {
        if !self.config.extract_parameters {
            return Vec::new();
        }

        let mut parameters = Vec::new();

        // Check for PARAMS multi-capture
        if let Some(params_node) = match_info.get_env("PARAMS") {
            // Parse the captured parameters text
            parameters.extend(self.parse_parameters_text(&params_node.text));
        }

        // Check for individual parameter captures (PARAM_1, PARAM_2, etc.)
        for i in 1..=20 {
            let name_key = format!("PARAM_{}_NAME", i);
            let type_key = format!("PARAM_{}_TYPE", i);

            if let Some(name_node) = match_info.get_env(&name_key) {
                let type_annotation = match_info
                    .get_capture_text(&type_key)
                    .map(|s| s.to_string());

                parameters.push(Parameter {
                    name: name_node.text.clone(),
                    type_annotation,
                    default_value: None,
                    is_variadic: false,
                });
            } else {
                break; // No more parameters
            }
        }

        // Check for PARAM_NAME single capture
        if parameters.is_empty() {
            if let Some(param_name) = match_info.get_env("PARAM_NAME") {
                let type_annotation = match_info
                    .get_capture_text("PARAM_TYPE")
                    .map(|s| s.to_string());

                parameters.push(Parameter {
                    name: param_name.text.clone(),
                    type_annotation,
                    default_value: None,
                    is_variadic: false,
                });
            }
        }

        parameters
    }

    /// Parse a parameters text (e.g., "a: int, b: str") into Parameter list.
    fn parse_parameters_text(&self, text: &str) -> Vec<Parameter> {
        let mut parameters = Vec::new();

        // Simple parsing - split by comma and parse each
        for param_text in text.split(',') {
            let param_text = param_text.trim();
            if param_text.is_empty() {
                continue;
            }

            // Handle variadic parameters (*args, **kwargs, ...rest)
            let is_variadic = param_text.starts_with('*') || param_text.starts_with("...");
            let cleaned = param_text.trim_start_matches('*').trim_start_matches("...");

            // Try to split by : for type annotation
            let (name, type_annotation) = if let Some(colon_pos) = cleaned.find(':') {
                let name = cleaned[..colon_pos].trim().to_string();
                let type_str = cleaned[colon_pos + 1..].trim();

                // Handle default values (name: type = value)
                let type_str = if let Some(eq_pos) = type_str.find('=') {
                    type_str[..eq_pos].trim()
                } else {
                    type_str
                };

                (name, Some(type_str.to_string()))
            } else {
                // No type annotation, check for default value
                let name = if let Some(eq_pos) = cleaned.find('=') {
                    cleaned[..eq_pos].trim().to_string()
                } else {
                    cleaned.to_string()
                };
                (name, None)
            };

            if !name.is_empty() {
                parameters.push(Parameter {
                    name,
                    type_annotation,
                    default_value: None, // TODO: extract default values
                    is_variadic,
                });
            }
        }

        parameters
    }

    /// Extract base classes from match captures.
    ///
    /// This extracts parent classes (extends relationship) for INHERITS edges.
    /// Interfaces are extracted separately via `extract_interfaces`.
    fn extract_base_classes(&self, match_info: &MatchInfo) -> Vec<String> {
        let mut bases = Vec::new();

        // Check for EXTENDS capture (Java: extends ParentClass)
        if let Some(extends) = match_info.get_capture_text("EXTENDS") {
            bases.push(extends.to_string());
        }

        // Check for EXTENDS_CLASS capture (alternative naming)
        if let Some(extends) = match_info.get_capture_text("EXTENDS_CLASS") {
            if !bases.contains(&extends.to_string()) {
                bases.push(extends.to_string());
            }
        }

        // Check for BASE_CLASSES multi-capture (Python: class C(A, B))
        if let Some(bases_node) = match_info.get_env("BASE_CLASSES") {
            for base in bases_node.text.split(',') {
                let base = base.trim();
                if !base.is_empty() && !bases.contains(&base.to_string()) {
                    bases.push(base.to_string());
                }
            }
        }

        // Check for SUPERCLASS capture
        if let Some(superclass) = match_info.get_capture_text("SUPERCLASS") {
            if !bases.contains(&superclass.to_string()) {
                bases.push(superclass.to_string());
            }
        }

        // Check for SUPER_CLASSES multi-capture
        if let Some(supers_node) = match_info.get_env("SUPER_CLASSES") {
            for base in supers_node.text.split(',') {
                let base = base.trim();
                if !base.is_empty() && !bases.contains(&base.to_string()) {
                    bases.push(base.to_string());
                }
            }
        }

        // Check for BASE_LIST capture (C#, Kotlin: class Child : Parent, IFoo, IBar)
        // For BASE_LIST, we extract the FIRST item as the base class (if it's a class, not interface)
        // Interfaces (starting with 'I' in C# convention or not callable in Kotlin) go to extract_interfaces
        // However, we can't reliably distinguish here, so we treat ALL items as potential base classes
        // The definition_processor will handle deduplication
        if let Some(base_list) = match_info.get_capture_text("BASE_LIST") {
            // Parse the base list - could be "Parent, IFoo, IBar" or ": Parent(), IFoo"
            let list_text = base_list.trim().trim_start_matches(':').trim();
            for item in list_text.split(',') {
                let item = item.trim();
                // Skip empty items and clean up Kotlin constructor calls: "Parent()" -> "Parent"
                if !item.is_empty() {
                    let clean_name = item.split('(').next().unwrap_or(item).trim();
                    if !clean_name.is_empty() && !bases.contains(&clean_name.to_string()) {
                        bases.push(clean_name.to_string());
                    }
                }
            }
        }

        // Note: IMPLEMENTS is now handled by extract_interfaces()
        // Note: IMPL_TRAIT (Rust) goes to interfaces since it's similar to implements

        bases
    }

    /// Extract implemented interfaces from match captures.
    ///
    /// This extracts interfaces (implements relationship) for IMPLEMENTS edges.
    /// Separated from base_classes to distinguish inheritance types.
    fn extract_interfaces(&self, match_info: &MatchInfo) -> Vec<String> {
        let mut interfaces = Vec::new();

        // Check for IMPLEMENTS capture (Java: implements Interface1, Interface2)
        if let Some(implements) = match_info.get_capture_text("IMPLEMENTS") {
            for iface in implements.split(',') {
                let iface = iface.trim();
                if !iface.is_empty() && !interfaces.contains(&iface.to_string()) {
                    interfaces.push(iface.to_string());
                }
            }
        }

        // Check for IMPLEMENTS_INTERFACE single capture
        if let Some(iface) = match_info.get_capture_text("IMPLEMENTS_INTERFACE") {
            if !interfaces.contains(&iface.to_string()) {
                interfaces.push(iface.to_string());
            }
        }

        // Check for IMPLEMENTS_INTERFACES multi-capture
        if let Some(ifaces_node) = match_info.get_env("IMPLEMENTS_INTERFACES") {
            for iface in ifaces_node.text.split(',') {
                let iface = iface.trim();
                if !iface.is_empty() && !interfaces.contains(&iface.to_string()) {
                    interfaces.push(iface.to_string());
                }
            }
        }

        // Check for IMPL_TRAIT capture (Rust: impl Trait for Type)
        // Rust traits are similar to interfaces
        if let Some(trait_name) = match_info.get_capture_text("IMPL_TRAIT") {
            if !interfaces.contains(&trait_name.to_string()) {
                interfaces.push(trait_name.to_string());
            }
        }

        // Check for EXTENDS_INTERFACES (Java interface: interface I extends I1, I2)
        // Interface extending other interfaces
        if let Some(extends_ifaces) = match_info.get_capture_text("EXTENDS_INTERFACES") {
            for iface in extends_ifaces.split(',') {
                let iface = iface.trim();
                if !iface.is_empty() && !interfaces.contains(&iface.to_string()) {
                    interfaces.push(iface.to_string());
                }
            }
        }

        interfaces
    }

    /// Extract fields from match captures.
    fn extract_fields_from_match(&self, match_info: &MatchInfo) -> Vec<Field> {
        let mut fields = Vec::new();

        // Check for individual field captures
        for i in 1..=50 {
            let name_key = format!("FIELD_{}_NAME", i);
            let type_key = format!("FIELD_{}_TYPE", i);

            if let Some(name_node) = match_info.get_env(&name_key) {
                let type_annotation = match_info
                    .get_capture_text(&type_key)
                    .map(|s| s.to_string());

                fields.push(Field {
                    name: name_node.text.clone(),
                    type_annotation,
                    is_static: false,
                    is_final: false,
                });
            } else {
                break;
            }
        }

        // Check for FIELD_NAME single capture
        if fields.is_empty() {
            if let Some(field_name) = match_info.get_env("FIELD_NAME") {
                let type_annotation = match_info
                    .get_capture_text("FIELD_TYPE")
                    .map(|s| s.to_string());

                // Check visibility/modifiers
                let is_public = match_info.has_env("PUB_FIELD_NAME");

                fields.push(Field {
                    name: field_name.text.clone(),
                    type_annotation,
                    is_static: false,
                    is_final: false,
                });

                // Note: is_public could be used for additional metadata
                let _ = is_public;
            }
        }

        fields
    }

    /// Check if the match indicates an async function/method.
    fn check_async_marker(&self, match_info: &MatchInfo) -> bool {
        match_info.has_env("ASYNC_FUNCTION_NAME")
            || match_info.has_env("ASYNC_METHOD_NAME")
            || match_info.get_capture_text("ASYNC_KEYWORD").is_some()
            || match_info.matched.contains("async ")
    }

    /// Check if the match indicates a generator function.
    fn check_generator_marker(&self, match_info: &MatchInfo) -> bool {
        match_info.has_env("GENERATOR_FUNCTION_NAME")
            || match_info.get_capture_text("YIELD_KEYWORD").is_some()
            || match_info.matched.contains("yield")
    }

    /// Check if the match indicates an abstract class.
    fn check_abstract_marker(&self, match_info: &MatchInfo) -> bool {
        match_info.has_env("ABSTRACT_CLASS_NAME")
            || match_info.get_capture_text("ABSTRACT_KEYWORD").is_some()
            || match_info.matched.contains("abstract ")
            || match_info.has_env("TRAIT_NAME") // Rust traits are like abstract
            || match_info.has_env("INTERFACE_NAME") // Interfaces are abstract
    }
}

impl Default for MatchInfoConverter {
    fn default() -> Self {
        Self::new()
    }
}

// ============================================================================
// Batch conversion utilities
// ============================================================================

/// Convert a batch of matches to definitions with language-specific config.
pub fn convert_matches_for_language(
    matches: &[MatchInfo],
    language: Language,
) -> (Vec<FunctionDef>, Vec<ClassDef>) {
    let converter = MatchInfoConverter::for_language(language);

    let mut functions = Vec::new();
    let mut classes = Vec::new();

    for match_info in matches {
        match converter.convert(match_info) {
            ConversionResult::Function(f) => functions.push(f),
            ConversionResult::Class(c) => classes.push(c),
            ConversionResult::Multiple(results) => {
                for result in results {
                    match result {
                        ConversionResult::Function(f) => functions.push(f),
                        ConversionResult::Class(c) => classes.push(c),
                        _ => {}
                    }
                }
            }
            ConversionResult::None => {}
        }
    }

    (functions, classes)
}

/// Extract only functions from matches.
pub fn extract_functions_from_matches(
    matches: &[MatchInfo],
    language: Language,
) -> Vec<FunctionDef> {
    let converter = MatchInfoConverter::for_language(language);
    converter.extract_functions(matches)
}

/// Extract only classes from matches.
pub fn extract_classes_from_matches(
    matches: &[MatchInfo],
    language: Language,
) -> Vec<ClassDef> {
    let converter = MatchInfoConverter::for_language(language);
    converter.extract_classes(matches)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parsers::rules::types::{MatchRange, MetaVarNode};
    use rustc_hash::FxHashMap;

    fn create_test_match(
        rule_id: &str,
        captures: Vec<(&str, &str)>,
        file: Option<&str>,
    ) -> MatchInfo {
        let mut meta_var_map = FxHashMap::default();
        for (name, text) in captures {
            meta_var_map.insert(
                name.to_string(),
                MetaVarNode::single(
                    text.to_string(),
                    (0, 0, 0, text.len()),
                    (0, text.len()),
                ),
            );
        }

        MatchInfo {
            rule_id: rule_id.into(),
            range: MatchRange::new(0, 0, 5, 0, 0, 100),
            matched: "test matched text".to_string(),
            file: file.map(|f| f.into()),
            language: Some("rust".into()),
            meta_var_map,
        }
    }

    #[test]
    fn test_converter_creation() {
        let converter = MatchInfoConverter::new();
        assert!(converter.config.include_file_stem);
        assert_eq!(converter.config.qualified_name_separator, ".");
    }

    #[test]
    fn test_converter_for_language() {
        let rust_converter = MatchInfoConverter::for_language(Language::Rust);
        assert_eq!(rust_converter.config.qualified_name_separator, "::");

        let python_converter = MatchInfoConverter::for_language(Language::Python);
        assert_eq!(python_converter.config.qualified_name_separator, ".");

        let php_converter = MatchInfoConverter::for_language(Language::Php);
        assert_eq!(php_converter.config.qualified_name_separator, "\\");
    }

    #[test]
    fn test_convert_function() {
        let match_info = create_test_match(
            "rust-definitions",
            vec![("FUNCTION_NAME", "my_function")],
            Some("test.rs"),
        );

        let converter = MatchInfoConverter::for_language(Language::Rust);
        let result = converter.convert(&match_info);

        match result {
            ConversionResult::Function(func) => {
                assert_eq!(func.simple_name, "my_function");
                assert!(func.qualified_name.contains("my_function"));
                assert_eq!(func.start_line, 1); // 0-indexed to 1-indexed
                assert_eq!(func.end_line, 6);
            }
            _ => panic!("Expected Function result"),
        }
    }

    #[test]
    fn test_convert_method() {
        let match_info = create_test_match(
            "rust-definitions",
            vec![
                ("METHOD_NAME", "process"),
                ("IMPL_TYPE", "MyStruct"),
            ],
            Some("lib.rs"),
        );

        let converter = MatchInfoConverter::for_language(Language::Rust);
        let result = converter.convert(&match_info);

        match result {
            ConversionResult::Function(func) => {
                assert_eq!(func.simple_name, "process");
                assert!(func.qualified_name.contains("MyStruct"));
                assert!(func.qualified_name.contains("process"));
            }
            _ => panic!("Expected Function result"),
        }
    }

    #[test]
    fn test_convert_class() {
        let match_info = create_test_match(
            "java-definitions",
            vec![("CLASS_NAME", "MyService")],
            Some("MyService.java"),
        );

        let converter = MatchInfoConverter::for_language(Language::Java);
        let result = converter.convert(&match_info);

        match result {
            ConversionResult::Class(class) => {
                assert_eq!(class.simple_name, "MyService");
                assert!(class.qualified_name.contains("MyService"));
            }
            _ => panic!("Expected Class result"),
        }
    }

    #[test]
    fn test_convert_struct() {
        let match_info = create_test_match(
            "rust-definitions",
            vec![("STRUCT_NAME", "Config")],
            Some("config.rs"),
        );

        let converter = MatchInfoConverter::for_language(Language::Rust);
        let result = converter.convert(&match_info);

        match result {
            ConversionResult::Class(class) => {
                assert_eq!(class.simple_name, "Config");
            }
            _ => panic!("Expected Class result for struct"),
        }
    }

    #[test]
    fn test_convert_trait() {
        let match_info = create_test_match(
            "rust-definitions",
            vec![("TRAIT_NAME", "Parser")],
            Some("traits.rs"),
        );

        let converter = MatchInfoConverter::for_language(Language::Rust);
        let result = converter.convert(&match_info);

        match result {
            ConversionResult::Class(class) => {
                assert_eq!(class.simple_name, "Parser");
                assert!(class.is_abstract); // Traits are abstract
            }
            _ => panic!("Expected Class result for trait"),
        }
    }

    #[test]
    fn test_convert_async_function() {
        let match_info = create_test_match(
            "rust-definitions",
            vec![("ASYNC_FUNCTION_NAME", "fetch_data")],
            Some("api.rs"),
        );

        let converter = MatchInfoConverter::for_language(Language::Rust);
        let result = converter.convert(&match_info);

        match result {
            ConversionResult::Function(func) => {
                assert_eq!(func.simple_name, "fetch_data");
                assert!(func.is_async);
            }
            _ => panic!("Expected Function result"),
        }
    }

    #[test]
    fn test_convert_with_base_classes() {
        let match_info = create_test_match(
            "python-definitions",
            vec![
                ("CLASS_NAME", "MyHandler"),
                ("EXTENDS", "BaseHandler"),
            ],
            Some("handlers.py"),
        );

        let converter = MatchInfoConverter::for_language(Language::Python);
        let result = converter.convert(&match_info);

        match result {
            ConversionResult::Class(class) => {
                assert_eq!(class.simple_name, "MyHandler");
                assert!(class.base_classes.contains(&"BaseHandler".to_string()));
            }
            _ => panic!("Expected Class result"),
        }
    }

    #[test]
    fn test_convert_no_match() {
        let match_info = create_test_match(
            "some-rule",
            vec![("RANDOM_CAPTURE", "value")],
            Some("file.rs"),
        );

        let converter = MatchInfoConverter::new();
        let result = converter.convert(&match_info);

        assert!(matches!(result, ConversionResult::None));
    }

    #[test]
    fn test_parse_parameters_text() {
        let converter = MatchInfoConverter::new();

        let params = converter.parse_parameters_text("a: int, b: str, c");
        assert_eq!(params.len(), 3);
        assert_eq!(params[0].name, "a");
        assert_eq!(params[0].type_annotation, Some("int".to_string()));
        assert_eq!(params[1].name, "b");
        assert_eq!(params[1].type_annotation, Some("str".to_string()));
        assert_eq!(params[2].name, "c");
        assert_eq!(params[2].type_annotation, None);
    }

    #[test]
    fn test_parse_variadic_parameters() {
        let converter = MatchInfoConverter::new();

        let params = converter.parse_parameters_text("*args, **kwargs");
        assert_eq!(params.len(), 2);
        assert!(params[0].is_variadic);
        assert_eq!(params[0].name, "args");
        assert!(params[1].is_variadic);
        assert_eq!(params[1].name, "kwargs");
    }

    #[test]
    fn test_extract_functions_batch() {
        let matches = vec![
            create_test_match("rule", vec![("FUNCTION_NAME", "func1")], Some("a.rs")),
            create_test_match("rule", vec![("METHOD_NAME", "method1")], Some("b.rs")),
            create_test_match("rule", vec![("CLASS_NAME", "MyClass")], Some("c.rs")),
        ];

        let converter = MatchInfoConverter::for_language(Language::Rust);
        let functions = converter.extract_functions(&matches);

        assert_eq!(functions.len(), 2);
        assert!(functions.iter().any(|f| f.simple_name == "func1"));
        assert!(functions.iter().any(|f| f.simple_name == "method1"));
    }

    #[test]
    fn test_extract_classes_batch() {
        let matches = vec![
            create_test_match("rule", vec![("FUNCTION_NAME", "func1")], Some("a.rs")),
            create_test_match("rule", vec![("STRUCT_NAME", "MyStruct")], Some("b.rs")),
            create_test_match("rule", vec![("ENUM_NAME", "Status")], Some("c.rs")),
        ];

        let converter = MatchInfoConverter::for_language(Language::Rust);
        let classes = converter.extract_classes(&matches);

        assert_eq!(classes.len(), 2);
        assert!(classes.iter().any(|c| c.simple_name == "MyStruct"));
        assert!(classes.iter().any(|c| c.simple_name == "Status"));
    }

    #[test]
    fn test_convert_matches_for_language() {
        let matches = vec![
            create_test_match("rule", vec![("FUNCTION_NAME", "foo")], Some("a.py")),
            create_test_match("rule", vec![("CLASS_NAME", "Bar")], Some("b.py")),
        ];

        let (functions, classes) = convert_matches_for_language(&matches, Language::Python);

        assert_eq!(functions.len(), 1);
        assert_eq!(functions[0].simple_name, "foo");
        assert_eq!(classes.len(), 1);
        assert_eq!(classes[0].simple_name, "Bar");
    }

    #[test]
    fn test_conversion_result_helpers() {
        let func = FunctionDef {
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
        };

        let result = ConversionResult::Function(func.clone());
        assert!(result.has_definitions());

        let funcs = result.into_functions();
        assert_eq!(funcs.len(), 1);

        let none_result = ConversionResult::None;
        assert!(!none_result.has_definitions());
    }

    #[test]
    fn test_convert_with_interfaces() {
        // Java class with extends and implements
        let match_info = create_test_match(
            "java-definitions",
            vec![
                ("CLASS_NAME", "UserService"),
                ("EXTENDS", "BaseService"),
                ("IMPLEMENTS", "Serializable, Cloneable"),
            ],
            Some("UserService.java"),
        );

        let converter = MatchInfoConverter::for_language(Language::Java);
        let result = converter.convert(&match_info);

        match result {
            ConversionResult::Class(class) => {
                assert_eq!(class.simple_name, "UserService");
                // base_classes should only contain parent class
                assert!(class.base_classes.contains(&"BaseService".to_string()));
                assert!(!class.base_classes.contains(&"Serializable".to_string()));
                // interfaces should contain implemented interfaces
                assert!(class.interfaces.contains(&"Serializable".to_string()));
                assert!(class.interfaces.contains(&"Cloneable".to_string()));
            }
            _ => panic!("Expected Class result"),
        }
    }

    #[test]
    fn test_extract_interfaces_from_implements() {
        let match_info = create_test_match(
            "java-definitions",
            vec![
                ("CLASS_NAME", "MyClass"),
                ("IMPLEMENTS_INTERFACE", "Repository"),
            ],
            Some("MyClass.java"),
        );

        let converter = MatchInfoConverter::for_language(Language::Java);
        let result = converter.convert(&match_info);

        match result {
            ConversionResult::Class(class) => {
                assert!(class.interfaces.contains(&"Repository".to_string()));
                assert!(class.base_classes.is_empty());
            }
            _ => panic!("Expected Class result"),
        }
    }

    #[test]
    fn test_rust_impl_trait_goes_to_interfaces() {
        let match_info = create_test_match(
            "rust-definitions",
            vec![
                ("STRUCT_NAME", "Config"),
                ("IMPL_TRAIT", "Default"),
            ],
            Some("config.rs"),
        );

        let converter = MatchInfoConverter::for_language(Language::Rust);
        let result = converter.convert(&match_info);

        match result {
            ConversionResult::Class(class) => {
                assert_eq!(class.simple_name, "Config");
                // IMPL_TRAIT should go to interfaces (similar to implements)
                assert!(class.interfaces.contains(&"Default".to_string()));
                assert!(class.base_classes.is_empty());
            }
            _ => panic!("Expected Class result"),
        }
    }
}
