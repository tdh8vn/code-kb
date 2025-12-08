//! GraphUpdater - Main orchestrator for code indexing.
//!
//! This module provides the `GraphUpdater` which coordinates the multi-pass
//! parsing and indexing pipeline for building code knowledge graphs.
//!
//! # Architecture
//!
//! GraphUpdater orchestrates a 5-pass algorithm:
//!
//! 1. **Pass 1: Structure Identification**
//!    - Walks directory tree
//!    - Creates Project, Package, Folder, File nodes
//!    - Creates CONTAINS_PACKAGE, CONTAINS_FOLDER relationships
//!
//! 2. **Pass 2: Definition Extraction & AST Caching**
//!    - Parses each source file with Tree-sitter
//!    - Extracts functions, classes, methods
//!    - Creates Module nodes, DEFINES, DEFINES_METHOD, INHERITS relationships
//!    - Caches ASTs for use in Pass 3/4
//!    - Populates FunctionRegistryTrie
//!
//! 3. **Pass 3: Import Resolution**
//!    - Uses cached ASTs from Pass 2
//!    - Resolves import statements
//!    - Creates IMPORTS and DEPENDS_ON_EXTERNAL relationships
//!
//! 4. **Pass 4: Call Resolution**
//!    - Uses cached ASTs from Pass 2
//!    - Resolves function/method calls
//!    - Creates CALLS relationships
//!
//! 5. **Flush & Finalize**
//!    - Flushes all buffered data to FalkorDB
//!    - Reports statistics
//!
//! # Example
//!
//! ```rust,ignore
//! use code_graph_rag::indexing::{GraphUpdater, GraphUpdaterConfig};
//! use code_graph_rag::db::FalkorDBClient;
//!
//! let client = FalkorDBClient::new("redis://localhost:6379")?;
//! let config = GraphUpdaterConfig::default();
//! let updater = GraphUpdater::new(client, "/path/to/repo", "my_project", config)?;
//!
//! let result = updater.run()?;
//! println!("Indexed {} files, {} entities", result.files_processed, result.entities_count);
//! ```

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;

use log::{debug, error, info, warn};
use walkdir::WalkDir;

use crate::db::graph_schema::NodeType;
use crate::db::FalkorDBClient;
use crate::parsers::ast_cache::{AstCache, SharedAstCache};
use crate::parsers::factory::{ProcessorFactory, SharedIngestor};
use crate::parsers::incremental_parser::{IncrementalParser, SharedIncrementalParser};
use crate::parsers::language_config::Language;
use crate::parsers::parser_pool::ParserPool;

use super::affected_scope::{AffectedScope, AffectedScopeAnalyzer, FileChangeAnalysis};
use super::error::{IndexingError, IndexingResult};
use super::ingestor::{FalkorDBIngestor, IngestorConfig};
use super::property_value::PropertyValue;

// ============================================================================
// Progress Callback
// ============================================================================

/// Progress callback type for real-time progress updates.
///
/// Called during file processing with (current_file_index, total_files, current_file_path).
/// The callback should return quickly to avoid slowing down processing.
pub type ProgressCallback = Box<dyn Fn(usize, usize, &Path) + Send + Sync>;

// ============================================================================
// Configuration
// ============================================================================

/// Configuration for the GraphUpdater.
#[derive(Debug, Clone)]
pub struct GraphUpdaterConfig {
    /// Batch size for graph writes (default: 1000)
    pub batch_size: usize,

    /// Maximum AST cache entries (default: 1000)
    pub max_cache_entries: usize,

    /// Maximum AST cache memory in MB (default: 500)
    pub max_cache_memory_mb: usize,

    /// Whether to skip hidden files/directories (default: true)
    pub skip_hidden: bool,

    /// File patterns to ignore (e.g., "node_modules", "__pycache__")
    pub ignore_patterns: Vec<String>,

    /// Whether to process call relationships (default: true)
    pub process_calls: bool,

    /// Whether to use parallel processing for file parsing (default: true)
    pub parallel_processing: bool,

    /// Number of threads for parallel processing (0 = auto based on CPU cores)
    pub num_threads: usize,
}

impl Default for GraphUpdaterConfig {
    fn default() -> Self {
        Self {
            batch_size: 1000,
            max_cache_entries: 1000,
            max_cache_memory_mb: 500,
            skip_hidden: true,
            ignore_patterns: vec![
                "node_modules".to_string(),
                "__pycache__".to_string(),
                ".git".to_string(),
                ".svn".to_string(),
                ".hg".to_string(),
                "target".to_string(),
                "dist".to_string(),
                "build".to_string(),
                ".idea".to_string(),
                ".vscode".to_string(),
                "venv".to_string(),
                ".venv".to_string(),
                "vendor".to_string(),
            ],
            process_calls: true,
            parallel_processing: true,
            num_threads: 0, // Auto-detect based on CPU cores
        }
    }
}

impl GraphUpdaterConfig {
    /// Create config from environment variables.
    pub fn from_env() -> Self {
        let batch_size = std::env::var("FALKORDB_BATCH_SIZE")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(1000);

        Self {
            batch_size,
            ..Default::default()
        }
    }
}

// ============================================================================
// Progress Tracking
// ============================================================================

/// Progress event for tracking indexing status.
#[derive(Debug, Clone)]
pub enum IndexingProgress {
    /// Pass 1: Structure identification started
    StructureStarted,
    /// Pass 1: Structure identification complete
    StructureComplete {
        packages: usize,
        folders: usize,
        files: usize,
    },

    /// Pass 2: Definition extraction started
    DefinitionsStarted { total_files: usize },
    /// Pass 2: Single file processed
    FileProcessed {
        file_path: PathBuf,
        entities: usize,
        current: usize,
        total: usize,
    },
    /// Pass 2: Definition extraction complete
    DefinitionsComplete {
        modules: usize,
        functions: usize,
        classes: usize,
        methods: usize,
    },

    /// Pass 3: Call resolution started
    CallsStarted,
    /// Pass 3: Call resolution complete
    CallsComplete { relationships: usize },

    /// All processing complete
    Complete { stats: IndexingStats },

    /// Error occurred (non-fatal)
    Warning { message: String, file: Option<PathBuf> },
}

/// Statistics from a complete indexing run.
#[derive(Debug, Clone, Default)]
pub struct IndexingStats {
    /// Total files processed
    pub files_processed: usize,
    /// Total entities created (modules, classes, functions, etc.)
    pub entities_count: usize,
    /// Total relationships created
    pub relationships_count: usize,
    /// Time spent in Pass 1 (structure) in milliseconds
    pub structure_time_ms: u64,
    /// Time spent in Pass 2 (definitions) in milliseconds
    pub definitions_time_ms: u64,
    /// Time spent in Pass 3 (calls) in milliseconds
    pub calls_time_ms: u64,
    /// Total time in milliseconds
    pub total_time_ms: u64,
    /// Number of warnings/errors encountered
    pub warning_count: usize,
    /// Files that failed to process
    pub failed_files: Vec<PathBuf>,
}

/// Result from a complete indexing run.
#[derive(Debug)]
pub struct IndexingRunResult {
    /// Statistics from the run
    pub stats: IndexingStats,
    /// Warnings collected during processing
    pub warnings: Vec<String>,
}

// ============================================================================
// Smart Update Result (REQ-4)
// ============================================================================

/// Result of a smart file update operation.
///
/// Returned by `GraphUpdater::smart_update_file` to indicate the scope
/// of the change and the cost of the update.
#[derive(Debug)]
pub struct SmartUpdateResult {
    /// The detected scope of the change
    pub scope: AffectedScope,
    /// Update cost category (O(1), O(F), O(N))
    pub cost_category: &'static str,
    /// Whether callers need to be re-indexed
    pub callers_reindexed: bool,
    /// Number of entities updated
    pub entities_updated: usize,
    /// Number of relationships updated
    pub relationships_updated: usize,
    /// Processing time in microseconds
    pub update_time_us: u64,
}

// ============================================================================
// GraphUpdater
// ============================================================================

/// Main orchestrator for code indexing.
///
/// Coordinates the multi-pass parsing and indexing pipeline.
pub struct GraphUpdater {
    /// FalkorDB ingestor for batched writes
    ingestor: Arc<FalkorDBIngestor>,
    /// Processor factory with all processors
    factory: ProcessorFactory,
    /// Repository path
    repo_path: PathBuf,
    /// Project name
    project_name: String,
    /// Configuration
    config: GraphUpdaterConfig,
    /// AST cache (shared with processors)
    ast_cache: SharedAstCache,
    /// Parser pool for Tree-sitter
    parser_pool: ParserPool,
    /// Scope analyzer for smart updates (REQ-4)
    scope_analyzer: AffectedScopeAnalyzer,
    /// Incremental parser for fast re-parsing (REQ-2)
    incremental_parser: SharedIncrementalParser,
    /// Collected warnings
    warnings: Vec<String>,
    /// Optional progress callback for real-time updates
    progress_callback: Option<ProgressCallback>,
}

impl GraphUpdater {
    /// Create a new GraphUpdater for a project.
    ///
    /// # Arguments
    ///
    /// * `client` - FalkorDB client
    /// * `repo_path` - Path to the repository root
    /// * `project_name` - Name of the project (used for graph name)
    /// * `config` - Configuration options
    pub fn new(
        client: FalkorDBClient,
        repo_path: impl AsRef<Path>,
        project_name: impl Into<String>,
        config: GraphUpdaterConfig,
    ) -> IndexingResult<Self> {
        let repo_path = repo_path.as_ref().to_path_buf();
        let project_name = project_name.into();

        info!(
            "Creating GraphUpdater for project '{}' at {:?}",
            project_name, repo_path
        );

        // Create ingestor for this project
        let ingestor_config = IngestorConfig {
            batch_size: config.batch_size,
            ..Default::default()
        };
        let ingestor = Arc::new(FalkorDBIngestor::for_project(
            client,
            &project_name,
            ingestor_config,
        ));

        // Create shared AST cache
        let ast_cache = Arc::new(AstCache::new());

        // Create processor factory
        let factory = ProcessorFactory::new(
            ingestor.clone() as SharedIngestor,
            repo_path.clone(),
            project_name.clone(),
            ast_cache.clone(),
        );

        // Create parser pool
        let parser_pool = ParserPool::new();

        // Create scope analyzer for smart updates (REQ-4)
        let scope_analyzer = AffectedScopeAnalyzer::new();

        // Create incremental parser for fast re-parsing (REQ-2)
        let incremental_parser = Arc::new(IncrementalParser::with_parser_pool(parser_pool.clone()));

        Ok(Self {
            ingestor,
            factory,
            repo_path,
            project_name,
            config,
            ast_cache,
            parser_pool,
            scope_analyzer,
            incremental_parser,
            warnings: Vec::new(),
            progress_callback: None,
        })
    }

    /// Set a progress callback for real-time updates during file processing.
    ///
    /// The callback receives (current_file_index, total_files, current_file_path)
    /// and is called after each file is processed.
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// updater.set_progress_callback(Box::new(|current, total, path| {
    ///     println!("Processing {}/{}: {:?}", current, total, path);
    /// }));
    /// ```
    pub fn set_progress_callback(&mut self, callback: ProgressCallback) {
        self.progress_callback = Some(callback);
    }

    /// Run the complete indexing pipeline.
    ///
    /// Executes all passes in sequence:
    /// 1. Structure identification
    /// 2. Definition extraction with AST caching
    /// 3. Call resolution
    /// 4. Flush to database
    pub fn run(&mut self) -> IndexingResult<IndexingRunResult> {
        let start_time = Instant::now();
        let mut stats = IndexingStats::default();

        info!("Starting indexing pipeline for project '{}'", self.project_name);

        // Initialize graph with indexes
        self.ingestor.initialize_graph()?;

        // Create project node
        self.create_project_node()?;

        // Pass 1: Structure identification
        info!("--- Pass 1: Structure Identification ---");
        let pass1_start = Instant::now();
        let structure_result = self.pass1_structure()?;
        stats.structure_time_ms = pass1_start.elapsed().as_millis() as u64;
        info!(
            "Pass 1 complete: {} packages, {} folders, {} files in {}ms",
            structure_result.packages,
            structure_result.folders,
            structure_result.files,
            stats.structure_time_ms
        );

        // Pass 1.5: Pre-extract imports (for type resolution in Pass 2)
        // This populates the SharedImportRegistry BEFORE definition extraction,
        // allowing DefinitionProcessor to resolve type names to FQNs when creating
        // USES_TYPE and DEPENDS_ON relationships.
        info!("--- Pass 1.5: Pre-extract Imports ---");
        let pass1_5_start = Instant::now();
        let preextract_result = self.pass1_5_preextract_imports()?;
        let pass1_5_time_ms = pass1_5_start.elapsed().as_millis() as u64;
        info!(
            "Pass 1.5 complete: {} files processed for imports in {}ms",
            preextract_result.files_processed,
            pass1_5_time_ms
        );

        // Pass 2: Definition extraction with AST caching
        info!("--- Pass 2: Definition Extraction ---");
        let pass2_start = Instant::now();
        let definition_result = self.pass2_definitions()?;
        stats.definitions_time_ms = pass2_start.elapsed().as_millis() as u64;
        stats.files_processed = definition_result.files_processed;
        stats.entities_count = definition_result.entities_count;
        info!(
            "Pass 2 complete: {} files, {} entities in {}ms",
            definition_result.files_processed,
            definition_result.entities_count,
            stats.definitions_time_ms
        );

        // Pass 2.5: Flush pending type relationships
        // Now that SimpleNameLookup is fully populated, we can resolve type names
        // to FQNs and create USES_TYPE/DEPENDS_ON relationships correctly.
        let definition_processor = self.factory.definition_processor();
        let type_relationships_count = definition_processor.flush_type_relationships();
        if type_relationships_count > 0 {
            info!(
                "Created {} USES_TYPE/DEPENDS_ON relationships with resolved types",
                type_relationships_count
            );
        }

        // Post-Pass 2: Resolve external packages
        // Create ExternalPackage nodes for types referenced in USES_TYPE, DEPENDS_ON, INHERITS
        // that are not defined in the codebase (e.g., SessionFactory, List, etc.)
        let external_packages_count = definition_processor.resolve_external_packages();
        if external_packages_count > 0 {
            info!(
                "Created {} ExternalPackage nodes for referenced external types",
                external_packages_count
            );
        }

        // Pass 3: Import resolution (creates IMPORTS and DEPENDS_ON_EXTERNAL edges)
        info!("--- Pass 3: Import Resolution ---");
        let pass3_start = Instant::now();
        let import_result = self.pass3_imports()?;
        let imports_time_ms = pass3_start.elapsed().as_millis() as u64;
        info!(
            "Pass 3 complete: {} import relationships in {}ms",
            import_result.relationships_count, imports_time_ms
        );

        // Pass 4: Call resolution (using cached ASTs)
        if self.config.process_calls {
            info!("--- Pass 4: Call Resolution ---");
            let pass4_start = Instant::now();
            let call_result = self.pass4_calls()?;
            stats.calls_time_ms = pass4_start.elapsed().as_millis() as u64;
            stats.relationships_count = call_result.relationships_count + import_result.relationships_count;
            info!(
                "Pass 4 complete: {} call relationships in {}ms",
                call_result.relationships_count, stats.calls_time_ms
            );
        } else {
            stats.relationships_count = import_result.relationships_count;
        }

        // Flush all buffered data
        info!("--- Flushing to database ---");
        self.ingestor.flush_all()?;

        // Finalize stats
        stats.total_time_ms = start_time.elapsed().as_millis() as u64;
        stats.warning_count = self.warnings.len();

        let ingestor_stats = self.ingestor.stats();
        info!(
            "Indexing complete: {} nodes, {} relationships flushed in {}ms",
            ingestor_stats.nodes_flushed,
            ingestor_stats.relationships_flushed,
            stats.total_time_ms
        );

        Ok(IndexingRunResult {
            stats,
            warnings: std::mem::take(&mut self.warnings),
        })
    }

    /// Create the project root node.
    fn create_project_node(&self) -> IndexingResult<()> {
        use std::collections::HashMap;

        let mut props: HashMap<String, PropertyValue> = HashMap::new();
        props.insert("qualified_name".to_string(), PropertyValue::String(self.project_name.clone()));
        props.insert("name".to_string(), PropertyValue::String(self.project_name.clone()));
        props.insert("path".to_string(), PropertyValue::String(self.repo_path.display().to_string()));
        props.insert(
            "indexed_at".to_string(),
            PropertyValue::Integer(chrono::Utc::now().timestamp()),
        );

        self.ingestor.add_node_typed(NodeType::Project, props)?;
        Ok(())
    }

    // ========================================================================
    // Pass 1: Structure Identification
    // ========================================================================

    /// Pass 1: Identify project structure (packages, folders, files).
    fn pass1_structure(&mut self) -> IndexingResult<StructureResult> {
        let processor = self.factory.structure_processor();

        match processor.process_structure(&self.repo_path) {
            Ok(result) => {
                // Collect warnings
                for warning in &result.warnings {
                    self.warnings.push(warning.clone());
                }

                // Extract counts from metadata
                Ok(StructureResult {
                    packages: result.metadata.packages_count,
                    folders: result.metadata.folders_count,
                    files: result.metadata.files_count,
                })
            }
            Err(e) => {
                error!("Structure processing failed: {}", e);
                Err(IndexingError::query_error(format!("Structure processing failed: {}", e)))
            }
        }
    }

    // ========================================================================
    // Pass 1.5: Pre-extract Imports
    // ========================================================================

    /// Pass 1.5: Pre-extract imports for type resolution.
    ///
    /// This pass populates the SharedImportRegistry BEFORE definition extraction.
    /// This allows DefinitionProcessor to resolve type names (e.g., "Cart", "cartDao")
    /// to fully qualified names (e.g., "com.example.models.Cart") when creating
    /// USES_TYPE and DEPENDS_ON relationships.
    ///
    /// Note: This does NOT create IMPORTS relationships - that's still done in Pass 3.
    fn pass1_5_preextract_imports(&mut self) -> IndexingResult<PreextractResult> {
        let source_files = self.collect_source_files();
        let total_files = source_files.len();
        let mut files_processed = 0;

        let processor = self.factory.import_processor();

        for file_path in &source_files {
            // Read file
            let source = match std::fs::read(file_path) {
                Ok(s) => s,
                Err(e) => {
                    warn!("Failed to read file for import pre-extraction {:?}: {}", file_path, e);
                    continue;
                }
            };

            // Detect language
            let language = match Language::from_path(file_path) {
                Some(lang) => lang,
                None => continue,
            };

            // Parse with Tree-sitter
            let tree = match self.parser_pool.parse(language, &source) {
                Ok(t) => t,
                Err(e) => {
                    warn!("Parse failed for import pre-extraction {:?}: {}", file_path, e);
                    continue;
                }
            };

            // Extract and register imports (no relationships created)
            match processor.extract_and_register_imports(file_path, &tree, &source, language) {
                Ok(()) => {
                    files_processed += 1;
                }
                Err(e) => {
                    warn!("Import pre-extraction failed for {:?}: {}", file_path, e);
                    self.warnings.push(format!("Import pre-extraction failed for {:?}: {}", file_path, e));
                }
            }
        }

        debug!("Pre-extracted imports from {} of {} files", files_processed, total_files);
        Ok(PreextractResult { files_processed })
    }

    // ========================================================================
    // Pass 2: Definition Extraction
    // ========================================================================

    /// Pass 2: Extract definitions and cache ASTs.
    ///
    /// Uses parallel processing when enabled for 5-10x speedup on multi-core systems.
    fn pass2_definitions(&mut self) -> IndexingResult<DefinitionResult> {
        let source_files = self.collect_source_files();
        let total_files = source_files.len();

        info!("Processing {} source files", total_files);

        if self.config.parallel_processing && total_files > 10 {
            // Use parallel processing for larger file sets
            self.pass2_definitions_parallel(source_files)
        } else {
            // Use sequential processing for small file sets or when disabled
            self.pass2_definitions_sequential(source_files)
        }
    }

    /// Sequential definition extraction (original implementation).
    fn pass2_definitions_sequential(&mut self, source_files: Vec<PathBuf>) -> IndexingResult<DefinitionResult> {
        let total_files = source_files.len();
        let mut files_processed = 0;
        let mut entities_count = 0;

        for (idx, file_path) in source_files.iter().enumerate() {
            // Call progress callback if set
            if let Some(ref callback) = self.progress_callback {
                callback(idx + 1, total_files, file_path);
            }

            match self.process_file_definitions(file_path) {
                Ok(count) => {
                    files_processed += 1;
                    entities_count += count;

                    if (idx + 1) % 100 == 0 {
                        debug!("Processed {}/{} files...", idx + 1, total_files);
                    }
                }
                Err(e) => {
                    warn!("Failed to process {:?}: {}", file_path, e);
                    self.warnings.push(format!("Failed to process {:?}: {}", file_path, e));
                }
            }
        }

        Ok(DefinitionResult {
            files_processed,
            entities_count,
        })
    }

    /// Parallel definition extraction using Rayon.
    ///
    /// Provides 5-10x speedup on multi-core systems (REQ-1).
    fn pass2_definitions_parallel(&mut self, source_files: Vec<PathBuf>) -> IndexingResult<DefinitionResult> {
        use crate::parsers::parallel_processor::{ParallelConfig, ParallelFileProcessor};

        let parallel_config = ParallelConfig {
            num_threads: self.config.num_threads,
            chunk_size: 50,
            continue_on_error: true,
            progress_interval: 100,
        };

        let processor = ParallelFileProcessor::from_factory(&self.factory, parallel_config);
        let result = processor.process_files_parallel(source_files);

        // Collect warnings from parallel processing
        for warning in result.warnings {
            self.warnings.push(warning);
        }

        info!(
            "Parallel processing complete: {} files, {} entities, {} failed",
            result.files_processed,
            result.entities_count,
            result.files_failed
        );

        Ok(DefinitionResult {
            files_processed: result.files_processed,
            entities_count: result.entities_count,
        })
    }

    /// Process a single file for definitions.
    fn process_file_definitions(&mut self, file_path: &Path) -> IndexingResult<usize> {
        // Read file
        let source = std::fs::read(file_path)
            .map_err(|e| IndexingError::query_error(format!("Failed to read file: {}", e)))?;

        // Detect language
        let language = match Language::from_path(file_path) {
            Some(lang) => lang,
            None => return Ok(0), // Skip unsupported files
        };

        // Parse with Tree-sitter
        let tree = self.parser_pool.parse(language, &source)
            .map_err(|e| IndexingError::query_error(format!("Parse failed: {}", e)))?;

        // Process definitions
        let processor = self.factory.definition_processor();
        let result = processor.process_file(file_path, &tree, &source, language)
            .map_err(|e| IndexingError::query_error(format!("Definition processing failed: {}", e)))?;

        // Cache AST for Pass 3
        self.ast_cache.insert(
            file_path.to_path_buf(),
            tree,
            language,
            source,
        );

        // Collect warnings
        for warning in &result.warnings {
            self.warnings.push(warning.clone());
        }

        Ok(result.entities_count)
    }

    /// Collect all source files to process.
    fn collect_source_files(&self) -> Vec<PathBuf> {
        let mut files = Vec::new();
        let ignore_set: HashSet<&str> = self.config.ignore_patterns.iter().map(|s| s.as_str()).collect();

        for entry in WalkDir::new(&self.repo_path)
            .follow_links(false)
            .into_iter()
            .filter_map(|e| e.ok())
        {
            let path = entry.path();

            // Skip directories
            if path.is_dir() {
                continue;
            }

            // Skip hidden files if configured
            if self.config.skip_hidden {
                if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                    if name.starts_with('.') {
                        continue;
                    }
                }
            }

            // Skip ignored patterns
            let should_skip = path.ancestors().any(|ancestor| {
                if let Some(name) = ancestor.file_name().and_then(|n| n.to_str()) {
                    ignore_set.contains(name)
                } else {
                    false
                }
            });

            if should_skip {
                continue;
            }

            // Only include supported source files
            if Language::from_path(path).is_some() {
                files.push(path.to_path_buf());
            }
        }

        files
    }

    // ========================================================================
    // Pass 3: Import Resolution
    // ========================================================================

    /// Pass 3: Resolve imports and create IMPORTS/DEPENDS_ON_EXTERNAL relationships.
    fn pass3_imports(&mut self) -> IndexingResult<ImportResult> {
        let mut relationships_count = 0;

        // Get all cached files
        let cached_files = self.collect_source_files();

        let processor = self.factory.import_processor();

        for file_path in &cached_files {
            // Get cached AST
            if let Some((tree, language, source)) = self.ast_cache.get_tree_and_source(file_path) {
                match processor.process_imports(file_path, &tree, &source, language) {
                    Ok(result) => {
                        relationships_count += result.relationships_count;

                        // Collect warnings
                        for warning in &result.warnings {
                            self.warnings.push(warning.clone());
                        }
                    }
                    Err(e) => {
                        warn!("Import processing failed for {:?}: {}", file_path, e);
                        self.warnings.push(format!("Import processing failed for {:?}: {}", file_path, e));
                    }
                }
            }
        }

        Ok(ImportResult { relationships_count })
    }

    // ========================================================================
    // Pass 4: Call Resolution
    // ========================================================================

    /// Pass 4: Resolve function calls using cached ASTs.
    fn pass4_calls(&mut self) -> IndexingResult<CallResult> {
        let mut relationships_count = 0;

        // Get all cached files
        let cached_files: Vec<PathBuf> = {
            // We need to iterate over cached items
            // For now, use the collected source files
            self.collect_source_files()
        };

        let processor = self.factory.call_processor();

        for file_path in &cached_files {
            // Get cached AST
            if let Some((tree, language, source)) = self.ast_cache.get_tree_and_source(file_path) {
                match processor.process_calls(file_path, &tree, &source, language) {
                    Ok(result) => {
                        relationships_count += result.relationships_count;

                        // Collect warnings
                        for warning in &result.warnings {
                            self.warnings.push(warning.clone());
                        }
                    }
                    Err(e) => {
                        warn!("Call processing failed for {:?}: {}", file_path, e);
                        self.warnings.push(format!("Call processing failed for {:?}: {}", file_path, e));
                    }
                }
            }
        }

        Ok(CallResult { relationships_count })
    }

    // ========================================================================
    // File Update Support
    // ========================================================================

    /// Remove a file from the index state.
    ///
    /// This cleans up all state associated with a file, preparing for re-indexing.
    /// Useful for real-time updates when files change.
    ///
    /// Removes:
    /// - AST from cache
    /// - Functions/classes from registry
    /// - Module node and all child entities from graph database
    /// - All CALLS relationships involving entities in this file
    /// - File node from graph database
    pub fn remove_file_from_state(&mut self, file_path: &Path) -> IndexingResult<()> {
        info!("Removing file from state: {:?}", file_path);

        // Remove from AST cache
        self.ast_cache.remove(file_path);

        // Calculate module qualified name
        let module_qn = self.calculate_module_qn(file_path);

        // Remove from function registry
        let registry = self.factory.function_registry();
        if let Ok(mut guard) = registry.write() {
            guard.remove_by_prefix(&module_qn);
        }

        // Remove from graph database:
        // 1. Delete all nodes and relationships with this module prefix
        //    (Module, Functions, Classes, Methods, and their relationships)
        self.ingestor.delete_by_qualified_name_prefix(&module_qn)?;

        // 2. Delete the File node
        let file_path_str = file_path.display().to_string();
        self.ingestor.delete_file_by_path(&file_path_str)?;

        info!("Successfully removed file from state: {:?}", file_path);
        Ok(())
    }

    // ========================================================================
    // Smart Update Support (REQ-4)
    // ========================================================================

    /// Smart file update using AffectedScopeAnalyzer (REQ-4).
    ///
    /// This method analyzes the change between old and new source to determine
    /// the minimal update scope:
    ///
    /// - **LocalOnly** (O(1)): Only function body changed, signature unchanged.
    ///   Just update the function node's properties.
    ///
    /// - **FileLevel** (O(F)): Functions added or removed.
    ///   Re-process the entire file but don't recalculate all callers.
    ///
    /// - **ApiChanged** (O(N)): Function signature changed.
    ///   Need to recalculate CALLS relationships for affected functions.
    ///
    /// # Arguments
    ///
    /// * `file_path` - Path to the changed file
    /// * `old_source` - Previous source code (None if new file)
    /// * `new_source` - New source code (None if deleted)
    ///
    /// # Returns
    ///
    /// Result containing update statistics and scope information.
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// // File was modified
    /// let old_source = std::fs::read(&file_path)?;
    /// // ... file is modified externally ...
    /// let new_source = std::fs::read(&file_path)?;
    ///
    /// let result = updater.smart_update_file(
    ///     &file_path,
    ///     Some(&old_source),
    ///     Some(&new_source),
    /// )?;
    ///
    /// println!("Update cost: {}", result.cost_category);
    /// ```
    pub fn smart_update_file(
        &mut self,
        file_path: &Path,
        old_source: Option<&[u8]>,
        new_source: Option<&[u8]>,
    ) -> IndexingResult<SmartUpdateResult> {
        let start = std::time::Instant::now();

        // Detect language
        let language = match Language::from_path(file_path) {
            Some(lang) => lang,
            None => {
                return Ok(SmartUpdateResult {
                    scope: AffectedScope::NoChange,
                    cost_category: "O(0)",
                    callers_reindexed: false,
                    entities_updated: 0,
                    relationships_updated: 0,
                    update_time_us: start.elapsed().as_micros() as u64,
                });
            }
        };

        // Analyze the change
        let analysis = self.scope_analyzer.analyze_file_change(old_source, new_source, language);

        info!(
            "Smart update for {:?}: scope={:?}, cost={}",
            file_path,
            analysis.affected_scope,
            analysis.affected_scope.cost_category()
        );

        let mut entities_updated = 0;
        let mut relationships_updated = 0;
        let callers_reindexed;

        match &analysis.affected_scope {
            AffectedScope::NoChange => {
                // Nothing to do
                callers_reindexed = false;
            }

            AffectedScope::LocalOnly { modified_functions } => {
                // O(1): Just update function body properties
                // Use incremental parsing (REQ-2) for 30-100x speedup
                callers_reindexed = false;

                if let Some(new_src) = new_source {
                    // Re-process with incremental parsing for speed
                    self.reprocess_file_definitions_incremental(
                        file_path,
                        old_source,
                        new_src,
                        language,
                    )?;
                    entities_updated = modified_functions.len();
                }
            }

            AffectedScope::FileLevel { added, removed } => {
                // O(F): Re-process the entire file
                // Use incremental parsing (REQ-2) for faster re-parse
                callers_reindexed = false;

                // Remove old entities if any functions were removed
                if !removed.is_empty() {
                    self.remove_file_from_state(file_path)?;
                }

                // Re-process with incremental parsing
                if let Some(new_src) = new_source {
                    self.reprocess_file_definitions_incremental(
                        file_path,
                        old_source,
                        new_src,
                        language,
                    )?;
                    entities_updated = added.len() + removed.len();
                }
            }

            AffectedScope::ApiChanged { changed_signatures } => {
                // O(N): Need to recalculate CALLS relationships
                // Still use incremental parsing (REQ-2) for the parse step
                callers_reindexed = true;

                // Remove old file state
                self.remove_file_from_state(file_path)?;

                // Re-process with incremental parsing
                if let Some(new_src) = new_source {
                    self.reprocess_file_definitions_incremental(
                        file_path,
                        old_source,
                        new_src,
                        language,
                    )?;
                    entities_updated = changed_signatures.len();

                    // Recalculate CALLS relationships for the entire project
                    // This is the expensive part - O(N)
                    if self.config.process_calls {
                        let call_result = self.pass4_calls()?;
                        relationships_updated = call_result.relationships_count;
                    }
                }
            }
        }

        // Flush any buffered writes
        self.ingestor.flush_all()?;

        // Get cost category before moving scope
        let cost_category = analysis.affected_scope.cost_category();

        Ok(SmartUpdateResult {
            scope: analysis.affected_scope,
            cost_category,
            callers_reindexed,
            entities_updated,
            relationships_updated,
            update_time_us: start.elapsed().as_micros() as u64,
        })
    }

    /// Analyze a file change without applying updates.
    ///
    /// Useful for previewing the impact of a change before committing it.
    pub fn analyze_file_change(
        &self,
        file_path: &Path,
        old_source: Option<&[u8]>,
        new_source: Option<&[u8]>,
    ) -> FileChangeAnalysis {
        let language = Language::from_path(file_path).unwrap_or(Language::Python);
        self.scope_analyzer.analyze_file_change(old_source, new_source, language)
    }

    /// Re-process a file's definitions without full indexing.
    fn reprocess_file_definitions(
        &mut self,
        file_path: &Path,
        source: &[u8],
        language: Language,
    ) -> IndexingResult<usize> {
        // Use incremental parsing (REQ-2) for faster updates
        // This automatically uses cached tree if available
        let tree = self.incremental_parser
            .parse_or_update_auto(file_path, source, language)
            .map_err(|e| IndexingError::query_error(format!("Parse failed: {}", e)))?;

        // Process definitions
        let processor = self.factory.definition_processor();
        let result = processor.process_file(file_path, &tree, source, language)
            .map_err(|e| IndexingError::query_error(format!("Definition processing failed: {}", e)))?;

        // Update AST cache (for compatibility with other parts of the system)
        self.ast_cache.insert(
            file_path.to_path_buf(),
            tree,
            language,
            source.to_vec(),
        );

        Ok(result.entities_count)
    }

    /// Reprocess file definitions with incremental parsing using old source.
    ///
    /// This method explicitly provides the old source for optimal incremental
    /// parsing performance (REQ-2: <100ms updates).
    fn reprocess_file_definitions_incremental(
        &mut self,
        file_path: &Path,
        old_source: Option<&[u8]>,
        new_source: &[u8],
        language: Language,
    ) -> IndexingResult<usize> {
        // Use incremental parsing (REQ-2) with explicit old source
        let tree = self.incremental_parser
            .parse_or_update(file_path, old_source, new_source, language)
            .map_err(|e| IndexingError::query_error(format!("Incremental parse failed: {}", e)))?;

        // Log incremental parsing stats
        let stats = self.incremental_parser.stats();
        debug!(
            "Incremental parse stats: {} full, {} incremental, {:.1}% incremental ratio",
            stats.full_parses,
            stats.incremental_updates,
            stats.incremental_ratio() * 100.0
        );

        // Process definitions
        let processor = self.factory.definition_processor();
        let result = processor.process_file(file_path, &tree, new_source, language)
            .map_err(|e| IndexingError::query_error(format!("Definition processing failed: {}", e)))?;

        // Update AST cache
        self.ast_cache.insert(
            file_path.to_path_buf(),
            tree,
            language,
            new_source.to_vec(),
        );

        Ok(result.entities_count)
    }

    /// Calculate the module qualified name for a file.
    fn calculate_module_qn(&self, file_path: &Path) -> String {
        // Get relative path from repo root
        let relative = file_path
            .strip_prefix(&self.repo_path)
            .unwrap_or(file_path);

        // Convert to module path
        let mut parts: Vec<&str> = Vec::new();
        parts.push(&self.project_name);

        for component in relative.components() {
            if let std::path::Component::Normal(name) = component {
                if let Some(name_str) = name.to_str() {
                    // Remove file extension for the last component
                    if file_path.is_file() && component == relative.components().last().unwrap() {
                        if let Some(stem) = Path::new(name_str).file_stem().and_then(|s| s.to_str()) {
                            // Skip __init__.py, mod.rs, index.js - they represent the parent
                            if stem != "__init__" && stem != "mod" && stem != "index" {
                                parts.push(stem);
                            }
                        }
                    } else {
                        parts.push(name_str);
                    }
                }
            }
        }

        parts.join(".")
    }

    /// Get the project name.
    pub fn project_name(&self) -> &str {
        &self.project_name
    }

    /// Get the repository path.
    pub fn repo_path(&self) -> &Path {
        &self.repo_path
    }

    /// Get current indexing statistics.
    pub fn ingestor_stats(&self) -> super::ingestor::IngestorStats {
        self.ingestor.stats()
    }
}

// ============================================================================
// Internal Result Types
// ============================================================================

struct StructureResult {
    packages: usize,
    folders: usize,
    files: usize,
}

struct PreextractResult {
    files_processed: usize,
}

struct DefinitionResult {
    files_processed: usize,
    entities_count: usize,
}

struct CallResult {
    relationships_count: usize,
}

struct ImportResult {
    relationships_count: usize,
}

// ============================================================================
// Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;
    use std::fs;

    fn create_test_repo() -> TempDir {
        let temp_dir = TempDir::new().unwrap();
        let root = temp_dir.path();

        // Create a Python package
        let pkg_dir = root.join("my_package");
        fs::create_dir(&pkg_dir).unwrap();
        fs::write(pkg_dir.join("__init__.py"), "").unwrap();
        fs::write(
            pkg_dir.join("module.py"),
            r#"
def hello():
    print("Hello")

class Greeter:
    def greet(self, name):
        return f"Hello, {name}"
"#,
        ).unwrap();

        // Create a subfolder
        let sub_dir = pkg_dir.join("utils");
        fs::create_dir(&sub_dir).unwrap();
        fs::write(sub_dir.join("__init__.py"), "").unwrap();
        fs::write(
            sub_dir.join("helper.py"),
            r#"
def helper_func():
    pass

def another_helper():
    helper_func()
"#,
        ).unwrap();

        temp_dir
    }

    #[test]
    fn test_config_default() {
        let config = GraphUpdaterConfig::default();
        assert_eq!(config.batch_size, 1000);
        assert!(config.skip_hidden);
        assert!(config.process_calls);
        assert!(config.ignore_patterns.contains(&"node_modules".to_string()));
    }

    #[test]
    fn test_collect_source_files() {
        let temp_dir = create_test_repo();

        // We can't create a full GraphUpdater without a FalkorDB connection,
        // but we can test the file collection logic manually
        let config = GraphUpdaterConfig::default();
        let ignore_set: HashSet<&str> = config.ignore_patterns.iter().map(|s| s.as_str()).collect();

        let mut files = Vec::new();
        for entry in WalkDir::new(temp_dir.path())
            .follow_links(false)
            .into_iter()
            .filter_map(|e| e.ok())
        {
            let path = entry.path();
            if path.is_file() && Language::from_path(path).is_some() {
                files.push(path.to_path_buf());
            }
        }

        // Should find the Python files
        assert!(files.len() >= 3); // __init__.py (x2), module.py, helper.py
    }

    #[test]
    fn test_calculate_module_qn() {
        // Test module QN calculation
        let repo_path = PathBuf::from("/project");
        let project_name = "myproject";

        // Helper function to calculate QN
        let calc_qn = |file_path: &str| {
            let file_path = PathBuf::from(file_path);
            let relative = file_path.strip_prefix(&repo_path).unwrap_or(&file_path);

            let mut parts: Vec<&str> = Vec::new();
            parts.push(project_name);

            for component in relative.components() {
                if let std::path::Component::Normal(name) = component {
                    if let Some(name_str) = name.to_str() {
                        if component == relative.components().last().unwrap() {
                            if let Some(stem) = Path::new(name_str).file_stem().and_then(|s| s.to_str()) {
                                if stem != "__init__" && stem != "mod" && stem != "index" {
                                    parts.push(stem);
                                }
                            }
                        } else {
                            parts.push(name_str);
                        }
                    }
                }
            }

            parts.join(".")
        };

        assert_eq!(calc_qn("/project/pkg/module.py"), "myproject.pkg.module");
        assert_eq!(calc_qn("/project/pkg/__init__.py"), "myproject.pkg");
        assert_eq!(calc_qn("/project/src/main.rs"), "myproject.src.main");
    }
}
