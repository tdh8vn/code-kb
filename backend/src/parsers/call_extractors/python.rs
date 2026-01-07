//! Python-specific call extraction.
//!
//! Handles extraction of:
//! - Direct function calls: `foo()`
//! - Method calls: `obj.method()`
//! - Chained calls: `obj.a().b().c()`
//! - Constructor calls: `ClassName()`
//! - Super calls: `super().__init__()`
//! - Static/class method calls: `ClassName.method()`
//! - **Lambda callback body calls (REQ-16)**: Calls inside lambda expressions

#![allow(deprecated)]

use std::path::PathBuf;
use tree_sitter::Node;

use super::common::{count_arguments, node_text, CallExtractor, RawCallSite};
use crate::parsers::callback_traverser::{CallbackContext, CallbackType};
use crate::parsers::language_config::Language;
use crate::parsers::processor_traits::CallType;

/// Python call extractor.
pub struct PythonCallExtractor;

impl PythonCallExtractor {
    /// Create a new PythonCallExtractor.
    pub fn new() -> Self {
        Self
    }

    /// Recursively extract all calls from a node and its children.
    ///
    /// REQ-16: Also extracts calls from lambda expression bodies.
    fn extract_calls_recursive(
        &self,
        node: Node,
        source: &[u8],
        calls: &mut Vec<RawCallSite>,
    ) {
        self.extract_calls_recursive_with_context(node, source, calls, None);
    }

    /// Internal recursive extraction with callback context tracking (REQ-16).
    fn extract_calls_recursive_with_context(
        &self,
        node: Node,
        source: &[u8],
        calls: &mut Vec<RawCallSite>,
        parent_callback_context: Option<&CallbackContext>,
    ) {
        // Check if this node is a lambda
        if node.kind() == "lambda" {
            // REQ-16: Extract calls from lambda body
            self.extract_lambda_body_calls(node, source, calls, parent_callback_context);
            // Don't recurse into children - already handled in extract_lambda_body_calls
            return;
        }

        // Check if this node is a call
        if self.is_call_node(&node) {
            if let Some(mut call) = self.extract_call_from_node(node, source) {
                // Set callback context if we're inside a lambda
                if let Some(ctx) = parent_callback_context {
                    call.callback_context = Some(ctx.clone());
                }
                calls.push(call);
            }
        }

        // Recurse into children
        for child in node.named_children(&mut node.walk()) {
            self.extract_calls_recursive_with_context(child, source, calls, parent_callback_context);
        }
    }

    /// Extract a call from a call node.
    fn extract_call_from_node(&self, node: Node, source: &[u8]) -> Option<RawCallSite> {
        // Get the function being called (first child)
        let function_node = node.child_by_field_name("function")?;

        // Get arguments
        let arguments_node = node.child_by_field_name("arguments");
        let arguments_count = arguments_node
            .map(|args| count_arguments(args))
            .unwrap_or(0);

        let line = node.start_position().row + 1;
        let column = node.start_position().column;

        // Determine call type based on function node
        match function_node.kind() {
            "identifier" => {
                // Direct function call: foo()
                let name = node_text(function_node, source)?;

                // Check if it looks like a constructor (PascalCase)
                if self.looks_like_constructor(name) {
                    Some(RawCallSite::constructor(
                        name.to_string(),
                        line,
                        column,
                        arguments_count,
                    ))
                } else if name == "super" {
                    // super() call
                    Some(RawCallSite::direct(
                        "super".to_string(),
                        line,
                        column,
                        arguments_count,
                    ))
                } else {
                    Some(RawCallSite::direct(
                        name.to_string(),
                        line,
                        column,
                        arguments_count,
                    ))
                }
            }
            "attribute" => {
                // Method call: obj.method() or chained: obj.a().b()
                self.extract_attribute_call(function_node, source, line, column, arguments_count)
            }
            "subscript" => {
                // Subscript call: arr[0]() - rare but possible
                let call_name = node_text(function_node, source)?;
                Some(RawCallSite::direct(
                    call_name.to_string(),
                    line,
                    column,
                    arguments_count,
                ))
            }
            "call" => {
                // Nested call: func()() - calling result of a function
                // We'll extract the outer call, inner calls are handled recursively
                let call_name = node_text(function_node, source)?;
                Some(RawCallSite::direct(
                    call_name.to_string(),
                    line,
                    column,
                    arguments_count,
                ).with_chain())
            }
            "parenthesized_expression" => {
                // Lambda or wrapped call: (lambda x: x)()
                Some(RawCallSite::direct(
                    "<lambda>".to_string(),
                    line,
                    column,
                    arguments_count,
                ))
            }
            _ => {
                // Fallback: extract text as call name
                let call_name = node_text(function_node, source)?;
                Some(RawCallSite::direct(
                    call_name.to_string(),
                    line,
                    column,
                    arguments_count,
                ))
            }
        }
    }

    /// Extract a method call from an attribute node.
    fn extract_attribute_call(
        &self,
        attr_node: Node,
        source: &[u8],
        line: usize,
        column: usize,
        arguments_count: usize,
    ) -> Option<RawCallSite> {
        // attribute has "object" and "attribute" fields
        let object_node = attr_node.child_by_field_name("object")?;
        let attribute_node = attr_node.child_by_field_name("attribute")?;

        let method_name = node_text(attribute_node, source)?;
        let receiver = node_text(object_node, source)?;

        // Check if this is a chained call (object is itself a call)
        let is_chained = object_node.kind() == "call";

        // Check for super().method()
        if receiver == "super()" || (object_node.kind() == "call" && self.is_super_call(object_node, source)) {
            return Some(RawCallSite {
                call_name: format!("super.{}", method_name),
                call_type: CallType::Method,
                line,
                column,
                arguments_count,
                receiver: Some("super".to_string()),
                is_chained,
                constructor_class: None,
                callback_context: None,
            });
        }

        // Check if receiver looks like a class name (for static method calls)
        if self.looks_like_class_name(receiver) {
            return Some(RawCallSite::static_method(
                method_name.to_string(),
                receiver.to_string(),
                line,
                column,
                arguments_count,
            ));
        }

        // Regular method call
        let mut call = RawCallSite::method(
            method_name.to_string(),
            receiver.to_string(),
            line,
            column,
            arguments_count,
        );

        if is_chained {
            call = call.with_chain();
        }

        Some(call)
    }

    /// Check if a name looks like a constructor (PascalCase).
    fn looks_like_constructor(&self, name: &str) -> bool {
        if name.is_empty() {
            return false;
        }
        let first_char = name.chars().next().unwrap();

        // Single uppercase letter is a valid constructor name (e.g., D, A, X)
        if name.len() == 1 {
            return first_char.is_uppercase();
        }

        // Multi-character: starts with uppercase AND not all uppercase (exclude CONSTANTS)
        first_char.is_uppercase() && !name.chars().all(|c| c.is_uppercase() || c == '_')
    }

    /// Extract calls from lambda expression body (REQ-16).
    ///
    /// When encountering lambda expressions:
    /// 1. Generate synthetic name: `lambda_<line>_<col>`
    /// 2. Create CallbackContext with parent info
    /// 3. Recursively extract calls from body with context
    fn extract_lambda_body_calls(
        &self,
        lambda_node: Node,
        source: &[u8],
        calls: &mut Vec<RawCallSite>,
        parent_callback_context: Option<&CallbackContext>,
    ) {
        // Generate synthetic name for lambda
        let line = lambda_node.start_position().row + 1;
        let column = lambda_node.start_position().column;
        let synthetic_name = format!("lambda_{}_{}", line, column);

        // Create callback context
        // If we're already in a callback, nest the synthetic names
        let parent_function = if let Some(parent_ctx) = parent_callback_context {
            format!("{}.{}", parent_ctx.parent_function, parent_ctx.synthetic_name)
        } else {
            // Top-level lambda (not nested in another callback)
            "<unknown>".to_string()
        };

        let callback_context = CallbackContext {
            parent_function,
            callback_type: CallbackType::PythonLambda,
            synthetic_name: synthetic_name.clone(),
        };

        // Get lambda body
        let body_node = match lambda_node.child_by_field_name("body") {
            Some(body) => body,
            None => return, // No body to extract from
        };

        // Recursively extract calls from body with callback context
        self.extract_calls_recursive_with_context(body_node, source, calls, Some(&callback_context));
    }

    /// Check if a name looks like a class name (PascalCase).
    fn looks_like_class_name(&self, name: &str) -> bool {
        self.looks_like_constructor(name)
    }

    /// Check if a call node is a super() call.
    fn is_super_call(&self, call_node: Node, source: &[u8]) -> bool {
        if let Some(func) = call_node.child_by_field_name("function") {
            if let Some(text) = node_text(func, source) {
                return text == "super";
            }
        }
        false
    }
}

impl Default for PythonCallExtractor {
    fn default() -> Self {
        Self::new()
    }
}

impl CallExtractor for PythonCallExtractor {
    fn extract_calls(&self, root: Node, source: &[u8], _file_path: &PathBuf) -> Vec<RawCallSite> {
        let mut calls = Vec::new();
        self.extract_calls_recursive(root, source, &mut calls);
        calls
    }

    fn language(&self) -> Language {
        Language::Python
    }

    fn is_call_node(&self, node: &Node) -> bool {
        node.kind() == "call"
    }

    fn extract_call_name(&self, node: Node, source: &[u8]) -> Option<String> {
        if !self.is_call_node(&node) {
            return None;
        }

        let function_node = node.child_by_field_name("function")?;
        node_text(function_node, source).map(|s| s.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parsers::parser_pool::ParserPool;

    fn parse_python(source: &str) -> tree_sitter::Tree {
        let pool = ParserPool::new();
        pool.parse(Language::Python, source.as_bytes()).unwrap()
    }

    #[test]
    fn test_direct_function_call() {
        let source = "foo(1, 2)";
        let tree = parse_python(source);
        let extractor = PythonCallExtractor::new();
        let calls = extractor.extract_calls(tree.root_node(), source.as_bytes(), &PathBuf::new());

        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].call_name, "foo");
        assert_eq!(calls[0].call_type, CallType::Direct);
        assert_eq!(calls[0].arguments_count, 2);
    }

    #[test]
    fn test_method_call() {
        let source = "obj.method(x)";
        let tree = parse_python(source);
        let extractor = PythonCallExtractor::new();
        let calls = extractor.extract_calls(tree.root_node(), source.as_bytes(), &PathBuf::new());

        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].call_name, "method");
        assert_eq!(calls[0].call_type, CallType::Method);
        assert_eq!(calls[0].receiver, Some("obj".to_string()));
        assert_eq!(calls[0].arguments_count, 1);
    }

    #[test]
    fn test_constructor_call() {
        let source = "MyClass()";
        let tree = parse_python(source);
        let extractor = PythonCallExtractor::new();
        let calls = extractor.extract_calls(tree.root_node(), source.as_bytes(), &PathBuf::new());

        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].call_name, "MyClass");
        assert_eq!(calls[0].call_type, CallType::Constructor);
        assert_eq!(calls[0].constructor_class, Some("MyClass".to_string()));
    }

    #[test]
    fn test_static_method_call() {
        let source = "MyClass.static_method()";
        let tree = parse_python(source);
        let extractor = PythonCallExtractor::new();
        let calls = extractor.extract_calls(tree.root_node(), source.as_bytes(), &PathBuf::new());

        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].call_name, "static_method");
        assert_eq!(calls[0].call_type, CallType::StaticMethod);
        assert_eq!(calls[0].receiver, Some("MyClass".to_string()));
    }

    #[test]
    fn test_chained_calls() {
        let source = "obj.method1().method2()";
        let tree = parse_python(source);
        let extractor = PythonCallExtractor::new();
        let calls = extractor.extract_calls(tree.root_node(), source.as_bytes(), &PathBuf::new());

        // Should find 2 calls
        assert_eq!(calls.len(), 2);

        // The outer call should be marked as chained
        let method2_call = calls.iter().find(|c| c.call_name == "method2");
        assert!(method2_call.is_some());
        assert!(method2_call.unwrap().is_chained);
    }

    #[test]
    fn test_nested_function_calls() {
        let source = "outer(inner(x))";
        let tree = parse_python(source);
        let extractor = PythonCallExtractor::new();
        let calls = extractor.extract_calls(tree.root_node(), source.as_bytes(), &PathBuf::new());

        // Should find 2 calls: outer and inner
        assert_eq!(calls.len(), 2);
        assert!(calls.iter().any(|c| c.call_name == "outer"));
        assert!(calls.iter().any(|c| c.call_name == "inner"));
    }

    #[test]
    fn test_super_call() {
        let source = "super().__init__()";
        let tree = parse_python(source);
        let extractor = PythonCallExtractor::new();
        let calls = extractor.extract_calls(tree.root_node(), source.as_bytes(), &PathBuf::new());

        // Should find super() and super.__init__()
        assert!(calls.len() >= 1);

        // Find the __init__ call
        let init_call = calls.iter().find(|c| c.call_name.contains("__init__"));
        assert!(init_call.is_some());
    }

    #[test]
    fn test_multiple_calls_in_function() {
        let source = r#"
def foo():
    a()
    b.c()
    D()
"#;
        let tree = parse_python(source);
        let extractor = PythonCallExtractor::new();
        let calls = extractor.extract_calls(tree.root_node(), source.as_bytes(), &PathBuf::new());

        // Should find 3 calls
        assert_eq!(calls.len(), 3);
        assert!(calls.iter().any(|c| c.call_name == "a" && c.call_type == CallType::Direct));
        assert!(calls.iter().any(|c| c.call_name == "c" && c.call_type == CallType::Method));
        assert!(calls.iter().any(|c| c.call_name == "D" && c.call_type == CallType::Constructor));
    }

    #[test]
    fn test_call_with_no_arguments() {
        let source = "func()";
        let tree = parse_python(source);
        let extractor = PythonCallExtractor::new();
        let calls = extractor.extract_calls(tree.root_node(), source.as_bytes(), &PathBuf::new());

        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].arguments_count, 0);
    }

    #[test]
    fn test_looks_like_constructor() {
        let extractor = PythonCallExtractor::new();

        assert!(extractor.looks_like_constructor("MyClass"));
        assert!(extractor.looks_like_constructor("User"));
        assert!(extractor.looks_like_constructor("HTTPClient"));

        assert!(!extractor.looks_like_constructor("my_function"));
        assert!(!extractor.looks_like_constructor("lowercase"));
        assert!(!extractor.looks_like_constructor("CONSTANT")); // All uppercase
    }
}
