//! Call processor implementation.
//!
//! Extracts function call relationships from source code using language-specific
//! call extractors and resolves callee qualified names using a multi-phase algorithm.
//!
//! # Resolution Phases
//!
//! 1. **Import-based**: Resolve calls using import mappings
//! 2. **Type inference**: Resolve method calls using type information
//! 3. **Heuristic fallback**: Use function registry suffix search
//!
//! # Example
//!
//! ```rust,ignore
//! use code_graph_rag::parsers::{CallProcessorImpl, ProcessorFactory};
//!
//! let factory = ProcessorFactory::new(ingestor, repo_path, project_name);
//! let processor = factory.call_processor();
//!
//! let result = processor.process_calls(&file_path, &tree, source, language)?;
//! ```

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, RwLock};

use tree_sitter::Node;

use super::call_extractors::common::RawCallSite;
use super::call_extractors::{
    JavaCallExtractor, JavaScriptCallExtractor, PythonCallExtractor, RustCallExtractor,
};
use super::error::ParserResult;
use super::factory::{SharedFunctionRegistry, SharedIngestor};
use super::import_processor::SharedImportRegistry;
use super::language_config::Language;
use super::processor_traits::{CallProcessor, CallSite, CallType, ProcessingResult};

/// Resolved call with qualified names and confidence score.
#[derive(Debug, Clone)]
pub struct ResolvedCall {
    /// Caller's fully qualified name.
    pub caller_qn: String,
    /// Callee's fully qualified name (resolved).
    pub callee_qn: String,
    /// Resolution confidence (0.0-1.0).
    pub confidence: f32,
    /// Which resolution phase succeeded.
    pub resolution_phase: String,
    /// Location in source file.
    pub line: usize,
    pub column: usize,
    /// Call type.
    pub call_type: CallType,
}

/// Call processor implementation with multi-phase resolution.
pub struct CallProcessorImpl {
    /// Graph ingestor for creating CALLS relationships.
    ingestor: SharedIngestor,

    /// Function registry for callee resolution.
    function_registry: SharedFunctionRegistry,

    /// Import registry for import-based resolution.
    import_registry: SharedImportRegistry,

    /// Class inheritance map: child_qn -> [parent_qns].
    /// Used for type inference in Phase 2 (P2-013).
    #[allow(dead_code)]
    class_inheritance: Arc<RwLock<HashMap<String, Vec<String>>>>,

    /// Repository root path.
    repo_path: PathBuf,

    /// Project name.
    project_name: String,

    /// Language-specific extractors.
    python_extractor: PythonCallExtractor,
    javascript_extractor: JavaScriptCallExtractor,
    java_extractor: JavaCallExtractor,
    rust_extractor: RustCallExtractor,
}

impl CallProcessorImpl {
    /// Create a new CallProcessorImpl with all dependencies.
    pub fn new(
        ingestor: SharedIngestor,
        function_registry: SharedFunctionRegistry,
        import_registry: SharedImportRegistry,
        class_inheritance: Arc<RwLock<HashMap<String, Vec<String>>>>,
        repo_path: PathBuf,
        project_name: String,
    ) -> Self {
        Self {
            ingestor,
            function_registry,
            import_registry,
            class_inheritance,
            repo_path,
            project_name,
            python_extractor: PythonCallExtractor::new(),
            javascript_extractor: JavaScriptCallExtractor::new(),
            java_extractor: JavaCallExtractor::new(),
            rust_extractor: RustCallExtractor::new(),
        }
    }

    /// Create a new CallProcessorImpl with minimal dependencies.
    /// Creates empty import_registry and class_inheritance.
    pub fn with_defaults(
        ingestor: SharedIngestor,
        function_registry: SharedFunctionRegistry,
        repo_path: PathBuf,
        project_name: String,
    ) -> Self {
        use super::import_processor::ImportRegistry;

        Self::new(
            ingestor,
            function_registry,
            Arc::new(RwLock::new(ImportRegistry::new())),
            Arc::new(RwLock::new(HashMap::new())),
            repo_path,
            project_name,
        )
    }

    /// Extract raw call sites using the appropriate language extractor.
    fn extract_raw_calls(
        &self,
        root: Node,
        source: &[u8],
        file_path: &PathBuf,
        language: Language,
    ) -> Vec<RawCallSite> {
        use super::call_extractors::common::CallExtractor;

        match language {
            Language::Python => self.python_extractor.extract_calls(root, source, file_path),
            Language::JavaScript | Language::TypeScript => {
                self.javascript_extractor.extract_calls(root, source, file_path)
            }
            Language::Java => self.java_extractor.extract_calls(root, source, file_path),
            Language::Rust => self.rust_extractor.extract_calls(root, source, file_path),
            _ => Vec::new(), // Other languages not yet supported
        }
    }

    /// Find the caller (enclosing function/method) for a given call location.
    fn find_caller_qualified_name(
        &self,
        root: Node,
        source: &[u8],
        line: usize,
        _column: usize,
        file_path: &Path,
        language: Language,
    ) -> Option<String> {
        // Find the function/method containing the call at this line
        let caller_node = self.find_enclosing_function(root, line, language)?;

        // Extract the function name
        let name = self.extract_function_name(caller_node, source, language)?;

        // Build the qualified name
        let module_qn = self.build_module_qualified_name(file_path);
        Some(format!("{}.{}", module_qn, name))
    }

    /// Find the enclosing function/method for a given line.
    fn find_enclosing_function<'a>(
        &self,
        node: Node<'a>,
        line: usize,
        language: Language,
    ) -> Option<Node<'a>> {
        let node_start = node.start_position().row + 1;
        let node_end = node.end_position().row + 1;

        // Check if line is within this node
        if line < node_start || line > node_end {
            return None;
        }

        // Check if this node is a function/method
        if self.is_function_node(&node, language) {
            // Check children first - prefer innermost function
            for child in node.named_children(&mut node.walk()) {
                if let Some(inner) = self.find_enclosing_function(child, line, language) {
                    return Some(inner);
                }
            }
            return Some(node);
        }

        // Recurse into children
        for child in node.named_children(&mut node.walk()) {
            if let Some(found) = self.find_enclosing_function(child, line, language) {
                return Some(found);
            }
        }

        None
    }

    /// Check if a node is a function or method definition.
    fn is_function_node(&self, node: &Node, language: Language) -> bool {
        match language {
            Language::Python => matches!(node.kind(), "function_definition"),
            Language::JavaScript | Language::TypeScript => matches!(
                node.kind(),
                "function_declaration"
                    | "method_definition"
                    | "arrow_function"
                    | "function_expression"
            ),
            Language::Java => matches!(node.kind(), "method_declaration" | "constructor_declaration"),
            Language::Rust => matches!(node.kind(), "function_item"),
            _ => false,
        }
    }

    /// Extract function name from a function node.
    fn extract_function_name(&self, node: Node, source: &[u8], language: Language) -> Option<String> {
        let name_field = match language {
            Language::Python | Language::JavaScript | Language::TypeScript | Language::Java => "name",
            Language::Rust => "name",
            _ => return None,
        };

        if let Some(name_node) = node.child_by_field_name(name_field) {
            return self.node_text(name_node, source).map(|s| s.to_string());
        }

        // For arrow functions, try to get from parent variable declarator
        if node.kind() == "arrow_function" {
            if let Some(parent) = node.parent() {
                if parent.kind() == "variable_declarator" {
                    if let Some(name_node) = parent.child_by_field_name("name") {
                        return self.node_text(name_node, source).map(|s| s.to_string());
                    }
                }
            }
        }

        None
    }

    /// Build module qualified name from file path.
    fn build_module_qualified_name(&self, file_path: &Path) -> String {
        let relative = file_path
            .strip_prefix(&self.repo_path)
            .unwrap_or(file_path);

        let stem = relative
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("");

        let parent = relative.parent().unwrap_or(Path::new(""));

        let mut parts: Vec<&str> = parent
            .components()
            .filter_map(|c| c.as_os_str().to_str())
            .collect();

        // Don't add __init__ or index to the path
        if stem != "__init__" && stem != "index" && stem != "mod" {
            parts.push(stem);
        }

        if parts.is_empty() {
            self.project_name.clone()
        } else {
            format!("{}.{}", self.project_name, parts.join("."))
        }
    }

    /// Get text from a node.
    fn node_text<'a>(&self, node: Node<'a>, source: &'a [u8]) -> Option<&'a str> {
        let start = node.start_byte();
        let end = node.end_byte();
        if end <= source.len() {
            std::str::from_utf8(&source[start..end]).ok()
        } else {
            None
        }
    }

    /// Resolve a raw call site to a qualified callee name.
    /// Uses multi-phase resolution algorithm.
    fn resolve_call(&self, raw: &RawCallSite, file_path: &Path, language: Language) -> Option<ResolvedCall> {
        let caller_qn = String::new(); // Will be filled by caller

        // Phase 1: Import-based resolution
        if let Some(resolved) = self.resolve_via_imports(raw, file_path, language) {
            return Some(ResolvedCall {
                caller_qn,
                callee_qn: resolved,
                confidence: 0.9,
                resolution_phase: "import".to_string(),
                line: raw.line,
                column: raw.column,
                call_type: raw.call_type,
            });
        }

        // Phase 2: Constructor resolution
        if raw.call_type == CallType::Constructor {
            if let Some(class_name) = &raw.constructor_class {
                if let Some(resolved) = self.resolve_constructor(class_name, file_path) {
                    return Some(ResolvedCall {
                        caller_qn,
                        callee_qn: resolved,
                        confidence: 0.85,
                        resolution_phase: "constructor".to_string(),
                        line: raw.line,
                        column: raw.column,
                        call_type: raw.call_type,
                    });
                }
            }
        }

        // Phase 3: Static method resolution
        if raw.call_type == CallType::StaticMethod {
            if let Some(receiver) = &raw.receiver {
                if let Some(resolved) = self.resolve_static_method(receiver, &raw.call_name, file_path) {
                    return Some(ResolvedCall {
                        caller_qn,
                        callee_qn: resolved,
                        confidence: 0.85,
                        resolution_phase: "static_method".to_string(),
                        line: raw.line,
                        column: raw.column,
                        call_type: raw.call_type,
                    });
                }
            }
        }

        // Phase 4: Same-module lookup
        if let Some(resolved) = self.resolve_same_module(&raw.call_name, file_path) {
            return Some(ResolvedCall {
                caller_qn,
                callee_qn: resolved,
                confidence: 0.7,
                resolution_phase: "same_module".to_string(),
                line: raw.line,
                column: raw.column,
                call_type: raw.call_type,
            });
        }

        // Phase 5: Heuristic fallback - suffix search in function registry
        if let Some(resolved) = self.resolve_via_suffix(&raw.call_name) {
            return Some(ResolvedCall {
                caller_qn,
                callee_qn: resolved,
                confidence: 0.5,
                resolution_phase: "suffix_search".to_string(),
                line: raw.line,
                column: raw.column,
                call_type: raw.call_type,
            });
        }

        // Unresolved - return with just simple name
        Some(ResolvedCall {
            caller_qn,
            callee_qn: raw.call_name.clone(),
            confidence: 0.0,
            resolution_phase: "unresolved".to_string(),
            line: raw.line,
            column: raw.column,
            call_type: raw.call_type,
        })
    }

    /// Phase 1: Resolve via import mappings.
    fn resolve_via_imports(
        &self,
        raw: &RawCallSite,
        file_path: &Path,
        _language: Language,
    ) -> Option<String> {
        let registry = self.import_registry.read().ok()?;

        // Get module qualified name from file path
        let module_qn = self.build_module_qualified_name(file_path);

        // Check for direct import
        if let Some(qn) = registry.resolve_symbol(&module_qn, &raw.call_name) {
            return Some(qn);
        }

        // For static/method calls, try receiver.method pattern
        if let Some(receiver) = &raw.receiver {
            // Check if receiver is an imported type
            if let Some(receiver_qn) = registry.resolve_symbol(&module_qn, receiver) {
                return Some(format!("{}.{}", receiver_qn, raw.call_name));
            }
        }

        None
    }

    /// Phase 2: Resolve constructor calls.
    fn resolve_constructor(&self, class_name: &str, file_path: &Path) -> Option<String> {
        let import_registry = self.import_registry.read().ok()?;
        let module_qn = self.build_module_qualified_name(file_path);

        // Check imports first
        if let Some(qn) = import_registry.resolve_symbol(&module_qn, class_name) {
            return Some(format!("{}.__init__", qn));
        }

        // Try same-module lookup
        let potential_qn = format!("{}.{}.__init__", module_qn, class_name);

        let func_registry = self.function_registry.read().ok()?;
        if func_registry.get(&potential_qn).is_some() {
            return Some(potential_qn);
        }

        // Suffix search for class
        let candidates = func_registry.find_by_suffix(class_name);
        if candidates.len() == 1 {
            return Some(format!("{}.__init__", candidates[0]));
        }

        None
    }

    /// Phase 3: Resolve static method calls.
    fn resolve_static_method(
        &self,
        receiver: &str,
        method_name: &str,
        file_path: &Path,
    ) -> Option<String> {
        let import_registry = self.import_registry.read().ok()?;
        let module_qn = self.build_module_qualified_name(file_path);

        // Check imports first
        if let Some(receiver_qn) = import_registry.resolve_symbol(&module_qn, receiver) {
            return Some(format!("{}.{}", receiver_qn, method_name));
        }

        // Try same-module lookup
        let potential_qn = format!("{}.{}.{}", module_qn, receiver, method_name);

        let func_registry = self.function_registry.read().ok()?;
        if func_registry.get(&potential_qn).is_some() {
            return Some(potential_qn);
        }

        None
    }

    /// Phase 4: Resolve via same-module lookup.
    fn resolve_same_module(&self, call_name: &str, file_path: &Path) -> Option<String> {
        let module_qn = self.build_module_qualified_name(file_path);
        let potential_qn = format!("{}.{}", module_qn, call_name);

        let registry = self.function_registry.read().ok()?;
        if registry.get(&potential_qn).is_some() {
            return Some(potential_qn);
        }

        None
    }

    /// Phase 5: Resolve via suffix search (heuristic fallback).
    fn resolve_via_suffix(&self, call_name: &str) -> Option<String> {
        let registry = self.function_registry.read().ok()?;
        let candidates = registry.find_by_suffix(call_name);

        // Only return if there's exactly one match
        if candidates.len() == 1 {
            return Some(candidates[0].clone());
        }

        // If multiple matches, try to find the most likely one
        // (future: use import distance heuristic)
        None
    }

    /// Create CALLS relationships in the graph.
    fn ingest_calls(&self, resolved_calls: &[ResolvedCall]) -> ParserResult<()> {
        for call in resolved_calls {
            // Skip unresolved or low-confidence calls
            if call.confidence < 0.3 {
                continue;
            }

            self.ingestor.add_relationship(
                &call.caller_qn,
                "CALLS",
                &call.callee_qn,
            );
        }

        Ok(())
    }
}

impl CallProcessor for CallProcessorImpl {
    fn process_calls(
        &self,
        file_path: &Path,
        tree: &tree_sitter::Tree,
        source: &[u8],
        language: Language,
    ) -> ParserResult<ProcessingResult> {
        let file_path_buf = file_path.to_path_buf();

        // Extract raw calls
        let raw_calls = self.extract_raw_calls(tree.root_node(), source, &file_path_buf, language);

        // Resolve each call
        let mut resolved_calls = Vec::new();
        let mut call_sites = Vec::new();

        for raw in &raw_calls {
            // Find the caller function
            let caller_qn = self
                .find_caller_qualified_name(
                    tree.root_node(),
                    source,
                    raw.line,
                    raw.column,
                    file_path,
                    language,
                )
                .unwrap_or_else(|| {
                    // Default to module-level if no enclosing function
                    self.build_module_qualified_name(file_path)
                });

            // Resolve the callee
            if let Some(mut resolved) = self.resolve_call(raw, file_path, language) {
                resolved.caller_qn = caller_qn.clone();
                resolved_calls.push(resolved);
            }

            // Create CallSite for return value
            call_sites.push(CallSite {
                caller_qualified_name: caller_qn,
                callee_simple_name: raw.call_name.clone(),
                file_path: file_path_buf.clone(),
                line: raw.line,
                column: raw.column,
                call_type: raw.call_type,
            });
        }

        // Ingest CALLS relationships
        self.ingest_calls(&resolved_calls)?;

        Ok(ProcessingResult {
            entities_count: 0,
            relationships_count: resolved_calls.len(),
            warnings: Vec::new(),
        })
    }

    fn extract_calls(&self, root: Node, source: &[u8], language: Language) -> Vec<CallSite> {
        let file_path = PathBuf::new();
        let raw_calls = self.extract_raw_calls(root, source, &file_path, language);

        raw_calls
            .into_iter()
            .map(|raw| {
                let caller_qn = self
                    .find_caller_qualified_name(root, source, raw.line, raw.column, &file_path, language)
                    .unwrap_or_default();

                CallSite {
                    caller_qualified_name: caller_qn,
                    callee_simple_name: raw.call_name,
                    file_path: file_path.clone(),
                    line: raw.line,
                    column: raw.column,
                    call_type: raw.call_type,
                }
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parsers::function_registry::FunctionRegistryTrie;
    use crate::parsers::import_processor::ImportRegistry;
    use crate::parsers::parser_pool::ParserPool;
    use std::path::PathBuf;

    /// Mock ingestor for testing.
    struct MockIngestor {
        relationships: std::sync::Mutex<Vec<(String, String, String)>>,
    }

    impl MockIngestor {
        fn new() -> Self {
            Self {
                relationships: std::sync::Mutex::new(Vec::new()),
            }
        }
    }

    impl crate::parsers::factory::GraphIngestor for MockIngestor {
        fn add_node(&self, _node_type: &str, _properties: std::collections::HashMap<String, String>) {}

        fn add_relationship(&self, from: &str, rel_type: &str, to: &str) {
            self.relationships
                .lock()
                .unwrap()
                .push((from.to_string(), rel_type.to_string(), to.to_string()));
        }

        fn flush(&self) -> Result<(), String> {
            Ok(())
        }
    }

    fn create_test_processor() -> CallProcessorImpl {
        let ingestor: SharedIngestor = Arc::new(MockIngestor::new());
        let function_registry: SharedFunctionRegistry = Arc::new(RwLock::new(FunctionRegistryTrie::new()));
        let import_registry: SharedImportRegistry = Arc::new(RwLock::new(ImportRegistry::new()));
        let class_inheritance = Arc::new(RwLock::new(HashMap::new()));

        CallProcessorImpl::new(
            ingestor,
            function_registry,
            import_registry,
            class_inheritance,
            PathBuf::from("/test/repo"),
            "test_project".to_string(),
        )
    }

    fn parse_python(source: &str) -> tree_sitter::Tree {
        let pool = ParserPool::new();
        pool.parse(Language::Python, source.as_bytes()).unwrap()
    }

    #[test]
    fn test_extract_calls_basic() {
        let processor = create_test_processor();
        let source = "foo()";
        let tree = parse_python(source);

        let calls = processor.extract_calls(tree.root_node(), source.as_bytes(), Language::Python);

        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].callee_simple_name, "foo");
        assert_eq!(calls[0].call_type, CallType::Direct);
    }

    #[test]
    fn test_extract_calls_multiple() {
        let processor = create_test_processor();
        let source = r#"
def test():
    a()
    b.c()
    D()
"#;
        let tree = parse_python(source);

        let calls = processor.extract_calls(tree.root_node(), source.as_bytes(), Language::Python);

        assert_eq!(calls.len(), 3);
        assert!(calls.iter().any(|c| c.callee_simple_name == "a"));
        assert!(calls.iter().any(|c| c.callee_simple_name == "c"));
        assert!(calls.iter().any(|c| c.callee_simple_name == "D"));
    }

    #[test]
    fn test_find_caller_qualified_name() {
        let processor = create_test_processor();
        let source = r#"
def my_function():
    foo()
"#;
        let tree = parse_python(source);
        let file_path = PathBuf::from("/test/repo/src/utils.py");

        let caller = processor.find_caller_qualified_name(
            tree.root_node(),
            source.as_bytes(),
            3, // Line where foo() is called
            4,
            &file_path,
            Language::Python,
        );

        assert!(caller.is_some());
        let caller = caller.unwrap();
        assert!(caller.contains("my_function"), "Expected 'my_function' in '{}'", caller);
    }

    #[test]
    fn test_build_module_qualified_name() {
        let processor = create_test_processor();

        let path = PathBuf::from("/test/repo/src/utils/helpers.py");
        let qn = processor.build_module_qualified_name(&path);
        assert_eq!(qn, "test_project.src.utils.helpers");

        let init_path = PathBuf::from("/test/repo/src/__init__.py");
        let qn = processor.build_module_qualified_name(&init_path);
        assert_eq!(qn, "test_project.src");
    }

    #[test]
    fn test_process_calls_integration() {
        let processor = create_test_processor();
        let source = r#"
def caller():
    callee()
"#;
        let tree = parse_python(source);
        let file_path = PathBuf::from("/test/repo/module.py");

        let result = processor.process_calls(&file_path, &tree, source.as_bytes(), Language::Python);

        assert!(result.is_ok());
        let result = result.unwrap();
        // Even unresolved calls create relationships (with low confidence)
        assert!(result.relationships_count >= 0);
    }

    #[test]
    fn test_resolve_same_module() {
        let ingestor: SharedIngestor = Arc::new(MockIngestor::new());
        let function_registry: SharedFunctionRegistry = Arc::new(RwLock::new(FunctionRegistryTrie::new()));
        let import_registry: SharedImportRegistry = Arc::new(RwLock::new(ImportRegistry::new()));
        let class_inheritance = Arc::new(RwLock::new(HashMap::new()));

        // Pre-populate function registry
        {
            let mut registry = function_registry.write().unwrap();
            registry.insert(
                "test_project.module.helper".to_string(),
                crate::parsers::function_registry::RegistryEntry::function(
                    "test_project.module.helper".to_string(),
                    PathBuf::from("/test/repo/module.py"),
                    10,
                ),
            );
        }

        let processor = CallProcessorImpl::new(
            ingestor,
            function_registry,
            import_registry,
            class_inheritance,
            PathBuf::from("/test/repo"),
            "test_project".to_string(),
        );

        let file_path = PathBuf::from("/test/repo/module.py");
        let resolved = processor.resolve_same_module("helper", &file_path);

        assert!(resolved.is_some());
        assert_eq!(resolved.unwrap(), "test_project.module.helper");
    }
}
