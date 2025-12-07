//! Language-specific import extractors.
//!
//! Each language has its own import extraction logic to handle:
//! - Import statements parsing
//! - Module/package resolution
//! - Aliasing and renaming
//! - Wildcard imports
//! - Relative imports

pub mod cpp;
pub mod java;
pub mod javascript;
pub mod python;
pub mod rust_lang;

pub use cpp::CppImportExtractor;
pub use java::JavaImportExtractor;
pub use javascript::JavaScriptImportExtractor;
pub use python::PythonImportExtractor;
pub use rust_lang::RustImportExtractor;
