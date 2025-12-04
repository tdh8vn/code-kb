//! Language-specific call extractors.
//!
//! This module provides extractors for identifying function/method calls
//! in source code AST for different programming languages.
//!
//! # Architecture
//!
//! Each language has its own extractor that implements `CallExtractor`:
//! - Python: Direct calls, method calls, attribute access
//! - JavaScript/TypeScript: Function calls, method calls, IIFE, new expressions
//! - Java: Method invocations, constructor calls, static method calls
//! - Rust: Function calls, method calls, associated function calls
//!
//! # Call Types
//!
//! The extractors identify different types of calls:
//! - `Direct`: Simple function call like `foo()`
//! - `Method`: Instance method call like `obj.method()`
//! - `Constructor`: Object creation like `new Class()` or `Class()`
//! - `StaticMethod`: Class/static method like `Class.static_method()`

pub mod common;
pub mod java;
pub mod javascript;
pub mod python;
pub mod rust_lang;

pub use common::{CallExtractor, RawCallSite};
pub use java::JavaCallExtractor;
pub use javascript::JavaScriptCallExtractor;
pub use python::PythonCallExtractor;
pub use rust_lang::RustCallExtractor;
