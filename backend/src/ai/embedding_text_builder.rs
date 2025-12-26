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

/// Build embedding text for Parent node (full summary)
///
/// Format: [Domain: {domain}]\n\n{summary}\n\nKeywords: {keywords}
///
/// # Arguments
/// * `summary` - The full summary text
/// * `keywords` - Keywords associated with the parent node
/// * `business_domain` - The business domain of the entity
///
/// # Returns
/// Formatted embedding text optimized for voyage-3.5
pub fn build_parent_embedding_text(
    summary: &str,
    keywords: &[String],
    business_domain: &str,
) -> String {
    let mut text = String::new();

    // Add domain header if present
    if !business_domain.is_empty() {
        text.push_str(&format!("[Domain: {}]\n\n", business_domain));
    }

    // Add summary
    text.push_str(summary);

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

/// Build embedding text for a function enrichment
///
/// # Arguments
/// * `summary` - The function summary
/// * `keywords` - Keywords associated with the function
/// * `business_domain` - The business domain
/// * `node_classification` - Optional node classification (e.g., "controller", "service")
///
/// # Returns
/// Formatted embedding text optimized for voyage-3.5
pub fn build_function_embedding_text(
    summary: &str,
    keywords: &[String],
    business_domain: &str,
    node_classification: Option<&str>,
) -> String {
    let mut text = String::new();

    // Add domain and classification headers if present
    let mut headers = Vec::new();
    if !business_domain.is_empty() {
        headers.push(format!("Domain: {}", business_domain));
    }
    if let Some(classification) = node_classification {
        if !classification.is_empty() {
            headers.push(format!("Type: {}", classification));
        }
    }

    if !headers.is_empty() {
        text.push_str(&format!("[{}]\n\n", headers.join(" | ")));
    }

    // Add summary
    text.push_str(summary);

    // Add keywords if present
    if !keywords.is_empty() {
        text.push_str("\n\nKeywords: ");
        text.push_str(&keywords.join(", "));
    }

    text
}

/// Build embedding text for a class enrichment
///
/// # Arguments
/// * `summary` - The class summary
/// * `keywords` - Keywords associated with the class
/// * `business_domain` - The business domain
/// * `architectural_layer` - Optional architectural layer (e.g., "presentation", "business")
/// * `class_stereotype` - Optional class stereotype (e.g., "entity", "service")
///
/// # Returns
/// Formatted embedding text optimized for voyage-3.5
pub fn build_class_embedding_text(
    summary: &str,
    keywords: &[String],
    business_domain: &str,
    architectural_layer: Option<&str>,
    class_stereotype: Option<&str>,
) -> String {
    let mut text = String::new();

    // Add domain, layer, and stereotype headers if present
    let mut headers = Vec::new();
    if !business_domain.is_empty() {
        headers.push(format!("Domain: {}", business_domain));
    }
    if let Some(layer) = architectural_layer {
        if !layer.is_empty() {
            headers.push(format!("Layer: {}", layer));
        }
    }
    if let Some(stereotype) = class_stereotype {
        if !stereotype.is_empty() {
            headers.push(format!("Type: {}", stereotype));
        }
    }

    if !headers.is_empty() {
        text.push_str(&format!("[{}]\n\n", headers.join(" | ")));
    }

    // Add summary
    text.push_str(summary);

    // Add keywords if present
    if !keywords.is_empty() {
        text.push_str("\n\nKeywords: ");
        text.push_str(&keywords.join(", "));
    }

    text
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

    #[test]
    fn test_build_function_embedding_text_full() {
        let text = build_function_embedding_text(
            "This function processes credit card payments",
            &["payment".to_string(), "stripe".to_string()],
            "payment",
            Some("service"),
        );
        assert!(text.contains("[Domain: payment | Type: service]"));
        assert!(text.contains("This function processes credit card payments"));
        assert!(text.contains("Keywords: payment, stripe"));
    }

    #[test]
    fn test_build_function_embedding_text_minimal() {
        let text = build_function_embedding_text(
            "Does something",
            &[],
            "",
            None,
        );
        assert!(!text.contains("[Domain:"));
        assert!(!text.contains("[Type:"));
        assert!(text.contains("Does something"));
        assert!(!text.contains("Keywords:"));
    }

    #[test]
    fn test_build_function_embedding_text_domain_only() {
        let text = build_function_embedding_text(
            "Handles authentication",
            &["auth".to_string()],
            "security",
            None,
        );
        assert!(text.contains("[Domain: security]"));
        assert!(!text.contains("Type:"));
        assert!(text.contains("Handles authentication"));
        assert!(text.contains("Keywords: auth"));
    }

    #[test]
    fn test_build_function_embedding_text_classification_only() {
        let text = build_function_embedding_text(
            "Controller method",
            &["web".to_string()],
            "",
            Some("controller"),
        );
        assert!(text.contains("[Type: controller]"));
        assert!(!text.contains("Domain:"));
        assert!(text.contains("Controller method"));
        assert!(text.contains("Keywords: web"));
    }

    #[test]
    fn test_build_class_embedding_text_full() {
        let text = build_class_embedding_text(
            "Represents a payment processor",
            &["payment".to_string(), "stripe".to_string()],
            "payment",
            Some("business"),
            Some("service"),
        );
        assert!(text.contains("[Domain: payment | Layer: business | Type: service]"));
        assert!(text.contains("Represents a payment processor"));
        assert!(text.contains("Keywords: payment, stripe"));
    }

    #[test]
    fn test_build_class_embedding_text_minimal() {
        let text = build_class_embedding_text(
            "Some class",
            &[],
            "",
            None,
            None,
        );
        assert!(!text.contains("[Domain:"));
        assert!(!text.contains("[Layer:"));
        assert!(!text.contains("[Type:"));
        assert!(text.contains("Some class"));
        assert!(!text.contains("Keywords:"));
    }

    #[test]
    fn test_build_class_embedding_text_layer_and_stereotype() {
        let text = build_class_embedding_text(
            "Data access object",
            &["database".to_string()],
            "",
            Some("data"),
            Some("repository"),
        );
        assert!(text.contains("[Layer: data | Type: repository]"));
        assert!(!text.contains("Domain:"));
        assert!(text.contains("Data access object"));
        assert!(text.contains("Keywords: database"));
    }

    #[test]
    fn test_build_class_embedding_text_empty_optional_values() {
        let text = build_class_embedding_text(
            "Empty optionals",
            &["test".to_string()],
            "",
            Some(""),
            Some(""),
        );
        assert!(!text.contains("[Layer:"));
        assert!(!text.contains("[Type:"));
        assert!(text.contains("Empty optionals"));
        assert!(text.contains("Keywords: test"));
    }
}
