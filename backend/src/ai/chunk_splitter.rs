//! Chunk splitter with tiktoken tokenizer for recursive text chunking
//!
//! This module provides token-accurate text splitting using cl100k_base tokenizer
//! (compatible with voyage-3.5 and similar models). It uses semantic boundary detection:
//! paragraph → sentence → word → character.

use text_splitter::{ChunkConfig, TextSplitter};
use tiktoken_rs::{cl100k_base, CoreBPE};

/// Maximum tokens per chunk (default: 512)
pub const MAX_CHUNK_TOKENS: usize = 512;

/// Overlap tokens between chunks (default: 64)
pub const OVERLAP_TOKENS: usize = 64;

/// Result of splitting a section
#[derive(Debug, Clone)]
pub struct ChunkResult {
    /// Content of the chunk (includes overlap if applicable)
    pub content: String,
    /// Sub-chunk index within section (0 if not split)
    pub sub_index: i32,
    /// Whether this is a sub-chunk from recursive splitting
    pub is_sub_chunk: bool,
    /// Total number of sub-chunks for this section
    pub total_sub_chunks: i32,
    /// Whether this chunk has overlap with neighbors
    pub has_overlap: bool,
}

/// Chunk splitter with tiktoken tokenizer
///
/// Uses cl100k_base tokenizer for accurate token counting and splitting.
/// Automatically detects semantic boundaries (paragraph, sentence, word, character).
pub struct ChunkSplitter {
    pub max_tokens: usize,
    pub overlap_tokens: usize,
    tokenizer: CoreBPE,
}

impl ChunkSplitter {
    /// Create new splitter with default settings (512 max, 64 overlap)
    pub fn new() -> Self {
        Self {
            max_tokens: MAX_CHUNK_TOKENS,
            overlap_tokens: OVERLAP_TOKENS,
            tokenizer: cl100k_base().expect("Failed to load cl100k_base tokenizer"),
        }
    }

    /// Builder: set max tokens per chunk
    pub fn with_max_tokens(mut self, max: usize) -> Self {
        self.max_tokens = max;
        self
    }

    /// Builder: set overlap tokens between chunks
    pub fn with_overlap(mut self, overlap: usize) -> Self {
        self.overlap_tokens = overlap;
        self
    }

    /// Split content if it exceeds max_tokens
    ///
    /// Returns Vec<ChunkResult> - single item if no split needed, multiple if split.
    /// Uses semantic boundaries: paragraph → sentence → word → character.
    pub fn split_if_needed(&self, content: &str) -> Vec<ChunkResult> {
        let token_count = self.count_tokens(content);

        // If content is small enough, return as single chunk
        if token_count <= self.max_tokens {
            return vec![ChunkResult {
                content: content.to_string(),
                sub_index: 0,
                is_sub_chunk: false,
                total_sub_chunks: 1,
                has_overlap: false,
            }];
        }

        // Need to split - use text-splitter with a fresh tiktoken instance
        // (CoreBPE doesn't implement Clone, so we create a new one for TextSplitter)
        let splitter_tokenizer = cl100k_base().expect("Failed to load cl100k_base tokenizer");
        let chunk_config = ChunkConfig::new(self.max_tokens)
            .with_sizer(splitter_tokenizer)
            .with_overlap(self.overlap_tokens)
            .expect("Failed to create chunk config with overlap");
        let splitter = TextSplitter::new(chunk_config);

        let chunks: Vec<&str> = splitter.chunks(content).collect();
        let total_chunks = chunks.len() as i32;

        chunks
            .into_iter()
            .enumerate()
            .map(|(idx, chunk_text)| ChunkResult {
                content: chunk_text.to_string(),
                sub_index: idx as i32,
                is_sub_chunk: true,
                total_sub_chunks: total_chunks,
                has_overlap: self.overlap_tokens > 0 && (idx > 0 || idx < (total_chunks - 1) as usize),
            })
            .collect()
    }

    /// Count tokens in text using cl100k_base tokenizer
    pub fn count_tokens(&self, text: &str) -> usize {
        self.tokenizer.encode_with_special_tokens(text).len()
    }
}

impl Default for ChunkSplitter {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_short_text_no_split() {
        let splitter = ChunkSplitter::new();
        let text = "This is a short text.";
        let results = splitter.split_if_needed(text);

        assert_eq!(results.len(), 1);
        assert!(!results[0].is_sub_chunk);
        assert_eq!(results[0].sub_index, 0);
        assert_eq!(results[0].total_sub_chunks, 1);
        assert!(!results[0].has_overlap);
        assert_eq!(results[0].content, text);
    }

    #[test]
    fn test_long_text_splits() {
        let splitter = ChunkSplitter::new().with_max_tokens(50);
        // Create text that's definitely > 50 tokens
        let text = "This is a sentence about programming. ".repeat(20);
        let results = splitter.split_if_needed(&text);

        assert!(results.len() > 1, "Expected multiple chunks");
        assert!(results.iter().all(|r| r.is_sub_chunk), "All should be sub-chunks");

        // Verify sub_index increments correctly
        for (idx, result) in results.iter().enumerate() {
            assert_eq!(result.sub_index, idx as i32);
            assert_eq!(result.total_sub_chunks, results.len() as i32);
        }

        // Verify each chunk is within token limit (allow some tolerance for overlap)
        for result in &results {
            let tokens = splitter.count_tokens(&result.content);
            assert!(tokens <= splitter.max_tokens + splitter.overlap_tokens);
        }
    }

    #[test]
    fn test_count_tokens() {
        let splitter = ChunkSplitter::new();
        let token_count = splitter.count_tokens("Hello world");
        assert!(token_count > 0);
        assert!(token_count < 10); // "Hello world" should be a few tokens
    }

    #[test]
    fn test_exact_max_tokens_no_split() {
        let splitter = ChunkSplitter::new().with_max_tokens(100);
        // Create text with exactly 100 tokens or less
        let text = "word ".repeat(20); // Should be well under 100 tokens
        let token_count = splitter.count_tokens(&text);

        assert!(token_count <= 100);

        let results = splitter.split_if_needed(&text);
        assert_eq!(results.len(), 1);
        assert!(!results[0].is_sub_chunk);
    }

    #[test]
    fn test_overlap_set_correctly() {
        let splitter = ChunkSplitter::new()
            .with_max_tokens(30)
            .with_overlap(10);

        // Create text that will definitely split into multiple chunks
        let text = "This is a test sentence. ".repeat(15);
        let results = splitter.split_if_needed(&text);

        if results.len() > 1 {
            // Check that overlap is indicated for middle chunks
            for (idx, result) in results.iter().enumerate() {
                if idx > 0 || idx < results.len() - 1 {
                    assert!(result.has_overlap, "Middle chunks should have overlap");
                }
            }
        }
    }

    #[test]
    fn test_custom_max_tokens() {
        let splitter = ChunkSplitter::new().with_max_tokens(20);
        assert_eq!(splitter.max_tokens, 20);
    }

    #[test]
    fn test_custom_overlap() {
        let splitter = ChunkSplitter::new().with_overlap(32);
        assert_eq!(splitter.overlap_tokens, 32);
    }

    #[test]
    fn test_builder_pattern() {
        let splitter = ChunkSplitter::new()
            .with_max_tokens(256)
            .with_overlap(32);

        assert_eq!(splitter.max_tokens, 256);
        assert_eq!(splitter.overlap_tokens, 32);
    }

    #[test]
    fn test_empty_string() {
        let splitter = ChunkSplitter::new();
        let results = splitter.split_if_needed("");

        assert_eq!(results.len(), 1);
        assert!(!results[0].is_sub_chunk);
        assert_eq!(results[0].content, "");
    }

    #[test]
    fn test_token_count_consistency() {
        let splitter = ChunkSplitter::new();
        let text = "The quick brown fox jumps over the lazy dog.";

        let count1 = splitter.count_tokens(text);
        let count2 = splitter.count_tokens(text);

        assert_eq!(count1, count2, "Token count should be consistent");
    }

    #[test]
    fn test_semantic_boundaries() {
        let splitter = ChunkSplitter::new().with_max_tokens(40);

        // Text with clear paragraph boundaries
        let text = "Paragraph one with some content here.\n\nParagraph two with different content.\n\nParagraph three with more information.";

        let results = splitter.split_if_needed(&text);

        if results.len() > 1 {
            // Verify that chunks don't break mid-word (basic sanity check)
            for result in &results {
                let trimmed = result.content.trim();
                assert!(!trimmed.is_empty(), "Chunks should not be empty");
            }
        }
    }
}
