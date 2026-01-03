//! FQN (Fully Qualified Name) Converter
//!
//! This module provides utilities for converting and manipulating fully qualified names.
//! It handles the conversion from gitlab-code-parser's FQN format (Vec<String> parts)
//! to code-kb's dotted string format ("module.class.method").
//!
//! ## FQN Format Comparison
//!
//! | Source              | Format                              | Example                        |
//! |---------------------|-------------------------------------|--------------------------------|
//! | gitlab-code-parser  | `Fqn<String> { parts: Vec<String> }`| `["module", "ClassName", "method"]`|
//! | code-kb             | Dotted string                       | `"module.ClassName.method"`    |
//!
//! ## Conversion Strategy
//!
//! ```text
//! gitlab-parser: Fqn { parts: ["src", "utils", "MyClass", "my_method"] }
//!                                    |
//!                                    v
//! fqn_converter:        "src.utils.MyClass.my_method"
//! ```

use std::path::Path;

/// Convert file path to module-style FQN
///
/// Converts a file path to a dotted module name by:
/// 1. Removing the file extension
/// 2. Converting path separators to dots
/// 3. Trimming leading dots
///
/// # Examples
///
/// ```
/// use crate::parser_adapter::fqn_converter::file_path_to_module;
///
/// assert_eq!(file_path_to_module("src/utils/helpers.py"), "src.utils.helpers");
/// assert_eq!(file_path_to_module("main.py"), "main");
/// assert_eq!(file_path_to_module("src\\utils\\helpers.py"), "src.utils.helpers");
/// ```
pub fn file_path_to_module(file_path: &str) -> String {
    let path = Path::new(file_path);

    // Remove extension
    let stem = path.with_extension("");

    // Convert path separators to dots
    stem.to_string_lossy()
        .replace(['/', '\\'], ".")
        .trim_start_matches('.')
        .to_string()
}

/// Convert a vector of FQN parts to a dotted string
///
/// This is the main conversion function for gitlab-parser FQN format.
///
/// # Examples
///
/// ```
/// use crate::parser_adapter::fqn_converter::parts_to_fqn;
///
/// let parts = vec!["module", "ClassName", "method_name"];
/// assert_eq!(parts_to_fqn(&parts), "module.ClassName.method_name");
/// ```
pub fn parts_to_fqn(parts: &[impl AsRef<str>]) -> String {
    parts
        .iter()
        .map(|p| p.as_ref())
        .collect::<Vec<_>>()
        .join(".")
}

/// Convert a vector of String parts to a dotted string (owned version)
pub fn parts_to_fqn_owned(parts: &[String]) -> String {
    parts.join(".")
}

/// Build a full FQN with file context
///
/// Combines file module path with definition FQN if needed.
/// Avoids duplication if the definition FQN already includes the file module.
///
/// # Arguments
///
/// * `file_path` - The source file path
/// * `def_fqn` - The definition's FQN (may or may not include file module)
/// * `_language` - The programming language (for future language-specific handling)
///
/// # Examples
///
/// ```
/// use crate::parser_adapter::fqn_converter::build_full_fqn;
///
/// // Definition FQN already includes file module
/// let fqn = build_full_fqn("src/utils/helpers.py", "src.utils.helpers.MyClass", "python");
/// assert_eq!(fqn, "src.utils.helpers.MyClass");
///
/// // Definition FQN needs file module prefix
/// let fqn = build_full_fqn("src/utils/helpers.py", "MyClass", "python");
/// assert_eq!(fqn, "src.utils.helpers.MyClass");
/// ```
pub fn build_full_fqn(file_path: &str, def_fqn: &str, _language: &str) -> String {
    let file_module = file_path_to_module(file_path);

    // If definition FQN already starts with file module, use as-is
    if def_fqn.starts_with(&file_module) {
        def_fqn.to_string()
    } else if def_fqn.is_empty() {
        file_module
    } else {
        format!("{}.{}", file_module, def_fqn)
    }
}

/// Extract parent FQN from a given FQN
///
/// Returns the FQN without the last component.
///
/// # Examples
///
/// ```
/// use crate::parser_adapter::fqn_converter::get_parent_fqn;
///
/// assert_eq!(get_parent_fqn("module.Class.method"), Some("module.Class".to_string()));
/// assert_eq!(get_parent_fqn("module.Class"), Some("module".to_string()));
/// assert_eq!(get_parent_fqn("module"), None);
/// assert_eq!(get_parent_fqn(""), None);
/// ```
pub fn get_parent_fqn(fqn: &str) -> Option<String> {
    if fqn.is_empty() {
        return None;
    }

    let parts: Vec<&str> = fqn.split('.').collect();
    if parts.len() <= 1 {
        None
    } else {
        Some(parts[..parts.len() - 1].join("."))
    }
}

/// Extract simple name (last component) from FQN
///
/// # Examples
///
/// ```
/// use crate::parser_adapter::fqn_converter::get_simple_name;
///
/// assert_eq!(get_simple_name("module.Class.method"), "method");
/// assert_eq!(get_simple_name("Class"), "Class");
/// assert_eq!(get_simple_name(""), "");
/// ```
pub fn get_simple_name(fqn: &str) -> String {
    fqn.split('.').last().unwrap_or(fqn).to_string()
}

/// Split FQN into parts
///
/// # Examples
///
/// ```
/// use crate::parser_adapter::fqn_converter::split_fqn;
///
/// assert_eq!(split_fqn("module.Class.method"), vec!["module", "Class", "method"]);
/// assert_eq!(split_fqn("single"), vec!["single"]);
/// ```
pub fn split_fqn(fqn: &str) -> Vec<&str> {
    if fqn.is_empty() {
        Vec::new()
    } else {
        fqn.split('.').collect()
    }
}

/// Get FQN depth (number of components)
///
/// # Examples
///
/// ```
/// use crate::parser_adapter::fqn_converter::fqn_depth;
///
/// assert_eq!(fqn_depth("module.Class.method"), 3);
/// assert_eq!(fqn_depth("Class"), 1);
/// assert_eq!(fqn_depth(""), 0);
/// ```
pub fn fqn_depth(fqn: &str) -> usize {
    if fqn.is_empty() {
        0
    } else {
        fqn.split('.').count()
    }
}

/// Check if one FQN is an ancestor of another
///
/// # Examples
///
/// ```
/// use crate::parser_adapter::fqn_converter::is_ancestor_of;
///
/// assert!(is_ancestor_of("module", "module.Class.method"));
/// assert!(is_ancestor_of("module.Class", "module.Class.method"));
/// assert!(!is_ancestor_of("module.Class.method", "module.Class"));
/// assert!(!is_ancestor_of("other", "module.Class"));
/// ```
pub fn is_ancestor_of(ancestor: &str, descendant: &str) -> bool {
    if ancestor.is_empty() || descendant.is_empty() {
        return false;
    }
    if ancestor == descendant {
        return false;
    }
    descendant.starts_with(ancestor) && descendant.chars().nth(ancestor.len()) == Some('.')
}

/// Check if two FQNs share a common ancestor
///
/// Returns the common prefix FQN if any.
///
/// # Examples
///
/// ```
/// use crate::parser_adapter::fqn_converter::common_ancestor;
///
/// assert_eq!(common_ancestor("a.b.c", "a.b.d"), Some("a.b".to_string()));
/// assert_eq!(common_ancestor("a.b.c", "a.x.y"), Some("a".to_string()));
/// assert_eq!(common_ancestor("a.b", "x.y"), None);
/// ```
pub fn common_ancestor(fqn1: &str, fqn2: &str) -> Option<String> {
    let parts1: Vec<&str> = fqn1.split('.').collect();
    let parts2: Vec<&str> = fqn2.split('.').collect();

    let common: Vec<&str> = parts1
        .iter()
        .zip(parts2.iter())
        .take_while(|(a, b)| a == b)
        .map(|(a, _)| *a)
        .collect();

    if common.is_empty() {
        None
    } else {
        Some(common.join("."))
    }
}

/// Normalize a path-based FQN to use dots consistently
///
/// Handles Windows backslashes, forward slashes, and removes leading/trailing separators.
pub fn normalize_fqn(fqn: &str) -> String {
    fqn.replace(['/', '\\'], ".")
        .trim_matches('.')
        .to_string()
}

/// Join two FQN parts safely
///
/// Handles empty parts and avoids double dots.
pub fn join_fqn(parent: &str, child: &str) -> String {
    match (parent.is_empty(), child.is_empty()) {
        (true, true) => String::new(),
        (true, false) => child.to_string(),
        (false, true) => parent.to_string(),
        (false, false) => format!("{}.{}", parent.trim_end_matches('.'), child.trim_start_matches('.')),
    }
}

/// Language-specific FQN handling
pub mod language {
    /// Build Python module FQN from file path
    ///
    /// Handles __init__.py files and package structure.
    pub fn python_module_fqn(file_path: &str) -> String {
        let path = std::path::Path::new(file_path);
        let stem = path.file_stem().unwrap_or_default().to_string_lossy();

        // Handle __init__.py - use parent directory name
        if stem == "__init__" {
            if let Some(parent) = path.parent() {
                return super::file_path_to_module(&parent.to_string_lossy());
            }
        }

        super::file_path_to_module(file_path)
    }

    /// Build Java package + class FQN
    ///
    /// Java FQN typically includes package declaration.
    pub fn java_class_fqn(package: Option<&str>, class_name: &str) -> String {
        match package {
            Some(pkg) if !pkg.is_empty() => format!("{}.{}", pkg, class_name),
            _ => class_name.to_string(),
        }
    }

    /// Build Rust module FQN from file path
    ///
    /// Handles mod.rs and lib.rs files.
    pub fn rust_module_fqn(file_path: &str, crate_name: Option<&str>) -> String {
        let path = std::path::Path::new(file_path);
        let stem = path.file_stem().unwrap_or_default().to_string_lossy();

        // Handle mod.rs and lib.rs - use parent directory name
        let module_path = if stem == "mod" || stem == "lib" {
            if let Some(parent) = path.parent() {
                super::file_path_to_module(&parent.to_string_lossy())
            } else {
                String::new()
            }
        } else {
            super::file_path_to_module(file_path)
        };

        // Prepend crate name if provided
        match crate_name {
            Some(name) if !name.is_empty() => {
                if module_path.is_empty() {
                    name.to_string()
                } else {
                    format!("{}::{}", name, module_path.replace('.', "::"))
                }
            }
            _ => module_path,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_file_path_to_module() {
        assert_eq!(file_path_to_module("src/utils/helpers.py"), "src.utils.helpers");
        assert_eq!(file_path_to_module("main.py"), "main");
        assert_eq!(file_path_to_module("src\\utils\\helpers.py"), "src.utils.helpers");
        assert_eq!(file_path_to_module("/absolute/path/file.py"), "absolute.path.file");
    }

    #[test]
    fn test_parts_to_fqn() {
        assert_eq!(parts_to_fqn(&["module", "Class", "method"]), "module.Class.method");
        assert_eq!(parts_to_fqn(&["single"]), "single");
        let empty: Vec<&str> = vec![];
        assert_eq!(parts_to_fqn(&empty), "");
    }

    #[test]
    fn test_build_full_fqn() {
        // Already has file module prefix
        assert_eq!(
            build_full_fqn("src/utils/helpers.py", "src.utils.helpers.MyClass", "python"),
            "src.utils.helpers.MyClass"
        );

        // Needs file module prefix
        assert_eq!(
            build_full_fqn("src/utils/helpers.py", "MyClass", "python"),
            "src.utils.helpers.MyClass"
        );

        // Empty definition FQN
        assert_eq!(
            build_full_fqn("src/utils/helpers.py", "", "python"),
            "src.utils.helpers"
        );
    }

    #[test]
    fn test_get_parent_fqn() {
        assert_eq!(get_parent_fqn("module.Class.method"), Some("module.Class".to_string()));
        assert_eq!(get_parent_fqn("module.Class"), Some("module".to_string()));
        assert_eq!(get_parent_fqn("module"), None);
        assert_eq!(get_parent_fqn(""), None);
    }

    #[test]
    fn test_get_simple_name() {
        assert_eq!(get_simple_name("module.Class.method"), "method");
        assert_eq!(get_simple_name("Class"), "Class");
        assert_eq!(get_simple_name(""), "");
    }

    #[test]
    fn test_split_fqn() {
        assert_eq!(split_fqn("a.b.c"), vec!["a", "b", "c"]);
        assert_eq!(split_fqn("single"), vec!["single"]);
        assert_eq!(split_fqn(""), Vec::<&str>::new());
    }

    #[test]
    fn test_fqn_depth() {
        assert_eq!(fqn_depth("a.b.c"), 3);
        assert_eq!(fqn_depth("single"), 1);
        assert_eq!(fqn_depth(""), 0);
    }

    #[test]
    fn test_is_ancestor_of() {
        assert!(is_ancestor_of("a", "a.b"));
        assert!(is_ancestor_of("a.b", "a.b.c"));
        assert!(!is_ancestor_of("a.b", "a.b"));
        assert!(!is_ancestor_of("a.b", "a.bc"));
        assert!(!is_ancestor_of("x", "a.b"));
        assert!(!is_ancestor_of("", "a"));
    }

    #[test]
    fn test_common_ancestor() {
        assert_eq!(common_ancestor("a.b.c", "a.b.d"), Some("a.b".to_string()));
        assert_eq!(common_ancestor("a.b.c", "a.x.y"), Some("a".to_string()));
        assert_eq!(common_ancestor("a.b", "x.y"), None);
        assert_eq!(common_ancestor("a.b.c", "a.b.c"), Some("a.b.c".to_string()));
    }

    #[test]
    fn test_join_fqn() {
        assert_eq!(join_fqn("a.b", "c"), "a.b.c");
        assert_eq!(join_fqn("", "c"), "c");
        assert_eq!(join_fqn("a.b", ""), "a.b");
        assert_eq!(join_fqn("", ""), "");
        assert_eq!(join_fqn("a.b.", ".c"), "a.b.c");
    }

    #[test]
    fn test_normalize_fqn() {
        assert_eq!(normalize_fqn("a/b/c"), "a.b.c");
        assert_eq!(normalize_fqn("a\\b\\c"), "a.b.c");
        assert_eq!(normalize_fqn(".a.b."), "a.b");
    }

    #[test]
    fn test_python_module_fqn() {
        assert_eq!(language::python_module_fqn("src/utils/helpers.py"), "src.utils.helpers");
        assert_eq!(language::python_module_fqn("src/utils/__init__.py"), "src.utils");
    }

    #[test]
    fn test_java_class_fqn() {
        assert_eq!(
            language::java_class_fqn(Some("com.example.utils"), "Helper"),
            "com.example.utils.Helper"
        );
        assert_eq!(language::java_class_fqn(None, "Helper"), "Helper");
    }

    #[test]
    fn test_rust_module_fqn() {
        assert_eq!(
            language::rust_module_fqn("src/utils/mod.rs", Some("my_crate")),
            "my_crate::src.utils"
        );
        assert_eq!(
            language::rust_module_fqn("src/lib.rs", Some("my_crate")),
            "my_crate::src"
        );
        assert_eq!(
            language::rust_module_fqn("src/helpers.rs", None),
            "src.helpers"
        );
    }
}
