//! Python-specific import extraction.
//!
//! Handles extraction of:
//! - Simple imports: `import os`
//! - Nested imports: `import os.path`
//! - Aliased imports: `import numpy as np`
//! - From imports: `from os.path import join`
//! - Multiple from imports: `from collections import defaultdict, Counter`
//! - Aliased from imports: `from typing import List as L`
//! - Relative imports: `from . import module`, `from .. import parent`
//! - Wildcard imports: `from module import *`
//!
//! Special cases:
//! - Relative imports (., .., ...) need package context
//! - Wildcard imports are marked with * prefix
//! - Multiple imports from same module create separate Import entries
#![allow(deprecated)]

use std::path::PathBuf;
use tree_sitter::Node;

use crate::parsers::ast_utils;
use crate::parsers::import_processor::{Import, ImportExtractor, ImportType};
use crate::parsers::language_config::Language;

/// Python import extractor.
pub struct PythonImportExtractor;

impl PythonImportExtractor {
    /// Create a new PythonImportExtractor.
    pub fn new() -> Self {
        Self
    }

    /// Extract all import statements from the Python AST.
    fn extract_import_statements(&self, root: Node, source: &[u8]) -> Vec<Import> {
        let mut imports = Vec::new();

        // Traverse the tree to find all import statements
        self.traverse_for_imports(root, source, &mut imports);

        imports
    }

    /// Recursively traverse the AST to find import statements.
    fn traverse_for_imports(&self, node: Node, source: &[u8], imports: &mut Vec<Import>) {
        match node.kind() {
            "import_statement" => {
                // Simple import: `import os` or `import os.path as ospath`
                if let Some(import) = self.parse_import_statement(node, source) {
                    imports.extend(import);
                }
            }
            "import_from_statement" => {
                // From import: `from os.path import join` or `from . import module`
                if let Some(from_imports) = self.parse_import_from_statement(node, source) {
                    imports.extend(from_imports);
                }
            }
            _ => {
                // Recurse into children
                for child in node.named_children(&mut node.walk()) {
                    self.traverse_for_imports(child, source, imports);
                }
            }
        }
    }

    /// Parse a simple import statement.
    ///
    /// Handles:
    /// - `import os` → Import { local_name: "os", full_qualified_name: "os" }
    /// - `import os.path` → Import { local_name: "os", full_qualified_name: "os.path" }
    /// - `import numpy as np` → Import { local_name: "np", full_qualified_name: "numpy" }
    fn parse_import_statement(&self, node: Node, source: &[u8]) -> Option<Vec<Import>> {
        let line_number = node.start_position().row + 1;
        let mut imports = Vec::new();

        // Look for dotted_name or aliased_import children
        for child in node.named_children(&mut node.walk()) {
            match child.kind() {
                "dotted_name" => {
                    // Simple import: `import os` or `import os.path`
                    if let Some(module_name) = ast_utils::node_text(child, source) {
                        // For nested imports like `import os.path`, the local name is the first part
                        let local_name = module_name.split('.').next().unwrap_or(&module_name);

                        imports.push(Import {
                            local_name: local_name.to_string(),
                            full_qualified_name: module_name.to_string(),
                            import_type: ImportType::Module,
                            source_module: module_name.to_string(),
                            is_wildcard: false,
                            alias: None,
                            line_number,
                        });
                    }
                }
                "aliased_import" => {
                    // Aliased import: `import numpy as np`
                    if let Some(import) = self.parse_aliased_import(child, source, line_number) {
                        imports.push(import);
                    }
                }
                _ => continue,
            }
        }

        if imports.is_empty() {
            None
        } else {
            Some(imports)
        }
    }

    /// Parse an aliased import.
    ///
    /// Example: `numpy as np` → Import { local_name: "np", full_qualified_name: "numpy" }
    fn parse_aliased_import(&self, node: Node, source: &[u8], line_number: usize) -> Option<Import> {
        let mut module_name: Option<String> = None;
        let mut alias: Option<String> = None;

        for child in node.named_children(&mut node.walk()) {
            match child.kind() {
                "dotted_name" | "identifier" => {
                    if module_name.is_none() {
                        module_name = ast_utils::node_text(child, source).map(|s| s.to_string());
                    } else {
                        // This is the alias (after 'as')
                        alias = ast_utils::node_text(child, source).map(|s| s.to_string());
                    }
                }
                _ => continue,
            }
        }

        let module_name = module_name?;
        let local_name = alias.clone().unwrap_or_else(|| module_name.clone());

        Some(Import {
            local_name,
            full_qualified_name: module_name.clone(),
            import_type: ImportType::Module,
            source_module: module_name,
            is_wildcard: false,
            alias,
            line_number,
        })
    }

    /// Parse a from import statement.
    ///
    /// Handles:
    /// - `from os.path import join` → Import { local_name: "join", full_qualified_name: "os.path.join" }
    /// - `from collections import defaultdict, Counter` → Two Import entries
    /// - `from typing import List as L` → Import with alias
    /// - `from . import module` → Relative import (needs resolution later)
    /// - `from module import *` → Wildcard import
    fn parse_import_from_statement(&self, node: Node, source: &[u8]) -> Option<Vec<Import>> {
        let line_number = node.start_position().row + 1;
        let mut imports = Vec::new();

        // Extract the module name (source module)
        let module_name = self.extract_from_module_name(node, source)?;

        // Check if this is a wildcard import
        let is_wildcard = self.is_wildcard_import(node);
        if is_wildcard {
            imports.push(Import {
                local_name: format!("*{}", module_name),
                full_qualified_name: format!("*{}", module_name),
                import_type: ImportType::Wildcard,
                source_module: module_name,
                is_wildcard: true,
                alias: None,
                line_number,
            });
            return Some(imports);
        }

        // Extract imported names
        let imported_names = self.extract_imported_names(node, source)?;

        for (name, alias) in imported_names {
            let local_name = alias.clone().unwrap_or_else(|| name.clone());
            let full_qualified_name = if module_name.is_empty() {
                // Relative import without module: `from . import foo`
                name.clone()
            } else {
                format!("{}.{}", module_name, name)
            };

            imports.push(Import {
                local_name,
                full_qualified_name,
                import_type: ImportType::Unknown, // Could be function, class, or module
                source_module: module_name.clone(),
                is_wildcard: false,
                alias,
                line_number,
            });
        }

        if imports.is_empty() {
            None
        } else {
            Some(imports)
        }
    }

    /// Extract the module name from a from import statement.
    ///
    /// Handles:
    /// - `from os.path import join` → "os.path"
    /// - `from . import module` → "." (relative import)
    /// - `from .. import parent` → ".." (relative import)
    fn extract_from_module_name(&self, node: Node, source: &[u8]) -> Option<String> {
        // Look for the module name (between 'from' and 'import')
        for child in node.named_children(&mut node.walk()) {
            match child.kind() {
                "dotted_name" => {
                    return ast_utils::node_text(child, source).map(|s| s.to_string());
                }
                "relative_import" => {
                    // Relative import: ., .., ...
                    return self.extract_relative_import_prefix(child, source);
                }
                _ => continue,
            }
        }

        None
    }

    /// Extract the relative import prefix (., .., ...).
    ///
    /// Example: `from .. import parent` → ".."
    fn extract_relative_import_prefix(&self, node: Node, source: &[u8]) -> Option<String> {
        // Count the number of dots
        let mut dots = String::new();
        let mut module_suffix: Option<String> = None;

        for child in node.children(&mut node.walk()) {
            match child.kind() {
                "import_prefix" => {
                    // The import_prefix node contains the dots
                    if let Some(text) = ast_utils::node_text(child, source) {
                        dots = text.to_string();
                    }
                }
                "." => {
                    dots.push('.');
                }
                "dotted_name" | "identifier" => {
                    module_suffix = ast_utils::node_text(child, source).map(|s| s.to_string());
                }
                _ => continue,
            }
        }

        if dots.is_empty() {
            None
        } else if let Some(suffix) = module_suffix {
            Some(format!("{}{}", dots, suffix))
        } else {
            Some(dots)
        }
    }

    /// Check if this is a wildcard import (`from module import *`).
    fn is_wildcard_import(&self, node: Node) -> bool {
        for child in node.children(&mut node.walk()) {
            if child.kind() == "wildcard_import" || child.kind() == "*" {
                return true;
            }
        }
        false
    }

    /// Extract imported names from a from import statement.
    ///
    /// Returns a vector of (name, alias) pairs.
    /// Example: `from collections import defaultdict, Counter as C`
    ///   → [("defaultdict", None), ("Counter", Some("C"))]
    fn extract_imported_names(&self, node: Node, source: &[u8]) -> Option<Vec<(String, Option<String>)>> {
        let mut names = Vec::new();

        // Look for dotted_name or aliased_import after 'import' keyword
        // The first dotted_name/relative_import is the module name, subsequent ones are imported names
        let mut skipped_module_name = false;

        for child in node.named_children(&mut node.walk()) {
            match child.kind() {
                "dotted_name" | "identifier" => {
                    if !skipped_module_name {
                        // This is the module name (e.g., "os.path"), skip it
                        skipped_module_name = true;
                        continue;
                    }
                    // This is an imported name
                    if let Some(name) = ast_utils::node_text(child, source) {
                        names.push((name.to_string(), None));
                    }
                }
                "relative_import" => {
                    if !skipped_module_name {
                        // This is the module name (relative import like "."), skip it
                        skipped_module_name = true;
                        continue;
                    }
                }
                "aliased_import" => {
                    skipped_module_name = true; // Ensure we don't skip aliased imports
                    if let Some((name, alias)) = self.parse_aliased_import_name(child, source) {
                        names.push((name, Some(alias)));
                    }
                }
                _ => continue,
            }
        }

        if names.is_empty() {
            None
        } else {
            Some(names)
        }
    }

    /// Parse an aliased import name in a from statement.
    ///
    /// Example: `Counter as C` → ("Counter", "C")
    fn parse_aliased_import_name(&self, node: Node, source: &[u8]) -> Option<(String, String)> {
        let mut name: Option<String> = None;
        let mut alias: Option<String> = None;

        for child in node.named_children(&mut node.walk()) {
            match child.kind() {
                "identifier" | "dotted_name" => {
                    if name.is_none() {
                        name = ast_utils::node_text(child, source).map(|s| s.to_string());
                    } else {
                        alias = ast_utils::node_text(child, source).map(|s| s.to_string());
                    }
                }
                _ => continue,
            }
        }

        Some((name?, alias?))
    }
}

impl Default for PythonImportExtractor {
    fn default() -> Self {
        Self::new()
    }
}

impl ImportExtractor for PythonImportExtractor {
    fn extract_imports(
        &self,
        root: Node,
        source: &[u8],
        _file_path: &PathBuf,
        _module_qn: &str,
    ) -> Vec<Import> {
        self.extract_import_statements(root, source)
    }

    fn language(&self) -> Language {
        Language::Python
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parsers::{ParserPool, Language};

    fn parse_python(source: &str) -> tree_sitter::Tree {
        let pool = ParserPool::new();
        pool.parse(Language::Python, source.as_bytes()).unwrap()
    }

    #[test]
    fn test_simple_import() {
        let source = "import os";
        let tree = parse_python(source);
        let root = tree.root_node();
        let extractor = PythonImportExtractor::new();
        let imports = extractor.extract_imports(root, source.as_bytes(), &PathBuf::new(), "test");

        assert_eq!(imports.len(), 1);
        assert_eq!(imports[0].local_name, "os");
        assert_eq!(imports[0].full_qualified_name, "os");
        assert_eq!(imports[0].import_type, ImportType::Module);
        assert!(!imports[0].is_wildcard);
    }

    #[test]
    fn test_nested_import() {
        let source = "import os.path";
        let tree = parse_python(source);
        let root = tree.root_node();
        let extractor = PythonImportExtractor::new();
        let imports = extractor.extract_imports(root, source.as_bytes(), &PathBuf::new(), "test");

        assert_eq!(imports.len(), 1);
        assert_eq!(imports[0].local_name, "os");
        assert_eq!(imports[0].full_qualified_name, "os.path");
        assert_eq!(imports[0].source_module, "os.path");
    }

    #[test]
    fn test_aliased_import() {
        let source = "import numpy as np";
        let tree = parse_python(source);
        let root = tree.root_node();
        let extractor = PythonImportExtractor::new();
        let imports = extractor.extract_imports(root, source.as_bytes(), &PathBuf::new(), "test");

        assert_eq!(imports.len(), 1);
        assert_eq!(imports[0].local_name, "np");
        assert_eq!(imports[0].full_qualified_name, "numpy");
        assert_eq!(imports[0].alias, Some("np".to_string()));
    }

    #[test]
    fn test_from_import() {
        let source = "from os.path import join";
        let tree = parse_python(source);
        let root = tree.root_node();
        let extractor = PythonImportExtractor::new();
        let imports = extractor.extract_imports(root, source.as_bytes(), &PathBuf::new(), "test");

        assert_eq!(imports.len(), 1);
        assert_eq!(imports[0].local_name, "join");
        assert_eq!(imports[0].full_qualified_name, "os.path.join");
        assert_eq!(imports[0].source_module, "os.path");
    }

    #[test]
    fn test_multiple_from_imports() {
        let source = "from collections import defaultdict, Counter";
        let tree = parse_python(source);
        let root = tree.root_node();
        let extractor = PythonImportExtractor::new();
        let imports = extractor.extract_imports(root, source.as_bytes(), &PathBuf::new(), "test");

        assert_eq!(imports.len(), 2);

        let defaultdict = imports.iter().find(|i| i.local_name == "defaultdict").unwrap();
        assert_eq!(defaultdict.full_qualified_name, "collections.defaultdict");

        let counter = imports.iter().find(|i| i.local_name == "Counter").unwrap();
        assert_eq!(counter.full_qualified_name, "collections.Counter");
    }

    #[test]
    fn test_aliased_from_import() {
        let source = "from typing import List as L";
        let tree = parse_python(source);
        let root = tree.root_node();
        let extractor = PythonImportExtractor::new();
        let imports = extractor.extract_imports(root, source.as_bytes(), &PathBuf::new(), "test");

        assert_eq!(imports.len(), 1);
        assert_eq!(imports[0].local_name, "L");
        assert_eq!(imports[0].full_qualified_name, "typing.List");
        assert_eq!(imports[0].alias, Some("L".to_string()));
    }

    #[test]
    fn test_wildcard_import() {
        let source = "from os.path import *";
        let tree = parse_python(source);
        let root = tree.root_node();
        let extractor = PythonImportExtractor::new();
        let imports = extractor.extract_imports(root, source.as_bytes(), &PathBuf::new(), "test");

        assert_eq!(imports.len(), 1);
        assert_eq!(imports[0].local_name, "*os.path");
        assert_eq!(imports[0].full_qualified_name, "*os.path");
        assert_eq!(imports[0].import_type, ImportType::Wildcard);
        assert!(imports[0].is_wildcard);
    }

    #[test]
    fn test_relative_import_current_package() {
        let source = "from . import module";
        let tree = parse_python(source);
        let root = tree.root_node();
        let extractor = PythonImportExtractor::new();
        let imports = extractor.extract_imports(root, source.as_bytes(), &PathBuf::new(), "test");

        assert_eq!(imports.len(), 1);
        assert_eq!(imports[0].local_name, "module");
        assert_eq!(imports[0].source_module, ".");
        // Note: Full qualified name will be resolved by ModuleResolver later
    }

    #[test]
    fn test_relative_import_parent_package() {
        let source = "from .. import parent";
        let tree = parse_python(source);
        let root = tree.root_node();
        let extractor = PythonImportExtractor::new();
        let imports = extractor.extract_imports(root, source.as_bytes(), &PathBuf::new(), "test");

        assert_eq!(imports.len(), 1);
        assert_eq!(imports[0].local_name, "parent");
        assert_eq!(imports[0].source_module, "..");
    }

    #[test]
    fn test_relative_import_grandparent_package() {
        let source = "from ...grandparent import foo";
        let tree = parse_python(source);
        let root = tree.root_node();
        let extractor = PythonImportExtractor::new();
        let imports = extractor.extract_imports(root, source.as_bytes(), &PathBuf::new(), "test");

        assert_eq!(imports.len(), 1);
        assert_eq!(imports[0].local_name, "foo");
        assert_eq!(imports[0].source_module, "...grandparent");
    }

    #[test]
    fn test_multiple_simple_imports() {
        let source = r#"
import os
import sys
import json
"#;
        let tree = parse_python(source);
        let root = tree.root_node();
        let extractor = PythonImportExtractor::new();
        let imports = extractor.extract_imports(root, source.as_bytes(), &PathBuf::new(), "test");

        assert_eq!(imports.len(), 3);
        assert!(imports.iter().any(|i| i.local_name == "os"));
        assert!(imports.iter().any(|i| i.local_name == "sys"));
        assert!(imports.iter().any(|i| i.local_name == "json"));
    }

    #[test]
    fn test_mixed_imports() {
        let source = r#"
import os
import numpy as np
from typing import List, Dict
from .utils import helper
"#;
        let tree = parse_python(source);
        let root = tree.root_node();
        let extractor = PythonImportExtractor::new();
        let imports = extractor.extract_imports(root, source.as_bytes(), &PathBuf::new(), "test");

        assert_eq!(imports.len(), 5);

        // Check each import
        assert!(imports.iter().any(|i| i.local_name == "os" && i.import_type == ImportType::Module));
        assert!(imports.iter().any(|i| i.local_name == "np" && i.full_qualified_name == "numpy"));
        assert!(imports.iter().any(|i| i.local_name == "List"));
        assert!(imports.iter().any(|i| i.local_name == "Dict"));
        assert!(imports.iter().any(|i| i.local_name == "helper" && i.source_module == ".utils"));
    }
}
