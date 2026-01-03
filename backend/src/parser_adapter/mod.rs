//! GitLab Parser Adapter Module
//!
//! This module provides an adapter layer for integrating gitlab-code-parser
//! into the code-kb system. It converts gitlab-code-parser's output formats
//! to our unified internal representation.
//!
//! ## Supported Languages
//!
//! The gitlab-code-parser supports 7 languages:
//! - Python
//! - Java
//! - Kotlin
//! - TypeScript/JavaScript
//! - Ruby
//! - C#
//! - Rust
//!
//! ## Architecture
//!
//! ```text
//! gitlab-code-parser          parser_adapter              code-kb
//! ┌─────────────────┐       ┌─────────────────┐       ┌─────────────────┐
//! │ PythonAnalyzer  │──────>│                 │       │                 │
//! │ JavaAnalyzer    │──────>│ GitLabParser    │──────>│ UnifiedParse    │
//! │ KotlinAnalyzer  │──────>│   Adapter       │       │   Result        │
//! │ ...             │──────>│                 │       │                 │
//! └─────────────────┘       └─────────────────┘       └─────────────────┘
//!        │                         │                         │
//!        ▼                         ▼                         ▼
//!  Language-specific         Type Mapping              Graph Nodes
//!  Definition Types          FQN Conversion           (DefinitionNodeProps)
//! ```
//!
//! ## Usage
//!
//! ```rust,ignore
//! use parser_adapter::{GitLabParserAdapter, UnifiedParseResult};
//! use std::path::Path;
//!
//! let adapter = GitLabParserAdapter::new();
//! let result = adapter.parse_file(
//!     Path::new("example.py"),
//!     b"def hello(): pass",
//!     "python"
//! )?;
//!
//! for def in result.definitions {
//!     println!("Found: {} ({})", def.name, def.definition_type);
//! }
//! ```

pub mod fqn_converter;
pub mod gitlab_parser;
pub mod type_mapping;
pub mod unified_result;

// Re-export main types for convenience
pub use fqn_converter::{
    build_full_fqn, file_path_to_module, get_parent_fqn, get_simple_name,
};
pub use gitlab_parser::GitLabParserAdapter;
pub use type_mapping::DefinitionType;
pub use unified_result::{
    ParameterInfo, ReferenceType, UnifiedDefinition, UnifiedImport, UnifiedParseResult,
    UnifiedReference,
};
