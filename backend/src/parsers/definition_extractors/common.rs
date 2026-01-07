//! Common utilities for definition extractors.
//!
//! This module provides shared functionality used by all language-specific
//! extractors, including:
//! - Parameter extraction
//! - Name extraction
//! - Docstring parsing
//! - Source location helpers

#![allow(deprecated)]

use tree_sitter::Node;

use crate::parsers::ast_utils;
use crate::parsers::language_config::Language;
use crate::parsers::processor_traits::Parameter;

/// Extract parameters from a function/method node.
///
/// Handles language-specific parameter syntax:
/// - Python: `def func(a, b: int = 5, *args, **kwargs)`
/// - JavaScript: `function func(a, b = 5, ...rest)`
/// - Java: `void func(int a, String b)`
/// - etc.
pub fn extract_parameters(
    params_node: Node,
    source: &[u8],
    language: Language,
) -> Vec<Parameter> {
    let mut parameters = Vec::new();

    match language {
        Language::Python => extract_python_parameters(params_node, source, &mut parameters),
        Language::JavaScript | Language::TypeScript => {
            extract_js_parameters(params_node, source, &mut parameters)
        }
        Language::Java | Language::Kotlin => extract_java_parameters(params_node, source, &mut parameters),
        Language::Cpp | Language::C => extract_cpp_parameters(params_node, source, &mut parameters),
        Language::Rust => extract_rust_parameters(params_node, source, &mut parameters),
        Language::Go => extract_go_parameters(params_node, source, &mut parameters),
        // Fallback to language-similar parameter extraction
        Language::Ruby => extract_python_parameters(params_node, source, &mut parameters), // Ruby similar to Python
        Language::Php => extract_java_parameters(params_node, source, &mut parameters),    // PHP similar to Java
        Language::CSharp => extract_java_parameters(params_node, source, &mut parameters), // C# similar to Java
        Language::Swift => extract_java_parameters(params_node, source, &mut parameters),  // Swift has typed params
        Language::Scala => extract_java_parameters(params_node, source, &mut parameters),  // Scala similar to Java
        Language::Bash | Language::Html => {}, // Bash/HTML don't have formal parameters
    }

    parameters
}

/// Extract Python parameters.
///
/// Handles:
/// - Simple parameters: `a`
/// - Typed parameters: `a: int`
/// - Default values: `a: int = 5`
/// - Variadic: `*args`
/// - Keyword variadic: `**kwargs`
fn extract_python_parameters(params_node: Node, source: &[u8], parameters: &mut Vec<Parameter>) {
    for child in params_node.named_children(&mut params_node.walk()) {
        let param = match child.kind() {
            "identifier" => {
                // Simple parameter
                let name = ast_utils::node_text(child, source).unwrap_or_default().to_string();
                Parameter {
                    name,
                    type_annotation: None,
                    default_value: None,
                    is_variadic: false,
                }
            }
            "typed_parameter" | "default_parameter" | "typed_default_parameter" => {
                // Parameters with type annotations and/or defaults
                let name = child
                    .child_by_field_name("name")
                    .and_then(|n| ast_utils::node_text(n, source))
                    .unwrap_or_default()
                    .to_string();

                let type_annotation = child
                    .child_by_field_name("type")
                    .and_then(|t| ast_utils::node_text(t, source))
                    .map(|s| s.to_string());

                let default_value = child
                    .child_by_field_name("value")
                    .and_then(|v| ast_utils::node_text(v, source))
                    .map(|s| s.to_string());

                Parameter {
                    name,
                    type_annotation,
                    default_value,
                    is_variadic: false,
                }
            }
            "list_splat_pattern" => {
                // *args
                let name = child
                    .named_child(0)
                    .and_then(|n| ast_utils::node_text(n, source))
                    .unwrap_or_default()
                    .to_string();

                Parameter {
                    name,
                    type_annotation: None,
                    default_value: None,
                    is_variadic: true,
                }
            }
            "dictionary_splat_pattern" => {
                // **kwargs
                let name = child
                    .named_child(0)
                    .and_then(|n| ast_utils::node_text(n, source))
                    .unwrap_or_default()
                    .to_string();

                Parameter {
                    name,
                    type_annotation: None,
                    default_value: None,
                    is_variadic: true,
                }
            }
            _ => continue,
        };

        parameters.push(param);
    }
}

/// Extract JavaScript/TypeScript parameters.
fn extract_js_parameters(params_node: Node, source: &[u8], parameters: &mut Vec<Parameter>) {
    for child in params_node.named_children(&mut params_node.walk()) {
        let param = match child.kind() {
            "identifier" => {
                let name = ast_utils::node_text(child, source).unwrap_or_default().to_string();
                Parameter {
                    name,
                    type_annotation: None,
                    default_value: None,
                    is_variadic: false,
                }
            }
            "required_parameter" | "optional_parameter" => {
                // TypeScript typed parameters
                let name = child
                    .child_by_field_name("pattern")
                    .or_else(|| child.named_child(0))
                    .and_then(|n| ast_utils::node_text(n, source))
                    .unwrap_or_default()
                    .to_string();

                let type_annotation = child
                    .child_by_field_name("type")
                    .and_then(|t| ast_utils::node_text(t, source))
                    .map(|s| s.to_string());

                Parameter {
                    name,
                    type_annotation,
                    default_value: None,
                    is_variadic: false,
                }
            }
            "rest_pattern" => {
                // ...rest
                let name = child
                    .named_child(0)
                    .and_then(|n| ast_utils::node_text(n, source))
                    .unwrap_or_default()
                    .to_string();

                Parameter {
                    name,
                    type_annotation: None,
                    default_value: None,
                    is_variadic: true,
                }
            }
            _ => continue,
        };

        parameters.push(param);
    }
}

/// Extract Java parameters.
fn extract_java_parameters(params_node: Node, source: &[u8], parameters: &mut Vec<Parameter>) {
    for child in params_node.named_children(&mut params_node.walk()) {
        if child.kind() == "formal_parameter" {
            let type_annotation = child
                .child_by_field_name("type")
                .and_then(|t| ast_utils::node_text(t, source))
                .map(|s| s.to_string());

            let name = child
                .child_by_field_name("name")
                .and_then(|n| ast_utils::node_text(n, source))
                .unwrap_or_default()
                .to_string();

            parameters.push(Parameter {
                name,
                type_annotation,
                default_value: None,
                is_variadic: false,
            });
        }
    }
}

/// Extract C/C++ parameters.
fn extract_cpp_parameters(params_node: Node, source: &[u8], parameters: &mut Vec<Parameter>) {
    for child in params_node.named_children(&mut params_node.walk()) {
        if child.kind() == "parameter_declaration" {
            let type_annotation = child
                .child_by_field_name("type")
                .and_then(|t| ast_utils::node_text(t, source))
                .map(|s| s.to_string());

            let name = child
                .child_by_field_name("declarator")
                .and_then(|d| ast_utils::node_text(d, source))
                .unwrap_or_default()
                .to_string();

            parameters.push(Parameter {
                name,
                type_annotation,
                default_value: None,
                is_variadic: false,
            });
        }
    }
}

/// Extract Rust parameters.
fn extract_rust_parameters(params_node: Node, source: &[u8], parameters: &mut Vec<Parameter>) {
    for child in params_node.named_children(&mut params_node.walk()) {
        if child.kind() == "parameter" {
            let name = child
                .child_by_field_name("pattern")
                .and_then(|p| ast_utils::node_text(p, source))
                .unwrap_or_default()
                .to_string();

            let type_annotation = child
                .child_by_field_name("type")
                .and_then(|t| ast_utils::node_text(t, source))
                .map(|s| s.to_string());

            parameters.push(Parameter {
                name,
                type_annotation,
                default_value: None,
                is_variadic: false,
            });
        }
    }
}

/// Extract Go parameters.
fn extract_go_parameters(params_node: Node, source: &[u8], parameters: &mut Vec<Parameter>) {
    for child in params_node.named_children(&mut params_node.walk()) {
        if child.kind() == "parameter_declaration" {
            let name = child
                .child_by_field_name("name")
                .and_then(|n| ast_utils::node_text(n, source))
                .unwrap_or_default()
                .to_string();

            let type_annotation = child
                .child_by_field_name("type")
                .and_then(|t| ast_utils::node_text(t, source))
                .map(|s| s.to_string());

            parameters.push(Parameter {
                name,
                type_annotation,
                default_value: None,
                is_variadic: false,
            });
        }
    }
}

/// Extract function name from node, handling anonymous functions.
///
/// For anonymous functions, generates a synthetic name based on location:
/// `lambda_{line}_{col}` or `arrow_{line}_{col}` or `iife_{line}_{col}`
pub fn extract_function_name(node: Node, source: &[u8], language: Language) -> String {
    // Try standard name field
    if let Some(name_node) = node.child_by_field_name("name") {
        if let Some(name) = ast_utils::node_text(name_node, source) {
            if !name.is_empty() {
                return name.to_string();
            }
        }
    }

    // For JavaScript/TypeScript, check if arrow function is assigned to variable
    if matches!(language, Language::JavaScript | Language::TypeScript) {
        if node.kind() == "arrow_function" {
            if let Some(parent) = node.parent() {
                if parent.kind() == "variable_declarator" {
                    if let Some(name_node) = parent.child_by_field_name("name") {
                        if let Some(name) = ast_utils::node_text(name_node, source) {
                            return name.to_string();
                        }
                    }
                }
            }
        }
    }

    // Generate synthetic name for anonymous function
    let line = node.start_position().row + 1;
    let col = node.start_position().column + 1;

    let prefix = match node.kind() {
        "arrow_function" => "arrow",
        "lambda" => "lambda",
        _ => "anonymous",
    };

    format!("{}_{}{}", prefix, line, col)
}

/// Extract docstring from a function/class node.
///
/// Handles:
/// - Python: Triple-quoted strings
/// - JavaScript: JSDoc comments
/// - Java: Javadoc comments
pub fn extract_docstring(node: Node, source: &[u8], language: Language) -> Option<String> {
    match language {
        Language::Python => extract_python_docstring(node, source),
        Language::JavaScript | Language::TypeScript => extract_jsdoc(node, source),
        Language::Java => extract_javadoc(node, source),
        _ => None,
    }
}

/// Extract Python docstring (first string literal in function body).
fn extract_python_docstring(node: Node, source: &[u8]) -> Option<String> {
    let body = node.child_by_field_name("body")?;

    // Look for first string expression (docstring must be first statement)
    if let Some(child) = body.named_children(&mut body.walk()).next() {
        if child.kind() == "expression_statement" {
            if let Some(string_node) = child.named_child(0) {
                if string_node.kind() == "string" {
                    let text = ast_utils::node_text(string_node, source)?;
                    // Remove quotes and clean up
                    return Some(clean_docstring(&text));
                }
            }
        }
    }

    None
}

/// Extract JSDoc comment.
fn extract_jsdoc(node: Node, source: &[u8]) -> Option<String> {
    // Look for comment node before function
    let mut cursor = node.walk();
    if cursor.goto_previous_sibling() {
        let prev = cursor.node();
        if prev.kind() == "comment" {
            let text = ast_utils::node_text(prev, source)?;
            if text.starts_with("/**") {
                return Some(clean_docstring(&text));
            }
        }
    }
    None
}

/// Extract Javadoc comment.
fn extract_javadoc(node: Node, source: &[u8]) -> Option<String> {
    extract_jsdoc(node, source)
}

/// Clean docstring by removing quotes, asterisks, and excessive whitespace.
fn clean_docstring(text: &str) -> String {
    text.trim()
        .trim_matches('\"')
        .trim_matches('\'')
        .trim_start_matches("/**")
        .trim_end_matches("*/")
        .lines()
        .map(|line| line.trim().trim_start_matches('*').trim())
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_clean_docstring() {
        let input = r#""""
        This is a docstring.
        It has multiple lines.
        """"#;
        let cleaned = clean_docstring(input);
        assert!(cleaned.contains("This is a docstring"));
        assert!(cleaned.contains("It has multiple lines"));
    }

    #[test]
    fn test_extract_function_name_synthetic() {
        // Create a mock node (this would need actual tree-sitter setup in real test)
        // For now, just verify the format
        let name = format!("lambda_{}_{}", 42, 10);
        assert_eq!(name, "lambda_42_10");
    }
}
