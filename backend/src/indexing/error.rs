//! Error types for the indexing module.

use thiserror::Error;

/// Errors that can occur during graph indexing operations.
#[derive(Debug, Error)]
pub enum IndexingError {
    /// FalkorDB connection error
    #[error("FalkorDB connection error: {0}")]
    ConnectionError(String),

    /// Query execution failed
    #[error("Query execution failed: {0}")]
    QueryError(String),

    /// Batch flush failed after retries
    #[error("Batch flush failed after {attempts} attempts: {message}")]
    FlushFailed {
        /// Number of retry attempts made
        attempts: u32,
        /// Error message
        message: String,
    },

    /// Serialization error
    #[error("Serialization error: {0}")]
    SerializationError(String),

    /// Invalid node type
    #[error("Invalid node type: {0}")]
    InvalidNodeType(String),

    /// Invalid relationship type
    #[error("Invalid relationship type: {0}")]
    InvalidRelationshipType(String),

    /// Buffer overflow (too many items without flush)
    #[error("Buffer overflow: {count} items exceed maximum {max}")]
    BufferOverflow {
        /// Current buffer count
        count: usize,
        /// Maximum allowed
        max: usize,
    },

    /// Graph not found
    #[error("Graph not found: {0}")]
    GraphNotFound(String),

    /// Generic Redis error
    #[error("Redis error: {0}")]
    RedisError(#[from] redis::RedisError),

    /// Other/generic error
    #[error("{0}")]
    Other(String),
}

impl IndexingError {
    /// Check if this error is recoverable (worth retrying).
    pub fn is_recoverable(&self) -> bool {
        matches!(
            self,
            IndexingError::ConnectionError(_) | IndexingError::QueryError(_)
        )
    }

    /// Create a connection error from a message.
    pub fn connection_error(msg: impl Into<String>) -> Self {
        IndexingError::ConnectionError(msg.into())
    }

    /// Create a query error from a message.
    pub fn query_error(msg: impl Into<String>) -> Self {
        IndexingError::QueryError(msg.into())
    }

    /// Create a flush failed error.
    pub fn flush_failed(attempts: u32, msg: impl Into<String>) -> Self {
        IndexingError::FlushFailed {
            attempts,
            message: msg.into(),
        }
    }

    /// Create a serialization error.
    pub fn serialization_error(msg: impl Into<String>) -> Self {
        IndexingError::SerializationError(msg.into())
    }

    /// Create a generic other error.
    pub fn other(msg: impl Into<String>) -> Self {
        IndexingError::Other(msg.into())
    }
}

/// Result type for indexing operations.
pub type IndexingResult<T> = Result<T, IndexingError>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_messages() {
        let err = IndexingError::connection_error("failed to connect");
        assert_eq!(
            err.to_string(),
            "FalkorDB connection error: failed to connect"
        );

        let err = IndexingError::query_error("syntax error");
        assert_eq!(err.to_string(), "Query execution failed: syntax error");

        let err = IndexingError::flush_failed(3, "timeout");
        assert_eq!(
            err.to_string(),
            "Batch flush failed after 3 attempts: timeout"
        );
    }

    #[test]
    fn test_is_recoverable() {
        assert!(IndexingError::connection_error("test").is_recoverable());
        assert!(IndexingError::query_error("test").is_recoverable());
        assert!(!IndexingError::serialization_error("test").is_recoverable());
        assert!(!IndexingError::InvalidNodeType("test".to_string()).is_recoverable());
    }
}
