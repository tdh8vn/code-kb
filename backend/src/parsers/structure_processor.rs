//! Structure processor for identifying packages, folders, and files.
//!
//! This processor walks the directory tree to identify:
//! - **Packages**: Directories with package indicators (__init__.py, package.json, etc.)
//! - **Folders**: Regular directories without package indicators
//! - **Files**: Individual files
//!
//! Reference: `refer_python_source/codebase_rag/parsers/structure_processor.py`

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use crate::parsers::error::ParserResult;
use crate::parsers::language_config::{LanguageConfig, Language};
use crate::parsers::processor_traits::{ProcessingResult, StructureProcessor as StructureProcessorTrait};

/// Default ignore patterns for directories
const DEFAULT_IGNORE_PATTERNS: &[&str] = &[
    ".git",
    ".svn",
    ".hg",
    "node_modules",
    "__pycache__",
    ".pytest_cache",
    ".mypy_cache",
    ".tox",
    ".venv",
    "venv",
    "env",
    "target",
    "build",
    "dist",
    ".idea",
    ".vscode",
    ".eggs",
    "*.egg-info",
];

/// Represents a package in the project structure
#[derive(Debug, Clone, PartialEq)]
pub struct PackageNode {
    pub qualified_name: String,
    pub name: String,
    pub path: PathBuf,
}

/// Represents a folder in the project structure
#[derive(Debug, Clone, PartialEq)]
pub struct FolderNode {
    pub path: PathBuf,
    pub name: String,
}

/// Represents a file in the project structure
#[derive(Debug, Clone, PartialEq)]
pub struct FileNode {
    pub path: PathBuf,
    pub name: String,
    pub extension: String,
}

/// Represents a containment relationship between containers
#[derive(Debug, Clone, PartialEq)]
pub struct ContainsRelationship {
    pub parent: ContainerType,
    pub child: ContainerType,
    pub relationship_type: RelationshipType,
}

/// Types of containers in the structure
#[derive(Debug, Clone, PartialEq)]
pub enum ContainerType {
    Project(String),       // project_name
    Package(String),       // qualified_name
    Folder(PathBuf),       // path
}

/// Types of containment relationships
#[derive(Debug, Clone, PartialEq)]
pub enum RelationshipType {
    ContainsPackage,
    ContainsFolder,
    ContainsFile,
}

/// Result of structure identification
#[derive(Debug, Clone)]
pub struct StructureResult {
    pub packages: Vec<PackageNode>,
    pub folders: Vec<FolderNode>,
    pub package_relationships: Vec<ContainsRelationship>,
    pub folder_relationships: Vec<ContainsRelationship>,
}

/// Processor for identifying and processing project structure
pub struct StructureProcessor {
    repo_path: PathBuf,
    project_name: String,
    ignore_patterns: HashSet<String>,
    /// Maps relative path to qualified name (for packages) or None (for folders)
    structural_elements: HashMap<PathBuf, Option<String>>,
}

impl StructureProcessor {
    /// Create a new StructureProcessor
    pub fn new(repo_path: PathBuf, project_name: String) -> Self {
        let ignore_patterns = DEFAULT_IGNORE_PATTERNS
            .iter()
            .map(|s| s.to_string())
            .collect();

        Self {
            repo_path,
            project_name,
            ignore_patterns,
            structural_elements: HashMap::new(),
        }
    }

    /// Add custom ignore patterns
    pub fn add_ignore_patterns(&mut self, patterns: Vec<String>) {
        self.ignore_patterns.extend(patterns);
    }

    /// First pass: Efficiently walk the directory to find all packages and folders
    pub fn identify_structure(&mut self) -> StructureResult {
        let mut packages = Vec::new();
        let mut folders = Vec::new();
        let mut package_relationships = Vec::new();
        let mut folder_relationships = Vec::new();

        // Collect all directories
        let mut directories = vec![self.repo_path.clone()];

        // Use walkdir for efficient traversal
        for entry in walkdir::WalkDir::new(&self.repo_path)
            .follow_links(false)
            .into_iter()
            .filter_entry(|e| !self.should_skip_entry(e))
        {
            if let Ok(entry) = entry {
                if entry.file_type().is_dir() {
                    directories.push(entry.path().to_path_buf());
                }
            }
        }

        // Sort for deterministic order
        directories.sort();

        // Process directories
        for dir in directories {
            if dir == self.repo_path {
                continue; // Skip root
            }

            let relative_path = dir.strip_prefix(&self.repo_path)
                .unwrap()
                .to_path_buf();

            let parent_relative_path = relative_path.parent()
                .unwrap_or(Path::new(""))
                .to_path_buf();

            // Clone the parent container QN to avoid borrow conflicts
            let parent_container_qn = self.structural_elements.get(&parent_relative_path).cloned();

            // Check if this directory is a package
            if self.is_package(&dir) {
                // Build qualified name: project_name.folder1.folder2
                let mut parts = vec![self.project_name.clone()];
                parts.extend(
                    relative_path
                        .components()
                        .map(|c| c.as_os_str().to_string_lossy().to_string())
                );
                let qualified_name = parts.join(".");

                // Store in structural elements
                self.structural_elements.insert(relative_path.clone(), Some(qualified_name.clone()));

                // Create package node
                packages.push(PackageNode {
                    qualified_name: qualified_name.clone(),
                    name: dir.file_name()
                        .unwrap()
                        .to_string_lossy()
                        .to_string(),
                    path: relative_path.clone(),
                });

                // Create relationship
                let parent = if parent_relative_path == Path::new("") {
                    ContainerType::Project(self.project_name.clone())
                } else if let Some(Some(parent_qn)) = &parent_container_qn {
                    ContainerType::Package(parent_qn.clone())
                } else {
                    ContainerType::Folder(parent_relative_path.clone())
                };

                package_relationships.push(ContainsRelationship {
                    parent,
                    child: ContainerType::Package(qualified_name),
                    relationship_type: RelationshipType::ContainsPackage,
                });
            } else {
                // Regular folder
                self.structural_elements.insert(relative_path.clone(), None);

                folders.push(FolderNode {
                    path: relative_path.clone(),
                    name: dir.file_name()
                        .unwrap()
                        .to_string_lossy()
                        .to_string(),
                });

                // Create relationship
                let parent = if parent_relative_path == Path::new("") {
                    ContainerType::Project(self.project_name.clone())
                } else if let Some(Some(parent_qn)) = &parent_container_qn {
                    ContainerType::Package(parent_qn.clone())
                } else {
                    ContainerType::Folder(parent_relative_path.clone())
                };

                folder_relationships.push(ContainsRelationship {
                    parent,
                    child: ContainerType::Folder(relative_path),
                    relationship_type: RelationshipType::ContainsFolder,
                });
            }
        }

        StructureResult {
            packages,
            folders,
            package_relationships,
            folder_relationships,
        }
    }

    /// Process a generic file and create file node info
    pub fn process_file(&self, file_path: &Path) -> Option<(FileNode, ContainsRelationship)> {
        if !file_path.starts_with(&self.repo_path) {
            return None;
        }

        let relative_path = file_path.strip_prefix(&self.repo_path).ok()?;
        let parent_dir = relative_path.parent().unwrap_or(Path::new(""));

        // Determine parent container
        let parent_container = if parent_dir == Path::new("") {
            ContainerType::Project(self.project_name.clone())
        } else if let Some(Some(qn)) = self.structural_elements.get(parent_dir) {
            ContainerType::Package(qn.clone())
        } else {
            ContainerType::Folder(parent_dir.to_path_buf())
        };

        let file_node = FileNode {
            path: relative_path.to_path_buf(),
            name: file_path.file_name()?.to_string_lossy().to_string(),
            extension: file_path.extension()
                .unwrap_or_default()
                .to_string_lossy()
                .to_string(),
        };

        let relationship = ContainsRelationship {
            parent: parent_container,
            child: ContainerType::Folder(relative_path.to_path_buf()), // Reusing Folder variant for file path
            relationship_type: RelationshipType::ContainsFile,
        };

        Some((file_node, relationship))
    }

    /// Check if entry should be skipped
    fn should_skip_entry(&self, entry: &walkdir::DirEntry) -> bool {
        if let Some(file_name) = entry.file_name().to_str() {
            // Check if any part of the path matches ignore patterns
            for pattern in &self.ignore_patterns {
                if file_name.contains(pattern.as_str()) {
                    return true;
                }
            }
        }
        false
    }

    /// Check if a directory is a package
    fn is_package(&self, dir: &Path) -> bool {
        // Collect all package indicators from language configs
        let package_indicators = self.get_package_indicators();

        for indicator in package_indicators {
            if dir.join(indicator).exists() {
                return true;
            }
        }

        false
    }

    /// Get all package indicators from language configurations
    fn get_package_indicators(&self) -> HashSet<&str> {
        let mut indicators = HashSet::new();

        // Python
        indicators.insert("__init__.py");

        // JavaScript/TypeScript
        indicators.insert("package.json");

        // Java
        indicators.insert("pom.xml");
        indicators.insert("build.gradle");
        indicators.insert("build.gradle.kts");

        // Rust
        indicators.insert("Cargo.toml");

        // Go
        indicators.insert("go.mod");

        // C/C++
        indicators.insert("CMakeLists.txt");
        indicators.insert("Makefile");

        indicators
    }
}

// Implement the StructureProcessor trait
impl StructureProcessorTrait for StructureProcessor {
    /// Process project structure and create hierarchy nodes.
    fn process_structure(&self, repo_path: &Path) -> ParserResult<ProcessingResult> {
        // Create a mutable clone to call identify_structure
        let mut processor = StructureProcessor::new(
            repo_path.to_path_buf(),
            self.project_name.clone(),
        );

        let result = processor.identify_structure();

        // Convert StructureResult to ProcessingResult
        let entities_count = result.packages.len() + result.folders.len();
        let relationships_count = result.package_relationships.len() + result.folder_relationships.len();

        Ok(ProcessingResult {
            entities_count,
            relationships_count,
            warnings: Vec::new(),
        })
    }

    /// Process a single folder.
    fn process_folder(&self, folder_path: &Path) -> ParserResult<ProcessingResult> {
        // For a single folder, check if it's a package or regular folder
        let is_pkg = self.is_package(folder_path);

        Ok(ProcessingResult {
            entities_count: 1,
            relationships_count: 0, // Would need parent info to create relationship
            warnings: Vec::new(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn test_identify_python_package() {
        let temp_dir = TempDir::new().unwrap();
        let repo_path = temp_dir.path();

        // Create a Python package structure
        let pkg_path = repo_path.join("my_package");
        fs::create_dir(&pkg_path).unwrap();
        fs::write(pkg_path.join("__init__.py"), "").unwrap();

        let mut processor = StructureProcessor::new(
            repo_path.to_path_buf(),
            "test_project".to_string(),
        );

        let result = processor.identify_structure();

        assert_eq!(result.packages.len(), 1);
        assert_eq!(result.packages[0].name, "my_package");
        assert_eq!(result.packages[0].qualified_name, "test_project.my_package");
        assert_eq!(result.package_relationships.len(), 1);
    }

    #[test]
    fn test_identify_nested_packages() {
        let temp_dir = TempDir::new().unwrap();
        let repo_path = temp_dir.path();

        // Create nested Python packages
        let pkg1 = repo_path.join("pkg1");
        let pkg2 = pkg1.join("pkg2");
        fs::create_dir_all(&pkg2).unwrap();
        fs::write(pkg1.join("__init__.py"), "").unwrap();
        fs::write(pkg2.join("__init__.py"), "").unwrap();

        let mut processor = StructureProcessor::new(
            repo_path.to_path_buf(),
            "test_project".to_string(),
        );

        let result = processor.identify_structure();

        assert_eq!(result.packages.len(), 2);

        let pkg1_node = result.packages.iter()
            .find(|p| p.name == "pkg1")
            .unwrap();
        assert_eq!(pkg1_node.qualified_name, "test_project.pkg1");

        let pkg2_node = result.packages.iter()
            .find(|p| p.name == "pkg2")
            .unwrap();
        assert_eq!(pkg2_node.qualified_name, "test_project.pkg1.pkg2");
    }

    #[test]
    fn test_identify_folder() {
        let temp_dir = TempDir::new().unwrap();
        let repo_path = temp_dir.path();

        // Create a regular folder (no package indicator)
        let folder_path = repo_path.join("some_folder");
        fs::create_dir(&folder_path).unwrap();

        let mut processor = StructureProcessor::new(
            repo_path.to_path_buf(),
            "test_project".to_string(),
        );

        let result = processor.identify_structure();

        assert_eq!(result.folders.len(), 1);
        assert_eq!(result.folders[0].name, "some_folder");
        assert_eq!(result.folder_relationships.len(), 1);
    }

    #[test]
    fn test_skip_ignored_directories() {
        let temp_dir = TempDir::new().unwrap();
        let repo_path = temp_dir.path();

        // Create directories that should be ignored
        let node_modules = repo_path.join("node_modules");
        let pycache = repo_path.join("__pycache__");
        fs::create_dir_all(&node_modules).unwrap();
        fs::create_dir_all(&pycache).unwrap();

        let mut processor = StructureProcessor::new(
            repo_path.to_path_buf(),
            "test_project".to_string(),
        );

        let result = processor.identify_structure();

        // Should not find any packages or folders in ignored directories
        assert_eq!(result.packages.len(), 0);
        assert_eq!(result.folders.len(), 0);
    }

    #[test]
    fn test_process_file() {
        let temp_dir = TempDir::new().unwrap();
        let repo_path = temp_dir.path();

        // Create a package and a file
        let pkg_path = repo_path.join("my_package");
        fs::create_dir(&pkg_path).unwrap();
        fs::write(pkg_path.join("__init__.py"), "").unwrap();

        let file_path = pkg_path.join("module.py");
        fs::write(&file_path, "# Python code").unwrap();

        let mut processor = StructureProcessor::new(
            repo_path.to_path_buf(),
            "test_project".to_string(),
        );

        // First identify structure to populate structural_elements
        processor.identify_structure();

        // Now process the file
        let result = processor.process_file(&file_path);
        assert!(result.is_some());

        let (file_node, relationship) = result.unwrap();
        assert_eq!(file_node.name, "module.py");
        assert_eq!(file_node.extension, "py");

        // Parent should be the package
        match relationship.parent {
            ContainerType::Package(qn) => {
                assert_eq!(qn, "test_project.my_package");
            }
            _ => panic!("Expected Package parent"),
        }
    }
}
