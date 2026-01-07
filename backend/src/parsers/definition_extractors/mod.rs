//! Language-specific extractors for definition processing.
//!
//! # DEPRECATED
//!
//! **This module is deprecated.** Use `crate::parsers::rules::RuleBasedExtractor` instead,
//! which provides YAML-based declarative extraction that:
//! - Is language-agnostic (add new languages via YAML rules, not Rust code)
//! - Is more maintainable and easier to test
//! - Supports all extraction patterns via ast-grep rules
//!
//! ## Migration Guide
//!
//! Instead of:
//! ```ignore
//! use crate::parsers::definition_extractors::python;
//! let functions = python::extract_functions(&tree, source, path);
//! ```
//!
//! Use:
//! ```ignore
//! use crate::parsers::rules::RuleBasedExtractor;
//! let extractor = RuleBasedExtractor::new();
//! let functions = extractor.extract_functions(Language::Python, source, path)?;
//! let methods = extractor.extract_methods(Language::Python, source, path)?;
//! ```
//!
//! # Organization (Legacy)
//!
//! - `common` - Shared utilities for all extractors
//! - `python` - Python-specific extraction
//! - `javascript` - JavaScript/TypeScript extraction
//! - `java` - Java extraction (with method overloading support)
//! - `rust_lang` - Rust extraction (with trait and impl support)

#[deprecated(
    since = "0.3.0",
    note = "Use crate::parsers::rules::RuleBasedExtractor instead. See module docs for migration guide."
)]
pub mod common;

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
pub mod rust_lang; // Named rust_lang to avoid keyword conflict
// pub mod cpp;         // TODO: Implement later (optional)
