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

    let processor = DefinitionProcessorImpl::new(
        ingestor.clone(),
        repo_path,
        "test_project".to_string(),
        function_registry.clone(),
        simple_name_lookup.clone(),
        module_qn_to_file_path.clone(),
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
    assert_eq!(result.entities_count, 2); // Module + Class
    assert_eq!(result.relationships_count, 2); // DEFINES + CONTAINS_MODULE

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
    assert_eq!(result.entities_count, 3); // Module + 2 Classes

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
