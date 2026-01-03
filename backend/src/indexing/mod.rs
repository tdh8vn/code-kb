//! Graph indexing module for FalkorDB.
//!
//! This module provides the batching layer for efficient graph writes to FalkorDB
//! and the GraphUpdater orchestrator for the multi-pass indexing pipeline.
//!
//! # Architecture
//!
//! ## FalkorDBIngestor
//!
//! Buffers nodes and relationships in memory and flushes them in configurable
//! batches using Cypher MERGE queries with UNWIND for optimal performance.
//!
//! ## GraphUpdater
//!
//! Orchestrates the multi-pass parsing and indexing pipeline:
//! 1. **Pass 1**: Structure identification (packages, folders, files)
//! 2. **Pass 2**: Definition extraction with AST caching
//! 3. **Pass 3**: Call resolution using cached ASTs
//! 4. **Flush**: Batched write to FalkorDB
//!
//! # Example
//!
//! ```rust,ignore
//! use code_graph_rag::indexing::{GraphUpdater, GraphUpdaterConfig};
//! use code_graph_rag::db::FalkorDBClient;
//!
//! // Create client and updater
//! let client = FalkorDBClient::new("redis://localhost:6379")?;
//! let config = GraphUpdaterConfig::default();
//! let mut updater = GraphUpdater::new(client, "/path/to/repo", "my_project", config)?;
//!
//! // Run the full indexing pipeline
//! let result = updater.run()?;
//! println!("Indexed {} files, {} entities", result.stats.files_processed, result.stats.entities_count);
//! ```

pub mod affected_scope;
pub mod error;
pub mod graph_updater;
pub mod ingestor;
pub mod ingestor_v2;
pub mod property_value;
pub mod realtime_updater;
pub mod smart_calls_updater;

pub use affected_scope::{
    AffectedScope, AffectedScopeAnalyzer, FileChangeAnalysis, FunctionSignature,
    Parameter, SignatureChange, SignatureChangeType, Visibility,
};
pub use error::{IndexingError, IndexingResult};
pub use graph_updater::{
    GraphUpdater, GraphUpdaterConfig, IndexingProgress, IndexingRunResult, IndexingStats,
    ProgressCallback, SmartUpdateResult,
};
pub use ingestor::{
    BufferedNode, BufferedRelationship, FalkorDBIngestor, IngestorConfig, IngestorStats,
};
pub use property_value::PropertyValue;
pub use smart_calls_updater::{
    CallsDiff, CallSignature, CallsUpdateResult, SmartCallsUpdater, SmartIngestor,
};
pub use realtime_updater::{
    FileChange, FileChangeHandler, FileChangeKind, GraphUpdateHandler,
    RealtimeConfig, RealtimeUpdateResult, RealtimeUpdater, RealtimeUpdaterBuilder,
    WatcherHandle, watch_with_callback,
};
pub use ingestor_v2::{BufferedNodeV2, BufferedRelationshipV2};
