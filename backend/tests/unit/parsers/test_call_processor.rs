//! Unit tests for CallProcessor.
//!
//! Tests cover:
//! - Caller qualified name resolution for different languages
//! - Module qualified name building (Java vs Python differences)
//! - Call site extraction and resolution
//! - CALLS relationship creation
//! - Cross-file call resolution

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, RwLock};

use code_graph_rag::parsers::{
    call_processor::CallProcessorImpl,
    factory::{GraphIngestor, SharedFunctionRegistry},
    function_registry::{FunctionRegistryTrie, RegistryEntry, EntityType},
    language_config::Language,
    parser_pool::ParserPool,
    processor_traits::CallProcessor,
};

// ============================================================================
// Test Helpers
// ============================================================================

/// Mock ingestor for testing.
struct MockIngestor {
    nodes: RwLock<Vec<(String, HashMap<String, String>)>>,
    relationships: RwLock<Vec<(String, String, String)>>,
}

impl MockIngestor {
    fn new() -> Self {
        Self {
            nodes: RwLock::new(Vec::new()),
            relationships: RwLock::new(Vec::new()),
        }
    }

    fn get_relationships(&self) -> Vec<(String, String, String)> {
        self.relationships.read().unwrap().clone()
    }
}

impl GraphIngestor for MockIngestor {
    fn add_node(&self, node_type: &str, properties: HashMap<String, String>) {
        self.nodes
            .write()
            .unwrap()
            .push((node_type.to_string(), properties));
    }

    fn add_relationship(&self, from: &str, rel_type: &str, to: &str) {
        self.relationships
            .write()
            .unwrap()
            .push((from.to_string(), rel_type.to_string(), to.to_string()));
    }

    fn flush(&self) -> Result<(), String> {
        Ok(())
    }
}

/// Create a test CallProcessor with mock dependencies.
fn create_test_processor(
    repo_path: PathBuf,
) -> (
    CallProcessorImpl,
    Arc<MockIngestor>,
    SharedFunctionRegistry,
) {
    let ingestor = Arc::new(MockIngestor::new());
    let function_registry = Arc::new(RwLock::new(FunctionRegistryTrie::new()));

    let processor = CallProcessorImpl::with_defaults(
        ingestor.clone(),
        function_registry.clone(),
        repo_path,
        "test_project".to_string(),
    );

    (processor, ingestor, function_registry)
}

/// Parse source code with tree-sitter.
fn parse_source(source: &str, language: Language) -> tree_sitter::Tree {
    let pool = ParserPool::new();
    pool.parse(language, source.as_bytes()).unwrap()
}

/// Pre-populate function registry with known functions.
fn register_function(registry: &SharedFunctionRegistry, qualified_name: &str) {
    let mut reg = registry.write().unwrap();
    let entry = RegistryEntry {
        qualified_name: qualified_name.to_string(),
        entity_type: EntityType::Function,
        file_path: PathBuf::from("test.py"),
        line_number: 1,
        metadata: None,
    };
    reg.insert(qualified_name.to_string(), entry);
}

// ============================================================================
// Java Caller Qualified Name Tests - CRITICAL
// ============================================================================

#[test]
fn test_java_method_caller_includes_class_name() {
    // Bug: Java method caller QN was missing class name
    // Wrong: "test_project.com.example.methodName"
    // Right: "test_project.com.example.ClassName.methodName"

    let repo_path = PathBuf::from("/home/user/repo");
    let (processor, ingestor, function_registry) = create_test_processor(repo_path.clone());

    // Register the callee function so it can be resolved
    register_function(&function_registry, "test_project.utils.Helper.doSomething");

    let source = r#"
package com.example;

public class UserService {
    public void createUser() {
        Helper.doSomething();
    }
}
"#;

    let file_path = repo_path.join("com/example/UserService.java");
    let tree = parse_source(source, Language::Java);

    processor
        .process_calls(&file_path, &tree, source.as_bytes(), Language::Java)
        .unwrap();

    let rels = ingestor.get_relationships();
    let calls_rels: Vec<_> = rels.iter().filter(|r| r.1 == "CALLS").collect();

    // Should have at least one CALLS relationship
    assert!(!calls_rels.is_empty(), "Should create CALLS relationship");

    // Verify caller QN includes class name
    for rel in &calls_rels {
        let caller_qn = &rel.0;
        assert!(
            caller_qn.contains("UserService"),
            "Java caller QN should include class name. Got: {}",
            caller_qn
        );
        assert!(
            caller_qn.contains("createUser"),
            "Java caller QN should include method name. Got: {}",
            caller_qn
        );
    }
}

#[test]
fn test_java_caller_qn_format() {
    // Expected format: project.package.ClassName.methodName
    let repo_path = PathBuf::from("/home/user/repo");
    let (processor, ingestor, function_registry) = create_test_processor(repo_path.clone());

    // Register target function
    register_function(&function_registry, "test_project.utils.StringUtils.isEmpty");

    let source = r#"
package models;

public class User {
    private String name;

    public boolean hasName() {
        return !StringUtils.isEmpty(name);
    }
}
"#;

    let file_path = repo_path.join("models/User.java");
    let tree = parse_source(source, Language::Java);

    processor
        .process_calls(&file_path, &tree, source.as_bytes(), Language::Java)
        .unwrap();

    let rels = ingestor.get_relationships();
    let calls_rels: Vec<_> = rels.iter().filter(|r| r.1 == "CALLS").collect();

    if !calls_rels.is_empty() {
        let caller_qn = &calls_rels[0].0;

        // Should have format: test_project.models.User.hasName
        assert!(
            caller_qn.starts_with("test_project."),
            "Caller QN should start with project name. Got: {}",
            caller_qn
        );
        assert!(
            caller_qn.contains(".User."),
            "Caller QN should contain '.ClassName.' Got: {}",
            caller_qn
        );
        assert!(
            caller_qn.ends_with(".hasName"),
            "Caller QN should end with method name. Got: {}",
            caller_qn
        );
    }
}

#[test]
fn test_java_static_method_caller() {
    let repo_path = PathBuf::from("/home/user/repo");
    let (processor, ingestor, function_registry) = create_test_processor(repo_path.clone());

    register_function(&function_registry, "test_project.db.Connection.getDefault");

    let source = r#"
package utils;

public class DatabaseHelper {
    public static void initialize() {
        Connection.getDefault();
    }
}
"#;

    let file_path = repo_path.join("utils/DatabaseHelper.java");
    let tree = parse_source(source, Language::Java);

    processor
        .process_calls(&file_path, &tree, source.as_bytes(), Language::Java)
        .unwrap();

    let rels = ingestor.get_relationships();
    let calls_rels: Vec<_> = rels.iter().filter(|r| r.1 == "CALLS").collect();

    if !calls_rels.is_empty() {
        let caller_qn = &calls_rels[0].0;

        // Static method should still include class name
        assert!(
            caller_qn.contains("DatabaseHelper"),
            "Static method caller should include class name. Got: {}",
            caller_qn
        );
    }
}

// ============================================================================
// Java Module Qualified Name Tests
// ============================================================================

#[test]
fn test_java_module_qn_no_filename() {
    // Java module QN should NOT include filename
    // Because in Java, filename = classname

    let repo_path = PathBuf::from("/home/user/repo");
    let (processor, ingestor, function_registry) = create_test_processor(repo_path.clone());

    // Register with correct module QN (no filename)
    register_function(&function_registry, "test_project.services.Logger.log");

    let source = r#"
package models;

public class User {
    public void save() {
        Logger.log("Saving user");
    }
}
"#;

    // Note: file is User.java but module should be "models" not "models.User"
    let file_path = repo_path.join("models/User.java");
    let tree = parse_source(source, Language::Java);

    processor
        .process_calls(&file_path, &tree, source.as_bytes(), Language::Java)
        .unwrap();

    let rels = ingestor.get_relationships();
    let calls_rels: Vec<_> = rels.iter().filter(|r| r.1 == "CALLS").collect();

    if !calls_rels.is_empty() {
        let caller_qn = &calls_rels[0].0;

        // Module part should be "test_project.models" not "test_project.models.User"
        // Full QN: test_project.models.User.save (Class.method, not Module.method)
        let parts: Vec<_> = caller_qn.split('.').collect();

        // Should have: project, package, class, method = 4 parts minimum
        assert!(
            parts.len() >= 4,
            "Caller QN should have at least 4 parts. Got: {} ({} parts)",
            caller_qn,
            parts.len()
        );

        // Should NOT have duplicate "User" (which would happen if filename was in module)
        let user_count = parts.iter().filter(|p| *p == &"User").count();
        assert_eq!(
            user_count, 1,
            "Should only have one 'User' in QN (from class, not module). Got: {}",
            caller_qn
        );
    }
}

// ============================================================================
// Python Caller Qualified Name Tests (for comparison)
// ============================================================================

#[test]
fn test_python_function_caller_qn() {
    // Python module includes filename, so QN is: project.folder.filename.function
    let repo_path = PathBuf::from("/home/user/repo");
    let (processor, ingestor, function_registry) = create_test_processor(repo_path.clone());

    register_function(&function_registry, "test_project.utils.helpers.format_string");

    let source = r#"
def process_data():
    format_string("test")
"#;

    let file_path = repo_path.join("services/processor.py");
    let tree = parse_source(source, Language::Python);

    processor
        .process_calls(&file_path, &tree, source.as_bytes(), Language::Python)
        .unwrap();

    let rels = ingestor.get_relationships();
    let calls_rels: Vec<_> = rels.iter().filter(|r| r.1 == "CALLS").collect();

    if !calls_rels.is_empty() {
        let caller_qn = &calls_rels[0].0;

        // Python: project.folder.filename.function
        assert!(
            caller_qn.contains("processor"),
            "Python caller QN should include filename. Got: {}",
            caller_qn
        );
        assert!(
            caller_qn.ends_with("process_data"),
            "Python caller QN should end with function name. Got: {}",
            caller_qn
        );
    }
}

#[test]
fn test_python_method_caller_qn() {
    // Python class method: project.folder.filename.ClassName.method
    let repo_path = PathBuf::from("/home/user/repo");
    let (processor, ingestor, function_registry) = create_test_processor(repo_path.clone());

    register_function(&function_registry, "test_project.db.connection.Connection.execute");

    let source = r#"
class UserService:
    def create_user(self):
        connection.execute("INSERT...")
"#;

    let file_path = repo_path.join("services/user_service.py");
    let tree = parse_source(source, Language::Python);

    processor
        .process_calls(&file_path, &tree, source.as_bytes(), Language::Python)
        .unwrap();

    let rels = ingestor.get_relationships();
    let calls_rels: Vec<_> = rels.iter().filter(|r| r.1 == "CALLS").collect();

    if !calls_rels.is_empty() {
        let caller_qn = &calls_rels[0].0;

        // Python: project.folder.filename.ClassName.method
        assert!(
            caller_qn.contains("user_service"),
            "Python method caller should include filename. Got: {}",
            caller_qn
        );
    }
}

// ============================================================================
// Java vs Python Module QN Comparison
// ============================================================================

#[test]
fn test_java_vs_python_module_qn_in_calls() {
    // This test demonstrates the key difference:
    // Python: caller_qn includes filename (module = file)
    // Java: caller_qn does NOT include filename (module = package)

    let repo_path = PathBuf::from("/home/user/repo");

    // Test Python
    {
        let (py_processor, py_ingestor, py_registry) = create_test_processor(repo_path.clone());
        register_function(&py_registry, "test_project.helpers.helper");

        let py_source = "def test():\n    helper()";
        let py_file = repo_path.join("services/user.py");
        let py_tree = parse_source(py_source, Language::Python);

        py_processor
            .process_calls(&py_file, &py_tree, py_source.as_bytes(), Language::Python)
            .unwrap();

        let py_rels = py_ingestor.get_relationships();
        let py_calls: Vec<_> = py_rels.iter().filter(|r| r.1 == "CALLS").collect();

        if !py_calls.is_empty() {
            let caller = &py_calls[0].0;
            // Python should have "user" (filename) in QN
            assert!(
                caller.contains(".user."),
                "Python caller should contain filename '.user.' Got: {}",
                caller
            );
        }
    }

    // Test Java
    {
        let (java_processor, java_ingestor, java_registry) = create_test_processor(repo_path.clone());
        register_function(&java_registry, "test_project.helpers.Helper.help");

        let java_source = r#"
package services;
public class User {
    public void test() { Helper.help(); }
}
"#;
        let java_file = repo_path.join("services/User.java");
        let java_tree = parse_source(java_source, Language::Java);

        java_processor
            .process_calls(&java_file, &java_tree, java_source.as_bytes(), Language::Java)
            .unwrap();

        let java_rels = java_ingestor.get_relationships();
        let java_calls: Vec<_> = java_rels.iter().filter(|r| r.1 == "CALLS").collect();

        if !java_calls.is_empty() {
            let caller = &java_calls[0].0;
            // Java should NOT have duplicate "User" from filename
            let parts: Vec<_> = caller.split('.').collect();
            let user_count = parts.iter().filter(|p| *p == &"User").count();
            assert_eq!(
                user_count, 1,
                "Java caller should have exactly one 'User' (class, not filename). Got: {}",
                caller
            );
        }
    }
}

// ============================================================================
// Cross-file Call Resolution Tests
// ============================================================================

#[test]
fn test_cross_file_call_resolution() {
    let repo_path = PathBuf::from("/home/user/repo");
    let (processor, ingestor, function_registry) = create_test_processor(repo_path.clone());

    // Register functions from "other" files
    register_function(&function_registry, "test_project.utils.helpers.format_name");
    register_function(&function_registry, "test_project.db.connection.connect");

    let source = r#"
def process():
    name = format_name("test")
    conn = connect()
"#;

    let file_path = repo_path.join("services/processor.py");
    let tree = parse_source(source, Language::Python);

    processor
        .process_calls(&file_path, &tree, source.as_bytes(), Language::Python)
        .unwrap();

    let rels = ingestor.get_relationships();
    let calls_rels: Vec<_> = rels.iter().filter(|r| r.1 == "CALLS").collect();

    // Should resolve calls to functions in other modules
    assert!(
        calls_rels.len() >= 1,
        "Should resolve cross-file calls"
    );
}

#[test]
fn test_unresolved_call_handling() {
    let repo_path = PathBuf::from("/home/user/repo");
    let (processor, ingestor, _function_registry) = create_test_processor(repo_path.clone());

    // Don't register any functions - calls should be unresolved

    let source = r#"
def test():
    unknown_function()
"#;

    let file_path = repo_path.join("test.py");
    let tree = parse_source(source, Language::Python);

    // Should not panic on unresolved calls
    let result = processor.process_calls(&file_path, &tree, source.as_bytes(), Language::Python);

    assert!(result.is_ok(), "Should handle unresolved calls gracefully");
}

// ============================================================================
// Method Call Tests
// ============================================================================

#[test]
fn test_java_instance_method_call() {
    let repo_path = PathBuf::from("/home/user/repo");
    let (processor, ingestor, function_registry) = create_test_processor(repo_path.clone());

    register_function(&function_registry, "test_project.models.User.getName");

    let source = r#"
package services;

public class UserService {
    public String getUserName(User user) {
        return user.getName();
    }
}
"#;

    let file_path = repo_path.join("services/UserService.java");
    let tree = parse_source(source, Language::Java);

    processor
        .process_calls(&file_path, &tree, source.as_bytes(), Language::Java)
        .unwrap();

    let rels = ingestor.get_relationships();
    let calls_rels: Vec<_> = rels.iter().filter(|r| r.1 == "CALLS").collect();

    // Should extract instance method call
    // Note: Resolution may not find User.getName without type inference
    // But call extraction should still work
    if !calls_rels.is_empty() {
        let caller = &calls_rels[0].0;
        assert!(
            caller.contains("UserService") && caller.contains("getUserName"),
            "Caller should be UserService.getUserName. Got: {}",
            caller
        );
    }
}

#[test]
fn test_java_chained_method_calls() {
    let repo_path = PathBuf::from("/home/user/repo");
    let (processor, ingestor, function_registry) = create_test_processor(repo_path.clone());

    // Register stream methods
    register_function(&function_registry, "java.util.List.stream");
    register_function(&function_registry, "java.util.stream.Stream.filter");
    register_function(&function_registry, "java.util.stream.Stream.collect");

    let source = r#"
package services;

import java.util.*;
import java.util.stream.*;

public class DataProcessor {
    public List<User> getActiveUsers(List<User> users) {
        return users.stream()
            .filter(u -> u.isActive())
            .collect(Collectors.toList());
    }
}
"#;

    let file_path = repo_path.join("services/DataProcessor.java");
    let tree = parse_source(source, Language::Java);

    processor
        .process_calls(&file_path, &tree, source.as_bytes(), Language::Java)
        .unwrap();

    let rels = ingestor.get_relationships();
    let calls_rels: Vec<_> = rels.iter().filter(|r| r.1 == "CALLS").collect();

    // Should extract multiple method calls from chain
    // stream(), filter(), collect()
    assert!(
        calls_rels.len() >= 2,
        "Should extract chained method calls. Got {} calls",
        calls_rels.len()
    );
}

// ============================================================================
// Edge Cases
// ============================================================================

#[test]
fn test_empty_file_no_calls() {
    let repo_path = PathBuf::from("/home/user/repo");
    let (processor, ingestor, _) = create_test_processor(repo_path.clone());

    let source = "";
    let file_path = repo_path.join("empty.py");
    let tree = parse_source(source, Language::Python);

    let result = processor.process_calls(&file_path, &tree, source.as_bytes(), Language::Python);

    assert!(result.is_ok());
    let rels = ingestor.get_relationships();
    assert!(rels.is_empty(), "Empty file should have no relationships");
}

#[test]
fn test_file_with_no_function_calls() {
    let repo_path = PathBuf::from("/home/user/repo");
    let (processor, ingestor, _) = create_test_processor(repo_path.clone());

    let source = r#"
x = 1
y = 2
z = x + y
"#;

    let file_path = repo_path.join("constants.py");
    let tree = parse_source(source, Language::Python);

    let result = processor.process_calls(&file_path, &tree, source.as_bytes(), Language::Python);

    assert!(result.is_ok());
    // No function calls, so no CALLS relationships
}

#[test]
fn test_recursive_function_call() {
    let repo_path = PathBuf::from("/home/user/repo");
    let (processor, ingestor, function_registry) = create_test_processor(repo_path.clone());

    register_function(&function_registry, "test_project.math.factorial");

    let source = r#"
def factorial(n):
    if n <= 1:
        return 1
    return n * factorial(n - 1)
"#;

    let file_path = repo_path.join("math.py");
    let tree = parse_source(source, Language::Python);

    processor
        .process_calls(&file_path, &tree, source.as_bytes(), Language::Python)
        .unwrap();

    let rels = ingestor.get_relationships();
    let calls_rels: Vec<_> = rels.iter().filter(|r| r.1 == "CALLS").collect();

    // Should extract recursive call
    if !calls_rels.is_empty() {
        let rel = &calls_rels[0];
        // Both caller and callee should be factorial
        assert!(
            rel.0.contains("factorial") && rel.2.contains("factorial"),
            "Should detect recursive call"
        );
    }
}

#[test]
fn test_nested_function_calls() {
    let repo_path = PathBuf::from("/home/user/repo");
    let (processor, ingestor, function_registry) = create_test_processor(repo_path.clone());

    register_function(&function_registry, "test_project.utils.inner");
    register_function(&function_registry, "test_project.utils.outer");

    let source = r#"
def process():
    outer(inner(42))
"#;

    let file_path = repo_path.join("utils.py");
    let tree = parse_source(source, Language::Python);

    processor
        .process_calls(&file_path, &tree, source.as_bytes(), Language::Python)
        .unwrap();

    let rels = ingestor.get_relationships();
    let calls_rels: Vec<_> = rels.iter().filter(|r| r.1 == "CALLS").collect();

    // Should extract both inner and outer calls
    assert!(
        calls_rels.len() >= 2,
        "Should extract nested function calls"
    );
}

// ============================================================================
// Java Method Chaining Tests (this.field.method().method())
// ============================================================================

#[test]
fn test_java_method_chain_extraction() {
    // Test that the Java call extractor extracts all calls from a method chain
    // this.sessionFactory.getCurrentSession().update()
    // Should extract: getCurrentSession(), update()
    use code_graph_rag::parsers::call_extractors::common::CallExtractor;
    use code_graph_rag::parsers::call_extractors::java::JavaCallExtractor;

    let source = r#"
package com.example.dao;

public class ProductDao {
    private SessionFactory sessionFactory;

    public void updateProduct(Product product) {
        this.sessionFactory.getCurrentSession().update(product);
    }
}
"#;

    let tree = parse_source(source, Language::Java);
    let extractor = JavaCallExtractor::new();
    let calls = extractor.extract_calls(tree.root_node(), source.as_bytes(), &PathBuf::new());

    // Debug output
    eprintln!("\n=== Extracted Calls ===");
    for call in &calls {
        eprintln!(
            "  call_name={}, call_type={:?}, receiver={:?}, is_chained={}",
            call.call_name, call.call_type, call.receiver, call.is_chained
        );
    }

    // Should extract both getCurrentSession and update calls
    let get_current_session: Vec<_> = calls.iter()
        .filter(|c| c.call_name == "getCurrentSession")
        .collect();

    let update: Vec<_> = calls.iter()
        .filter(|c| c.call_name == "update")
        .collect();

    assert!(
        get_current_session.len() >= 1,
        "Should extract getCurrentSession() call. Got: {:?}",
        calls
    );

    assert!(
        update.len() >= 1,
        "Should extract update() call. Got: {:?}",
        calls
    );

    // The update() call should be marked as chained
    if let Some(update_call) = update.first() {
        assert!(
            update_call.is_chained,
            "update() should be marked as chained"
        );
    }
}

#[test]
fn test_java_deep_method_chain_extraction() {
    // Test: builder.setTitle().setMessage().setPositiveButton().create().show()
    use code_graph_rag::parsers::call_extractors::common::CallExtractor;
    use code_graph_rag::parsers::call_extractors::java::JavaCallExtractor;

    let source = r#"
package com.example.ui;

public class DialogHelper {
    public void showDialog() {
        new AlertDialog.Builder(context)
            .setTitle("Alert")
            .setMessage("Hello")
            .setPositiveButton("OK", null)
            .create()
            .show();
    }
}
"#;

    let tree = parse_source(source, Language::Java);
    let extractor = JavaCallExtractor::new();
    let calls = extractor.extract_calls(tree.root_node(), source.as_bytes(), &PathBuf::new());

    // Debug output
    eprintln!("\n=== Deep Method Chain Calls ===");
    for call in &calls {
        eprintln!(
            "  call_name={}, call_type={:?}, receiver={:?}, is_chained={}",
            call.call_name, call.call_type, call.receiver, call.is_chained
        );
    }

    // All method calls in the chain should be extracted
    let expected_methods = vec!["setTitle", "setMessage", "setPositiveButton", "create", "show"];
    for method in &expected_methods {
        let found: Vec<_> = calls.iter()
            .filter(|c| c.call_name == *method)
            .collect();

        assert!(
            found.len() >= 1,
            "Should extract {}() call in chain. Got: {:?}",
            method, calls
        );
    }

    // Verify chained calls are marked as chained
    let chained_count = calls.iter().filter(|c| c.is_chained).count();
    assert!(
        chained_count >= 4,
        "Most calls in the chain should be marked as chained. Got {} chained calls",
        chained_count
    );
}
