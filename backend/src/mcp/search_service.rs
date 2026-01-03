//! Search Service
//!
//! Main orchestrator for the 3-stage hybrid search pipeline:
//! 1. Parallel search (keyword + semantic)
//! 2. Merge & deduplicate
//! 3. LLM reranking

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Instant;
use log::{debug, info};
use tokio;

use crate::ai::LLMProvider;
use crate::db::falkordb::FalkorDBClient;
use crate::error::AppError;
use crate::services::StorageService;

use super::schemas::{CandidateResult, SearchRequest, SearchResponse, SearchResult};
use super::query_translator::QueryTranslator;
use super::keyword_searcher::KeywordSearcher;
use super::semantic_searcher::{SemanticSearcher, is_code_like_query};
use super::reranker::Reranker;

/// Weight for keyword score in combined scoring
const KEYWORD_WEIGHT: f32 = 0.3;

/// Weight for semantic score in combined scoring
const SEMANTIC_WEIGHT: f32 = 0.7;

/// Maximum candidates after merge
const MAX_MERGED_CANDIDATES: usize = 50;

/// Search Service
///
/// Implements the 3-stage hybrid search pipeline:
/// 1. Stage 1: Parallel keyword and semantic search
/// 2. Stage 2: Merge & deduplicate, calculate combined scores
/// 3. Stage 3: LLM reranking with relevance explanations
pub struct SearchService {
    query_translator: QueryTranslator,
    keyword_searcher: KeywordSearcher,
    semantic_searcher: SemanticSearcher,
    reranker: Reranker,
    storage_service: Option<Arc<StorageService>>,
}

impl SearchService {
    /// Create a new SearchService
    pub fn new(
        falkordb_client: FalkorDBClient,
        llm_provider: Arc<dyn LLMProvider>,
        voyage_api_key: String,
    ) -> Self {
        Self {
            query_translator: QueryTranslator::new(llm_provider.clone()),
            keyword_searcher: KeywordSearcher::new(falkordb_client.clone()),
            semantic_searcher: SemanticSearcher::new(falkordb_client, voyage_api_key),
            reranker: Reranker::new(llm_provider),
            storage_service: None,
        }
    }

    /// Create with storage service for source code retrieval
    pub fn with_storage(mut self, storage_service: Arc<StorageService>) -> Self {
        self.storage_service = Some(storage_service);
        self
    }

    /// Execute the hybrid search pipeline
    pub async fn search(
        &self,
        project_id: &str,
        request: SearchRequest,
    ) -> Result<SearchResponse, AppError> {
        let start = Instant::now();
        let query = &request.query;

        info!("Starting MCP search for project {}: '{}'", project_id, query);

        // ================================================================
        // Stage 1: Parallel Search
        // ================================================================

        // Translate query to English keywords (for non-English queries)
        let keywords = self.query_translator.translate_to_keywords(query).await?;
        debug!("Translated keywords: {:?}", keywords);

        // Detect if query is code-like
        let is_code_like = is_code_like_query(query);
        debug!("Query is code-like: {}", is_code_like);

        // Run keyword and semantic search in parallel
        // Note: keyword_searcher.search is sync, wrap it in async block
        let keywords_clone = keywords.clone();
        let node_types = request.node_types.clone();
        let (keyword_results, semantic_results) = tokio::join!(
            async { self.keyword_searcher.search(project_id, &keywords_clone, &node_types) },
            self.semantic_searcher.search(project_id, query, &request.node_types, is_code_like)
        );

        let keyword_candidates = keyword_results.map_err(|e| {
            AppError::InternalError(format!("Keyword search failed: {}", e))
        })?;

        // Semantic search can fail if vector indexes don't exist
        // In that case, we gracefully fallback to keyword-only search
        let semantic_candidates = match semantic_results {
            Ok(candidates) => candidates,
            Err(e) => {
                log::warn!(
                    "Semantic search failed (falling back to keyword search): {}",
                    e
                );
                Vec::new()
            }
        };

        debug!(
            "Stage 1 complete: {} keyword, {} semantic candidates",
            keyword_candidates.len(),
            semantic_candidates.len()
        );

        // ================================================================
        // Stage 2: Merge & Deduplicate
        // ================================================================

        let merged_candidates = self.merge_and_dedupe(
            keyword_candidates,
            semantic_candidates,
        );

        let total_candidates = merged_candidates.len();
        debug!("Stage 2 complete: {} merged candidates", total_candidates);

        // ================================================================
        // Stage 3: LLM Reranking
        // ================================================================

        let (mut results, search_summary) = self.reranker.rerank(
            query,
            merged_candidates,
            request.limit,
        ).await?;

        debug!("Stage 3 complete: {} reranked results", results.len());

        // ================================================================
        // Post-processing: Add source code if requested
        // ================================================================

        if request.include_code {
            self.add_source_code(project_id, &mut results).await;
        }

        let processing_time_ms = start.elapsed().as_millis() as u64;

        info!(
            "MCP search complete: {} results in {}ms",
            results.len(),
            processing_time_ms
        );

        Ok(SearchResponse {
            results,
            search_summary,
            total_candidates,
            processing_time_ms,
        })
    }

    /// Merge keyword and semantic results, deduplicate by qualified_name
    fn merge_and_dedupe(
        &self,
        keyword_candidates: Vec<CandidateResult>,
        semantic_candidates: Vec<CandidateResult>,
    ) -> Vec<CandidateResult> {
        let mut merged: HashMap<String, CandidateResult> = HashMap::new();

        // Add keyword results
        for mut candidate in keyword_candidates {
            let key = candidate.qualified_name.clone();
            if let Some(existing) = merged.get_mut(&key) {
                // Candidate already exists, update keyword score
                existing.keyword_score = existing.keyword_score.max(candidate.keyword_score);
            } else {
                merged.insert(key, candidate);
            }
        }

        // Add semantic results
        for candidate in semantic_candidates {
            let key = candidate.qualified_name.clone();
            if let Some(existing) = merged.get_mut(&key) {
                // Candidate exists from keyword, add semantic score
                existing.semantic_score = existing.semantic_score.max(candidate.semantic_score);
            } else {
                merged.insert(key, candidate);
            }
        }

        // Calculate combined scores and collect
        let mut candidates: Vec<CandidateResult> = merged
            .into_values()
            .map(|mut c| {
                c.calculate_combined_score();
                c
            })
            .collect();

        // Sort by combined score descending
        candidates.sort_by(|a, b| {
            b.combined_score
                .partial_cmp(&a.combined_score)
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        // Limit results
        candidates.truncate(MAX_MERGED_CANDIDATES);

        candidates
    }

    /// Add source code to results
    async fn add_source_code(&self, project_id: &str, results: &mut [SearchResult]) {
        let Some(storage) = &self.storage_service else {
            return;
        };

        for result in results.iter_mut() {
            if let Ok(source_code) = self.read_source_code(
                storage,
                project_id,
                &result.file_path,
                result.start_line,
                result.end_line,
            ).await {
                result.source_code = Some(source_code);
            }
        }
    }

    /// Read source code for a specific range
    async fn read_source_code(
        &self,
        storage: &StorageService,
        project_id: &str,
        file_path: &str,
        start_line: u32,
        end_line: u32,
    ) -> Result<String, AppError> {
        // Get file content from storage
        let content = storage.read_source_file(project_id, file_path)?;

        // Extract lines
        let lines: Vec<&str> = content.lines().collect();
        let start_idx = (start_line as usize).saturating_sub(1);
        let end_idx = (end_line as usize).min(lines.len());

        if start_idx >= lines.len() {
            return Ok(String::new());
        }

        let source_lines: Vec<&str> = lines[start_idx..end_idx].to_vec();
        Ok(source_lines.join("\n"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_merge_and_dedupe_no_overlap() {
        // Create mock candidates
        let keyword_candidates = vec![
            create_test_candidate("test.A", 0.8, 0.0),
            create_test_candidate("test.B", 0.6, 0.0),
        ];

        let semantic_candidates = vec![
            create_test_candidate("test.C", 0.0, 0.9),
            create_test_candidate("test.D", 0.0, 0.7),
        ];

        let searcher = create_mock_search_service();
        let merged = searcher.merge_and_dedupe(keyword_candidates, semantic_candidates);

        assert_eq!(merged.len(), 4);
    }

    #[test]
    fn test_merge_and_dedupe_with_overlap() {
        let keyword_candidates = vec![
            create_test_candidate("test.A", 0.8, 0.0),
        ];

        let semantic_candidates = vec![
            create_test_candidate("test.A", 0.0, 0.9),
        ];

        let searcher = create_mock_search_service();
        let merged = searcher.merge_and_dedupe(keyword_candidates, semantic_candidates);

        assert_eq!(merged.len(), 1);
        let candidate = &merged[0];
        assert_eq!(candidate.keyword_score, 0.8);
        assert_eq!(candidate.semantic_score, 0.9);
        // combined = 0.3*0.8 + 0.7*0.9 = 0.24 + 0.63 = 0.87
        assert!((candidate.combined_score - 0.87).abs() < 0.01);
    }

    fn create_test_candidate(qname: &str, keyword_score: f32, semantic_score: f32) -> CandidateResult {
        let mut c = CandidateResult::new(
            qname.to_string(),
            "Function".to_string(),
            qname.split('.').last().unwrap_or("test").to_string(),
            "test.rs".to_string(),
            1,
            10,
            "Test function".to_string(),
        );
        c.keyword_score = keyword_score;
        c.semantic_score = semantic_score;
        c
    }

    fn create_mock_search_service() -> SearchService {
        struct MockLLM;

        #[async_trait::async_trait]
        impl LLMProvider for MockLLM {
            fn name(&self) -> &str { "mock" }

            async fn chat(
                &self,
                _messages: Vec<crate::ai::ChatMessage>,
                _config: Option<crate::ai::LLMConfig>,
            ) -> Result<crate::ai::LLMResponse, AppError> {
                Ok(crate::ai::LLMResponse {
                    content: "{}".to_string(),
                    usage: None,
                    model: "mock".to_string(),
                    finish_reason: None,
                })
            }
        }

        let client = FalkorDBClient::new("redis://localhost:6379").unwrap();
        SearchService::new(
            client,
            Arc::new(MockLLM),
            "test_key".to_string(),
        )
    }
}
