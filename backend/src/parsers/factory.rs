//! Processor factory with dependency injection.
//!
//! This module provides a factory for creating processor instances with
//! proper dependency injection, following the pattern from the Python reference
//! implementation.
//!
//! # Architecture
//!
//! The ProcessorFactory manages the lifecycle of all processors:
//! - StructureProcessor: Creates project hierarchy (folders, packages, modules)
//! - DefinitionProcessor: Extracts code entities (functions, classes, methods)
//! - ImportProcessor: Resolves import statements and module dependencies
//! - CallProcessor: Resolves function calls and creates CALLS relationships
//! - TypeInferenceEngine: Infers types for call resolution
//!
//! Processors are created lazily (on first access) and share common dependencies
//! like the AST cache, function registry, and graph ingestor.
//!
//! # Example
//!
//! ```rust,ignore
//! use code_graph_rag::parsers::ProcessorFactory;
//! use std::path::PathBuf;
//! use std::sync::Arc;
//!
//! // Create shared dependencies
//! let ast_cache = Arc::new(AstCache::new());
//! let ingestor = Arc::new(FalkorDBIngestor::new(client));
//!
//! // Create factory
//! let factory = ProcessorFactory::new(
//!     ingestor,
//!     PathBuf::from("/path/to/repo"),
//!     "my_project".to_string(),
//!     ast_cache,
//! );
//!
//! // Access processors (created lazily)
//! let def_proc = factory.definition_processor();
//! let call_proc = factory.call_processor();
//! ```

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, RwLock};

use super::ast_cache::SharedAstCache;
use super::import_processor::{ImportRegistry, SharedImportRegistry};
use super::processor_traits::*;

/// Shared reference to graph ingestor.
///
/// The ingestor writes nodes and relationships to the graph database.
/// This will be defined in the indexing module (P2-017).
pub type SharedIngestor = Arc<dyn GraphIngestor + Send + Sync>;

/// Trait for graph ingestors that write to the database.
///
/// This is a placeholder until the actual FalkorDBIngestor is implemented.
pub trait GraphIngestor: Send + Sync {
    /// Add a node to the batch.
    fn add_node(&self, node_type: &str, properties: HashMap<String, String>);

    /// Add a relationship to the batch.
    fn add_relationship(&self, from: &str, rel_type: &str, to: &str);

    /// Flush batched writes to the database.
    fn flush(&self) -> Result<(), String>;
}

/// Shared reference to function registry.
///
/// The function registry is a trie-based data structure for O(k) lookup
/// of functions by qualified name, implemented in P2-014.
pub type SharedFunctionRegistry = Arc<RwLock<super::function_registry::FunctionRegistryTrie>>;

/// Processor factory with dependency injection.
///
/// Creates processor instances with proper dependencies using lazy initialization.
/// All processors share the same caches, registries, and ingestor.
pub struct ProcessorFactory {
    // Core dependencies
    ingestor: SharedIngestor,
    repo_path: PathBuf,
    project_name: String,
    ast_cache: SharedAstCache,

    // Shared state
    function_registry: SharedFunctionRegistry,
    simple_name_lookup: Arc<RwLock<HashMap<String, Vec<String>>>>,
    module_qn_to_file_path: Arc<RwLock<HashMap<String, PathBuf>>>,
    shared_import_registry: SharedImportRegistry,

    // Lazily initialized processors
    structure_processor: RwLock<Option<Arc<dyn StructureProcessor + Send + Sync>>>,
    definition_processor: RwLock<Option<Arc<dyn DefinitionProcessor + Send + Sync>>>,
    import_processor: RwLock<Option<Arc<dyn ImportProcessor + Send + Sync>>>,
    call_processor: RwLock<Option<Arc<dyn CallProcessor + Send + Sync>>>,
    type_inference: RwLock<Option<Arc<dyn TypeInferenceEngine + Send + Sync>>>,
}

impl ProcessorFactory {
    /// Create a new processor factory.
    ///
    /// # Arguments
    ///
    /// * `ingestor` - Graph database ingestor for writing nodes/relationships
    /// * `repo_path` - Path to the repository root
    /// * `project_name` - Name of the project
    /// * `ast_cache` - Shared AST cache for avoiding re-parsing
    pub fn new(
        ingestor: SharedIngestor,
        repo_path: PathBuf,
        project_name: String,
        ast_cache: SharedAstCache,
    ) -> Self {
        Self {
            ingestor,
            repo_path,
            project_name,
            ast_cache,
            function_registry: Arc::new(RwLock::new(super::function_registry::FunctionRegistryTrie::new())),
            simple_name_lookup: Arc::new(RwLock::new(HashMap::new())),
            module_qn_to_file_path: Arc::new(RwLock::new(HashMap::new())),
            shared_import_registry: Arc::new(RwLock::new(ImportRegistry::new())),
            structure_processor: RwLock::new(None),
            definition_processor: RwLock::new(None),
            import_processor: RwLock::new(None),
            call_processor: RwLock::new(None),
            type_inference: RwLock::new(None),
        }
    }

    /// Get the repository path.
    pub fn repo_path(&self) -> &Path {
        &self.repo_path
    }

    /// Get the project name.
    pub fn project_name(&self) -> &str {
        &self.project_name
    }

    /// Get the AST cache.
    pub fn ast_cache(&self) -> &SharedAstCache {
        &self.ast_cache
    }

    /// Get the function registry.
    pub fn function_registry(&self) -> SharedFunctionRegistry {
        Arc::clone(&self.function_registry)
    }

    /// Get the simple name lookup table.
    pub fn simple_name_lookup(&self) -> Arc<RwLock<HashMap<String, Vec<String>>>> {
        Arc::clone(&self.simple_name_lookup)
    }

    /// Get the module qualified name to file path mapping.
    pub fn module_qn_to_file_path(&self) -> Arc<RwLock<HashMap<String, PathBuf>>> {
        Arc::clone(&self.module_qn_to_file_path)
    }

    /// Get the graph ingestor.
    pub fn ingestor(&self) -> SharedIngestor {
        Arc::clone(&self.ingestor)
    }

    /// Get the shared import registry.
    pub fn import_registry(&self) -> SharedImportRegistry {
        Arc::clone(&self.shared_import_registry)
    }

    // ========================================================================
    // Processor Accessors (Lazy Initialization)
    // ========================================================================
    //
    // Note: The actual processor implementations will be added in subsequent
    // tasks (P2-009 through P2-013). For now, these methods will panic if
    // called before the processors are registered.

    /// Get or create the structure processor.
    ///
    /// Creates project hierarchy (folders, packages, modules) and ingests them to FalkorDB.
    /// Now uses IngestingStructureProcessor which actually creates nodes and relationships.
    /// Implemented in task P2-011.
    pub fn structure_processor(&self) -> Arc<dyn StructureProcessor + Send + Sync> {
        let mut guard = self.structure_processor.write().unwrap();
        if guard.is_none() {
            use crate::parsers::structure_processor::IngestingStructureProcessor;

            *guard = Some(Arc::new(IngestingStructureProcessor::new(
                self.repo_path.clone(),
                self.project_name.clone(),
                Arc::clone(&self.ingestor),
            )));
        }
        Arc::clone(guard.as_ref().unwrap())
    }

    /// Get or create the definition processor.
    ///
    /// Extracts functions, classes, methods, and other definitions.
    /// Implemented in task P2-009.
    pub fn definition_processor(&self) -> Arc<dyn DefinitionProcessor + Send + Sync> {
        let mut guard = self.definition_processor.write().unwrap();
        if guard.is_none() {
            use crate::parsers::definition_processor::DefinitionProcessorImpl;

            *guard = Some(Arc::new(DefinitionProcessorImpl::new(
                Arc::clone(&self.ingestor),
                self.repo_path.clone(),
                self.project_name.clone(),
                Arc::clone(&self.function_registry),
                Arc::clone(&self.simple_name_lookup),
                Arc::clone(&self.module_qn_to_file_path),
                Arc::clone(&self.shared_import_registry),
            )));
        }
        Arc::clone(guard.as_ref().unwrap())
    }

    /// Get or create the import processor.
    ///
    /// Resolves import statements and module dependencies.
    /// Implemented in task P2-010.
    pub fn import_processor(&self) -> Arc<dyn ImportProcessor + Send + Sync> {
        let mut guard = self.import_processor.write().unwrap();
        if guard.is_none() {
            use crate::parsers::import_processor::ImportProcessorImpl;

            *guard = Some(Arc::new(ImportProcessorImpl::with_registry(
                Arc::clone(&self.ingestor),
                self.repo_path.clone(),
                self.project_name.clone(),
                Arc::clone(&self.shared_import_registry),
            )));
        }
        Arc::clone(guard.as_ref().unwrap())
    }

    /// Get or create the call processor.
    ///
    /// Resolves function calls and creates CALLS relationships.
    pub fn call_processor(&self) -> Arc<dyn CallProcessor + Send + Sync> {
        let mut guard = self.call_processor.write().unwrap();
        if guard.is_none() {
            use crate::parsers::call_processor::CallProcessorImpl;

            *guard = Some(Arc::new(CallProcessorImpl::with_defaults(
                Arc::clone(&self.ingestor),
                Arc::clone(&self.function_registry),
                self.repo_path.clone(),
                self.project_name.clone(),
            )));
        }
        Arc::clone(guard.as_ref().unwrap())
    }

    /// Get or create the type inference engine.
    ///
    /// Infers types for better call resolution.
    /// Implemented in task P2-013.
    pub fn type_inference_engine(&self) -> Arc<dyn TypeInferenceEngine + Send + Sync> {
        let mut guard = self.type_inference.write().unwrap();
        if guard.is_none() {
            use crate::parsers::type_inference_engine::TypeInferenceEngineImpl;

            // Class inheritance tracking - starts empty and is populated during processing
            // In future, we can share this from CallProcessorImpl
            let class_inheritance = Arc::new(RwLock::new(HashMap::new()));

            *guard = Some(Arc::new(TypeInferenceEngineImpl::new(
                None, // Import registry - can be added later
                class_inheritance,
            )));
        }
        Arc::clone(guard.as_ref().unwrap())
    }

    // ========================================================================
    // Processor Registration (For Testing)
    // ========================================================================

    /// Register a custom structure processor (for testing or DI).
    #[cfg(test)]
    pub fn register_structure_processor(&self, processor: Arc<dyn StructureProcessor + Send + Sync>) {
        let mut guard = self.structure_processor.write().unwrap();
        *guard = Some(processor);
    }

    /// Register a custom definition processor (for testing or DI).
    #[cfg(test)]
    pub fn register_definition_processor(&self, processor: Arc<dyn DefinitionProcessor + Send + Sync>) {
        let mut guard = self.definition_processor.write().unwrap();
        *guard = Some(processor);
    }

    /// Register a custom import processor (for testing or DI).
    #[cfg(test)]
    pub fn register_import_processor(&self, processor: Arc<dyn ImportProcessor + Send + Sync>) {
        let mut guard = self.import_processor.write().unwrap();
        *guard = Some(processor);
    }

    /// Register a custom call processor (for testing or DI).
    #[cfg(test)]
    pub fn register_call_processor(&self, processor: Arc<dyn CallProcessor + Send + Sync>) {
        let mut guard = self.call_processor.write().unwrap();
        *guard = Some(processor);
    }

    /// Register a custom type inference engine (for testing or DI).
    #[cfg(test)]
    pub fn register_type_inference_engine(&self, engine: Arc<dyn TypeInferenceEngine + Send + Sync>) {
        let mut guard = self.type_inference.write().unwrap();
        *guard = Some(engine);
    }
}

/// Mock ingestor for testing.
///
/// Stores nodes and relationships in memory for verification in tests.
#[cfg(test)]
pub struct MockIngestor {
    nodes: RwLock<Vec<(String, HashMap<String, String>)>>,
    relationships: RwLock<Vec<(String, String, String)>>,
}

#[cfg(test)]
impl MockIngestor {
    pub fn new() -> Self {
        Self {
            nodes: RwLock::new(Vec::new()),
            relationships: RwLock::new(Vec::new()),
        }
    }

    /// Get all nodes added to the ingestor.
    pub fn get_nodes(&self) -> Vec<(String, HashMap<String, String>)> {
        self.nodes.read().unwrap().clone()
    }

    /// Get all relationships added to the ingestor.
    pub fn get_relationships(&self) -> Vec<(String, String, String)> {
        self.relationships.read().unwrap().clone()
    }

    /// Clear all nodes and relationships.
    pub fn clear(&self) {
        self.nodes.write().unwrap().clear();
        self.relationships.write().unwrap().clear();
    }
}

#[cfg(test)]
impl GraphIngestor for MockIngestor {
    fn add_node(&self, node_type: &str, properties: HashMap<String, String>) {
        self.nodes
            .write()
            .unwrap()
            .push((node_type.to_string(), properties));
    }

    fn add_relationship(&self, from: &str, rel_type: &str, to: &str) {
        self.relationships
            .write()
            .unwrap()
            .push((from.to_string(), rel_type.to_string(), to.to_string()));
    }

    fn flush(&self) -> Result<(), String> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parsers::ast_cache::AstCache;

    fn create_test_factory() -> ProcessorFactory {
        let ingestor: SharedIngestor = Arc::new(MockIngestor::new());
        let repo_path = PathBuf::from("/test/repo");
        let project_name = "test_project".to_string();
        let ast_cache = Arc::new(AstCache::new());

        ProcessorFactory::new(ingestor, repo_path, project_name, ast_cache)
    }

    #[test]
    fn test_factory_creation() {
        let factory = create_test_factory();
        assert_eq!(factory.repo_path(), Path::new("/test/repo"));
        assert_eq!(factory.project_name(), "test_project");
    }

    #[test]
    fn test_shared_dependencies() {
        let factory = create_test_factory();

        // Function registry should be accessible
        {
            let registry = factory.function_registry();
            let mut guard = registry.write().unwrap();
            guard.register("test.func".to_string(), PathBuf::from("/test.py"));
        }

        // Should be visible from the same factory
        {
            let registry = factory.function_registry();
            let guard = registry.read().unwrap();
            assert!(guard.lookup("test.func").is_some());
        }
    }

    #[test]
    fn test_function_registry() {
        use crate::parsers::function_registry::FunctionRegistryTrie;

        let mut registry = FunctionRegistryTrie::new();

        registry.register("pkg.module.func".to_string(), PathBuf::from("/pkg/module.py"));
        registry.register("other.func2".to_string(), PathBuf::from("/other.py"));

        assert!(registry.lookup("pkg.module.func").is_some());
        assert!(registry.lookup("other.func2").is_some());
        assert!(registry.lookup("nonexistent").is_none());

        let names = registry.all_names();
        assert_eq!(names.len(), 2);
    }

    #[test]
    fn test_ingestor_usage() {
        let ingestor: SharedIngestor = Arc::new(MockIngestor::new());
        let mut props = HashMap::new();
        props.insert("name".to_string(), "test".to_string());

        ingestor.add_node("Function", props);
        ingestor.add_relationship("from", "CALLS", "to");
        assert!(ingestor.flush().is_ok());
    }

    #[test]
    fn test_structure_processor_integration() {
        use tempfile::TempDir;
        use std::fs;

        // Create a temporary directory with a package structure
        let temp_dir = TempDir::new().unwrap();
        let repo_path = temp_dir.path();

        // Create a Python package
        let pkg_path = repo_path.join("my_package");
        fs::create_dir(&pkg_path).unwrap();
        fs::write(pkg_path.join("__init__.py"), "").unwrap();

        // Create factory
        let ingestor: SharedIngestor = Arc::new(MockIngestor::new());
        let ast_cache = Arc::new(AstCache::new());
        let factory = ProcessorFactory::new(
            ingestor,
            repo_path.to_path_buf(),
            "test_project".to_string(),
            ast_cache,
        );

        // Get structure processor (should be lazily created)
        let processor = factory.structure_processor();

        // Process the structure
        let result = processor.process_structure(repo_path).unwrap();

        // Should have found at least the package
        assert!(result.entities_count > 0);
    }
}
