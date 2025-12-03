//! AST caching with LRU eviction and memory bounds.
//!
//! This module provides a bounded cache for parsed ASTs to avoid
//! re-parsing files during multi-pass processing.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, RwLock};

use super::language_config::Language;

/// Cached AST entry containing the tree and metadata.
#[derive(Debug)]
pub struct CachedAst {
    /// The parsed tree.
    pub tree: tree_sitter::Tree,
    /// The language of the source.
    pub language: Language,
    /// Source code bytes (for text extraction).
    pub source: Vec<u8>,
    /// Last access time (for LRU eviction).
    last_access: std::time::Instant,
    /// Estimated memory size in bytes.
    estimated_size: usize,
}

impl CachedAst {
    /// Create a new cached AST entry.
    pub fn new(tree: tree_sitter::Tree, language: Language, source: Vec<u8>) -> Self {
        let estimated_size = estimate_tree_size(&tree) + source.len();
        Self {
            tree,
            language,
            source,
            last_access: std::time::Instant::now(),
            estimated_size,
        }
    }

    /// Update the last access time.
    fn touch(&mut self) {
        self.last_access = std::time::Instant::now();
    }

    /// Get the source as a string slice.
    pub fn source_str(&self) -> Option<&str> {
        std::str::from_utf8(&self.source).ok()
    }
}

/// Estimate the memory size of a tree-sitter tree.
fn estimate_tree_size(tree: &tree_sitter::Tree) -> usize {
    // Rough estimation based on node count
    // Each node is approximately 40-60 bytes
    let node_count = count_nodes(tree.root_node());
    node_count * 50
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
}

impl Default for AstCacheConfig {
    fn default() -> Self {
        Self {
            max_entries: 1000,
            max_memory_bytes: 500 * 1024 * 1024, // 500 MB
        }
    }
}

impl AstCacheConfig {
    /// Create a small cache for testing.
    pub fn small() -> Self {
        Self {
            max_entries: 10,
            max_memory_bytes: 10 * 1024 * 1024, // 10 MB
        }
    }

    /// Create a large cache for production.
    pub fn large() -> Self {
        Self {
            max_entries: 5000,
            max_memory_bytes: 2 * 1024 * 1024 * 1024, // 2 GB
        }
    }
}

/// Thread-safe bounded LRU cache for ASTs.
#[derive(Debug)]
pub struct AstCache {
    inner: RwLock<AstCacheInner>,
    config: AstCacheConfig,
}

#[derive(Debug)]
struct AstCacheInner {
    entries: HashMap<PathBuf, CachedAst>,
    total_memory: usize,
}

impl AstCache {
    /// Create a new AST cache with default configuration.
    pub fn new() -> Self {
        Self::with_config(AstCacheConfig::default())
    }

    /// Create a new AST cache with custom configuration.
    pub fn with_config(config: AstCacheConfig) -> Self {
        Self {
            inner: RwLock::new(AstCacheInner {
                entries: HashMap::new(),
                total_memory: 0,
            }),
            config,
        }
    }

    /// Insert an AST into the cache.
    pub fn insert(&self, path: PathBuf, tree: tree_sitter::Tree, language: Language, source: Vec<u8>) {
        let entry = CachedAst::new(tree, language, source);
        let entry_size = entry.estimated_size;

        let mut inner = self.inner.write().unwrap();

        // Evict entries if necessary
        self.evict_if_needed(&mut inner, entry_size);

        // Remove existing entry if present
        if let Some(old) = inner.entries.remove(&path) {
            inner.total_memory = inner.total_memory.saturating_sub(old.estimated_size);
        }

        // Insert new entry
        inner.total_memory += entry_size;
        inner.entries.insert(path, entry);
    }

    /// Get a cached AST, updating access time.
    pub fn get(&self, path: &Path) -> Option<AstCacheRef> {
        // First check if it exists with a read lock
        {
            let inner = self.inner.read().unwrap();
            if !inner.entries.contains_key(path) {
                return None;
            }
        }

        // Update access time with write lock
        let mut inner = self.inner.write().unwrap();
        if let Some(entry) = inner.entries.get_mut(path) {
            entry.touch();
            // Return a reference that holds the lock
            // Note: In a real implementation, you'd want to avoid holding the lock
            // This is a simplified version
            Some(AstCacheRef {
                path: path.to_path_buf(),
            })
        } else {
            None
        }
    }

    /// Check if a path is cached.
    pub fn contains(&self, path: &Path) -> bool {
        let inner = self.inner.read().unwrap();
        inner.entries.contains_key(path)
    }

    /// Remove an entry from the cache.
    pub fn remove(&self, path: &Path) -> bool {
        let mut inner = self.inner.write().unwrap();
        if let Some(entry) = inner.entries.remove(path) {
            inner.total_memory = inner.total_memory.saturating_sub(entry.estimated_size);
            true
        } else {
            false
        }
    }

    /// Clear the entire cache.
    pub fn clear(&self) {
        let mut inner = self.inner.write().unwrap();
        inner.entries.clear();
        inner.total_memory = 0;
    }

    /// Get cache statistics.
    pub fn stats(&self) -> CacheStats {
        let inner = self.inner.read().unwrap();
        CacheStats {
            entry_count: inner.entries.len(),
            total_memory_bytes: inner.total_memory,
            max_entries: self.config.max_entries,
            max_memory_bytes: self.config.max_memory_bytes,
        }
    }

    /// Get the cached tree and source for a path.
    /// 
    /// This is the main method for accessing cached ASTs.
    pub fn get_tree_and_source(&self, path: &Path) -> Option<(tree_sitter::Tree, Language, Vec<u8>)> {
        let mut inner = self.inner.write().unwrap();
        if let Some(entry) = inner.entries.get_mut(path) {
            entry.touch();
            // Clone the tree - tree-sitter trees are cheap to clone
            Some((entry.tree.clone(), entry.language, entry.source.clone()))
        } else {
            None
        }
    }

    /// Evict entries until we have room for a new entry.
    fn evict_if_needed(&self, inner: &mut AstCacheInner, new_entry_size: usize) {
        // Check if we need to evict
        let would_exceed_entries = inner.entries.len() >= self.config.max_entries;
        let would_exceed_memory = inner.total_memory + new_entry_size > self.config.max_memory_bytes;

        if !would_exceed_entries && !would_exceed_memory {
            return;
        }

        // Find entries to evict (LRU policy)
        let mut entries_by_access: Vec<_> = inner
            .entries
            .iter()
            .map(|(path, entry)| (path.clone(), entry.last_access, entry.estimated_size))
            .collect();

        // Sort by access time (oldest first)
        entries_by_access.sort_by_key(|(_, time, _)| *time);

        // Evict oldest entries until we have room
        let mut freed_memory = 0;
        let mut evict_count = 0;
        let target_memory = self.config.max_memory_bytes.saturating_sub(new_entry_size);
        let target_entries = self.config.max_entries.saturating_sub(1);

        for (path, _, size) in entries_by_access {
            if inner.entries.len() - evict_count <= target_entries
                && inner.total_memory - freed_memory <= target_memory
            {
                break;
            }

            if inner.entries.remove(&path).is_some() {
                freed_memory += size;
                evict_count += 1;
            }
        }

        inner.total_memory = inner.total_memory.saturating_sub(freed_memory);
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

    fn create_test_tree(source: &str) -> (tree_sitter::Tree, Vec<u8>) {
        let pool = ParserPool::new();
        let bytes = source.as_bytes().to_vec();
        let tree = pool.parse(Language::Python, &bytes).unwrap();
        (tree, bytes)
    }

    #[test]
    fn test_cache_insert_and_get() {
        let cache = AstCache::new();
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
        let cache = AstCache::new();
        let (tree, source) = create_test_tree("x = 1");
        let path = PathBuf::from("/test/file.py");

        cache.insert(path.clone(), tree, Language::Python, source);
        assert!(cache.contains(&path));

        cache.remove(&path);
        assert!(!cache.contains(&path));
    }

    #[test]
    fn test_cache_clear() {
        let cache = AstCache::new();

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
    }

    #[test]
    fn test_cache_stats() {
        let cache = AstCache::new();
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

        let cache = new_shared_cache();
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
}
