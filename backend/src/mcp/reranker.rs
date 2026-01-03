//! Reranker
//!
//! Uses LLM to rerank search results and generate relevance explanations
//! in the user's language.

use std::sync::Arc;
use log::{debug, warn};
use serde_json::json;

use crate::ai::{LLMConfig, LLMProvider, generate_json};
use crate::error::AppError;
use super::schemas::{CandidateResult, LLMRerankResponse, SearchResult};
use super::query_translator::QueryTranslator;

/// Maximum candidates to send to LLM for reranking
const MAX_RERANK_CANDIDATES: usize = 30;

/// Reranker service
///
/// Reranks search results using LLM and generates relevance explanations
/// in the user's query language.
#[derive(Clone)]
pub struct Reranker {
    llm_provider: Arc<dyn LLMProvider>,
    query_translator: QueryTranslator,
}

impl Reranker {
    pub fn new(llm_provider: Arc<dyn LLMProvider>) -> Self {
        Self {
            llm_provider: llm_provider.clone(),
            query_translator: QueryTranslator::new(llm_provider),
        }
    }

    /// Rerank candidates and generate relevance reasons
    ///
    /// # Arguments
    /// * `query` - Original user query
    /// * `candidates` - Candidates to rerank
    /// * `limit` - Number of results to return
    ///
    /// # Returns
    /// Tuple of (reranked results, search summary)
    pub async fn rerank(
        &self,
        query: &str,
        candidates: Vec<CandidateResult>,
        limit: usize,
    ) -> Result<(Vec<SearchResult>, String), AppError> {
        if candidates.is_empty() {
            return Ok((Vec::new(), "No results found.".to_string()));
        }

        // Detect user language
        let user_language = self.query_translator.detect_language(query);
        debug!("Detected user language: {}", user_language);

        // Take top candidates for reranking
        let candidates_to_rerank: Vec<&CandidateResult> = candidates
            .iter()
            .take(MAX_RERANK_CANDIDATES)
            .collect();

        // Build LLM prompt
        let prompt = self.build_rerank_prompt(query, &user_language, &candidates_to_rerank, limit);
        let system_prompt = self.get_system_prompt();

        // Call LLM
        let config = LLMConfig {
            temperature: Some(0.3), // Low for consistency
            max_tokens: Some(2000),
            ..Default::default()
        };

        match generate_json::<LLMRerankResponse>(
            self.llm_provider.as_ref(),
            &prompt,
            Some(&system_prompt),
            Some(config),
        )
        .await
        {
            Ok(response) => {
                let results = self.build_results(&response, &candidates, limit);
                Ok((results, response.search_summary))
            }
            Err(e) => {
                warn!("LLM reranking failed: {}, using fallback", e);
                Ok(self.fallback_results(&candidates, limit))
            }
        }
    }

    /// Build the reranking prompt
    fn build_rerank_prompt(
        &self,
        query: &str,
        user_language: &str,
        candidates: &[&CandidateResult],
        limit: usize,
    ) -> String {
        let candidates_json: Vec<serde_json::Value> = candidates
            .iter()
            .enumerate()
            .map(|(i, c)| {
                json!({
                    "rank": i + 1,
                    "qualified_name": c.qualified_name,
                    "name": c.name,
                    "type": c.node_type,
                    "description": c.description,
                    "keywords": c.keywords,
                    "file_path": c.file_path,
                    "combined_score": c.combined_score,
                })
            })
            .collect();

        let language_name = match user_language {
            "vi" => "Vietnamese",
            "ja" => "Japanese",
            "zh" => "Chinese",
            "ko" => "Korean",
            _ => "English",
        };

        format!(
            r#"User Query: "{}"
User Language: {} ({})
Requested Results: {}

Candidates (ranked by initial score):
{}

Task:
1. Analyze the user's search intent from their query
2. Rerank the candidates by relevance to the query
3. Select the top {} most relevant results
4. For each result, write a brief relevance_reason explaining why it matches (1 sentence)
5. Write a search_summary describing what was found

Output Format (JSON):
{{
  "ranked_results": [
    {{"qualified_name": "...", "relevance_reason": "..."}},
    ...
  ],
  "search_summary": "..."
}}

IMPORTANT: Write relevance_reason and search_summary in {}!"#,
            query,
            language_name,
            user_language,
            limit,
            serde_json::to_string_pretty(&candidates_json).unwrap_or_default(),
            limit,
            language_name,
        )
    }

    /// Get system prompt for reranking
    fn get_system_prompt(&self) -> String {
        r#"You are a code search reranking assistant. Your job is to:
1. Understand the user's search intent
2. Rerank code results by relevance
3. Explain why each result is relevant

IMPORTANT RULES:
- Respond in the SAME LANGUAGE as the user's query
- If query is Vietnamese, write relevance_reason and search_summary in Vietnamese
- If query is English, write in English
- Keep technical terms (class names, function names) as-is
- Be concise - each relevance_reason should be 1 sentence
- Output valid JSON only"#
            .to_string()
    }

    /// Build search results from LLM response
    fn build_results(
        &self,
        response: &LLMRerankResponse,
        candidates: &[CandidateResult],
        limit: usize,
    ) -> Vec<SearchResult> {
        let candidate_map: std::collections::HashMap<&str, &CandidateResult> = candidates
            .iter()
            .map(|c| (c.qualified_name.as_str(), c))
            .collect();

        response
            .ranked_results
            .iter()
            .take(limit)
            .filter_map(|ranked| {
                candidate_map.get(ranked.qualified_name.as_str()).map(|c| SearchResult {
                    qualified_name: c.qualified_name.clone(),
                    node_type: c.node_type.clone(),
                    name: c.name.clone(),
                    file_path: c.file_path.clone(),
                    start_line: c.start_line,
                    end_line: c.end_line,
                    description: c.description.clone(),
                    relevance_reason: ranked.relevance_reason.clone(),
                    source_code: None,
                    keywords: c.keywords.clone(),
                    business_domain: c.business_domain.clone(),
                })
            })
            .collect()
    }

    /// Fallback results when LLM fails
    fn fallback_results(
        &self,
        candidates: &[CandidateResult],
        limit: usize,
    ) -> (Vec<SearchResult>, String) {
        let results: Vec<SearchResult> = candidates
            .iter()
            .take(limit)
            .map(|c| SearchResult {
                qualified_name: c.qualified_name.clone(),
                node_type: c.node_type.clone(),
                name: c.name.clone(),
                file_path: c.file_path.clone(),
                start_line: c.start_line,
                end_line: c.end_line,
                description: c.description.clone(),
                relevance_reason: format!(
                    "Matched with score {:.2}",
                    c.combined_score
                ),
                source_code: None,
                keywords: c.keywords.clone(),
                business_domain: c.business_domain.clone(),
            })
            .collect();

        let summary = format!(
            "Found {} results matching your query.",
            results.len()
        );

        (results, summary)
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
                content: r#"{
                    "ranked_results": [
                        {"qualified_name": "test.TestClass", "relevance_reason": "Best match"}
                    ],
                    "search_summary": "Found 1 result"
                }"#
                .to_string(),
                usage: None,
                model: "mock".to_string(),
                finish_reason: None,
            })
        }
    }

    #[test]
    fn test_reranker_creation() {
        let provider = Arc::new(MockLLMProvider);
        let reranker = Reranker::new(provider);
        assert!(reranker.llm_provider.name() == "mock");
    }
}
