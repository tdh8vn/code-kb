//! Language-specific import extractors.
//!
//! # DEPRECATED
//!
//! **This module is deprecated.** Use `crate::parsers::rules::RuleBasedExtractor` instead,
//! which provides YAML-based declarative import extraction that:
//! - Is language-agnostic (add new languages via YAML rules, not Rust code)
//! - Is more maintainable and easier to test
//! - Supports all import patterns via ast-grep rules
//!
//! ## Migration Guide
//!
//! Instead of:
//! ```ignore
//! use crate::parsers::import_processor::import_extractors::python::PythonImportExtractor;
//! let extractor = PythonImportExtractor::new();
//! let imports = extractor.extract_imports(&tree, source);
//! ```
//!
//! Use:
//! ```ignore
//! use crate::parsers::rules::RuleBasedExtractor;
//! let extractor = RuleBasedExtractor::new();
//! let imports = extractor.extract_imports(Language::Python, source, path)?;
//! ```
//!
//! # Legacy Documentation
//!
//! Each language has its own import extraction logic to handle:
//! - Import statements parsing
//! - Module/package resolution
//! - Aliasing and renaming
//! - Wildcard imports
//! - Relative imports

#[deprecated(
    since = "0.3.0",
    note = "Use crate::parsers::rules::RuleBasedExtractor instead. See module docs for migration guide."
)]
pub mod cpp;

#[deprecated(
    since = "0.3.0",
    note = "Use crate::parsers::rules::RuleBasedExtractor instead. See module docs for migration guide."
)]
pub mod java;

#[deprecated(
    since = "0.3.0",
    note = "Use crate::parsers::rules::RuleBasedExtractor instead. See module docs for migration guide."
)]
pub mod javascript;

#[deprecated(
    since = "0.3.0",
    note = "Use crate::parsers::rules::RuleBasedExtractor instead. See module docs for migration guide."
)]
pub mod python;

#[deprecated(
    since = "0.3.0",
    note = "Use crate::parsers::rules::RuleBasedExtractor instead. See module docs for migration guide."
)]
pub mod rust_lang;

#[allow(deprecated)]
pub use cpp::CppImportExtractor;
#[allow(deprecated)]
pub use java::JavaImportExtractor;
#[allow(deprecated)]
pub use javascript::JavaScriptImportExtractor;
#[allow(deprecated)]
pub use python::PythonImportExtractor;
#[allow(deprecated)]
pub use rust_lang::RustImportExtractor;
