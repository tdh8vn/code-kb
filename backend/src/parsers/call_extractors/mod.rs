//! Language-specific call extractors.
//!
//! # DEPRECATED
//!
//! **This module is deprecated.** Use `crate::parsers::rules::RuleBasedExtractor` instead,
//! which provides YAML-based declarative call extraction that:
//! - Is language-agnostic (add new languages via YAML rules, not Rust code)
//! - Is more maintainable and easier to test
//! - Supports all call patterns via ast-grep rules
//!
//! ## Migration Guide
//!
//! Instead of:
//! ```ignore
//! use crate::parsers::call_extractors::python::PythonCallExtractor;
//! let extractor = PythonCallExtractor::new();
//! let calls = extractor.extract_calls(&tree, source);
//! ```
//!
//! Use:
//! ```ignore
//! use crate::parsers::rules::RuleBasedExtractor;
//! let extractor = RuleBasedExtractor::new();
//! let calls = extractor.extract_calls(Language::Python, source, path)?;
//! ```
//!
//! # Legacy Documentation
//!
//! This module provides extractors for identifying function/method calls
//! in source code AST for different programming languages.
//!
//! ## Architecture
//!
//! Each language has its own extractor that implements `CallExtractor`:
//! - Python: Direct calls, method calls, attribute access
//! - JavaScript/TypeScript: Function calls, method calls, IIFE, new expressions
//! - Java: Method invocations, constructor calls, static method calls
//! - Rust: Function calls, method calls, associated function calls
//!
//! ## Call Types
//!
//! The extractors identify different types of calls:
//! - `Direct`: Simple function call like `foo()`
//! - `Method`: Instance method call like `obj.method()`
//! - `Constructor`: Object creation like `new Class()` or `Class()`
//! - `StaticMethod`: Class/static method like `Class.static_method()`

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
pub mod rust_lang;

#[allow(deprecated)]
pub use common::{CallExtractor, RawCallSite};
#[allow(deprecated)]
pub use java::JavaCallExtractor;
#[allow(deprecated)]
pub use javascript::JavaScriptCallExtractor;
#[allow(deprecated)]
pub use python::PythonCallExtractor;
#[allow(deprecated)]
pub use rust_lang::RustCallExtractor;
