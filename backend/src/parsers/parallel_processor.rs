//! Parallel file processing using Rayon.
//!
//! This module provides parallel AST parsing for improved performance
//! on multi-core systems. Uses Rayon for data parallelism with thread-local
//! parser instances to ensure thread safety.
//!
//! # Performance Target (REQ-1)
//! - 5-10x speedup for large codebases (10K+ files)
//! - Parse 10,000 files in <60 seconds (vs 5-10 minutes sequential)
//!
//! # Architecture
//!
//! ```text
//! ┌─────────────────────────────────────────────────────────────────┐
//! │                    ParallelFileProcessor                         │
//! │  ┌─────────────┐  ┌─────────────┐  ┌─────────────┐              │
//! │  │   Thread 1  │  │   Thread 2  │  │   Thread N  │  (Rayon)     │
//! │  │ ParserPool  │  │ ParserPool  │  │ ParserPool  │              │
//! │  │ (thread-local)│ │(thread-local)│ │(thread-local)│            │
//! │  └──────┬──────┘  └──────┬──────┘  └──────┬──────┘              │
//! │         │                │                │                      │
//! │         └────────────────┼────────────────┘                      │
//! │                          ▼                                       │
//! │  ┌───────────────────────────────────────────────────┐          │
//! │  │           SharedAstCache (RwLock)                  │          │
//! │  └───────────────────────────────────────────────────┘          │
//! │  ┌───────────────────────────────────────────────────┐          │
//! │  │        SharedFunctionRegistry (RwLock)             │          │
//! │  └───────────────────────────────────────────────────┘          │
//! └─────────────────────────────────────────────────────────────────┘
//! ```

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use log::{debug, info};
use rayon::prelude::*;

use crate::parsers::ast_cache::SharedAstCache;
use crate::parsers::factory::ProcessorFactory;
use crate::parsers::language_config::Language;
use crate::parsers::parser_pool::ParserPool;
use crate::parsers::processor_traits::DefinitionProcessor;

/// Result from parallel file processing.
#[derive(Debug, Clone, Default)]
pub struct ParallelProcessingResult {
    /// Number of files successfully processed
    pub files_processed: usize,
    /// Number of files that failed to process
    pub files_failed: usize,
    /// Total entities extracted
    pub entities_count: usize,
    /// Processing warnings
    pub warnings: Vec<String>,
    /// Paths of failed files
    pub failed_files: Vec<PathBuf>,
}

impl ParallelProcessingResult {
    /// Merge another result into this one.
    pub fn merge(&mut self, other: ParallelProcessingResult) {
        self.files_processed += other.files_processed;
        self.files_failed += other.files_failed;
        self.entities_count += other.entities_count;
        self.warnings.extend(other.warnings);
        self.failed_files.extend(other.failed_files);
    }
}

/// Result from processing a single file.
#[derive(Debug)]
pub struct FileProcessingResult {
    pub path: PathBuf,
    pub entities_count: usize,
    pub warnings: Vec<String>,
    pub error: Option<String>,
}

/// Configuration for parallel processing.
#[derive(Debug, Clone)]
pub struct ParallelConfig {
    /// Number of threads to use (0 = use Rayon default based on CPU cores)
    pub num_threads: usize,
    /// Chunk size for work stealing (files per batch)
    pub chunk_size: usize,
    /// Whether to continue on file errors
    pub continue_on_error: bool,
    /// Progress callback interval (report every N files)
    pub progress_interval: usize,
}

impl Default for ParallelConfig {
    fn default() -> Self {
        Self {
            num_threads: 0, // Use Rayon's default (num_cpus)
            chunk_size: 50, // Process 50 files per work-stealing batch
            continue_on_error: true,
            progress_interval: 100,
        }
    }
}

/// Parallel file processor using Rayon.
///
/// Processes multiple files concurrently for definition extraction.
/// Thread-safe through careful use of thread-local parsers and RwLock-protected
/// shared state.
pub struct ParallelFileProcessor {
    /// Parser pool (thread-local parsers)
    parser_pool: ParserPool,
    /// Definition processor (thread-safe)
    definition_processor: Arc<dyn DefinitionProcessor + Send + Sync>,
    /// AST cache (RwLock-protected)
    ast_cache: SharedAstCache,
    /// Configuration
    config: ParallelConfig,
}

impl ParallelFileProcessor {
    /// Create a new parallel processor.
    pub fn new(
        definition_processor: Arc<dyn DefinitionProcessor + Send + Sync>,
        ast_cache: SharedAstCache,
        config: ParallelConfig,
    ) -> Self {
        // Configure Rayon thread pool if custom thread count specified
        if config.num_threads > 0 {
            rayon::ThreadPoolBuilder::new()
                .num_threads(config.num_threads)
                .build_global()
                .ok(); // Ignore error if already configured
        }

        Self {
            parser_pool: ParserPool::new(),
            definition_processor,
            ast_cache,
            config,
        }
    }

    /// Create from a ProcessorFactory.
    pub fn from_factory(factory: &ProcessorFactory, config: ParallelConfig) -> Self {
        Self::new(
            factory.definition_processor(),
            factory.ast_cache().clone(),
            config,
        )
    }

    /// Process multiple files in parallel.
    ///
    /// Uses Rayon's parallel iterator to distribute work across CPU cores.
    /// Each thread uses its own parser instance (thread-local) to avoid
    /// contention on Tree-sitter parsers which are not thread-safe.
    ///
    /// # Arguments
    /// * `files` - List of file paths to process
    ///
    /// # Returns
    /// Aggregated result with file counts, entity counts, and warnings.
    pub fn process_files_parallel(&self, files: Vec<PathBuf>) -> ParallelProcessingResult {
        let total_files = files.len();
        info!("Starting parallel processing of {} files", total_files);

        // Atomic counter for progress tracking
        let processed_count = AtomicUsize::new(0);

        // Process files in parallel using Rayon
        let results: Vec<FileProcessingResult> = files
            .par_iter()
            .with_min_len(self.config.chunk_size)
            .map(|file_path| {
                let result = self.process_single_file(file_path);

                // Update progress counter
                let count = processed_count.fetch_add(1, Ordering::Relaxed) + 1;
                if count % self.config.progress_interval == 0 {
                    debug!("Processed {}/{} files...", count, total_files);
                }

                result
            })
            .collect();

        // Aggregate results
        self.aggregate_results(results)
    }

    /// Process a single file (called from parallel context).
    fn process_single_file(&self, file_path: &Path) -> FileProcessingResult {
        // Read file
        let source = match std::fs::read(file_path) {
            Ok(s) => s,
            Err(e) => {
                return FileProcessingResult {
                    path: file_path.to_path_buf(),
                    entities_count: 0,
                    warnings: Vec::new(),
                    error: Some(format!("Failed to read file: {}", e)),
                };
            }
        };

        // Detect language
        let language = match Language::from_path(file_path) {
            Some(lang) => lang,
            None => {
                return FileProcessingResult {
                    path: file_path.to_path_buf(),
                    entities_count: 0,
                    warnings: Vec::new(),
                    error: None, // Not an error, just unsupported
                };
            }
        };

        // Parse with thread-local parser
        let tree = match self.parser_pool.parse(language, &source) {
            Ok(t) => t,
            Err(e) => {
                return FileProcessingResult {
                    path: file_path.to_path_buf(),
                    entities_count: 0,
                    warnings: Vec::new(),
                    error: Some(format!("Parse failed: {}", e)),
                };
            }
        };

        // Process definitions (thread-safe through Arc)
        let result = match self.definition_processor.process_file(file_path, &tree, &source, language) {
            Ok(r) => r,
            Err(e) => {
                return FileProcessingResult {
                    path: file_path.to_path_buf(),
                    entities_count: 0,
                    warnings: Vec::new(),
                    error: Some(format!("Definition processing failed: {}", e)),
                };
            }
        };

        // Cache AST for later use (e.g., call resolution in Pass 3)
        // This is thread-safe through RwLock
        self.ast_cache.insert(
            file_path.to_path_buf(),
            tree,
            language,
            source,
        );

        FileProcessingResult {
            path: file_path.to_path_buf(),
            entities_count: result.entities_count,
            warnings: result.warnings,
            error: None,
        }
    }

    /// Aggregate individual file results into overall result.
    fn aggregate_results(&self, results: Vec<FileProcessingResult>) -> ParallelProcessingResult {
        let mut aggregated = ParallelProcessingResult::default();

        for result in results {
            if let Some(error) = result.error {
                aggregated.files_failed += 1;
                aggregated.failed_files.push(result.path.clone());
                aggregated.warnings.push(format!("{:?}: {}", result.path, error));
            } else if result.entities_count > 0 {
                aggregated.files_processed += 1;
                aggregated.entities_count += result.entities_count;
            }
            aggregated.warnings.extend(result.warnings);
        }

        info!(
            "Parallel processing complete: {} files processed, {} failed, {} entities",
            aggregated.files_processed,
            aggregated.files_failed,
            aggregated.entities_count
        );

        aggregated
    }

    /// Get the number of threads being used.
    pub fn num_threads(&self) -> usize {
        if self.config.num_threads > 0 {
            self.config.num_threads
        } else {
            rayon::current_num_threads()
        }
    }
}

/// Extension trait for ProcessorFactory to enable parallel processing.
impl ProcessorFactory {
    /// Create a parallel file processor from this factory.
    pub fn parallel_processor(&self, config: ParallelConfig) -> ParallelFileProcessor {
        ParallelFileProcessor::from_factory(self, config)
    }

    /// Create a parallel file processor with default configuration.
    pub fn parallel_processor_default(&self) -> ParallelFileProcessor {
        ParallelFileProcessor::from_factory(self, ParallelConfig::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parsers::ast_cache::AstCache;
    use crate::parsers::factory::MockIngestor;
    use std::fs;
    use tempfile::TempDir;

    fn create_test_files(temp_dir: &TempDir, count: usize) -> Vec<PathBuf> {
        let mut files = Vec::new();
        for i in 0..count {
            let file_path = temp_dir.path().join(format!("test_{}.py", i));
            fs::write(
                &file_path,
                format!(
                    r#"
def function_{}():
    """Function number {}."""
    pass

class Class_{}:
    def method(self):
        pass
"#,
                    i, i, i
                ),
            )
            .unwrap();
            files.push(file_path);
        }
        files
    }

    #[test]
    fn test_parallel_processing_basic() {
        let temp_dir = TempDir::new().unwrap();
        let files = create_test_files(&temp_dir, 10);

        // Create factory
        let ingestor: Arc<dyn crate::parsers::factory::GraphIngestor + Send + Sync> =
            Arc::new(MockIngestor::new());
        let ast_cache = Arc::new(AstCache::new());
        let factory = ProcessorFactory::new(
            ingestor,
            temp_dir.path().to_path_buf(),
            "test_project".to_string(),
            ast_cache.clone(),
        );

        // Create parallel processor
        let config = ParallelConfig {
            num_threads: 2,
            chunk_size: 5,
            ..Default::default()
        };
        let processor = ParallelFileProcessor::from_factory(&factory, config);

        // Process files
        let result = processor.process_files_parallel(files);

        // Verify results
        assert_eq!(result.files_processed, 10);
        assert_eq!(result.files_failed, 0);
        assert!(result.entities_count > 0); // Should have functions and classes
    }

    #[test]
    fn test_parallel_processing_empty() {
        let temp_dir = TempDir::new().unwrap();
        let files: Vec<PathBuf> = Vec::new();

        let ingestor: Arc<dyn crate::parsers::factory::GraphIngestor + Send + Sync> =
            Arc::new(MockIngestor::new());
        let ast_cache = Arc::new(AstCache::new());
        let factory = ProcessorFactory::new(
            ingestor,
            temp_dir.path().to_path_buf(),
            "test_project".to_string(),
            ast_cache,
        );

        let processor = factory.parallel_processor_default();
        let result = processor.process_files_parallel(files);

        assert_eq!(result.files_processed, 0);
        assert_eq!(result.files_failed, 0);
    }

    #[test]
    fn test_parallel_processing_with_errors() {
        let temp_dir = TempDir::new().unwrap();
        let mut files = create_test_files(&temp_dir, 5);

        // Add a non-existent file
        files.push(PathBuf::from("/nonexistent/file.py"));

        let ingestor: Arc<dyn crate::parsers::factory::GraphIngestor + Send + Sync> =
            Arc::new(MockIngestor::new());
        let ast_cache = Arc::new(AstCache::new());
        let factory = ProcessorFactory::new(
            ingestor,
            temp_dir.path().to_path_buf(),
            "test_project".to_string(),
            ast_cache,
        );

        let processor = factory.parallel_processor_default();
        let result = processor.process_files_parallel(files);

        assert_eq!(result.files_processed, 5);
        assert_eq!(result.files_failed, 1);
        assert_eq!(result.failed_files.len(), 1);
    }

    #[test]
    fn test_parallel_processing_large_batch() {
        let temp_dir = TempDir::new().unwrap();
        let files = create_test_files(&temp_dir, 100);

        let ingestor: Arc<dyn crate::parsers::factory::GraphIngestor + Send + Sync> =
            Arc::new(MockIngestor::new());
        let ast_cache = Arc::new(AstCache::new());
        let factory = ProcessorFactory::new(
            ingestor,
            temp_dir.path().to_path_buf(),
            "test_project".to_string(),
            ast_cache,
        );

        let config = ParallelConfig {
            num_threads: 4,
            chunk_size: 10,
            progress_interval: 25,
            ..Default::default()
        };
        let processor = ParallelFileProcessor::from_factory(&factory, config);

        let result = processor.process_files_parallel(files);

        assert_eq!(result.files_processed, 100);
        assert_eq!(result.files_failed, 0);
    }

    #[test]
    fn test_num_threads() {
        let temp_dir = TempDir::new().unwrap();

        let ingestor: Arc<dyn crate::parsers::factory::GraphIngestor + Send + Sync> =
            Arc::new(MockIngestor::new());
        let ast_cache = Arc::new(AstCache::new());
        let factory = ProcessorFactory::new(
            ingestor,
            temp_dir.path().to_path_buf(),
            "test_project".to_string(),
            ast_cache,
        );

        let config = ParallelConfig {
            num_threads: 2,
            ..Default::default()
        };
        let processor = ParallelFileProcessor::from_factory(&factory, config);

        assert_eq!(processor.num_threads(), 2);
    }
}
