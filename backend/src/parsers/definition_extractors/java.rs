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
    // In Java, only extract functions that are NOT inside a class/interface/enum.
    // Since Java requires all methods to be inside classes, this effectively means
    // we only extract static methods at the top level (rare in standard Java).
    //
    // Methods inside classes are handled by extract_methods() and become Method nodes.
    if is_function_node(&node) {
        // Check if this is inside a class body - if so, it's a method, not a function
        let is_inside_class = node.parent().map_or(false, |p| {
            matches!(p.kind(), "class_body" | "interface_body" | "enum_body" | "enum_body_declarations")
        });

        if !is_inside_class {
            if let Some(func_def) = extract_function_def(node, source, file_path) {
                functions.push(func_def);
            }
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
    traverse_classes_with_scope(node, source, file_path, cursor, classes, &Vec::new());
}

/// Recursively traverse AST with scope tracking for nested classes.
fn traverse_classes_with_scope(
    node: Node,
    source: &[u8],
    file_path: &PathBuf,
    cursor: &mut tree_sitter::TreeCursor,
    classes: &mut Vec<ClassDef>,
    parent_scope: &Vec<String>,
) {
    if is_class_node(&node) {
        if let Some(mut class_def) = extract_class_def(node, source, file_path) {
            // Build qualified name with parent scope for nested classes
            if !parent_scope.is_empty() {
                class_def.qualified_name = parent_scope.join(".");
            }
            classes.push(class_def);
        }

        // Build new scope for nested classes
        if let Some(name_node) = node.child_by_field_name("name") {
            if let Some(class_name) = ast_utils::node_text(name_node, source) {
                let mut new_scope = parent_scope.clone();
                new_scope.push(class_name.to_string());

                // Recurse into class body to find nested classes
                if cursor.goto_first_child() {
                    loop {
                        let child = cursor.node();
                        traverse_classes_with_scope(child, source, file_path, cursor, classes, &new_scope);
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

    // Recurse into children
    if cursor.goto_first_child() {
        loop {
            let child = cursor.node();
            traverse_classes_with_scope(child, source, file_path, cursor, classes, parent_scope);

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

    // Extract annotations (e.g., @Repository, @Service, @Entity)
    let annotations = extract_annotations(node, source);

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
        annotations,
    })
}

/// Extract annotations from a class/interface/enum declaration.
///
/// Example:
/// - `@Repository public class ProductDao` -> ["Repository"]
/// - `@Service @Transactional public class UserService` -> ["Service", "Transactional"]
/// - `@Entity @Table(name="users") public class User` -> ["Entity", "Table"]
fn extract_annotations(node: Node, source: &[u8]) -> Vec<String> {
    let mut annotations = Vec::new();

    // In Java AST, annotations are in the "modifiers" child node (not a named field)
    // They can be "marker_annotation" (@Name) or "annotation" (@Name(args))
    for child in node.children(&mut node.walk()) {
        if child.kind() == "modifiers" {
            // Found the modifiers node, now iterate its children for annotations
            for mod_child in child.children(&mut child.walk()) {
                match mod_child.kind() {
                    "marker_annotation" | "annotation" => {
                        if let Some(name) = extract_annotation_name(&mod_child, source) {
                            annotations.push(name);
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    annotations
}

/// Extract the name from an annotation node.
///
/// Handles:
/// - Marker annotations: `@Repository` -> "Repository"
/// - Single-element annotations: `@Table("users")` -> "Table"
/// - Normal annotations: `@Column(name="id", nullable=false)` -> "Column"
fn extract_annotation_name(annotation_node: &Node, source: &[u8]) -> Option<String> {
    // Use children() to get all children including the identifier
    for child in annotation_node.children(&mut annotation_node.walk()) {
        match child.kind() {
            "identifier" => {
                return ast_utils::node_text(child, source).map(|s| s.to_string());
            }
            "scoped_identifier" => {
                // For fully qualified annotations like @javax.persistence.Entity
                // Return just the simple name (last part)
                if let Some(text) = ast_utils::node_text(child, source) {
                    let parts: Vec<&str> = text.split('.').collect();
                    return Some(parts.last().unwrap_or(&text).to_string());
                }
            }
            _ => {}
        }
    }

    // Fallback: try to parse the "@Name" part from full text
    if let Some(text) = ast_utils::node_text(*annotation_node, source) {
        // Remove @ and any arguments
        let name = text.trim_start_matches('@');
        if let Some(paren_idx) = name.find('(') {
            return Some(name[..paren_idx].to_string());
        }
        return Some(name.to_string());
    }

    None
}

/// Extract the actual type name from a node that may wrap a type.
///
/// Handles nodes like "superclass" which contain the extends keyword and actual type,
/// or nodes that are directly type identifiers.
fn extract_type_from_node(node: &Node, source: &[u8]) -> Option<String> {
    // Check if this node is directly a type
    match node.kind() {
        "type_identifier" | "generic_type" | "scoped_type_identifier" => {
            return ast_utils::node_text(*node, source).map(|s| s.to_string());
        }
        _ => {}
    }

    // Search children for the actual type node
    for child in node.named_children(&mut node.walk()) {
        match child.kind() {
            "type_identifier" | "generic_type" | "scoped_type_identifier" => {
                return ast_utils::node_text(child, source).map(|s| s.to_string());
            }
            _ => {}
        }
    }

    None
}

/// Extract base classes from extends/implements clauses.
///
/// Example:
/// - `class Dog extends Animal` -> ["Animal"]
/// - `class Task implements Runnable, Serializable` -> ["Runnable", "Serializable"]
/// - `class Task implements Comparable<Task>` -> ["Comparable<Task>"]
/// - `interface Repo extends JpaRepository<User, Long>` -> ["JpaRepository<User, Long>"]
fn extract_base_classes(node: Node, source: &[u8]) -> Vec<String> {
    let mut bases = Vec::new();

    // Extract superclass (extends clause for classes)
    // The superclass field contains a "superclass" node which wraps the type
    // We need to extract the actual type identifier from inside it
    if let Some(superclass_node) = node.child_by_field_name("superclass") {
        // Try to find the actual type inside the superclass node
        // It could be type_identifier, generic_type, or scoped_type_identifier
        let type_name = extract_type_from_node(&superclass_node, source);
        if let Some(name) = type_name {
            bases.push(name);
        }
    }

    // Extract interfaces (implements clause for classes)
    if let Some(interfaces_node) = node.child_by_field_name("interfaces") {
        extract_type_list(&interfaces_node, source, &mut bases);
    }

    // For interfaces, extract super interfaces (extends clause)
    // In tree-sitter Java, interface extends uses "extends_interfaces" node
    if node.kind() == "interface_declaration" {
        for child in node.children(&mut node.walk()) {
            // extends_interfaces contains the extends keyword and type_list
            if child.kind() == "extends_interfaces" {
                extract_type_list(&child, source, &mut bases);
            }
        }
    }

    bases
}

/// Extract type names from a type list or super_interfaces node.
///
/// Handles:
/// - Simple types: `Runnable` -> "Runnable"
/// - Generic types: `Comparable<T>` -> "Comparable<T>"
/// - Fully qualified: `java.io.Serializable` -> "java.io.Serializable"
/// - Type lists: `type_list` containing multiple types
/// - Super interfaces: `super_interfaces` containing `type_list`
fn extract_type_list(list_node: &Node, source: &[u8], bases: &mut Vec<String>) {
    for child in list_node.named_children(&mut list_node.walk()) {
        match child.kind() {
            // The type_list node contains the actual types - recurse into it
            "type_list" => {
                extract_type_list(&child, source, bases);
            }
            // Simple type identifier
            "type_identifier" => {
                if let Some(name) = ast_utils::node_text(child, source) {
                    bases.push(name.to_string());
                }
            }
            // Generic type like Comparable<T> or JpaRepository<User, Long>
            "generic_type" => {
                if let Some(name) = ast_utils::node_text(child, source) {
                    bases.push(name.to_string());
                }
            }
            // Scoped type like java.io.Serializable
            "scoped_type_identifier" => {
                if let Some(name) = ast_utils::node_text(child, source) {
                    bases.push(name.to_string());
                }
            }
            _ => {
                // Fallback: try to get text of any other type
                if let Some(name) = ast_utils::node_text(child, source) {
                    bases.push(name.to_string());
                }
            }
        }
    }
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

    // ==================== Inheritance Tests ====================

    #[test]
    fn test_extract_base_classes_simple_extends() {
        let mut parser = tree_sitter::Parser::new();
        parser.set_language(&tree_sitter_java::LANGUAGE.into()).unwrap();

        let code = b"public class Dog extends Animal {}";
        let tree = parser.parse(code, None).unwrap();
        let root = tree.root_node();

        // Find class_declaration node
        let class_node = root.child(0).unwrap();
        assert_eq!(class_node.kind(), "class_declaration");

        let bases = extract_base_classes(class_node, code);
        assert_eq!(bases, vec!["Animal"]);
    }

    #[test]
    fn test_extract_base_classes_implements_single() {
        let mut parser = tree_sitter::Parser::new();
        parser.set_language(&tree_sitter_java::LANGUAGE.into()).unwrap();

        let code = b"public class Task implements Runnable {}";
        let tree = parser.parse(code, None).unwrap();
        let root = tree.root_node();

        let class_node = root.child(0).unwrap();
        let bases = extract_base_classes(class_node, code);
        assert_eq!(bases, vec!["Runnable"]);
    }

    #[test]
    fn test_extract_base_classes_implements_multiple() {
        let mut parser = tree_sitter::Parser::new();
        parser.set_language(&tree_sitter_java::LANGUAGE.into()).unwrap();

        let code = b"public class Task implements Runnable, Serializable {}";
        let tree = parser.parse(code, None).unwrap();
        let root = tree.root_node();

        let class_node = root.child(0).unwrap();
        let bases = extract_base_classes(class_node, code);
        assert!(bases.contains(&"Runnable".to_string()));
        assert!(bases.contains(&"Serializable".to_string()));
    }

    #[test]
    fn test_extract_base_classes_extends_and_implements() {
        let mut parser = tree_sitter::Parser::new();
        parser.set_language(&tree_sitter_java::LANGUAGE.into()).unwrap();

        let code = b"public class MyThread extends Thread implements Runnable {}";
        let tree = parser.parse(code, None).unwrap();
        let root = tree.root_node();

        let class_node = root.child(0).unwrap();
        let bases = extract_base_classes(class_node, code);
        assert!(bases.contains(&"Thread".to_string()));
        assert!(bases.contains(&"Runnable".to_string()));
    }

    #[test]
    fn test_extract_base_classes_generic_type() {
        let mut parser = tree_sitter::Parser::new();
        parser.set_language(&tree_sitter_java::LANGUAGE.into()).unwrap();

        let code = b"public interface UserRepo extends JpaRepository<User, Long> {}";
        let tree = parser.parse(code, None).unwrap();
        let root = tree.root_node();

        let interface_node = root.child(0).unwrap();
        assert_eq!(interface_node.kind(), "interface_declaration");

        let bases = extract_base_classes(interface_node, code);
        // Should extract the full generic type
        assert_eq!(bases.len(), 1);
        assert!(bases[0].contains("JpaRepository"));
    }

    #[test]
    fn test_extract_base_classes_interface_extends_multiple() {
        let mut parser = tree_sitter::Parser::new();
        parser.set_language(&tree_sitter_java::LANGUAGE.into()).unwrap();

        let code = b"public interface MyInterface extends InterfaceA, InterfaceB {}";
        let tree = parser.parse(code, None).unwrap();
        let root = tree.root_node();

        let interface_node = root.child(0).unwrap();
        let bases = extract_base_classes(interface_node, code);
        assert!(bases.contains(&"InterfaceA".to_string()));
        assert!(bases.contains(&"InterfaceB".to_string()));
    }

    #[test]
    fn test_extract_base_classes_no_inheritance() {
        let mut parser = tree_sitter::Parser::new();
        parser.set_language(&tree_sitter_java::LANGUAGE.into()).unwrap();

        let code = b"public class SimpleClass {}";
        let tree = parser.parse(code, None).unwrap();
        let root = tree.root_node();

        let class_node = root.child(0).unwrap();
        let bases = extract_base_classes(class_node, code);
        assert!(bases.is_empty());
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
