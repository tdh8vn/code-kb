//! Java-specific call extraction.
//!
//! Handles extraction of:
//! - Method invocations: `obj.method()`
//! - Constructor calls: `new ClassName()`
//! - Static method calls: `ClassName.staticMethod()`
//! - Super calls: `super.method()`, `super()`
//! - This calls: `this.method()`, `this()`
//! - Chained calls: `obj.a().b().c()`

use std::path::PathBuf;
use tree_sitter::Node;

use super::common::{count_arguments, node_text, CallExtractor, RawCallSite};
use crate::parsers::callback_traverser::{CallbackContext, CallbackType};
use crate::parsers::language_config::Language;
use crate::parsers::processor_traits::CallType;

/// Java call extractor.
pub struct JavaCallExtractor;

impl JavaCallExtractor {
    /// Create a new JavaCallExtractor.
    pub fn new() -> Self {
        Self
    }

    /// Recursively extract all calls from a node and its children.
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
        // Check if this node is a lambda expression
        if node.kind() == "lambda_expression" {
            self.extract_lambda_body_calls(node, source, calls, parent_callback_context);
            return; // Don't recurse further - lambda body already handled
        }

        match node.kind() {
            "method_invocation" => {
                if let Some(mut call) = self.extract_method_invocation(node, source) {
                    // Set callback context if we're inside a callback (REQ-16)
                    if let Some(ctx) = parent_callback_context {
                        call.callback_context = Some(ctx.clone());
                    }
                    calls.push(call);
                }
            }
            "object_creation_expression" => {
                // Check if this is an anonymous class by looking for class_body child node
                let mut class_body_node = None;
                let mut cursor = node.walk();
                for child in node.named_children(&mut cursor) {
                    if child.kind() == "class_body" {
                        class_body_node = Some(child);
                        break;
                    }
                }

                if let Some(class_body) = class_body_node {
                    // Anonymous class: extract both constructor and body calls
                    self.extract_anonymous_class_calls(node, class_body, source, calls, parent_callback_context);
                    return; // Don't recurse - anonymous class already handled
                } else {
                    // Regular object creation
                    if let Some(mut call) = self.extract_object_creation(node, source) {
                        // Set callback context if we're inside a callback (REQ-16)
                        if let Some(ctx) = parent_callback_context {
                            call.callback_context = Some(ctx.clone());
                        }
                        calls.push(call);
                    }
                }
            }
            "explicit_constructor_invocation" => {
                if let Some(mut call) = self.extract_explicit_constructor(node, source) {
                    // Set callback context if we're inside a callback (REQ-16)
                    if let Some(ctx) = parent_callback_context {
                        call.callback_context = Some(ctx.clone());
                    }
                    calls.push(call);
                }
            }
            _ => {}
        }

        // Recurse into children
        for child in node.named_children(&mut node.walk()) {
            self.extract_calls_recursive_with_context(child, source, calls, parent_callback_context);
        }
    }

    /// Extract calls from lambda expression body (REQ-16).
    ///
    /// Example: `.filter(user -> user.isActive())`
    /// Should track: user.isActive()
    fn extract_lambda_body_calls(
        &self,
        lambda_node: Node,
        source: &[u8],
        calls: &mut Vec<RawCallSite>,
        parent_callback_context: Option<&CallbackContext>,
    ) {
        let line = lambda_node.start_position().row + 1;
        let column = lambda_node.start_position().column;
        let synthetic_name = format!("lambda_{}_{}", line, column);

        // Create callback context for this lambda
        let callback_context = CallbackContext {
            parent_function: if let Some(parent_ctx) = parent_callback_context {
                format!("{}.{}", parent_ctx.parent_function, synthetic_name)
            } else {
                synthetic_name.clone()
            },
            callback_type: CallbackType::Lambda,
            synthetic_name: synthetic_name.clone(),
        };

        // Lambda has a "body" field which can be an expression or block
        if let Some(body_node) = lambda_node.child_by_field_name("body") {
            self.extract_calls_recursive_with_context(body_node, source, calls, Some(&callback_context));
        }
    }

    /// Extract calls from anonymous class body (REQ-16).
    ///
    /// Example: `new Runnable() { public void run() { processData(); } }`
    /// Should track: processData()
    fn extract_anonymous_class_calls(
        &self,
        object_creation_node: Node,
        class_body: Node,
        source: &[u8],
        calls: &mut Vec<RawCallSite>,
        parent_callback_context: Option<&CallbackContext>,
    ) {
        let line = object_creation_node.start_position().row + 1;
        let column = object_creation_node.start_position().column;

        // Get the class name from the type field
        let class_name = if let Some(type_node) = object_creation_node.child_by_field_name("type") {
            self.extract_type_name(type_node, source)
                .unwrap_or_else(|| "Anonymous".to_string())
        } else {
            "Anonymous".to_string()
        };

        let synthetic_name = format!("anonymous_{}_{}_{}", class_name, line, column);

        // Create callback context for this anonymous class
        let callback_context = CallbackContext {
            parent_function: if let Some(parent_ctx) = parent_callback_context {
                format!("{}.{}", parent_ctx.parent_function, synthetic_name)
            } else {
                synthetic_name.clone()
            },
            callback_type: CallbackType::AnonymousClass,
            synthetic_name: synthetic_name.clone(),
        };

        // First, add the constructor call itself
        if let Some(mut call) = self.extract_object_creation(object_creation_node, source) {
            // Set parent callback context if exists
            if let Some(ctx) = parent_callback_context {
                call.callback_context = Some(ctx.clone());
            }
            calls.push(call);
        }

        // Then extract calls from the anonymous class body with callback context
        self.extract_calls_recursive_with_context(class_body, source, calls, Some(&callback_context));
    }

    /// Extract a method invocation.
    fn extract_method_invocation(&self, node: Node, source: &[u8]) -> Option<RawCallSite> {
        // method_invocation has:
        // - "object" field (optional - the receiver)
        // - "name" field (the method name)
        // - "arguments" field

        let name_node = node.child_by_field_name("name")?;
        let method_name = node_text(name_node, source)?;

        let arguments_node = node.child_by_field_name("arguments");
        let arguments_count = arguments_node
            .map(|args| count_arguments(args))
            .unwrap_or(0);

        let line = node.start_position().row + 1;
        let column = node.start_position().column;

        // Check if there's an object (receiver)
        if let Some(object_node) = node.child_by_field_name("object") {
            let receiver = node_text(object_node, source)?;

            // Check for chained call
            let is_chained = object_node.kind() == "method_invocation";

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

            // Check for this.method()
            if receiver == "this" {
                return Some(RawCallSite {
                    call_name: method_name.to_string(),
                    call_type: CallType::Method,
                    line,
                    column,
                    arguments_count,
                    receiver: Some("this".to_string()),
                    is_chained,
                    constructor_class: None,
                    callback_context: None,
                });
            }

            // Check if receiver looks like a class name (for static calls)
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
        } else {
            // No receiver - this is an unqualified call (same class or static import)
            Some(RawCallSite::direct(
                method_name.to_string(),
                line,
                column,
                arguments_count,
            ))
        }
    }

    /// Extract object creation (constructor call).
    fn extract_object_creation(&self, node: Node, source: &[u8]) -> Option<RawCallSite> {
        // object_creation_expression has:
        // - "type" field (the class being instantiated)
        // - "arguments" field

        let type_node = node.child_by_field_name("type")?;
        let class_name = self.extract_type_name(type_node, source)?;

        let arguments_node = node.child_by_field_name("arguments");
        let arguments_count = arguments_node
            .map(|args| count_arguments(args))
            .unwrap_or(0);

        let line = node.start_position().row + 1;
        let column = node.start_position().column;

        Some(RawCallSite::constructor(
            class_name,
            line,
            column,
            arguments_count,
        ))
    }

    /// Extract explicit constructor invocation (super() or this()).
    fn extract_explicit_constructor(&self, node: Node, source: &[u8]) -> Option<RawCallSite> {
        // explicit_constructor_invocation has a constructor identifier: "super" or "this"
        let text = node_text(node, source)?;

        let arguments_node = node.child_by_field_name("arguments");
        let arguments_count = arguments_node
            .map(|args| count_arguments(args))
            .unwrap_or(0);

        let line = node.start_position().row + 1;
        let column = node.start_position().column;

        if text.starts_with("super") {
            Some(RawCallSite::direct(
                "super".to_string(),
                line,
                column,
                arguments_count,
            ))
        } else if text.starts_with("this") {
            Some(RawCallSite::direct(
                "this".to_string(),
                line,
                column,
                arguments_count,
            ))
        } else {
            None
        }
    }

    /// Extract type name, handling generic types.
    fn extract_type_name(&self, type_node: Node, source: &[u8]) -> Option<String> {
        match type_node.kind() {
            "type_identifier" | "identifier" => {
                node_text(type_node, source).map(|s| s.to_string())
            }
            "generic_type" => {
                // For List<String>, extract just "List"
                let identifier = type_node.child_by_field_name("identifier")?;
                node_text(identifier, source).map(|s| s.to_string())
            }
            "scoped_type_identifier" => {
                // For com.example.ClassName, get the full path
                node_text(type_node, source).map(|s| s.to_string())
            }
            _ => node_text(type_node, source).map(|s| s.to_string()),
        }
    }

    /// Check if a name looks like a class name (PascalCase).
    fn looks_like_class_name(&self, name: &str) -> bool {
        if name.is_empty() {
            return false;
        }
        // Common Java builtin classes
        let builtins = [
            "System", "String", "Integer", "Double", "Float", "Long", "Short",
            "Byte", "Character", "Boolean", "Object", "Class", "Math", "Arrays",
            "Collections", "List", "Map", "Set", "Optional", "Stream",
        ];
        if builtins.contains(&name) {
            return true;
        }

        let first_char = name.chars().next().unwrap();
        first_char.is_uppercase()
    }
}

impl Default for JavaCallExtractor {
    fn default() -> Self {
        Self::new()
    }
}

impl CallExtractor for JavaCallExtractor {
    fn extract_calls(&self, root: Node, source: &[u8], _file_path: &PathBuf) -> Vec<RawCallSite> {
        let mut calls = Vec::new();
        self.extract_calls_recursive(root, source, &mut calls);
        calls
    }

    fn language(&self) -> Language {
        Language::Java
    }

    fn is_call_node(&self, node: &Node) -> bool {
        matches!(
            node.kind(),
            "method_invocation" | "object_creation_expression" | "explicit_constructor_invocation"
        )
    }

    fn extract_call_name(&self, node: Node, source: &[u8]) -> Option<String> {
        match node.kind() {
            "method_invocation" => {
                let name_node = node.child_by_field_name("name")?;
                node_text(name_node, source).map(|s| s.to_string())
            }
            "object_creation_expression" => {
                let type_node = node.child_by_field_name("type")?;
                self.extract_type_name(type_node, source)
            }
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parsers::parser_pool::ParserPool;

    fn parse_java(source: &str) -> tree_sitter::Tree {
        let pool = ParserPool::new();
        pool.parse(Language::Java, source.as_bytes()).unwrap()
    }

    #[test]
    fn test_method_invocation_simple() {
        let source = "class Test { void test() { doSomething(); } }";
        let tree = parse_java(source);
        let extractor = JavaCallExtractor::new();
        let calls = extractor.extract_calls(tree.root_node(), source.as_bytes(), &PathBuf::new());

        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].call_name, "doSomething");
        assert_eq!(calls[0].call_type, CallType::Direct);
    }

    #[test]
    fn test_method_invocation_with_receiver() {
        let source = "class Test { void test() { obj.method(x); } }";
        let tree = parse_java(source);
        let extractor = JavaCallExtractor::new();
        let calls = extractor.extract_calls(tree.root_node(), source.as_bytes(), &PathBuf::new());

        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].call_name, "method");
        assert_eq!(calls[0].call_type, CallType::Method);
        assert_eq!(calls[0].receiver, Some("obj".to_string()));
    }

    #[test]
    fn test_static_method_call() {
        let source = "class Test { void test() { Math.abs(-5); } }";
        let tree = parse_java(source);
        let extractor = JavaCallExtractor::new();
        let calls = extractor.extract_calls(tree.root_node(), source.as_bytes(), &PathBuf::new());

        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].call_name, "abs");
        assert_eq!(calls[0].call_type, CallType::StaticMethod);
        assert_eq!(calls[0].receiver, Some("Math".to_string()));
    }

    #[test]
    fn test_constructor_call() {
        let source = "class Test { void test() { new ArrayList(); } }";
        let tree = parse_java(source);
        let extractor = JavaCallExtractor::new();
        let calls = extractor.extract_calls(tree.root_node(), source.as_bytes(), &PathBuf::new());

        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].call_name, "ArrayList");
        assert_eq!(calls[0].call_type, CallType::Constructor);
    }

    #[test]
    fn test_chained_calls() {
        let source = "class Test { void test() { obj.method1().method2(); } }";
        let tree = parse_java(source);
        let extractor = JavaCallExtractor::new();
        let calls = extractor.extract_calls(tree.root_node(), source.as_bytes(), &PathBuf::new());

        assert_eq!(calls.len(), 2);
        assert!(calls.iter().any(|c| c.call_name == "method1"));
        assert!(calls.iter().any(|c| c.call_name == "method2" && c.is_chained));
    }

    #[test]
    fn test_super_call() {
        let source = "class Test { void test() { super.method(); } }";
        let tree = parse_java(source);
        let extractor = JavaCallExtractor::new();
        let calls = extractor.extract_calls(tree.root_node(), source.as_bytes(), &PathBuf::new());

        assert_eq!(calls.len(), 1);
        assert!(calls[0].call_name.contains("super"));
    }

    #[test]
    fn test_this_call() {
        let source = "class Test { void test() { this.helper(); } }";
        let tree = parse_java(source);
        let extractor = JavaCallExtractor::new();
        let calls = extractor.extract_calls(tree.root_node(), source.as_bytes(), &PathBuf::new());

        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].call_name, "helper");
        assert_eq!(calls[0].receiver, Some("this".to_string()));
    }

    #[test]
    fn test_system_out_println() {
        let source = "class Test { void test() { System.out.println(\"hello\"); } }";
        let tree = parse_java(source);
        let extractor = JavaCallExtractor::new();
        let calls = extractor.extract_calls(tree.root_node(), source.as_bytes(), &PathBuf::new());

        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].call_name, "println");
    }
}
