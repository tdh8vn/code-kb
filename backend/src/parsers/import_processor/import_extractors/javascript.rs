//! JavaScript/TypeScript-specific import extraction.
//!
//! Handles extraction of:
//! - ES6 imports: `import x from 'y'`
//! - Named imports: `import { a, b } from 'y'`
//! - Aliased imports: `import { a as b } from 'y'`
//! - Namespace imports: `import * as x from 'y'`
//! - Side-effect imports: `import 'y'`
//! - Dynamic imports: `import('y')` (not captured as static imports)
//! - CommonJS requires: `const x = require('y')`
#![allow(deprecated)]

use std::path::PathBuf;
use tree_sitter::Node;

use crate::parsers::ast_utils;
use crate::parsers::import_processor::{Import, ImportExtractor, ImportType};
use crate::parsers::language_config::Language;

/// JavaScript/TypeScript import extractor.
pub struct JavaScriptImportExtractor {
    /// Whether this is TypeScript (affects type-only imports)
    is_typescript: bool,
}

impl JavaScriptImportExtractor {
    /// Create a new JavaScript import extractor.
    pub fn new() -> Self {
        Self { is_typescript: false }
    }

    /// Create a new TypeScript import extractor.
    pub fn typescript() -> Self {
        Self { is_typescript: true }
    }

    /// Extract all import statements from the AST.
    fn extract_import_statements(&self, root: Node, source: &[u8]) -> Vec<Import> {
        let mut imports = Vec::new();
        self.traverse_for_imports(root, source, &mut imports);
        imports
    }

    /// Recursively traverse the AST to find import statements.
    fn traverse_for_imports(&self, node: Node, source: &[u8], imports: &mut Vec<Import>) {
        match node.kind() {
            "import_statement" => {
                // ES6 import: `import x from 'y'`
                self.parse_import_statement(node, source, imports);
            }
            "lexical_declaration" | "variable_declaration" => {
                // CommonJS: `const x = require('y')`
                self.parse_require_statement(node, source, imports);
            }
            "export_statement" => {
                // Re-exports: `export { x } from 'y'`
                self.parse_export_statement(node, source, imports);
            }
            _ => {
                // Recurse into children
                for child in node.named_children(&mut node.walk()) {
                    self.traverse_for_imports(child, source, imports);
                }
            }
        }
    }

    /// Parse an ES6 import statement.
    fn parse_import_statement(&self, node: Node, source: &[u8], imports: &mut Vec<Import>) {
        let line_number = node.start_position().row + 1;

        // Find the source module (the string literal)
        let source_module = self.extract_source_module(node, source);
        if source_module.is_none() {
            return;
        }
        let source_module = source_module.unwrap();

        // Look for import clause children
        for child in node.named_children(&mut node.walk()) {
            match child.kind() {
                "import_clause" => {
                    self.parse_import_clause(child, source, &source_module, line_number, imports);
                }
                "string" | "string_fragment" => {
                    // Side-effect import: `import 'styles.css'`
                    // Already captured source_module above
                }
                _ => {}
            }
        }

        // If no named imports found, it's a side-effect import
        if imports.is_empty() || !imports.iter().any(|i| i.source_module == source_module) {
            // Side-effect import
            imports.push(Import {
                local_name: source_module.clone(),
                full_qualified_name: source_module.clone(),
                import_type: ImportType::Module,
                source_module,
                is_wildcard: false,
                alias: None,
                line_number,
            });
        }
    }

    /// Parse an import clause (the part before 'from').
    fn parse_import_clause(
        &self,
        node: Node,
        source: &[u8],
        source_module: &str,
        line_number: usize,
        imports: &mut Vec<Import>,
    ) {
        for child in node.named_children(&mut node.walk()) {
            match child.kind() {
                "identifier" => {
                    // Default import: `import x from 'y'`
                    if let Some(name) = ast_utils::node_text(child, source) {
                        imports.push(Import {
                            local_name: name.to_string(),
                            full_qualified_name: format!("{}.default", source_module),
                            import_type: ImportType::Default,
                            source_module: source_module.to_string(),
                            is_wildcard: false,
                            alias: None,
                            line_number,
                        });
                    }
                }
                "namespace_import" => {
                    // Namespace import: `import * as x from 'y'`
                    if let Some(name_node) = child.child_by_field_name("name") {
                        if let Some(name) = ast_utils::node_text(name_node, source) {
                            imports.push(Import {
                                local_name: name.to_string(),
                                full_qualified_name: source_module.to_string(),
                                import_type: ImportType::Namespace,
                                source_module: source_module.to_string(),
                                is_wildcard: true,
                                alias: Some(name.to_string()),
                                line_number,
                            });
                        }
                    }
                }
                "named_imports" => {
                    // Named imports: `import { a, b as c } from 'y'`
                    self.parse_named_imports(child, source, source_module, line_number, imports);
                }
                _ => {}
            }
        }
    }

    /// Parse named imports: `{ a, b as c }`.
    fn parse_named_imports(
        &self,
        node: Node,
        source: &[u8],
        source_module: &str,
        line_number: usize,
        imports: &mut Vec<Import>,
    ) {
        for child in node.named_children(&mut node.walk()) {
            if child.kind() == "import_specifier" {
                let mut name = String::new();
                let mut alias = None;

                // Extract name and alias
                if let Some(name_node) = child.child_by_field_name("name") {
                    if let Some(n) = ast_utils::node_text(name_node, source) {
                        name = n.to_string();
                    }
                }
                if let Some(alias_node) = child.child_by_field_name("alias") {
                    if let Some(a) = ast_utils::node_text(alias_node, source) {
                        alias = Some(a.to_string());
                    }
                }

                if !name.is_empty() {
                    let local_name = alias.clone().unwrap_or_else(|| name.clone());
                    imports.push(Import {
                        local_name,
                        full_qualified_name: format!("{}.{}", source_module, name),
                        import_type: ImportType::Named,
                        source_module: source_module.to_string(),
                        is_wildcard: false,
                        alias,
                        line_number,
                    });
                }
            }
        }
    }

    /// Parse CommonJS require statement.
    fn parse_require_statement(&self, node: Node, source: &[u8], imports: &mut Vec<Import>) {
        let line_number = node.start_position().row + 1;

        // Look for: const x = require('y')
        for decl in node.named_children(&mut node.walk()) {
            if decl.kind() == "variable_declarator" {
                // Check if right side is a require call
                if let Some(value) = decl.child_by_field_name("value") {
                    if value.kind() == "call_expression" {
                        // Check if it's require()
                        if let Some(func) = value.child_by_field_name("function") {
                            if let Some(func_name) = ast_utils::node_text(func, source) {
                                if func_name == "require" {
                                    // Get the module name from arguments
                                    if let Some(args) = value.child_by_field_name("arguments") {
                                        if let Some(arg) = args.named_child(0) {
                                            if let Some(module_name) = self.extract_string_value(arg, source) {
                                                // Get the variable name
                                                if let Some(name_node) = decl.child_by_field_name("name") {
                                                    let local_name = self.extract_declarator_name(name_node, source);
                                                    if let Some(local_name) = local_name {
                                                        imports.push(Import {
                                                            local_name,
                                                            full_qualified_name: module_name.clone(),
                                                            import_type: ImportType::CommonJS,
                                                            source_module: module_name,
                                                            is_wildcard: false,
                                                            alias: None,
                                                            line_number,
                                                        });
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    /// Parse export statement for re-exports.
    fn parse_export_statement(&self, node: Node, source: &[u8], imports: &mut Vec<Import>) {
        let line_number = node.start_position().row + 1;

        // Look for: export { x } from 'y' or export * from 'y'
        let source_module = self.extract_source_module(node, source);
        if source_module.is_none() {
            return;
        }
        let source_module = source_module.unwrap();

        for child in node.named_children(&mut node.walk()) {
            match child.kind() {
                "export_clause" => {
                    // Named re-export: `export { a, b } from 'y'`
                    for specifier in child.named_children(&mut child.walk()) {
                        if specifier.kind() == "export_specifier" {
                            if let Some(name_node) = specifier.child_by_field_name("name") {
                                if let Some(name) = ast_utils::node_text(name_node, source) {
                                    imports.push(Import {
                                        local_name: name.to_string(),
                                        full_qualified_name: format!("{}.{}", source_module, name),
                                        import_type: ImportType::ReExport,
                                        source_module: source_module.clone(),
                                        is_wildcard: false,
                                        alias: None,
                                        line_number,
                                    });
                                }
                            }
                        }
                    }
                }
                "*" | "namespace_export" => {
                    // Wildcard re-export: `export * from 'y'`
                    imports.push(Import {
                        local_name: "*".to_string(),
                        full_qualified_name: source_module.clone(),
                        import_type: ImportType::WildcardReExport,
                        source_module,
                        is_wildcard: true,
                        alias: None,
                        line_number,
                    });
                    return;
                }
                _ => {}
            }
        }
    }

    /// Extract the source module from an import/export statement.
    fn extract_source_module(&self, node: Node, source: &[u8]) -> Option<String> {
        // Look for source field or string child
        if let Some(source_node) = node.child_by_field_name("source") {
            return self.extract_string_value(source_node, source);
        }

        // Fallback: find string node
        for child in node.named_children(&mut node.walk()) {
            if child.kind() == "string" {
                return self.extract_string_value(child, source);
            }
        }

        None
    }

    /// Extract string value from a string node.
    fn extract_string_value(&self, node: Node, source: &[u8]) -> Option<String> {
        if let Some(text) = ast_utils::node_text(node, source) {
            // Remove quotes
            let trimmed = text.trim_matches(|c| c == '"' || c == '\'' || c == '`');
            return Some(trimmed.to_string());
        }
        None
    }

    /// Extract variable name from a declarator name node.
    fn extract_declarator_name(&self, node: Node, source: &[u8]) -> Option<String> {
        match node.kind() {
            "identifier" => ast_utils::node_text(node, source).map(|s| s.to_string()),
            "object_pattern" | "array_pattern" => {
                // Destructuring - use first identifier
                for child in node.named_children(&mut node.walk()) {
                    if child.kind() == "shorthand_property_identifier_pattern"
                        || child.kind() == "identifier"
                    {
                        return ast_utils::node_text(child, source).map(|s| s.to_string());
                    }
                }
                None
            }
            _ => None,
        }
    }
}

impl ImportExtractor for JavaScriptImportExtractor {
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
        if self.is_typescript {
            Language::TypeScript
        } else {
            Language::JavaScript
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parsers::parser_pool::ParserPool;

    fn parse_js(source: &str) -> tree_sitter::Tree {
        let pool = ParserPool::new();
        pool.parse(Language::JavaScript, source.as_bytes()).unwrap()
    }

    fn parse_ts(source: &str) -> tree_sitter::Tree {
        let pool = ParserPool::new();
        pool.parse(Language::TypeScript, source.as_bytes()).unwrap()
    }

    #[test]
    fn test_default_import() {
        let source = r#"import React from 'react';"#;
        let tree = parse_js(source);
        let extractor = JavaScriptImportExtractor::new();

        let imports = extractor.extract_imports(tree.root_node(), source.as_bytes(), &PathBuf::new(), "test");

        assert!(!imports.is_empty());
        let import = imports.iter().find(|i| i.local_name == "React");
        assert!(import.is_some());
        let import = import.unwrap();
        assert_eq!(import.source_module, "react");
    }

    #[test]
    fn test_named_import() {
        let source = r#"import { useState, useEffect } from 'react';"#;
        let tree = parse_js(source);
        let extractor = JavaScriptImportExtractor::new();

        let imports = extractor.extract_imports(tree.root_node(), source.as_bytes(), &PathBuf::new(), "test");

        assert!(imports.len() >= 2);
        assert!(imports.iter().any(|i| i.local_name == "useState"));
        assert!(imports.iter().any(|i| i.local_name == "useEffect"));
    }

    #[test]
    fn test_aliased_import() {
        let source = r#"import { useState as state } from 'react';"#;
        let tree = parse_js(source);
        let extractor = JavaScriptImportExtractor::new();

        let imports = extractor.extract_imports(tree.root_node(), source.as_bytes(), &PathBuf::new(), "test");

        let import = imports.iter().find(|i| i.local_name == "state");
        assert!(import.is_some());
        let import = import.unwrap();
        assert_eq!(import.alias, Some("state".to_string()));
    }

    #[test]
    fn test_namespace_import() {
        let source = r#"import * as React from 'react';"#;
        let tree = parse_js(source);
        let extractor = JavaScriptImportExtractor::new();

        let imports = extractor.extract_imports(tree.root_node(), source.as_bytes(), &PathBuf::new(), "test");

        // At minimum, we should get some import from 'react'
        assert!(!imports.is_empty());
        assert!(imports.iter().any(|i| i.source_module == "react"));
    }

    #[test]
    fn test_require() {
        let source = r#"const express = require('express');"#;
        let tree = parse_js(source);
        let extractor = JavaScriptImportExtractor::new();

        let imports = extractor.extract_imports(tree.root_node(), source.as_bytes(), &PathBuf::new(), "test");

        let import = imports.iter().find(|i| i.local_name == "express");
        assert!(import.is_some());
        let import = import.unwrap();
        assert_eq!(import.source_module, "express");
    }
}
