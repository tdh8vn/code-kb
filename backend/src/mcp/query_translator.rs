//! Query Translator
//!
//! Translates non-English queries to English keywords for keyword search.
//! Uses LLM to extract relevant keywords while preserving technical terms.

use std::sync::Arc;
use log::debug;

use crate::ai::{LLMConfig, LLMProvider, generate_json};
use crate::error::AppError;

/// Query Translator service
///
/// Translates user queries (in any language) to English keywords
/// for keyword search. Technical terms (class names, function names, etc.)
/// are preserved as-is.
#[derive(Clone)]
pub struct QueryTranslator {
    llm_provider: Arc<dyn LLMProvider>,
}

impl QueryTranslator {
    pub fn new(llm_provider: Arc<dyn LLMProvider>) -> Self {
        Self { llm_provider }
    }

    /// Translate query to English keywords
    ///
    /// Returns a list of English keywords extracted from the query.
    /// Technical terms are preserved, non-English words are translated.
    pub async fn translate_to_keywords(&self, query: &str) -> Result<Vec<String>, AppError> {
        // Check if query is likely already English (simple heuristic)
        if self.is_likely_english(query) {
            return Ok(self.extract_simple_keywords(query));
        }

        // Use LLM to translate and extract keywords
        let prompt = format!(
            r#"Extract English keywords from this code search query.
Keep technical terms (class names, function names, library names) as-is.
Return ONLY a JSON array of keywords, no explanation.

Query: "{}"

Output format: ["keyword1", "keyword2", ...]"#,
            query
        );

        let config = LLMConfig {
            temperature: Some(0.1), // Very low for consistent translation
            max_tokens: Some(200),
            ..Default::default()
        };

        match generate_json::<Vec<String>>(
            self.llm_provider.as_ref(),
            &prompt,
            None,
            Some(config),
        )
        .await
        {
            Ok(keywords) => {
                debug!("Translated query '{}' to keywords: {:?}", query, keywords);
                Ok(keywords)
            }
            Err(e) => {
                // Fallback to simple extraction on LLM failure
                debug!("LLM translation failed: {}, using fallback", e);
                Ok(self.extract_simple_keywords(query))
            }
        }
    }

    /// Detect the language of the query (simple heuristic)
    ///
    /// Returns a language code like "en", "vi", "ja", etc.
    pub fn detect_language(&self, query: &str) -> String {
        // Simple heuristic: check for non-ASCII characters
        let non_ascii_count = query.chars().filter(|c| !c.is_ascii()).count();
        let total_chars = query.chars().count();

        if total_chars == 0 {
            return "en".to_string();
        }

        let non_ascii_ratio = non_ascii_count as f32 / total_chars as f32;

        // If more than 20% non-ASCII, likely not English
        if non_ascii_ratio > 0.2 {
            // Try to detect specific languages based on character ranges
            for c in query.chars() {
                // Vietnamese diacritics
                if self.is_vietnamese_char(c) {
                    return "vi".to_string();
                }
                // Japanese (Hiragana, Katakana, Kanji)
                if self.is_japanese_char(c) {
                    return "ja".to_string();
                }
                // Chinese (CJK Unified Ideographs)
                if self.is_chinese_char(c) {
                    return "zh".to_string();
                }
                // Korean (Hangul)
                if self.is_korean_char(c) {
                    return "ko".to_string();
                }
            }
            // Default to unknown non-English
            return "other".to_string();
        }

        "en".to_string()
    }

    /// Check if query is likely English (simple heuristic)
    fn is_likely_english(&self, query: &str) -> bool {
        self.detect_language(query) == "en"
    }

    /// Simple keyword extraction (fallback)
    fn extract_simple_keywords(&self, query: &str) -> Vec<String> {
        // Common English stop words
        let stop_words = [
            "a", "an", "the", "is", "are", "was", "were", "be", "been", "being",
            "have", "has", "had", "do", "does", "did", "will", "would", "could",
            "should", "may", "might", "must", "shall", "can", "need", "dare",
            "ought", "used", "to", "of", "in", "for", "on", "with", "at", "by",
            "from", "as", "into", "through", "during", "before", "after", "above",
            "below", "between", "under", "again", "further", "then", "once", "here",
            "there", "when", "where", "why", "how", "all", "each", "few", "more",
            "most", "other", "some", "such", "no", "nor", "not", "only", "own",
            "same", "so", "than", "too", "very", "just", "and", "but", "if", "or",
            "because", "until", "while", "this", "that", "these", "those", "what",
            "which", "who", "whom", "i", "me", "my", "myself", "we", "our", "ours",
            "ourselves", "you", "your", "yours", "yourself", "yourselves", "he",
            "him", "his", "himself", "she", "her", "hers", "herself", "it", "its",
            "itself", "they", "them", "their", "theirs", "themselves", "find",
            "search", "look", "show", "get", "function", "class", "method",
        ];

        query
            .split(|c: char| !c.is_alphanumeric() && c != '_')
            .filter(|word| !word.is_empty())
            .filter(|word| !stop_words.contains(&word.to_lowercase().as_str()))
            .filter(|word| word.len() >= 2)
            .map(|word| word.to_string())
            .collect()
    }

    /// Check if character is Vietnamese
    fn is_vietnamese_char(&self, c: char) -> bool {
        matches!(c,
            'à'..='ỹ' |
            'À'..='Ỹ' |
            'ă' | 'Ă' | 'â' | 'Â' | 'ê' | 'Ê' | 'ô' | 'Ô' | 'ơ' | 'Ơ' | 'ư' | 'Ư' |
            'đ' | 'Đ'
        )
    }

    /// Check if character is Japanese
    fn is_japanese_char(&self, c: char) -> bool {
        matches!(c,
            '\u{3040}'..='\u{309F}' |  // Hiragana
            '\u{30A0}'..='\u{30FF}' |  // Katakana
            '\u{4E00}'..='\u{9FAF}'    // CJK (shared with Chinese)
        )
    }

    /// Check if character is Chinese
    fn is_chinese_char(&self, c: char) -> bool {
        matches!(c, '\u{4E00}'..='\u{9FAF}')  // CJK Unified Ideographs
    }

    /// Check if character is Korean
    fn is_korean_char(&self, c: char) -> bool {
        matches!(c,
            '\u{AC00}'..='\u{D7AF}' |  // Hangul Syllables
            '\u{1100}'..='\u{11FF}'    // Hangul Jamo
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct MockLLMProvider;

    #[async_trait::async_trait]
    impl LLMProvider for MockLLMProvider {
        fn name(&self) -> &str {
            "mock"
        }

        async fn chat(
            &self,
            _messages: Vec<crate::ai::ChatMessage>,
            _config: Option<LLMConfig>,
        ) -> Result<crate::ai::LLMResponse, AppError> {
            Ok(crate::ai::LLMResponse {
                content: r#"["payment", "process", "stripe"]"#.to_string(),
                usage: None,
                model: "mock".to_string(),
                finish_reason: None,
            })
        }
    }

    #[test]
    fn test_detect_language_english() {
        let translator = QueryTranslator::new(Arc::new(MockLLMProvider));
        assert_eq!(translator.detect_language("find payment functions"), "en");
        assert_eq!(translator.detect_language("StripeService.charge"), "en");
    }

    #[test]
    fn test_detect_language_vietnamese() {
        let translator = QueryTranslator::new(Arc::new(MockLLMProvider));
        assert_eq!(translator.detect_language("hàm xử lý thanh toán"), "vi");
        assert_eq!(translator.detect_language("tìm kiếm chức năng"), "vi");
    }

    #[test]
    fn test_extract_simple_keywords() {
        let translator = QueryTranslator::new(Arc::new(MockLLMProvider));
        let keywords = translator.extract_simple_keywords("find payment processing in StripeService");
        assert!(keywords.contains(&"payment".to_string()));
        assert!(keywords.contains(&"processing".to_string()));
        assert!(keywords.contains(&"StripeService".to_string()));
        // Stop words should be removed
        assert!(!keywords.contains(&"find".to_string()));
        assert!(!keywords.contains(&"in".to_string()));
    }
}
