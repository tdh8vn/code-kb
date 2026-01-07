//! Java-specific import extraction.
//!
//! Handles extraction of:
//! - Package declarations: `package com.example.app;`
//! - Simple imports: `import java.util.List;`
//! - Wildcard imports: `import java.util.*;`
//! - Static imports: `import static java.lang.Math.PI;`
//! - Static wildcard imports: `import static java.lang.Math.*;`
//!
//! Special cases:
//! - java.lang.* is implicitly imported (always available)
//! - Same package classes don't need imports
//! - Inner classes: `import com.example.Outer.Inner;`
#![allow(deprecated)]

use std::path::PathBuf;
use tree_sitter::Node;

use crate::parsers::ast_utils;
use crate::parsers::import_processor::{Import, ImportExtractor, ImportType};
use crate::parsers::language_config::Language;

/// Java import extractor.
pub struct JavaImportExtractor {
    /// The current package context (from package declaration).
    /// Example: "com.example.app" for `package com.example.app;`
    package_context: Option<String>,
}

impl JavaImportExtractor {
    /// Create a new JavaImportExtractor.
    pub fn new() -> Self {
        Self {
            package_context: None,
        }
    }

    /// Extract the package declaration from the file.
    ///
    /// Example: `package com.example.app;` → "com.example.app"
    fn extract_package_declaration(&mut self, root: Node, source: &[u8]) {
        // Look for package_declaration node
        for child in root.named_children(&mut root.walk()) {
            if child.kind() == "package_declaration" {
                // Look for scoped_identifier child
                for pkg_child in child.named_children(&mut child.walk()) {
                    if pkg_child.kind() == "scoped_identifier" {
                        if let Some(package_name) = ast_utils::node_text(pkg_child, source) {
                            self.package_context = Some(package_name.to_string());
                            return;
                        }
                    }
                }
            }
        }
    }

    /// Extract all import declarations from the Java AST.
    fn extract_import_declarations(&self, root: Node, source: &[u8]) -> Vec<Import> {
        let mut imports = Vec::new();

        // Add implicit java.lang.* import (always available in Java)
        imports.push(Import {
            local_name: "*java.lang".to_string(),
            full_qualified_name: "*java.lang".to_string(),
            import_type: ImportType::Wildcard,
            source_module: "java.lang".to_string(),
            is_wildcard: true,
            alias: None,
            line_number: 0,
        });

        // Find all import_declaration nodes
        for child in root.named_children(&mut root.walk()) {
            if child.kind() == "import_declaration" {
                if let Some(import) = self.parse_import_declaration(child, source) {
                    imports.push(import);
                }
            }
        }

        imports
    }

    /// Parse a single import_declaration node.
    ///
    /// Handles:
    /// - Simple import: `import java.util.List;`
    /// - Wildcard import: `import java.util.*;`
    /// - Static import: `import static java.lang.Math.PI;`
    /// - Static wildcard: `import static java.lang.Math.*;`
    fn parse_import_declaration(&self, node: Node, source: &[u8]) -> Option<Import> {
        let line_number = node.start_position().row + 1;

        // Check if this is a static import
        let is_static = self.has_static_modifier(node);

        // Extract the import path (scoped_identifier or asterisk)
        let import_path = self.extract_import_path(node, source)?;

        // Check if this is a wildcard import
        let is_wildcard = import_path.ends_with(".*");

        if is_wildcard {
            // Wildcard import: `import java.util.*;`
            let module_name = import_path.trim_end_matches(".*");
            return Some(Import {
                local_name: format!("*{}", module_name),
                full_qualified_name: format!("*{}", module_name),
                import_type: if is_static {
                    ImportType::Static
                } else {
                    ImportType::Wildcard
                },
                source_module: module_name.to_string(),
                is_wildcard: true,
                alias: None,
                line_number,
            });
        }

        // Non-wildcard import
        // Extract the class/entity name (last part)
        let parts: Vec<&str> = import_path.split('.').collect();
        let local_name = parts.last()?.to_string();

        Some(Import {
            local_name: local_name.clone(),
            full_qualified_name: import_path.clone(),
            import_type: if is_static {
                ImportType::Static
            } else {
                // In Java, most imports are classes, but could be interfaces too
                // We'll default to Class for non-static imports
                ImportType::Class
            },
            source_module: parts[..parts.len() - 1].join("."),
            is_wildcard: false,
            alias: None,
            line_number,
        })
    }

    /// Check if an import has the 'static' modifier.
    fn has_static_modifier(&self, node: Node) -> bool {
        for child in node.children(&mut node.walk()) {
            if child.kind() == "static" {
                return true;
            }
        }
        false
    }

    /// Extract the import path from an import_declaration node.
    ///
    /// Returns the full import path, including wildcards.
    /// Example: "java.util.List" or "java.util.*"
    fn extract_import_path(&self, node: Node, source: &[u8]) -> Option<String> {
        // Look for scoped_identifier or asterisk nodes
        // Need to check for asterisk first, because if it exists, we need to append ".*"
        let mut module_path: Option<String> = None;
        let mut has_asterisk = false;

        for child in node.named_children(&mut node.walk()) {
            match child.kind() {
                "scoped_identifier" | "identifier" => {
                    if let Some(path) = ast_utils::node_text(child, source) {
                        module_path = Some(path.to_string());
                    }
                }
                "asterisk" => {
                    has_asterisk = true;
                }
                _ => continue,
            }
        }

        if let Some(path) = module_path {
            if has_asterisk {
                Some(format!("{}.*", path))
            } else {
                Some(path)
            }
        } else if has_asterisk {
            // Wildcard without module path (shouldn't happen in valid Java)
            Some("*".to_string())
        } else {
            None
        }
    }

    /// Find the module path for a wildcard import.
    ///
    /// Example: In `import java.util.*;`, find "java.util"
    fn find_module_path_for_wildcard(&self, import_node: Node, source: &[u8]) -> Option<String> {
        for child in import_node.named_children(&mut import_node.walk()) {
            if child.kind() == "scoped_identifier" || child.kind() == "identifier" {
                if let Some(path) = ast_utils::node_text(child, source) {
                    return Some(path.to_string());
                }
            }
        }
        None
    }

    /// Get the package context (if any).
    pub fn get_package_context(&self) -> Option<&str> {
        self.package_context.as_deref()
    }
}

impl Default for JavaImportExtractor {
    fn default() -> Self {
        Self::new()
    }
}

impl ImportExtractor for JavaImportExtractor {
    fn extract_imports(
        &self,
        root: Node,
        source: &[u8],
        _file_path: &PathBuf,
        _module_qn: &str,
    ) -> Vec<Import> {
        // Create a mutable copy to extract package declaration
        let mut extractor = Self::new();
        extractor.extract_package_declaration(root, source);

        // Extract all import declarations
        extractor.extract_import_declarations(root, source)
    }

    fn language(&self) -> Language {
        Language::Java
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parsers::{ParserPool, Language};

    fn parse_java(source: &str) -> tree_sitter::Tree {
        let pool = ParserPool::new();
        pool.parse(Language::Java, source.as_bytes()).unwrap()
    }

    #[test]
    fn test_simple_import() {
        let source = r#"
import java.util.List;

public class Test {}
"#;
        let tree = parse_java(source);
        let root = tree.root_node();
        let extractor = JavaImportExtractor::new();
        let imports = extractor.extract_imports(root, source.as_bytes(), &PathBuf::new(), "Test");

        // Should have java.lang.* (implicit) + java.util.List
        assert_eq!(imports.len(), 2);

        let list_import = imports.iter().find(|i| i.local_name == "List").unwrap();
        assert_eq!(list_import.full_qualified_name, "java.util.List");
        assert_eq!(list_import.import_type, ImportType::Class);
        assert!(!list_import.is_wildcard);
    }

    #[test]
    fn test_wildcard_import() {
        let source = r#"
import java.util.*;

public class Test {}
"#;
        let tree = parse_java(source);
        let root = tree.root_node();
        let extractor = JavaImportExtractor::new();
        let imports = extractor.extract_imports(root, source.as_bytes(), &PathBuf::new(), "Test");

        let wildcard_import = imports.iter().find(|i| i.local_name == "*java.util").unwrap();
        assert_eq!(wildcard_import.full_qualified_name, "*java.util");
        assert_eq!(wildcard_import.import_type, ImportType::Wildcard);
        assert!(wildcard_import.is_wildcard);
        assert_eq!(wildcard_import.source_module, "java.util");
    }

    #[test]
    fn test_static_import() {
        let source = r#"
import static java.lang.Math.PI;

public class Test {}
"#;
        let tree = parse_java(source);
        let root = tree.root_node();
        let extractor = JavaImportExtractor::new();
        let imports = extractor.extract_imports(root, source.as_bytes(), &PathBuf::new(), "Test");

        let static_import = imports.iter().find(|i| i.local_name == "PI").unwrap();
        assert_eq!(static_import.full_qualified_name, "java.lang.Math.PI");
        assert_eq!(static_import.import_type, ImportType::Static);
        assert!(!static_import.is_wildcard);
    }

    #[test]
    fn test_static_wildcard_import() {
        let source = r#"
import static java.lang.Math.*;

public class Test {}
"#;
        let tree = parse_java(source);
        let root = tree.root_node();
        let extractor = JavaImportExtractor::new();
        let imports = extractor.extract_imports(root, source.as_bytes(), &PathBuf::new(), "Test");

        let static_wildcard = imports.iter().find(|i| i.local_name == "*java.lang.Math").unwrap();
        assert_eq!(static_wildcard.full_qualified_name, "*java.lang.Math");
        assert_eq!(static_wildcard.import_type, ImportType::Static);
        assert!(static_wildcard.is_wildcard);
    }

    #[test]
    fn test_multiple_imports() {
        let source = r#"
import java.util.List;
import java.util.ArrayList;
import java.io.IOException;

public class Test {}
"#;
        let tree = parse_java(source);
        let root = tree.root_node();
        let extractor = JavaImportExtractor::new();
        let imports = extractor.extract_imports(root, source.as_bytes(), &PathBuf::new(), "Test");

        // Should have 4 imports: java.lang.* (implicit) + 3 explicit
        assert_eq!(imports.len(), 4);

        assert!(imports.iter().any(|i| i.local_name == "List"));
        assert!(imports.iter().any(|i| i.local_name == "ArrayList"));
        assert!(imports.iter().any(|i| i.local_name == "IOException"));
    }

    #[test]
    fn test_package_declaration() {
        let source = r#"
package com.example.app;

import java.util.List;

public class Test {}
"#;
        let tree = parse_java(source);
        let root = tree.root_node();
        let mut extractor = JavaImportExtractor::new();
        extractor.extract_package_declaration(root, source.as_bytes());

        assert_eq!(extractor.get_package_context(), Some("com.example.app"));
    }

    #[test]
    fn test_implicit_java_lang_import() {
        let source = r#"
public class Test {
    String name;  // String is from java.lang, implicitly imported
}
"#;
        let tree = parse_java(source);
        let root = tree.root_node();
        let extractor = JavaImportExtractor::new();
        let imports = extractor.extract_imports(root, source.as_bytes(), &PathBuf::new(), "Test");

        // Should have java.lang.* implicit import
        let java_lang_import = imports.iter().find(|i| i.source_module == "java.lang").unwrap();
        assert!(java_lang_import.is_wildcard);
        assert_eq!(java_lang_import.import_type, ImportType::Wildcard);
    }

    #[test]
    fn test_inner_class_import() {
        let source = r#"
import java.util.Map.Entry;

public class Test {}
"#;
        let tree = parse_java(source);
        let root = tree.root_node();
        let extractor = JavaImportExtractor::new();
        let imports = extractor.extract_imports(root, source.as_bytes(), &PathBuf::new(), "Test");

        let entry_import = imports.iter().find(|i| i.local_name == "Entry").unwrap();
        assert_eq!(entry_import.full_qualified_name, "java.util.Map.Entry");
        assert_eq!(entry_import.source_module, "java.util.Map");
    }
}
