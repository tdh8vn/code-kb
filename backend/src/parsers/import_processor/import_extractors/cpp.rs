//! C/C++-specific import extraction.
//!
//! Handles extraction of:
//! - System includes: `#include <iostream>`
//! - Local includes: `#include "myheader.h"`
//! - Standard library headers (iostream, vector, etc.)
//!
//! Special cases:
//! - System includes (<...>) are external dependencies
//! - Local includes ("...") may be internal or external
//! - Header guards don't affect import extraction
//! - Forward declarations are not imports
#![allow(deprecated)]

use std::path::PathBuf;
use tree_sitter::Node;

use crate::parsers::ast_utils;
use crate::parsers::import_processor::{Import, ImportExtractor, ImportType};
use crate::parsers::language_config::Language;

/// C/C++ import extractor (handles #include directives).
pub struct CppImportExtractor {
    /// Whether this is C++ (affects standard library detection)
    is_cpp: bool,
}

impl CppImportExtractor {
    /// Create a new C import extractor.
    pub fn c() -> Self {
        Self { is_cpp: false }
    }

    /// Create a new C++ import extractor.
    pub fn cpp() -> Self {
        Self { is_cpp: true }
    }

    /// Extract all #include directives from the AST.
    fn extract_includes(&self, root: Node, source: &[u8]) -> Vec<Import> {
        let mut imports = Vec::new();
        self.traverse_for_includes(root, source, &mut imports);
        imports
    }

    /// Recursively traverse the AST to find #include directives.
    fn traverse_for_includes(&self, node: Node, source: &[u8], imports: &mut Vec<Import>) {
        match node.kind() {
            "preproc_include" => {
                // #include directive
                if let Some(import) = self.parse_include_directive(node, source) {
                    imports.push(import);
                }
            }
            _ => {
                // Recurse into children
                for child in node.named_children(&mut node.walk()) {
                    self.traverse_for_includes(child, source, imports);
                }
            }
        }
    }

    /// Parse a #include directive.
    ///
    /// Handles:
    /// - `#include <iostream>` → System include (external)
    /// - `#include "myheader.h"` → Local include (may be internal)
    fn parse_include_directive(&self, node: Node, source: &[u8]) -> Option<Import> {
        let line_number = node.start_position().row + 1;

        // Find the path child (system_lib_string or string_literal)
        for child in node.named_children(&mut node.walk()) {
            match child.kind() {
                "system_lib_string" => {
                    // System include: <iostream>
                    if let Some(text) = ast_utils::node_text(child, source) {
                        let header_name = text.trim_matches(|c| c == '<' || c == '>');
                        return Some(Import {
                            local_name: self.header_to_local_name(header_name),
                            full_qualified_name: header_name.to_string(),
                            import_type: ImportType::External,
                            source_module: header_name.to_string(),
                            is_wildcard: false, // Headers are like wildcard imports
                            alias: None,
                            line_number,
                        });
                    }
                }
                "string_literal" | "string_content" => {
                    // Local include: "myheader.h"
                    if let Some(text) = ast_utils::node_text(child, source) {
                        let header_name = text.trim_matches(|c| c == '"');
                        // Convert path separators to dots for consistency
                        let normalized = header_name.replace(['/', '\\'], ".");
                        // Remove .h/.hpp extension for the local name
                        let local_name = self.header_to_local_name(&normalized);
                        return Some(Import {
                            local_name,
                            full_qualified_name: normalized.clone(),
                            import_type: ImportType::Module, // Local includes are like module imports
                            source_module: normalized,
                            is_wildcard: false,
                            alias: None,
                            line_number,
                        });
                    }
                }
                _ => continue,
            }
        }

        // Fallback: try to extract from full node text
        if let Some(text) = ast_utils::node_text(node, source) {
            // Parse: #include <header> or #include "header"
            let text = text.trim();
            if text.starts_with("#include") {
                let rest = text.trim_start_matches("#include").trim();
                if rest.starts_with('<') && rest.ends_with('>') {
                    let header_name = rest.trim_matches(|c| c == '<' || c == '>');
                    return Some(Import {
                        local_name: self.header_to_local_name(header_name),
                        full_qualified_name: header_name.to_string(),
                        import_type: ImportType::External,
                        source_module: header_name.to_string(),
                        is_wildcard: false,
                        alias: None,
                        line_number,
                    });
                } else if rest.starts_with('"') && rest.ends_with('"') {
                    let header_name = rest.trim_matches('"');
                    let normalized = header_name.replace(['/', '\\'], ".");
                    let local_name = self.header_to_local_name(&normalized);
                    return Some(Import {
                        local_name,
                        full_qualified_name: normalized.clone(),
                        import_type: ImportType::Module,
                        source_module: normalized,
                        is_wildcard: false,
                        alias: None,
                        line_number,
                    });
                }
            }
        }

        None
    }

    /// Convert header path to a local name.
    ///
    /// Examples:
    /// - "iostream" → "iostream"
    /// - "vector" → "vector"
    /// - "myproject/utils/helpers.h" → "helpers"
    /// - "boost/asio.hpp" → "asio"
    fn header_to_local_name(&self, header: &str) -> String {
        // Remove extension and get the last path component
        let without_ext = header
            .trim_end_matches(".h")
            .trim_end_matches(".hpp")
            .trim_end_matches(".hxx");

        // Get last component (after last / or .)
        let local_name = without_ext
            .rsplit(|c| c == '/' || c == '\\' || c == '.')
            .next()
            .unwrap_or(without_ext);

        local_name.to_string()
    }

    /// Check if a header is a C++ standard library header.
    fn is_cpp_stdlib(&self, header: &str) -> bool {
        const CPP_STDLIB_HEADERS: &[&str] = &[
            // C++ standard library
            "iostream", "iomanip", "fstream", "sstream", "streambuf",
            "string", "string_view", "regex",
            "vector", "list", "deque", "array", "forward_list",
            "set", "map", "unordered_set", "unordered_map",
            "stack", "queue", "priority_queue",
            "algorithm", "numeric", "functional",
            "iterator", "memory", "utility", "tuple", "optional", "variant", "any",
            "thread", "mutex", "condition_variable", "future", "atomic",
            "chrono", "ratio", "random", "filesystem",
            "exception", "stdexcept", "system_error",
            "typeinfo", "type_traits", "limits", "cstddef", "cstdint",
            // C standard library (C++ versions)
            "cstdio", "cstdlib", "cstring", "cmath", "ctime", "cassert",
        ];

        CPP_STDLIB_HEADERS.contains(&header)
    }

    /// Check if a header is a C standard library header.
    fn is_c_stdlib(&self, header: &str) -> bool {
        const C_STDLIB_HEADERS: &[&str] = &[
            "stdio.h", "stdlib.h", "string.h", "math.h", "time.h", "assert.h",
            "ctype.h", "errno.h", "float.h", "limits.h", "locale.h",
            "setjmp.h", "signal.h", "stdarg.h", "stddef.h", "stdint.h",
            "stdbool.h", "inttypes.h", "wchar.h", "wctype.h",
        ];

        C_STDLIB_HEADERS.contains(&header)
    }
}

impl Default for CppImportExtractor {
    fn default() -> Self {
        Self::cpp()
    }
}

impl ImportExtractor for CppImportExtractor {
    fn extract_imports(
        &self,
        root: Node,
        source: &[u8],
        _file_path: &PathBuf,
        _module_qn: &str,
    ) -> Vec<Import> {
        self.extract_includes(root, source)
    }

    fn language(&self) -> Language {
        if self.is_cpp {
            Language::Cpp
        } else {
            Language::C
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parsers::{ParserPool, Language};

    fn parse_cpp(source: &str) -> tree_sitter::Tree {
        let pool = ParserPool::new();
        pool.parse(Language::Cpp, source.as_bytes()).unwrap()
    }

    fn parse_c(source: &str) -> tree_sitter::Tree {
        let pool = ParserPool::new();
        pool.parse(Language::C, source.as_bytes()).unwrap()
    }

    #[test]
    fn test_system_include() {
        let source = r#"#include <iostream>

int main() { return 0; }
"#;
        let tree = parse_cpp(source);
        let extractor = CppImportExtractor::cpp();
        let imports = extractor.extract_imports(tree.root_node(), source.as_bytes(), &PathBuf::new(), "test");

        assert_eq!(imports.len(), 1);
        assert_eq!(imports[0].local_name, "iostream");
        assert_eq!(imports[0].full_qualified_name, "iostream");
        assert_eq!(imports[0].import_type, ImportType::External);
    }

    #[test]
    fn test_local_include() {
        let source = r#"#include "myheader.h"

void foo() {}
"#;
        let tree = parse_cpp(source);
        let extractor = CppImportExtractor::cpp();
        let imports = extractor.extract_imports(tree.root_node(), source.as_bytes(), &PathBuf::new(), "test");

        assert_eq!(imports.len(), 1);
        assert_eq!(imports[0].local_name, "myheader");
        assert_eq!(imports[0].full_qualified_name, "myheader.h");
        assert_eq!(imports[0].import_type, ImportType::Module);
    }

    #[test]
    fn test_multiple_includes() {
        let source = r#"#include <iostream>
#include <vector>
#include "utils/helpers.h"

int main() { return 0; }
"#;
        let tree = parse_cpp(source);
        let extractor = CppImportExtractor::cpp();
        let imports = extractor.extract_imports(tree.root_node(), source.as_bytes(), &PathBuf::new(), "test");

        assert_eq!(imports.len(), 3);
        assert!(imports.iter().any(|i| i.local_name == "iostream"));
        assert!(imports.iter().any(|i| i.local_name == "vector"));
        assert!(imports.iter().any(|i| i.local_name == "helpers"));
    }

    #[test]
    fn test_c_stdlib_include() {
        let source = r#"#include <stdio.h>
#include <stdlib.h>

int main() { return 0; }
"#;
        let tree = parse_c(source);
        let extractor = CppImportExtractor::c();
        let imports = extractor.extract_imports(tree.root_node(), source.as_bytes(), &PathBuf::new(), "test");

        assert_eq!(imports.len(), 2);
        assert!(imports.iter().any(|i| i.full_qualified_name == "stdio.h"));
        assert!(imports.iter().any(|i| i.full_qualified_name == "stdlib.h"));
    }

    #[test]
    fn test_nested_path_include() {
        let source = r#"#include "project/module/header.hpp"

void bar() {}
"#;
        let tree = parse_cpp(source);
        let extractor = CppImportExtractor::cpp();
        let imports = extractor.extract_imports(tree.root_node(), source.as_bytes(), &PathBuf::new(), "test");

        assert_eq!(imports.len(), 1);
        assert_eq!(imports[0].local_name, "header");
        assert_eq!(imports[0].full_qualified_name, "project.module.header.hpp");
    }
}
