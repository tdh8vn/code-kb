//! Embedding Text Builder
//!
//! Builds optimized text for voyage-3.5 embedding from enrichment data.
//! The text is formatted to maximize semantic matching during search.

use serde_json;

/// Build embedding text for a SummaryChunk (child node)
///
/// Format: [SECTION_TYPE]\n\n{content}\n\nKeywords: {keywords}
///
/// # Arguments
/// * `chunk_type` - The type of section (e.g., "overview", "logic_steps")
/// * `content` - The actual content of the chunk
/// * `keywords` - Keywords associated with this chunk
/// * `include_header` - Whether to include the section type header
///
/// # Returns
/// Formatted embedding text optimized for voyage-3.5
pub fn build_chunk_embedding_text(
    chunk_type: &str,
    content: &str,
    keywords: &[String],
    include_header: bool,
) -> String {
    let mut text = String::new();

    // Add section header if requested
    if include_header {
        text.push_str(&format!("[{}]\n\n", chunk_type.to_uppercase()));
    }

    // Add content
    text.push_str(content);

    // Add keywords if present
    if !keywords.is_empty() {
        text.push_str("\n\nKeywords: ");
        text.push_str(&keywords.join(", "));
    }

    text
}

/// Build embedding text for Parent node using description
///
/// Format: [Domain: {domain}]\n\n{description}\n\nKeywords: {keywords}
///
/// The `description` parameter should be the synthesized description from
/// DescriptionSynthesisService when available, or fallback to raw summary.
/// Priority: description (synthesized, optimized for search) > summary (raw enrichment)
///
/// # Arguments
/// * `description` - The description text (synthesized or summary fallback)
/// * `keywords` - Keywords associated with the parent node
/// * `business_domain` - The business domain of the entity
///
/// # Returns
/// Formatted embedding text optimized for voyage-3.5
pub fn build_parent_embedding_text(
    description: &str,
    keywords: &[String],
    business_domain: &str,
) -> String {
    let mut text = String::new();

    // Add domain header if present
    if !business_domain.is_empty() {
        text.push_str(&format!("[Domain: {}]\n\n", business_domain));
    }

    // Add description (synthesized or summary fallback)
    text.push_str(description);

    // Add keywords if present
    if !keywords.is_empty() {
        text.push_str("\n\nKeywords: ");
        text.push_str(&keywords.join(", "));
    }

    text
}

/// Parse keywords from JSON string
///
/// Returns empty vec if parsing fails
///
/// # Arguments
/// * `keywords_json` - JSON array string of keywords
///
/// # Returns
/// Vector of keyword strings, empty if parsing fails
pub fn parse_keywords(keywords_json: &str) -> Vec<String> {
    match serde_json::from_str::<Vec<String>>(keywords_json) {
        Ok(keywords) => keywords,
        Err(_) => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_build_chunk_text_with_header() {
        let text = build_chunk_embedding_text(
            "overview",
            "This function handles user login.",
            &["auth".to_string(), "login".to_string()],
            true,
        );
        assert!(text.contains("[OVERVIEW]"));
        assert!(text.contains("This function handles user login."));
        assert!(text.contains("Keywords: auth, login"));
    }

    #[test]
    fn test_build_chunk_text_without_header() {
        let text = build_chunk_embedding_text(
            "overview",
            "Content here",
            &[],
            false,
        );
        assert!(!text.contains("[OVERVIEW]"));
        assert!(text.contains("Content here"));
        assert!(!text.contains("Keywords:"));
    }

    #[test]
    fn test_build_chunk_text_with_keywords_no_header() {
        let text = build_chunk_embedding_text(
            "logic_steps",
            "Step 1: Do something",
            &["process".to_string()],
            false,
        );
        assert!(!text.contains("[LOGIC_STEPS]"));
        assert!(text.contains("Step 1: Do something"));
        assert!(text.contains("Keywords: process"));
    }

    #[test]
    fn test_build_parent_text() {
        let text = build_parent_embedding_text(
            "Full summary here",
            &["auth".to_string()],
            "authentication",
        );
        assert!(text.contains("[Domain: authentication]"));
        assert!(text.contains("Full summary here"));
        assert!(text.contains("Keywords: auth"));
    }

    #[test]
    fn test_build_parent_text_empty_domain() {
        let text = build_parent_embedding_text(
            "Summary",
            &[],
            "",
        );
        assert!(!text.contains("[Domain:"));
        assert!(text.contains("Summary"));
        assert!(!text.contains("Keywords:"));
    }

    #[test]
    fn test_build_parent_text_with_domain_no_keywords() {
        let text = build_parent_embedding_text(
            "Payment processing logic",
            &[],
            "payment",
        );
        assert!(text.contains("[Domain: payment]"));
        assert!(text.contains("Payment processing logic"));
        assert!(!text.contains("Keywords:"));
    }

    #[test]
    fn test_parse_keywords_valid() {
        let keywords = parse_keywords(r#"["auth", "login", "user"]"#);
        assert_eq!(keywords.len(), 3);
        assert!(keywords.contains(&"auth".to_string()));
        assert!(keywords.contains(&"login".to_string()));
        assert!(keywords.contains(&"user".to_string()));
    }

    #[test]
    fn test_parse_keywords_invalid() {
        let keywords = parse_keywords("not valid json");
        assert!(keywords.is_empty());
    }

    #[test]
    fn test_parse_keywords_empty() {
        let keywords = parse_keywords("[]");
        assert!(keywords.is_empty());
    }

    #[test]
    fn test_parse_keywords_null() {
        let keywords = parse_keywords("null");
        assert!(keywords.is_empty());
    }
}
