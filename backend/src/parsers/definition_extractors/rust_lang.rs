//! Rust-specific definition extraction.
//!
//! Handles extraction of:
//! - Functions
//! - Structs and enums
//! - Traits (like interfaces)
//! - Impl blocks (method implementations)
//! - Modules

use tree_sitter::Node;

use crate::parsers::ast_utils;
use crate::parsers::definition_extractors::common;
use crate::parsers::language_config::Language;
use crate::parsers::processor_traits::{ClassDef, Field, FunctionDef};
use std::path::PathBuf;

/// Tree-sitter query for Rust function definitions.
pub fn function_query() -> &'static str {
    r#"
    (function_item) @function
    "#
}

/// Tree-sitter query for Rust struct/enum/trait definitions.
pub fn class_query() -> &'static str {
    r#"
    (struct_item) @class
    (enum_item) @class
    (trait_item) @class
    (impl_item) @impl
    "#
}

/// Extract all functions from Rust AST.
///
/// Handles:
/// - Top-level functions
/// - Associated functions (in impl blocks)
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
    if node.kind() == "function_item" {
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

fn extract_function_def(node: Node, source: &[u8], file_path: &PathBuf) -> Option<FunctionDef> {
    // Extract function name
    let name_node = node.child_by_field_name("name")?;
    let simple_name = ast_utils::node_text(name_node, source)?.to_string();

    // Extract parameters
    let params_node = node.child_by_field_name("parameters")?;
    let parameters = common::extract_parameters(params_node, source, Language::Rust);

    // Extract return type
    let return_type = node
        .child_by_field_name("return_type")
        .and_then(|t| ast_utils::node_text(t, source))
        .map(|s| s.to_string());

    // Check for async function
    let is_async = is_async_function(&node, source);

    // Rust doesn't have generators in the traditional sense
    let is_generator = false;

    // Extract docstring (/// or //!)
    let docstring = extract_rust_docstring(&node, source);

    Some(FunctionDef {
        qualified_name: String::new(),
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

fn is_async_function(node: &Node, source: &[u8]) -> bool {
    for child in node.children(&mut node.walk()) {
        if child.kind() == "async" {
            return true;
        }
    }

    // Check node text for "async fn"
    if let Some(text) = ast_utils::node_text(*node, source) {
        if text.starts_with("async fn") || text.starts_with("pub async fn") {
            return true;
        }
    }

    false
}

fn extract_rust_docstring(_node: &Node, _source: &[u8]) -> Option<String> {
    // TODO: Implement Rust doc comment extraction (///, //!)
    // This requires looking at comments before the node, which isn't
    // straightforward with Tree-sitter's API
    None
}

/// Extract all structs/enums/traits from Rust AST.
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
        "struct_item" | "enum_item" | "trait_item"
    )
}

fn extract_class_def(node: Node, source: &[u8], file_path: &PathBuf) -> Option<ClassDef> {
    // Extract struct/enum/trait name
    let name_node = node.child_by_field_name("name")?;
    let simple_name = ast_utils::node_text(name_node, source)?.to_string();

    // Extract trait bounds (for structs/enums implementing traits)
    let base_classes = extract_trait_implementations(node, source);

    // Extract fields (for structs)
    let fields = extract_struct_fields(node, source);

    // Extract docstring
    let docstring = extract_rust_docstring(&node, source);

    // Traits are abstract by definition
    let is_abstract = node.kind() == "trait_item";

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

/// Extract trait implementations from impl blocks.
///
/// Note: This is tricky because trait implementations are in separate
/// `impl Trait for Type` blocks, not in the type definition itself.
fn extract_trait_implementations(_node: Node, _source: &[u8]) -> Vec<String> {
    // TODO: This requires cross-referencing impl blocks, which is better
    // handled at the processor level
    Vec::new()
}

/// Extract struct fields.
fn extract_struct_fields(node: Node, source: &[u8]) -> Vec<Field> {
    let mut fields = Vec::new();

    // Only structs have fields
    if node.kind() != "struct_item" {
        return fields;
    }

    let body_node = match node.child_by_field_name("body") {
        Some(body) => body,
        None => return fields,
    };

    for child in body_node.named_children(&mut body_node.walk()) {
        if child.kind() == "field_declaration" {
            if let Some(name_node) = child.child_by_field_name("name") {
                if let Some(field_name) = ast_utils::node_text(name_node, source) {
                    let type_annotation = child
                        .child_by_field_name("type")
                        .and_then(|t| ast_utils::node_text(t, source))
                        .map(|s| s.to_string());

                    // Check visibility (pub)
                    let is_public = has_pub_modifier(&child, source);

                    fields.push(Field {
                        name: field_name.to_string(),
                        type_annotation,
                        is_static: false, // Rust doesn't have static fields in structs
                        is_final: !is_public, // Private by default is kind of "final"
                    });
                }
            }
        }
    }

    fields
}

fn has_pub_modifier(node: &Node, source: &[u8]) -> bool {
    for child in node.children(&mut node.walk()) {
        if child.kind() == "visibility_modifier" {
            if let Some(text) = ast_utils::node_text(child, source) {
                if text.contains("pub") {
                    return true;
                }
            }
        }
    }
    false
}

/// Check if a function is inside an impl block (making it a method).
pub fn is_method(node: Node) -> bool {
    let mut current = node;
    while let Some(parent) = current.parent() {
        if parent.kind() == "impl_item" {
            return true;
        }
        current = parent;
    }
    false
}

/// Extract the target type of an impl block.
///
/// Example: `impl Foo for Bar` -> "Bar"
/// Example: `impl Foo` -> "Foo"
pub fn extract_impl_target(node: Node, source: &[u8]) -> Option<String> {
    if node.kind() != "impl_item" {
        return None;
    }

    // Check for trait implementation: impl Trait for Type
    if let Some(_trait_node) = node.child_by_field_name("trait") {
        // This is a trait implementation, get the type
        if let Some(type_node) = node.child_by_field_name("type") {
            return ast_utils::node_text(type_node, source).map(|s| s.to_string());
        }
    }

    // Regular impl: impl Type
    if let Some(type_node) = node.child_by_field_name("type") {
        return ast_utils::node_text(type_node, source).map(|s| s.to_string());
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_function_query() {
        let query = function_query();
        assert!(query.contains("function_item"));
    }

    #[test]
    fn test_class_query() {
        let query = class_query();
        assert!(query.contains("struct_item"));
        assert!(query.contains("trait_item"));
    }
}

/// Extract all methods from Rust impl blocks.
///
/// TODO: Implement full Rust method extraction.
/// For now, returns empty vector - will be implemented when needed.
pub fn extract_methods(_root: Node, _source: &[u8], _file_path: &PathBuf) -> Vec<FunctionDef> {
    Vec::new()
}
