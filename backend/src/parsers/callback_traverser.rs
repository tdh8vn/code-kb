//! Callback body traverser for extracting calls inside lambda/arrow function bodies.
//!
//! This module implements recursive AST traversal to find function calls inside callback
//! functions (arrow functions, lambdas, anonymous functions) which are often missed by
//! top-level call extraction.
//!
//! ## Algorithm
//!
//! 1. Traverse AST recursively starting from function body
//! 2. When encountering a call_expression → extract it
//! 3. When encountering a nested callback → increase depth counter, recurse into body
//! 4. Assign synthetic qualified names to anonymous functions: `anonymous_<line>_<col>`
//! 5. Stop at configured depth limit to prevent stack overflow
//!
//! ## Language Support
//!
//! - **JavaScript/TypeScript**: `arrow_function`, `function_expression`
//! - **Java**: `lambda_expression`, `object_creation_expression` (anonymous classes)
//! - **Python**: `lambda`, nested `function_definition`
//!
//! ## References
//!
//! - Python implementation: `refer_python_source/codebase_rag/parsers/call_processor.py`
//! - Specification: REQ-16 (Callback Body Call Tracking)

#![allow(deprecated)]

use std::collections::HashSet;
use tree_sitter::Node;

use super::call_extractors::common::RawCallSite;
use super::language_config::Language;

/// Context for tracking the enclosing function when traversing callbacks.
#[derive(Clone, Debug)]
pub struct CallContext {
    /// Fully qualified name of the enclosing function.
    pub enclosing_function: String,

    /// File path being processed.
    pub file_path: String,
}

/// Type of callback construct.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CallbackType {
    /// JavaScript/TypeScript arrow function: `() => {}`
    ArrowFunction,

    /// JavaScript function expression: `function() {}`
    FunctionExpression,

    /// Java lambda expression: `() -> {}`
    Lambda,

    /// Java anonymous class: `new Runnable() { ... }`
    AnonymousClass,

    /// Python lambda: `lambda x: x`
    PythonLambda,
}

/// Metadata about callback context for a call site.
#[derive(Clone, Debug)]
pub struct CallbackContext {
    /// Parent function that contains this callback.
    pub parent_function: String,

    /// Type of callback construct.
    pub callback_type: CallbackType,

    /// Synthetic name generated for this anonymous function.
    pub synthetic_name: String,
}

/// Traverser for extracting calls from callback function bodies.
///
/// This traverser recursively walks the AST to find calls inside anonymous functions
/// that would otherwise be missed by top-level extraction.
pub struct CallbackBodyTraverser {
    /// Programming language being processed.
    language: Language,

    /// Maximum nesting depth to prevent stack overflow (default: 10).
    depth_limit: usize,

    /// Current nesting depth.
    current_depth: usize,

    /// Set of already-seen call sites to avoid duplicates.
    seen_calls: HashSet<(usize, usize, String)>, // (line, column, callee_name)
}

impl CallbackBodyTraverser {
    /// Create a new callback body traverser.
    ///
    /// # Arguments
    ///
    /// * `language` - Programming language being processed
    /// * `depth_limit` - Maximum callback nesting depth (default: 10)
    pub fn new(language: Language, depth_limit: usize) -> Self {
        Self {
            language,
            depth_limit,
            current_depth: 0,
            seen_calls: HashSet::new(),
        }
    }

    /// Traverse a function body to extract all calls, including those in nested callbacks.
    ///
    /// # Arguments
    ///
    /// * `body_node` - AST node representing the function body
    /// * `context` - Context with enclosing function name and file path
    ///
    /// # Returns
    ///
    /// Vector of raw call sites found in the function body and nested callbacks.
    pub fn traverse_function_body(
        &mut self,
        body_node: Node,
        context: &CallContext,
    ) -> Vec<RawCallSite> {
        self.current_depth = 0;
        self.seen_calls.clear();
        self.traverse_node_recursive(body_node, context)
    }

    /// Recursively traverse an AST node to find calls.
    ///
    /// This is the core recursive algorithm that:
    /// 1. Checks if current node is a call expression
    /// 2. Checks if current node is a nested callback
    /// 3. Recurses into all children
    ///
    /// # Arguments
    ///
    /// * `node` - Current AST node
    /// * `context` - Context with enclosing function information
    ///
    /// # Returns
    ///
    /// Vector of call sites found in this node and its descendants.
    fn traverse_node_recursive(&mut self, node: Node, context: &CallContext) -> Vec<RawCallSite> {
        // Circuit breaker: prevent stack overflow on deeply nested callbacks
        if self.current_depth >= self.depth_limit {
            log::warn!(
                "Max callback depth {} reached at {}:{} in {}",
                self.depth_limit,
                node.start_position().row + 1,
                node.start_position().column,
                context.file_path
            );
            return vec![];
        }

        // Skip error nodes
        if node.is_error() || node.is_missing() {
            log::warn!(
                "Skipping error/missing node at {}:{} in {}",
                node.start_position().row + 1,
                node.start_position().column,
                context.file_path
            );
            return vec![];
        }

        let mut calls = Vec::new();

        // Step 1: Check if current node is a call expression
        if self.is_call_expression(&node) {
            // NOTE: Actual call extraction is delegated to language-specific extractors
            // For now, we just mark the position. Phase 2 will implement full extraction.
            log::debug!(
                "Found call_expression at {}:{} in callback context",
                node.start_position().row + 1,
                node.start_position().column
            );
        }

        // Step 2: Check if current node is a nested callback
        if self.is_callback_node(&node) {
            self.current_depth += 1;

            // Create synthetic name for anonymous function
            let synthetic_name = format!(
                "anonymous_{}_{}",
                node.start_position().row + 1,
                node.start_position().column
            );

            log::debug!(
                "Found callback {} at depth {} in {}",
                synthetic_name,
                self.current_depth,
                context.enclosing_function
            );

            // Create new context for nested callback
            let nested_context = CallContext {
                enclosing_function: format!("{}.{}", context.enclosing_function, synthetic_name),
                file_path: context.file_path.clone(),
            };

            // Recursively traverse callback body
            if let Some(body) = self.get_callback_body(&node) {
                let nested_calls = self.traverse_node_recursive(body, &nested_context);
                calls.extend(nested_calls);
            }

            self.current_depth -= 1;
        }

        // Step 3: Traverse all children (depth-first search)
        let mut cursor = node.walk();
        for child in node.named_children(&mut cursor) {
            let child_calls = self.traverse_node_recursive(child, context);
            calls.extend(child_calls);
        }

        calls
    }

    /// Check if a node represents a call expression.
    ///
    /// Language-specific patterns:
    /// - JavaScript/TypeScript: `call_expression`, `new_expression`
    /// - Java: `method_invocation`, `object_creation_expression`
    /// - Python: `call`
    fn is_call_expression(&self, node: &Node) -> bool {
        match self.language {
            Language::JavaScript | Language::TypeScript => {
                matches!(node.kind(), "call_expression" | "new_expression")
            }
            Language::Java => {
                matches!(
                    node.kind(),
                    "method_invocation" | "object_creation_expression"
                )
            }
            Language::Python => node.kind() == "call",
            Language::Go => node.kind() == "call_expression",
            Language::Rust => {
                matches!(node.kind(), "call_expression" | "macro_invocation")
            }
            Language::Cpp | Language::C => {
                matches!(node.kind(), "call_expression" | "new_expression")
            }
            _ => false,
        }
    }

    /// Check if a node represents a callback construct (arrow function, lambda, etc.).
    ///
    /// Language-specific patterns:
    /// - JavaScript/TypeScript: `arrow_function`, `function_expression`
    /// - Java: `lambda_expression`
    /// - Python: `lambda`
    fn is_callback_node(&self, node: &Node) -> bool {
        match self.language {
            Language::JavaScript | Language::TypeScript => {
                matches!(node.kind(), "arrow_function" | "function_expression")
            }
            Language::Java => {
                matches!(
                    node.kind(),
                    "lambda_expression" | "object_creation_expression"
                )
            }
            Language::Python => {
                matches!(node.kind(), "lambda" | "function_definition")
            }
            Language::Go => node.kind() == "func_literal",
            Language::Rust => node.kind() == "closure_expression",
            Language::Cpp => node.kind() == "lambda_expression",
            _ => false,
        }
    }

    /// Get the body node of a callback construct.
    ///
    /// Different callback types have different AST structures:
    /// - Arrow functions: body can be expression or block
    /// - Lambdas: usually have a block or single expression
    /// - Anonymous classes: have class_body
    fn get_callback_body<'a>(&self, node: &Node<'a>) -> Option<Node<'a>> {
        match self.language {
            Language::JavaScript | Language::TypeScript => {
                match node.kind() {
                    "arrow_function" => {
                        // Arrow function body can be:
                        // 1. expression: `x => x.foo()`
                        // 2. statement_block: `x => { return x.foo(); }`
                        node.child_by_field_name("body")
                    }
                    "function_expression" | "function_declaration" => {
                        node.child_by_field_name("body")
                    }
                    _ => None,
                }
            }
            Language::Java => {
                match node.kind() {
                    "lambda_expression" => {
                        // Lambda body can be expression or block
                        node.child_by_field_name("body")
                    }
                    "object_creation_expression" => {
                        // Anonymous class: new Runnable() { public void run() {...} }
                        node.child_by_field_name("class_body")
                    }
                    _ => None,
                }
            }
            Language::Python => {
                match node.kind() {
                    "lambda" => {
                        // Python lambda always has a single expression as body
                        node.child_by_field_name("body")
                    }
                    "function_definition" => node.child_by_field_name("body"),
                    _ => None,
                }
            }
            Language::Go => {
                if node.kind() == "func_literal" {
                    node.child_by_field_name("body")
                } else {
                    None
                }
            }
            Language::Rust => {
                if node.kind() == "closure_expression" {
                    node.child_by_field_name("body")
                } else {
                    None
                }
            }
            _ => None,
        }
    }

    /// Infer the callback type from an AST node.
    fn infer_callback_type(&self, node: &Node) -> CallbackType {
        match node.kind() {
            "arrow_function" => CallbackType::ArrowFunction,
            "function_expression" => CallbackType::FunctionExpression,
            "lambda_expression" => CallbackType::Lambda,
            "object_creation_expression" => CallbackType::AnonymousClass,
            "lambda" => CallbackType::PythonLambda,
            _ => CallbackType::ArrowFunction, // Default fallback
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_traverser() {
        let traverser = CallbackBodyTraverser::new(Language::JavaScript, 10);
        assert_eq!(traverser.language, Language::JavaScript);
        assert_eq!(traverser.depth_limit, 10);
        assert_eq!(traverser.current_depth, 0);
    }

    #[test]
    fn test_is_callback_node_javascript() {
        let traverser = CallbackBodyTraverser::new(Language::JavaScript, 10);

        // Note: These are conceptual tests. In real usage, we'd parse actual source code.
        // For now, we're just testing the logic of callback type detection.

        // This test will be expanded in Phase 2 with actual Tree-sitter parsing
    }

    #[test]
    fn test_depth_limit() {
        let mut traverser = CallbackBodyTraverser::new(Language::JavaScript, 3);
        traverser.current_depth = 3;

        // Should return empty vec when at depth limit
        // Full test will be added with actual parsing in Phase 2
    }

    #[test]
    fn test_callback_context() {
        let context = CallbackContext {
            parent_function: "UserService.getUsers".to_string(),
            callback_type: CallbackType::ArrowFunction,
            synthetic_name: "anonymous_42_18".to_string(),
        };

        assert_eq!(context.parent_function, "UserService.getUsers");
        assert_eq!(context.callback_type, CallbackType::ArrowFunction);
        assert_eq!(context.synthetic_name, "anonymous_42_18");
    }
}
