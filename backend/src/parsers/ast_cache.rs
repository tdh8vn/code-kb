//! AST caching with LRU eviction and memory bounds.
//!
//! This module provides a bounded cache for parsed ASTs to avoid
//! re-parsing files during multi-pass processing.
//!
//! ## Architecture
//!
//! Uses DashMap for concurrent sharded access with:
//! - `DashMap<PathBuf, CacheEntry>` - Main storage (sharded, O(1) access)
//! - `BTreeMap<i64, PathBuf>` - LRU ordering by timestamp (O(1) oldest lookup)
//! - `AtomicUsize` - Lock-free memory tracking
//!
//! ## Features
//!
//! - **Concurrent access**: DashMap sharding allows parallel reads/writes
//! - **Staleness detection**: Checks file mtime to detect modified files
//! - **Batch eviction**: Evicts multiple entries at once for efficiency
//! - **Accurate memory estimation**: ~250 bytes/node + source + overhead

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicI64, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::SystemTime;

use chrono::Utc;
use dashmap::DashMap;

use super::language_config::Language;

/// Cached AST entry containing the tree and metadata.
///
/// Enhanced with staleness detection and atomic access tracking.
#[derive(Debug)]
pub struct CacheEntry {
    /// The parsed tree.
    pub tree: tree_sitter::Tree,
    /// The language of the source.
    pub language: Language,
    /// Source code bytes (for text extraction).
    pub source: Vec<u8>,
    /// Original file path.
    pub file_path: PathBuf,
    /// File modification time at cache time (for staleness detection).
    pub file_mtime: SystemTime,
    /// When this entry was cached.
    pub cached_at: std::time::Instant,
    /// Estimated memory size in bytes.
    pub estimated_size: usize,
    /// Number of AST nodes in the tree.
    pub node_count: usize,
    /// Access count (atomic for lock-free updates).
    pub access_count: AtomicU64,
    /// Last access timestamp in nanoseconds (atomic for lock-free updates).
    pub last_access_ns: AtomicI64,
}

impl CacheEntry {
    /// Get the source as a string slice.
    pub fn source_str(&self) -> Option<&str> {
        std::str::from_utf8(&self.source).ok()
    }
}

/// Thread-safe cache statistics counters.
#[derive(Debug, Default)]
struct CacheStatistics {
    hits: AtomicU64,
    misses: AtomicU64,
    evictions: AtomicU64,
    staleness_invalidations: AtomicU64,
}

/// Estimate the memory size of a tree-sitter tree.
///
/// Components of Tree memory usage:
/// 1. Node structs: Each tree-sitter Node is ~200-250 bytes
///    (kind_id, start/end points, field info, parent links)
/// 2. Source text: Stored separately, passed as source_size
/// 3. String interning: Field names and node kinds (~20% overhead)
/// 4. Tree metadata: Parser state, language pointer (~1KB per tree)
fn estimate_tree_size(tree: &tree_sitter::Tree, source_size: usize) -> usize {
    let node_count = count_nodes(tree.root_node());
    let node_memory = node_count * 250;
    let interning_overhead = (node_memory as f64 * 0.2) as usize;
    let tree_overhead = 1024;
    node_memory + source_size + interning_overhead + tree_overhead
}

fn count_nodes(node: tree_sitter::Node) -> usize {
    let mut count = 1;
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        count += count_nodes(child);
    }
    count
}

/// Configuration for the AST cache.
#[derive(Debug, Clone)]
pub struct AstCacheConfig {
    /// Maximum number of entries in the cache.
    pub max_entries: usize,
    /// Maximum memory usage in bytes.
    pub max_memory_bytes: usize,
    /// Number of entries to evict at once (for efficiency).
    pub eviction_batch_size: usize,
    /// Whether to check file staleness on get().
    pub check_staleness: bool,
}

impl Default for AstCacheConfig {
    fn default() -> Self {
        Self {
            max_entries: 1000,
            max_memory_bytes: 500 * 1024 * 1024, // 500 MB
            eviction_batch_size: 10,
            check_staleness: true,
        }
    }
}

impl AstCacheConfig {
    /// Create a small cache for testing.
    pub fn small() -> Self {
        Self {
            max_entries: 10,
            max_memory_bytes: 10 * 1024 * 1024, // 10 MB
            eviction_batch_size: 2,
            check_staleness: true,
        }
    }

    /// Create a large cache for production.
    pub fn large() -> Self {
        Self {
            max_entries: 5000,
            max_memory_bytes: 2 * 1024 * 1024 * 1024, // 2 GB
            eviction_batch_size: 20,
            check_staleness: true,
        }
    }

    /// Disable staleness checking (for testing or read-only scenarios).
    pub fn without_staleness_check(mut self) -> Self {
        self.check_staleness = false;
        self
    }
}

/// Thread-safe bounded LRU cache for ASTs using DashMap.
///
/// Key improvements over RwLock<HashMap>:
/// - Sharded concurrent access (no global lock for reads)
/// - Atomic access tracking (lock-free hit/miss counting)
/// - File staleness detection (mtime comparison)
/// - Better memory estimation (~250 bytes/node)
/// - Batch LRU eviction
pub struct AstCache {
    /// Main cache storage (thread-safe, sharded).
    cache: DashMap<PathBuf, CacheEntry>,
    /// Access time tracking for LRU (timestamp_ns -> file path).
    access_times: Mutex<BTreeMap<i64, PathBuf>>,
    /// Current memory usage in bytes (atomic).
    current_memory: AtomicUsize,
    /// Configuration.
    config: AstCacheConfig,
    /// Cache statistics.
    stats: CacheStatistics,
}

// Manual Debug implementation since DashMap doesn't derive Debug well
impl std::fmt::Debug for AstCache {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AstCache")
            .field("entry_count", &self.cache.len())
            .field("current_memory", &self.current_memory.load(Ordering::Relaxed))
            .field("config", &self.config)
            .finish()
    }
}

impl AstCache {
    /// Create a new AST cache with default configuration.
    pub fn new() -> Self {
        Self::with_config(AstCacheConfig::default())
    }

    /// Create a new AST cache with custom configuration.
    pub fn with_config(config: AstCacheConfig) -> Self {
        Self {
            cache: DashMap::new(),
            access_times: Mutex::new(BTreeMap::new()),
            current_memory: AtomicUsize::new(0),
            config,
            stats: CacheStatistics::default(),
        }
    }

    /// Insert an AST into the cache.
    pub fn insert(
        &self,
        path: PathBuf,
        tree: tree_sitter::Tree,
        language: Language,
        source: Vec<u8>,
    ) {
        // Get file modification time for staleness detection
        let file_mtime = std::fs::metadata(&path)
            .and_then(|m| m.modified())
            .unwrap_or(SystemTime::UNIX_EPOCH);

        // Calculate memory estimate with accurate formula
        let node_count = count_nodes(tree.root_node());
        let estimated_size = estimate_tree_size(&tree, source.len());

        // Evict entries if necessary
        while self.should_evict(estimated_size) {
            if !self.evict_lru_batch() {
                break; // No more entries to evict
            }
        }

        // Remove old entry if exists (update memory tracking)
        if let Some((_, old_entry)) = self.cache.remove(&path) {
            self.current_memory
                .fetch_sub(old_entry.estimated_size, Ordering::SeqCst);
            let old_access = old_entry.last_access_ns.load(Ordering::Relaxed);
            if let Ok(mut access_times) = self.access_times.lock() {
                access_times.remove(&old_access);
            }
        }

        let now_ns = Utc::now().timestamp_nanos_opt().unwrap_or(0);

        let entry = CacheEntry {
            tree,
            language,
            source,
            file_path: path.clone(),
            file_mtime,
            cached_at: std::time::Instant::now(),
            estimated_size,
            node_count,
            access_count: AtomicU64::new(0),
            last_access_ns: AtomicI64::new(now_ns),
        };

        // Insert to DashMap (sharded, minimal contention)
        self.cache.insert(path.clone(), entry);

        // Track access time for LRU
        if let Ok(mut access_times) = self.access_times.lock() {
            access_times.insert(now_ns, path);
        }

        // Update memory counter (atomic)
        self.current_memory.fetch_add(estimated_size, Ordering::SeqCst);
    }

    /// Get a cached AST reference, updating access time.
    pub fn get(&self, path: &Path) -> Option<AstCacheRef> {
        if self.cache.contains_key(path) {
            Some(AstCacheRef {
                path: path.to_path_buf(),
            })
        } else {
            None
        }
    }

    /// Check if a path is cached.
    pub fn contains(&self, path: &Path) -> bool {
        self.cache.contains_key(path)
    }

    /// Remove an entry from the cache.
    pub fn remove(&self, path: &Path) -> bool {
        self.invalidate(path)
    }

    /// Clear the entire cache.
    pub fn clear(&self) {
        self.cache.clear();
        if let Ok(mut access_times) = self.access_times.lock() {
            access_times.clear();
        }
        self.current_memory.store(0, Ordering::SeqCst);
    }

    /// Get cache statistics.
    pub fn stats(&self) -> CacheStats {
        CacheStats {
            entry_count: self.cache.len(),
            total_memory_bytes: self.current_memory.load(Ordering::Relaxed),
            max_entries: self.config.max_entries,
            max_memory_bytes: self.config.max_memory_bytes,
            hit_count: self.stats.hits.load(Ordering::Relaxed),
            miss_count: self.stats.misses.load(Ordering::Relaxed),
            eviction_count: self.stats.evictions.load(Ordering::Relaxed),
        }
    }

    /// Get the cached tree and source for a path.
    ///
    /// This is the main method for accessing cached ASTs.
    /// Returns None if:
    /// - Entry doesn't exist
    /// - Entry is stale (file was modified since caching)
    pub fn get_tree_and_source(&self, path: &Path) -> Option<(tree_sitter::Tree, Language, Vec<u8>)> {
        // Fast path: DashMap lookup (sharded, usually no blocking)
        let entry_ref = match self.cache.get(path) {
            Some(r) => r,
            None => {
                self.stats.misses.fetch_add(1, Ordering::Relaxed);
                return None;
            }
        };

        // Check staleness if configured
        if self.config.check_staleness && self.is_stale(&entry_ref) {
            drop(entry_ref); // Release DashMap shard lock before modifying
            self.invalidate(path);
            self.stats
                .staleness_invalidations
                .fetch_add(1, Ordering::Relaxed);
            self.stats.misses.fetch_add(1, Ordering::Relaxed);
            return None;
        }

        // Update access tracking (atomics, no lock needed for entry)
        let now_ns = Utc::now().timestamp_nanos_opt().unwrap_or(0);
        entry_ref.access_count.fetch_add(1, Ordering::Relaxed);
        let old_access = entry_ref.last_access_ns.swap(now_ns, Ordering::Relaxed);

        // Clone data before releasing shard lock
        let tree = entry_ref.tree.clone();
        let language = entry_ref.language;
        let source = entry_ref.source.clone();

        drop(entry_ref);

        // Update access_times BTreeMap (brief mutex lock)
        if let Ok(mut access_times) = self.access_times.lock() {
            access_times.remove(&old_access);
            access_times.insert(now_ns, path.to_path_buf());
        }

        self.stats.hits.fetch_add(1, Ordering::Relaxed);
        Some((tree, language, source))
    }

    /// Check if cache would exceed limits with new entry.
    fn should_evict(&self, new_size: usize) -> bool {
        let current_memory = self.current_memory.load(Ordering::Relaxed);
        let current_entries = self.cache.len();

        (current_memory + new_size > self.config.max_memory_bytes
            || current_entries >= self.config.max_entries)
            && current_entries > 0
    }

    /// Evict a batch of LRU entries.
    fn evict_lru_batch(&self) -> bool {
        let batch_size = self.config.eviction_batch_size;

        // Get oldest entries from BTreeMap (ordered by timestamp)
        let oldest_paths: Vec<PathBuf> = {
            let access_times = match self.access_times.lock() {
                Ok(guard) => guard,
                Err(_) => return false,
            };
            access_times
                .iter()
                .take(batch_size)
                .map(|(_, path)| path.clone())
                .collect()
        };

        if oldest_paths.is_empty() {
            return false;
        }

        // Evict each entry
        for path in oldest_paths {
            if let Some((_, entry)) = self.cache.remove(&path) {
                self.current_memory
                    .fetch_sub(entry.estimated_size, Ordering::SeqCst);
                let last_access = entry.last_access_ns.load(Ordering::Relaxed);
                if let Ok(mut access_times) = self.access_times.lock() {
                    access_times.remove(&last_access);
                }
                self.stats.evictions.fetch_add(1, Ordering::Relaxed);
            }
        }

        true
    }

    /// Check if a cache entry is stale (file was modified since caching).
    fn is_stale(&self, entry: &CacheEntry) -> bool {
        let current_mtime = std::fs::metadata(&entry.file_path)
            .and_then(|m| m.modified())
            .unwrap_or(SystemTime::UNIX_EPOCH);

        current_mtime != entry.file_mtime
    }

    /// Invalidate a cached entry (used for staleness or explicit removal).
    fn invalidate(&self, path: &Path) -> bool {
        if let Some((_, entry)) = self.cache.remove(path) {
            self.current_memory
                .fetch_sub(entry.estimated_size, Ordering::SeqCst);
            let last_access = entry.last_access_ns.load(Ordering::Relaxed);
            if let Ok(mut access_times) = self.access_times.lock() {
                access_times.remove(&last_access);
            }
            true
        } else {
            false
        }
    }
}

impl Default for AstCache {
    fn default() -> Self {
        Self::new()
    }
}

/// Reference to a cached AST entry.
#[derive(Debug)]
pub struct AstCacheRef {
    pub path: PathBuf,
}

/// Cache statistics.
#[derive(Debug, Clone)]
pub struct CacheStats {
    pub entry_count: usize,
    pub total_memory_bytes: usize,
    pub max_entries: usize,
    pub max_memory_bytes: usize,
    /// Number of cache hits.
    pub hit_count: u64,
    /// Number of cache misses.
    pub miss_count: u64,
    /// Number of entries evicted.
    pub eviction_count: u64,
}

impl CacheStats {
    /// Memory usage as a percentage.
    pub fn memory_usage_percent(&self) -> f64 {
        if self.max_memory_bytes == 0 {
            0.0
        } else {
            (self.total_memory_bytes as f64 / self.max_memory_bytes as f64) * 100.0
        }
    }

    /// Entry count as a percentage of max.
    pub fn entry_usage_percent(&self) -> f64 {
        if self.max_entries == 0 {
            0.0
        } else {
            (self.entry_count as f64 / self.max_entries as f64) * 100.0
        }
    }

    /// Cache hit rate as a percentage.
    pub fn hit_rate(&self) -> f64 {
        let total = self.hit_count + self.miss_count;
        if total == 0 {
            0.0
        } else {
            (self.hit_count as f64 / total as f64) * 100.0
        }
    }
}

/// Shared AST cache wrapped in an Arc for multi-threaded access.
pub type SharedAstCache = Arc<AstCache>;

/// Create a new shared AST cache.
pub fn new_shared_cache() -> SharedAstCache {
    Arc::new(AstCache::new())
}

/// Create a new shared AST cache with custom configuration.
pub fn new_shared_cache_with_config(config: AstCacheConfig) -> SharedAstCache {
    Arc::new(AstCache::with_config(config))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parsers::parser_pool::ParserPool;
    use std::fs;
    use tempfile::TempDir;

    fn create_test_tree(source: &str) -> (tree_sitter::Tree, Vec<u8>) {
        let pool = ParserPool::new();
        let bytes = source.as_bytes().to_vec();
        let tree = pool.parse(Language::Python, &bytes).unwrap();
        (tree, bytes)
    }

    fn create_temp_file(temp_dir: &TempDir, name: &str, content: &str) -> PathBuf {
        let path = temp_dir.path().join(name);
        fs::write(&path, content).unwrap();
        path
    }

    #[test]
    fn test_cache_insert_and_get() {
        let config = AstCacheConfig::default().without_staleness_check();
        let cache = AstCache::with_config(config);
        let (tree, source) = create_test_tree("def hello(): pass");
        let path = PathBuf::from("/test/file.py");

        cache.insert(path.clone(), tree, Language::Python, source);

        assert!(cache.contains(&path));
        let result = cache.get_tree_and_source(&path);
        assert!(result.is_some());

        let (_, lang, src) = result.unwrap();
        assert_eq!(lang, Language::Python);
        assert!(std::str::from_utf8(&src).unwrap().contains("hello"));
    }

    #[test]
    fn test_cache_remove() {
        let config = AstCacheConfig::default().without_staleness_check();
        let cache = AstCache::with_config(config);
        let (tree, source) = create_test_tree("x = 1");
        let path = PathBuf::from("/test/file.py");

        cache.insert(path.clone(), tree, Language::Python, source);
        assert!(cache.contains(&path));

        cache.remove(&path);
        assert!(!cache.contains(&path));
    }

    #[test]
    fn test_cache_clear() {
        let config = AstCacheConfig::default().without_staleness_check();
        let cache = AstCache::with_config(config);

        for i in 0..10 {
            let (tree, source) = create_test_tree(&format!("x = {}", i));
            let path = PathBuf::from(format!("/test/file{}.py", i));
            cache.insert(path, tree, Language::Python, source);
        }

        assert_eq!(cache.stats().entry_count, 10);

        cache.clear();
        assert_eq!(cache.stats().entry_count, 0);
        assert_eq!(cache.stats().total_memory_bytes, 0);
    }

    #[test]
    fn test_cache_eviction_by_entry_count() {
        let config = AstCacheConfig {
            max_entries: 3,
            max_memory_bytes: 100 * 1024 * 1024, // 100 MB
            eviction_batch_size: 1,
            check_staleness: false,
        };
        let cache = AstCache::with_config(config);

        // Insert 5 entries
        for i in 0..5 {
            let (tree, source) = create_test_tree(&format!("x = {}", i));
            let path = PathBuf::from(format!("/test/file{}.py", i));
            cache.insert(path, tree, Language::Python, source);
            // Small delay to ensure different access times
            std::thread::sleep(std::time::Duration::from_millis(1));
        }

        // Should have evicted to stay at max_entries
        assert!(cache.stats().entry_count <= 3);
        assert!(cache.stats().eviction_count > 0);
    }

    #[test]
    fn test_cache_stats() {
        let config = AstCacheConfig::default().without_staleness_check();
        let cache = AstCache::with_config(config);
        let (tree, source) = create_test_tree("def test(): pass");
        let path = PathBuf::from("/test.py");

        let initial_stats = cache.stats();
        assert_eq!(initial_stats.entry_count, 0);
        assert_eq!(initial_stats.total_memory_bytes, 0);

        cache.insert(path, tree, Language::Python, source);

        let stats = cache.stats();
        assert_eq!(stats.entry_count, 1);
        assert!(stats.total_memory_bytes > 0);
    }

    #[test]
    fn test_shared_cache() {
        let cache = new_shared_cache();
        let cache_clone = cache.clone();

        let (tree, source) = create_test_tree("shared = True");
        let path = PathBuf::from("/shared.py");

        cache.insert(path.clone(), tree, Language::Python, source);

        // Should be visible from clone
        assert!(cache_clone.contains(&path));
    }

    #[test]
    fn test_thread_safety() {
        use std::thread;

        let cache = Arc::new(AstCache::with_config(
            AstCacheConfig::default().without_staleness_check(),
        ));
        let mut handles = vec![];

        for i in 0..10 {
            let cache_clone = cache.clone();
            handles.push(thread::spawn(move || {
                let (tree, source) = create_test_tree(&format!("thread_{} = {}", i, i));
                let path = PathBuf::from(format!("/thread_{}.py", i));
                cache_clone.insert(path, tree, Language::Python, source);
            }));
        }

        for handle in handles {
            handle.join().unwrap();
        }

        assert_eq!(cache.stats().entry_count, 10);
    }

    #[test]
    fn test_staleness_detection() {
        let temp_dir = TempDir::new().unwrap();
        let path = create_temp_file(&temp_dir, "test.py", "print('v1')");

        let cache = AstCache::new(); // staleness check enabled by default
        let (tree, source) = create_test_tree("print('v1')");
        cache.insert(path.clone(), tree, Language::Python, source);

        // Verify initial cache hit
        assert!(cache.get_tree_and_source(&path).is_some());

        // Modify file (with delay for different mtime)
        std::thread::sleep(std::time::Duration::from_millis(10));
        fs::write(&path, "print('v2')").unwrap();

        // Should detect staleness and return None
        assert!(cache.get_tree_and_source(&path).is_none());

        // Verify staleness was tracked
        let stats = cache.stats();
        assert!(stats.miss_count > 0);
    }

    #[test]
    fn test_hit_rate_tracking() {
        let config = AstCacheConfig::default().without_staleness_check();
        let cache = AstCache::with_config(config);
        let (tree, source) = create_test_tree("x = 1");
        let path = PathBuf::from("/test.py");

        cache.insert(path.clone(), tree, Language::Python, source);

        // Generate some hits
        for _ in 0..5 {
            cache.get_tree_and_source(&path);
        }

        // Generate some misses
        let missing = PathBuf::from("/missing.py");
        for _ in 0..5 {
            cache.get_tree_and_source(&missing);
        }

        let stats = cache.stats();
        assert_eq!(stats.hit_count, 5);
        assert_eq!(stats.miss_count, 5);
        assert!((stats.hit_rate() - 50.0).abs() < 0.1);
    }

    #[test]
    fn test_memory_estimation_accuracy() {
        let config = AstCacheConfig::default().without_staleness_check();
        let cache = AstCache::with_config(config);

        // Insert a moderately sized tree
        let source_code = r#"
def calculate_sum(numbers):
    total = 0
    for n in numbers:
        total += n
    return total

class Calculator:
    def __init__(self):
        self.history = []

    def add(self, a, b):
        result = a + b
        self.history.append(result)
        return result
"#;
        let (tree, source) = create_test_tree(source_code);
        let path = PathBuf::from("/calculator.py");

        cache.insert(path, tree, Language::Python, source);

        let stats = cache.stats();
        // With 250 bytes/node estimation, should be significantly larger than old 50 bytes/node
        // This is a rough sanity check
        assert!(stats.total_memory_bytes > source_code.len());
    }
}
