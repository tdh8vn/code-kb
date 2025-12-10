

//! Python-specific definition extraction.
//!
//! Handles extraction of:
//! - Functions (def statements)
//! - Classes with inheritance
//! - Methods (instance, static, class methods)
//! - Decorators
//! - Docstrings

use tree_sitter::Node;

use crate::parsers::ast_utils;
use crate::parsers::definition_extractors::common;
use crate::parsers::language_config::Language;
use crate::parsers::processor_traits::{ClassDef, Field, FunctionDef};
use std::path::PathBuf;

/// Tree-sitter query for Python function definitions.
///
/// Captures:
/// - function: function_definition nodes (top-level and nested)
pub fn function_query() -> &'static str {
    r#"
    (function_definition) @function
    "#
}

/// Tree-sitter query for Python class definitions.
///
/// Captures:
/// - class: class_definition nodes
pub fn class_query() -> &'static str {
    r#"
    (class_definition) @class
    "#
}

/// Extract all functions from Python AST.
///
/// Handles:
/// - Top-level functions
/// - Nested functions
/// - Lambda expressions (synthetic names)
/// - Decorators (@staticmethod, @classmethod, @property)
pub fn extract_functions(root: Node, source: &[u8], file_path: &PathBuf) -> Vec<FunctionDef> {
    let mut functions = Vec::new();

    // Traverse tree to find all function_definition nodes
    let mut cursor = root.walk();
    traverse_functions(root, source, file_path, &mut cursor, &mut functions);

    functions
}

/// Recursively traverse AST to find all functions (including nested).
fn traverse_functions(
    node: Node,
    source: &[u8],
    file_path: &PathBuf,
    cursor: &mut tree_sitter::TreeCursor,
    functions: &mut Vec<FunctionDef>,
) {
    traverse_functions_with_scope(node, source, file_path, cursor, functions, &Vec::new());
}

/// Recursively traverse AST with scope tracking.
fn traverse_functions_with_scope(
    node: Node,
    source: &[u8],
    file_path: &PathBuf,
    cursor: &mut tree_sitter::TreeCursor,
    functions: &mut Vec<FunctionDef>,
    parent_scope: &Vec<String>,
) {
    if node.kind() == "function_definition" {
        // Skip if this is a method (parent is a class_definition)
        let is_method = node.parent().map_or(false, |p| p.kind() == "class_definition");

        if !is_method {
            if let Some(mut func_def) = extract_function_def(node, source, file_path) {
                // Build qualified name with parent scope
                if !parent_scope.is_empty() {
                    func_def.qualified_name = parent_scope.join(".");
                }
                functions.push(func_def);
            }
        }

        // Build new scope for nested functions
        if let Some(name_node) = node.child_by_field_name("name") {
            if let Some(func_name) = ast_utils::node_text(name_node, source) {
                let mut new_scope = parent_scope.clone();
                new_scope.push(func_name.to_string());

                // Recurse into function body to find nested functions
                if cursor.goto_first_child() {
                    loop {
                        let child = cursor.node();
                        traverse_functions_with_scope(child, source, file_path, cursor, functions, &new_scope);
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

    // Recurse into children, but skip class_definition bodies
    // (to avoid extracting methods)
    if node.kind() != "class_definition" {
        if cursor.goto_first_child() {
            loop {
                let child = cursor.node();
                traverse_functions_with_scope(child, source, file_path, cursor, functions, parent_scope);

                if !cursor.goto_next_sibling() {
                    break;
                }
            }
            cursor.goto_parent();
        }
    }
}

/// Extract a single function definition.
fn extract_function_def(node: Node, source: &[u8], file_path: &PathBuf) -> Option<FunctionDef> {
    // Extract function name
    let name_node = node.child_by_field_name("name")?;
    let simple_name = ast_utils::node_text(name_node, source)?.to_string();

    // Extract parameters
    let params_node = node.child_by_field_name("parameters")?;
    let parameters = common::extract_parameters(params_node, source, Language::Python);

    // Extract return type (if present in type annotation)
    let return_type = node
        .child_by_field_name("return_type")
        .and_then(|t| ast_utils::node_text(t, source))
        .map(|s| s.to_string());

    // Extract decorators (will be used for method detection in future)
    let _decorators = extract_decorators(node, source);

    // Check for async function
    let is_async = node
        .children(&mut node.walk())
        .any(|child| child.kind() == "async");

    // Extract docstring
    let docstring = common::extract_docstring(node, source, Language::Python);

    // Determine if it's a generator
    let is_generator = is_generator_function(node, source);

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

/// Extract decorators from a function or class node.
///
/// Returns list of decorator names (e.g., ["staticmethod", "property"])
fn extract_decorators(node: Node, source: &[u8]) -> Vec<String> {
    let mut decorators = Vec::new();

    // Check for decorated_definition parent
    if let Some(parent) = node.parent() {
        if parent.kind() == "decorated_definition" {
            // Iterate through all decorator nodes
            for child in parent.named_children(&mut parent.walk()) {
                if child.kind() == "decorator" {
                    // Extract decorator name (skip @ symbol)
                    if let Some(name_node) = child.named_child(0) {
                        if let Some(decorator_text) = ast_utils::node_text(name_node, source) {
                            decorators.push(decorator_text.to_string());
                        }
                    }
                }
            }
        }
    }

    decorators
}

/// Check if a function is a generator (contains yield expressions).
fn is_generator_function(node: Node, _source: &[u8]) -> bool {
    // Check for yield_statement or yield_expression in function body
    let body_node = match node.child_by_field_name("body") {
        Some(body) => body,
        None => return false,
    };

    contains_yield(body_node)
}

/// Recursively check if a node contains yield expressions.
fn contains_yield(node: Node) -> bool {
    if matches!(node.kind(), "yield" | "yield_statement" | "expression_statement") {
        // Check if this expression statement contains yield
        for child in node.named_children(&mut node.walk()) {
            if child.kind() == "yield" {
                return true;
            }
        }
    }

    // Recurse into children
    for child in node.named_children(&mut node.walk()) {
        if contains_yield(child) {
            return true;
        }
    }

    false
}

/// Extract all classes from Python AST.
///
/// Handles:
/// - Class definitions with inheritance
/// - Nested classes
/// - Base classes (for INHERITS relationships)
/// - Decorators
pub fn extract_classes(root: Node, source: &[u8], file_path: &PathBuf) -> Vec<ClassDef> {
    let mut classes = Vec::new();

    // Traverse tree to find all class_definition nodes
    let mut cursor = root.walk();
    traverse_classes(root, source, file_path, &mut cursor, &mut classes);

    classes
}

/// Extract all methods from Python classes.
///
/// Finds all function_definition nodes that are direct children of class_definition.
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
    // If this is a class, track its name and recurse into body
    if node.kind() == "class_definition" {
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

    // If this is a function and we're inside a class scope, it's a method
    // Note: We check parent_scope instead of node.parent().kind() because:
    // - Regular methods have parent "block" (class body), not "class_definition"
    // - Decorated methods have parent "decorated_definition"
    if node.kind() == "function_definition" && !parent_scope.is_empty() {
        if let Some(mut method_def) = extract_function_def(node, source, file_path) {
            // Store parent class scope in qualified_name field
            method_def.qualified_name = parent_scope.join(".");
            methods.push(method_def);
        }
        // Don't recurse into method body - we only want direct class methods,
        // not nested functions inside methods
        return;
    }

    // Recurse into children (but not class bodies - already handled above)
    // Also skip function_definition to avoid extracting nested functions as methods
    if node.kind() != "class_definition" {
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

/// Recursively traverse AST to find all classes (including nested).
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
    if node.kind() == "class_definition" {
        if let Some(mut class_def) = extract_class_def(node, source, file_path) {
            // Build qualified name with parent scope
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

/// Extract a single class definition.
fn extract_class_def(node: Node, source: &[u8], file_path: &PathBuf) -> Option<ClassDef> {
    // Extract class name
    let name_node = node.child_by_field_name("name")?;
    let simple_name = ast_utils::node_text(name_node, source)?.to_string();

    // Extract base classes
    let base_classes = extract_base_classes(node, source);

    // Extract methods (will be processed separately by DefinitionProcessor)
    let methods = Vec::new(); // Populated by processor

    // Extract fields (class-level variables)
    let fields = extract_class_fields(node, source);

    // Extract decorators
    let _decorators = extract_decorators(node, source);

    // Extract docstring
    let docstring = common::extract_docstring(node, source, Language::Python);

    // Check if abstract (has ABC or abstractmethod decorators)
    let is_abstract = is_abstract_class(node, source);

    // Extract decorators as annotations (e.g., @dataclass, @singleton)
    let annotations = extract_decorators(node, source);

    Some(ClassDef {
        qualified_name: String::new(), // Will be built by processor
        simple_name,
        file_path: file_path.clone(),
        start_line: node.start_position().row + 1,
        end_line: node.end_position().row + 1,
        base_classes,
        methods,
        fields,
        is_abstract,
        docstring,
        annotations,
    })
}

/// Extract base classes from class_definition node.
///
/// Example: class Dog(Animal, Runnable) -> ["Animal", "Runnable"]
fn extract_base_classes(node: Node, source: &[u8]) -> Vec<String> {
    let mut bases = Vec::new();

    // Look for argument_list node (parent classes)
    if let Some(args_node) = node.child_by_field_name("superclasses") {
        for child in args_node.named_children(&mut args_node.walk()) {
            // Each child is a base class (identifier or attribute)
            if let Some(base_name) = ast_utils::node_text(child, source) {
                bases.push(base_name.to_string());
            }
        }
    }

    bases
}

/// Extract class-level fields (assignments in class body).
///
/// Example:
/// ```python
/// class Foo:
///     MAX_SIZE = 100  # This is a field
///     _instance: Optional[Foo] = None  # This too
/// ```
fn extract_class_fields(node: Node, source: &[u8]) -> Vec<Field> {
    let mut fields = Vec::new();

    let body_node = match node.child_by_field_name("body") {
        Some(body) => body,
        None => return fields,
    };

    for child in body_node.named_children(&mut body_node.walk()) {
        // Look for assignment expressions at class level
        if child.kind() == "expression_statement" {
            if let Some(assignment) = child.named_child(0) {
                if assignment.kind() == "assignment" {
                    // Extract left side (field name)
                    if let Some(left_node) = assignment.child_by_field_name("left") {
                        if let Some(field_name) = ast_utils::node_text(left_node, source) {
                            // Check for type annotation
                            let type_annotation = assignment
                                .child_by_field_name("type")
                                .and_then(|t| ast_utils::node_text(t, source))
                                .map(|s| s.to_string());

                            fields.push(Field {
                                name: field_name.to_string(),
                                type_annotation,
                                is_static: true, // Class-level fields are static in Python
                                is_final: false,
                            });
                        }
                    }
                }
            }
        }

        // Also check for annotated_assignment (Python 3.6+ type annotations)
        if child.kind() == "expression_statement" {
            if let Some(annotated) = child.named_child(0) {
                if annotated.kind() == "annotated_assignment" {
                    if let Some(left_node) = annotated.child_by_field_name("left") {
                        if let Some(field_name) = ast_utils::node_text(left_node, source) {
                            let type_annotation = annotated
                                .child_by_field_name("annotation")
                                .and_then(|t| ast_utils::node_text(t, source))
                                .map(|s| s.to_string());

                            fields.push(Field {
                                name: field_name.to_string(),
                                type_annotation,
                                is_static: true,
                                is_final: false,
                            });
                        }
                    }
                }
            }
        }
    }

    fields
}

/// Check if a class is abstract (has ABC base class or abstractmethod decorators).
fn is_abstract_class(node: Node, source: &[u8]) -> bool {
    // Check if inherits from ABC
    let base_classes = extract_base_classes(node, source);
    if base_classes.iter().any(|b| b.contains("ABC") || b.contains("ABCMeta")) {
        return true;
    }

    // Check if any method has @abstractmethod decorator
    let body_node = match node.child_by_field_name("body") {
        Some(body) => body,
        None => return false,
    };

    for child in body_node.named_children(&mut body_node.walk()) {
        if child.kind() == "decorated_definition" {
            let decorators = extract_decorators(child, source);
            if decorators.iter().any(|d| d.contains("abstractmethod")) {
                return true;
            }
        }
    }

    false
}

/// Check if a function node is a method (inside a class).
pub fn is_method(node: Node) -> bool {
    // Traverse up to find if we're inside a class_definition
    let mut current = node;
    while let Some(parent) = current.parent() {
        if parent.kind() == "class_definition" {
            // Make sure we're in the class body, not in a nested function
            if let Some(body) = parent.child_by_field_name("body") {
                if is_ancestor(body, node) {
                    return true;
                }
            }
        }
        current = parent;
    }
    false
}

/// Check if `ancestor` is an ancestor of `node`.
fn is_ancestor(ancestor: Node, node: Node) -> bool {
    let mut current = node;
    while let Some(parent) = current.parent() {
        if parent.id() == ancestor.id() {
            return true;
        }
        current = parent;
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_function_query() {
        let query = function_query();
        assert!(query.contains("function_definition"));
        assert!(query.contains("@function"));
    }

    #[test]
    fn test_class_query() {
        let query = class_query();
        assert!(query.contains("class_definition"));
        assert!(query.contains("@class"));
    }

    // ==================== Inheritance Tests ====================

    #[test]
    fn test_extract_base_classes_single() {
        let mut parser = tree_sitter::Parser::new();
        parser.set_language(&tree_sitter_python::LANGUAGE.into()).unwrap();

        let code = b"class Dog(Animal):
    pass";
        let tree = parser.parse(code, None).unwrap();
        let root = tree.root_node();

        let class_node = root.child(0).unwrap();
        assert_eq!(class_node.kind(), "class_definition");

        let bases = extract_base_classes(class_node, code);
        assert_eq!(bases, vec!["Animal"]);
    }

    #[test]
    fn test_extract_base_classes_multiple() {
        let mut parser = tree_sitter::Parser::new();
        parser.set_language(&tree_sitter_python::LANGUAGE.into()).unwrap();

        let code = b"class MyClass(Base1, Base2, Base3):
    pass";
        let tree = parser.parse(code, None).unwrap();
        let root = tree.root_node();

        let class_node = root.child(0).unwrap();
        let bases = extract_base_classes(class_node, code);
        assert_eq!(bases.len(), 3);
        assert!(bases.contains(&"Base1".to_string()));
        assert!(bases.contains(&"Base2".to_string()));
        assert!(bases.contains(&"Base3".to_string()));
    }

    #[test]
    fn test_extract_base_classes_no_inheritance() {
        let mut parser = tree_sitter::Parser::new();
        parser.set_language(&tree_sitter_python::LANGUAGE.into()).unwrap();

        let code = b"class SimpleClass:
    pass";
        let tree = parser.parse(code, None).unwrap();
        let root = tree.root_node();

        let class_node = root.child(0).unwrap();
        let bases = extract_base_classes(class_node, code);
        assert!(bases.is_empty());
    }

    #[test]
    fn test_extract_base_classes_with_module_path() {
        let mut parser = tree_sitter::Parser::new();
        parser.set_language(&tree_sitter_python::LANGUAGE.into()).unwrap();

        let code = b"class MyRepo(django.db.models.Model):
    pass";
        let tree = parser.parse(code, None).unwrap();
        let root = tree.root_node();

        let class_node = root.child(0).unwrap();
        let bases = extract_base_classes(class_node, code);
        assert_eq!(bases.len(), 1);
        assert!(bases[0].contains("Model") || bases[0].contains("django"));
    }

    #[test]
    fn test_extract_base_classes_generic_type() {
        let mut parser = tree_sitter::Parser::new();
        parser.set_language(&tree_sitter_python::LANGUAGE.into()).unwrap();

        let code = b"class MyList(List[int]):
    pass";
        let tree = parser.parse(code, None).unwrap();
        let root = tree.root_node();

        let class_node = root.child(0).unwrap();
        let bases = extract_base_classes(class_node, code);
        assert!(!bases.is_empty());
    }

    #[test]
    fn test_extract_base_classes_abc() {
        let mut parser = tree_sitter::Parser::new();
        parser.set_language(&tree_sitter_python::LANGUAGE.into()).unwrap();

        let code = b"class MyAbstract(ABC):
    pass";
        let tree = parser.parse(code, None).unwrap();
        let root = tree.root_node();

        let class_node = root.child(0).unwrap();
        let bases = extract_base_classes(class_node, code);
        assert_eq!(bases, vec!["ABC"]);
    }
}
