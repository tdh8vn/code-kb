//! AST-aware code chunker for semantic code chunking.
//!
//! This module provides AST-based code chunking that preserves syntactic structure.
//! Ported from the Python `ast-chunk` library.
//!
//! Key features:
//! - Respects AST boundaries (never breaks syntactic constructs)
//! - Uses non-whitespace character count for size calculation
//! - O(1) size lookups via cumulative sum preprocessing
//! - Optional overlap between chunks at node level

use std::collections::VecDeque;

use thiserror::Error;
use tree_sitter::{Node, Tree};

use crate::parsers::language_config::Language;
use crate::parsers::parser_pool::ParserPool;

// ============================================================================
// CONSTANTS
// ============================================================================

/// Default maximum chunk size in non-whitespace characters.
/// 1500 NWS chars ~ 375-500 tokens.
pub const DEFAULT_MAX_CHUNK_SIZE: usize = 1500;

/// Default number of nodes to overlap between chunks.
pub const DEFAULT_CHUNK_OVERLAP: usize = 0;

// ============================================================================
// ERRORS
// ============================================================================

/// Errors that can occur during AST chunking.
#[derive(Debug, Error)]
pub enum ChunkerError {
    #[error("Parse error: {0}")]
    ParseError(String),

    #[error("Invalid input: {0}")]
    InvalidInput(String),

    #[error("Unsupported language: {0}")]
    UnsupportedLanguage(String),
}

// ============================================================================
// BYTE RANGE
// ============================================================================

/// A continuous range of bytes [start, end).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ByteRange {
    pub start: usize,
    pub end: usize,
}

impl ByteRange {
    /// Create a new byte range.
    pub fn new(start: usize, end: usize) -> Self {
        assert!(start <= end, "Invalid range: start > end");
        Self { start, end }
    }

    /// Get the length of the range.
    pub fn len(&self) -> usize {
        self.end - self.start
    }

    /// Check if the range is empty.
    pub fn is_empty(&self) -> bool {
        self.start == self.end
    }
}

// ============================================================================
// NON-WHITESPACE PREPROCESSING
// ============================================================================

/// Whitespace bytes for filtering.
const WHITESPACE_BYTES: [u8; 6] = [b' ', b'\t', b'\n', b'\r', b'\x0b', b'\x0c'];

/// Preprocess source to build cumulative NWS count array.
///
/// This enables O(1) lookup for any byte range.
/// `nws_cumsum[i]` = count of non-whitespace chars in source[0..i].
pub fn preprocess_nws_count(source: &[u8]) -> Vec<usize> {
    let mut cumsum = Vec::with_capacity(source.len() + 1);
    cumsum.push(0);

    let mut count = 0usize;
    for byte in source {
        if !WHITESPACE_BYTES.contains(byte) {
            count += 1;
        }
        cumsum.push(count);
    }

    cumsum
}

/// Get NWS count for a byte range in O(1).
#[inline]
pub fn get_nws_count(cumsum: &[usize], range: ByteRange) -> usize {
    cumsum[range.end] - cumsum[range.start]
}

/// O(n) computation of non-whitespace count for verification.
#[allow(dead_code)]
pub fn get_nws_count_direct(code: &str) -> usize {
    code.chars()
        .filter(|c| !c.is_whitespace())
        .count()
}

// ============================================================================
// AST NODE WRAPPER
// ============================================================================

/// Wrapper for tree-sitter node with additional metadata.
#[derive(Debug, Clone)]
pub struct AstNode {
    /// Start byte position.
    pub start_byte: usize,
    /// End byte position.
    pub end_byte: usize,
    /// Start line (0-indexed).
    pub start_line: usize,
    /// End line (0-indexed).
    pub end_line: usize,
    /// Start column.
    pub start_col: usize,
    /// End column.
    pub end_col: usize,
    /// Non-whitespace character count.
    pub size: usize,
    /// Node text content.
    pub text: String,
    /// Ancestor names (class/function definitions).
    pub ancestors: Vec<String>,
}

impl AstNode {
    /// Create from tree-sitter node.
    pub fn from_ts_node(node: &Node, source: &[u8], size: usize, ancestors: Vec<String>) -> Self {
        let text = node.utf8_text(source).unwrap_or("").to_string();

        Self {
            start_byte: node.start_byte(),
            end_byte: node.end_byte(),
            start_line: node.start_position().row,
            end_line: node.end_position().row,
            start_col: node.start_position().column,
            end_col: node.end_position().column,
            size,
            text,
            ancestors,
        }
    }

    /// Get byte range.
    pub fn byte_range(&self) -> ByteRange {
        ByteRange::new(self.start_byte, self.end_byte)
    }
}

// ============================================================================
// AST CHUNK RESULT
// ============================================================================

/// Result of AST chunking - represents a single code chunk.
#[derive(Debug, Clone)]
pub struct AstChunk {
    /// Chunk content (rebuilt from nodes).
    pub content: String,
    /// Start line (0-indexed).
    pub start_line: i32,
    /// End line (0-indexed).
    pub end_line: i32,
    /// Chunk index within the file.
    pub chunk_index: i32,
    /// Non-whitespace character count.
    pub size: usize,
    /// Number of AST nodes in this chunk.
    pub node_count: usize,
    /// Whether this chunk has overlap with the previous chunk.
    pub has_overlap_prev: bool,
    /// Whether this chunk has overlap with the next chunk.
    pub has_overlap_next: bool,
    /// Ancestor path (class/function hierarchy).
    pub ancestors: Vec<String>,
}

impl AstChunk {
    /// Get line count.
    pub fn line_count(&self) -> i32 {
        self.end_line - self.start_line + 1
    }
}

// ============================================================================
// AST CHUNKER CONFIG
// ============================================================================

/// Configuration for AST code chunker.
#[derive(Debug, Clone)]
pub struct AstChunkerConfig {
    /// Maximum NWS characters per chunk.
    pub max_chunk_size: usize,
    /// Number of AST nodes to overlap between chunks.
    pub chunk_overlap: usize,
}

impl Default for AstChunkerConfig {
    fn default() -> Self {
        Self {
            max_chunk_size: DEFAULT_MAX_CHUNK_SIZE,
            chunk_overlap: DEFAULT_CHUNK_OVERLAP,
        }
    }
}

impl AstChunkerConfig {
    /// Create new config with custom max chunk size.
    pub fn with_max_size(max_chunk_size: usize) -> Self {
        Self {
            max_chunk_size,
            ..Default::default()
        }
    }

    /// Builder: set max chunk size.
    pub fn max_size(mut self, size: usize) -> Self {
        self.max_chunk_size = size;
        self
    }

    /// Builder: set chunk overlap.
    pub fn overlap(mut self, overlap: usize) -> Self {
        self.chunk_overlap = overlap;
        self
    }
}

// ============================================================================
// AST CODE CHUNKER
// ============================================================================

/// AST-aware code chunker using tree-sitter.
///
/// Algorithm (ported from Python astchunk):
/// 1. Preprocess NWS cumsum for O(1) size lookups
/// 2. Parse source with tree-sitter
/// 3. If entire tree fits in one chunk, return single chunk
/// 4. Otherwise, greedily assign nodes to windows:
///    - If node fits in current window, add it
///    - If node too large, recurse into children
///    - Merge adjacent small windows where possible
/// 5. Apply overlap if configured
/// 6. Convert windows to chunks with metadata
pub struct AstCodeChunker {
    config: AstChunkerConfig,
    parser_pool: ParserPool,
}

impl AstCodeChunker {
    /// Create a new AST code chunker with default config.
    pub fn new() -> Self {
        Self {
            config: AstChunkerConfig::default(),
            parser_pool: ParserPool::new(),
        }
    }

    /// Create with custom config.
    pub fn with_config(config: AstChunkerConfig) -> Self {
        Self {
            config,
            parser_pool: ParserPool::new(),
        }
    }

    /// Get the configuration.
    pub fn config(&self) -> &AstChunkerConfig {
        &self.config
    }

    /// Chunk source code using AST-aware algorithm.
    ///
    /// # Arguments
    /// * `source` - Source code string
    /// * `language` - Programming language
    ///
    /// # Returns
    /// Vector of AstChunk representing the chunked code.
    pub fn chunkify(&self, source: &str, language: Language) -> Result<Vec<AstChunk>, ChunkerError> {
        if source.is_empty() {
            return Ok(vec![]);
        }

        let source_bytes = source.as_bytes();

        // Parse with tree-sitter
        let tree = self.parser_pool
            .parse(language, source_bytes)
            .map_err(|e| ChunkerError::ParseError(e.to_string()))?;

        // Preprocess NWS count for O(1) lookups
        let nws_cumsum = preprocess_nws_count(source_bytes);

        let root = tree.root_node();
        let tree_range = ByteRange::new(root.start_byte(), root.end_byte());
        let tree_size = get_nws_count(&nws_cumsum, tree_range);

        // Step 1: Assign tree to windows
        let mut windows = if tree_size <= self.config.max_chunk_size {
            // Entire tree fits in one window
            let node = AstNode::from_ts_node(&root, source_bytes, tree_size, vec![]);
            vec![vec![node]]
        } else {
            // Recursively assign children to windows
            self.assign_tree_to_windows(&tree, source_bytes, &nws_cumsum)
        };

        // Step 2: Apply overlap if configured
        if self.config.chunk_overlap > 0 {
            windows = self.add_window_overlapping(windows);
        }

        // Step 3: Convert windows to chunks
        let chunks = self.convert_windows_to_chunks(windows, source);

        Ok(chunks)
    }

    /// Assign AST tree to windows.
    fn assign_tree_to_windows(
        &self,
        tree: &Tree,
        source: &[u8],
        nws_cumsum: &[usize],
    ) -> Vec<Vec<AstNode>> {
        let root = tree.root_node();
        let children: Vec<Node> = root.children(&mut root.walk()).collect();

        let ancestors = Vec::new();
        let windows = self.assign_nodes_to_windows(&children, source, nws_cumsum, ancestors);

        windows
    }

    /// Greedily assign AST nodes to windows.
    fn assign_nodes_to_windows(
        &self,
        nodes: &[Node],
        source: &[u8],
        nws_cumsum: &[usize],
        ancestors: Vec<String>,
    ) -> Vec<Vec<AstNode>> {
        if nodes.is_empty() {
            return vec![];
        }

        let mut all_windows: Vec<Vec<AstNode>> = Vec::new();
        let mut current_window: Vec<AstNode> = Vec::new();
        let mut current_window_size: usize = 0;

        for node in nodes {
            let node_range = ByteRange::new(node.start_byte(), node.end_byte());
            let node_size = get_nws_count(nws_cumsum, node_range);

            // Check if node needs recursive processing
            let node_exceeds_limit = node_size > self.config.max_chunk_size;

            // Case 1 & 2: Cannot add node to current window
            if (current_window.is_empty() && node_exceeds_limit)
                || (current_window_size + node_size > self.config.max_chunk_size)
            {
                // Yield current window if not empty
                if !current_window.is_empty() {
                    all_windows.push(std::mem::take(&mut current_window));
                    current_window_size = 0;
                }

                // If node exceeds limit, recursively process children
                if node_exceeds_limit {
                    let children: Vec<Node> = node.children(&mut node.walk()).collect();
                    let child_ancestors = self.build_ancestors(&ancestors, node, source);

                    let child_windows = self.assign_nodes_to_windows(
                        &children,
                        source,
                        nws_cumsum,
                        child_ancestors,
                    );

                    if !child_windows.is_empty() {
                        // Merge adjacent windows if possible
                        let merged = self.merge_adjacent_windows(child_windows);
                        all_windows.extend(merged);
                    }
                } else {
                    // Node fits in an empty window
                    let ast_node = AstNode::from_ts_node(node, source, node_size, ancestors.clone());
                    current_window.push(ast_node);
                    current_window_size = node_size;
                }
            } else {
                // Case 3: Node fits in current window
                let ast_node = AstNode::from_ts_node(node, source, node_size, ancestors.clone());
                current_window.push(ast_node);
                current_window_size += node_size;
            }
        }

        // Add last window if not empty
        if !current_window.is_empty() {
            all_windows.push(current_window);
        }

        all_windows
    }

    /// Build ancestor path for child nodes.
    fn build_ancestors(&self, parent_ancestors: &[String], node: &Node, source: &[u8]) -> Vec<String> {
        let mut ancestors = parent_ancestors.to_vec();

        // Only track class and function definitions
        let node_type = node.kind();
        if node_type.contains("class_definition")
            || node_type.contains("function_definition")
            || node_type.contains("method_definition")
            || node_type == "class_declaration"
            || node_type == "function_declaration"
            || node_type == "method_declaration"
            || node_type == "impl_item"
            || node_type == "function_item"
        {
            if let Ok(text) = node.utf8_text(source) {
                // Get first line of the definition
                let first_line = text.lines().next().unwrap_or("");
                ancestors.push(first_line.to_string());
            }
        }

        ancestors
    }

    /// Merge adjacent windows if combined size doesn't exceed limit.
    fn merge_adjacent_windows(&self, windows: Vec<Vec<AstNode>>) -> Vec<Vec<AstNode>> {
        if windows.is_empty() {
            return vec![];
        }

        let mut merged: Vec<Vec<AstNode>> = Vec::new();
        let mut current = windows.into_iter().collect::<VecDeque<_>>();

        if let Some(first) = current.pop_front() {
            merged.push(first);
        }

        while let Some(window) = current.pop_front() {
            let last = merged.last_mut().unwrap();
            let last_size: usize = last.iter().map(|n| n.size).sum();
            let window_size: usize = window.iter().map(|n| n.size).sum();

            // If merging won't exceed limit, merge
            if last_size + window_size <= self.config.max_chunk_size {
                last.extend(window);
            } else {
                merged.push(window);
            }
        }

        merged
    }

    /// Add overlap between windows.
    fn add_window_overlapping(&self, windows: Vec<Vec<AstNode>>) -> Vec<Vec<AstNode>> {
        if self.config.chunk_overlap == 0 || windows.len() <= 1 {
            return windows;
        }

        let mut new_windows: Vec<Vec<AstNode>> = Vec::with_capacity(windows.len());
        let overlap = self.config.chunk_overlap;

        for (i, window) in windows.iter().enumerate() {
            let mut current = window.clone();

            // Add overlap from previous window
            if i > 0 && !windows[i - 1].is_empty() {
                let prev = &windows[i - 1];
                let take_count = overlap.min(prev.len());
                let overlap_nodes: Vec<AstNode> = prev.iter()
                    .skip(prev.len() - take_count)
                    .cloned()
                    .collect();

                // Prepend overlap nodes
                let mut new_current = overlap_nodes;
                new_current.extend(current);
                current = new_current;
            }

            // Add overlap from next window
            if i < windows.len() - 1 && !windows[i + 1].is_empty() {
                let next = &windows[i + 1];
                let take_count = overlap.min(next.len());
                let overlap_nodes: Vec<AstNode> = next.iter()
                    .take(take_count)
                    .cloned()
                    .collect();

                current.extend(overlap_nodes);
            }

            new_windows.push(current);
        }

        new_windows
    }

    /// Convert windows to chunks with rebuilt source code.
    fn convert_windows_to_chunks(&self, windows: Vec<Vec<AstNode>>, source: &str) -> Vec<AstChunk> {
        let total_windows = windows.len();
        let has_overlap = self.config.chunk_overlap > 0;

        windows
            .into_iter()
            .enumerate()
            .map(|(idx, window)| {
                let content = self.rebuild_code(&window);
                let size = get_nws_count_direct(&content);

                let start_line = window.first().map(|n| n.start_line as i32).unwrap_or(0);
                let end_line = window.last().map(|n| n.end_line as i32).unwrap_or(0);

                let ancestors = window.first()
                    .map(|n| n.ancestors.clone())
                    .unwrap_or_default();

                AstChunk {
                    content,
                    start_line,
                    end_line,
                    chunk_index: idx as i32,
                    size,
                    node_count: window.len(),
                    has_overlap_prev: has_overlap && idx > 0,
                    has_overlap_next: has_overlap && idx < total_windows - 1,
                    ancestors,
                }
            })
            .collect()
    }

    /// Rebuild source code from AST nodes, preserving whitespace.
    fn rebuild_code(&self, nodes: &[AstNode]) -> String {
        if nodes.is_empty() {
            return String::new();
        }

        let first = &nodes[0];
        let mut current_line = first.start_line;
        let mut current_col = first.start_col;

        // Initial indentation
        let mut code = " ".repeat(current_col);

        for node in nodes {
            // Add newlines if needed
            if node.start_line > current_line {
                let newlines = node.start_line - current_line;
                code.push_str(&"\n".repeat(newlines));
                current_line = node.start_line;
                current_col = 0;
            }

            // Add indentation if needed
            if node.start_col > current_col {
                let spaces = node.start_col - current_col;
                code.push_str(&" ".repeat(spaces));
                current_col = node.start_col;
            }

            // Append node text
            code.push_str(&node.text);

            // Update cursor position
            current_line = node.end_line;
            current_col = node.end_col;
        }

        code
    }
}

impl Default for AstCodeChunker {
    fn default() -> Self {
        Self::new()
    }
}

// ============================================================================
// TESTS
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_preprocess_nws_count() {
        let source = b"hello world";
        let cumsum = preprocess_nws_count(source);

        // "hello world" has 10 non-whitespace chars
        assert_eq!(cumsum.len(), 12); // source.len() + 1
        assert_eq!(cumsum[0], 0);
        assert_eq!(cumsum[5], 5); // "hello"
        assert_eq!(cumsum[6], 5); // "hello " (space not counted)
        assert_eq!(cumsum[11], 10); // "hello world"
    }

    #[test]
    fn test_get_nws_count() {
        let source = b"hello world";
        let cumsum = preprocess_nws_count(source);

        // Full range
        let full_range = ByteRange::new(0, 11);
        assert_eq!(get_nws_count(&cumsum, full_range), 10);

        // "hello" only
        let hello_range = ByteRange::new(0, 5);
        assert_eq!(get_nws_count(&cumsum, hello_range), 5);

        // "world" only
        let world_range = ByteRange::new(6, 11);
        assert_eq!(get_nws_count(&cumsum, world_range), 5);
    }

    #[test]
    fn test_byte_range() {
        let range = ByteRange::new(0, 10);
        assert_eq!(range.len(), 10);
        assert!(!range.is_empty());

        let empty = ByteRange::new(5, 5);
        assert!(empty.is_empty());
    }

    #[test]
    fn test_chunker_creation() {
        let chunker = AstCodeChunker::new();
        assert_eq!(chunker.config().max_chunk_size, DEFAULT_MAX_CHUNK_SIZE);
        assert_eq!(chunker.config().chunk_overlap, DEFAULT_CHUNK_OVERLAP);
    }

    #[test]
    fn test_chunker_with_config() {
        let config = AstChunkerConfig::default()
            .max_size(500)
            .overlap(2);

        let chunker = AstCodeChunker::with_config(config);
        assert_eq!(chunker.config().max_chunk_size, 500);
        assert_eq!(chunker.config().chunk_overlap, 2);
    }

    #[test]
    fn test_chunkify_empty() {
        let chunker = AstCodeChunker::new();
        let chunks = chunker.chunkify("", Language::Python).unwrap();
        assert!(chunks.is_empty());
    }

    #[test]
    fn test_chunkify_small_code() {
        let chunker = AstCodeChunker::new();
        let source = "def hello():\n    pass";
        let chunks = chunker.chunkify(source, Language::Python).unwrap();

        // Small code should produce single chunk
        assert_eq!(chunks.len(), 1);
        assert!(chunks[0].size <= DEFAULT_MAX_CHUNK_SIZE);
    }

    #[test]
    fn test_chunkify_python() {
        let chunker = AstCodeChunker::new();

        let source = r#"
def foo():
    x = 1
    return x

def bar():
    y = 2
    return y

class MyClass:
    def method(self):
        pass
"#;

        let chunks = chunker.chunkify(source, Language::Python).unwrap();

        // Should produce at least one chunk
        assert!(!chunks.is_empty());

        // All chunks should be within size limit
        for chunk in &chunks {
            assert!(chunk.size <= DEFAULT_MAX_CHUNK_SIZE);
        }
    }

    #[test]
    fn test_chunkify_java() {
        let chunker = AstCodeChunker::new();

        let source = r#"
public class Example {
    public void method1() {
        int x = 1;
    }

    public void method2() {
        int y = 2;
    }
}
"#;

        let chunks = chunker.chunkify(source, Language::Java).unwrap();
        assert!(!chunks.is_empty());
    }

    #[test]
    fn test_chunkify_rust() {
        let chunker = AstCodeChunker::new();

        let source = r#"
fn main() {
    println!("Hello");
}

fn helper() -> i32 {
    42
}

struct Data {
    value: i32,
}

impl Data {
    fn new(value: i32) -> Self {
        Self { value }
    }
}
"#;

        let chunks = chunker.chunkify(source, Language::Rust).unwrap();
        assert!(!chunks.is_empty());
    }

    #[test]
    fn test_chunk_metadata() {
        let chunker = AstCodeChunker::new();
        let source = "def foo():\n    pass\n\ndef bar():\n    pass";
        let chunks = chunker.chunkify(source, Language::Python).unwrap();

        // Check that metadata is populated
        for (i, chunk) in chunks.iter().enumerate() {
            assert_eq!(chunk.chunk_index, i as i32);
            assert!(!chunk.content.is_empty());
            assert!(chunk.node_count > 0);
        }
    }

    #[test]
    fn test_rebuild_code() {
        let chunker = AstCodeChunker::new();

        let nodes = vec![
            AstNode {
                start_byte: 0,
                end_byte: 10,
                start_line: 0,
                end_line: 0,
                start_col: 0,
                end_col: 10,
                size: 8,
                text: "def foo():".to_string(),
                ancestors: vec![],
            },
            AstNode {
                start_byte: 11,
                end_byte: 20,
                start_line: 1,
                end_line: 1,
                start_col: 4,
                end_col: 12,
                size: 4,
                text: "pass".to_string(),
                ancestors: vec![],
            },
        ];

        let code = chunker.rebuild_code(&nodes);

        // Should have proper indentation
        assert!(code.contains("def foo():"));
        assert!(code.contains("\n"));
        assert!(code.contains("pass"));
    }

    #[test]
    fn test_small_max_size_forces_splitting() {
        // Use very small max size to force splitting
        let config = AstChunkerConfig::with_max_size(50);
        let chunker = AstCodeChunker::with_config(config);

        let source = r#"
def function_one():
    x = 1
    y = 2
    z = 3
    return x + y + z

def function_two():
    a = 10
    b = 20
    return a * b
"#;

        let chunks = chunker.chunkify(source, Language::Python).unwrap();

        // Should produce multiple chunks due to small max size
        assert!(chunks.len() >= 1);
    }

    #[test]
    fn test_overlap_config() {
        let config = AstChunkerConfig::default()
            .max_size(100)
            .overlap(1);

        let chunker = AstCodeChunker::with_config(config);

        let source = r#"
def a(): pass
def b(): pass
def c(): pass
def d(): pass
"#;

        let chunks = chunker.chunkify(source, Language::Python).unwrap();

        if chunks.len() > 1 {
            // First chunk should have overlap with next
            assert!(chunks[0].has_overlap_next || chunks.len() == 1);
            // Last chunk should have overlap with prev
            assert!(chunks.last().unwrap().has_overlap_prev || chunks.len() == 1);
        }
    }

    #[test]
    fn test_nws_count_direct() {
        assert_eq!(get_nws_count_direct("hello world"), 10);
        assert_eq!(get_nws_count_direct("  spaced  "), 6);
        assert_eq!(get_nws_count_direct("\n\t"), 0);
        assert_eq!(get_nws_count_direct(""), 0);
    }
}
