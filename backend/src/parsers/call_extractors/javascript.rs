//! JavaScript/TypeScript-specific call extraction.
//!
//! Handles extraction of:
//! - Direct function calls: `foo()`
//! - Method calls: `obj.method()`
//! - Constructor calls: `new ClassName()`
//! - IIFE (Immediately Invoked Function Expressions): `(function(){})()` or `(() => {})()`
//! - Chained calls: `obj.a().b().c()`
//! - Optional chaining: `obj?.method()`
//! - **Callback body calls (REQ-16)**: Calls inside arrow functions, function expressions, promise chains

#![allow(deprecated)]

use std::path::PathBuf;
use tree_sitter::Node;

use super::common::{count_arguments, node_text, CallExtractor, RawCallSite};
use crate::parsers::callback_traverser::{CallbackContext, CallbackType};
use crate::parsers::language_config::Language;
use crate::parsers::processor_traits::CallType;

/// JavaScript/TypeScript call extractor.
pub struct JavaScriptCallExtractor {
    /// Whether to handle TypeScript-specific syntax.
    typescript_mode: bool,
}

impl JavaScriptCallExtractor {
    /// Create a new JavaScript extractor.
    pub fn new() -> Self {
        Self {
            typescript_mode: false,
        }
    }

    /// Create a new TypeScript extractor.
    pub fn typescript() -> Self {
        Self {
            typescript_mode: true,
        }
    }

    /// Recursively extract all calls from a node and its children.
    ///
    /// REQ-16: Also extracts calls from callback bodies (arrow functions, function expressions).
    fn extract_calls_recursive(&self, node: Node, source: &[u8], calls: &mut Vec<RawCallSite>) {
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
        match node.kind() {
            "call_expression" => {
                if let Some(mut call) = self.extract_call_expression(node, source) {
                    // Set callback context if we're inside a callback
                    if let Some(ctx) = parent_callback_context {
                        call.callback_context = Some(ctx.clone());
                    }
                    calls.push(call);
                }
            }
            "new_expression" => {
                if let Some(mut call) = self.extract_new_expression(node, source) {
                    // Set callback context if we're inside a callback
                    if let Some(ctx) = parent_callback_context {
                        call.callback_context = Some(ctx.clone());
                    }
                    calls.push(call);
                }
            }
            "arrow_function" | "function_expression" => {
                // REQ-16: Extract calls from callback body
                self.extract_callback_body_calls(node, source, calls, parent_callback_context);
                // Don't recurse into children - already handled in extract_callback_body_calls
                return;
            }
            _ => {}
        }

        // Recurse into children
        for child in node.named_children(&mut node.walk()) {
            self.extract_calls_recursive_with_context(child, source, calls, parent_callback_context);
        }
    }

    /// Extract a call from a call_expression node.
    fn extract_call_expression(&self, node: Node, source: &[u8]) -> Option<RawCallSite> {
        // call_expression has "function" and "arguments" fields
        let function_node = node.child_by_field_name("function")?;

        // Get arguments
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
            "member_expression" => {
                // Method call: obj.method() or obj?.method()
                self.extract_member_call(function_node, source, line, column, arguments_count)
            }
            "optional_chain_expression" => {
                // Optional chaining: obj?.method()
                self.extract_optional_chain_call(function_node, source, line, column, arguments_count)
            }
            "parenthesized_expression" => {
                // IIFE: (function(){})() or (() => {})()
                self.extract_iife_call(function_node, source, line, column, arguments_count)
            }
            "function_expression" | "arrow_function" => {
                // Direct IIFE without parentheses
                Some(RawCallSite::direct(
                    format!("<iife_{}_{}>", line, column),
                    line,
                    column,
                    arguments_count,
                ))
            }
            "call_expression" => {
                // Chained call: func()()
                let call_name = node_text(function_node, source)?;
                Some(
                    RawCallSite::direct(call_name.to_string(), line, column, arguments_count)
                        .with_chain(),
                )
            }
            "subscript_expression" => {
                // arr[0]() - calling result of subscript
                let call_name = node_text(function_node, source)?;
                Some(RawCallSite::direct(
                    call_name.to_string(),
                    line,
                    column,
                    arguments_count,
                ))
            }
            _ => {
                // Fallback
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

    /// Extract a method call from a member_expression node.
    fn extract_member_call(
        &self,
        member_node: Node,
        source: &[u8],
        line: usize,
        column: usize,
        arguments_count: usize,
    ) -> Option<RawCallSite> {
        // member_expression has "object" and "property" fields
        let object_node = member_node.child_by_field_name("object")?;
        let property_node = member_node.child_by_field_name("property")?;

        let method_name = node_text(property_node, source)?;
        let receiver = node_text(object_node, source)?;

        // Check if chained (object is a call)
        let is_chained = object_node.kind() == "call_expression";

        // Check if receiver looks like a class (PascalCase) for static method detection
        if self.looks_like_class_name(receiver) {
            return Some(RawCallSite::static_method(
                method_name.to_string(),
                receiver.to_string(),
                line,
                column,
                arguments_count,
            ));
        }

        // Check for super.method()
        if receiver == "super" {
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

    /// Extract from optional chaining expression.
    fn extract_optional_chain_call(
        &self,
        node: Node,
        source: &[u8],
        line: usize,
        column: usize,
        arguments_count: usize,
    ) -> Option<RawCallSite> {
        // Optional chain contains member_expression or call_expression
        for child in node.named_children(&mut node.walk()) {
            if child.kind() == "member_expression" {
                return self.extract_member_call(child, source, line, column, arguments_count);
            }
        }

        // Fallback to extracting text
        let call_name = node_text(node, source)?;
        Some(RawCallSite::direct(
            call_name.to_string(),
            line,
            column,
            arguments_count,
        ))
    }

    /// Extract an IIFE call.
    fn extract_iife_call(
        &self,
        paren_node: Node,
        source: &[u8],
        line: usize,
        column: usize,
        arguments_count: usize,
    ) -> Option<RawCallSite> {
        // Check if the parenthesized expression contains a function
        for child in paren_node.named_children(&mut paren_node.walk()) {
            match child.kind() {
                "function_expression" | "function" => {
                    return Some(RawCallSite::direct(
                        format!("<iife_func_{}_{}>", line, column),
                        line,
                        column,
                        arguments_count,
                    ));
                }
                "arrow_function" => {
                    return Some(RawCallSite::direct(
                        format!("<iife_arrow_{}_{}>", line, column),
                        line,
                        column,
                        arguments_count,
                    ));
                }
                _ => {}
            }
        }

        // Not a function IIFE, fall back to text
        let call_name = node_text(paren_node, source)?;
        Some(RawCallSite::direct(
            call_name.to_string(),
            line,
            column,
            arguments_count,
        ))
    }

    /// Extract a constructor call from a new_expression node.
    fn extract_new_expression(&self, node: Node, source: &[u8]) -> Option<RawCallSite> {
        // new_expression has "constructor" and "arguments" fields
        let constructor_node = node.child_by_field_name("constructor")?;

        let arguments_node = node.child_by_field_name("arguments");
        let arguments_count = arguments_node
            .map(|args| count_arguments(args))
            .unwrap_or(0);

        let line = node.start_position().row + 1;
        let column = node.start_position().column;

        let class_name = node_text(constructor_node, source)?;
        Some(RawCallSite::constructor(
            class_name.to_string(),
            line,
            column,
            arguments_count,
        ))
    }

    /// Check if a name looks like a class name (PascalCase).
    fn looks_like_class_name(&self, name: &str) -> bool {
        if name.is_empty() {
            return false;
        }
        // Built-in objects that should be treated as classes
        let builtins = [
            "Array", "Object", "String", "Number", "Boolean", "Date", "Error",
            "Map", "Set", "WeakMap", "WeakSet", "Promise", "RegExp", "Symbol",
            "Math", "JSON", "console", "document", "window",
        ];
        if builtins.contains(&name) {
            return true;
        }

        let first_char = name.chars().next().unwrap();
        first_char.is_uppercase() && !name.chars().all(|c| c.is_uppercase() || c == '_')
    }

    /// Extract calls from callback function body (REQ-16).
    ///
    /// When encountering arrow functions or function expressions:
    /// 1. Generate synthetic name: `anonymous_<line>_<col>`
    /// 2. Create CallbackContext with parent info
    /// 3. Recursively extract calls from body with context
    fn extract_callback_body_calls(
        &self,
        callback_node: Node,
        source: &[u8],
        calls: &mut Vec<RawCallSite>,
        parent_callback_context: Option<&CallbackContext>,
    ) {
        // Generate synthetic name for anonymous callback
        let line = callback_node.start_position().row + 1;
        let column = callback_node.start_position().column;
        let synthetic_name = format!("anonymous_{}_{}", line, column);

        // Determine callback type
        let callback_type = match callback_node.kind() {
            "arrow_function" => CallbackType::ArrowFunction,
            "function_expression" => CallbackType::FunctionExpression,
            _ => return, // Not a callback
        };

        // Create callback context
        // If we're already in a callback, nest the synthetic names
        let parent_function = if let Some(parent_ctx) = parent_callback_context {
            format!("{}.{}", parent_ctx.parent_function, parent_ctx.synthetic_name)
        } else {
            // Top-level callback (not nested in another callback)
            // This will be filled in later when we know the enclosing function
            "<unknown>".to_string()
        };

        let callback_context = CallbackContext {
            parent_function,
            callback_type,
            synthetic_name: synthetic_name.clone(),
        };

        // Get callback body
        let body_node = match callback_node.child_by_field_name("body") {
            Some(body) => body,
            None => return, // No body to extract from
        };

        // Recursively extract calls from body with callback context
        self.extract_calls_recursive_with_context(body_node, source, calls, Some(&callback_context));
    }
}

impl Default for JavaScriptCallExtractor {
    fn default() -> Self {
        Self::new()
    }
}

impl CallExtractor for JavaScriptCallExtractor {
    fn extract_calls(&self, root: Node, source: &[u8], _file_path: &PathBuf) -> Vec<RawCallSite> {
        let mut calls = Vec::new();
        self.extract_calls_recursive(root, source, &mut calls);
        calls
    }

    fn language(&self) -> Language {
        if self.typescript_mode {
            Language::TypeScript
        } else {
            Language::JavaScript
        }
    }

    fn is_call_node(&self, node: &Node) -> bool {
        matches!(node.kind(), "call_expression" | "new_expression")
    }

    fn extract_call_name(&self, node: Node, source: &[u8]) -> Option<String> {
        match node.kind() {
            "call_expression" => {
                let function_node = node.child_by_field_name("function")?;
                node_text(function_node, source).map(|s| s.to_string())
            }
            "new_expression" => {
                let constructor_node = node.child_by_field_name("constructor")?;
                node_text(constructor_node, source).map(|s| s.to_string())
            }
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parsers::parser_pool::ParserPool;

    fn parse_js(source: &str) -> tree_sitter::Tree {
        let pool = ParserPool::new();
        pool.parse(Language::JavaScript, source.as_bytes()).unwrap()
    }

    #[test]
    fn test_direct_function_call() {
        let source = "foo(1, 2)";
        let tree = parse_js(source);
        let extractor = JavaScriptCallExtractor::new();
        let calls = extractor.extract_calls(tree.root_node(), source.as_bytes(), &PathBuf::new());

        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].call_name, "foo");
        assert_eq!(calls[0].call_type, CallType::Direct);
        assert_eq!(calls[0].arguments_count, 2);
    }

    #[test]
    fn test_method_call() {
        let source = "obj.method(x)";
        let tree = parse_js(source);
        let extractor = JavaScriptCallExtractor::new();
        let calls = extractor.extract_calls(tree.root_node(), source.as_bytes(), &PathBuf::new());

        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].call_name, "method");
        assert_eq!(calls[0].call_type, CallType::Method);
        assert_eq!(calls[0].receiver, Some("obj".to_string()));
    }

    #[test]
    fn test_constructor_call() {
        let source = "new MyClass()";
        let tree = parse_js(source);
        let extractor = JavaScriptCallExtractor::new();
        let calls = extractor.extract_calls(tree.root_node(), source.as_bytes(), &PathBuf::new());

        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].call_name, "MyClass");
        assert_eq!(calls[0].call_type, CallType::Constructor);
    }

    #[test]
    fn test_static_method_call() {
        let source = "Array.isArray(x)";
        let tree = parse_js(source);
        let extractor = JavaScriptCallExtractor::new();
        let calls = extractor.extract_calls(tree.root_node(), source.as_bytes(), &PathBuf::new());

        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].call_name, "isArray");
        assert_eq!(calls[0].call_type, CallType::StaticMethod);
        assert_eq!(calls[0].receiver, Some("Array".to_string()));
    }

    #[test]
    fn test_chained_calls() {
        let source = "obj.method1().method2()";
        let tree = parse_js(source);
        let extractor = JavaScriptCallExtractor::new();
        let calls = extractor.extract_calls(tree.root_node(), source.as_bytes(), &PathBuf::new());

        assert_eq!(calls.len(), 2);
        assert!(calls.iter().any(|c| c.call_name == "method1"));
        assert!(calls.iter().any(|c| c.call_name == "method2" && c.is_chained));
    }

    #[test]
    fn test_iife_function() {
        let source = "(function() { return 1; })()";
        let tree = parse_js(source);
        let extractor = JavaScriptCallExtractor::new();
        let calls = extractor.extract_calls(tree.root_node(), source.as_bytes(), &PathBuf::new());

        assert_eq!(calls.len(), 1);
        assert!(calls[0].call_name.contains("iife_func"));
    }

    #[test]
    fn test_iife_arrow() {
        let source = "(() => { return 1; })()";
        let tree = parse_js(source);
        let extractor = JavaScriptCallExtractor::new();
        let calls = extractor.extract_calls(tree.root_node(), source.as_bytes(), &PathBuf::new());

        assert_eq!(calls.len(), 1);
        assert!(calls[0].call_name.contains("iife_arrow"));
    }

    #[test]
    fn test_nested_calls() {
        let source = "outer(inner(x))";
        let tree = parse_js(source);
        let extractor = JavaScriptCallExtractor::new();
        let calls = extractor.extract_calls(tree.root_node(), source.as_bytes(), &PathBuf::new());

        assert_eq!(calls.len(), 2);
        assert!(calls.iter().any(|c| c.call_name == "outer"));
        assert!(calls.iter().any(|c| c.call_name == "inner"));
    }

    #[test]
    fn test_console_log() {
        let source = "console.log('hello')";
        let tree = parse_js(source);
        let extractor = JavaScriptCallExtractor::new();
        let calls = extractor.extract_calls(tree.root_node(), source.as_bytes(), &PathBuf::new());

        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].call_name, "log");
        // console is a builtin, so should be static method
        assert_eq!(calls[0].call_type, CallType::StaticMethod);
    }
}
