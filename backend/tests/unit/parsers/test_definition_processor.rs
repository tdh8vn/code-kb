//! Unit tests for DefinitionProcessor.
//!
//! Tests cover:
//! - Module qualified name calculation
//! - Function/class extraction for multiple languages
//! - Graph node/relationship creation
//! - Registry updates (FunctionRegistry, SimpleNameLookup)
//! - Edge cases (nested functions, decorators, special files)

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, RwLock};

use code_graph_rag::parsers::{
    definition_processor::DefinitionProcessorImpl,
    factory::{GraphIngestor, SharedFunctionRegistry},
    function_registry::FunctionRegistryTrie,
    import_processor::{ImportRegistry, SharedImportRegistry},
    language_config::Language,
    parser_pool::ParserPool,
    processor_traits::DefinitionProcessor,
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

    /// Get all nodes added to the ingestor.
    fn get_nodes(&self) -> Vec<(String, HashMap<String, String>)> {
        self.nodes.read().unwrap().clone()
    }

    /// Get all relationships added to the ingestor.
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

// ============================================================================
// Helper Functions
// ============================================================================

/// Create a test DefinitionProcessor with mock dependencies.
fn create_test_processor(
    repo_path: PathBuf,
) -> (
    DefinitionProcessorImpl,
    Arc<MockIngestor>,
    SharedFunctionRegistry,
    Arc<RwLock<HashMap<String, Vec<String>>>>,
    Arc<RwLock<HashMap<String, PathBuf>>>,
) {
    let ingestor = Arc::new(MockIngestor::new());
    let function_registry = Arc::new(RwLock::new(FunctionRegistryTrie::new()));
    let simple_name_lookup = Arc::new(RwLock::new(HashMap::new()));
    let module_qn_to_file_path = Arc::new(RwLock::new(HashMap::new()));
    let import_registry: SharedImportRegistry = Arc::new(RwLock::new(ImportRegistry::new()));

    let processor = DefinitionProcessorImpl::new(
        ingestor.clone(),
        repo_path,
        "test_project".to_string(),
        function_registry.clone(),
        simple_name_lookup.clone(),
        module_qn_to_file_path.clone(),
        import_registry,
    );

    (
        processor,
        ingestor,
        function_registry,
        simple_name_lookup,
        module_qn_to_file_path,
    )
}

/// Parse source code with tree-sitter.
fn parse_source(source: &str, language: Language) -> tree_sitter::Tree {
    let pool = ParserPool::new();
    pool.parse(language, source.as_bytes()).unwrap()
}

// ============================================================================
// Module Qualified Name Tests
// ============================================================================

#[test]
fn test_module_qn_simple_python() {
    let repo_path = PathBuf::from("/home/user/repo");
    let (processor, _, _, _, _) = create_test_processor(repo_path.clone());

    let file_path = repo_path.join("src/services/user.py");
    let tree = parse_source("def hello(): pass", Language::Python);

    let result = processor
        .process_file(&file_path, &tree, b"def hello(): pass", Language::Python)
        .unwrap();

    // Verify Module node was created
    assert_eq!(result.entities_count, 2); // Module + 1 function
}

#[test]
fn test_module_qn_init_py() {
    let repo_path = PathBuf::from("/home/user/repo");
    let (processor, ingestor, _, _, module_qn_to_file_path) = create_test_processor(repo_path.clone());

    let file_path = repo_path.join("src/services/__init__.py");
    let tree = parse_source("# init", Language::Python);

    processor
        .process_file(&file_path, &tree, b"# init", Language::Python)
        .unwrap();

    // Verify module QN is "test_project.src.services" (not "__init__")
    let nodes = ingestor.get_nodes();
    let module_node = nodes.iter().find(|n| n.0 == "Module").unwrap();
    let qn = module_node.1.get("qualified_name").unwrap();
    assert_eq!(qn, "test_project.src.services");

    // Verify module mapping
    let mapping = module_qn_to_file_path.read().unwrap();
    assert_eq!(mapping.len(), 1);
    assert_eq!(
        mapping.get("test_project.src.services"),
        Some(&file_path)
    );
}

#[test]
fn test_module_qn_mod_rs() {
    let repo_path = PathBuf::from("/home/user/repo");
    let (processor, ingestor, _, _, _) = create_test_processor(repo_path.clone());

    let file_path = repo_path.join("src/utils/mod.rs");
    let tree = parse_source("fn main() {}", Language::Rust);

    processor
        .process_file(&file_path, &tree, b"fn main() {}", Language::Rust)
        .unwrap();

    // Verify module QN is "test_project.src.utils" (not "mod")
    let nodes = ingestor.get_nodes();
    let module_node = nodes.iter().find(|n| n.0 == "Module").unwrap();
    let qn = module_node.1.get("qualified_name").unwrap();
    assert_eq!(qn, "test_project.src.utils");
}

#[test]
fn test_module_qn_index_js() {
    let repo_path = PathBuf::from("/home/user/repo");
    let (processor, ingestor, _, _, _) = create_test_processor(repo_path.clone());

    let file_path = repo_path.join("src/components/index.js");
    let tree = parse_source("export default {}", Language::JavaScript);

    processor
        .process_file(
            &file_path,
            &tree,
            b"export default {}",
            Language::JavaScript,
        )
        .unwrap();

    // Verify module QN is "test_project.src.components" (not "index")
    let nodes = ingestor.get_nodes();
    let module_node = nodes.iter().find(|n| n.0 == "Module").unwrap();
    let qn = module_node.1.get("qualified_name").unwrap();
    assert_eq!(qn, "test_project.src.components");
}

// ============================================================================
// Python Function Extraction Tests
// ============================================================================

#[test]
fn test_extract_python_function_basic() {
    let source = r#"
def calculate_sum(a, b):
    """Calculate the sum of two numbers."""
    return a + b
"#;

    let repo_path = PathBuf::from("/home/user/repo");
    let (processor, ingestor, func_registry, simple_lookup, _) =
        create_test_processor(repo_path.clone());

    let file_path = repo_path.join("test.py");
    let tree = parse_source(source, Language::Python);

    let result = processor
        .process_file(&file_path, &tree, source.as_bytes(), Language::Python)
        .unwrap();

    // Verify counts
    assert_eq!(result.entities_count, 2); // Module + Function
    assert_eq!(result.relationships_count, 2); // DEFINES + CONTAINS_MODULE

    // Verify Function node
    let nodes = ingestor.get_nodes();
    let func_node = nodes.iter().find(|n| n.0 == "Function").unwrap();

    assert_eq!(func_node.1.get("name").unwrap(), "calculate_sum");
    assert!(func_node
        .1
        .get("qualified_name")
        .unwrap()
        .ends_with(".calculate_sum"));
    assert_eq!(func_node.1.get("start_line").unwrap(), "2");
    assert!(func_node.1.contains_key("docstring"));

    // Verify registry updates
    let registry = func_registry.read().unwrap();
    let qn = func_node.1.get("qualified_name").unwrap();
    assert!(registry.lookup(qn).is_some());

    // Verify simple name lookup
    let lookup = simple_lookup.read().unwrap();
    assert_eq!(lookup.get("calculate_sum").unwrap().len(), 1);
}

#[test]
fn test_extract_python_async_function() {
    let source = r#"
async def fetch_data(url):
    """Fetch data asynchronously."""
    return await http.get(url)
"#;

    let repo_path = PathBuf::from("/home/user/repo");
    let (processor, ingestor, _, _, _) = create_test_processor(repo_path.clone());

    let file_path = repo_path.join("test.py");
    let tree = parse_source(source, Language::Python);

    processor
        .process_file(&file_path, &tree, source.as_bytes(), Language::Python)
        .unwrap();

    // Verify Function node has is_async=true
    let nodes = ingestor.get_nodes();
    let func_node = nodes.iter().find(|n| n.0 == "Function").unwrap();

    assert_eq!(func_node.1.get("name").unwrap(), "fetch_data");
    assert_eq!(func_node.1.get("is_async").unwrap(), "true");
}

#[test]
fn test_extract_python_function_with_decorators() {
    let source = r#"
@staticmethod
@cache
def compute(x):
    return x * 2
"#;

    let repo_path = PathBuf::from("/home/user/repo");
    let (processor, ingestor, _, _, _) = create_test_processor(repo_path.clone());

    let file_path = repo_path.join("test.py");
    let tree = parse_source(source, Language::Python);

    let result = processor
        .process_file(&file_path, &tree, source.as_bytes(), Language::Python)
        .unwrap();

    // Verify function was extracted despite decorators
    assert_eq!(result.entities_count, 2); // Module + Function

    let nodes = ingestor.get_nodes();
    let func_node = nodes.iter().find(|n| n.0 == "Function").unwrap();
    assert_eq!(func_node.1.get("name").unwrap(), "compute");
}

// ============================================================================
// Python Class Extraction Tests
// ============================================================================

#[test]
fn test_extract_python_class_basic() {
    let source = r#"
class User:
    """User model class."""

    def __init__(self, name):
        self.name = name

    def get_name(self):
        return self.name
"#;

    let repo_path = PathBuf::from("/home/user/repo");
    let (processor, ingestor, _, simple_lookup, _) = create_test_processor(repo_path.clone());

    let file_path = repo_path.join("models.py");
    let tree = parse_source(source, Language::Python);

    let result = processor
        .process_file(&file_path, &tree, source.as_bytes(), Language::Python)
        .unwrap();

    // Verify counts
    // Module + Class + 2 Methods (__init__, get_name) = 4 entities
    // 1 CONTAINS_MODULE + 1 DEFINES (Class) + 2 DEFINES_METHOD = 4 relationships
    assert_eq!(result.entities_count, 4);
    assert_eq!(result.relationships_count, 4);

    // Verify Class node
    let nodes = ingestor.get_nodes();
    let class_node = nodes.iter().find(|n| n.0 == "Class").unwrap();

    assert_eq!(class_node.1.get("name").unwrap(), "User");
    assert!(class_node
        .1
        .get("qualified_name")
        .unwrap()
        .ends_with(".User"));
    assert_eq!(class_node.1.get("is_abstract").unwrap(), "false");
    assert!(class_node.1.contains_key("docstring"));

    // Verify Method nodes
    let method_nodes: Vec<_> = nodes.iter().filter(|n| n.0 == "Method").collect();
    assert_eq!(method_nodes.len(), 2, "Should have 2 methods: __init__ and get_name");

    // Verify simple name lookup
    let lookup = simple_lookup.read().unwrap();
    assert_eq!(lookup.get("User").unwrap().len(), 1);
}

#[test]
fn test_extract_python_class_with_inheritance() {
    let source = r#"
class Animal:
    pass

class Dog(Animal):
    def bark(self):
        print("Woof!")
"#;

    let repo_path = PathBuf::from("/home/user/repo");
    let (processor, ingestor, _, _, _) = create_test_processor(repo_path.clone());

    let file_path = repo_path.join("animals.py");
    let tree = parse_source(source, Language::Python);

    let result = processor
        .process_file(&file_path, &tree, source.as_bytes(), Language::Python)
        .unwrap();

    // Verify both classes extracted
    // Module + 2 Classes + 1 Method (bark) = 4 entities
    assert_eq!(result.entities_count, 4);

    let nodes = ingestor.get_nodes();
    let class_nodes: Vec<_> = nodes.iter().filter(|n| n.0 == "Class").collect();
    assert_eq!(class_nodes.len(), 2);

    // Verify class names
    let names: Vec<_> = class_nodes
        .iter()
        .map(|n| n.1.get("name").unwrap().as_str())
        .collect();
    assert!(names.contains(&"Animal"));
    assert!(names.contains(&"Dog"));

    // Verify bark method extracted
    let method_nodes: Vec<_> = nodes.iter().filter(|n| n.0 == "Method").collect();
    assert_eq!(method_nodes.len(), 1, "Should have 1 method: bark");
}

// ============================================================================
// JavaScript Function Extraction Tests
// ============================================================================

#[test]
fn test_extract_js_function_basic() {
    let source = r#"
function calculateTotal(items) {
    return items.reduce((sum, item) => sum + item.price, 0);
}
"#;

    let repo_path = PathBuf::from("/home/user/repo");
    let (processor, ingestor, _, _, _) = create_test_processor(repo_path.clone());

    let file_path = repo_path.join("utils.js");
    let tree = parse_source(source, Language::JavaScript);

    let result = processor
        .process_file(&file_path, &tree, source.as_bytes(), Language::JavaScript)
        .unwrap();

    // Verify Function node
    assert_eq!(result.entities_count, 2); // Module + Function

    let nodes = ingestor.get_nodes();
    let func_node = nodes.iter().find(|n| n.0 == "Function").unwrap();

    assert_eq!(func_node.1.get("name").unwrap(), "calculateTotal");
}

#[test]
fn test_extract_js_arrow_function() {
    let source = r#"
const greet = (name) => {
    return `Hello, ${name}!`;
};
"#;

    let repo_path = PathBuf::from("/home/user/repo");
    let (processor, ingestor, _, _, _) = create_test_processor(repo_path.clone());

    let file_path = repo_path.join("utils.js");
    let tree = parse_source(source, Language::JavaScript);

    let result = processor
        .process_file(&file_path, &tree, source.as_bytes(), Language::JavaScript)
        .unwrap();

    // Verify arrow function was extracted
    assert_eq!(result.entities_count, 2); // Module + Function

    let nodes = ingestor.get_nodes();
    let func_node = nodes.iter().find(|n| n.0 == "Function").unwrap();

    assert_eq!(func_node.1.get("name").unwrap(), "greet");
}

#[test]
fn test_extract_js_async_function() {
    let source = r#"
async function fetchUser(id) {
    const response = await fetch(`/api/users/${id}`);
    return response.json();
}
"#;

    let repo_path = PathBuf::from("/home/user/repo");
    let (processor, ingestor, _, _, _) = create_test_processor(repo_path.clone());

    let file_path = repo_path.join("api.js");
    let tree = parse_source(source, Language::JavaScript);

    processor
        .process_file(&file_path, &tree, source.as_bytes(), Language::JavaScript)
        .unwrap();

    // Verify async function
    let nodes = ingestor.get_nodes();
    let func_node = nodes.iter().find(|n| n.0 == "Function").unwrap();

    assert_eq!(func_node.1.get("name").unwrap(), "fetchUser");
    assert_eq!(func_node.1.get("is_async").unwrap(), "true");
}

// ============================================================================
// JavaScript Class Extraction Tests
// ============================================================================

#[test]
fn test_extract_js_class_basic() {
    let source = r#"
class Rectangle {
    constructor(width, height) {
        this.width = width;
        this.height = height;
    }

    area() {
        return this.width * this.height;
    }
}
"#;

    let repo_path = PathBuf::from("/home/user/repo");
    let (processor, ingestor, _, _, _) = create_test_processor(repo_path.clone());

    let file_path = repo_path.join("shapes.js");
    let tree = parse_source(source, Language::JavaScript);

    let result = processor
        .process_file(&file_path, &tree, source.as_bytes(), Language::JavaScript)
        .unwrap();

    // Verify Class node - now includes methods too
    assert_eq!(result.entities_count, 4); // Module + Class + 2 Methods (constructor, area)

    let nodes = ingestor.get_nodes();
    let class_node = nodes.iter().find(|n| n.0 == "Class").unwrap();

    assert_eq!(class_node.1.get("name").unwrap(), "Rectangle");
}

// ============================================================================
// Java Function/Class Extraction Tests
// ============================================================================

#[test]
fn test_extract_java_class_with_methods() {
    let source = r#"
package com.example;

public class Calculator {
    public int add(int a, int b) {
        return a + b;
    }

    public int subtract(int a, int b) {
        return a - b;
    }
}
"#;

    let repo_path = PathBuf::from("/home/user/repo");
    let (processor, ingestor, _, _, _) = create_test_processor(repo_path.clone());

    let file_path = repo_path.join("src/com/example/Calculator.java");
    let tree = parse_source(source, Language::Java);

    let result = processor
        .process_file(&file_path, &tree, source.as_bytes(), Language::Java)
        .unwrap();

    // Verify Class node was extracted
    let nodes = ingestor.get_nodes();
    let class_node = nodes.iter().find(|n| n.0 == "Class").unwrap();

    assert_eq!(class_node.1.get("name").unwrap(), "Calculator");

    // Module + Class (methods not yet extracted - will be in Phase 2.2)
    assert!(result.entities_count >= 2);
}

// ============================================================================
// Registry Tests
// ============================================================================

#[test]
fn test_function_registry_updates() {
    let source = r#"
def func1(): pass
def func2(): pass
def func3(): pass
"#;

    let repo_path = PathBuf::from("/home/user/repo");
    let (processor, _, func_registry, _, _) = create_test_processor(repo_path.clone());

    let file_path = repo_path.join("utils.py");
    let tree = parse_source(source, Language::Python);

    processor
        .process_file(&file_path, &tree, source.as_bytes(), Language::Python)
        .unwrap();

    // Verify all 3 functions registered
    let registry = func_registry.read().unwrap();

    let qn1 = "test_project.utils.func1";
    let qn2 = "test_project.utils.func2";
    let qn3 = "test_project.utils.func3";

    assert!(registry.lookup(qn1).is_some());
    assert!(registry.lookup(qn2).is_some());
    assert!(registry.lookup(qn3).is_some());
}

#[test]
fn test_simple_name_lookup_updates() {
    let source = r#"
def helper(): pass

class User:
    pass

class UserService:
    pass
"#;

    let repo_path = PathBuf::from("/home/user/repo");
    let (processor, _, _, simple_lookup, _) = create_test_processor(repo_path.clone());

    let file_path = repo_path.join("models.py");
    let tree = parse_source(source, Language::Python);

    processor
        .process_file(&file_path, &tree, source.as_bytes(), Language::Python)
        .unwrap();

    // Verify simple name mappings
    let lookup = simple_lookup.read().unwrap();

    assert_eq!(lookup.get("helper").unwrap().len(), 1);
    assert_eq!(lookup.get("User").unwrap().len(), 1);
    assert_eq!(lookup.get("UserService").unwrap().len(), 1);
}

// ============================================================================
// Relationship Tests
// ============================================================================

#[test]
fn test_defines_relationships() {
    let source = r#"
def func1(): pass

class MyClass:
    pass
"#;

    let repo_path = PathBuf::from("/home/user/repo");
    let (processor, ingestor, _, _, _) = create_test_processor(repo_path.clone());

    let file_path = repo_path.join("test.py");
    let tree = parse_source(source, Language::Python);

    let result = processor
        .process_file(&file_path, &tree, source.as_bytes(), Language::Python)
        .unwrap();

    // Verify relationships count
    assert_eq!(result.relationships_count, 3); // 2 DEFINES + 1 CONTAINS_MODULE

    // Verify relationships created
    let rels = ingestor.get_relationships();
    assert_eq!(rels.len(), 3);

    let defines_rels: Vec<_> = rels.iter().filter(|r| r.1 == "DEFINES").collect();
    assert_eq!(defines_rels.len(), 2);

    let contains_module_rels: Vec<_> = rels.iter().filter(|r| r.1 == "CONTAINS_MODULE").collect();
    assert_eq!(contains_module_rels.len(), 1);
}

// ============================================================================
// Edge Cases
// ============================================================================

#[test]
fn test_empty_file() {
    let source = "";

    let repo_path = PathBuf::from("/home/user/repo");
    let (processor, _, _, _, _) = create_test_processor(repo_path.clone());

    let file_path = repo_path.join("empty.py");
    let tree = parse_source(source, Language::Python);

    let result = processor
        .process_file(&file_path, &tree, source.as_bytes(), Language::Python)
        .unwrap();

    // Should still create Module node
    assert_eq!(result.entities_count, 1); // Just Module
    assert_eq!(result.relationships_count, 1); // CONTAINS_MODULE
}

#[test]
fn test_comments_only() {
    let source = r#"
# This is a comment
# Another comment
"#;

    let repo_path = PathBuf::from("/home/user/repo");
    let (processor, _, _, _, _) = create_test_processor(repo_path.clone());

    let file_path = repo_path.join("comments.py");
    let tree = parse_source(source, Language::Python);

    let result = processor
        .process_file(&file_path, &tree, source.as_bytes(), Language::Python)
        .unwrap();

    // Should create Module but no functions/classes
    assert_eq!(result.entities_count, 1);
}

#[test]
fn test_multiple_files_same_processor() {
    let repo_path = PathBuf::from("/home/user/repo");
    let (processor, _, func_registry, _, _) = create_test_processor(repo_path.clone());

    // Process file 1
    let file1 = repo_path.join("file1.py");
    let tree1 = parse_source("def func1(): pass", Language::Python);
    processor
        .process_file(&file1, &tree1, b"def func1(): pass", Language::Python)
        .unwrap();

    // Process file 2
    let file2 = repo_path.join("file2.py");
    let tree2 = parse_source("def func2(): pass", Language::Python);
    processor
        .process_file(&file2, &tree2, b"def func2(): pass", Language::Python)
        .unwrap();

    // Verify both functions registered
    let registry = func_registry.read().unwrap();
    assert!(registry.lookup("test_project.file1.func1").is_some());
    assert!(registry.lookup("test_project.file2.func2").is_some());
}

// ============================================================================
// Java Module QN Tests - CRITICAL for Java parsing correctness
// ============================================================================

#[test]
fn test_java_module_qn_excludes_filename() {
    // Java convention: module QN is the package path, NOT including the filename
    // Because in Java, filename = classname (one public class per file)
    let repo_path = PathBuf::from("/home/user/repo");
    let (processor, ingestor, _, _, module_mapping) = create_test_processor(repo_path.clone());

    let source = r#"
package com.example.models;

public class User {
    private String name;

    public String getName() {
        return name;
    }
}
"#;

    // File path: src/com/example/models/User.java
    let file_path = repo_path.join("src/com/example/models/User.java");
    let tree = parse_source(source, Language::Java);

    processor
        .process_file(&file_path, &tree, source.as_bytes(), Language::Java)
        .unwrap();

    // Verify Module QN does NOT include "User" (filename)
    // Module should be: test_project.src.com.example.models (package path only)
    let mapping = module_mapping.read().unwrap();

    // Should have exactly one module
    assert_eq!(mapping.len(), 1, "Should have exactly 1 module");

    // The module QN should NOT end with ".User"
    let module_qn = mapping.keys().next().unwrap();
    assert!(
        !module_qn.ends_with(".User"),
        "Java module QN should NOT include filename. Got: {}",
        module_qn
    );
    assert!(
        module_qn.ends_with(".models"),
        "Java module QN should end with package name. Got: {}",
        module_qn
    );

    // Verify Class node has correct QN (includes class name)
    let nodes = ingestor.get_nodes();
    let class_node = nodes.iter().find(|n| n.0 == "Class").unwrap();
    let class_qn = class_node.1.get("qualified_name").unwrap();

    assert!(
        class_qn.ends_with(".User"),
        "Class QN should end with class name. Got: {}",
        class_qn
    );
}

#[test]
fn test_java_module_qn_simple_package() {
    let repo_path = PathBuf::from("/home/user/repo");
    let (processor, ingestor, _, _, module_mapping) = create_test_processor(repo_path.clone());

    let source = r#"
package utils;

public class Helper {
    public static void doSomething() {}
}
"#;

    let file_path = repo_path.join("utils/Helper.java");
    let tree = parse_source(source, Language::Java);

    processor
        .process_file(&file_path, &tree, source.as_bytes(), Language::Java)
        .unwrap();

    // Module QN should be: test_project.utils (not test_project.utils.Helper)
    let mapping = module_mapping.read().unwrap();
    let module_qn = mapping.keys().next().unwrap();

    assert_eq!(
        module_qn, "test_project.utils",
        "Simple Java module QN should be package only"
    );

    // Class QN should include class name
    let nodes = ingestor.get_nodes();
    let class_node = nodes.iter().find(|n| n.0 == "Class").unwrap();
    let class_qn = class_node.1.get("qualified_name").unwrap();

    assert_eq!(
        class_qn, "test_project.utils.Helper",
        "Java class QN should include class name"
    );
}

#[test]
fn test_java_vs_python_module_qn_difference() {
    // This test demonstrates the key difference between Java and Python
    // Python: module = file (can have multiple classes)
    // Java: module = package (one public class per file, filename = classname)

    let repo_path = PathBuf::from("/home/user/repo");

    // Test Python first
    let (py_processor, _, _, _, py_mapping) = create_test_processor(repo_path.clone());
    let py_source = "class User: pass";
    let py_file = repo_path.join("models/user.py");
    let py_tree = parse_source(py_source, Language::Python);
    py_processor.process_file(&py_file, &py_tree, py_source.as_bytes(), Language::Python).unwrap();

    let py_module_qn = py_mapping.read().unwrap().keys().next().unwrap().clone();
    assert!(
        py_module_qn.ends_with(".user"),
        "Python module should include filename. Got: {}",
        py_module_qn
    );

    // Test Java
    let (java_processor, _, _, _, java_mapping) = create_test_processor(repo_path.clone());
    let java_source = "package models;\npublic class User {}";
    let java_file = repo_path.join("models/User.java");
    let java_tree = parse_source(java_source, Language::Java);
    java_processor.process_file(&java_file, &java_tree, java_source.as_bytes(), Language::Java).unwrap();

    let java_module_qn = java_mapping.read().unwrap().keys().next().unwrap().clone();
    assert!(
        !java_module_qn.ends_with(".User"),
        "Java module should NOT include filename. Got: {}",
        java_module_qn
    );
    assert!(
        java_module_qn.ends_with(".models"),
        "Java module should end with package name. Got: {}",
        java_module_qn
    );
}

// ============================================================================
// Java Class DEFINES_METHOD Tests
// ============================================================================

#[test]
fn test_java_class_defines_method_relationship() {
    // In Java, methods are defined by Classes, NOT by Modules
    let repo_path = PathBuf::from("/home/user/repo");
    let (processor, ingestor, _, _, _) = create_test_processor(repo_path.clone());

    let source = r#"
package com.example;

public class Calculator {
    public int add(int a, int b) {
        return a + b;
    }

    public int subtract(int a, int b) {
        return a - b;
    }
}
"#;

    let file_path = repo_path.join("src/com/example/Calculator.java");
    let tree = parse_source(source, Language::Java);

    processor
        .process_file(&file_path, &tree, source.as_bytes(), Language::Java)
        .unwrap();

    // Get all relationships
    let rels = ingestor.get_relationships();

    // Find DEFINES_METHOD relationships
    let defines_method_rels: Vec<_> = rels.iter()
        .filter(|r| r.1 == "DEFINES_METHOD")
        .collect();

    // Should have 2 DEFINES_METHOD relationships (add, subtract)
    assert_eq!(
        defines_method_rels.len(), 2,
        "Should have 2 DEFINES_METHOD relationships for 2 methods"
    );

    // Verify the source is Class (not Module)
    for rel in &defines_method_rels {
        let from_qn = &rel.0;
        assert!(
            from_qn.contains("Calculator"),
            "DEFINES_METHOD should come from Class, not Module. Got from: {}",
            from_qn
        );
    }

    // Verify Module DEFINES Class (not DEFINES_METHOD)
    let module_defines_class: Vec<_> = rels.iter()
        .filter(|r| r.1 == "DEFINES" && r.2.contains("Calculator"))
        .collect();

    assert_eq!(
        module_defines_class.len(), 1,
        "Module should DEFINES Class (not DEFINES_METHOD)"
    );
}

#[test]
fn test_java_multiple_classes_with_methods() {
    let repo_path = PathBuf::from("/home/user/repo");
    let (processor, ingestor, _, _, _) = create_test_processor(repo_path.clone());

    let source = r#"
package shapes;

public class Rectangle {
    public double area() { return 0; }
}

class Circle {
    public double area() { return 0; }
    public double circumference() { return 0; }
}
"#;

    let file_path = repo_path.join("shapes/Shapes.java");
    let tree = parse_source(source, Language::Java);

    processor
        .process_file(&file_path, &tree, source.as_bytes(), Language::Java)
        .unwrap();

    let rels = ingestor.get_relationships();

    // Find all DEFINES_METHOD relationships
    let defines_method_rels: Vec<_> = rels.iter()
        .filter(|r| r.1 == "DEFINES_METHOD")
        .collect();

    // Should have 3 methods total: Rectangle.area, Circle.area, Circle.circumference
    assert_eq!(
        defines_method_rels.len(), 3,
        "Should have 3 DEFINES_METHOD relationships. Got: {:?}",
        defines_method_rels
    );

    // Verify each method is linked to its correct class
    let rectangle_methods: Vec<_> = defines_method_rels.iter()
        .filter(|r| r.0.contains("Rectangle"))
        .collect();
    assert_eq!(rectangle_methods.len(), 1, "Rectangle should have 1 method");

    let circle_methods: Vec<_> = defines_method_rels.iter()
        .filter(|r| r.0.contains("Circle"))
        .collect();
    assert_eq!(circle_methods.len(), 2, "Circle should have 2 methods");
}

#[test]
fn test_python_class_defines_method_relationship() {
    // Verify Python uses Class DEFINES_METHOD (not Module)
    // Methods inside Python classes should be extracted with proper DEFINES_METHOD relationships
    let repo_path = PathBuf::from("/home/user/repo");
    let (processor, ingestor, _, _, _) = create_test_processor(repo_path.clone());

    let source = r#"
class User:
    def get_name(self):
        return self.name

    def set_name(self, name):
        self.name = name
"#;

    let file_path = repo_path.join("models.py");
    let tree = parse_source(source, Language::Python);

    processor
        .process_file(&file_path, &tree, source.as_bytes(), Language::Python)
        .unwrap();

    let rels = ingestor.get_relationships();

    // Find DEFINES_METHOD relationships
    let defines_method_rels: Vec<_> = rels.iter()
        .filter(|r| r.1 == "DEFINES_METHOD")
        .collect();

    // Should have exactly 2 DEFINES_METHOD relationships (get_name, set_name)
    assert_eq!(
        defines_method_rels.len(), 2,
        "Expected 2 DEFINES_METHOD relationships for get_name and set_name. Got: {:?}",
        defines_method_rels
    );

    // Verify DEFINES_METHOD come from Class User (not Module)
    for rel in &defines_method_rels {
        assert!(
            rel.0.contains("User"),
            "DEFINES_METHOD should come from Class User. Got: {}",
            rel.0
        );
    }

    // Verify Method nodes were created
    let nodes = ingestor.get_nodes();
    let method_nodes: Vec<_> = nodes.iter().filter(|n| n.0 == "Method").collect();
    assert_eq!(method_nodes.len(), 2, "Should have 2 Method nodes");
}

// ============================================================================
// Java Interface and Abstract Class Tests
// ============================================================================

#[test]
fn test_java_interface_methods() {
    let repo_path = PathBuf::from("/home/user/repo");
    let (processor, ingestor, _, _, _) = create_test_processor(repo_path.clone());

    let source = r#"
package api;

public interface UserService {
    User findById(int id);
    void save(User user);
    void delete(int id);
}
"#;

    let file_path = repo_path.join("api/UserService.java");
    let tree = parse_source(source, Language::Java);

    processor
        .process_file(&file_path, &tree, source.as_bytes(), Language::Java)
        .unwrap();

    // Verify interface was extracted
    let nodes = ingestor.get_nodes();
    let class_nodes: Vec<_> = nodes.iter().filter(|n| n.0 == "Class").collect();
    assert_eq!(class_nodes.len(), 1);

    // Interface methods should also have DEFINES_METHOD
    let rels = ingestor.get_relationships();
    let defines_method_rels: Vec<_> = rels.iter()
        .filter(|r| r.1 == "DEFINES_METHOD")
        .collect();

    assert_eq!(
        defines_method_rels.len(), 3,
        "Interface should have 3 DEFINES_METHOD relationships"
    );
}

// ============================================================================
// Edge Cases for Java
// ============================================================================

#[test]
fn test_java_static_methods() {
    let repo_path = PathBuf::from("/home/user/repo");
    let (processor, ingestor, _, _, _) = create_test_processor(repo_path.clone());

    let source = r#"
package utils;

public class StringUtils {
    public static String trim(String s) {
        return s.trim();
    }

    public static boolean isEmpty(String s) {
        return s == null || s.isEmpty();
    }
}
"#;

    let file_path = repo_path.join("utils/StringUtils.java");
    let tree = parse_source(source, Language::Java);

    processor
        .process_file(&file_path, &tree, source.as_bytes(), Language::Java)
        .unwrap();

    // Verify static methods are extracted
    let nodes = ingestor.get_nodes();
    let method_nodes: Vec<_> = nodes.iter().filter(|n| n.0 == "Method").collect();

    assert_eq!(
        method_nodes.len(), 2,
        "Should extract 2 static methods"
    );

    // Verify DEFINES_METHOD from StringUtils class
    let rels = ingestor.get_relationships();
    let defines_method_rels: Vec<_> = rels.iter()
        .filter(|r| r.1 == "DEFINES_METHOD" && r.0.contains("StringUtils"))
        .collect();

    assert_eq!(defines_method_rels.len(), 2);
}

#[test]
fn test_java_constructor() {
    let repo_path = PathBuf::from("/home/user/repo");
    let (processor, ingestor, _, _, _) = create_test_processor(repo_path.clone());

    let source = r#"
package models;

public class Product {
    private String name;
    private double price;

    public Product(String name, double price) {
        this.name = name;
        this.price = price;
    }

    public String getName() {
        return name;
    }
}
"#;

    let file_path = repo_path.join("models/Product.java");
    let tree = parse_source(source, Language::Java);

    processor
        .process_file(&file_path, &tree, source.as_bytes(), Language::Java)
        .unwrap();

    // Should extract constructor as a method
    let nodes = ingestor.get_nodes();
    let method_nodes: Vec<_> = nodes.iter().filter(|n| n.0 == "Method").collect();

    // Constructor + getName = 2 methods
    assert!(
        method_nodes.len() >= 1,
        "Should extract at least the getter method. Got: {}",
        method_nodes.len()
    );
}

#[test]
fn test_java_nested_class() {
    let repo_path = PathBuf::from("/home/user/repo");
    let (processor, ingestor, _, _, _) = create_test_processor(repo_path.clone());

    let source = r#"
package ui;

public class Dialog {
    public void show() {}

    public static class Builder {
        public Builder setTitle(String title) { return this; }
        public Dialog build() { return new Dialog(); }
    }
}
"#;

    let file_path = repo_path.join("ui/Dialog.java");
    let tree = parse_source(source, Language::Java);

    processor
        .process_file(&file_path, &tree, source.as_bytes(), Language::Java)
        .unwrap();

    // Should extract both Dialog and Builder classes
    let nodes = ingestor.get_nodes();
    let class_nodes: Vec<_> = nodes.iter().filter(|n| n.0 == "Class").collect();

    // Should have exactly 2 classes: Dialog and Builder
    assert_eq!(
        class_nodes.len(), 2,
        "Should extract both outer and nested class. Got: {:?}",
        class_nodes.iter().map(|n| n.1.get("qualified_name")).collect::<Vec<_>>()
    );

    // Verify qualified names
    let class_qns: Vec<_> = class_nodes.iter()
        .map(|n| n.1.get("qualified_name").unwrap().as_str())
        .collect();

    // Dialog class should be extracted
    assert!(
        class_qns.iter().any(|qn| qn.ends_with(".Dialog")),
        "Dialog class should be extracted. Got: {:?}",
        class_qns
    );

    // Builder class should be extracted with parent scope (Dialog.Builder)
    assert!(
        class_qns.iter().any(|qn| qn.contains("Dialog.Builder")),
        "Nested class 'Builder' should have QN containing 'Dialog.Builder'. Got: {:?}",
        class_qns
    );
}

// ============================================================================
// Java Annotated Class Tests - CRITICAL for Spring/JPA classes
// ============================================================================

#[test]
fn test_java_annotated_class_repository() {
    // Test class with @Repository annotation (like productDao.java)
    let repo_path = PathBuf::from("/home/user/repo");
    let (processor, ingestor, _, _, _) = create_test_processor(repo_path.clone());

    let source = r#"
package com.jtspringproject.JtSpringProject.dao;

import org.springframework.stereotype.Repository;

@Repository
public class productDao {
    public void setSessionFactory(SessionFactory sf) {
        this.sessionFactory = sf;
    }

    public List<Product> getProducts() {
        return this.sessionFactory.getCurrentSession().createQuery("from PRODUCT").list();
    }

    public Product addProduct(Product product) {
        this.sessionFactory.getCurrentSession().save(product);
        return product;
    }
}
"#;

    let file_path = repo_path.join("src/main/java/com/jtspringproject/JtSpringProject/dao/productDao.java");
    let tree = parse_source(source, Language::Java);

    processor
        .process_file(&file_path, &tree, source.as_bytes(), Language::Java)
        .unwrap();

    // Debug: Print all nodes
    let nodes = ingestor.get_nodes();
    eprintln!("=== All nodes ===");
    for (node_type, props) in &nodes {
        eprintln!("  {} -> {:?}", node_type, props.get("qualified_name"));
    }

    // Debug: Print all relationships
    let rels = ingestor.get_relationships();
    eprintln!("=== All relationships ===");
    for (from, rel_type, to) in &rels {
        eprintln!("  {} -[{}]-> {}", from, rel_type, to);
    }

    // CRITICAL: Class should be extracted (not missed due to annotation)
    let class_nodes: Vec<_> = nodes.iter().filter(|n| n.0 == "Class").collect();
    assert_eq!(
        class_nodes.len(), 1,
        "Should extract 1 Class (productDao). Got: {:?}",
        class_nodes.iter().map(|n| n.1.get("qualified_name")).collect::<Vec<_>>()
    );

    // CRITICAL: Methods should be Method nodes, NOT Function nodes
    let method_nodes: Vec<_> = nodes.iter().filter(|n| n.0 == "Method").collect();
    let function_nodes: Vec<_> = nodes.iter().filter(|n| n.0 == "Function").collect();

    assert_eq!(
        function_nodes.len(), 0,
        "Methods inside class should NOT be Function nodes. Got Function nodes: {:?}",
        function_nodes.iter().map(|n| n.1.get("qualified_name")).collect::<Vec<_>>()
    );

    assert_eq!(
        method_nodes.len(), 3,
        "Should have 3 Method nodes (setSessionFactory, getProducts, addProduct). Got: {:?}",
        method_nodes.iter().map(|n| n.1.get("qualified_name")).collect::<Vec<_>>()
    );

    // Verify DEFINES_METHOD relationships (Class -> Method)
    let defines_method_rels: Vec<_> = rels.iter()
        .filter(|r| r.1 == "DEFINES_METHOD")
        .collect();

    assert_eq!(
        defines_method_rels.len(), 3,
        "Should have 3 DEFINES_METHOD relationships. Got: {:?}",
        defines_method_rels
    );

    // Verify relationships come from productDao class
    for rel in &defines_method_rels {
        assert!(
            rel.0.contains("productDao"),
            "DEFINES_METHOD should come from productDao class. Got: {}",
            rel.0
        );
    }
}

// ============================================================================
// External Library Inheritance/Implementation Tests
// ============================================================================

#[test]
fn test_java_extends_external_class() {
    // Test class that extends an external library class
    let repo_path = PathBuf::from("/home/user/repo");
    let (processor, ingestor, _, _, _) = create_test_processor(repo_path.clone());

    let source = r#"
package com.example.service;

import org.springframework.data.jpa.repository.JpaRepository;

public interface UserRepository extends JpaRepository<User, Long> {
    User findByUsername(String username);
}
"#;

    let file_path = repo_path.join("src/main/java/com/example/service/UserRepository.java");
    let tree = parse_source(source, Language::Java);

    processor
        .process_file(&file_path, &tree, source.as_bytes(), Language::Java)
        .unwrap();

    let nodes = ingestor.get_nodes();
    let rels = ingestor.get_relationships();

    eprintln!("=== Nodes ===");
    for (node_type, props) in &nodes {
        eprintln!("  {} -> {:?}", node_type, props.get("qualified_name"));
    }

    eprintln!("=== Relationships ===");
    for (from, rel_type, to) in &rels {
        eprintln!("  {} -[{}]-> {}", from, rel_type, to);
    }

    // Interface should be extracted
    let class_nodes: Vec<_> = nodes.iter().filter(|n| n.0 == "Class").collect();
    assert_eq!(class_nodes.len(), 1, "Should extract UserRepository interface");

    // Check INHERITS relationship to external JpaRepository
    let inherits_rels: Vec<_> = rels.iter()
        .filter(|r| r.1 == "INHERITS")
        .collect();

    eprintln!("INHERITS relationships: {:?}", inherits_rels);

    // Currently: base class is just "JpaRepository<User, Long>" (simple name with generics)
    // Should ideally be: qualified name or marked as external
}

#[test]
fn test_java_implements_external_interface() {
    // Test class that implements external interfaces
    let repo_path = PathBuf::from("/home/user/repo");
    let (processor, ingestor, _, _, _) = create_test_processor(repo_path.clone());

    let source = r#"
package com.example.service;

import java.io.Serializable;
import java.lang.Comparable;

public class User implements Serializable, Comparable<User> {
    private String name;

    public int compareTo(User other) {
        return this.name.compareTo(other.name);
    }
}
"#;

    let file_path = repo_path.join("src/main/java/com/example/service/User.java");
    let tree = parse_source(source, Language::Java);

    processor
        .process_file(&file_path, &tree, source.as_bytes(), Language::Java)
        .unwrap();

    let nodes = ingestor.get_nodes();
    let rels = ingestor.get_relationships();

    eprintln!("=== Nodes ===");
    for (node_type, props) in &nodes {
        eprintln!("  {} -> {:?}", node_type, props.get("qualified_name"));
    }

    eprintln!("=== Relationships ===");
    for (from, rel_type, to) in &rels {
        eprintln!("  {} -[{}]-> {}", from, rel_type, to);
    }

    // Check INHERITS relationships (currently both extends and implements use INHERITS)
    let inherits_rels: Vec<_> = rels.iter()
        .filter(|r| r.1 == "INHERITS")
        .collect();

    eprintln!("INHERITS relationships: {:?}", inherits_rels);

    // Currently: Serializable and Comparable<User> are just simple names
    // Issue 1: No distinction between extends vs implements
    // Issue 2: External interfaces not marked as external
}

#[test]
fn test_java_annotations_ast_debug() {
    // Debug test to see Java AST structure for annotations
    let source = r#"
package test;

@Service
@Transactional
public class UserService {
    public void createUser() {}
}
"#;

    let tree = parse_source(source, Language::Java);
    let root = tree.root_node();

    fn print_tree(node: tree_sitter::Node, source: &[u8], indent: usize) {
        let spaces = " ".repeat(indent);
        let text = if node.child_count() == 0 {
            std::str::from_utf8(&source[node.byte_range()]).unwrap_or("")
        } else {
            ""
        };
        eprintln!("{}[{}] {}", spaces, node.kind(), text);
        for i in 0..node.child_count() {
            if let Some(child) = node.child(i) {
                print_tree(child, source, indent + 2);
            }
        }
    }

    eprintln!("\n=== AST Structure for Annotated Class ===");
    print_tree(root, source.as_bytes(), 0);
}

#[test]
fn test_java_annotations_captured() {
    // Test that annotations ARE now captured in Class node properties
    let repo_path = PathBuf::from("/home/user/repo");
    let (processor, ingestor, _, _, _) = create_test_processor(repo_path.clone());

    let source = r#"
package com.example.service;

import org.springframework.stereotype.Service;
import org.springframework.transaction.annotation.Transactional;

@Service
@Transactional
public class UserService {
    public void createUser() {}
}
"#;

    let file_path = repo_path.join("src/main/java/com/example/service/UserService.java");
    let tree = parse_source(source, Language::Java);

    processor
        .process_file(&file_path, &tree, source.as_bytes(), Language::Java)
        .unwrap();

    let nodes = ingestor.get_nodes();

    eprintln!("=== Nodes ===");
    for (node_type, props) in &nodes {
        eprintln!("  {} -> qn={:?}, annotations={:?}",
            node_type,
            props.get("qualified_name"),
            props.get("annotations"));
    }

    // Find the Class node and check annotations
    let class_nodes: Vec<_> = nodes.iter()
        .filter(|n| n.0 == "Class")
        .collect();

    assert_eq!(class_nodes.len(), 1, "Should have 1 Class node");

    let class_props = &class_nodes[0].1;
    let annotations = class_props.get("annotations");

    eprintln!("\nClass annotations: {:?}", annotations);

    // Annotations should now be captured in the Class node
    assert!(
        annotations.is_some(),
        "Class should have annotations property"
    );

    let annotations_str = annotations.unwrap();
    assert!(
        annotations_str.contains("Service"),
        "Annotations should contain 'Service'. Got: {}",
        annotations_str
    );
    assert!(
        annotations_str.contains("Transactional"),
        "Annotations should contain 'Transactional'. Got: {}",
        annotations_str
    );
}

#[test]
fn test_java_extends_internal_simple() {
    // Simple case: class Dog extends Animal (both in same file)
    // This tests basic INHERITS relationship creation
    let repo_path = PathBuf::from("/home/user/repo");
    let (processor, ingestor, _, _, _) = create_test_processor(repo_path.clone());

    let source = r#"
package animals;

public class Animal {
    public void eat() {}
}

class Dog extends Animal {
    public void bark() {}
}
"#;

    let file_path = repo_path.join("animals/Animal.java");
    let tree = parse_source(source, Language::Java);

    processor
        .process_file(&file_path, &tree, source.as_bytes(), Language::Java)
        .unwrap();

    let nodes = ingestor.get_nodes();
    let rels = ingestor.get_relationships();

    eprintln!("=== Nodes ===");
    for (node_type, props) in &nodes {
        eprintln!("  {} -> name={:?}, qn={:?}",
            node_type,
            props.get("name"),
            props.get("qualified_name"));

        // For classes, also show base_classes if present
        if node_type == "Class" {
            if let Some(base) = props.get("base_classes") {
                eprintln!("      base_classes: {:?}", base);
            }
        }
    }

    eprintln!("\n=== Relationships ===");
    for (from, rel_type, to) in &rels {
        eprintln!("  {} -[{}]-> {}", from, rel_type, to);
    }

    // Should have 2 classes: Animal and Dog
    let class_nodes: Vec<_> = nodes.iter().filter(|n| n.0 == "Class").collect();
    assert_eq!(class_nodes.len(), 2, "Should extract Animal and Dog classes");

    // CRITICAL: Check INHERITS relationship
    let inherits_rels: Vec<_> = rels.iter()
        .filter(|r| r.1 == "INHERITS")
        .collect();

    eprintln!("\nINHERITS relationships: {:?}", inherits_rels);

    // Dog should INHERITS Animal
    assert!(
        inherits_rels.len() >= 1,
        "Expected at least 1 INHERITS relationship (Dog -> Animal). Got: {:?}",
        inherits_rels
    );
}

// ============================================================================
// USES_TYPE Relationship Tests - Parameter Type Dependencies
// Note: Return types now use RETURNS_TYPE, not USES_TYPE (see RETURNS_TYPE tests)
// ============================================================================

#[test]
fn test_java_method_uses_type_for_parameters() {
    // Test that USES_TYPE relationships are created for non-primitive parameter types
    // Note: Return types now use RETURNS_TYPE instead of USES_TYPE
    let repo_path = PathBuf::from("/home/user/repo");
    let (processor, ingestor, _, _, _) = create_test_processor(repo_path.clone());

    let source = r#"
package com.example.service;

public class ProductService {
    public void updateProduct(Product product) {
        // Update product
    }

    public Order createOrder(Customer customer, Product product) {
        return new Order();
    }
}
"#;

    let file_path = repo_path.join("src/main/java/com/example/service/ProductService.java");
    let tree = parse_source(source, Language::Java);

    processor
        .process_file(&file_path, &tree, source.as_bytes(), Language::Java)
        .unwrap();

    // Flush type relationships to create USES_TYPE and RETURNS_TYPE relationships
    processor.flush_type_relationships();

    let rels = ingestor.get_relationships();

    // Debug output
    eprintln!("\n=== USES_TYPE Relationships ===");
    for (from, rel_type, to) in &rels {
        if rel_type == "USES_TYPE" {
            eprintln!("  {} -[{}]-> {}", from, rel_type, to);
        }
    }

    eprintln!("\n=== RETURNS_TYPE Relationships ===");
    for (from, rel_type, to) in &rels {
        if rel_type == "RETURNS_TYPE" {
            eprintln!("  {} -[{}]-> {}", from, rel_type, to);
        }
    }

    // Find USES_TYPE relationships (for parameters only)
    let uses_type_rels: Vec<_> = rels.iter()
        .filter(|r| r.1 == "USES_TYPE")
        .collect();

    // Find RETURNS_TYPE relationships (for return types)
    let returns_type_rels: Vec<_> = rels.iter()
        .filter(|r| r.1 == "RETURNS_TYPE")
        .collect();

    // Should have USES_TYPE relationships for parameter types: Product x2, Customer
    // (NOT Order - that's now RETURNS_TYPE)
    assert!(
        uses_type_rels.len() >= 3,
        "Expected at least 3 USES_TYPE relationships (Product x2, Customer). Got: {:?}",
        uses_type_rels
    );

    // Verify specific parameter type relationships
    let product_uses: Vec<_> = uses_type_rels.iter()
        .filter(|r| r.2 == "Product")
        .collect();
    assert!(
        product_uses.len() >= 1,
        "Should have USES_TYPE for Product (parameter). Got: {:?}",
        uses_type_rels
    );

    let customer_uses: Vec<_> = uses_type_rels.iter()
        .filter(|r| r.2 == "Customer")
        .collect();
    assert!(
        customer_uses.len() >= 1,
        "Should have USES_TYPE for Customer (parameter). Got: {:?}",
        uses_type_rels
    );

    // Order is now RETURNS_TYPE (not USES_TYPE)
    let order_returns: Vec<_> = returns_type_rels.iter()
        .filter(|r| r.2 == "Order")
        .collect();
    assert!(
        order_returns.len() >= 1,
        "Should have RETURNS_TYPE for Order (return type). Got RETURNS_TYPE: {:?}",
        returns_type_rels
    );

    // Verify Order does NOT have USES_TYPE
    let order_uses: Vec<_> = uses_type_rels.iter()
        .filter(|r| r.2 == "Order")
        .collect();
    assert_eq!(
        order_uses.len(), 0,
        "Order should NOT have USES_TYPE (it's a return type). Got: {:?}",
        order_uses
    );
}

#[test]
fn test_java_method_no_uses_type_for_primitives() {
    // Test that USES_TYPE is NOT created for primitive types
    let repo_path = PathBuf::from("/home/user/repo");
    let (processor, ingestor, _, _, _) = create_test_processor(repo_path.clone());

    let source = r#"
package com.example.utils;

public class Calculator {
    public int add(int a, int b) {
        return a + b;
    }

    public double multiply(double x, double y) {
        return x * y;
    }

    public void process(String message) {
        System.out.println(message);
    }
}
"#;

    let file_path = repo_path.join("src/main/java/com/example/utils/Calculator.java");
    let tree = parse_source(source, Language::Java);

    processor
        .process_file(&file_path, &tree, source.as_bytes(), Language::Java)
        .unwrap();

    let rels = ingestor.get_relationships();

    // Find USES_TYPE relationships
    let uses_type_rels: Vec<_> = rels.iter()
        .filter(|r| r.1 == "USES_TYPE")
        .collect();

    // Should have NO USES_TYPE for primitives (int, double, String)
    assert_eq!(
        uses_type_rels.len(), 0,
        "Should NOT have USES_TYPE for primitive types (int, double, String). Got: {:?}",
        uses_type_rels
    );
}

#[test]
fn test_java_generic_parameter_uses_type() {
    // Test that USES_TYPE extracts types from generic PARAMETERS like List<Product>
    // Note: Return types now use RETURNS_TYPE (see test_java_method_returns_type_generic)
    let repo_path = PathBuf::from("/home/user/repo");
    let (processor, ingestor, _, _, _) = create_test_processor(repo_path.clone());

    let source = r#"
package com.example.service;

public class BatchService {
    public void processProducts(List<Product> products) {
        // Process products
    }

    public void updateOrders(Map<String, Order> orderMap) {
        // Update orders
    }
}
"#;

    let file_path = repo_path.join("src/main/java/com/example/service/BatchService.java");
    let tree = parse_source(source, Language::Java);

    processor
        .process_file(&file_path, &tree, source.as_bytes(), Language::Java)
        .unwrap();

    // Flush type relationships to create USES_TYPE relationships
    processor.flush_type_relationships();

    let rels = ingestor.get_relationships();

    // Debug output
    eprintln!("\n=== USES_TYPE for Generic Parameters ===");
    for (from, rel_type, to) in &rels {
        if rel_type == "USES_TYPE" {
            eprintln!("  {} -[{}]-> {}", from, rel_type, to);
        }
    }

    let uses_type_rels: Vec<_> = rels.iter()
        .filter(|r| r.1 == "USES_TYPE")
        .collect();

    // Should extract Product from List<Product> parameter
    let product_uses: Vec<_> = uses_type_rels.iter()
        .filter(|r| r.2 == "Product")
        .collect();
    assert!(
        product_uses.len() >= 1,
        "Should extract Product from List<Product> parameter. Got: {:?}",
        uses_type_rels
    );

    // Should extract Order from Map<String, Order> parameter
    let order_uses: Vec<_> = uses_type_rels.iter()
        .filter(|r| r.2 == "Order")
        .collect();
    assert!(
        order_uses.len() >= 1,
        "Should extract Order from Map<String, Order> parameter. Got: {:?}",
        uses_type_rels
    );
}

// ============================================================================
// DEPENDS_ON Relationship Tests - Class Field Type Dependencies
// ============================================================================

#[test]
fn test_java_class_depends_on_for_fields() {
    // Test that DEPENDS_ON relationships are created for non-primitive field types
    let repo_path = PathBuf::from("/home/user/repo");
    let (processor, ingestor, _, _, _) = create_test_processor(repo_path.clone());

    let source = r#"
package com.example.dao;

public class ProductDao {
    private SessionFactory sessionFactory;
    private ProductRepository productRepository;
    private int maxResults;
    private String tableName;
}
"#;

    let file_path = repo_path.join("src/main/java/com/example/dao/ProductDao.java");
    let tree = parse_source(source, Language::Java);

    processor
        .process_file(&file_path, &tree, source.as_bytes(), Language::Java)
        .unwrap();

    // Flush type relationships to create DEPENDS_ON relationships
    processor.flush_type_relationships();

    let rels = ingestor.get_relationships();

    // Debug output
    eprintln!("\n=== DEPENDS_ON Relationships ===");
    for (from, rel_type, to) in &rels {
        if rel_type == "DEPENDS_ON" {
            eprintln!("  {} -[{}]-> {}", from, rel_type, to);
        }
    }

    // Find DEPENDS_ON relationships
    let depends_on_rels: Vec<_> = rels.iter()
        .filter(|r| r.1 == "DEPENDS_ON")
        .collect();

    // Should have DEPENDS_ON relationships for: SessionFactory, ProductRepository
    // NOT for primitives: int, String
    assert!(
        depends_on_rels.len() >= 2,
        "Expected at least 2 DEPENDS_ON relationships (SessionFactory, ProductRepository). Got: {:?}",
        depends_on_rels
    );

    // Verify specific dependencies
    let session_factory_deps: Vec<_> = depends_on_rels.iter()
        .filter(|r| r.2 == "SessionFactory")
        .collect();
    assert!(
        session_factory_deps.len() >= 1,
        "Should have DEPENDS_ON for SessionFactory. Got: {:?}",
        depends_on_rels
    );

    let product_repo_deps: Vec<_> = depends_on_rels.iter()
        .filter(|r| r.2 == "ProductRepository")
        .collect();
    assert!(
        product_repo_deps.len() >= 1,
        "Should have DEPENDS_ON for ProductRepository. Got: {:?}",
        depends_on_rels
    );

    // Should NOT have DEPENDS_ON for int or String (primitives)
    let int_deps: Vec<_> = depends_on_rels.iter()
        .filter(|r| r.2 == "int")
        .collect();
    assert_eq!(
        int_deps.len(), 0,
        "Should NOT have DEPENDS_ON for primitive int. Got: {:?}",
        depends_on_rels
    );

    let string_deps: Vec<_> = depends_on_rels.iter()
        .filter(|r| r.2 == "String")
        .collect();
    assert_eq!(
        string_deps.len(), 0,
        "Should NOT have DEPENDS_ON for String (treated as primitive). Got: {:?}",
        depends_on_rels
    );
}

// ============================================================================
// RETURNS_TYPE Relationship Tests - Return Type Dependencies
// ============================================================================

#[test]
fn test_java_method_returns_type_for_class_return() {
    // Test that RETURNS_TYPE relationships are created for non-primitive return types
    let repo_path = PathBuf::from("/home/user/repo");
    let (processor, ingestor, _, _, _) = create_test_processor(repo_path.clone());

    let source = r#"
package com.example.service;

public class OrderService {
    public Order createOrder(String name) {
        return new Order();
    }

    public Product getProduct(int id) {
        return null;
    }
}
"#;

    let file_path = repo_path.join("src/main/java/com/example/service/OrderService.java");
    let tree = parse_source(source, Language::Java);

    processor
        .process_file(&file_path, &tree, source.as_bytes(), Language::Java)
        .unwrap();

    // Flush type relationships to create RETURNS_TYPE relationships
    processor.flush_type_relationships();

    let rels = ingestor.get_relationships();

    // Debug output
    eprintln!("\n=== RETURNS_TYPE Relationships ===");
    for (from, rel_type, to) in &rels {
        if rel_type == "RETURNS_TYPE" {
            eprintln!("  {} -[{}]-> {}", from, rel_type, to);
        }
    }

    // Find RETURNS_TYPE relationships
    let returns_type_rels: Vec<_> = rels.iter()
        .filter(|r| r.1 == "RETURNS_TYPE")
        .collect();

    // Should have RETURNS_TYPE for Order and Product
    assert!(
        returns_type_rels.len() >= 2,
        "Expected at least 2 RETURNS_TYPE relationships (Order, Product). Got: {:?}",
        returns_type_rels
    );

    // Verify RETURNS_TYPE for Order
    let order_returns: Vec<_> = returns_type_rels.iter()
        .filter(|r| r.2 == "Order")
        .collect();
    assert!(
        order_returns.len() >= 1,
        "Should have RETURNS_TYPE for Order. Got: {:?}",
        returns_type_rels
    );

    // Verify RETURNS_TYPE for Product
    let product_returns: Vec<_> = returns_type_rels.iter()
        .filter(|r| r.2 == "Product")
        .collect();
    assert!(
        product_returns.len() >= 1,
        "Should have RETURNS_TYPE for Product. Got: {:?}",
        returns_type_rels
    );

    // Verify that RETURNS_TYPE comes from methods
    for rel in &returns_type_rels {
        assert!(
            rel.0.contains("createOrder") || rel.0.contains("getProduct"),
            "RETURNS_TYPE should come from method. Got from: {}",
            rel.0
        );
    }
}

#[test]
fn test_java_method_no_returns_type_for_primitives() {
    // Test that RETURNS_TYPE is NOT created for primitive/void return types
    let repo_path = PathBuf::from("/home/user/repo");
    let (processor, ingestor, _, _, _) = create_test_processor(repo_path.clone());

    let source = r#"
package com.example.utils;

public class Calculator {
    public int add(int a, int b) {
        return a + b;
    }

    public void process() {
        // void method
    }

    public String getName() {
        return "Calculator";
    }

    public boolean isValid() {
        return true;
    }
}
"#;

    let file_path = repo_path.join("src/main/java/com/example/utils/Calculator.java");
    let tree = parse_source(source, Language::Java);

    processor
        .process_file(&file_path, &tree, source.as_bytes(), Language::Java)
        .unwrap();

    // Flush type relationships
    processor.flush_type_relationships();

    let rels = ingestor.get_relationships();

    // Find RETURNS_TYPE relationships
    let returns_type_rels: Vec<_> = rels.iter()
        .filter(|r| r.1 == "RETURNS_TYPE")
        .collect();

    // Should have NO RETURNS_TYPE for primitives (int, void, String, boolean)
    assert_eq!(
        returns_type_rels.len(), 0,
        "Should NOT have RETURNS_TYPE for primitive types (int, void, String, boolean). Got: {:?}",
        returns_type_rels
    );
}

#[test]
fn test_java_method_returns_type_generic() {
    // Test that RETURNS_TYPE extracts types from generics like List<Product>
    let repo_path = PathBuf::from("/home/user/repo");
    let (processor, ingestor, _, _, _) = create_test_processor(repo_path.clone());

    let source = r#"
package com.example.dao;

public class ProductDao {
    public List<Product> getAllProducts() {
        return null;
    }

    public Map<String, Order> getOrderMap() {
        return null;
    }

    public Optional<Customer> findCustomer(int id) {
        return null;
    }
}
"#;

    let file_path = repo_path.join("src/main/java/com/example/dao/ProductDao.java");
    let tree = parse_source(source, Language::Java);

    processor
        .process_file(&file_path, &tree, source.as_bytes(), Language::Java)
        .unwrap();

    // Flush type relationships to create RETURNS_TYPE relationships
    processor.flush_type_relationships();

    let rels = ingestor.get_relationships();

    // Debug output
    eprintln!("\n=== RETURNS_TYPE for Generics ===");
    for (from, rel_type, to) in &rels {
        if rel_type == "RETURNS_TYPE" {
            eprintln!("  {} -[{}]-> {}", from, rel_type, to);
        }
    }

    let returns_type_rels: Vec<_> = rels.iter()
        .filter(|r| r.1 == "RETURNS_TYPE")
        .collect();

    // Should extract Product from List<Product>
    let product_returns: Vec<_> = returns_type_rels.iter()
        .filter(|r| r.2 == "Product")
        .collect();
    assert!(
        product_returns.len() >= 1,
        "Should extract Product from List<Product>. Got: {:?}",
        returns_type_rels
    );

    // Should extract Order from Map<String, Order>
    let order_returns: Vec<_> = returns_type_rels.iter()
        .filter(|r| r.2 == "Order")
        .collect();
    assert!(
        order_returns.len() >= 1,
        "Should extract Order from Map<String, Order>. Got: {:?}",
        returns_type_rels
    );

    // Should extract Customer from Optional<Customer>
    let customer_returns: Vec<_> = returns_type_rels.iter()
        .filter(|r| r.2 == "Customer")
        .collect();
    assert!(
        customer_returns.len() >= 1,
        "Should extract Customer from Optional<Customer>. Got: {:?}",
        returns_type_rels
    );
}

#[test]
fn test_java_method_uses_type_vs_returns_type() {
    // Test that parameter types use USES_TYPE and return types use RETURNS_TYPE
    let repo_path = PathBuf::from("/home/user/repo");
    let (processor, ingestor, _, _, _) = create_test_processor(repo_path.clone());

    let source = r#"
package com.example.service;

public class TransactionService {
    public Receipt processPayment(Customer customer, Payment payment) {
        return new Receipt();
    }
}
"#;

    let file_path = repo_path.join("src/main/java/com/example/service/TransactionService.java");
    let tree = parse_source(source, Language::Java);

    processor
        .process_file(&file_path, &tree, source.as_bytes(), Language::Java)
        .unwrap();

    // Flush type relationships
    processor.flush_type_relationships();

    let rels = ingestor.get_relationships();

    // Debug output
    eprintln!("\n=== Type Relationships ===");
    for (from, rel_type, to) in &rels {
        if rel_type == "USES_TYPE" || rel_type == "RETURNS_TYPE" {
            eprintln!("  {} -[{}]-> {}", from, rel_type, to);
        }
    }

    // Find USES_TYPE relationships (for parameters)
    let uses_type_rels: Vec<_> = rels.iter()
        .filter(|r| r.1 == "USES_TYPE")
        .collect();

    // Find RETURNS_TYPE relationships (for return type)
    let returns_type_rels: Vec<_> = rels.iter()
        .filter(|r| r.1 == "RETURNS_TYPE")
        .collect();

    // Customer and Payment should have USES_TYPE (they are parameters)
    let customer_uses: Vec<_> = uses_type_rels.iter()
        .filter(|r| r.2 == "Customer")
        .collect();
    assert!(
        customer_uses.len() >= 1,
        "Customer should have USES_TYPE (parameter). Got USES_TYPE: {:?}",
        uses_type_rels
    );

    let payment_uses: Vec<_> = uses_type_rels.iter()
        .filter(|r| r.2 == "Payment")
        .collect();
    assert!(
        payment_uses.len() >= 1,
        "Payment should have USES_TYPE (parameter). Got USES_TYPE: {:?}",
        uses_type_rels
    );

    // Receipt should have RETURNS_TYPE (it's the return type)
    let receipt_returns: Vec<_> = returns_type_rels.iter()
        .filter(|r| r.2 == "Receipt")
        .collect();
    assert!(
        receipt_returns.len() >= 1,
        "Receipt should have RETURNS_TYPE (return type). Got RETURNS_TYPE: {:?}",
        returns_type_rels
    );

    // Receipt should NOT have USES_TYPE
    let receipt_uses: Vec<_> = uses_type_rels.iter()
        .filter(|r| r.2 == "Receipt")
        .collect();
    assert_eq!(
        receipt_uses.len(), 0,
        "Receipt should NOT have USES_TYPE (it's return type, not parameter). Got: {:?}",
        receipt_uses
    );

    // Customer should NOT have RETURNS_TYPE
    let customer_returns: Vec<_> = returns_type_rels.iter()
        .filter(|r| r.2 == "Customer")
        .collect();
    assert_eq!(
        customer_returns.len(), 0,
        "Customer should NOT have RETURNS_TYPE (it's parameter, not return type). Got: {:?}",
        customer_returns
    );
}

// ============================================================================
// Language Property Tests - Verify that 'language' is stored on all code entity nodes
// ============================================================================

#[test]
fn test_function_node_has_language_property() {
    // Test that Function nodes have the 'language' property set correctly
    let repo_path = PathBuf::from("/home/user/repo");
    let (processor, ingestor, _, _, _) = create_test_processor(repo_path.clone());

    let source = r#"
def calculate_sum(a, b):
    return a + b
"#;

    let file_path = repo_path.join("utils.py");
    let tree = parse_source(source, Language::Python);

    processor
        .process_file(&file_path, &tree, source.as_bytes(), Language::Python)
        .unwrap();

    let nodes = ingestor.get_nodes();
    let func_node = nodes.iter().find(|n| n.0 == "Function").unwrap();

    // Verify language property exists and is correct
    assert!(
        func_node.1.contains_key("language"),
        "Function node should have 'language' property"
    );
    assert_eq!(
        func_node.1.get("language").unwrap(),
        "Python",
        "Function language should be 'Python'"
    );
}

#[test]
fn test_class_node_has_language_property() {
    // Test that Class nodes have the 'language' property set correctly
    let repo_path = PathBuf::from("/home/user/repo");
    let (processor, ingestor, _, _, _) = create_test_processor(repo_path.clone());

    let source = r#"
class User:
    def __init__(self, name):
        self.name = name
"#;

    let file_path = repo_path.join("models.py");
    let tree = parse_source(source, Language::Python);

    processor
        .process_file(&file_path, &tree, source.as_bytes(), Language::Python)
        .unwrap();

    let nodes = ingestor.get_nodes();
    let class_node = nodes.iter().find(|n| n.0 == "Class").unwrap();

    // Verify language property exists and is correct
    assert!(
        class_node.1.contains_key("language"),
        "Class node should have 'language' property"
    );
    assert_eq!(
        class_node.1.get("language").unwrap(),
        "Python",
        "Class language should be 'Python'"
    );
}

#[test]
fn test_method_node_has_language_property() {
    // Test that Method nodes have the 'language' property set correctly
    let repo_path = PathBuf::from("/home/user/repo");
    let (processor, ingestor, _, _, _) = create_test_processor(repo_path.clone());

    let source = r#"
class Calculator:
    def add(self, a, b):
        return a + b
"#;

    let file_path = repo_path.join("calc.py");
    let tree = parse_source(source, Language::Python);

    processor
        .process_file(&file_path, &tree, source.as_bytes(), Language::Python)
        .unwrap();

    let nodes = ingestor.get_nodes();
    let method_nodes: Vec<_> = nodes.iter().filter(|n| n.0 == "Method").collect();

    assert!(!method_nodes.is_empty(), "Should have at least one Method node");

    for method_node in method_nodes {
        assert!(
            method_node.1.contains_key("language"),
            "Method node should have 'language' property"
        );
        assert_eq!(
            method_node.1.get("language").unwrap(),
            "Python",
            "Method language should be 'Python'"
        );
    }
}

#[test]
fn test_module_node_has_language_property() {
    // Test that Module nodes have the 'language' property set correctly
    let repo_path = PathBuf::from("/home/user/repo");
    let (processor, ingestor, _, _, _) = create_test_processor(repo_path.clone());

    let source = "def hello(): pass";

    let file_path = repo_path.join("hello.py");
    let tree = parse_source(source, Language::Python);

    processor
        .process_file(&file_path, &tree, source.as_bytes(), Language::Python)
        .unwrap();

    let nodes = ingestor.get_nodes();
    let module_node = nodes.iter().find(|n| n.0 == "Module").unwrap();

    // Verify language property exists and is correct
    assert!(
        module_node.1.contains_key("language"),
        "Module node should have 'language' property"
    );
    assert_eq!(
        module_node.1.get("language").unwrap(),
        "Python",
        "Module language should be 'Python'"
    );
}

#[test]
fn test_java_nodes_have_language_property() {
    // Test that Java Class and Method nodes have the 'language' property
    let repo_path = PathBuf::from("/home/user/repo");
    let (processor, ingestor, _, _, _) = create_test_processor(repo_path.clone());

    let source = r#"
package com.example;

public class Calculator {
    public int add(int a, int b) {
        return a + b;
    }
}
"#;

    let file_path = repo_path.join("src/com/example/Calculator.java");
    let tree = parse_source(source, Language::Java);

    processor
        .process_file(&file_path, &tree, source.as_bytes(), Language::Java)
        .unwrap();

    let nodes = ingestor.get_nodes();

    // Verify Class has language property
    let class_node = nodes.iter().find(|n| n.0 == "Class").unwrap();
    assert_eq!(
        class_node.1.get("language").unwrap(),
        "Java",
        "Java Class should have language='Java'"
    );

    // Verify Method has language property
    let method_nodes: Vec<_> = nodes.iter().filter(|n| n.0 == "Method").collect();
    for method_node in method_nodes {
        assert_eq!(
            method_node.1.get("language").unwrap(),
            "Java",
            "Java Method should have language='Java'"
        );
    }

    // Verify Module has language property
    let module_node = nodes.iter().find(|n| n.0 == "Module").unwrap();
    assert_eq!(
        module_node.1.get("language").unwrap(),
        "Java",
        "Java Module should have language='Java'"
    );
}

#[test]
fn test_javascript_nodes_have_language_property() {
    // Test that JavaScript Function nodes have the 'language' property
    let repo_path = PathBuf::from("/home/user/repo");
    let (processor, ingestor, _, _, _) = create_test_processor(repo_path.clone());

    let source = r#"
function calculateTotal(items) {
    return items.reduce((sum, item) => sum + item.price, 0);
}
"#;

    let file_path = repo_path.join("utils.js");
    let tree = parse_source(source, Language::JavaScript);

    processor
        .process_file(&file_path, &tree, source.as_bytes(), Language::JavaScript)
        .unwrap();

    let nodes = ingestor.get_nodes();

    // Verify Function has language property
    let func_node = nodes.iter().find(|n| n.0 == "Function").unwrap();
    assert_eq!(
        func_node.1.get("language").unwrap(),
        "JavaScript",
        "JavaScript Function should have language='JavaScript'"
    );
}

#[test]
fn test_rust_nodes_have_language_property() {
    // Test that Rust Function nodes have the 'language' property
    let repo_path = PathBuf::from("/home/user/repo");
    let (processor, ingestor, _, _, _) = create_test_processor(repo_path.clone());

    let source = r#"
fn calculate_sum(a: i32, b: i32) -> i32 {
    a + b
}
"#;

    let file_path = repo_path.join("src/lib.rs");
    let tree = parse_source(source, Language::Rust);

    processor
        .process_file(&file_path, &tree, source.as_bytes(), Language::Rust)
        .unwrap();

    let nodes = ingestor.get_nodes();

    // Verify Function has language property
    let func_node = nodes.iter().find(|n| n.0 == "Function").unwrap();
    assert_eq!(
        func_node.1.get("language").unwrap(),
        "Rust",
        "Rust Function should have language='Rust'"
    );
}

#[test]
fn test_all_node_types_have_required_properties() {
    // Comprehensive test: Verify all enrichable nodes have required properties
    // for enrichment: qualified_name, name, file_path, start_line, end_line, language
    let repo_path = PathBuf::from("/home/user/repo");
    let (processor, ingestor, _, _, _) = create_test_processor(repo_path.clone());

    let source = r#"
class UserService:
    def get_user(self, user_id):
        return None

def helper_function():
    pass
"#;

    let file_path = repo_path.join("services.py");
    let tree = parse_source(source, Language::Python);

    processor
        .process_file(&file_path, &tree, source.as_bytes(), Language::Python)
        .unwrap();

    let nodes = ingestor.get_nodes();

    // Check Function nodes
    for (node_type, props) in &nodes {
        if node_type == "Function" || node_type == "Method" || node_type == "Class" {
            let required_props = ["qualified_name", "name", "file_path", "start_line", "end_line", "language"];
            for prop in required_props {
                assert!(
                    props.contains_key(prop),
                    "{} node should have '{}' property. Properties: {:?}",
                    node_type, prop, props.keys().collect::<Vec<_>>()
                );
            }
        }
    }
}

#[test]
fn test_python_function_returns_type() {
    // Test RETURNS_TYPE for Python functions with type hints
    let repo_path = PathBuf::from("/home/user/repo");
    let (processor, ingestor, _, _, _) = create_test_processor(repo_path.clone());

    let source = r#"
class Order:
    pass

class Customer:
    pass

def get_order(id: int) -> Order:
    return Order()

def find_customer(name: str) -> Customer:
    return Customer()
"#;

    let file_path = repo_path.join("services.py");
    let tree = parse_source(source, Language::Python);

    processor
        .process_file(&file_path, &tree, source.as_bytes(), Language::Python)
        .unwrap();

    // Flush type relationships
    processor.flush_type_relationships();

    let rels = ingestor.get_relationships();

    // Debug output
    eprintln!("\n=== Python RETURNS_TYPE ===");
    for (from, rel_type, to) in &rels {
        if rel_type == "RETURNS_TYPE" {
            eprintln!("  {} -[{}]-> {}", from, rel_type, to);
        }
    }

    let returns_type_rels: Vec<_> = rels.iter()
        .filter(|r| r.1 == "RETURNS_TYPE")
        .collect();

    // Should have RETURNS_TYPE for Order (may be resolved to FQN)
    let order_returns: Vec<_> = returns_type_rels.iter()
        .filter(|r| r.2.contains("Order"))
        .collect();
    assert!(
        order_returns.len() >= 1,
        "Python function should have RETURNS_TYPE for Order. Got: {:?}",
        returns_type_rels
    );

    // Should have RETURNS_TYPE for Customer (may be resolved to FQN)
    let customer_returns: Vec<_> = returns_type_rels.iter()
        .filter(|r| r.2.contains("Customer"))
        .collect();
    assert!(
        customer_returns.len() >= 1,
        "Python function should have RETURNS_TYPE for Customer. Got: {:?}",
        returns_type_rels
    );
}

#[test]
fn test_typescript_function_returns_type() {
    // Test RETURNS_TYPE for TypeScript functions
    let repo_path = PathBuf::from("/home/user/repo");
    let (processor, ingestor, _, _, _) = create_test_processor(repo_path.clone());

    let source = r#"
interface Product {}
interface Order {}

function createProduct(name: string): Product {
    return {};
}

async function fetchOrder(id: number): Promise<Order> {
    return {};
}
"#;

    let file_path = repo_path.join("services.ts");
    let tree = parse_source(source, Language::TypeScript);

    processor
        .process_file(&file_path, &tree, source.as_bytes(), Language::TypeScript)
        .unwrap();

    // Flush type relationships
    processor.flush_type_relationships();

    let rels = ingestor.get_relationships();

    // Debug output
    eprintln!("\n=== TypeScript RETURNS_TYPE ===");
    for (from, rel_type, to) in &rels {
        if rel_type == "RETURNS_TYPE" {
            eprintln!("  {} -[{}]-> {}", from, rel_type, to);
        }
    }

    let returns_type_rels: Vec<_> = rels.iter()
        .filter(|r| r.1 == "RETURNS_TYPE")
        .collect();

    // Should have RETURNS_TYPE for Product (may have colon prefix due to TypeScript syntax)
    let product_returns: Vec<_> = returns_type_rels.iter()
        .filter(|r| r.2.contains("Product"))
        .collect();
    assert!(
        product_returns.len() >= 1,
        "TypeScript function should have RETURNS_TYPE for Product. Got: {:?}",
        returns_type_rels
    );

    // Should have RETURNS_TYPE for Order (from Promise<Order>, may be resolved to FQN)
    let order_returns: Vec<_> = returns_type_rels.iter()
        .filter(|r| r.2.contains("Order"))
        .collect();
    assert!(
        order_returns.len() >= 1,
        "TypeScript async function should have RETURNS_TYPE for Order (from Promise<Order>). Got: {:?}",
        returns_type_rels
    );
}

#[test]
fn test_java_class_depends_on_for_generic_fields() {
    // Test that DEPENDS_ON extracts types from generic fields like List<Product>
    let repo_path = PathBuf::from("/home/user/repo");
    let (processor, ingestor, _, _, _) = create_test_processor(repo_path.clone());

    let source = r#"
package com.example.service;

public class OrderService {
    private List<Product> products;
    private Map<String, Customer> customerCache;
    private UserRepository userRepository;
}
"#;

    let file_path = repo_path.join("src/main/java/com/example/service/OrderService.java");
    let tree = parse_source(source, Language::Java);

    processor
        .process_file(&file_path, &tree, source.as_bytes(), Language::Java)
        .unwrap();

    // Flush type relationships to create DEPENDS_ON relationships
    processor.flush_type_relationships();

    let rels = ingestor.get_relationships();

    // Debug output
    eprintln!("\n=== DEPENDS_ON for Generic Fields ===");
    for (from, rel_type, to) in &rels {
        if rel_type == "DEPENDS_ON" {
            eprintln!("  {} -[{}]-> {}", from, rel_type, to);
        }
    }

    let depends_on_rels: Vec<_> = rels.iter()
        .filter(|r| r.1 == "DEPENDS_ON")
        .collect();

    // Should extract Product from List<Product>
    let product_deps: Vec<_> = depends_on_rels.iter()
        .filter(|r| r.2 == "Product")
        .collect();
    assert!(
        product_deps.len() >= 1,
        "Should extract Product from List<Product>. Got: {:?}",
        depends_on_rels
    );

    // Should extract Customer from Map<String, Customer>
    let customer_deps: Vec<_> = depends_on_rels.iter()
        .filter(|r| r.2 == "Customer")
        .collect();
    assert!(
        customer_deps.len() >= 1,
        "Should extract Customer from Map<String, Customer>. Got: {:?}",
        depends_on_rels
    );

    // Should have UserRepository dependency
    let user_repo_deps: Vec<_> = depends_on_rels.iter()
        .filter(|r| r.2 == "UserRepository")
        .collect();
    assert!(
        user_repo_deps.len() >= 1,
        "Should have DEPENDS_ON for UserRepository. Got: {:?}",
        depends_on_rels
    );
}

// ============================================================================
// External Package Detection Tests
// ============================================================================

#[test]
fn test_external_package_detection() {
    // Test that external packages are detected after processing
    let repo_path = PathBuf::from("/home/user/repo");
    let (processor, ingestor, _, simple_name_lookup, _) = create_test_processor(repo_path.clone());

    let source = r#"
package com.example.service;

public class ProductService {
    private SessionFactory sessionFactory;
    private ProductRepository productRepository;

    public List<Product> getProducts() {
        return null;
    }
}
"#;

    let file_path = repo_path.join("src/main/java/com/example/service/ProductService.java");
    let tree = parse_source(source, Language::Java);

    // Process the file
    processor
        .process_file(&file_path, &tree, source.as_bytes(), Language::Java)
        .unwrap();

    // Add "Product" and "ProductRepository" to known types to simulate them being in the codebase
    {
        let mut lookup = simple_name_lookup.write().unwrap();
        lookup.insert("Product".to_string(), vec!["com.example.model.Product".to_string()]);
        lookup.insert("ProductRepository".to_string(), vec!["com.example.dao.ProductRepository".to_string()]);
    }

    // Flush type relationships to populate referenced_types
    processor.flush_type_relationships();

    // Resolve external packages
    let external_count = processor.resolve_external_packages();

    // Debug output
    let nodes = ingestor.get_nodes();
    eprintln!("\n=== ExternalPackage Nodes ===");
    for (node_type, props) in &nodes {
        if node_type == "ExternalPackage" {
            eprintln!("  {} -> {:?}", node_type, props);
        }
    }

    // Should have ExternalPackage nodes for types NOT in the codebase
    // SessionFactory is external (Hibernate), List is external (java.util)
    // Product and ProductRepository should NOT be external (we added them to lookup)
    assert!(
        external_count >= 1,
        "Should have at least 1 ExternalPackage (SessionFactory). Got: {}",
        external_count
    );

    // Verify SessionFactory has correct package inference
    let external_nodes: Vec<_> = nodes.iter()
        .filter(|n| n.0 == "ExternalPackage")
        .collect();

    let session_factory_node = external_nodes.iter()
        .find(|n| n.1.get("name") == Some(&"SessionFactory".to_string()));

    assert!(
        session_factory_node.is_some(),
        "SessionFactory should be detected as external. External nodes: {:?}",
        external_nodes
    );

    if let Some(sf_node) = session_factory_node {
        assert_eq!(
            sf_node.1.get("package"),
            Some(&"org.hibernate".to_string()),
            "SessionFactory should have package org.hibernate"
        );
    }
}

#[test]
fn test_external_package_not_created_for_internal_types() {
    // Test that types defined in the codebase don't get ExternalPackage nodes
    let repo_path = PathBuf::from("/home/user/repo");
    let (processor, ingestor, _, simple_name_lookup, _) = create_test_processor(repo_path.clone());

    // First, process a file that defines Product class
    let product_source = r#"
package com.example.model;

public class Product {
    private String name;
    private double price;
}
"#;

    let product_file = repo_path.join("src/main/java/com/example/model/Product.java");
    let product_tree = parse_source(product_source, Language::Java);

    processor
        .process_file(&product_file, &product_tree, product_source.as_bytes(), Language::Java)
        .unwrap();

    // Now process a file that uses Product
    let service_source = r#"
package com.example.service;

public class ProductService {
    public void saveProduct(Product product) {}
}
"#;

    let service_file = repo_path.join("src/main/java/com/example/service/ProductService.java");
    let service_tree = parse_source(service_source, Language::Java);

    processor
        .process_file(&service_file, &service_tree, service_source.as_bytes(), Language::Java)
        .unwrap();

    // Resolve external packages
    let external_count = processor.resolve_external_packages();

    // Debug output
    let nodes = ingestor.get_nodes();
    eprintln!("\n=== Nodes ===");
    for (node_type, props) in &nodes {
        if node_type == "ExternalPackage" || node_type == "Class" {
            eprintln!("  {} -> name={:?}", node_type, props.get("name"));
        }
    }

    // Product should NOT be external because it's defined in the codebase
    let external_nodes: Vec<_> = nodes.iter()
        .filter(|n| n.0 == "ExternalPackage" && n.1.get("name") == Some(&"Product".to_string()))
        .collect();

    assert!(
        external_nodes.is_empty(),
        "Product should NOT be an ExternalPackage (it's defined in codebase). Got: {:?}",
        external_nodes
    );
}
