//! Index Plan Service (P9-001)
//!
//! This module generates an index plan for a project, showing:
//! - File tree structure
//! - Language/processor assignment for each file
//! - Which files are indexable vs non-indexable
//! - Statistics summary

use std::collections::HashMap;
use std::path::Path;
use serde::{Deserialize, Serialize};
use walkdir::WalkDir;

use crate::error::AppError;
use crate::parsers::language_config::Language;
use crate::services::StorageService;

/// Index plan service for generating file analysis plans.
#[derive(Clone)]
pub struct IndexPlanService {
    storage_service: StorageService,
}

/// A node in the file tree (file or folder).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileTreeNode {
    /// Name of the file or folder
    pub name: String,
    /// Relative path from project source root
    pub path: String,
    /// Type: "file" or "folder"
    #[serde(rename = "type")]
    pub node_type: String,
    /// For files: detected language (if any)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    /// For files: processor that will handle this file
    #[serde(skip_serializing_if = "Option::is_none")]
    pub processor: Option<String>,
    /// Whether this file is indexable (has a supported language)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub indexable: Option<bool>,
    /// File size in bytes (for files only)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size_bytes: Option<u64>,
    /// Children (for folders)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub children: Option<Vec<FileTreeNode>>,
}

/// Statistics for a specific language.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LanguageStats {
    /// Number of files
    pub files: usize,
    /// Total bytes
    pub bytes: u64,
    /// Processor name (Tree-sitter grammar)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub processor: Option<String>,
}

/// Statistics about the index plan.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IndexPlanStats {
    /// Total number of files
    pub total_files: usize,
    /// Number of indexable files
    pub indexable_files: usize,
    /// Number of non-indexable files
    pub non_indexable_files: usize,
    /// Total size in bytes
    pub total_bytes: u64,
    /// Files by language with processor info
    pub by_language: HashMap<String, LanguageStats>,
    /// Files by extension (for non-indexable)
    pub by_extension: HashMap<String, usize>,
}

/// Complete index plan for a project.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IndexPlan {
    /// Project ID
    pub project_id: String,
    /// Root of file tree
    pub root: FileTreeNode,
    /// Statistics
    pub stats: IndexPlanStats,
}

impl IndexPlanService {
    /// Create a new IndexPlanService.
    pub fn new(storage_service: StorageService) -> Self {
        Self { storage_service }
    }

    /// Generate an index plan for a project.
    ///
    /// # Arguments
    ///
    /// * `project_id` - Project ID
    ///
    /// # Returns
    ///
    /// IndexPlan with file tree and statistics.
    pub fn generate_plan(&self, project_id: &str) -> Result<IndexPlan, AppError> {
        let source_path = self.storage_service.source_path(project_id);

        if !source_path.exists() {
            return Err(AppError::NotFound(format!(
                "Source directory not found for project {}",
                project_id
            )));
        }

        // Build file tree and collect stats
        let (root, stats) = self.build_file_tree(&source_path, project_id)?;

        Ok(IndexPlan {
            project_id: project_id.to_string(),
            root,
            stats,
        })
    }

    /// Build the file tree from the source directory.
    fn build_file_tree(
        &self,
        source_path: &Path,
        _project_id: &str,
    ) -> Result<(FileTreeNode, IndexPlanStats), AppError> {
        let mut stats = IndexPlanStats {
            total_files: 0,
            indexable_files: 0,
            non_indexable_files: 0,
            total_bytes: 0,
            by_language: HashMap::new(),
            by_extension: HashMap::new(),
        };

        // Build tree recursively
        let root = self.build_tree_node(source_path, source_path, &mut stats)?;

        Ok((root, stats))
    }

    /// Recursively build a tree node.
    fn build_tree_node(
        &self,
        path: &Path,
        base_path: &Path,
        stats: &mut IndexPlanStats,
    ) -> Result<FileTreeNode, AppError> {
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| "/".to_string());

        let relative_path = path
            .strip_prefix(base_path)
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_default();

        if path.is_file() {
            // Get file size
            let size_bytes = path.metadata().map(|m| m.len()).unwrap_or(0);
            stats.total_files += 1;
            stats.total_bytes += size_bytes;

            // Detect language
            let language = Language::from_path(path);
            let (lang_str, processor, indexable) = if let Some(lang) = language {
                let lang_name = lang.name().to_string();
                let processor_name = Self::get_processor_name(&lang_name);

                // Update language stats
                let lang_stats = stats.by_language.entry(lang_name.clone()).or_insert(LanguageStats {
                    files: 0,
                    bytes: 0,
                    processor: Some(processor_name.clone()),
                });
                lang_stats.files += 1;
                lang_stats.bytes += size_bytes;

                stats.indexable_files += 1;
                (
                    Some(lang_name),
                    Some(processor_name),
                    Some(true),
                )
            } else {
                // Track by extension for non-indexable
                if let Some(ext) = path.extension() {
                    let ext_str = ext.to_string_lossy().to_lowercase();
                    *stats.by_extension.entry(ext_str).or_insert(0) += 1;
                }
                stats.non_indexable_files += 1;
                (None, None, Some(false))
            };

            Ok(FileTreeNode {
                name,
                path: relative_path,
                node_type: "file".to_string(),
                language: lang_str,
                processor,
                indexable,
                size_bytes: Some(size_bytes),
                children: None,
            })
        } else if path.is_dir() {
            // Skip hidden directories (like .git)
            if name.starts_with('.') && path != base_path {
                return Ok(FileTreeNode {
                    name,
                    path: relative_path,
                    node_type: "folder".to_string(),
                    language: None,
                    processor: None,
                    indexable: None,
                    size_bytes: None,
                    children: Some(vec![]),
                });
            }

            // Read directory entries
            let mut children: Vec<FileTreeNode> = Vec::new();

            let entries: Vec<_> = std::fs::read_dir(path)
                .map_err(|e| AppError::FileError(format!("Failed to read directory: {}", e)))?
                .filter_map(|e| e.ok())
                .collect();

            // Sort entries: folders first, then files, both alphabetically
            let mut sorted_entries = entries;
            sorted_entries.sort_by(|a, b| {
                let a_is_dir = a.path().is_dir();
                let b_is_dir = b.path().is_dir();
                match (a_is_dir, b_is_dir) {
                    (true, false) => std::cmp::Ordering::Less,
                    (false, true) => std::cmp::Ordering::Greater,
                    _ => a.file_name().cmp(&b.file_name()),
                }
            });

            for entry in sorted_entries {
                let entry_path = entry.path();
                // Skip hidden files/folders
                let entry_name = entry.file_name();
                if entry_name.to_string_lossy().starts_with('.') {
                    continue;
                }
                let child = self.build_tree_node(&entry_path, base_path, stats)?;
                children.push(child);
            }

            Ok(FileTreeNode {
                name,
                path: relative_path,
                node_type: "folder".to_string(),
                language: None,
                processor: None,
                indexable: None,
                size_bytes: None,
                children: Some(children),
            })
        } else {
            // Symlink or other - treat as non-indexable file
            Ok(FileTreeNode {
                name,
                path: relative_path,
                node_type: "file".to_string(),
                language: None,
                processor: None,
                indexable: Some(false),
                size_bytes: None,
                children: None,
            })
        }
    }

    /// Get the processor name for a language.
    fn get_processor_name(language: &str) -> String {
        // All supported languages use the same processing pipeline
        // The processor name indicates which Tree-sitter grammar will be used
        match language {
            "python" => "TreeSitterPython",
            "javascript" => "TreeSitterJavaScript",
            "typescript" => "TreeSitterTypeScript",
            "java" => "TreeSitterJava",
            "cpp" => "TreeSitterCpp",
            "c" => "TreeSitterC",
            "go" => "TreeSitterGo",
            "rust" => "TreeSitterRust",
            _ => "Unknown",
        }
        .to_string()
    }

    /// Get a flat list of all indexable files.
    pub fn get_indexable_files(&self, project_id: &str) -> Result<Vec<String>, AppError> {
        let source_path = self.storage_service.source_path(project_id);

        if !source_path.exists() {
            return Ok(Vec::new());
        }

        let files: Vec<String> = WalkDir::new(&source_path)
            .into_iter()
            .filter_entry(|e| {
                // Skip hidden directories
                !e.file_name()
                    .to_str()
                    .map(|s| s.starts_with('.'))
                    .unwrap_or(false)
            })
            .filter_map(|e| e.ok())
            .filter(|e| e.file_type().is_file())
            .filter(|e| Language::from_path(e.path()).is_some())
            .filter_map(|e| {
                e.path()
                    .strip_prefix(&source_path)
                    .ok()
                    .map(|p| p.to_string_lossy().to_string())
            })
            .collect();

        Ok(files)
    }

    /// Get a flat list of all non-indexable files.
    pub fn get_non_indexable_files(&self, project_id: &str) -> Result<Vec<String>, AppError> {
        let source_path = self.storage_service.source_path(project_id);

        if !source_path.exists() {
            return Ok(Vec::new());
        }

        let files: Vec<String> = WalkDir::new(&source_path)
            .into_iter()
            .filter_entry(|e| {
                // Skip hidden directories
                !e.file_name()
                    .to_str()
                    .map(|s| s.starts_with('.'))
                    .unwrap_or(false)
            })
            .filter_map(|e| e.ok())
            .filter(|e| e.file_type().is_file())
            .filter(|e| Language::from_path(e.path()).is_none())
            .filter_map(|e| {
                e.path()
                    .strip_prefix(&source_path)
                    .ok()
                    .map(|p| p.to_string_lossy().to_string())
            })
            .collect();

        Ok(files)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;
    use std::fs;

    fn create_test_storage() -> (tempfile::TempDir, StorageService) {
        let temp = tempdir().unwrap();
        let storage = StorageService::new(temp.path(), 1024 * 1024 * 100);
        (temp, storage)
    }

    #[test]
    fn test_generate_plan_empty_project() {
        let (temp, storage) = create_test_storage();
        let service = IndexPlanService::new(storage.clone());

        // Create empty source directory
        storage.create_project_storage("test-project").unwrap();

        let plan = service.generate_plan("test-project").unwrap();

        assert_eq!(plan.project_id, "test-project");
        assert_eq!(plan.stats.total_files, 0);
        assert_eq!(plan.stats.indexable_files, 0);
    }

    #[test]
    fn test_generate_plan_with_files() {
        let (temp, storage) = create_test_storage();
        let service = IndexPlanService::new(storage.clone());

        // Create project with files
        storage.create_project_storage("test-project").unwrap();
        let source_path = storage.source_path("test-project");

        // Create some files
        fs::write(source_path.join("main.py"), "print('hello')").unwrap();
        fs::write(source_path.join("app.js"), "console.log('hi')").unwrap();
        fs::write(source_path.join("readme.md"), "# Hello").unwrap();

        let plan = service.generate_plan("test-project").unwrap();

        assert_eq!(plan.stats.total_files, 3);
        assert_eq!(plan.stats.indexable_files, 2); // py, js
        assert_eq!(plan.stats.non_indexable_files, 1); // md
        assert_eq!(plan.stats.by_language.get("python").map(|s| s.files), Some(1));
        assert_eq!(plan.stats.by_language.get("javascript").map(|s| s.files), Some(1));
        assert_eq!(plan.stats.by_extension.get("md"), Some(&1));
        // Check processor is set
        assert!(plan.stats.by_language.get("python").unwrap().processor.is_some());
    }

    #[test]
    fn test_generate_plan_nested_structure() {
        let (temp, storage) = create_test_storage();
        let service = IndexPlanService::new(storage.clone());

        storage.create_project_storage("test-project").unwrap();
        let source_path = storage.source_path("test-project");

        // Create nested structure
        fs::create_dir_all(source_path.join("src")).unwrap();
        fs::create_dir_all(source_path.join("tests")).unwrap();
        fs::write(source_path.join("src/main.rs"), "fn main() {}").unwrap();
        fs::write(source_path.join("src/lib.rs"), "// lib").unwrap();
        fs::write(source_path.join("tests/test.rs"), "// test").unwrap();
        fs::write(source_path.join("Cargo.toml"), "[package]").unwrap();

        let plan = service.generate_plan("test-project").unwrap();

        assert_eq!(plan.stats.total_files, 4);
        assert_eq!(plan.stats.indexable_files, 3); // 3 .rs files
        assert_eq!(plan.stats.non_indexable_files, 1); // Cargo.toml
        assert_eq!(plan.stats.by_language.get("rust").map(|s| s.files), Some(3));

        // Check tree structure
        assert_eq!(plan.root.node_type, "folder");
        assert!(plan.root.children.is_some());
    }

    #[test]
    fn test_get_processor_name() {
        assert_eq!(IndexPlanService::get_processor_name("python"), "TreeSitterPython");
        assert_eq!(IndexPlanService::get_processor_name("java"), "TreeSitterJava");
        assert_eq!(IndexPlanService::get_processor_name("unknown"), "Unknown");
    }

    #[test]
    fn test_get_indexable_files() {
        let (temp, storage) = create_test_storage();
        let service = IndexPlanService::new(storage.clone());

        storage.create_project_storage("test-project").unwrap();
        let source_path = storage.source_path("test-project");

        fs::write(source_path.join("main.py"), "print('hello')").unwrap();
        fs::write(source_path.join("readme.md"), "# Hello").unwrap();

        let files = service.get_indexable_files("test-project").unwrap();
        assert_eq!(files.len(), 1);
        assert!(files[0].ends_with("main.py"));
    }

    #[test]
    fn test_get_non_indexable_files() {
        let (temp, storage) = create_test_storage();
        let service = IndexPlanService::new(storage.clone());

        storage.create_project_storage("test-project").unwrap();
        let source_path = storage.source_path("test-project");

        fs::write(source_path.join("main.py"), "print('hello')").unwrap();
        fs::write(source_path.join("readme.md"), "# Hello").unwrap();
        fs::write(source_path.join("config.yaml"), "key: value").unwrap();

        let files = service.get_non_indexable_files("test-project").unwrap();
        assert_eq!(files.len(), 2);
    }

    #[test]
    fn test_hidden_files_excluded() {
        let (temp, storage) = create_test_storage();
        let service = IndexPlanService::new(storage.clone());

        storage.create_project_storage("test-project").unwrap();
        let source_path = storage.source_path("test-project");

        // Create hidden file and directory
        fs::write(source_path.join("main.py"), "print('hello')").unwrap();
        fs::write(source_path.join(".hidden.py"), "hidden").unwrap();
        fs::create_dir_all(source_path.join(".git")).unwrap();
        fs::write(source_path.join(".git/config"), "[core]").unwrap();

        let plan = service.generate_plan("test-project").unwrap();

        assert_eq!(plan.stats.total_files, 1); // Only main.py
        assert_eq!(plan.stats.indexable_files, 1);
    }

    #[test]
    fn test_project_not_found() {
        let (temp, storage) = create_test_storage();
        let service = IndexPlanService::new(storage);

        let result = service.generate_plan("nonexistent");
        assert!(result.is_err());
    }
}
