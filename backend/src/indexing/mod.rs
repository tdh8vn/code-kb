//! Graph indexing module for FalkorDB.
//!
//! This module provides the batching layer for efficient graph writes to FalkorDB.
//! It buffers nodes and relationships in memory and flushes them in configurable
//! batches using Cypher MERGE queries with UNWIND for optimal performance.
//!
//! # Architecture
//!
//! The main component is `FalkorDBIngestor` which:
//! - Buffers nodes and relationships separately
//! - Auto-flushes when batch size is reached
//! - Groups writes by node/relationship type for efficient MERGE operations
//! - Provides retry logic for transient failures
//!
//! # Example
//!
//! ```rust,ignore
//! use code_graph_rag::indexing::{FalkorDBIngestor, IngestorConfig, PropertyValue};
//! use code_graph_rag::db::FalkorDBClient;
//!
//! // Create client and ingestor
//! let client = FalkorDBClient::new("redis://localhost:6379")?;
//! let config = IngestorConfig::default();
//! let ingestor = FalkorDBIngestor::for_project(client, "project_123", config);
//!
//! // Add nodes and relationships
//! let mut props = HashMap::new();
//! props.insert("name".to_string(), PropertyValue::String("my_func".to_string()));
//! ingestor.add_node(NodeType::Function, props);
//!
//! // Flush to database
//! ingestor.flush_all()?;
//! ```

pub mod error;
pub mod ingestor;
pub mod property_value;

pub use error::IndexingError;
pub use ingestor::{
    BufferedNode, BufferedRelationship, FalkorDBIngestor, IngestorConfig, IngestorStats,
};
pub use property_value::PropertyValue;
