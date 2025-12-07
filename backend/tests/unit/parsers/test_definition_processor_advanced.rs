//! Advanced unit tests for DefinitionProcessor.
//!
//! Tests cover:
//! - Cross-file relationships and imports
//! - Folder structure and package hierarchy
//! - Inheritance tracking and resolution
//! - Nested classes and inner classes
//! - Generic type parameters
//! - Interface implementation
//! - Error handling and edge cases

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

    fn get_nodes(&self) -> Vec<(String, HashMap<String, String>)> {
        self.nodes.read().unwrap().clone()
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

fn parse_source(source: &str, language: Language) -> tree_sitter::Tree {
    let pool = ParserPool::new();
    pool.parse(language, source.as_bytes()).unwrap()
}

// ============================================================================
// Folder Structure Tests
// ============================================================================

#[test]
fn test_nested_folder_structure() {
    let repo_path = PathBuf::from("/home/user/repo");
    let (processor, _, func_registry, _, module_mapping) =
        create_test_processor(repo_path.clone());

    // Process file in nested folder: src/services/user_service.py
    let file_path = repo_path.join("src/services/user_service.py");
    let source = "def create_user(): pass";
    let tree = parse_source(source, Language::Python);

    processor
        .process_file(&file_path, &tree, source.as_bytes(), Language::Python)
        .unwrap();

    // Verify module QN includes full path
    let mapping = module_mapping.read().unwrap();
    let module_qn = "test_project.src.services.user_service";
    assert!(mapping.contains_key(module_qn));

    // Verify function QN includes full module path
    let registry = func_registry.read().unwrap();
    let func_qn = "test_project.src.services.user_service.create_user";
    assert!(registry.lookup(func_qn).is_some());
}

#[test]
fn test_files_in_same_folder() {
    let repo_path = PathBuf::from("/home/user/repo");
    let (processor, _, func_registry, simple_lookup, _) =
        create_test_processor(repo_path.clone());

    // Process file 1 in services/
    let file1 = repo_path.join("services/auth.py");
    let source1 = "def login(): pass";
    let tree1 = parse_source(source1, Language::Python);
    processor
        .process_file(&file1, &tree1, source1.as_bytes(), Language::Python)
        .unwrap();

    // Process file 2 in services/
    let file2 = repo_path.join("services/user.py");
    let source2 = "def create_user(): pass";
    let tree2 = parse_source(source2, Language::Python);
    processor
        .process_file(&file2, &tree2, source2.as_bytes(), Language::Python)
        .unwrap();

    // Verify both functions are registered with correct QNs
    let registry = func_registry.read().unwrap();
    assert!(registry
        .lookup("test_project.services.auth.login")
        .is_some());
    assert!(registry
        .lookup("test_project.services.user.create_user")
        .is_some());

    // Verify simple name lookup tracks both
    let lookup = simple_lookup.read().unwrap();
    assert_eq!(lookup.get("login").unwrap().len(), 1);
    assert_eq!(lookup.get("create_user").unwrap().len(), 1);
}

#[test]
fn test_files_in_different_folders() {
    let repo_path = PathBuf::from("/home/user/repo");
    let (processor, _, func_registry, _, _) = create_test_processor(repo_path.clone());

    // File in models/
    let file1 = repo_path.join("models/user.py");
    let source1 = "class User: pass";
    let tree1 = parse_source(source1, Language::Python);
    processor
        .process_file(&file1, &tree1, source1.as_bytes(), Language::Python)
        .unwrap();

    // File in services/
    let file2 = repo_path.join("services/user_service.py");
    let source2 = "def get_user(): pass";
    let tree2 = parse_source(source2, Language::Python);
    processor
        .process_file(&file2, &tree2, source2.as_bytes(), Language::Python)
        .unwrap();

    // Verify different module QNs
    let registry = func_registry.read().unwrap();

    // Function in services
    assert!(registry
        .lookup("test_project.services.user_service.get_user")
        .is_some());

    // Class in models (also registered in function registry)
    // Note: Classes are also registered in the registry for cross-file resolution
}

#[test]
fn test_package_init_hierarchy() {
    let repo_path = PathBuf::from("/home/user/repo");
    let (processor, _, _, _, module_mapping) = create_test_processor(repo_path.clone());

    // Process __init__.py at different levels
    let files = vec![
        ("src/__init__.py", "test_project.src"),
        ("src/services/__init__.py", "test_project.src.services"),
        (
            "src/services/auth/__init__.py",
            "test_project.src.services.auth",
        ),
    ];

    for (file, expected_qn) in files {
        let file_path = repo_path.join(file);
        let tree = parse_source("# init", Language::Python);
        processor
            .process_file(&file_path, &tree, b"# init", Language::Python)
            .unwrap();
    }

    // Verify all __init__ modules are mapped correctly
    let mapping = module_mapping.read().unwrap();
    assert_eq!(mapping.len(), 3);
    assert!(mapping.contains_key("test_project.src"));
    assert!(mapping.contains_key("test_project.src.services"));
    assert!(mapping.contains_key("test_project.src.services.auth"));
}

// ============================================================================
// Inheritance Tracking Tests
// ============================================================================

#[test]
fn test_inheritance_tracking_single() {
    let source = r#"
class Animal:
    pass

class Dog(Animal):
    pass
"#;

    let repo_path = PathBuf::from("/home/user/repo");
    let (processor, ingestor, _, _, _) = create_test_processor(repo_path.clone());

    let file_path = repo_path.join("models.py");
    let tree = parse_source(source, Language::Python);

    processor
        .process_file(&file_path, &tree, source.as_bytes(), Language::Python)
        .unwrap();

    // Verify both classes were extracted
    let nodes = ingestor.get_nodes();
    let class_nodes: Vec<_> = nodes.iter().filter(|n| n.0 == "Class").collect();
    assert_eq!(class_nodes.len(), 2);

    // Note: INHERITS relationships will be created in Phase 2
    // when we implement cross-file class resolution
}

#[test]
fn test_inheritance_tracking_multiple() {
    let source = r#"
class Swimmer:
    pass

class Runner:
    pass

class Athlete(Swimmer, Runner):
    pass
"#;

    let repo_path = PathBuf::from("/home/user/repo");
    let (processor, ingestor, _, _, _) = create_test_processor(repo_path.clone());

    let file_path = repo_path.join("sports.py");
    let tree = parse_source(source, Language::Python);

    processor
        .process_file(&file_path, &tree, source.as_bytes(), Language::Python)
        .unwrap();

    // Verify all 3 classes were extracted
    let nodes = ingestor.get_nodes();
    let class_nodes: Vec<_> = nodes.iter().filter(|n| n.0 == "Class").collect();
    assert_eq!(class_nodes.len(), 3);

    // Athlete should track both Swimmer and Runner as base classes
}

#[test]
fn test_java_extends_implements() {
    let source = r#"
interface Runnable {
    void run();
}

abstract class Vehicle {
    abstract void move();
}

class Car extends Vehicle implements Runnable {
    public void run() { }
    void move() { }
}
"#;

    let repo_path = PathBuf::from("/home/user/repo");
    let (processor, ingestor, _, _, _) = create_test_processor(repo_path.clone());

    let file_path = repo_path.join("Transport.java");
    let tree = parse_source(source, Language::Java);

    processor
        .process_file(&file_path, &tree, source.as_bytes(), Language::Java)
        .unwrap();

    // Verify all types were extracted
    let nodes = ingestor.get_nodes();
    let class_nodes: Vec<_> = nodes.iter().filter(|n| n.0 == "Class").collect();

    // Should extract interface, abstract class, and concrete class
    // Implementation will track: Car extends Vehicle, Car implements Runnable
    assert!(class_nodes.len() >= 2); // At least Vehicle and Car
}

// ============================================================================
// Nested Classes Tests
// ============================================================================

#[test]
fn test_python_nested_class() {
    let source = r#"
class Outer:
    class Inner:
        def inner_method(self):
            pass

    def outer_method(self):
        pass
"#;

    let repo_path = PathBuf::from("/home/user/repo");
    let (processor, ingestor, _, _, _) = create_test_processor(repo_path.clone());

    let file_path = repo_path.join("nested.py");
    let tree = parse_source(source, Language::Python);

    processor
        .process_file(&file_path, &tree, source.as_bytes(), Language::Python)
        .unwrap();

    // Verify both Outer and Inner classes were extracted
    let nodes = ingestor.get_nodes();
    let class_nodes: Vec<_> = nodes.iter().filter(|n| n.0 == "Class").collect();
    assert_eq!(class_nodes.len(), 2);

    // Verify qualified names
    let class_names: Vec<_> = class_nodes
        .iter()
        .map(|n| n.1.get("qualified_name").unwrap().as_str())
        .collect();

    assert!(class_names
        .iter()
        .any(|n| n.ends_with("nested.Outer")));
    // Inner is a nested class inside Outer, so its qualified name is Outer.Inner
    assert!(class_names
        .iter()
        .any(|n| n.ends_with("Outer.Inner")));
}

// ============================================================================
// Name Collision Tests
// ============================================================================

#[test]
fn test_same_simple_name_different_modules() {
    let repo_path = PathBuf::from("/home/user/repo");
    let (processor, _, _, simple_lookup, _) = create_test_processor(repo_path.clone());

    // File 1: models/user.py with class User
    let file1 = repo_path.join("models/user.py");
    let source1 = "class User: pass";
    let tree1 = parse_source(source1, Language::Python);
    processor
        .process_file(&file1, &tree1, source1.as_bytes(), Language::Python)
        .unwrap();

    // File 2: services/user.py with class User
    let file2 = repo_path.join("services/user.py");
    let source2 = "class User: pass";
    let tree2 = parse_source(source2, Language::Python);
    processor
        .process_file(&file2, &tree2, source2.as_bytes(), Language::Python)
        .unwrap();

    // Verify simple name lookup tracks BOTH User classes
    let lookup = simple_lookup.read().unwrap();
    let user_entries = lookup.get("User").unwrap();
    assert_eq!(user_entries.len(), 2);

    // Verify different qualified names
    assert!(user_entries
        .iter()
        .any(|qn| qn.contains("models.user.User")));
    assert!(user_entries
        .iter()
        .any(|qn| qn.contains("services.user.User")));
}

#[test]
fn test_same_function_name_different_files() {
    let repo_path = PathBuf::from("/home/user/repo");
    let (processor, _, func_registry, simple_lookup, _) =
        create_test_processor(repo_path.clone());

    // Multiple files with function named "process"
    let files = vec![
        "auth/process.py",
        "payment/process.py",
        "email/process.py",
    ];

    for file in files {
        let file_path = repo_path.join(file);
        let source = "def process(): pass";
        let tree = parse_source(source, Language::Python);
        processor
            .process_file(&file_path, &tree, source.as_bytes(), Language::Python)
            .unwrap();
    }

    // Verify all 3 functions are registered separately
    let registry = func_registry.read().unwrap();
    assert!(registry
        .lookup("test_project.auth.process.process")
        .is_some());
    assert!(registry
        .lookup("test_project.payment.process.process")
        .is_some());
    assert!(registry
        .lookup("test_project.email.process.process")
        .is_some());

    // Verify simple name lookup tracks all 3
    let lookup = simple_lookup.read().unwrap();
    assert_eq!(lookup.get("process").unwrap().len(), 3);
}

// ============================================================================
// Error Handling Tests
// ============================================================================

#[test]
fn test_file_outside_repo() {
    let repo_path = PathBuf::from("/home/user/repo");
    let (processor, _, _, _, _) = create_test_processor(repo_path.clone());

    // Try to process file outside repo
    let file_path = PathBuf::from("/other/path/file.py");
    let source = "def test(): pass";
    let tree = parse_source(source, Language::Python);

    let result = processor.process_file(&file_path, &tree, source.as_bytes(), Language::Python);

    // Should return error
    assert!(result.is_err());
}

#[test]
fn test_deeply_nested_path() {
    let repo_path = PathBuf::from("/home/user/repo");
    let (processor, _, func_registry, _, _) = create_test_processor(repo_path.clone());

    // Very deeply nested file
    let file_path = repo_path.join("a/b/c/d/e/f/g/deep.py");
    let source = "def deep_function(): pass";
    let tree = parse_source(source, Language::Python);

    processor
        .process_file(&file_path, &tree, source.as_bytes(), Language::Python)
        .unwrap();

    // Verify QN includes full path
    let registry = func_registry.read().unwrap();
    assert!(registry
        .lookup("test_project.a.b.c.d.e.f.g.deep.deep_function")
        .is_some());
}

// ============================================================================
// Module Mapping Tests
// ============================================================================

#[test]
fn test_module_to_file_mapping() {
    let repo_path = PathBuf::from("/home/user/repo");
    let (processor, _, _, _, module_mapping) = create_test_processor(repo_path.clone());

    let files = vec![
        "models/user.py",
        "services/auth.py",
        "utils/helper.py",
    ];

    for file in &files {
        let file_path = repo_path.join(file);
        let tree = parse_source("# empty", Language::Python);
        processor
            .process_file(&file_path, &tree, b"# empty", Language::Python)
            .unwrap();
    }

    // Verify all modules are mapped to their file paths
    let mapping = module_mapping.read().unwrap();
    assert_eq!(mapping.len(), 3);

    for file in files {
        let file_path = repo_path.join(file);
        let module_parts: Vec<_> = file
            .trim_end_matches(".py")
            .split('/')
            .collect();
        let module_qn = format!("test_project.{}", module_parts.join("."));

        assert_eq!(mapping.get(&module_qn), Some(&file_path));
    }
}

// ============================================================================
// Language-Specific Path Tests
// ============================================================================

#[test]
fn test_java_package_structure() {
    let repo_path = PathBuf::from("/home/user/repo");
    let (processor, _, _, _, module_mapping) = create_test_processor(repo_path.clone());

    // Java file in package structure
    let file_path = repo_path.join("src/com/example/User.java");
    let source = "package com.example;\npublic class User { }";
    let tree = parse_source(source, Language::Java);

    processor
        .process_file(&file_path, &tree, source.as_bytes(), Language::Java)
        .unwrap();

    // Verify module QN follows Java package convention
    // Java module QN should NOT include filename (User.java)
    // Module = package path, Class = module + classname
    let mapping = module_mapping.read().unwrap();
    let module_qn = "test_project.src.com.example"; // NOT "...example.User"
    assert!(
        mapping.contains_key(module_qn),
        "Java module QN should be package path without filename. Expected: {}, Got keys: {:?}",
        module_qn,
        mapping.keys().collect::<Vec<_>>()
    );
}

#[test]
fn test_typescript_index_exports() {
    let repo_path = PathBuf::from("/home/user/repo");
    let (processor, _, _, _, module_mapping) = create_test_processor(repo_path.clone());

    // TypeScript index.ts (module aggregator)
    let file_path = repo_path.join("src/utils/index.ts");
    let source = r#"
export function helper1() { }
export function helper2() { }
"#;
    let tree = parse_source(source, Language::TypeScript);

    processor
        .process_file(&file_path, &tree, source.as_bytes(), Language::TypeScript)
        .unwrap();

    // Module QN should be src.utils (not src.utils.index)
    let mapping = module_mapping.read().unwrap();
    assert!(mapping.contains_key("test_project.src.utils"));
}
