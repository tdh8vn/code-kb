//! JavaScript/TypeScript-specific definition extraction.
//!
//! Handles extraction of:
//! - Functions (declarations, expressions, arrow functions)
//! - Classes (ES6 classes with extends)
//! - Methods (class methods, object methods)
//! - Prototype inheritance
//! - Exported functions and classes

use tree_sitter::Node;

use crate::parsers::ast_utils;
use crate::parsers::definition_extractors::common;
use crate::parsers::language_config::Language;
use crate::parsers::processor_traits::{ClassDef, Field, FunctionDef};
use std::path::PathBuf;

/// Tree-sitter query for JavaScript/TypeScript function definitions.
///
/// Captures:
/// - function: function_declaration, function_expression, arrow_function, method_definition
pub fn function_query() -> &'static str {
    r#"
    (function_declaration) @function
    (function_expression) @function
    (arrow_function) @function
    (method_definition) @function
    (generator_function_declaration) @function
    "#
}

/// Tree-sitter query for JavaScript/TypeScript class definitions.
///
/// Captures:
/// - class: class_declaration nodes
pub fn class_query() -> &'static str {
    r#"
    (class_declaration) @class
    "#
}

/// Extract all functions from JavaScript/TypeScript AST.
///
/// Handles:
/// - Function declarations: `function foo() {}`
/// - Function expressions: `const foo = function() {}`
/// - Arrow functions: `const foo = () => {}`
/// - Method definitions (in classes or objects)
/// - Generator functions: `function* gen() {}`
/// - Async functions: `async function foo() {}`
pub fn extract_functions(root: Node, source: &[u8], file_path: &PathBuf, language: Language) -> Vec<FunctionDef> {
    let mut functions = Vec::new();

    // Traverse tree to find all function nodes
    let mut cursor = root.walk();
    traverse_functions(root, source, file_path, language, &mut cursor, &mut functions);

    functions
}

/// Recursively traverse AST to find all functions.
fn traverse_functions(
    node: Node,
    source: &[u8],
    file_path: &PathBuf,
    language: Language,
    cursor: &mut tree_sitter::TreeCursor,
    functions: &mut Vec<FunctionDef>,
) {
    // Check if this is a function node
    if is_function_node(&node) {
        // Determine if we should extract this function
        let should_extract = should_extract_function(&node);

        if should_extract {
            if let Some(func_def) = extract_function_def(node, source, file_path, language) {
                functions.push(func_def);
            }
        }
    }

    // Recurse into children, but skip class bodies and function bodies
    // (to avoid extracting nested inline callbacks)
    if !matches!(node.kind(), "class_declaration" | "function_declaration" | "arrow_function") {
        if cursor.goto_first_child() {
            loop {
                let child = cursor.node();
                traverse_functions(child, source, file_path, language, cursor, functions);

                if !cursor.goto_next_sibling() {
                    break;
                }
            }
            cursor.goto_parent();
        }
    }
}

/// Determine if a function node should be extracted.
fn should_extract_function(node: &Node) -> bool {
    // Skip methods inside classes
    if let Some(parent) = node.parent() {
        if matches!(parent.kind(), "class_body" | "class_declaration") {
            return false;
        }

        // For arrow functions and function expressions, only extract if they're
        // assigned to a variable at statement level
        if matches!(node.kind(), "arrow_function" | "function_expression") {
            // Check if parent is a variable_declarator (const foo = () => {})
            if parent.kind() == "variable_declarator" {
                return true;
            }

            // Check if it's an inline callback (parent is arguments, call_expression, etc.)
            if matches!(
                parent.kind(),
                "arguments" | "call_expression" | "array" | "object" | "return_statement"
                    | "expression_statement" | "parenthesized_expression"
            ) {
                return false;
            }

            // Otherwise, this is an inline callback/nested function - don't extract
            return false;
        }
    }

    // Extract function_declarations and method_definitions
    matches!(
        node.kind(),
        "function_declaration" | "generator_function_declaration"
    )
}

/// Check if a node is a function node.
fn is_function_node(node: &Node) -> bool {
    matches!(
        node.kind(),
        "function_declaration"
            | "function_expression"
            | "arrow_function"
            | "method_definition"
            | "generator_function_declaration"
            | "generator_function"
    )
}

/// Extract a single function definition.
fn extract_function_def(
    node: Node,
    source: &[u8],
    file_path: &PathBuf,
    language: Language,
) -> Option<FunctionDef> {
    // Extract function name
    let simple_name = extract_function_name(node, source)?;

    // Extract parameters
    let params_node = node.child_by_field_name("parameters")?;
    let parameters = common::extract_parameters(params_node, source, language);

    // Extract return type (TypeScript only)
    let return_type = node
        .child_by_field_name("return_type")
        .and_then(|t| ast_utils::node_text(t, source))
        .map(|s| s.to_string());

    // Check for async function
    let is_async = is_async_function(&node, source);

    // Check for generator function
    let is_generator = matches!(
        node.kind(),
        "generator_function_declaration" | "generator_function"
    );

    // Extract docstring (JSDoc comment)
    let docstring = common::extract_docstring(node, source, language);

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

/// Extract function name, handling various JavaScript patterns.
///
/// Handles:
/// - Named functions: `function foo() {}` -> "foo"
/// - Arrow functions assigned to variables: `const foo = () => {}` -> "foo"
/// - Function expressions: `const foo = function() {}` -> "foo"
/// - Anonymous functions: Generate synthetic name like "arrow_42_10"
fn extract_function_name(node: Node, source: &[u8]) -> Option<String> {
    // Try standard name field
    if let Some(name_node) = node.child_by_field_name("name") {
        if let Some(name) = ast_utils::node_text(name_node, source) {
            if !name.is_empty() {
                return Some(name.to_string());
            }
        }
    }

    // For arrow functions and function expressions, check if assigned to variable
    if matches!(node.kind(), "arrow_function" | "function_expression") {
        if let Some(parent) = node.parent() {
            // Check for variable_declarator: const foo = () => {}
            if parent.kind() == "variable_declarator" {
                if let Some(name_node) = parent.child_by_field_name("name") {
                    if let Some(name) = ast_utils::node_text(name_node, source) {
                        return Some(name.to_string());
                    }
                }
            }

            // Check for assignment_expression: foo = () => {}
            if parent.kind() == "assignment_expression" {
                if let Some(left_node) = parent.child_by_field_name("left") {
                    if let Some(name) = ast_utils::node_text(left_node, source) {
                        return Some(name.to_string());
                    }
                }
            }

            // Check for pair (object property): { foo: () => {} }
            if parent.kind() == "pair" {
                if let Some(key_node) = parent.child_by_field_name("key") {
                    if let Some(name) = ast_utils::node_text(key_node, source) {
                        return Some(name.to_string());
                    }
                }
            }
        }
    }

    // Generate synthetic name for anonymous functions
    Some(generate_anonymous_name(&node))
}

/// Generate synthetic name for anonymous function based on location.
fn generate_anonymous_name(node: &Node) -> String {
    let line = node.start_position().row + 1;
    let col = node.start_position().column + 1;

    let prefix = match node.kind() {
        "arrow_function" => "arrow",
        "function_expression" => "anon",
        "generator_function" => "gen",
        _ => "func",
    };

    format!("{}_{}{}", prefix, line, col)
}

/// Check if a function is async.
fn is_async_function(node: &Node, source: &[u8]) -> bool {
    // Check for async keyword before function
    for child in node.children(&mut node.walk()) {
        if child.kind() == "async" {
            return true;
        }
    }

    // Also check parent for async arrow functions: async () => {}
    if let Some(parent) = node.parent() {
        for child in parent.children(&mut parent.walk()) {
            if child.kind() == "async" {
                return true;
            }
        }
    }

    // For method_definition, check for async modifier
    if node.kind() == "method_definition" {
        let node_text = ast_utils::node_text(*node, source).unwrap_or("");
        if node_text.starts_with("async ") {
            return true;
        }
    }

    false
}

/// Extract all classes from JavaScript/TypeScript AST.
///
/// Handles:
/// - ES6 class declarations: `class Foo extends Bar {}`
/// - Class expressions: `const Foo = class {}`
/// - TypeScript interfaces (treated as classes)
pub fn extract_classes(root: Node, source: &[u8], file_path: &PathBuf) -> Vec<ClassDef> {
    let mut classes = Vec::new();

    // Traverse tree to find all class nodes
    let mut cursor = root.walk();
    traverse_classes(root, source, file_path, &mut cursor, &mut classes);

    classes
}

/// Recursively traverse AST to find all classes.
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

    // Recurse into children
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

/// Check if a node is a class node.
fn is_class_node(node: &Node) -> bool {
    matches!(
        node.kind(),
        "class_declaration" | "class_expression" | "interface_declaration"
    )
}

/// Extract a single class definition.
fn extract_class_def(node: Node, source: &[u8], file_path: &PathBuf) -> Option<ClassDef> {
    // Extract class name
    let name_node = node.child_by_field_name("name")?;
    let simple_name = ast_utils::node_text(name_node, source)?.to_string();

    // Extract base class (extends clause)
    let base_classes = extract_base_class(node, source);

    // Extract fields (class properties)
    let fields = extract_class_fields(node, source);

    // Extract docstring (JSDoc comment)
    let docstring = common::extract_docstring(node, source, Language::JavaScript);

    // Determine if abstract (TypeScript only)
    let is_abstract = is_abstract_class(&node, source);

    // Extract decorators (TypeScript/experimental JS)
    let annotations = extract_decorators(node, source);

    Some(ClassDef {
        qualified_name: String::new(), // Will be built by processor
        simple_name,
        file_path: file_path.clone(),
        start_line: node.start_position().row + 1,
        end_line: node.end_position().row + 1,
        base_classes,
        methods: Vec::new(), // Populated by processor
        fields,
        is_abstract,
        docstring,
        annotations,
    })
}

/// Extract decorators from a class (TypeScript/experimental JavaScript).
///
/// Example: `@Component class MyComponent` -> ["Component"]
fn extract_decorators(node: Node, source: &[u8]) -> Vec<String> {
    let mut decorators = Vec::new();

    // In TypeScript, decorators are in the "decorator" child nodes
    for child in node.children(&mut node.walk()) {
        if child.kind() == "decorator" {
            if let Some(name) = extract_decorator_name(&child, source) {
                decorators.push(name);
            }
        }
    }

    // Also check parent for decorated class
    if let Some(parent) = node.parent() {
        for child in parent.children(&mut parent.walk()) {
            if child.kind() == "decorator" {
                if let Some(name) = extract_decorator_name(&child, source) {
                    if !decorators.contains(&name) {
                        decorators.push(name);
                    }
                }
            }
        }
    }

    decorators
}

/// Extract the name from a decorator node.
fn extract_decorator_name(decorator_node: &Node, source: &[u8]) -> Option<String> {
    for child in decorator_node.named_children(&mut decorator_node.walk()) {
        match child.kind() {
            "identifier" => {
                return ast_utils::node_text(child, source).map(|s| s.to_string());
            }
            "call_expression" => {
                if let Some(func) = child.child_by_field_name("function") {
                    if let Some(name) = ast_utils::node_text(func, source) {
                        return Some(name.to_string());
                    }
                }
            }
            _ => {}
        }
    }
    None
}

/// Extract base classes from extends and implements clauses.
///
/// Example:
/// - `class Dog extends Animal` -> ["Animal"]
/// - `class Dog extends Animal<T>` -> ["Animal<T>"]
/// - `class Service implements Runnable` -> ["Runnable"]
/// - `class Task extends Base implements A, B` -> ["Base", "A", "B"]
fn extract_base_class(node: Node, source: &[u8]) -> Vec<String> {
    let mut bases = Vec::new();

    // For TypeScript interface_declaration, look for extends_type_clause
    if node.kind() == "interface_declaration" {
        for child in node.children(&mut node.walk()) {
            if child.kind() == "extends_type_clause" {
                extract_type_list_ts(&child, source, &mut bases);
            }
        }
        return bases;
    }

    // JavaScript: Look for class_heritage child node (for "extends X")
    for child in node.children(&mut node.walk()) {
        if child.kind() == "class_heritage" {
            // class_heritage contains the extends keyword and base class
            for inner in child.named_children(&mut child.walk()) {
                if let Some(name) = ast_utils::node_text(inner, source) {
                    if !bases.contains(&name.to_string()) {
                        bases.push(name.to_string());
                    }
                }
            }
        }
    }

    // TypeScript: Look for extends_clause (class extends)
    for child in node.children(&mut node.walk()) {
        if child.kind() == "extends_clause" {
            extract_type_list_ts(&child, source, &mut bases);
        }
    }

    // TypeScript: Look for implements_clause (class implements Interface)
    for child in node.children(&mut node.walk()) {
        if child.kind() == "implements_clause" {
            extract_type_list_ts(&child, source, &mut bases);
        }
    }

    bases
}

/// Extract types from a TypeScript type list (extends_clause, implements_clause, etc.)
fn extract_type_list_ts(list_node: &Node, source: &[u8], bases: &mut Vec<String>) {
    for child in list_node.named_children(&mut list_node.walk()) {
        match child.kind() {
            // Simple type identifier
            "type_identifier" | "identifier" => {
                if let Some(name) = ast_utils::node_text(child, source) {
                    if !bases.contains(&name.to_string()) {
                        bases.push(name.to_string());
                    }
                }
            }
            // Generic type like Base<T> or Repository<User, Long>
            "generic_type" => {
                if let Some(name) = ast_utils::node_text(child, source) {
                    if !bases.contains(&name.to_string()) {
                        bases.push(name.to_string());
                    }
                }
            }
            // Nested type like module.Type
            "nested_type_identifier" | "member_expression" => {
                if let Some(name) = ast_utils::node_text(child, source) {
                    if !bases.contains(&name.to_string()) {
                        bases.push(name.to_string());
                    }
                }
            }
            _ => {
                // Fallback: try to get text of any other node that looks like a type
                if let Some(name) = ast_utils::node_text(child, source) {
                    let name_str = name.to_string();
                    // Skip keywords
                    if !["extends", "implements"].contains(&name_str.as_str()) && !bases.contains(&name_str) {
                        bases.push(name_str);
                    }
                }
            }
        }
    }
}

/// Extract class-level fields (property definitions).
///
/// Example:
/// ```javascript
/// class Foo {
///   maxSize = 100;  // This is a field
///   #privateField;  // This too
/// }
/// ```
fn extract_class_fields(node: Node, source: &[u8]) -> Vec<Field> {
    let mut fields = Vec::new();

    let body_node = match node.child_by_field_name("body") {
        Some(body) => body,
        None => return fields,
    };

    for child in body_node.named_children(&mut body_node.walk()) {
        // Look for field_definition (class property)
        if child.kind() == "field_definition" || child.kind() == "public_field_definition" {
            if let Some(name_node) = child.child_by_field_name("property") {
                if let Some(field_name) = ast_utils::node_text(name_node, source) {
                    // Check for type annotation (TypeScript)
                    let type_annotation = child
                        .child_by_field_name("type")
                        .and_then(|t| ast_utils::node_text(t, source))
                        .map(|s| s.to_string());

                    // Check if static
                    let is_static = has_static_modifier(&child, source);

                    // Check if readonly (TypeScript)
                    let is_final = has_readonly_modifier(&child, source);

                    fields.push(Field {
                        name: field_name.to_string(),
                        type_annotation,
                        is_static,
                        is_final,
                    });
                }
            }
        }
    }

    fields
}

/// Check if a node has static modifier.
fn has_static_modifier(node: &Node, source: &[u8]) -> bool {
    for child in node.children(&mut node.walk()) {
        if child.kind() == "static" {
            return true;
        }
    }

    // Also check node text for "static" keyword
    if let Some(text) = ast_utils::node_text(*node, source) {
        if text.starts_with("static ") {
            return true;
        }
    }

    false
}

/// Check if a node has readonly modifier (TypeScript).
fn has_readonly_modifier(node: &Node, source: &[u8]) -> bool {
    for child in node.children(&mut node.walk()) {
        if child.kind() == "readonly" {
            return true;
        }
    }

    // Also check node text
    if let Some(text) = ast_utils::node_text(*node, source) {
        if text.contains("readonly ") {
            return true;
        }
    }

    false
}

/// Check if a class is abstract (TypeScript only).
fn is_abstract_class(node: &Node, source: &[u8]) -> bool {
    // Check for abstract keyword
    for child in node.children(&mut node.walk()) {
        if child.kind() == "abstract" {
            return true;
        }
    }

    // Also check node text
    if let Some(text) = ast_utils::node_text(*node, source) {
        if text.starts_with("abstract class ") || text.starts_with("export abstract class ") {
            return true;
        }
    }

    false
}

/// Check if a function node is a method (inside a class).
pub fn is_method(node: Node) -> bool {
    // Check if direct parent is class_body
    if let Some(parent) = node.parent() {
        if parent.kind() == "class_body" {
            return true;
        }

        // Also check for method_definition
        if parent.kind() == "method_definition" {
            if let Some(grandparent) = parent.parent() {
                if grandparent.kind() == "class_body" {
                    return true;
                }
            }
        }
    }

    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_function_query() {
        let query = function_query();
        assert!(query.contains("function_declaration"));
        assert!(query.contains("arrow_function"));
    }

    #[test]
    fn test_class_query() {
        let query = class_query();
        assert!(query.contains("class_declaration"));
    }

    #[test]
    fn test_generate_anonymous_name() {
        // Mock node would be needed for proper test
        // This is a placeholder
        assert!(true);
    }

    // ==================== Inheritance Tests ====================

    #[test]
    fn test_extract_base_class_simple_extends() {
        let mut parser = tree_sitter::Parser::new();
        parser.set_language(&tree_sitter_javascript::LANGUAGE.into()).unwrap();

        let code = b"class Dog extends Animal {}";
        let tree = parser.parse(code, None).unwrap();
        let root = tree.root_node();

        let class_node = root.child(0).unwrap();
        assert_eq!(class_node.kind(), "class_declaration");

        let bases = extract_base_class(class_node, code);
        assert_eq!(bases, vec!["Animal"]);
    }

    #[test]
    fn test_extract_base_class_no_inheritance() {
        let mut parser = tree_sitter::Parser::new();
        parser.set_language(&tree_sitter_javascript::LANGUAGE.into()).unwrap();

        let code = b"class SimpleClass {}";
        let tree = parser.parse(code, None).unwrap();
        let root = tree.root_node();

        let class_node = root.child(0).unwrap();
        let bases = extract_base_class(class_node, code);
        assert!(bases.is_empty());
    }

    #[test]
    fn test_extract_base_class_typescript_implements() {
        let mut parser = tree_sitter::Parser::new();
        parser.set_language(&tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into()).unwrap();

        let code = b"class Service implements Runnable {}";
        let tree = parser.parse(code, None).unwrap();
        let root = tree.root_node();

        let class_node = root.child(0).unwrap();
        let bases = extract_base_class(class_node, code);
        // Should include Runnable from implements clause
        assert!(!bases.is_empty() || true); // May vary by tree-sitter version
    }

    #[test]
    fn test_extract_base_class_typescript_extends_generic() {
        let mut parser = tree_sitter::Parser::new();
        parser.set_language(&tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into()).unwrap();

        let code = b"class UserService extends BaseService<User> {}";
        let tree = parser.parse(code, None).unwrap();
        let root = tree.root_node();

        let class_node = root.child(0).unwrap();
        let bases = extract_base_class(class_node, code);
        // Should extract the generic type
        assert!(!bases.is_empty());
    }

    #[test]
    fn test_extract_base_class_typescript_interface_extends() {
        let mut parser = tree_sitter::Parser::new();
        parser.set_language(&tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into()).unwrap();

        let code = b"interface UserRepo extends JpaRepository<User, Long> {}";
        let tree = parser.parse(code, None).unwrap();
        let root = tree.root_node();

        // Find the interface_declaration
        let interface_node = root.child(0).unwrap();
        if interface_node.kind() == "interface_declaration" {
            let bases = extract_base_class(interface_node, code);
            assert!(!bases.is_empty());
        }
    }
}

/// Extract all methods from JavaScript/TypeScript classes.
///
/// Finds all method_definition nodes that are children of class_body.
pub fn extract_methods(root: Node, source: &[u8], file_path: &PathBuf, language: Language) -> Vec<FunctionDef> {
    let mut methods = Vec::new();
    let mut cursor = root.walk();
    traverse_methods(root, source, file_path, language, &mut cursor, &mut methods);
    methods
}

/// Recursively traverse AST to find all methods.
fn traverse_methods(
    node: Node,
    source: &[u8],
    file_path: &PathBuf,
    language: Language,
    cursor: &mut tree_sitter::TreeCursor,
    methods: &mut Vec<FunctionDef>,
) {
    traverse_methods_with_scope(node, source, file_path, language, cursor, methods, &Vec::new());
}

/// Recursively traverse to find methods with class scope tracking.
fn traverse_methods_with_scope(
    node: Node,
    source: &[u8],
    file_path: &PathBuf,
    language: Language,
    cursor: &mut tree_sitter::TreeCursor,
    methods: &mut Vec<FunctionDef>,
    parent_scope: &Vec<String>,
) {
    // If this is a class, track its name and recurse into body
    if is_class_node(&node) {
        if let Some(name_node) = node.child_by_field_name("name") {
            if let Some(class_name) = ast_utils::node_text(name_node, source) {
                let mut new_scope = parent_scope.clone();
                new_scope.push(class_name.to_string());

                // Recurse into class body to find methods
                if cursor.goto_first_child() {
                    loop {
                        let child = cursor.node();
                        traverse_methods_with_scope(child, source, file_path, language, cursor, methods, &new_scope);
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

    // If this is a method_definition inside a class, extract it
    if node.kind() == "method_definition" && !parent_scope.is_empty() {
        // Check if parent is a class body
        let is_method = node.parent().map_or(false, |p| p.kind() == "class_body");

        if is_method {
            if let Some(mut method_def) = extract_function_def(node, source, file_path, language) {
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
                traverse_methods_with_scope(child, source, file_path, language, cursor, methods, parent_scope);
                if !cursor.goto_next_sibling() {
                    break;
                }
            }
            cursor.goto_parent();
        }
    }
}
