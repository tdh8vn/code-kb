//! Language-specific import extractors.
//!
//! Each language has its own import extraction logic to handle:
//! - Import statements parsing
//! - Module/package resolution
//! - Aliasing and renaming
//! - Wildcard imports
//! - Relative imports

pub mod java;
pub mod python;

pub use java::JavaImportExtractor;
pub use python::PythonImportExtractor;
