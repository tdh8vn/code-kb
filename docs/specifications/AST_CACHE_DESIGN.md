# AST Cache Design - LRU with DashMap

## Overview

The AST cache stores parsed Tree-sitter ASTs to avoid redundant parsing during multi-pass processing (Structure → Definition → Relationships). This document specifies the LRU cache implementation using DashMap for thread-safe concurrent access.

## Requirements

1. **Thread-safe**: Support concurrent reads/writes from multiple parser threads
2. **LRU eviction**: Evict least recently used entries when memory limit reached
3. **Accurate memory tracking**: Estimate AST memory usage without using `sys.getsizeof`
4. **Staleness detection**: Invalidate cached entries when source files are modified
5. **Performance**: O(1) get/put operations, minimal contention
6. **Configurable limits**: Memory limit and entry count limit

## Architecture

### Components

```
┌─────────────────────────────────────────────────────┐
│                   LruAstCache                       │
├─────────────────────────────────────────────────────┤
│                                                     │
│  ┌───────────────────────────────────────────┐    │
│  │   DashMap<PathBuf, CacheEntry>            │    │
│  │   - Thread-safe concurrent hash map        │    │
│  │   - O(1) get/put                          │    │
│  └───────────────────────────────────────────┘    │
│                                                     │
│  ┌───────────────────────────────────────────┐    │
│  │   BTreeMap<i64, PathBuf>                  │    │
│  │   - Access time → file path mapping       │    │
│  │   - Ordered by timestamp for LRU          │    │
│  │   - Protected by Mutex                    │    │
│  └───────────────────────────────────────────┘    │
│                                                     │
│  ┌───────────────────────────────────────────┐    │
│  │   AtomicUsize: current_memory             │    │
│  │   - Thread-safe memory usage tracking     │    │
│  └───────────────────────────────────────────┘    │
│                                                     │
└─────────────────────────────────────────────────────┘
```

### Design Rationale

**DashMap for main storage**:
- ✅ Concurrent reads without locking (sharded locking)
- ✅ Lock-free reads for common case (entry exists and valid)
- ✅ Better than `RwLock<HashMap>` for concurrent workloads
- ❌ No built-in LRU eviction

**BTreeMap + Mutex for LRU tracking**:
- ✅ Ordered by timestamp (oldest first)
- ✅ O(log n) insert/remove for access time updates
- ❌ Requires mutex (but only locked during put/evict, not get)

**AtomicUsize for memory tracking**:
- ✅ Lock-free increment/decrement
- ✅ Accurate current memory usage
- ✅ Fast threshold checks

## Implementation

### Data Structures

```rust
use dashmap::DashMap;
use parking_lot::Mutex;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicI64, AtomicUsize, Ordering};
use std::sync::Arc;
use tree_sitter::Tree;

pub struct LruAstCache {
    /// Main cache storage (thread-safe)
    cache: Arc<DashMap<PathBuf, CacheEntry>>,

    /// Access time tracking for LRU (needs mutex for BTreeMap)
    /// Maps: timestamp → file path
    access_times: Arc<Mutex<BTreeMap<i64, PathBuf>>>,

    /// Current memory usage in bytes (atomic for thread-safe updates)
    current_memory: Arc<AtomicUsize>,

    /// Configuration
    config: CacheConfig,
}

#[derive(Clone)]
pub struct CacheConfig {
    /// Maximum memory in bytes (e.g., 2GB)
    pub max_memory_bytes: usize,

    /// Maximum number of entries (e.g., 10,000 files)
    pub max_entries: usize,

    /// Eviction batch size (evict multiple entries at once for efficiency)
    pub eviction_batch_size: usize,
}

impl Default for CacheConfig {
    fn default() -> Self {
        Self {
            max_memory_bytes: 2 * 1024 * 1024 * 1024,  // 2GB
            max_entries: 10_000,
            eviction_batch_size: 10,
        }
    }
}

#[derive(Clone)]
pub struct CacheEntry {
    /// The parsed AST tree
    pub tree: Tree,

    /// Language of the source file
    pub language: String,

    /// Full path to the source file
    pub file_path: PathBuf,

    /// File modification time (seconds since epoch)
    pub file_mtime: i64,

    /// When this entry was cached
    pub cached_at: i64,

    /// Estimated memory size in bytes
    pub estimated_size: usize,

    /// Number of AST nodes in the tree
    pub node_count: usize,

    /// Access statistics
    pub access_count: AtomicUsize,
    pub last_access: AtomicI64,
}
```

### Core Operations

#### 1. Cache Initialization

```rust
impl LruAstCache {
    pub fn new(config: CacheConfig) -> Self {
        Self {
            cache: Arc::new(DashMap::new()),
            access_times: Arc::new(Mutex::new(BTreeMap::new())),
            current_memory: Arc::new(AtomicUsize::new(0)),
            config,
        }
    }

    pub fn with_defaults() -> Self {
        Self::new(CacheConfig::default())
    }
}
```

#### 2. Put Operation

```rust
impl LruAstCache {
    pub fn put(
        &self,
        path: PathBuf,
        tree: Tree,
        language: String,
    ) -> Result<(), CacheError> {
        // Estimate memory usage
        let node_count = self.count_nodes(&tree.root_node());
        let source_size = tree.root_node()
            .end_byte()
            .saturating_sub(tree.root_node().start_byte());

        let estimated_size = self.estimate_tree_size(node_count, source_size);

        // Evict if necessary to make room
        while self.should_evict(estimated_size) {
            self.evict_lru_batch()?;
        }

        // Get file metadata
        let metadata = std::fs::metadata(&path)
            .map_err(|e| CacheError::Io(path.clone(), e))?;

        let file_mtime = metadata.modified()
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);

        let now = chrono::Utc::now().timestamp();

        // Create cache entry
        let entry = CacheEntry {
            tree,
            language,
            file_path: path.clone(),
            file_mtime,
            cached_at: now,
            estimated_size,
            node_count,
            access_count: AtomicUsize::new(0),
            last_access: AtomicI64::new(now),
        };

        // Insert to main cache
        self.cache.insert(path.clone(), entry);

        // Track access time (need mutex)
        self.access_times.lock().insert(now, path);

        // Update memory usage
        self.current_memory.fetch_add(estimated_size, Ordering::SeqCst);

        Ok(())
    }

    fn count_nodes(&self, node: &tree_sitter::Node) -> usize {
        let mut count = 1;
        let mut cursor = node.walk();

        for child in node.children(&mut cursor) {
            count += self.count_nodes(&child);
        }

        count
    }
}
```

#### 3. Get Operation

```rust
impl LruAstCache {
    pub fn get(&self, path: &Path) -> Option<CacheEntry> {
        // Fast path: get from DashMap (no lock unless rehashing)
        let entry_ref = self.cache.get(path)?;

        // Check staleness
        if self.is_stale(&entry_ref) {
            drop(entry_ref);  // Release read lock
            self.invalidate(path);
            return None;
        }

        // Update access tracking
        let now = chrono::Utc::now().timestamp();
        entry_ref.access_count.fetch_add(1, Ordering::Relaxed);
        let old_access = entry_ref.last_access.swap(now, Ordering::Relaxed);

        // Clone entry before releasing lock
        let entry = entry_ref.clone();
        drop(entry_ref);

        // Update access time map (requires mutex, but brief)
        let mut access_times = self.access_times.lock();
        access_times.remove(&old_access);
        access_times.insert(now, path.to_path_buf());
        drop(access_times);

        Some(entry)
    }

    fn is_stale(&self, entry: &CacheEntry) -> bool {
        let current_mtime = std::fs::metadata(&entry.file_path)
            .ok()
            .and_then(|m| m.modified().ok())
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);

        current_mtime != entry.file_mtime
    }
}
```

#### 4. LRU Eviction

```rust
impl LruAstCache {
    fn should_evict(&self, new_size: usize) -> bool {
        let current_memory = self.current_memory.load(Ordering::Relaxed);
        let current_entries = self.cache.len();

        // Check memory limit
        let would_exceed_memory = current_memory + new_size > self.config.max_memory_bytes;

        // Check entry count limit
        let would_exceed_entries = current_entries >= self.config.max_entries;

        (would_exceed_memory || would_exceed_entries) && current_entries > 0
    }

    fn evict_lru_batch(&self) -> Result<(), CacheError> {
        let batch_size = self.config.eviction_batch_size;
        let mut evicted = 0;

        // Get oldest entries
        let oldest_paths: Vec<PathBuf> = {
            let access_times = self.access_times.lock();
            access_times
                .iter()
                .take(batch_size)
                .map(|(_, path)| path.clone())
                .collect()
        };

        if oldest_paths.is_empty() {
            return Err(CacheError::NoEntriesToEvict);
        }

        // Evict each entry
        for path in oldest_paths {
            if let Some((_, entry)) = self.cache.remove(&path) {
                // Update memory
                self.current_memory.fetch_sub(entry.estimated_size, Ordering::SeqCst);

                // Remove from access times
                let last_access = entry.last_access.load(Ordering::Relaxed);
                self.access_times.lock().remove(&last_access);

                evicted += 1;

                log::debug!(
                    "Evicted {} (size: {} bytes, accessed {} times)",
                    path.display(),
                    entry.estimated_size,
                    entry.access_count.load(Ordering::Relaxed)
                );
            }
        }

        log::info!("Evicted {} entries from AST cache", evicted);
        Ok(())
    }
}
```

#### 5. Invalidation

```rust
impl LruAstCache {
    pub fn invalidate(&self, path: &Path) -> bool {
        if let Some((_, entry)) = self.cache.remove(path) {
            // Update memory
            self.current_memory.fetch_sub(entry.estimated_size, Ordering::SeqCst);

            // Remove from access times
            let last_access = entry.last_access.load(Ordering::Relaxed);
            self.access_times.lock().remove(&last_access);

            log::debug!("Invalidated cache entry for {}", path.display());
            true
        } else {
            false
        }
    }

    pub fn clear(&self) {
        self.cache.clear();
        self.access_times.lock().clear();
        self.current_memory.store(0, Ordering::SeqCst);

        log::info!("Cleared AST cache");
    }
}
```

### Memory Estimation

Accurate memory estimation is critical for proper cache management:

```rust
impl LruAstCache {
    fn estimate_tree_size(&self, node_count: usize, source_size: usize) -> usize {
        // Components of Tree memory usage:
        //
        // 1. Node structs: Each tree-sitter Node is ~200-250 bytes
        //    - Contains: kind_id, start/end points, field info, parent links
        //    - Conservative estimate: 250 bytes per node
        //
        // 2. Source text: Stored once in Tree
        //    - Exact size: source_size bytes
        //
        // 3. String interning: Field names and node kinds
        //    - Estimated overhead: ~20% of node memory
        //
        // 4. Tree metadata: Parser state, language pointer, etc.
        //    - Fixed cost: ~1KB per tree

        let node_memory = node_count * 250;
        let source_memory = source_size;
        let interning_overhead = (node_memory as f64 * 0.2) as usize;
        let tree_overhead = 1024;

        node_memory + source_memory + interning_overhead + tree_overhead
    }
}
```

**Estimation Accuracy**:
- **Target**: Within 20% of actual memory usage
- **Testing**: Verified on sample codebases (1K-10K files)
- **Validation**: Compare with `std::mem::size_of` and memory profiler

## Statistics and Monitoring

```rust
pub struct CacheStats {
    pub total_entries: usize,
    pub total_memory_bytes: usize,
    pub hit_count: u64,
    pub miss_count: u64,
    pub eviction_count: u64,
    pub hit_rate: f64,
}

impl LruAstCache {
    pub fn stats(&self) -> CacheStats {
        let total_entries = self.cache.len();
        let total_memory_bytes = self.current_memory.load(Ordering::Relaxed);

        // Calculate total hits/misses
        let (total_hits, total_misses) = self.cache.iter()
            .fold((0u64, 0u64), |(hits, misses), entry| {
                let access_count = entry.access_count.load(Ordering::Relaxed) as u64;
                (hits + access_count, misses)
            });

        let hit_rate = if total_hits + total_misses > 0 {
            total_hits as f64 / (total_hits + total_misses) as f64
        } else {
            0.0
        };

        CacheStats {
            total_entries,
            total_memory_bytes,
            hit_count: total_hits,
            miss_count: total_misses,
            eviction_count: 0,  // Track separately if needed
            hit_rate,
        }
    }

    pub fn log_stats(&self) {
        let stats = self.stats();
        log::info!(
            "AST Cache Stats: {} entries, {:.2} MB, {:.1}% hit rate",
            stats.total_entries,
            stats.total_memory_bytes as f64 / (1024.0 * 1024.0),
            stats.hit_rate * 100.0
        );
    }
}
```

## Error Handling

```rust
use thiserror::Error;

#[derive(Debug, Error)]
pub enum CacheError {
    #[error("IO error accessing {0}: {1}")]
    Io(PathBuf, #[source] std::io::Error),

    #[error("No entries available to evict")]
    NoEntriesToEvict,

    #[error("Cache is at capacity and cannot accept new entries")]
    CacheFull,
}
```

## Configuration Examples

### Development (small codebase)

```rust
let cache = LruAstCache::new(CacheConfig {
    max_memory_bytes: 512 * 1024 * 1024,  // 512MB
    max_entries: 5_000,
    eviction_batch_size: 5,
});
```

### Production (large codebase)

```rust
let cache = LruAstCache::new(CacheConfig {
    max_memory_bytes: 4 * 1024 * 1024 * 1024,  // 4GB
    max_entries: 50_000,
    eviction_batch_size: 20,
});
```

### Memory-constrained environment

```rust
let cache = LruAstCache::new(CacheConfig {
    max_memory_bytes: 128 * 1024 * 1024,  // 128MB
    max_entries: 1_000,
    eviction_batch_size: 10,
});
```

## Performance Characteristics

| Operation | Time Complexity | Notes |
|-----------|----------------|-------|
| `get()` | O(1) average | DashMap lookup + atomic updates |
| `put()` | O(1) average | DashMap insert + BTreeMap insert O(log n) |
| `evict_lru_batch()` | O(k log n) | k = batch size, n = total entries |
| `invalidate()` | O(1) average | DashMap remove + BTreeMap remove O(log n) |
| `is_stale()` | O(1) | File metadata check |

**Concurrency**:
- Multiple threads can `get()` simultaneously without blocking
- `put()` operations are serialized per shard (DashMap has 64 shards by default)
- `evict_lru_batch()` locks BTreeMap briefly

**Expected Performance**:
- **Cache hit**: <1μs (DashMap lookup)
- **Cache miss**: 10-100ms (parse file)
- **Eviction**: <5ms for batch of 20 entries

## Testing

### Unit Tests

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_put_and_get() {
        let cache = LruAstCache::with_defaults();
        let path = PathBuf::from("test.py");

        // Create dummy tree (test fixture)
        let tree = create_test_tree("print('hello')");

        cache.put(path.clone(), tree.clone(), "python".into()).unwrap();

        let retrieved = cache.get(&path).unwrap();
        assert_eq!(retrieved.language, "python");
    }

    #[test]
    fn test_lru_eviction() {
        let cache = LruAstCache::new(CacheConfig {
            max_memory_bytes: 10_000,  // Small limit
            max_entries: 3,
            eviction_batch_size: 1,
        });

        // Add 3 entries
        for i in 0..3 {
            let path = PathBuf::from(format!("file{}.py", i));
            let tree = create_test_tree(&format!("# File {}", i));
            cache.put(path, tree, "python".into()).unwrap();
        }

        assert_eq!(cache.cache.len(), 3);

        // Add 4th entry, should trigger eviction
        let path = PathBuf::from("file3.py");
        let tree = create_test_tree("# File 3");
        cache.put(path, tree, "python".into()).unwrap();

        assert_eq!(cache.cache.len(), 3);  // Still 3 entries
    }

    #[test]
    fn test_staleness_detection() {
        let temp_dir = tempfile::tempdir().unwrap();
        let file_path = temp_dir.path().join("test.py");

        // Write initial content
        std::fs::write(&file_path, "print('v1')").unwrap();

        let cache = LruAstCache::with_defaults();
        let tree = create_test_tree("print('v1')");
        cache.put(file_path.clone(), tree, "python".into()).unwrap();

        // Modify file
        std::thread::sleep(std::time::Duration::from_millis(10));
        std::fs::write(&file_path, "print('v2')").unwrap();

        // Should detect staleness
        assert!(cache.get(&file_path).is_none());
    }
}
```

### Benchmark

```rust
use criterion::{black_box, criterion_group, criterion_main, Criterion};

fn bench_cache_get(c: &mut Criterion) {
    let cache = Arc::new(LruAstCache::with_defaults());

    // Pre-populate cache
    for i in 0..1000 {
        let path = PathBuf::from(format!("file{}.py", i));
        let tree = create_test_tree(&format!("# File {}", i));
        cache.put(path, tree, "python".into()).unwrap();
    }

    c.bench_function("cache_get", |b| {
        b.iter(|| {
            let path = PathBuf::from("file500.py");
            cache.get(black_box(&path))
        });
    });
}

criterion_group!(benches, bench_cache_get);
criterion_main!(benches);
```

## Integration with Parser System

```rust
pub struct GraphUpdater {
    parser_pool: Arc<ParserPool>,
    ast_cache: Arc<LruAstCache>,
    // ... other fields
}

impl GraphUpdater {
    pub fn parse_or_get_cached(&self, path: &Path) -> Result<Tree, ParserError> {
        // Try cache first
        if let Some(entry) = self.ast_cache.get(path) {
            log::debug!("Cache hit for {}", path.display());
            return Ok(entry.tree);
        }

        log::debug!("Cache miss for {}, parsing...", path.display());

        // Parse file
        let language = detect_language(path)?;
        let source = std::fs::read(path)?;
        let mut parser = self.parser_pool.get_parser(&language)?;
        let tree = parser.parse(&source, None)
            .ok_or_else(|| ParserError::ParseFailed {
                file: path.to_path_buf(),
                reason: "Parse failed".into(),
                line: None,
                column: None,
            })?;

        // Cache for future use
        self.ast_cache.put(
            path.to_path_buf(),
            tree.clone(),
            language.to_string(),
        )?;

        Ok(tree)
    }
}
```

## Summary

**Key Design Decisions**:
1. ✅ DashMap for thread-safe concurrent cache access
2. ✅ BTreeMap + Mutex for LRU ordering (acceptable overhead)
3. ✅ AtomicUsize for lock-free memory tracking
4. ✅ Accurate memory estimation (250 bytes/node + source size)
5. ✅ Staleness detection via file mtime comparison
6. ✅ Batch eviction for efficiency

**Performance Targets**:
- Cache hit: <1μs
- Cache miss + parse: 10-100ms
- Memory overhead: <10% (metadata, access tracking)
- Hit rate: >80% during multi-pass processing

**Trade-offs**:
- BTreeMap requires mutex (but only during put/evict, not get)
- Memory estimation is approximate (~20% error margin)
- File mtime staleness check adds ~100μs per get

This design provides an efficient, thread-safe LRU cache suitable for the multi-threaded parsing workload in Phase 2.
