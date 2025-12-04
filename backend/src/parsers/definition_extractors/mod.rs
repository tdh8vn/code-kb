//! Language-specific extractors for definition processing.
//!
//! This module contains language-specific logic for extracting code entities
//! from AST trees. Each language has its own extractor module with specialized
//! handling for that language's syntax and semantics.
//!
//! # Organization
//!
//! - `common` - Shared utilities for all extractors
//! - `python` - Python-specific extraction
//! - `javascript` - JavaScript/TypeScript extraction
//! - `java` - Java extraction (with method overloading support)
//! - `cpp` - C++ extraction (with namespace and template support)
//! - `rust` - Rust extraction (with trait and impl support)

pub mod common;
pub mod java;
pub mod javascript;
pub mod python;
pub mod rust_lang; // Named rust_lang to avoid keyword conflict
// pub mod cpp;         // TODO: Implement later (optional)
