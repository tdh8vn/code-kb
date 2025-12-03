# Async/Sync Integration Guide - Rust Backend

## Overview

The Code-KB backend uses Actix-web, which runs on Tokio's async runtime. However, Tree-sitter parsing is synchronous and CPU-intensive. This document provides patterns for integrating sync parsing operations into the async backend efficiently.

## Problem Statement

**Challenge**: How to integrate synchronous, CPU-intensive Tree-sitter parsing into an async Actix-web backend without blocking the async runtime?

**Components**:
- **Actix-web**: Fully async web framework on Tokio runtime
- **Tree-sitter parsing**: Synchronous, CPU-bound operations (parsing takes 10-100ms per file)
- **Tokio runtime**: Async executor that should not be blocked by sync work

**Anti-pattern** (❌ Never do this):
```rust
// BAD: Blocking async runtime
pub async fn parse_file(path: PathBuf) -> Result<Tree> {
    let source = tokio::fs::read(&path).await?;

    // ❌ This blocks the async executor thread!
    let tree = parser.parse(&source, None)?;

    Ok(tree)
}
```

**Why this is bad**: The async runtime thread is blocked during parsing, preventing other tasks from running. This can cause request timeouts and poor throughput.

## Solution: `spawn_blocking`

Tokio provides `tokio::task::spawn_blocking` to run synchronous, blocking code on a separate thread pool without blocking the async runtime.

### Key Principle

**Rule**: Any operation that takes >10-100μs and is CPU-bound should use `spawn_blocking`.

**Applies to**:
- Tree-sitter parsing (10-100ms per file)
- AST traversal and analysis (1-50ms)
- Type inference (1-10ms)
- Graph data batching and serialization (5-50ms)

**Does NOT apply to**:
- Async I/O (use `tokio::fs`, `tokio::net`)
- Database queries (use async drivers: sqlx, redis async)
- HTTP requests (use async reqwest)

## Pattern 1: Single File Parsing

Parse a single file using `spawn_blocking`:

```rust
use tokio::task;
use std::path::PathBuf;
use std::sync::Arc;
use tree_sitter::{Parser, Tree};

pub struct AsyncParser {
    parser_pool: Arc<ParserPool>,
}

impl AsyncParser {
    pub async fn parse_file(&self, path: PathBuf) -> Result<Tree, ParserError> {
        // 1. Read file asynchronously (I/O-bound, use tokio::fs)
        let source = tokio::fs::read(&path).await
            .map_err(|e| ParserError::Io {
                path: path.clone(),
                source: e,
            })?;

        // 2. Detect language from file extension (fast, can stay async)
        let language = self.detect_language(&path)?;

        // 3. Clone Arc for move into blocking task
        let parser_pool = Arc::clone(&self.parser_pool);

        // 4. Run sync parsing in thread pool
        task::spawn_blocking(move || {
            // This closure runs on a dedicated blocking thread pool
            let mut parser = parser_pool.get_parser(&language)?;

            parser.parse(&source, None)
                .ok_or_else(|| ParserError::ParseFailed {
                    file: path,
                    reason: "Parser returned None".into(),
                    line: None,
                    column: None,
                })
        })
        .await  // Wait for blocking task to complete
        .map_err(|e| ParserError::Internal(format!("Task panicked: {}", e)))?  // Handle panic
    }

    fn detect_language(&self, path: &Path) -> Result<Language, ParserError> {
        path.extension()
            .and_then(|ext| ext.to_str())
            .and_then(|ext| self.language_map.get(ext))
            .cloned()
            .ok_or_else(|| ParserError::UnsupportedLanguage(
                path.display().to_string()
            ))
    }
}
```

**Key Points**:
1. Use `tokio::fs` for I/O operations (reading files)
2. Clone `Arc` before moving into `spawn_blocking` closure
3. Handle `JoinError` from `spawn_blocking` (task panic)
4. Return errors with full context

## Pattern 2: Parallel File Batch Processing

Process multiple files concurrently using `buffer_unordered`:

```rust
use futures_util::stream::{self, StreamExt};

impl AsyncParser {
    pub async fn parse_files_parallel(
        &self,
        files: Vec<PathBuf>,
    ) -> Vec<Result<Tree, ParserError>> {
        let concurrency_limit = num_cpus::get();

        stream::iter(files)
            .map(|file| {
                // Clone self reference for each task
                let parser = self.clone();

                async move {
                    parser.parse_file(file).await
                }
            })
            .buffer_unordered(concurrency_limit)  // Run N tasks concurrently
            .collect()
            .await
    }
}
```

**Performance**:
- With 8 CPU cores: processes 8 files concurrently
- Each file: 10-100ms parsing time
- Total: ~100ms for 8 files vs 800ms sequential

## Pattern 3: Actix-web Handler Integration

Integrate async parsing into Actix-web request handlers:

```rust
use actix_web::{web, HttpResponse, Result as ActixResult};

#[derive(serde::Deserialize)]
struct ParseRequest {
    file_path: String,
}

pub async fn parse_handler(
    parser: web::Data<AsyncParser>,
    req: web::Json<ParseRequest>,
) -> ActixResult<HttpResponse> {
    let path = PathBuf::from(&req.file_path);

    // Validate file exists (async I/O)
    if !tokio::fs::try_exists(&path).await? {
        return Ok(HttpResponse::NotFound().json(json!({
            "error": "File not found"
        })));
    }

    // Parse file (spawn_blocking internally)
    match parser.parse_file(path).await {
        Ok(tree) => {
            // Extract summary (light work, can stay in async context)
            let summary = extract_summary(&tree);

            Ok(HttpResponse::Ok().json(summary))
        }
        Err(e) => {
            Ok(HttpResponse::BadRequest().json(json!({
                "error": e.to_string()
            })))
        }
    }
}
```

## Pattern 4: Complex Processing Pipeline

Chain multiple blocking operations efficiently:

```rust
pub async fn analyze_file_pipeline(
    &self,
    path: PathBuf,
) -> Result<FileAnalysis, CodeAnalysisError> {
    // Step 1: Parse (blocking)
    let tree = self.parse_file(path.clone()).await?;

    // Step 2: Extract definitions (blocking)
    let definitions = {
        let path = path.clone();
        let processor = self.definition_processor.clone();

        task::spawn_blocking(move || {
            processor.process_definitions(&tree, &path)
        })
        .await??
    };

    // Step 3: Resolve calls (blocking)
    let calls = {
        let call_processor = self.call_processor.clone();

        task::spawn_blocking(move || {
            call_processor.resolve_calls(&definitions)
        })
        .await??
    };

    // Step 4: Store in database (async I/O)
    self.db.store_analysis(&path, &definitions, &calls).await?;

    Ok(FileAnalysis {
        definitions,
        calls,
    })
}
```

**Pattern**: Alternate between `spawn_blocking` for CPU work and async for I/O.

## Pattern 5: Background Job Processing

Long-running indexing jobs using background tasks:

```rust
pub async fn start_indexing_job(
    &self,
    project_id: u64,
    files: Vec<PathBuf>,
) -> Result<JobId, CodeAnalysisError> {
    let job_id = self.create_job(project_id).await?;

    // Spawn background task (doesn't block request)
    let parser = self.parser.clone();
    let db = self.db.clone();
    let ws_sender = self.websocket_manager.clone();

    tokio::spawn(async move {
        let mut progress = 0;
        let total = files.len();

        for file in files {
            // Parse file (spawn_blocking)
            match parser.parse_file(file.clone()).await {
                Ok(tree) => {
                    // Process and store (mix of blocking and async)
                    if let Err(e) = process_and_store(&tree, &file, &db).await {
                        log::error!("Failed to process {}: {}", file.display(), e);
                    }
                }
                Err(e) => {
                    log::error!("Failed to parse {}: {}", file.display(), e);
                }
            }

            // Update progress (async I/O)
            progress += 1;
            ws_sender.send_progress(job_id, progress, total).await;
        }

        // Mark job complete
        db.complete_job(job_id).await;
    });

    Ok(job_id)
}
```

## Thread Pool Configuration

Configure Tokio's blocking thread pool size:

```rust
// In main.rs
#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // Configure Tokio runtime
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(num_cpus::get())         // Async worker threads
        .max_blocking_threads(num_cpus::get() * 2)  // Blocking thread pool
        .thread_name("code-kb-worker")
        .enable_all()
        .build()
        .unwrap();

    runtime.block_on(async {
        // Start Actix-web server
        HttpServer::new(|| {
            App::new()
                .service(parse_handler)
                // ... other services
        })
        .bind(("0.0.0.0", 8080))?
        .run()
        .await
    })
}
```

**Guidelines**:
- **Async workers**: `num_cpus::get()` (for I/O concurrency)
- **Blocking threads**: `num_cpus::get() * 2` (for CPU-bound work)
- **Rationale**: Blocking threads can be oversubscribed since parsing tasks are often waiting on memory/cache

## When to Use What

| Operation | Pattern | Reason |
|-----------|---------|--------|
| File I/O | `tokio::fs` | Async I/O is efficient |
| Tree-sitter parse | `spawn_blocking` | CPU-bound, 10-100ms |
| AST traversal | `spawn_blocking` if >10ms | CPU-bound |
| Type inference | `spawn_blocking` | CPU-intensive |
| Database query (sqlx) | `async` | I/O-bound, has async driver |
| Redis query | `async` | I/O-bound, has async driver |
| FalkorDB ingestion | `spawn_blocking` | Large batch serialization is CPU-bound |
| HTTP API call | `async` (reqwest) | I/O-bound |
| WebSocket send | `async` | I/O-bound |
| Graph traversal | `spawn_blocking` if complex | Depends on query complexity |

## Common Pitfalls

### ❌ Pitfall 1: Forgetting `await` after `spawn_blocking`

```rust
// WRONG: Missing await
let tree = task::spawn_blocking(|| parser.parse(&source, None));
// tree is JoinHandle<Result<Tree>>, not Result<Tree>!

// CORRECT
let tree = task::spawn_blocking(|| parser.parse(&source, None))
    .await?  // Wait for blocking task and handle panic
    ?;       // Handle parse error
```

### ❌ Pitfall 2: Not handling `JoinError`

```rust
// WRONG: Panics not caught
let result = task::spawn_blocking(|| {
    panic!("Something went wrong!");
}).await?;  // This .await? only unwraps JoinError, panic still crashes

// CORRECT
let result = task::spawn_blocking(|| {
    // Catch panics and convert to Result
    std::panic::catch_unwind(|| {
        parser.parse(&source, None)
    })
    .map_err(|_| ParserError::Internal("Parser panicked".into()))
})
.await
.map_err(|e| ParserError::Internal(format!("Task join failed: {}", e)))?;
```

### ❌ Pitfall 3: Blocking in async context

```rust
// WRONG: std::fs blocks async runtime
pub async fn read_file(path: &Path) -> Result<Vec<u8>> {
    Ok(std::fs::read(path)?)  // ❌ Blocks async thread!
}

// CORRECT: Use tokio::fs
pub async fn read_file(path: &Path) -> Result<Vec<u8>> {
    Ok(tokio::fs::read(path).await?)  // ✅ Async I/O
}
```

### ❌ Pitfall 4: Overusing `spawn_blocking`

```rust
// WRONG: Unnecessary spawn_blocking for fast operations
pub async fn get_file_extension(path: &Path) -> Option<String> {
    task::spawn_blocking(move || {
        path.extension()?.to_str().map(String::from)
    }).await.ok()?
}

// CORRECT: Fast operations can stay in async context
pub async fn get_file_extension(path: &Path) -> Option<String> {
    path.extension()?.to_str().map(String::from)
}
```

**Rule of thumb**: Only use `spawn_blocking` if operation takes >10-100μs and is CPU-bound.

## Performance Benchmarks

Expected performance with proper async/sync integration:

| Operation | Sequential | Parallel (8 cores) | Speedup |
|-----------|------------|-------------------|---------|
| Parse 100 files | 5,000ms | 700ms | 7.1x |
| Analyze 1,000 files | 60,000ms | 8,500ms | 7.0x |
| Index 10,000 files | 600,000ms | 90,000ms | 6.7x |

**Scaling**: Near-linear speedup up to `num_cpus` due to:
- CPU-bound work properly isolated in blocking thread pool
- Async runtime remains responsive for I/O operations
- Efficient work distribution via `buffer_unordered`

## Testing Async/Sync Integration

### Unit Test: `spawn_blocking` behavior

```rust
#[tokio::test]
async fn test_spawn_blocking_parsing() {
    let parser = AsyncParser::new();
    let path = PathBuf::from("tests/fixtures/sample.py");

    let start = std::time::Instant::now();
    let result = parser.parse_file(path).await;
    let elapsed = start.elapsed();

    assert!(result.is_ok());
    assert!(elapsed.as_millis() < 200, "Parsing should be fast");
}
```

### Integration Test: Concurrent parsing

```rust
#[tokio::test]
async fn test_concurrent_parsing_performance() {
    let parser = Arc::new(AsyncParser::new());
    let files: Vec<_> = (0..100)
        .map(|i| PathBuf::from(format!("tests/fixtures/file_{}.py", i)))
        .collect();

    let start = std::time::Instant::now();
    let results = parser.parse_files_parallel(files).await;
    let elapsed = start.elapsed();

    let successes = results.iter().filter(|r| r.is_ok()).count();
    assert!(successes > 90, "Most files should parse successfully");

    // Should be much faster than sequential (100 * 50ms = 5000ms)
    assert!(
        elapsed.as_millis() < 1500,
        "Parallel parsing should be <1.5s, got {}ms",
        elapsed.as_millis()
    );
}
```

## Summary

**Key Takeaways**:

1. ✅ **Use `spawn_blocking`** for CPU-intensive Tree-sitter parsing
2. ✅ **Use `tokio::fs`** for file I/O operations
3. ✅ **Use async** for database and network operations
4. ✅ **Configure thread pools** properly: `max_blocking_threads = num_cpus * 2`
5. ✅ **Handle panics** in blocking tasks with proper error conversion
6. ✅ **Avoid blocking** the async runtime with sync operations
7. ✅ **Use `buffer_unordered`** for parallel processing with concurrency limits

**Anti-patterns to avoid**:
- ❌ Calling sync blocking operations directly in async functions
- ❌ Forgetting `.await` after `spawn_blocking`
- ❌ Not handling `JoinError` from task panics
- ❌ Overusing `spawn_blocking` for fast operations (<10μs)
- ❌ Using `std::fs` instead of `tokio::fs` for I/O

Following these patterns ensures the Code-KB backend remains responsive and performant under load.
