//! YAML Rules system for ast-grep pattern matching.
//!
//! This module provides a high-level interface for loading and executing ast-grep rules
//! against source code. It bridges the gap between raw ast-grep functionality and
//! application-specific needs by:
//!
//! - Managing rule collections for different programming languages
//! - Providing structured access to match results and captured variables
//! - Offering both high-level (serializable) and low-level (raw AST node) APIs
//! - Supporting advanced pattern matching with metavariables ($A, $$$B, etc.)
//!
//! # Architecture
//!
//! ```text
//! ┌─────────────────────────────────────────────────────────┐
//! │                    RuleManager                          │
//! │  (Loads and executes ast-grep rules per language)       │
//! └─────────────────────┬───────────────────────────────────┘
//!                       │
//!                       ▼
//! ┌─────────────────────────────────────────────────────────┐
//! │                    RuleLoader                           │
//! │  (Loads and validates YAML rules from files)            │
//! └─────────────────────┬───────────────────────────────────┘
//!                       │
//!                       ▼
//! ┌─────────────────────────────────────────────────────────┐
//! │                    MatchInfo / MatchWithNodes           │
//! │  (Structured match results with captured variables)     │
//! └─────────────────────────────────────────────────────────┘
//! ```
//!
//! # Example Usage
//!
//! ```rust,ignore
//! use crate::parsers::rules::{RuleLoader, LoadedRule, RuleSource};
//! use crate::parsers::Language;
//!
//! // Create a loader with default configuration
//! let mut loader = RuleLoader::new();
//!
//! // Load built-in rules for Python
//! let rules = loader.load_builtin_rules(Language::Python)?;
//!
//! // Or load from a YAML string
//! let yaml = r#"
//! id: find-classes
//! language: python
//! rule:
//!   kind: class_definition
//!   has:
//!     field: name
//!     pattern: $CLASS_NAME
//! "#;
//!
//! let rules = loader.load_from_yaml(yaml, Language::Python, RuleSource::User)?;
//! ```

pub mod converter;
pub mod errors;
pub mod extractor;
pub mod loader;
pub mod manager;
pub mod types;

// Re-export error types
pub use errors::{RuleError, RuleResult, RuleValidationError, ValidationErrors};

// Re-export type definitions
pub use types::{CaptureType, MatchInfo, MatchRange, MetaVarMap, MetaVarNode};

// Re-export loader types
pub use loader::{
    LoadedRule, RuleLoader, RuleLoaderConfig, RuleSource,
    SharedRuleLoader, new_shared_loader, new_shared_loader_with_config,
};

// Re-export manager types
pub use manager::{
    CompiledRule, RuleManager, RuleManagerConfig, RuleManagerStats,
    SharedRuleManager, new_shared_manager, new_shared_manager_with_config,
};

// Re-export converter types
pub use converter::{
    ConverterConfig, ConversionResult, MatchInfoConverter,
    convert_matches_for_language, extract_functions_from_matches, extract_classes_from_matches,
};

// Re-export extractor types
pub use extractor::{
    ExtractorConfig, ExtractionResult, RuleBasedExtractor,
    SharedExtractor, new_shared_extractor, new_shared_extractor_with_config,
    ImportInfo, CallInfo, DecoratorInfo, ExportInfo,
};
