//! AST node extraction and traversal utilities.
//!
//! This module provides utilities for extracting information from Tree-sitter AST nodes,
//! including name extraction, traversal helpers, and common patterns.

use tree_sitter::Node;

use super::language_config::{Language, LanguageConfig};

/// Extract the name from an AST node using language-specific rules.
pub fn extract_node_name<'a>(node: Node<'a>, source: &'a [u8], language: Language) -> Option<&'a str> {
    let name_node = match language {
        Language::Python => extract_python_name(node),
        Language::JavaScript | Language::TypeScript => extract_js_name(node),
        Language::Java | Language::Kotlin => extract_java_name(node),
        Language::Rust => extract_rust_name(node),
        Language::Go => extract_go_name(node),
        Language::Cpp | Language::C => extract_cpp_name(node),
        // Fallback to generic name extraction using "name" field
        Language::Ruby | Language::Php | Language::CSharp | Language::Swift
        | Language::Scala | Language::Bash => node.child_by_field_name("name"),
        // HTML doesn't have named entities like functions/classes
        Language::Html => None,
    }?;

    let text = name_node.utf8_text(source).ok()?;
    Some(text)
}

/// Extract name node for Python.
fn extract_python_name(node: Node) -> Option<Node> {
    match node.kind() {
        "function_definition" | "class_definition" => node.child_by_field_name("name"),
        "decorated_definition" => {
            // Get the actual definition inside the decorator
            node.child_by_field_name("definition")
                .and_then(|d| d.child_by_field_name("name"))
        }
        _ => None,
    }
}

/// Extract name node for JavaScript/TypeScript.
fn extract_js_name(node: Node) -> Option<Node> {
    match node.kind() {
        "function_declaration" | "class_declaration" | "method_definition" => {
            node.child_by_field_name("name")
        }
        "arrow_function" | "function_expression" => {
            // These may be assigned to a variable
            None
        }
        "variable_declarator" => node.child_by_field_name("name"),
        _ => None,
    }
}

/// Extract name node for Java.
fn extract_java_name(node: Node) -> Option<Node> {
    match node.kind() {
        "class_declaration"
        | "interface_declaration"
        | "enum_declaration"
        | "method_declaration"
        | "constructor_declaration" => node.child_by_field_name("name"),
        _ => None,
    }
}

/// Extract name node for Rust.
fn extract_rust_name(node: Node) -> Option<Node> {
    match node.kind() {
        "function_item" | "struct_item" | "enum_item" | "trait_item" | "mod_item" => {
            node.child_by_field_name("name")
        }
        "impl_item" => {
            // For impl blocks, get the type being implemented
            node.child_by_field_name("type")
        }
        _ => None,
    }
}

/// Extract name node for Go.
fn extract_go_name(node: Node) -> Option<Node> {
    match node.kind() {
        "function_declaration" | "method_declaration" | "type_declaration" => {
            node.child_by_field_name("name")
        }
        _ => None,
    }
}

/// Extract name node for C/C++.
fn extract_cpp_name(node: Node) -> Option<Node> {
    match node.kind() {
        "function_definition" => {
            // C++ function names are in the declarator
            node.child_by_field_name("declarator")
                .and_then(|d| d.child_by_field_name("declarator"))
        }
        "class_specifier" | "struct_specifier" => node.child_by_field_name("name"),
        _ => None,
    }
}

/// Get the text content of a node.
pub fn node_text<'a>(node: Node<'a>, source: &'a [u8]) -> Option<&'a str> {
    node.utf8_text(source).ok()
}

/// Get child nodes of a specific type.
pub fn children_of_type<'a>(node: Node<'a>, node_type: &str) -> Vec<Node<'a>> {
    let mut children = Vec::new();
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        if child.kind() == node_type {
            children.push(child);
        }
    }
    children
}

/// Find first child of a specific type.
pub fn find_child_of_type<'a>(node: Node<'a>, node_type: &str) -> Option<Node<'a>> {
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        if child.kind() == node_type {
            return Some(child);
        }
    }
    None
}

/// Find first descendant of a specific type (DFS).
pub fn find_descendant_of_type<'a>(node: Node<'a>, node_type: &str) -> Option<Node<'a>> {
    let mut stack = vec![node];
    while let Some(current) = stack.pop() {
        if current.kind() == node_type {
            return Some(current);
        }
        let mut cursor = current.walk();
        for child in current.children(&mut cursor) {
            stack.push(child);
        }
    }
    None
}

/// Find all descendants of a specific type.
pub fn find_all_descendants_of_type<'a>(node: Node<'a>, node_type: &str) -> Vec<Node<'a>> {
    let mut results = Vec::new();
    let mut stack = vec![node];
    while let Some(current) = stack.pop() {
        if current.kind() == node_type {
            results.push(current);
        }
        let mut cursor = current.walk();
        for child in current.children(&mut cursor) {
            stack.push(child);
        }
    }
    results
}

/// Get the parent scope node (class, module, namespace).
pub fn find_parent_scope<'a>(node: Node<'a>, config: &LanguageConfig) -> Option<Node<'a>> {
    let mut current = node.parent();
    while let Some(parent) = current {
        if config.is_scope_node(parent.kind()) {
            return Some(parent);
        }
        current = parent.parent();
    }
    None
}

/// Build the fully qualified name for a node by walking up the scope chain.
pub fn build_qualified_name(
    node: Node,
    source: &[u8],
    module_qn: &str,
    config: &LanguageConfig,
    language: Language,
) -> Option<String> {
    let name = extract_node_name(node, source, language)?;
    
    // Collect parent scope names
    let mut scope_names = vec![name.to_string()];
    let mut current = node.parent();
    
    while let Some(parent) = current {
        if config.is_scope_node(parent.kind()) {
            if let Some(parent_name) = extract_node_name(parent, source, language) {
                scope_names.push(parent_name.to_string());
            }
        }
        current = parent.parent();
    }
    
    // Build QN: module.parent_scope.child_scope.name
    scope_names.reverse();
    let local_path = scope_names.join(".");
    
    Some(format!("{}.{}", module_qn, local_path))
}

/// Extract docstring/documentation comment from a node.
pub fn extract_docstring<'a>(node: Node<'a>, source: &'a [u8], language: Language) -> Option<&'a str> {
    match language {
        Language::Python => extract_python_docstring(node, source),
        Language::JavaScript | Language::TypeScript => extract_jsdoc(node, source),
        Language::Java => extract_javadoc(node, source),
        Language::Rust => extract_rust_doc(node, source),
        _ => None,
    }
}

fn extract_python_docstring<'a>(node: Node<'a>, source: &'a [u8]) -> Option<&'a str> {
    // Python docstrings are the first statement in a function/class body
    let body = node.child_by_field_name("body")?;
    let mut cursor = body.walk();

    // Check only the first child (docstring must be first statement)
    if let Some(child) = body.children(&mut cursor).next() {
        if child.kind() == "expression_statement" {
            let expr = child.child(0)?;
            if expr.kind() == "string" {
                return node_text(expr, source);
            }
        }
    }
    None
}

fn extract_jsdoc<'a>(node: Node<'a>, source: &'a [u8]) -> Option<&'a str> {
    // JSDoc comments appear before the function/class
    let prev = node.prev_sibling()?;
    if prev.kind() == "comment" {
        let text = node_text(prev, source)?;
        if text.starts_with("/**") {
            return Some(text);
        }
    }
    None
}

fn extract_javadoc<'a>(node: Node<'a>, source: &'a [u8]) -> Option<&'a str> {
    // Similar to JSDoc
    extract_jsdoc(node, source)
}

fn extract_rust_doc<'a>(node: Node<'a>, source: &'a [u8]) -> Option<&'a str> {
    // Rust doc comments (///) appear before the item
    let mut prev = node.prev_sibling();
    let mut doc_lines = Vec::new();
    
    while let Some(sibling) = prev {
        if sibling.kind() == "line_comment" {
            let text = node_text(sibling, source)?;
            if text.starts_with("///") || text.starts_with("//!") {
                doc_lines.push(text);
                prev = sibling.prev_sibling();
            } else {
                break;
            }
        } else {
            break;
        }
    }
    
    if doc_lines.is_empty() {
        None
    } else {
        // Note: This returns only the last line due to lifetime issues
        // A full implementation would need to allocate
        doc_lines.last().copied()
    }
}

/// Node position in source code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NodePosition {
    pub start_line: usize,
    pub start_column: usize,
    pub end_line: usize,
    pub end_column: usize,
    pub start_byte: usize,
    pub end_byte: usize,
}

impl From<Node<'_>> for NodePosition {
    fn from(node: Node<'_>) -> Self {
        let start = node.start_position();
        let end = node.end_position();
        Self {
            start_line: start.row + 1, // 1-indexed
            start_column: start.column + 1,
            end_line: end.row + 1,
            end_column: end.column + 1,
            start_byte: node.start_byte(),
            end_byte: node.end_byte(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parsers::parser_pool::ParserPool;

    fn parse_python(source: &str) -> (tree_sitter::Tree, Vec<u8>) {
        let pool = ParserPool::new();
        let bytes = source.as_bytes().to_vec();
        let tree = pool.parse(Language::Python, &bytes).unwrap();
        (tree, bytes)
    }

    fn parse_javascript(source: &str) -> (tree_sitter::Tree, Vec<u8>) {
        let pool = ParserPool::new();
        let bytes = source.as_bytes().to_vec();
        let tree = pool.parse(Language::JavaScript, &bytes).unwrap();
        (tree, bytes)
    }

    #[test]
    fn test_extract_python_function_name() {
        let source = "def hello(): pass";
        let (tree, bytes) = parse_python(source);
        let func = find_child_of_type(tree.root_node(), "function_definition").unwrap();
        let name = extract_node_name(func, &bytes, Language::Python);
        assert_eq!(name, Some("hello"));
    }

    #[test]
    fn test_extract_python_class_name() {
        let source = "class MyClass:\n    pass";
        let (tree, bytes) = parse_python(source);
        let class = find_child_of_type(tree.root_node(), "class_definition").unwrap();
        let name = extract_node_name(class, &bytes, Language::Python);
        assert_eq!(name, Some("MyClass"));
    }

    #[test]
    fn test_extract_js_function_name() {
        let source = "function greet() { return 42; }";
        let (tree, bytes) = parse_javascript(source);
        let func = find_child_of_type(tree.root_node(), "function_declaration").unwrap();
        let name = extract_node_name(func, &bytes, Language::JavaScript);
        assert_eq!(name, Some("greet"));
    }

    #[test]
    fn test_children_of_type() {
        let source = "def a(): pass\ndef b(): pass\ndef c(): pass";
        let (tree, _) = parse_python(source);
        let funcs = children_of_type(tree.root_node(), "function_definition");
        assert_eq!(funcs.len(), 3);
    }

    #[test]
    fn test_find_all_descendants() {
        let source = "class A:\n    def a(self): pass\n    def b(self): pass";
        let (tree, _) = parse_python(source);
        let funcs = find_all_descendants_of_type(tree.root_node(), "function_definition");
        assert_eq!(funcs.len(), 2);
    }

    #[test]
    fn test_node_position() {
        let source = "def hello():\n    pass";
        let (tree, _) = parse_python(source);
        let func = find_child_of_type(tree.root_node(), "function_definition").unwrap();
        let pos = NodePosition::from(func);
        assert_eq!(pos.start_line, 1);
        assert_eq!(pos.start_column, 1);
    }

    #[test]
    fn test_python_docstring() {
        let source = r#"def hello():
    """This is a docstring."""
    pass"#;
        let (tree, bytes) = parse_python(source);
        let func = find_child_of_type(tree.root_node(), "function_definition").unwrap();
        let doc = extract_docstring(func, &bytes, Language::Python);
        assert!(doc.is_some());
        assert!(doc.unwrap().contains("docstring"));
    }

    #[test]
    fn test_build_qualified_name() {
        let source = r#"class Outer:
    def method(self):
        pass"#;
        let (tree, bytes) = parse_python(source);
        let config = LanguageConfig::python();
        let func = find_all_descendants_of_type(tree.root_node(), "function_definition")[0];
        let qn = build_qualified_name(func, &bytes, "myproject.module", &config, Language::Python);
        assert_eq!(qn, Some("myproject.module.Outer.method".to_string()));
    }
}
