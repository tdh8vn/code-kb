//! Tests for the YAML Rules system using ast-grep pattern matching.
//!
//! These tests validate the rule-based pattern matching functionality
//! for extracting code entities (classes, functions, imports, etc.)
//! from source code using declarative YAML rules.
//!
//! # Test Organization
//!
//! - `integration/` - Language-specific rule integration tests
//!   - `test_python_rules.rs` - Python rule detection tests

pub mod integration;
