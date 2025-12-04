//! Java-specific definition extraction.
//!
//! Handles extraction of:
//! - Methods with overloading support (include types in QN)
//! - Classes and abstract classes
//! - Interfaces
//! - Enums
//! - Annotations
//! - Generic types

use tree_sitter::Node;

use crate::parsers::ast_utils;
use crate::parsers::definition_extractors::common;
use crate::parsers::language_config::Language;
use crate::parsers::processor_traits::{ClassDef, Field, FunctionDef};
use std::path::PathBuf;

/// Tree-sitter query for Java method definitions.
pub fn function_query() -> &'static str {
    r#"
    (method_declaration) @function
    (constructor_declaration) @function
    "#
}

/// Tree-sitter query for Java class/interface/enum definitions.
pub fn class_query() -> &'static str {
    r#"
    (class_declaration) @class
    (interface_declaration) @interface
    (enum_declaration) @enum
    "#
}

/// Extract all methods from Java AST.
///
/// Handles:
/// - Method declarations with overloading
/// - Constructors
/// - Generic methods
/// - Annotations
pub fn extract_functions(root: Node, source: &[u8], file_path: &PathBuf) -> Vec<FunctionDef> {
    let mut functions = Vec::new();

    let mut cursor = root.walk();
    traverse_functions(root, source, file_path, &mut cursor, &mut functions);

    functions
}

fn traverse_functions(
    node: Node,
    source: &[u8],
    file_path: &PathBuf,
    cursor: &mut tree_sitter::TreeCursor,
    functions: &mut Vec<FunctionDef>,
) {
    if is_function_node(&node) {
        if let Some(func_def) = extract_function_def(node, source, file_path) {
            functions.push(func_def);
        }
    }

    if cursor.goto_first_child() {
        loop {
            let child = cursor.node();
            traverse_functions(child, source, file_path, cursor, functions);

            if !cursor.goto_next_sibling() {
                break;
            }
        }
        cursor.goto_parent();
    }
}

fn is_function_node(node: &Node) -> bool {
    matches!(
        node.kind(),
        "method_declaration" | "constructor_declaration"
    )
}

fn extract_function_def(node: Node, source: &[u8], file_path: &PathBuf) -> Option<FunctionDef> {
    // Extract method name
    let name_node = node.child_by_field_name("name")?;
    let simple_name = ast_utils::node_text(name_node, source)?.to_string();

    // Extract parameters
    let params_node = node.child_by_field_name("parameters")?;
    let parameters = common::extract_parameters(params_node, source, Language::Java);

    // Extract return type
    let return_type = node
        .child_by_field_name("type")
        .and_then(|t| ast_utils::node_text(t, source))
        .map(|s| s.to_string());

    // Extract docstring (Javadoc)
    let docstring = common::extract_docstring(node, source, Language::Java);

    // Java methods are not async or generators
    let is_async = false;
    let is_generator = false;

    Some(FunctionDef {
        qualified_name: String::new(), // Will be built by processor
        simple_name,
        file_path: file_path.clone(),
        start_line: node.start_position().row + 1,
        end_line: node.end_position().row + 1,
        parameters,
        return_type,
        is_async,
        is_generator,
        docstring,
    })
}

/// Extract all classes/interfaces/enums from Java AST.
pub fn extract_classes(root: Node, source: &[u8], file_path: &PathBuf) -> Vec<ClassDef> {
    let mut classes = Vec::new();

    let mut cursor = root.walk();
    traverse_classes(root, source, file_path, &mut cursor, &mut classes);

    classes
}

fn traverse_classes(
    node: Node,
    source: &[u8],
    file_path: &PathBuf,
    cursor: &mut tree_sitter::TreeCursor,
    classes: &mut Vec<ClassDef>,
) {
    if is_class_node(&node) {
        if let Some(class_def) = extract_class_def(node, source, file_path) {
            classes.push(class_def);
        }
    }

    if cursor.goto_first_child() {
        loop {
            let child = cursor.node();
            traverse_classes(child, source, file_path, cursor, classes);

            if !cursor.goto_next_sibling() {
                break;
            }
        }
        cursor.goto_parent();
    }
}

fn is_class_node(node: &Node) -> bool {
    matches!(
        node.kind(),
        "class_declaration" | "interface_declaration" | "enum_declaration"
    )
}

fn extract_class_def(node: Node, source: &[u8], file_path: &PathBuf) -> Option<ClassDef> {
    // Extract class/interface/enum name
    let name_node = node.child_by_field_name("name")?;
    let simple_name = ast_utils::node_text(name_node, source)?.to_string();

    // Extract base classes (extends/implements)
    let base_classes = extract_base_classes(node, source);

    // Extract fields
    let fields = extract_class_fields(node, source);

    // Extract docstring (Javadoc)
    let docstring = common::extract_docstring(node, source, Language::Java);

    // Check if abstract
    let is_abstract = is_abstract_class(&node, source);

    Some(ClassDef {
        qualified_name: String::new(),
        simple_name,
        file_path: file_path.clone(),
        start_line: node.start_position().row + 1,
        end_line: node.end_position().row + 1,
        base_classes,
        methods: Vec::new(),
        fields,
        is_abstract,
        docstring,
    })
}

/// Extract base classes from extends/implements clauses.
///
/// Example:
/// - `class Dog extends Animal` -> ["Animal"]
/// - `class Task implements Runnable, Serializable` -> ["Runnable", "Serializable"]
fn extract_base_classes(node: Node, source: &[u8]) -> Vec<String> {
    let mut bases = Vec::new();

    // Extract superclass (extends clause)
    if let Some(superclass_node) = node.child_by_field_name("superclass") {
        if let Some(super_name) = ast_utils::node_text(superclass_node, source) {
            bases.push(super_name.to_string());
        }
    }

    // Extract interfaces (implements clause)
    if let Some(interfaces_node) = node.child_by_field_name("interfaces") {
        for child in interfaces_node.named_children(&mut interfaces_node.walk()) {
            if child.kind() == "type_identifier" {
                if let Some(interface_name) = ast_utils::node_text(child, source) {
                    bases.push(interface_name.to_string());
                }
            }
        }
    }

    // For interfaces, extract super interfaces (extends clause for interfaces)
    if node.kind() == "interface_declaration" {
        if let Some(extends_node) = node.child_by_field_name("extends") {
            for child in extends_node.named_children(&mut extends_node.walk()) {
                if child.kind() == "type_identifier" {
                    if let Some(super_interface) = ast_utils::node_text(child, source) {
                        bases.push(super_interface.to_string());
                    }
                }
            }
        }
    }

    bases
}

/// Extract class fields (member variables).
fn extract_class_fields(node: Node, source: &[u8]) -> Vec<Field> {
    let mut fields = Vec::new();

    let body_node = match node.child_by_field_name("body") {
        Some(body) => body,
        None => return fields,
    };

    for child in body_node.named_children(&mut body_node.walk()) {
        if child.kind() == "field_declaration" {
            // Extract type
            let type_annotation = child
                .child_by_field_name("type")
                .and_then(|t| ast_utils::node_text(t, source))
                .map(|s| s.to_string());

            // Extract declarator (field name and value)
            for declarator in child.named_children(&mut child.walk()) {
                if declarator.kind() == "variable_declarator" {
                    if let Some(name_node) = declarator.child_by_field_name("name") {
                        if let Some(field_name) = ast_utils::node_text(name_node, source) {
                            let is_static = has_static_modifier(&child, source);
                            let is_final = has_final_modifier(&child, source);

                            fields.push(Field {
                                name: field_name.to_string(),
                                type_annotation: type_annotation.clone(),
                                is_static,
                                is_final,
                            });
                        }
                    }
                }
            }
        }
    }

    fields
}

fn has_static_modifier(node: &Node, source: &[u8]) -> bool {
    for child in node.children(&mut node.walk()) {
        if child.kind() == "modifiers" {
            if let Some(text) = ast_utils::node_text(child, source) {
                if text.contains("static") {
                    return true;
                }
            }
        }
    }
    false
}

fn has_final_modifier(node: &Node, source: &[u8]) -> bool {
    for child in node.children(&mut node.walk()) {
        if child.kind() == "modifiers" {
            if let Some(text) = ast_utils::node_text(child, source) {
                if text.contains("final") {
                    return true;
                }
            }
        }
    }
    false
}

fn is_abstract_class(node: &Node, source: &[u8]) -> bool {
    // Interfaces are inherently abstract
    if node.kind() == "interface_declaration" {
        return true;
    }

    // Check for abstract modifier on class
    for child in node.children(&mut node.walk()) {
        if child.kind() == "modifiers" {
            if let Some(text) = ast_utils::node_text(child, source) {
                if text.contains("abstract") {
                    return true;
                }
            }
        }
    }

    false
}

/// Check if a method node is inside a class.
pub fn is_method(node: Node) -> bool {
    let mut current = node;
    while let Some(parent) = current.parent() {
        if matches!(
            parent.kind(),
            "class_declaration" | "interface_declaration" | "enum_declaration"
        ) {
            return true;
        }
        current = parent;
    }
    false
}

/// Build method signature for overloading support.
///
/// Example: `void foo(int a, String b)` -> "foo(int,String)"
pub fn build_method_signature(name: &str, parameters: &[crate::parsers::processor_traits::Parameter]) -> String {
    let param_types: Vec<String> = parameters
        .iter()
        .filter_map(|p| p.type_annotation.clone())
        .collect();

    if param_types.is_empty() {
        name.to_string()
    } else {
        format!("{}({})", name, param_types.join(","))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_function_query() {
        let query = function_query();
        assert!(query.contains("method_declaration"));
        assert!(query.contains("constructor_declaration"));
    }

    #[test]
    fn test_class_query() {
        let query = class_query();
        assert!(query.contains("class_declaration"));
        assert!(query.contains("interface_declaration"));
    }

    #[test]
    fn test_build_method_signature() {
        use crate::parsers::processor_traits::Parameter;

        let params = vec![
            Parameter {
                name: "a".to_string(),
                type_annotation: Some("int".to_string()),
                default_value: None,
                is_variadic: false,
            },
            Parameter {
                name: "b".to_string(),
                type_annotation: Some("String".to_string()),
                default_value: None,
                is_variadic: false,
            },
        ];

        let signature = build_method_signature("foo", &params);
        assert_eq!(signature, "foo(int,String)");
    }
}

/// Extract all methods from Java classes.
///
/// Finds all method_declaration and constructor_declaration nodes
/// that are children of class_declaration, interface_declaration, or enum_declaration.
pub fn extract_methods(root: Node, source: &[u8], file_path: &PathBuf) -> Vec<FunctionDef> {
    let mut methods = Vec::new();
    let mut cursor = root.walk();
    traverse_methods(root, source, file_path, &mut cursor, &mut methods);
    methods
}

/// Recursively traverse AST to find all methods.
fn traverse_methods(
    node: Node,
    source: &[u8],
    file_path: &PathBuf,
    cursor: &mut tree_sitter::TreeCursor,
    methods: &mut Vec<FunctionDef>,
) {
    traverse_methods_with_scope(node, source, file_path, cursor, methods, &Vec::new());
}

/// Recursively traverse to find methods with class scope tracking.
fn traverse_methods_with_scope(
    node: Node,
    source: &[u8],
    file_path: &PathBuf,
    cursor: &mut tree_sitter::TreeCursor,
    methods: &mut Vec<FunctionDef>,
    parent_scope: &Vec<String>,
) {
    // If this is a class/interface/enum, track its name and recurse into body
    if is_class_node(&node) {
        if let Some(name_node) = node.child_by_field_name("name") {
            if let Some(class_name) = ast_utils::node_text(name_node, source) {
                let mut new_scope = parent_scope.clone();
                new_scope.push(class_name.to_string());

                // Recurse into class body to find methods
                if cursor.goto_first_child() {
                    loop {
                        let child = cursor.node();
                        traverse_methods_with_scope(child, source, file_path, cursor, methods, &new_scope);
                        if !cursor.goto_next_sibling() {
                            break;
                        }
                    }
                    cursor.goto_parent();
                }
                return; // Already recursed
            }
        }
    }

    // If this is a method inside a class, extract it
    if is_function_node(&node) && !parent_scope.is_empty() {
        // Check if parent is a class body
        let is_method = node.parent().map_or(false, |p| {
            p.kind() == "class_body" || p.kind() == "interface_body" || p.kind() == "enum_body"
        });

        if is_method {
            if let Some(mut method_def) = extract_function_def(node, source, file_path) {
                // Store parent class scope in qualified_name field
                method_def.qualified_name = parent_scope.join(".");
                methods.push(method_def);
            }
        }
    }

    // Recurse into children
    if !is_class_node(&node) {  // Don't re-traverse classes
        if cursor.goto_first_child() {
            loop {
                let child = cursor.node();
                traverse_methods_with_scope(child, source, file_path, cursor, methods, parent_scope);
                if !cursor.goto_next_sibling() {
                    break;
                }
            }
            cursor.goto_parent();
        }
    }
}
