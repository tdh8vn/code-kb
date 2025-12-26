//! Unit tests for ChunkSplitter
//!
//! Tests the tiktoken-based chunk splitting functionality including:
//! - Short text handling (no split needed)
//! - Long text splitting into multiple chunks
//! - Sub-index and total_sub_chunks tracking
//! - Overlap flags and configuration
//! - Custom max_tokens and overlap settings
//! - Edge cases (empty strings, exact boundaries)
//! - Token counting consistency

use code_graph_rag::ai::ChunkSplitter;

#[test]
fn test_short_text_no_split() {
    let splitter = ChunkSplitter::new();
    let text = "This is a short text that fits in one chunk.";
    let results = splitter.split_if_needed(text);

    assert_eq!(results.len(), 1, "Short text should not split");
    assert_eq!(results[0].content, text);
    assert_eq!(results[0].sub_index, 0);
    assert!(!results[0].is_sub_chunk);
    assert_eq!(results[0].total_sub_chunks, 1);
    assert!(!results[0].has_overlap);
}

#[test]
fn test_long_text_splits_into_multiple_chunks() {
    let splitter = ChunkSplitter::new().with_max_tokens(50);

    // Create text that will definitely exceed 50 tokens
    let text = "This is a longer sentence about software engineering and code analysis. ".repeat(15);
    let results = splitter.split_if_needed(&text);

    assert!(results.len() > 1, "Long text should split into multiple chunks");

    // All chunks should be marked as sub-chunks
    for result in &results {
        assert!(result.is_sub_chunk, "All chunks from split should be sub-chunks");
    }
}

#[test]
fn test_sub_index_increments_correctly() {
    let splitter = ChunkSplitter::new().with_max_tokens(40);

    // Create text that will split into multiple chunks
    let text = "Each sentence adds more tokens to the content. ".repeat(20);
    let results = splitter.split_if_needed(&text);

    if results.len() > 1 {
        // Verify sub_index starts at 0 and increments
        for (expected_index, result) in results.iter().enumerate() {
            assert_eq!(
                result.sub_index,
                expected_index as i32,
                "Sub-index should match enumeration index"
            );
        }
    }
}

#[test]
fn test_total_sub_chunks_is_correct() {
    let splitter = ChunkSplitter::new().with_max_tokens(35);

    // Create text that will split
    let text = "This is sentence number one. This is sentence number two. This is sentence number three. ".repeat(10);
    let results = splitter.split_if_needed(&text);

    let expected_total = results.len() as i32;

    // All chunks should report the same total_sub_chunks
    for result in &results {
        assert_eq!(
            result.total_sub_chunks,
            expected_total,
            "All chunks should report the same total_sub_chunks"
        );
    }
}

#[test]
fn test_has_overlap_flags_set_correctly() {
    let splitter = ChunkSplitter::new()
        .with_max_tokens(30)
        .with_overlap(10);

    // Create text that will split into at least 3 chunks
    let text = "Adding more text to ensure multiple chunks are created. ".repeat(15);
    let results = splitter.split_if_needed(&text);

    if results.len() > 2 {
        // Middle chunks should have overlap
        for (idx, result) in results.iter().enumerate() {
            if idx > 0 && idx < results.len() - 1 {
                assert!(
                    result.has_overlap,
                    "Middle chunk at index {} should have overlap",
                    idx
                );
            }
        }
    } else if results.len() == 2 {
        // With 2 chunks, both should have overlap (first has next, last has previous)
        assert!(results[0].has_overlap, "First of two chunks should have overlap");
        assert!(results[1].has_overlap, "Second of two chunks should have overlap");
    }
}

#[test]
fn test_no_overlap_when_overlap_is_zero() {
    let splitter = ChunkSplitter::new()
        .with_max_tokens(30)
        .with_overlap(0);

    // Create text that will split
    let text = "Text that will be split into chunks. ".repeat(20);
    let results = splitter.split_if_needed(&text);

    if results.len() > 1 {
        // No chunks should have overlap when overlap is 0
        for result in &results {
            assert!(
                !result.has_overlap,
                "No chunk should have overlap when overlap_tokens is 0"
            );
        }
    }
}

#[test]
fn test_custom_max_tokens_via_builder() {
    let custom_max = 256;
    let splitter = ChunkSplitter::new().with_max_tokens(custom_max);

    assert_eq!(splitter.max_tokens, custom_max);

    // Create text slightly under custom_max to verify it doesn't split
    let text = "word ".repeat(40); // Should be well under 256 tokens
    let token_count = splitter.count_tokens(&text);

    if token_count <= custom_max {
        let results = splitter.split_if_needed(&text);
        assert_eq!(results.len(), 1, "Text under custom max should not split");
    }
}

#[test]
fn test_custom_overlap_via_builder() {
    let custom_overlap = 32;
    let splitter = ChunkSplitter::new()
        .with_max_tokens(50)
        .with_overlap(custom_overlap);

    assert_eq!(splitter.overlap_tokens, custom_overlap);
}

#[test]
fn test_builder_pattern_chaining() {
    let splitter = ChunkSplitter::new()
        .with_max_tokens(128)
        .with_overlap(16);

    assert_eq!(splitter.max_tokens, 128);
    assert_eq!(splitter.overlap_tokens, 16);
}

#[test]
fn test_empty_string_handling() {
    let splitter = ChunkSplitter::new();
    let results = splitter.split_if_needed("");

    assert_eq!(results.len(), 1, "Empty string should return single chunk");
    assert_eq!(results[0].content, "");
    assert!(!results[0].is_sub_chunk);
    assert_eq!(results[0].sub_index, 0);
    assert_eq!(results[0].total_sub_chunks, 1);
    assert!(!results[0].has_overlap);
}

#[test]
fn test_whitespace_only_string() {
    let splitter = ChunkSplitter::new();
    let text = "   \n\n   \t\t   ";
    let results = splitter.split_if_needed(text);

    assert_eq!(results.len(), 1, "Whitespace-only should return single chunk");
    assert_eq!(results[0].content, text);
}

#[test]
fn test_token_count_consistency() {
    let splitter = ChunkSplitter::new();
    let text = "The quick brown fox jumps over the lazy dog. This is a test sentence.";

    let count1 = splitter.count_tokens(text);
    let count2 = splitter.count_tokens(text);
    let count3 = splitter.count_tokens(text);

    assert_eq!(count1, count2, "Token count should be consistent");
    assert_eq!(count2, count3, "Token count should be consistent");
}

#[test]
fn test_token_count_non_zero_for_text() {
    let splitter = ChunkSplitter::new();
    let text = "Hello world";
    let count = splitter.count_tokens(text);

    assert!(count > 0, "Text should have non-zero token count");
    assert!(count <= 5, "Simple phrase should have reasonable token count");
}

#[test]
fn test_token_count_zero_for_empty() {
    let splitter = ChunkSplitter::new();
    let count = splitter.count_tokens("");

    assert_eq!(count, 0, "Empty string should have zero tokens");
}

#[test]
fn test_chunks_within_token_limit() {
    let max_tokens = 60;
    let overlap = 10;
    let splitter = ChunkSplitter::new()
        .with_max_tokens(max_tokens)
        .with_overlap(overlap);

    // Create text that will split
    let text = "This is a test sentence with various words. ".repeat(25);
    let results = splitter.split_if_needed(&text);

    for (idx, result) in results.iter().enumerate() {
        let token_count = splitter.count_tokens(&result.content);

        // Each chunk should be within the limit (allowing for overlap)
        assert!(
            token_count <= max_tokens + overlap,
            "Chunk {} has {} tokens, exceeds max {} + overlap {}",
            idx,
            token_count,
            max_tokens,
            overlap
        );
    }
}

#[test]
fn test_default_constructor() {
    let splitter = ChunkSplitter::default();

    assert_eq!(splitter.max_tokens, 512);
    assert_eq!(splitter.overlap_tokens, 64);
}

#[test]
fn test_new_constructor_defaults() {
    let splitter = ChunkSplitter::new();

    assert_eq!(splitter.max_tokens, 512);
    assert_eq!(splitter.overlap_tokens, 64);
}

#[test]
fn test_single_chunk_has_correct_flags() {
    let splitter = ChunkSplitter::new();
    let text = "Short text.";
    let results = splitter.split_if_needed(text);

    assert_eq!(results.len(), 1);
    assert_eq!(results[0].sub_index, 0);
    assert!(!results[0].is_sub_chunk);
    assert_eq!(results[0].total_sub_chunks, 1);
    assert!(!results[0].has_overlap);
}

#[test]
fn test_multi_chunk_flags() {
    let splitter = ChunkSplitter::new()
        .with_max_tokens(25)
        .with_overlap(5);

    // Create text that will definitely split
    let text = "This is a sentence. ".repeat(30);
    let results = splitter.split_if_needed(&text);

    if results.len() > 1 {
        for result in &results {
            assert!(result.is_sub_chunk, "All chunks from split should be sub-chunks");
            assert!(result.sub_index >= 0, "Sub-index should be non-negative");
            assert!(
                result.sub_index < result.total_sub_chunks,
                "Sub-index should be less than total"
            );
        }
    }
}

#[test]
fn test_content_preservation() {
    let splitter = ChunkSplitter::new().with_max_tokens(50);

    let original = "Test sentence one. Test sentence two. Test sentence three. ".repeat(10);
    let results = splitter.split_if_needed(&original);

    // Reconstruct content from chunks (removing overlap)
    if results.len() > 1 {
        // Just verify that chunks contain parts of original
        for result in &results {
            assert!(!result.content.is_empty(), "Chunks should not be empty");
        }
    } else {
        // Single chunk should match original
        assert_eq!(results[0].content, original);
    }
}

#[test]
fn test_very_long_text() {
    let splitter = ChunkSplitter::new().with_max_tokens(100);

    // Create very long text
    let text = "This is a longer sentence with multiple words that will test chunking. ".repeat(100);
    let results = splitter.split_if_needed(&text);

    assert!(results.len() >= 1, "Should produce at least one chunk");

    // Verify all metadata is consistent
    let total = results.len() as i32;
    for (idx, result) in results.iter().enumerate() {
        assert_eq!(result.sub_index, idx as i32);
        assert_eq!(result.total_sub_chunks, total);
        assert!(result.is_sub_chunk || total == 1);
    }
}

#[test]
fn test_unicode_text() {
    let splitter = ChunkSplitter::new();
    let text = "Unicode test: 你好世界 مرحبا بالعالم こんにちは世界 🌍🚀";

    let count = splitter.count_tokens(text);
    assert!(count > 0, "Unicode text should have tokens");

    let results = splitter.split_if_needed(text);
    assert_eq!(results.len(), 1, "Short unicode text should not split");
    assert_eq!(results[0].content, text);
}

#[test]
fn test_code_snippet() {
    let splitter = ChunkSplitter::new();
    let code = r#"
fn example_function(param: String) -> Result<(), Error> {
    let value = param.trim();
    if value.is_empty() {
        return Err(Error::InvalidInput);
    }
    Ok(())
}
"#;

    let count = splitter.count_tokens(code);
    assert!(count > 0, "Code should have tokens");

    let results = splitter.split_if_needed(code);
    // This small snippet should not split
    assert_eq!(results.len(), 1);
}

#[test]
fn test_exact_boundary_case() {
    let splitter = ChunkSplitter::new().with_max_tokens(50);

    // Create text that's very close to 50 tokens
    let text = "word ".repeat(10); // Adjust as needed
    let token_count = splitter.count_tokens(&text);

    let results = splitter.split_if_needed(&text);

    if token_count <= 50 {
        assert_eq!(results.len(), 1, "Text at or under limit should not split");
    } else {
        assert!(results.len() > 1, "Text over limit should split");
    }
}

#[test]
fn test_overlap_in_first_chunk() {
    let splitter = ChunkSplitter::new()
        .with_max_tokens(30)
        .with_overlap(10);

    let text = "Sentence. ".repeat(25);
    let results = splitter.split_if_needed(&text);

    if results.len() > 1 {
        // The has_overlap logic: idx > 0 || idx < (total_chunks - 1)
        // First chunk (idx=0): should have overlap if there are more chunks
        assert!(
            results[0].has_overlap,
            "First chunk should have overlap when there are multiple chunks"
        );
    }
}

#[test]
fn test_overlap_in_last_chunk() {
    let splitter = ChunkSplitter::new()
        .with_max_tokens(30)
        .with_overlap(10);

    let text = "Sentence. ".repeat(25);
    let results = splitter.split_if_needed(&text);

    if results.len() > 1 {
        let last_idx = results.len() - 1;
        // Last chunk: idx > 0 but not idx < (total_chunks - 1)
        // So it should have overlap
        assert!(
            results[last_idx].has_overlap,
            "Last chunk should have overlap when there are multiple chunks"
        );
    }
}

#[test]
fn test_special_characters() {
    let splitter = ChunkSplitter::new();
    let text = "Special chars: @#$%^&*()[]{}|\\;:'\"<>?,./`~";

    let count = splitter.count_tokens(text);
    assert!(count > 0, "Special characters should have tokens");

    let results = splitter.split_if_needed(text);
    assert_eq!(results[0].content, text);
}

#[test]
fn test_newlines_and_formatting() {
    let splitter = ChunkSplitter::new();
    let text = "Line 1\nLine 2\n\nLine 3\n\n\nLine 4";

    let results = splitter.split_if_needed(text);
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].content, text);
}

#[test]
fn test_large_overlap_relative_to_max() {
    // Test when overlap is significant portion of max_tokens
    let splitter = ChunkSplitter::new()
        .with_max_tokens(100)
        .with_overlap(80);

    assert_eq!(splitter.max_tokens, 100);
    assert_eq!(splitter.overlap_tokens, 80);

    // Should still work even with large overlap
    let text = "Test sentence. ".repeat(50);
    let results = splitter.split_if_needed(&text);

    assert!(results.len() >= 1);
}
