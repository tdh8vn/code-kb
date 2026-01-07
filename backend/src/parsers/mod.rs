//! Code parsing module using Tree-sitter.
//!
//! This module provides multi-language source code parsing with:
//! - Thread-safe parser pool for concurrent processing
//! - Language detection and configuration
//! - AST caching with LRU eviction
//! - Utility functions for AST traversal and extraction
//!
//! # Architecture
//!
//! ```text
//! ┌─────────────────────────────────────────────────────────┐
//! │                    ParserPool                           │
//! │  (Thread-local parser instances per language)           │
//! └─────────────────────┬───────────────────────────────────┘
//!                       │
//!                       ▼
//! ┌─────────────────────────────────────────────────────────┐
//! │                    AstCache                             │
//! │  (LRU cache with memory bounds)                         │
//! └─────────────────────┬───────────────────────────────────┘
//!                       │
//!                       ▼
//! ┌─────────────────────────────────────────────────────────┐
//! │                  LanguageConfig                         │
//! │  (Language-specific node types and rules)               │
//! └─────────────────────────────────────────────────────────┘
//! ```
//!
//! # Example Usage
//!
//! ```rust,ignore
//! use code_graph_rag::parsers::{ParserPool, Language, AstCache};
//!
//! // Create parser pool and cache
//! let pool = ParserPool::new();
//! let cache = AstCache::new();
//!
//! // Parse a Python file
//! let source = b"def hello(): pass";
//! let tree = pool.parse(Language::Python, source).unwrap();
//!
//! // Cache the result
//! let path = std::path::PathBuf::from("/src/main.py");
//! cache.insert(path.clone(), tree, Language::Python, source.to_vec());
//!
//! // Retrieve from cache
//! if let Some((tree, lang, src)) = cache.get_tree_and_source(&path) {
//!     println!("Cached {} file with {} bytes", lang, src.len());
//! }
//! ```

pub mod ast_cache;
pub mod ast_utils;
pub mod call_extractors;
pub mod callback_traverser;
pub mod call_processor;
pub mod definition_extractors;
pub mod definition_processor;
pub mod error;
pub mod factory;
pub mod function_registry;
pub mod import_processor;
pub mod incremental_parser;
pub mod language_config;
pub mod parallel_processor;
pub mod parser_pool;
pub mod processor_traits;
pub mod rules;
pub mod stdlib_lists;
pub mod structure_processor;
pub mod type_inference_engine;

// Re-export commonly used types
pub use ast_cache::{AstCache, AstCacheConfig, CacheStats, SharedAstCache, new_shared_cache};
pub use ast_utils::{
    build_qualified_name, children_of_type, extract_docstring, extract_node_name,
    find_all_descendants_of_type, find_child_of_type, find_descendant_of_type,
    find_parent_scope, node_text, NodePosition,
};
pub use definition_processor::DefinitionProcessorImpl;
pub use error::{ParserError, ParserResult};
pub use factory::{GraphIngestor, ProcessorFactory, SharedFunctionRegistry, SharedIngestor};
pub use function_registry::{
    EntityType, FunctionRegistryTrie, RegistryEntry, RegistryMetadata,
};
pub use import_processor::{
    Import, ImportExtractor, ImportMapping, ImportProcessorImpl, ImportRegistry, ImportType,
    ModuleResolution, ModuleResolver, SharedImportRegistry,
};
pub use language_config::{Language, LanguageConfig, LanguageFamily};
pub use structure_processor::{
    ContainerType, ContainsRelationship, FileNode, FolderNode, PackageNode,
    RelationshipType, StructureResult, StructureProcessor as StructureProcessorImpl,
};
pub use parser_pool::ParserPool;
pub use parallel_processor::{
    ParallelConfig, ParallelFileProcessor, ParallelProcessingResult, FileProcessingResult,
};
pub use processor_traits::{
    CallProcessor, CallSite, CallType, ClassDef, DefinitionProcessor, Field, FunctionDef,
    ImportProcessor, Parameter, ProcessingResult, StructureProcessor, TypeInferenceEngine,
    TypeInfo,
};
pub use type_inference_engine::{
    GenericType, GenericTypeTracker, TypeInferenceEngineImpl, VariableTypeInfo,
};
pub use incremental_parser::{
    compute_input_edit, IncrementalParser, IncrementalStatsSnapshot, SharedIncrementalParser,
    VersionedTree, new_shared_incremental_parser,
};

/// Parse source code and return the tree with language detection.
///
/// This is a convenience function that creates a temporary parser pool.
/// For multiple parses, use `ParserPool` directly.
pub fn parse_source(path: &std::path::Path, source: &[u8]) -> ParserResult<(tree_sitter::Tree, Language)> {
    let pool = ParserPool::new();
    pool.parse_file(path, source)
}

/// Parse source code for a known language.
pub fn parse_language(language: Language, source: &[u8]) -> ParserResult<tree_sitter::Tree> {
    let pool = ParserPool::new();
    pool.parse(language, source)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_source() {
        let path = std::path::Path::new("/src/main.py");
        let source = b"x = 42";
        let (tree, lang) = parse_source(path, source).unwrap();
        assert_eq!(lang, Language::Python);
        assert!(!tree.root_node().has_error());
    }

    #[test]
    fn test_parse_language() {
        let tree = parse_language(Language::JavaScript, b"const x = 1").unwrap();
        assert!(!tree.root_node().has_error());
    }

    #[test]
    fn test_module_exports() {
        // Verify all re-exports work
        let _pool = ParserPool::new();
        let _cache = AstCache::new();
        let _config = LanguageConfig::python();
        let _lang = Language::Python;
    }
}
