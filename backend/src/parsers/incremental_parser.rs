//! Incremental parsing using Tree-sitter's edit API.
//!
//! This module provides efficient incremental parsing by:
//! - Computing minimal `InputEdit` from source diffs
//! - Using Tree-sitter's `tree.edit()` API for tree reuse
//! - Tracking file versions for cache invalidation
//!
//! ## REQ-2: Incremental Parsing
//!
//! Target: <100ms updates (30-100x speedup over full re-parse)
//!
//! ## Algorithm
//!
//! 1. Compare old and new source to find changed region
//! 2. Compute `InputEdit` with byte offsets and positions
//! 3. Apply edit to cached tree: `tree.edit(&input_edit)`
//! 4. Re-parse with old tree hint: `parser.parse(new_source, Some(&tree))`
//! 5. Tree-sitter reuses unchanged subtrees automatically
//!
//! ## Example
//!
//! ```rust,ignore
//! use code_graph_rag::parsers::{IncrementalParser, Language};
//!
//! let parser = IncrementalParser::new();
//! let path = Path::new("/src/main.py");
//!
//! // Initial parse
//! let tree1 = parser.parse_or_update(path, None, b"def foo(): pass", Language::Python)?;
//!
//! // Incremental update (30-100x faster for small edits)
//! let tree2 = parser.parse_or_update(path, Some(b"def foo(): pass"), b"def foo(): return 42", Language::Python)?;
//! ```

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Instant;

use dashmap::DashMap;
use tree_sitter::{InputEdit, Point, Tree};

use super::language_config::Language;
use super::parser_pool::ParserPool;
use super::error::{ParserError, ParserResult};

/// A versioned tree entry with source for incremental updates.
#[derive(Debug)]
pub struct VersionedTree {
    /// The parsed syntax tree.
    pub tree: Tree,
    /// The source code bytes.
    pub source: Vec<u8>,
    /// Version number (incremented on each update).
    pub version: u64,
    /// Language of the source.
    pub language: Language,
    /// Last update time.
    pub updated_at: Instant,
}

impl VersionedTree {
    /// Create a new versioned tree.
    pub fn new(tree: Tree, source: Vec<u8>, language: Language) -> Self {
        Self {
            tree,
            source,
            version: 1,
            language,
            updated_at: Instant::now(),
        }
    }

    /// Get source as string slice.
    pub fn source_str(&self) -> Option<&str> {
        std::str::from_utf8(&self.source).ok()
    }
}

/// Statistics for incremental parsing operations.
#[derive(Debug, Default)]
pub struct IncrementalStats {
    /// Number of full parses (no old tree available).
    pub full_parses: AtomicU64,
    /// Number of incremental updates.
    pub incremental_updates: AtomicU64,
    /// Total bytes saved by incremental parsing (estimated).
    pub bytes_reused: AtomicU64,
    /// Total parse time saved in microseconds (estimated).
    pub time_saved_us: AtomicU64,
}

impl IncrementalStats {
    /// Get snapshot of current stats.
    pub fn snapshot(&self) -> IncrementalStatsSnapshot {
        IncrementalStatsSnapshot {
            full_parses: self.full_parses.load(Ordering::Relaxed),
            incremental_updates: self.incremental_updates.load(Ordering::Relaxed),
            bytes_reused: self.bytes_reused.load(Ordering::Relaxed),
            time_saved_us: self.time_saved_us.load(Ordering::Relaxed),
        }
    }
}

/// Immutable snapshot of incremental parsing statistics.
#[derive(Debug, Clone)]
pub struct IncrementalStatsSnapshot {
    pub full_parses: u64,
    pub incremental_updates: u64,
    pub bytes_reused: u64,
    pub time_saved_us: u64,
}

impl IncrementalStatsSnapshot {
    /// Calculate incremental update ratio.
    pub fn incremental_ratio(&self) -> f64 {
        let total = self.full_parses + self.incremental_updates;
        if total == 0 {
            0.0
        } else {
            self.incremental_updates as f64 / total as f64
        }
    }
}

/// Incremental parser with versioned tree cache.
///
/// Uses Tree-sitter's incremental parsing API to efficiently
/// update syntax trees when source code changes.
pub struct IncrementalParser {
    /// Versioned tree cache (thread-safe).
    cache: Arc<DashMap<PathBuf, VersionedTree>>,
    /// Parser pool for parsing operations.
    parser_pool: ParserPool,
    /// Statistics.
    stats: IncrementalStats,
}

impl std::fmt::Debug for IncrementalParser {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("IncrementalParser")
            .field("cache_entries", &self.cache.len())
            .field("stats", &self.stats.snapshot())
            .finish()
    }
}

impl Default for IncrementalParser {
    fn default() -> Self {
        Self::new()
    }
}

impl IncrementalParser {
    /// Create a new incremental parser.
    pub fn new() -> Self {
        Self {
            cache: Arc::new(DashMap::new()),
            parser_pool: ParserPool::new(),
            stats: IncrementalStats::default(),
        }
    }

    /// Create with a shared parser pool.
    pub fn with_parser_pool(parser_pool: ParserPool) -> Self {
        Self {
            cache: Arc::new(DashMap::new()),
            parser_pool,
            stats: IncrementalStats::default(),
        }
    }

    /// Parse or incrementally update a file.
    ///
    /// If `old_source` is provided and matches the cached version,
    /// performs incremental parsing. Otherwise, does a full parse.
    ///
    /// # Arguments
    ///
    /// * `path` - File path (used as cache key)
    /// * `old_source` - Previous source code (if known)
    /// * `new_source` - New source code to parse
    /// * `language` - Programming language
    ///
    /// # Returns
    ///
    /// The parsed syntax tree.
    pub fn parse_or_update(
        &self,
        path: &Path,
        old_source: Option<&[u8]>,
        new_source: &[u8],
        language: Language,
    ) -> ParserResult<Tree> {
        // Check if we can do incremental update
        if let Some(old_src) = old_source {
            if let Some(mut entry) = self.cache.get_mut(path) {
                // Verify cached source matches old_source
                if entry.source == old_src && entry.language == language {
                    return self.incremental_update(path, &mut entry, new_source);
                }
            }
        }

        // Full parse
        self.full_parse(path, new_source, language)
    }

    /// Parse or update with automatic old source detection from cache.
    ///
    /// This is a convenience method that automatically uses the cached
    /// source as the old source if available.
    pub fn parse_or_update_auto(
        &self,
        path: &Path,
        new_source: &[u8],
        language: Language,
    ) -> ParserResult<Tree> {
        // Try to get old source from cache
        let old_source = self.cache.get(path).map(|e| e.source.clone());
        self.parse_or_update(path, old_source.as_deref(), new_source, language)
    }

    /// Perform incremental update using Tree-sitter's edit API.
    fn incremental_update(
        &self,
        path: &Path,
        entry: &mut dashmap::mapref::one::RefMut<PathBuf, VersionedTree>,
        new_source: &[u8],
    ) -> ParserResult<Tree> {
        let start_time = Instant::now();

        // Compute InputEdit from diff
        let edit = compute_input_edit(&entry.source, new_source);

        // Clone tree for editing (tree-sitter requires mutable access)
        let mut old_tree = entry.tree.clone();

        // Apply edit to tree
        old_tree.edit(&edit);

        // Parse with old tree hint
        let new_tree = self.parser_pool
            .parse_with_old_tree(entry.language, new_source, Some(&old_tree))
            .map_err(|e| ParserError::parse_failed(
                entry.language.name(),
                format!("Incremental parse failed for {:?}: {}", path, e)
            ))?;

        // Estimate bytes reused (unchanged portions)
        let changed_bytes = (edit.new_end_byte - edit.start_byte) as u64;
        let total_bytes = new_source.len() as u64;
        let reused_bytes = total_bytes.saturating_sub(changed_bytes);

        // Estimate time saved (rough: 1μs per 100 bytes that were reused)
        let estimated_time_saved = reused_bytes / 100;

        // Update stats
        self.stats.incremental_updates.fetch_add(1, Ordering::Relaxed);
        self.stats.bytes_reused.fetch_add(reused_bytes, Ordering::Relaxed);
        self.stats.time_saved_us.fetch_add(estimated_time_saved, Ordering::Relaxed);

        // Update cache entry
        entry.tree = new_tree.clone();
        entry.source = new_source.to_vec();
        entry.version += 1;
        entry.updated_at = Instant::now();

        log::debug!(
            "Incremental parse for {:?}: {} bytes changed, {} bytes reused, took {:?}",
            path,
            changed_bytes,
            reused_bytes,
            start_time.elapsed()
        );

        Ok(new_tree)
    }

    /// Perform a full parse (no incremental optimization).
    fn full_parse(
        &self,
        path: &Path,
        source: &[u8],
        language: Language,
    ) -> ParserResult<Tree> {
        let tree = self.parser_pool
            .parse(language, source)
            .map_err(|e| ParserError::parse_failed(
                language.name(),
                format!("Full parse failed for {:?}: {}", path, e)
            ))?;

        // Update stats
        self.stats.full_parses.fetch_add(1, Ordering::Relaxed);

        // Cache the result
        let versioned = VersionedTree::new(tree.clone(), source.to_vec(), language);
        self.cache.insert(path.to_path_buf(), versioned);

        log::debug!("Full parse for {:?}: {} bytes", path, source.len());

        Ok(tree)
    }

    /// Get the cached tree for a path.
    pub fn get_cached(&self, path: &Path) -> Option<Tree> {
        self.cache.get(path).map(|e| e.tree.clone())
    }

    /// Get the cached version for a path.
    pub fn get_version(&self, path: &Path) -> Option<u64> {
        self.cache.get(path).map(|e| e.version)
    }

    /// Remove a file from the cache.
    pub fn remove(&self, path: &Path) -> bool {
        self.cache.remove(path).is_some()
    }

    /// Clear the entire cache.
    pub fn clear(&self) {
        self.cache.clear();
    }

    /// Get current cache size.
    pub fn cache_size(&self) -> usize {
        self.cache.len()
    }

    /// Get statistics snapshot.
    pub fn stats(&self) -> IncrementalStatsSnapshot {
        self.stats.snapshot()
    }
}

/// Compute `InputEdit` from comparing old and new source.
///
/// This function finds the minimal edit region by:
/// 1. Finding the first byte that differs (start_byte)
/// 2. Finding the last byte that differs from the end
/// 3. Computing row/column positions for both old and new text
///
/// # Algorithm
///
/// ```text
/// old: "def foo():␣pass"
/// new: "def foo():␣return 42"
///
/// Find first diff:  position 11 ('p' vs 'r')
/// Find last diff:   old ends at 15, new ends at 20
///
/// InputEdit:
///   start_byte: 11
///   old_end_byte: 15
///   new_end_byte: 20
///   start_position: (0, 11)
///   old_end_position: (0, 15)
///   new_end_position: (0, 20)
/// ```
pub fn compute_input_edit(old_source: &[u8], new_source: &[u8]) -> InputEdit {
    // Find first differing byte
    let start_byte = old_source
        .iter()
        .zip(new_source.iter())
        .position(|(a, b)| a != b)
        .unwrap_or_else(|| old_source.len().min(new_source.len()));

    // Find last differing byte (from end)
    let old_suffix_len = old_source[start_byte..]
        .iter()
        .rev()
        .zip(new_source[start_byte..].iter().rev())
        .take_while(|(a, b)| a == b)
        .count();

    let old_end_byte = old_source.len() - old_suffix_len;
    let new_end_byte = new_source.len() - old_suffix_len;

    // Compute positions
    let start_position = byte_to_point(old_source, start_byte);
    let old_end_position = byte_to_point(old_source, old_end_byte);
    let new_end_position = byte_to_point(new_source, new_end_byte);

    InputEdit {
        start_byte,
        old_end_byte,
        new_end_byte,
        start_position,
        old_end_position,
        new_end_position,
    }
}

/// Convert a byte offset to a row/column Point.
///
/// Counts newlines to determine row, and counts bytes since
/// last newline to determine column.
fn byte_to_point(source: &[u8], byte_offset: usize) -> Point {
    let offset = byte_offset.min(source.len());
    let mut row = 0;
    let mut col = 0;

    for &byte in &source[..offset] {
        if byte == b'\n' {
            row += 1;
            col = 0;
        } else {
            col += 1;
        }
    }

    Point::new(row, col)
}

/// Compute multiple InputEdits for a batch of changes.
///
/// Useful when multiple edits are known (e.g., from a text editor).
pub fn compute_input_edits(changes: &[(usize, usize, &[u8])], old_source: &[u8]) -> Vec<InputEdit> {
    let mut edits = Vec::with_capacity(changes.len());
    let mut cumulative_offset: isize = 0;

    for &(start, old_len, new_text) in changes {
        let adjusted_start = (start as isize + cumulative_offset) as usize;
        let old_end = adjusted_start + old_len;
        let new_end = adjusted_start + new_text.len();

        let start_position = byte_to_point(old_source, start);
        let old_end_position = byte_to_point(old_source, start + old_len);

        // For new_end_position, we need to compute based on the new text
        let new_end_position = if new_text.is_empty() {
            start_position
        } else {
            let mut pos = start_position;
            for &byte in new_text {
                if byte == b'\n' {
                    pos.row += 1;
                    pos.column = 0;
                } else {
                    pos.column += 1;
                }
            }
            pos
        };

        edits.push(InputEdit {
            start_byte: adjusted_start,
            old_end_byte: old_end,
            new_end_byte: new_end,
            start_position,
            old_end_position,
            new_end_position,
        });

        cumulative_offset += new_text.len() as isize - old_len as isize;
    }

    edits
}

/// Shared incremental parser.
pub type SharedIncrementalParser = Arc<IncrementalParser>;

/// Create a new shared incremental parser.
pub fn new_shared_incremental_parser() -> SharedIncrementalParser {
    Arc::new(IncrementalParser::new())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_byte_to_point_single_line() {
        let source = b"def foo(): pass";
        assert_eq!(byte_to_point(source, 0), Point::new(0, 0));
        assert_eq!(byte_to_point(source, 4), Point::new(0, 4));
        assert_eq!(byte_to_point(source, 15), Point::new(0, 15));
    }

    #[test]
    fn test_byte_to_point_multiline() {
        let source = b"line1\nline2\nline3";
        assert_eq!(byte_to_point(source, 0), Point::new(0, 0));
        assert_eq!(byte_to_point(source, 5), Point::new(0, 5)); // newline char
        assert_eq!(byte_to_point(source, 6), Point::new(1, 0)); // start of line2
        assert_eq!(byte_to_point(source, 10), Point::new(1, 4)); // 'e' in line2
        assert_eq!(byte_to_point(source, 12), Point::new(2, 0)); // start of line3
    }

    #[test]
    fn test_compute_input_edit_append() {
        let old = b"def foo(): pass";
        let new = b"def foo(): pass\n# comment";

        let edit = compute_input_edit(old, new);

        assert_eq!(edit.start_byte, 15);
        assert_eq!(edit.old_end_byte, 15);
        assert_eq!(edit.new_end_byte, 25);
    }

    #[test]
    fn test_compute_input_edit_delete() {
        let old = b"def foo(): pass\n# comment";
        let new = b"def foo(): pass";

        let edit = compute_input_edit(old, new);

        assert_eq!(edit.start_byte, 15);
        assert_eq!(edit.old_end_byte, 25);
        assert_eq!(edit.new_end_byte, 15);
    }

    #[test]
    fn test_compute_input_edit_replace() {
        let old = b"def foo(): pass";
        let new = b"def foo(): return 42";

        let edit = compute_input_edit(old, new);

        assert_eq!(edit.start_byte, 11); // 'p' vs 'r'
        assert_eq!(edit.old_end_byte, 15); // end of 'pass'
        assert_eq!(edit.new_end_byte, 20); // end of 'return 42'
    }

    #[test]
    fn test_compute_input_edit_no_change() {
        let source = b"def foo(): pass";

        let edit = compute_input_edit(source, source);

        assert_eq!(edit.start_byte, 15);
        assert_eq!(edit.old_end_byte, 15);
        assert_eq!(edit.new_end_byte, 15);
    }

    #[test]
    fn test_compute_input_edit_insert_middle() {
        let old = b"foobar";
        let new = b"foo_NEW_bar";

        let edit = compute_input_edit(old, new);

        assert_eq!(edit.start_byte, 3); // first diff at position 3
        assert_eq!(edit.old_end_byte, 3); // old: nothing between foo and bar
        assert_eq!(edit.new_end_byte, 8); // new: _NEW_ inserted (5 chars)
    }

    #[test]
    fn test_compute_input_edit_multiline_positions() {
        let old = b"line1\nline2";
        let new = b"line1\nmodified_line2";

        let edit = compute_input_edit(old, new);

        // Algorithm finds minimal edit: insert "modified_" before "line2"
        // Both old and new end with "line2", so common suffix is 5 bytes
        // start_byte = 6 (first diff after "line1\n")
        // old_end_byte = 11 - 5 = 6 (nothing deleted)
        // new_end_byte = 20 - 5 = 15 ("modified_" inserted = 9 chars)
        assert_eq!(edit.start_position, Point::new(1, 0)); // change starts at line 2, col 0
        assert_eq!(edit.old_end_position, Point::new(1, 0)); // no deletion, just insertion point
        assert_eq!(edit.new_end_position, Point::new(1, 9)); // "modified_" = 9 chars inserted
    }

    #[test]
    fn test_incremental_parser_full_parse() {
        let parser = IncrementalParser::new();
        let path = Path::new("/test/file.py");
        let source = b"def hello(): pass";

        let tree = parser.parse_or_update(path, None, source, Language::Python).unwrap();

        assert!(!tree.root_node().has_error());
        assert_eq!(parser.cache_size(), 1);
        assert_eq!(parser.get_version(path), Some(1));
        assert_eq!(parser.stats().full_parses, 1);
        assert_eq!(parser.stats().incremental_updates, 0);
    }

    #[test]
    fn test_incremental_parser_incremental_update() {
        let parser = IncrementalParser::new();
        let path = Path::new("/test/file.py");
        let old_source = b"def hello(): pass";
        let new_source = b"def hello(): return 42";

        // First parse
        let _ = parser.parse_or_update(path, None, old_source, Language::Python).unwrap();

        // Incremental update
        let tree = parser.parse_or_update(path, Some(old_source), new_source, Language::Python).unwrap();

        assert!(!tree.root_node().has_error());
        assert_eq!(parser.get_version(path), Some(2));
        assert_eq!(parser.stats().full_parses, 1);
        assert_eq!(parser.stats().incremental_updates, 1);
    }

    #[test]
    fn test_incremental_parser_auto() {
        let parser = IncrementalParser::new();
        let path = Path::new("/test/file.py");

        // First parse
        let _ = parser.parse_or_update_auto(path, b"x = 1", Language::Python).unwrap();
        assert_eq!(parser.get_version(path), Some(1));

        // Auto-incremental update (uses cached source as old)
        let _ = parser.parse_or_update_auto(path, b"x = 2", Language::Python).unwrap();
        assert_eq!(parser.get_version(path), Some(2));
        assert_eq!(parser.stats().incremental_updates, 1);
    }

    #[test]
    fn test_incremental_parser_cache_miss() {
        let parser = IncrementalParser::new();
        let path = Path::new("/test/file.py");
        let old_source = b"def hello(): pass";
        let new_source = b"def hello(): return 42";

        // Try incremental update without cached tree (should fall back to full parse)
        let tree = parser.parse_or_update(path, Some(old_source), new_source, Language::Python).unwrap();

        assert!(!tree.root_node().has_error());
        assert_eq!(parser.stats().full_parses, 1);
        assert_eq!(parser.stats().incremental_updates, 0);
    }

    #[test]
    fn test_incremental_parser_source_mismatch() {
        let parser = IncrementalParser::new();
        let path = Path::new("/test/file.py");

        // First parse
        let _ = parser.parse_or_update(path, None, b"def foo(): pass", Language::Python).unwrap();

        // Try incremental update with wrong old_source (should fall back to full parse)
        let tree = parser.parse_or_update(
            path,
            Some(b"wrong source"),
            b"def bar(): pass",
            Language::Python,
        ).unwrap();

        assert!(!tree.root_node().has_error());
        // Should have done 2 full parses (first + fallback)
        assert_eq!(parser.stats().full_parses, 2);
        assert_eq!(parser.stats().incremental_updates, 0);
    }

    #[test]
    fn test_incremental_parser_remove() {
        let parser = IncrementalParser::new();
        let path = Path::new("/test/file.py");

        let _ = parser.parse_or_update(path, None, b"x = 1", Language::Python).unwrap();
        assert_eq!(parser.cache_size(), 1);

        assert!(parser.remove(path));
        assert_eq!(parser.cache_size(), 0);
        assert!(!parser.remove(path)); // Already removed
    }

    #[test]
    fn test_incremental_parser_clear() {
        let parser = IncrementalParser::new();

        for i in 0..5 {
            let path = PathBuf::from(format!("/test/file{}.py", i));
            let _ = parser.parse_or_update(&path, None, b"x = 1", Language::Python).unwrap();
        }

        assert_eq!(parser.cache_size(), 5);
        parser.clear();
        assert_eq!(parser.cache_size(), 0);
    }

    #[test]
    fn test_incremental_stats() {
        let stats = IncrementalStats::default();

        stats.full_parses.fetch_add(3, Ordering::Relaxed);
        stats.incremental_updates.fetch_add(7, Ordering::Relaxed);

        let snapshot = stats.snapshot();
        assert_eq!(snapshot.full_parses, 3);
        assert_eq!(snapshot.incremental_updates, 7);
        assert!((snapshot.incremental_ratio() - 0.7).abs() < 0.01);
    }

    #[test]
    fn test_compute_multiple_edits() {
        let old = b"hello world";
        let changes: Vec<(usize, usize, &[u8])> = vec![
            (0, 5, b"hi"),      // "hello" -> "hi"
            (6, 5, b"there"),   // "world" -> "there"
        ];

        let edits = compute_input_edits(&changes, old);

        assert_eq!(edits.len(), 2);
        assert_eq!(edits[0].start_byte, 0);
        assert_eq!(edits[1].start_byte, 3); // adjusted for previous edit
    }

    #[test]
    fn test_javascript_incremental() {
        let parser = IncrementalParser::new();
        let path = Path::new("/test/file.js");
        let old = b"const x = 1;";
        let new = b"const x = 42;";

        let _ = parser.parse_or_update(path, None, old, Language::JavaScript).unwrap();
        let tree = parser.parse_or_update(path, Some(old), new, Language::JavaScript).unwrap();

        assert!(!tree.root_node().has_error());
        assert_eq!(parser.stats().incremental_updates, 1);
    }

    #[test]
    fn test_large_file_incremental() {
        let parser = IncrementalParser::new();
        let path = Path::new("/test/large.py");

        // Generate a large file (1000 lines)
        let mut old_source = String::new();
        for i in 0..1000 {
            old_source.push_str(&format!("def func{}(): pass\n", i));
        }

        // Initial parse
        let _ = parser.parse_or_update(path, None, old_source.as_bytes(), Language::Python).unwrap();

        // Small edit at the end
        let mut new_source = old_source.clone();
        new_source.push_str("def new_func(): return 42\n");

        let start = std::time::Instant::now();
        let tree = parser.parse_or_update(
            path,
            Some(old_source.as_bytes()),
            new_source.as_bytes(),
            Language::Python,
        ).unwrap();
        let duration = start.elapsed();

        assert!(!tree.root_node().has_error());
        assert_eq!(parser.stats().incremental_updates, 1);

        // Should be very fast (< 100ms target from REQ-2)
        // In tests, typically < 10ms for this size
        assert!(duration.as_millis() < 100, "Incremental parse took {:?}", duration);
    }
}
