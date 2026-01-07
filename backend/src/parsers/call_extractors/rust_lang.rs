//! Rust-specific call extraction.
//!
//! Handles extraction of:
//! - Function calls: `foo()`
//! - Method calls: `obj.method()`
//! - Associated function calls: `Type::function()`
//! - Trait method calls: `<Type as Trait>::method()`
//! - Macro invocations: `println!()`, `vec![]`
//! - Chained calls: `obj.a().b().c()`

#![allow(deprecated)]

use std::path::PathBuf;
use tree_sitter::Node;

use super::common::{count_arguments, node_text, CallExtractor, RawCallSite};
use crate::parsers::language_config::Language;
use crate::parsers::processor_traits::CallType;

/// Rust call extractor.
pub struct RustCallExtractor {
    /// Whether to extract macro invocations as calls.
    include_macros: bool,
}

impl RustCallExtractor {
    /// Create a new RustCallExtractor.
    pub fn new() -> Self {
        Self {
            include_macros: true,
        }
    }

    /// Create an extractor without macro extraction.
    pub fn without_macros() -> Self {
        Self {
            include_macros: false,
        }
    }

    /// Recursively extract all calls from a node and its children.
    fn extract_calls_recursive(&self, node: Node, source: &[u8], calls: &mut Vec<RawCallSite>) {
        match node.kind() {
            "call_expression" => {
                if let Some(call) = self.extract_call_expression(node, source) {
                    calls.push(call);
                }
            }
            "macro_invocation" if self.include_macros => {
                if let Some(call) = self.extract_macro_invocation(node, source) {
                    calls.push(call);
                }
            }
            _ => {}
        }

        // Recurse into children
        for child in node.named_children(&mut node.walk()) {
            self.extract_calls_recursive(child, source, calls);
        }
    }

    /// Extract a call expression (function call or associated function).
    fn extract_call_expression(&self, node: Node, source: &[u8]) -> Option<RawCallSite> {
        // call_expression has "function" and "arguments" fields
        let function_node = node.child_by_field_name("function")?;

        let arguments_node = node.child_by_field_name("arguments");
        let arguments_count = arguments_node
            .map(|args| count_arguments(args))
            .unwrap_or(0);

        let line = node.start_position().row + 1;
        let column = node.start_position().column;

        match function_node.kind() {
            "identifier" => {
                // Direct function call: foo()
                let name = node_text(function_node, source)?;
                Some(RawCallSite::direct(
                    name.to_string(),
                    line,
                    column,
                    arguments_count,
                ))
            }
            "scoped_identifier" => {
                // Associated function: Type::function() or std::mem::drop()
                self.extract_scoped_call(function_node, source, line, column, arguments_count)
            }
            "field_expression" => {
                // Method call: obj.method() - in Rust grammar, this is field_expression
                // field_expression has: value (identifier/expr) + field_identifier
                self.extract_field_expression_call(function_node, source, line, column, arguments_count)
            }
            "generic_function" => {
                // Generic function call: foo::<T>()
                let turbofish = function_node.child_by_field_name("function")?;
                let name = node_text(turbofish, source)?;
                Some(RawCallSite::direct(
                    name.to_string(),
                    line,
                    column,
                    arguments_count,
                ))
            }
            _ => {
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

    /// Extract a scoped identifier call (associated function).
    fn extract_scoped_call(
        &self,
        scoped_node: Node,
        source: &[u8],
        line: usize,
        column: usize,
        arguments_count: usize,
    ) -> Option<RawCallSite> {
        // scoped_identifier has "path" and "name" fields
        let path_node = scoped_node.child_by_field_name("path")?;
        let name_node = scoped_node.child_by_field_name("name")?;

        let function_name = node_text(name_node, source)?;
        let path = node_text(path_node, source)?;

        // Check if path is a type (starts with uppercase) - associated function
        if self.looks_like_type(path) {
            Some(RawCallSite::static_method(
                function_name.to_string(),
                path.to_string(),
                line,
                column,
                arguments_count,
            ))
        } else {
            // Module path: std::mem::drop()
            let full_name = format!("{}::{}", path, function_name);
            Some(RawCallSite::direct(
                full_name,
                line,
                column,
                arguments_count,
            ))
        }
    }

    /// Extract a method call from a field_expression (obj.method).
    /// In Rust's tree-sitter, method calls are: call_expression -> field_expression -> identifier + field_identifier
    fn extract_field_expression_call(
        &self,
        field_node: Node,
        source: &[u8],
        line: usize,
        column: usize,
        arguments_count: usize,
    ) -> Option<RawCallSite> {
        // field_expression structure:
        // - First child: the value/receiver (identifier or another expression)
        // - Named child with kind "field_identifier": the method name
        let mut receiver_node = None;
        let mut method_node = None;

        for child in field_node.children(&mut field_node.walk()) {
            if child.kind() == "field_identifier" {
                method_node = Some(child);
            } else if receiver_node.is_none() && child.is_named() {
                receiver_node = Some(child);
            }
        }

        let receiver_node = receiver_node?;
        let method_node = method_node?;

        let method_name = node_text(method_node, source)?;
        let receiver = node_text(receiver_node, source)?;

        // Check if chained (receiver is a call_expression)
        let is_chained = receiver_node.kind() == "call_expression";

        // Check for self.method()
        if receiver == "self" {
            return Some(RawCallSite {
                call_name: method_name.to_string(),
                call_type: CallType::Method,
                line,
                column,
                arguments_count,
                receiver: Some("self".to_string()),
                is_chained,
                constructor_class: None,
                callback_context: None,
            });
        }

        // Check if receiver looks like a type (for Type::method() style via field)
        // This is rare but possible in some patterns
        if self.looks_like_type(&receiver) {
            return Some(RawCallSite::static_method(
                method_name.to_string(),
                receiver.to_string(),
                line,
                column,
                arguments_count,
            ));
        }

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

    /// Extract a macro invocation.
    fn extract_macro_invocation(&self, node: Node, source: &[u8]) -> Option<RawCallSite> {
        // macro_invocation has "macro" field
        let macro_node = node.child_by_field_name("macro")?;
        let macro_name = node_text(macro_node, source)?;

        let line = node.start_position().row + 1;
        let column = node.start_position().column;

        // Add ! to indicate it's a macro
        Some(RawCallSite::direct(
            format!("{}!", macro_name),
            line,
            column,
            0, // Macro arguments are complex, skip counting
        ))
    }

    /// Check if a name looks like a type (PascalCase or Self).
    fn looks_like_type(&self, name: &str) -> bool {
        if name.is_empty() {
            return false;
        }
        if name == "Self" || name == "self" {
            return true;
        }
        let first_char = name.chars().next().unwrap();
        first_char.is_uppercase()
    }
}

impl Default for RustCallExtractor {
    fn default() -> Self {
        Self::new()
    }
}

impl CallExtractor for RustCallExtractor {
    fn extract_calls(&self, root: Node, source: &[u8], _file_path: &PathBuf) -> Vec<RawCallSite> {
        let mut calls = Vec::new();
        self.extract_calls_recursive(root, source, &mut calls);
        calls
    }

    fn language(&self) -> Language {
        Language::Rust
    }

    fn is_call_node(&self, node: &Node) -> bool {
        matches!(
            node.kind(),
            "call_expression" | "macro_invocation"
        )
    }

    fn extract_call_name(&self, node: Node, source: &[u8]) -> Option<String> {
        match node.kind() {
            "call_expression" => {
                let function_node = node.child_by_field_name("function")?;
                // For field_expression (method calls), extract just the method name
                if function_node.kind() == "field_expression" {
                    for child in function_node.children(&mut function_node.walk()) {
                        if child.kind() == "field_identifier" {
                            return node_text(child, source).map(|s| s.to_string());
                        }
                    }
                }
                node_text(function_node, source).map(|s| s.to_string())
            }
            "macro_invocation" => {
                let macro_node = node.child_by_field_name("macro")?;
                node_text(macro_node, source).map(|s| format!("{}!", s))
            }
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parsers::parser_pool::ParserPool;

    fn parse_rust(source: &str) -> tree_sitter::Tree {
        let pool = ParserPool::new();
        pool.parse(Language::Rust, source.as_bytes()).unwrap()
    }

    #[test]
    fn test_direct_function_call() {
        let source = "fn main() { foo(1, 2); }";
        let tree = parse_rust(source);
        let extractor = RustCallExtractor::new();
        let calls = extractor.extract_calls(tree.root_node(), source.as_bytes(), &PathBuf::new());

        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].call_name, "foo");
        assert_eq!(calls[0].call_type, CallType::Direct);
        assert_eq!(calls[0].arguments_count, 2);
    }

    #[test]
    fn test_method_call() {
        let source = "fn main() { obj.method(x); }";
        let tree = parse_rust(source);
        let extractor = RustCallExtractor::new();
        let calls = extractor.extract_calls(tree.root_node(), source.as_bytes(), &PathBuf::new());

        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].call_name, "method");
        assert_eq!(calls[0].call_type, CallType::Method);
        assert_eq!(calls[0].receiver, Some("obj".to_string()));
    }

    #[test]
    fn test_associated_function_call() {
        let source = "fn main() { String::new(); }";
        let tree = parse_rust(source);
        let extractor = RustCallExtractor::new();
        let calls = extractor.extract_calls(tree.root_node(), source.as_bytes(), &PathBuf::new());

        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].call_name, "new");
        assert_eq!(calls[0].call_type, CallType::StaticMethod);
        assert_eq!(calls[0].receiver, Some("String".to_string()));
    }

    #[test]
    fn test_module_path_call() {
        let source = "fn main() { std::mem::drop(x); }";
        let tree = parse_rust(source);
        let extractor = RustCallExtractor::new();
        let calls = extractor.extract_calls(tree.root_node(), source.as_bytes(), &PathBuf::new());

        assert_eq!(calls.len(), 1);
        // Module paths should be direct calls with full path
        assert!(calls[0].call_name.contains("drop"));
    }

    #[test]
    fn test_self_method_call() {
        let source = "impl Foo { fn bar(&self) { self.helper(); } }";
        let tree = parse_rust(source);
        let extractor = RustCallExtractor::new();
        let calls = extractor.extract_calls(tree.root_node(), source.as_bytes(), &PathBuf::new());

        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].call_name, "helper");
        assert_eq!(calls[0].receiver, Some("self".to_string()));
    }

    #[test]
    fn test_chained_calls() {
        let source = "fn main() { obj.a().b().c(); }";
        let tree = parse_rust(source);
        let extractor = RustCallExtractor::new();
        let calls = extractor.extract_calls(tree.root_node(), source.as_bytes(), &PathBuf::new());

        assert_eq!(calls.len(), 3);
        assert!(calls.iter().any(|c| c.call_name == "a"));
        assert!(calls.iter().any(|c| c.call_name == "b" && c.is_chained));
        assert!(calls.iter().any(|c| c.call_name == "c" && c.is_chained));
    }

    #[test]
    fn test_macro_invocation() {
        let source = "fn main() { println!(\"hello\"); }";
        let tree = parse_rust(source);
        let extractor = RustCallExtractor::new();
        let calls = extractor.extract_calls(tree.root_node(), source.as_bytes(), &PathBuf::new());

        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].call_name, "println!");
    }

    #[test]
    fn test_vec_macro() {
        let source = "fn main() { let v = vec![1, 2, 3]; }";
        let tree = parse_rust(source);
        let extractor = RustCallExtractor::new();
        let calls = extractor.extract_calls(tree.root_node(), source.as_bytes(), &PathBuf::new());

        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].call_name, "vec!");
    }

    #[test]
    fn test_without_macros() {
        let source = "fn main() { println!(\"hi\"); foo(); }";
        let tree = parse_rust(source);
        let extractor = RustCallExtractor::without_macros();
        let calls = extractor.extract_calls(tree.root_node(), source.as_bytes(), &PathBuf::new());

        // Should only find foo(), not println!
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].call_name, "foo");
    }
}
