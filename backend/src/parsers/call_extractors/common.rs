//! Common types and traits for call extraction.

#![allow(deprecated)]

use std::path::PathBuf;
use tree_sitter::Node;

use crate::parsers::callback_traverser::CallbackContext;
use crate::parsers::language_config::Language;
use crate::parsers::processor_traits::CallType;

/// Raw call site extracted from AST before resolution.
///
/// This represents a call as found in the source code, before we know
/// what function/method it actually calls.
#[derive(Debug, Clone)]
pub struct RawCallSite {
    /// The name/expression being called (may be simple or qualified).
    /// Examples: "foo", "obj.method", "Class.static_method"
    pub call_name: String,

    /// The type of call detected from AST structure.
    pub call_type: CallType,

    /// Line number where the call appears (1-indexed).
    pub line: usize,

    /// Column number where the call appears (0-indexed).
    pub column: usize,

    /// Number of arguments passed to the call.
    pub arguments_count: usize,

    /// The receiver/object if this is a method call.
    /// Example: For `obj.method()`, receiver is "obj"
    pub receiver: Option<String>,

    /// Whether this is a chained call (e.g., `a().b().c()`).
    pub is_chained: bool,

    /// For constructors, the class name being instantiated.
    pub constructor_class: Option<String>,

    /// Callback context if this call is inside a lambda/arrow function/callback body.
    /// Used for REQ-16: Callback Body Call Tracking.
    pub callback_context: Option<CallbackContext>,
}

impl RawCallSite {
    /// Create a new direct function call.
    pub fn direct(call_name: String, line: usize, column: usize, arguments_count: usize) -> Self {
        Self {
            call_name,
            call_type: CallType::Direct,
            line,
            column,
            arguments_count,
            receiver: None,
            is_chained: false,
            constructor_class: None,
            callback_context: None,
        }
    }

    /// Create a new method call.
    pub fn method(
        call_name: String,
        receiver: String,
        line: usize,
        column: usize,
        arguments_count: usize,
    ) -> Self {
        Self {
            call_name,
            call_type: CallType::Method,
            line,
            column,
            arguments_count,
            receiver: Some(receiver),
            is_chained: false,
            constructor_class: None,
            callback_context: None,
        }
    }

    /// Create a new constructor call.
    pub fn constructor(
        class_name: String,
        line: usize,
        column: usize,
        arguments_count: usize,
    ) -> Self {
        Self {
            call_name: class_name.clone(),
            call_type: CallType::Constructor,
            line,
            column,
            arguments_count,
            receiver: None,
            is_chained: false,
            constructor_class: Some(class_name),
            callback_context: None,
        }
    }

    /// Create a static method call.
    pub fn static_method(
        call_name: String,
        class_name: String,
        line: usize,
        column: usize,
        arguments_count: usize,
    ) -> Self {
        Self {
            call_name,
            call_type: CallType::StaticMethod,
            line,
            column,
            arguments_count,
            receiver: Some(class_name),
            is_chained: false,
            constructor_class: None,
            callback_context: None,
        }
    }

    /// Mark this call as part of a chain.
    pub fn with_chain(mut self) -> Self {
        self.is_chained = true;
        self
    }
}

/// Trait for language-specific call extraction.
///
/// Each language implements this trait to extract calls from its AST.
pub trait CallExtractor: Send + Sync {
    /// Extract all call sites from the given AST node.
    ///
    /// # Arguments
    /// * `root` - The root AST node to search within
    /// * `source` - The source code bytes
    /// * `file_path` - Path to the source file
    ///
    /// # Returns
    /// A vector of raw call sites found in the AST.
    fn extract_calls(&self, root: Node, source: &[u8], file_path: &PathBuf) -> Vec<RawCallSite>;

    /// Get the language this extractor handles.
    fn language(&self) -> Language;

    /// Check if a node represents a call expression.
    fn is_call_node(&self, node: &Node) -> bool;

    /// Extract the call target name from a call node.
    fn extract_call_name(&self, node: Node, source: &[u8]) -> Option<String>;
}

/// Helper to get text from a node.
pub fn node_text<'a>(node: Node<'a>, source: &'a [u8]) -> Option<&'a str> {
    let start = node.start_byte();
    let end = node.end_byte();
    if end <= source.len() {
        std::str::from_utf8(&source[start..end]).ok()
    } else {
        None
    }
}

/// Helper to count arguments in a call.
pub fn count_arguments(args_node: Node) -> usize {
    args_node
        .named_children(&mut args_node.walk())
        .filter(|child| {
            // Skip non-argument nodes like commas
            child.kind() != ","
        })
        .count()
}

/// Helper to find child node of a specific type.
pub fn find_child_of_type<'a>(node: Node<'a>, node_type: &str) -> Option<Node<'a>> {
    for child in node.children(&mut node.walk()) {
        if child.kind() == node_type {
            return Some(child);
        }
    }
    None
}

/// Helper to find named child of a specific type.
pub fn find_named_child_of_type<'a>(node: Node<'a>, node_type: &str) -> Option<Node<'a>> {
    for child in node.named_children(&mut node.walk()) {
        if child.kind() == node_type {
            return Some(child);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_raw_call_site_direct() {
        let call = RawCallSite::direct("foo".to_string(), 10, 5, 2);
        assert_eq!(call.call_name, "foo");
        assert_eq!(call.call_type, CallType::Direct);
        assert_eq!(call.line, 10);
        assert_eq!(call.column, 5);
        assert_eq!(call.arguments_count, 2);
        assert!(call.receiver.is_none());
    }

    #[test]
    fn test_raw_call_site_method() {
        let call = RawCallSite::method(
            "method".to_string(),
            "obj".to_string(),
            15,
            10,
            1,
        );
        assert_eq!(call.call_name, "method");
        assert_eq!(call.call_type, CallType::Method);
        assert_eq!(call.receiver, Some("obj".to_string()));
    }

    #[test]
    fn test_raw_call_site_constructor() {
        let call = RawCallSite::constructor("MyClass".to_string(), 20, 0, 0);
        assert_eq!(call.call_type, CallType::Constructor);
        assert_eq!(call.constructor_class, Some("MyClass".to_string()));
    }

    #[test]
    fn test_raw_call_site_chain() {
        let call = RawCallSite::method(
            "method".to_string(),
            "obj".to_string(),
            5,
            0,
            0,
        ).with_chain();
        assert!(call.is_chained);
    }
}
