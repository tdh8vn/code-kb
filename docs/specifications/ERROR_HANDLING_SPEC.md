# Error Handling Specification - Rust Implementation

## Overview

This document defines the comprehensive error handling strategy for the Code-KB Rust backend, including error type hierarchies, propagation patterns, recovery strategies, and testing approaches.

## Goals

1. **Type Safety**: Leverage Rust's `Result` type for compile-time error checking
2. **Context-Rich Errors**: Provide detailed error information for debugging and user feedback
3. **Recovery Strategies**: Enable graceful degradation when possible
4. **Consistent Patterns**: Standardize error handling across the codebase
5. **Performance**: Minimize error handling overhead in hot paths

## Error Type Hierarchy

### Parser Errors

Parser errors occur during source code parsing with Tree-sitter. These errors should preserve context about the file being parsed and the failure location.

```rust
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ParserError {
    #[error("IO error reading file {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error("Parse failed for {file}: {reason}")]
    ParseFailed {
        file: PathBuf,
        reason: String,
        line: Option<usize>,
        column: Option<usize>,
    },

    #[error("Unsupported language: {0}")]
    UnsupportedLanguage(String),

    #[error("Encoding error in {file}: {reason}")]
    EncodingError {
        file: PathBuf,
        reason: String,
        detected_encoding: Option<String>,
    },

    #[error("Timeout after {timeout_ms}ms parsing {file}")]
    ParseTimeout {
        file: PathBuf,
        timeout_ms: u64,
    },

    #[error("Tree-sitter error: {0}")]
    TreeSitterError(String),

    #[error("Parser pool exhausted: all {pool_size} parsers in use")]
    PoolExhausted {
        pool_size: usize,
        language: String,
    },

    #[error("Invalid AST node: expected {expected}, found {found} at {location}")]
    InvalidNode {
        expected: String,
        found: String,
        location: String,
    },
}
```

### Indexing Errors

Indexing errors occur during graph construction, type inference, and relationship resolution.

```rust
#[derive(Debug, Error)]
pub enum IndexingError {
    #[error("Failed to resolve call from {caller} to {callee}: {reason}")]
    CallResolutionFailed {
        caller: String,
        callee: String,
        reason: String,
        file: PathBuf,
        line: Option<usize>,
    },

    #[error("Type inference failed for {expression} in {context}: {reason}")]
    TypeInferenceFailed {
        expression: String,
        context: String,
        reason: String,
    },

    #[error("Import resolution failed for {import} in {module}: {reason}")]
    ImportResolutionFailed {
        import: String,
        module: String,
        reason: String,
        suggestions: Vec<String>,
    },

    #[error("FalkorDB ingestion error: {0}")]
    DatabaseError(#[from] redis::RedisError),

    #[error("Cache error: {0}")]
    CacheError(String),

    #[error("Function registry error: {0}")]
    RegistryError(String),

    #[error("Circular dependency detected: {cycle}")]
    CircularDependency {
        cycle: String,
    },

    #[error("Generic type resolution failed for {type_expr}: {reason}")]
    GenericTypeError {
        type_expr: String,
        reason: String,
    },

    #[error("Method reference resolution failed for {reference}: {reason}")]
    MethodReferenceError {
        reference: String,
        reason: String,
    },
}
```

### Top-Level Error

The top-level error type aggregates all domain-specific errors and provides conversion from external errors.

```rust
#[derive(Debug, Error)]
pub enum CodeAnalysisError {
    #[error("Parser error: {0}")]
    Parser(#[from] ParserError),

    #[error("Indexing error: {0}")]
    Indexing(#[from] IndexingError),

    #[error("Configuration error: {0}")]
    Config(#[from] config::ConfigError),

    #[error("Database error: {0}")]
    Database(String),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),

    #[error("Internal error: {0}")]
    Internal(String),

    #[error("Task join error: {0}")]
    TaskJoin(#[from] tokio::task::JoinError),
}
```

## Error Propagation Patterns

### Pattern 1: Simple Result Return

For functions that can fail, return `Result<T, E>` and use the `?` operator for propagation.

```rust
use std::path::Path;
use tree_sitter::Tree;

pub fn parse_file(&self, path: &Path) -> Result<Tree, ParserError> {
    // Read file with context on error
    let source = std::fs::read(path)
        .map_err(|e| ParserError::Io {
            path: path.to_path_buf(),
            source: e,
        })?;

    // Parse with detailed error
    self.parser.parse(&source, None)
        .ok_or_else(|| ParserError::ParseFailed {
            file: path.to_path_buf(),
            reason: "Parser returned None - likely invalid syntax".into(),
            line: None,
            column: None,
        })
}
```

### Pattern 2: Context Addition

Add context to errors as they propagate up the call stack.

```rust
pub fn process_file(&self, path: &Path) -> Result<(), CodeAnalysisError> {
    let tree = self.parse_file(path)
        .map_err(|e| {
            log::error!("Failed to parse {}: {}", path.display(), e);
            e
        })?;

    self.index_tree(&tree, path)
        .map_err(|e| {
            log::error!("Failed to index {}: {}", path.display(), e);
            e
        })?;

    Ok(())
}
```

### Pattern 3: Error Conversion

Convert between error types when crossing module boundaries.

```rust
impl From<ParserError> for IndexingError {
    fn from(err: ParserError) -> Self {
        IndexingError::RegistryError(format!("Parser error: {}", err))
    }
}
```

### Pattern 4: Async Error Handling

Handle errors in async contexts with proper task join error handling.

```rust
pub async fn parse_files_parallel(
    &self,
    files: Vec<PathBuf>,
) -> Vec<Result<Tree, ParserError>> {
    use futures_util::stream::{self, StreamExt};

    stream::iter(files)
        .map(|file| async move {
            tokio::task::spawn_blocking(move || {
                self.parse_file(&file)
            })
            .await
            .map_err(|e| ParserError::Internal(format!("Task panicked: {}", e)))?
        })
        .buffer_unordered(num_cpus::get())
        .collect()
        .await
}
```

## Recovery Strategies

### Strategy 1: Partial Parse Recovery

When parsing fails but some valid nodes exist, extract and process the valid subtrees.

```rust
pub enum ParseResult {
    Success(Tree),
    Partial {
        tree: Tree,
        valid_nodes: Vec<Node<'static>>,
        errors: Vec<ParseError>,
    },
    Failed(ParserError),
}

pub fn parse_with_recovery(&self, path: &Path) -> ParseResult {
    match self.parse_file(path) {
        Ok(tree) if !tree.root_node().has_error() => {
            ParseResult::Success(tree)
        }
        Ok(tree) => {
            // Extract valid subtrees
            let valid_nodes = self.extract_valid_subtrees(&tree.root_node());
            let errors = self.extract_parse_errors(&tree.root_node());

            log::warn!(
                "Partial parse of {}: {} valid nodes, {} errors",
                path.display(),
                valid_nodes.len(),
                errors.len()
            );

            ParseResult::Partial { tree, valid_nodes, errors }
        }
        Err(e) => {
            log::error!("Parse failed for {}: {}", path.display(), e);
            ParseResult::Failed(e)
        }
    }
}

fn extract_valid_subtrees(&self, node: &Node) -> Vec<Node<'static>> {
    let mut valid = Vec::new();
    let mut cursor = node.walk();

    for child in node.children(&mut cursor) {
        if !child.has_error() {
            // This node and all descendants are valid
            valid.push(child);
        } else {
            // Recurse to find valid grandchildren
            valid.extend(self.extract_valid_subtrees(&child));
        }
    }

    valid
}
```

### Strategy 2: Type Inference Fallback

When type inference fails, use heuristics and mark with low confidence.

```rust
pub struct TypeInferenceResult {
    pub inferred_type: String,
    pub confidence: f32,  // 0.0 to 1.0
    pub method: InferenceMethod,
}

pub enum InferenceMethod {
    Exact,           // From type annotation
    FlowAnalysis,    // From data flow analysis
    Heuristic,       // From naming conventions
    Unknown,         // No information available
}

pub fn infer_type_with_fallback(
    &self,
    expr: &Node,
    context: &Context,
) -> TypeInferenceResult {
    // Try exact inference
    if let Some(annotated_type) = self.get_type_annotation(expr) {
        return TypeInferenceResult {
            inferred_type: annotated_type,
            confidence: 1.0,
            method: InferenceMethod::Exact,
        };
    }

    // Try flow analysis
    if let Ok(flow_type) = self.analyze_data_flow(expr, context) {
        return TypeInferenceResult {
            inferred_type: flow_type,
            confidence: 0.85,
            method: InferenceMethod::FlowAnalysis,
        };
    }

    // Fallback to heuristics
    let heuristic_type = self.guess_type_from_name(expr);
    TypeInferenceResult {
        inferred_type: heuristic_type,
        confidence: 0.3,
        method: InferenceMethod::Heuristic,
    }
}
```

### Strategy 3: Call Resolution Best-Effort

Skip unresolved calls but log for debugging, don't fail the entire analysis.

```rust
pub fn resolve_calls_in_function(
    &self,
    function_node: &Node,
    caller_qn: &str,
) -> Vec<CallRelationship> {
    let mut relationships = Vec::new();
    let calls = self.find_call_expressions(function_node);

    for call in calls {
        match self.resolve_call(&call, caller_qn) {
            Ok(rel) => relationships.push(rel),
            Err(e) => {
                // Log but don't fail
                log::warn!(
                    "Failed to resolve call in {}: {}",
                    caller_qn,
                    e
                );

                // Optionally: Create partial relationship with marker
                relationships.push(CallRelationship {
                    caller: caller_qn.to_string(),
                    callee: format!("UNRESOLVED:{}", self.get_call_text(&call)),
                    call_type: CallType::Unresolved,
                    confidence: 0.0,
                });
            }
        }
    }

    relationships
}
```

### Strategy 4: Cache Invalidation on Error

If cache operations fail, invalidate and continue without caching.

```rust
pub fn get_or_parse(&self, path: &Path) -> Result<Tree, ParserError> {
    // Try cache first
    match self.cache.get(path) {
        Ok(Some(entry)) if !self.is_stale(&entry) => {
            return Ok(entry.tree);
        }
        Err(e) => {
            log::warn!("Cache error for {}: {}, invalidating", path.display(), e);
            let _ = self.cache.invalidate(path);
        }
        _ => {}
    }

    // Parse without cache
    let tree = self.parse_file(path)?;

    // Try to cache, but don't fail if caching fails
    if let Err(e) = self.cache.put(path, tree.clone()) {
        log::warn!("Failed to cache {}: {}", path.display(), e);
    }

    Ok(tree)
}
```

## Error Logging

### Log Levels

```rust
pub fn log_error(error: &CodeAnalysisError) {
    match error {
        // Critical: System cannot continue
        CodeAnalysisError::Config(e) => {
            log::error!("CRITICAL: Configuration error: {}", e);
        }

        // Error: Operation failed but system can continue
        CodeAnalysisError::Parser(ParserError::ParseFailed { file, reason, .. }) => {
            log::error!("Parse failed for {}: {}", file.display(), reason);
        }

        // Warning: Degraded functionality
        CodeAnalysisError::Indexing(IndexingError::CallResolutionFailed { caller, callee, .. }) => {
            log::warn!("Call resolution failed: {} -> {}", caller, callee);
        }

        // Info: Expected errors
        CodeAnalysisError::Parser(ParserError::UnsupportedLanguage(lang)) => {
            log::info!("Skipping unsupported language: {}", lang);
        }

        _ => {
            log::error!("Error: {}", error);
        }
    }
}
```

### Structured Logging

```rust
use serde_json::json;

pub fn log_structured_error(error: &ParserError, extra: serde_json::Value) {
    let log_entry = json!({
        "level": "error",
        "error_type": "ParserError",
        "error": error.to_string(),
        "details": match error {
            ParserError::ParseFailed { file, line, column, .. } => json!({
                "file": file.display().to_string(),
                "line": line,
                "column": column,
            }),
            _ => json!({}),
        },
        "extra": extra,
        "timestamp": chrono::Utc::now().to_rfc3339(),
    });

    log::error!("{}", log_entry);
}
```

## Testing Error Paths

### Unit Tests

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_error_contains_context() {
        let error = ParserError::ParseFailed {
            file: PathBuf::from("/test/file.rs"),
            reason: "Unexpected token".into(),
            line: Some(42),
            column: Some(10),
        };

        let msg = error.to_string();
        assert!(msg.contains("/test/file.rs"));
        assert!(msg.contains("Unexpected token"));
    }

    #[test]
    fn test_error_conversion() {
        let parser_err = ParserError::UnsupportedLanguage("brainfuck".into());
        let analysis_err: CodeAnalysisError = parser_err.into();

        assert!(matches!(analysis_err, CodeAnalysisError::Parser(_)));
    }

    #[tokio::test]
    async fn test_async_error_propagation() {
        let parser = Parser::new();
        let files = vec![
            PathBuf::from("/nonexistent/file.rs"),
        ];

        let results = parser.parse_files_parallel(files).await;
        assert_eq!(results.len(), 1);
        assert!(results[0].is_err());
    }
}
```

### Integration Tests

```rust
#[tokio::test]
async fn test_end_to_end_error_recovery() {
    let temp_dir = tempfile::tempdir().unwrap();
    let invalid_file = temp_dir.path().join("invalid.py");

    // Create file with syntax error
    std::fs::write(&invalid_file, "def foo(\n  print(").unwrap();

    let parser = Parser::new();
    let result = parser.parse_with_recovery(&invalid_file);

    // Should get partial result with errors
    match result {
        ParseResult::Partial { valid_nodes, errors, .. } => {
            assert!(!errors.is_empty(), "Should have parse errors");
            // May have some valid nodes depending on error location
        }
        _ => panic!("Expected partial parse result"),
    }
}
```

## API Error Responses

### REST API Error Format

```rust
use actix_web::{HttpResponse, ResponseError};
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct ApiError {
    pub error: String,
    pub error_type: String,
    pub details: Option<serde_json::Value>,
    pub request_id: String,
}

impl ResponseError for CodeAnalysisError {
    fn error_response(&self) -> HttpResponse {
        let (status, error_type) = match self {
            CodeAnalysisError::Parser(_) => (
                actix_web::http::StatusCode::BAD_REQUEST,
                "ParseError"
            ),
            CodeAnalysisError::Config(_) => (
                actix_web::http::StatusCode::INTERNAL_SERVER_ERROR,
                "ConfigError"
            ),
            CodeAnalysisError::Database(_) => (
                actix_web::http::StatusCode::SERVICE_UNAVAILABLE,
                "DatabaseError"
            ),
            _ => (
                actix_web::http::StatusCode::INTERNAL_SERVER_ERROR,
                "InternalError"
            ),
        };

        let error = ApiError {
            error: self.to_string(),
            error_type: error_type.to_string(),
            details: None,
            request_id: uuid::Uuid::new_v4().to_string(),
        };

        HttpResponse::build(status).json(error)
    }
}
```

## Performance Considerations

### Hot Path Optimization

For performance-critical paths, minimize error construction overhead:

```rust
// Avoid: Creating error strings on every call
pub fn get_node_text(&self, node: &Node) -> Result<&str, String> {
    node.utf8_text(self.source)
        .map_err(|e| format!("UTF-8 error: {}", e))  // ❌ Allocates on error
}

// Prefer: Use static error or error enum
pub fn get_node_text(&self, node: &Node) -> Result<&str, ParserError> {
    node.utf8_text(self.source)
        .map_err(|_| ParserError::EncodingError {  // ✅ No allocation in Ok path
            file: self.current_file.clone(),
            reason: "Invalid UTF-8".into(),
            detected_encoding: None,
        })
}
```

### Batch Error Collection

For operations processing many items, collect errors without stopping:

```rust
pub fn process_files_batch(
    &self,
    files: &[PathBuf],
) -> (Vec<ProcessedFile>, Vec<(PathBuf, ParserError)>) {
    let mut successes = Vec::new();
    let mut errors = Vec::new();

    for file in files {
        match self.process_file(file) {
            Ok(processed) => successes.push(processed),
            Err(e) => errors.push((file.clone(), e)),
        }
    }

    (successes, errors)
}
```

## Summary

This error handling specification provides:

1. **Comprehensive Error Types**: ParserError, IndexingError, CodeAnalysisError with rich context
2. **Propagation Patterns**: Using `Result`, `?` operator, error conversion, and async handling
3. **Recovery Strategies**: Partial parsing, type inference fallbacks, best-effort call resolution
4. **Logging Standards**: Structured logging with appropriate log levels
5. **Testing Approaches**: Unit tests for error construction, integration tests for recovery
6. **API Integration**: Converting internal errors to HTTP responses
7. **Performance Guidelines**: Optimizing hot paths and batch error collection

All new code should follow these patterns to ensure consistent, debuggable error handling throughout the system.
