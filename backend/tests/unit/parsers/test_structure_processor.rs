//! Unit tests for IngestingStructureProcessor and relationship creation.
//!
//! Tests cover:
//! - CONTAINS_PACKAGE relationships
//! - CONTAINS_FOLDER relationships
//! - CONTAINS_FILE relationships
//! - Node creation (Package, Folder, File)
//! - Qualified name format for relationships

use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, RwLock};
use tempfile::TempDir;

use code_graph_rag::parsers::{
    factory::{GraphIngestor, SharedIngestor},
    structure_processor::{IngestingStructureProcessor, process_and_ingest_files, StructureProcessor},
    processor_traits::StructureProcessor as StructureProcessorTrait,
};

// ============================================================================
// Test Helpers
// ============================================================================

/// Mock ingestor for testing relationship creation.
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

    fn get_nodes_by_type(&self, node_type: &str) -> Vec<HashMap<String, String>> {
        self.nodes
            .read()
            .unwrap()
            .iter()
            .filter(|(t, _)| t == node_type)
            .map(|(_, props)| props.clone())
            .collect()
    }

    fn get_relationships_by_type(&self, rel_type: &str) -> Vec<(String, String)> {
        self.relationships
            .read()
            .unwrap()
            .iter()
            .filter(|(_, t, _)| t == rel_type)
            .map(|(from, _, to)| (from.clone(), to.clone()))
            .collect()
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
// CONTAINS_PACKAGE Relationship Tests
// ============================================================================

#[test]
fn test_contains_package_from_project() {
    let temp_dir = TempDir::new().unwrap();
    let repo_path = temp_dir.path().to_path_buf();

    // Create a Python package at root level
    let pkg_path = repo_path.join("my_package");
    fs::create_dir(&pkg_path).unwrap();
    fs::write(pkg_path.join("__init__.py"), "").unwrap();

    let ingestor = Arc::new(MockIngestor::new());
    let processor = IngestingStructureProcessor::new(
        repo_path.clone(),
        "test_project".to_string(),
        ingestor.clone(),
    );

    processor.process_structure(&repo_path).unwrap();

    // Verify CONTAINS_PACKAGE relationship
    let rels = ingestor.get_relationships_by_type("CONTAINS_PACKAGE");

    assert_eq!(rels.len(), 1, "Should have 1 CONTAINS_PACKAGE relationship");

    let (from, to) = &rels[0];
    assert_eq!(from, "test_project", "From should be project name");
    assert_eq!(to, "test_project.my_package", "To should be package QN");
}

#[test]
fn test_nested_contains_package() {
    let temp_dir = TempDir::new().unwrap();
    let repo_path = temp_dir.path().to_path_buf();

    // Create nested packages: pkg1/pkg2/pkg3
    let pkg1 = repo_path.join("pkg1");
    let pkg2 = pkg1.join("pkg2");
    let pkg3 = pkg2.join("pkg3");
    fs::create_dir_all(&pkg3).unwrap();
    fs::write(pkg1.join("__init__.py"), "").unwrap();
    fs::write(pkg2.join("__init__.py"), "").unwrap();
    fs::write(pkg3.join("__init__.py"), "").unwrap();

    let ingestor = Arc::new(MockIngestor::new());
    let processor = IngestingStructureProcessor::new(
        repo_path.clone(),
        "test_project".to_string(),
        ingestor.clone(),
    );

    processor.process_structure(&repo_path).unwrap();

    let rels = ingestor.get_relationships_by_type("CONTAINS_PACKAGE");

    // Should have 3 relationships:
    // project -> pkg1
    // pkg1 -> pkg2
    // pkg2 -> pkg3
    assert_eq!(rels.len(), 3, "Should have 3 CONTAINS_PACKAGE relationships");

    // Verify hierarchy
    assert!(
        rels.iter().any(|(from, to)| from == "test_project" && to == "test_project.pkg1"),
        "Project should contain pkg1"
    );
    assert!(
        rels.iter().any(|(from, to)| from == "test_project.pkg1" && to == "test_project.pkg1.pkg2"),
        "pkg1 should contain pkg2"
    );
    assert!(
        rels.iter().any(|(from, to)| from == "test_project.pkg1.pkg2" && to == "test_project.pkg1.pkg2.pkg3"),
        "pkg2 should contain pkg3"
    );
}

// ============================================================================
// CONTAINS_FOLDER Relationship Tests
// ============================================================================

#[test]
fn test_contains_folder_from_project() {
    let temp_dir = TempDir::new().unwrap();
    let repo_path = temp_dir.path().to_path_buf();

    // Create a regular folder (no package indicator)
    let folder_path = repo_path.join("src");
    fs::create_dir(&folder_path).unwrap();

    let ingestor = Arc::new(MockIngestor::new());
    let processor = IngestingStructureProcessor::new(
        repo_path.clone(),
        "test_project".to_string(),
        ingestor.clone(),
    );

    processor.process_structure(&repo_path).unwrap();

    let rels = ingestor.get_relationships_by_type("CONTAINS_FOLDER");

    assert_eq!(rels.len(), 1, "Should have 1 CONTAINS_FOLDER relationship");

    let (from, to) = &rels[0];
    assert_eq!(from, "test_project", "From should be project name");
    assert!(to.ends_with(".src"), "To should end with folder name");
}

#[test]
fn test_nested_contains_folder() {
    let temp_dir = TempDir::new().unwrap();
    let repo_path = temp_dir.path().to_path_buf();

    // Create nested folders: src/main/java
    let src = repo_path.join("src");
    let main = src.join("main");
    let java = main.join("java");
    fs::create_dir_all(&java).unwrap();

    let ingestor = Arc::new(MockIngestor::new());
    let processor = IngestingStructureProcessor::new(
        repo_path.clone(),
        "test_project".to_string(),
        ingestor.clone(),
    );

    processor.process_structure(&repo_path).unwrap();

    let rels = ingestor.get_relationships_by_type("CONTAINS_FOLDER");

    // Should have 3 relationships
    assert_eq!(rels.len(), 3, "Should have 3 CONTAINS_FOLDER relationships");
}

// ============================================================================
// CONTAINS_FILE Relationship Tests
// ============================================================================

#[test]
fn test_contains_file_in_package() {
    let temp_dir = TempDir::new().unwrap();
    let repo_path = temp_dir.path().to_path_buf();

    // Create a package with files
    let pkg_path = repo_path.join("my_package");
    fs::create_dir(&pkg_path).unwrap();
    fs::write(pkg_path.join("__init__.py"), "").unwrap();
    fs::write(pkg_path.join("module.py"), "# code").unwrap();

    let mock_ingestor = Arc::new(MockIngestor::new());
    let ingestor: SharedIngestor = mock_ingestor.clone();

    // First process structure
    let mut struct_processor = StructureProcessor::new(
        repo_path.clone(),
        "test_project".to_string(),
    );
    struct_processor.identify_structure();

    // Then process files
    let files = vec![pkg_path.join("module.py")];
    let (files_count, rels_count) = process_and_ingest_files(
        &ingestor,
        &mut struct_processor,
        &files,
        "test_project",
    );

    assert_eq!(files_count, 1, "Should process 1 file");
    assert_eq!(rels_count, 1, "Should create 1 CONTAINS_FILE relationship");

    // Verify relationship
    let rels = mock_ingestor.get_relationships_by_type("CONTAINS_FILE");
    assert_eq!(rels.len(), 1);

    let (from, to) = &rels[0];
    assert!(
        from.contains("my_package"),
        "From should be the package. Got: {}",
        from
    );
    assert!(
        to.contains("module.py"),
        "To should be the file. Got: {}",
        to
    );
}

#[test]
fn test_contains_file_in_folder() {
    let temp_dir = TempDir::new().unwrap();
    let repo_path = temp_dir.path().to_path_buf();

    // Create a folder with files
    let folder_path = repo_path.join("src");
    fs::create_dir(&folder_path).unwrap();
    fs::write(folder_path.join("main.rs"), "fn main() {}").unwrap();

    let mock_ingestor = Arc::new(MockIngestor::new());
    let ingestor: SharedIngestor = mock_ingestor.clone();

    let mut struct_processor = StructureProcessor::new(
        repo_path.clone(),
        "test_project".to_string(),
    );
    struct_processor.identify_structure();

    let files = vec![folder_path.join("main.rs")];
    let (files_count, _) = process_and_ingest_files(
        &ingestor,
        &mut struct_processor,
        &files,
        "test_project",
    );

    assert_eq!(files_count, 1);

    let rels = mock_ingestor.get_relationships_by_type("CONTAINS_FILE");
    assert_eq!(rels.len(), 1);

    let (from, _) = &rels[0];
    assert!(
        from.contains("src"),
        "From should be the folder. Got: {}",
        from
    );
}

// ============================================================================
// Node Creation Tests
// ============================================================================

#[test]
fn test_package_node_creation() {
    let temp_dir = TempDir::new().unwrap();
    let repo_path = temp_dir.path().to_path_buf();

    let pkg_path = repo_path.join("utils");
    fs::create_dir(&pkg_path).unwrap();
    fs::write(pkg_path.join("__init__.py"), "").unwrap();

    let ingestor = Arc::new(MockIngestor::new());
    let processor = IngestingStructureProcessor::new(
        repo_path.clone(),
        "test_project".to_string(),
        ingestor.clone(),
    );

    processor.process_structure(&repo_path).unwrap();

    let packages = ingestor.get_nodes_by_type("Package");
    assert_eq!(packages.len(), 1, "Should create 1 Package node");

    let pkg = &packages[0];
    assert_eq!(pkg.get("name").unwrap(), "utils");
    assert_eq!(pkg.get("qualified_name").unwrap(), "test_project.utils");
    assert!(pkg.contains_key("path"));
    assert!(pkg.contains_key("indexed_at"));
}

#[test]
fn test_folder_node_creation() {
    let temp_dir = TempDir::new().unwrap();
    let repo_path = temp_dir.path().to_path_buf();

    let folder_path = repo_path.join("docs");
    fs::create_dir(&folder_path).unwrap();

    let ingestor = Arc::new(MockIngestor::new());
    let processor = IngestingStructureProcessor::new(
        repo_path.clone(),
        "test_project".to_string(),
        ingestor.clone(),
    );

    processor.process_structure(&repo_path).unwrap();

    let folders = ingestor.get_nodes_by_type("Folder");
    assert_eq!(folders.len(), 1, "Should create 1 Folder node");

    let folder = &folders[0];
    assert_eq!(folder.get("name").unwrap(), "docs");
    assert!(folder.get("qualified_name").unwrap().ends_with(".docs"));
}

#[test]
fn test_file_node_creation() {
    let temp_dir = TempDir::new().unwrap();
    let repo_path = temp_dir.path().to_path_buf();

    let file_path = repo_path.join("main.py");
    fs::write(&file_path, "# Python").unwrap();

    let mock_ingestor = Arc::new(MockIngestor::new());
    let ingestor: SharedIngestor = mock_ingestor.clone();

    let mut struct_processor = StructureProcessor::new(
        repo_path.clone(),
        "test_project".to_string(),
    );
    struct_processor.identify_structure();

    let files = vec![file_path];
    process_and_ingest_files(
        &ingestor,
        &mut struct_processor,
        &files,
        "test_project",
    );

    let file_nodes = mock_ingestor.get_nodes_by_type("File");
    assert_eq!(file_nodes.len(), 1, "Should create 1 File node");

    let file_node = &file_nodes[0];
    assert_eq!(file_node.get("name").unwrap(), "main.py");
    assert_eq!(file_node.get("extension").unwrap(), "py");
    assert!(file_node.contains_key("qualified_name"));
}

// ============================================================================
// Relationship Format Tests (Qualified Names)
// ============================================================================

#[test]
fn test_relationship_uses_qualified_names() {
    // This test verifies that relationships use plain qualified names,
    // NOT formatted strings like "Package:qualified_name:value"

    let temp_dir = TempDir::new().unwrap();
    let repo_path = temp_dir.path().to_path_buf();

    let pkg_path = repo_path.join("services");
    fs::create_dir(&pkg_path).unwrap();
    fs::write(pkg_path.join("__init__.py"), "").unwrap();

    let ingestor = Arc::new(MockIngestor::new());
    let processor = IngestingStructureProcessor::new(
        repo_path.clone(),
        "test_project".to_string(),
        ingestor.clone(),
    );

    processor.process_structure(&repo_path).unwrap();

    let rels = ingestor.get_relationships();

    for (from, rel_type, to) in &rels {
        // Should NOT contain formatting prefixes
        assert!(
            !from.contains("Package:"),
            "From should not contain 'Package:' prefix. Got: {}",
            from
        );
        assert!(
            !from.contains("Folder:"),
            "From should not contain 'Folder:' prefix. Got: {}",
            from
        );
        assert!(
            !to.contains("qualified_name:"),
            "To should not contain 'qualified_name:' prefix. Got: {}",
            to
        );

        // Should be valid qualified names (dot-separated)
        if !from.is_empty() {
            assert!(
                from.chars().all(|c| c.is_alphanumeric() || c == '.' || c == '_'),
                "From QN has invalid characters: {}",
                from
            );
        }
    }
}

#[test]
fn test_relationship_qualified_name_format() {
    let temp_dir = TempDir::new().unwrap();
    let repo_path = temp_dir.path().to_path_buf();

    // Create: pkg1/pkg2/__init__.py
    let pkg1 = repo_path.join("pkg1");
    let pkg2 = pkg1.join("pkg2");
    fs::create_dir_all(&pkg2).unwrap();
    fs::write(pkg1.join("__init__.py"), "").unwrap();
    fs::write(pkg2.join("__init__.py"), "").unwrap();

    let ingestor = Arc::new(MockIngestor::new());
    let processor = IngestingStructureProcessor::new(
        repo_path.clone(),
        "my_app".to_string(),
        ingestor.clone(),
    );

    processor.process_structure(&repo_path).unwrap();

    let rels = ingestor.get_relationships_by_type("CONTAINS_PACKAGE");

    // Verify exact format of qualified names
    assert!(
        rels.iter().any(|(from, to)| from == "my_app" && to == "my_app.pkg1"),
        "Should have relationship: my_app -> my_app.pkg1"
    );
    assert!(
        rels.iter().any(|(from, to)| from == "my_app.pkg1" && to == "my_app.pkg1.pkg2"),
        "Should have relationship: my_app.pkg1 -> my_app.pkg1.pkg2"
    );
}

// ============================================================================
// Mixed Structure Tests
// ============================================================================

#[test]
fn test_mixed_packages_and_folders() {
    let temp_dir = TempDir::new().unwrap();
    let repo_path = temp_dir.path().to_path_buf();

    // Create a mix of packages and folders
    // src/
    //   services/  (package)
    //     __init__.py
    //   docs/      (folder)
    //   tests/     (package)
    //     __init__.py

    let src = repo_path.join("src");
    let services = src.join("services");
    let docs = src.join("docs");
    let tests = src.join("tests");

    fs::create_dir_all(&services).unwrap();
    fs::create_dir_all(&docs).unwrap();
    fs::create_dir_all(&tests).unwrap();

    fs::write(services.join("__init__.py"), "").unwrap();
    fs::write(tests.join("__init__.py"), "").unwrap();

    let ingestor = Arc::new(MockIngestor::new());
    let processor = IngestingStructureProcessor::new(
        repo_path.clone(),
        "test_project".to_string(),
        ingestor.clone(),
    );

    processor.process_structure(&repo_path).unwrap();

    // Should have 2 packages (services, tests) and 2 folders (src, docs)
    let packages = ingestor.get_nodes_by_type("Package");
    let folders = ingestor.get_nodes_by_type("Folder");

    assert_eq!(packages.len(), 2, "Should have 2 packages");
    assert_eq!(folders.len(), 2, "Should have 2 folders (src, docs)");

    // Verify CONTAINS_PACKAGE and CONTAINS_FOLDER
    let pkg_rels = ingestor.get_relationships_by_type("CONTAINS_PACKAGE");
    let folder_rels = ingestor.get_relationships_by_type("CONTAINS_FOLDER");

    assert!(!pkg_rels.is_empty(), "Should have CONTAINS_PACKAGE relationships");
    assert!(!folder_rels.is_empty(), "Should have CONTAINS_FOLDER relationships");
}

// ============================================================================
// Edge Cases
// ============================================================================

#[test]
fn test_empty_directory() {
    let temp_dir = TempDir::new().unwrap();
    let repo_path = temp_dir.path().to_path_buf();

    // Empty repo
    let ingestor = Arc::new(MockIngestor::new());
    let processor = IngestingStructureProcessor::new(
        repo_path.clone(),
        "test_project".to_string(),
        ingestor.clone(),
    );

    let result = processor.process_structure(&repo_path);
    assert!(result.is_ok());

    // Should have no nodes or relationships
    let nodes = ingestor.get_nodes();
    let rels = ingestor.get_relationships();

    assert!(nodes.is_empty());
    assert!(rels.is_empty());
}

#[test]
fn test_ignored_directories_not_processed() {
    let temp_dir = TempDir::new().unwrap();
    let repo_path = temp_dir.path().to_path_buf();

    // Create directories that should be ignored
    fs::create_dir(repo_path.join("node_modules")).unwrap();
    fs::create_dir(repo_path.join(".git")).unwrap();
    fs::create_dir(repo_path.join("__pycache__")).unwrap();
    fs::create_dir(repo_path.join(".venv")).unwrap();

    // Create a valid package
    let pkg = repo_path.join("valid_package");
    fs::create_dir(&pkg).unwrap();
    fs::write(pkg.join("__init__.py"), "").unwrap();

    let ingestor = Arc::new(MockIngestor::new());
    let processor = IngestingStructureProcessor::new(
        repo_path.clone(),
        "test_project".to_string(),
        ingestor.clone(),
    );

    processor.process_structure(&repo_path).unwrap();

    // Should only have the valid_package
    let packages = ingestor.get_nodes_by_type("Package");
    assert_eq!(packages.len(), 1);
    assert_eq!(packages[0].get("name").unwrap(), "valid_package");

    // Ignored folders should not appear
    let folders = ingestor.get_nodes_by_type("Folder");
    for folder in &folders {
        let name = folder.get("name").unwrap();
        assert!(
            !["node_modules", ".git", "__pycache__", ".venv"].contains(&name.as_str()),
            "Ignored folder should not be processed: {}",
            name
        );
    }
}

#[test]
fn test_deeply_nested_structure() {
    let temp_dir = TempDir::new().unwrap();
    let repo_path = temp_dir.path().to_path_buf();

    // Create a deep structure: a/b/c/d/e
    let deep_path = repo_path.join("a/b/c/d/e");
    fs::create_dir_all(&deep_path).unwrap();

    // Make some of them packages
    fs::write(repo_path.join("a/__init__.py"), "").unwrap();
    fs::write(repo_path.join("a/b/__init__.py"), "").unwrap();
    fs::write(repo_path.join("a/b/c/__init__.py"), "").unwrap();

    let ingestor = Arc::new(MockIngestor::new());
    let processor = IngestingStructureProcessor::new(
        repo_path.clone(),
        "test_project".to_string(),
        ingestor.clone(),
    );

    processor.process_structure(&repo_path).unwrap();

    // Should have 3 packages and 2 folders (d, e are not packages)
    let packages = ingestor.get_nodes_by_type("Package");
    let folders = ingestor.get_nodes_by_type("Folder");

    assert_eq!(packages.len(), 3, "Should have 3 packages (a, b, c)");
    assert_eq!(folders.len(), 2, "Should have 2 folders (d, e)");

    // Verify qualified names are correct for deep nesting
    let pkg_c = packages.iter().find(|p| p.get("name").unwrap() == "c").unwrap();
    assert_eq!(
        pkg_c.get("qualified_name").unwrap(),
        "test_project.a.b.c",
        "Deeply nested package should have correct QN"
    );
}
