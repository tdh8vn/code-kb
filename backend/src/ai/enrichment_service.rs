//! Enrichment Service (P5-006, P5-007, P5-008, P5-009, P5-028)
//!
//! Orchestrates the code enrichment process:
//! 1. Check cache for existing enrichment (P5-009)
//! 2. Loads system prompt and feature list for project
//! 3. Builds enrichment prompt with entity context
//! 4. Calls LLM for enrichment
//! 5. Caches result (P5-009)
//! 6. Validates output and creates BELONGS_TO_FEATURE relationship
//! 7. Updates node properties with enrichment data

use std::sync::Arc;
use std::time::Instant;
use chrono::Utc;
use log::{debug, warn};
use sqlx::MySqlPool;

use crate::config::TaskModelsConfig;
use crate::db::falkordb::FalkorDBClient;
use crate::db::graph_schema::{get_graph_name, NodeType, RelationshipType, FeatureAssignmentMethod};
use crate::error::AppError;
use crate::services::{FeatureService, FeatureEmbeddingService, SystemPromptService};

use super::{
    ClassEnrichmentInput, ClassEnrichmentOutput, MethodEnrichmentInput, MethodEnrichmentOutput,
    ModuleEnrichmentInput, ModuleEnrichmentOutput, EnrichmentResult, FeatureInfo,
    LLMProvider, LLMConfig, generate_json,
    EnrichmentCache, CacheMetrics,
    // Batch models (P5-010)
    BatchClassItem, BatchClassEnrichmentOutput, BatchEnrichmentResult,
    BatchMethodItem, BatchMethodEnrichmentOutput,
    // Tool-calling support (P5-023)
    ChatMessageWithTools, get_feature_tool_definitions, FeatureToolExecutor,
    // Two-phase enrichment models (P5-023)
    FeatureDiscoveryOutput, ClassEnrichmentInputWithFeature, ClassEnrichmentOutputNoFeature,
    MethodEnrichmentInputWithFeature, MethodEnrichmentOutputNoFeature,
    // V2 Structured Summary Models (Phase 3)
    FunctionEnrichmentOutputV2, ClassEnrichmentOutputV2, ModuleEnrichmentOutputV2,
    DynamicNodeEnrichmentOutputV2, SummaryChunkService,
};

/// Enrichment service configuration
#[derive(Debug, Clone)]
pub struct EnrichmentConfig {
    /// Cache TTL in seconds (default: 7 days)
    pub cache_ttl_seconds: u64,
    /// Batch size for parallel enrichment
    pub batch_size: usize,
    /// Maximum retries on LLM failure
    pub max_retries: u32,
    /// Use tool-calling for feature discovery (if supported by provider)
    pub use_tool_calling: bool,
    /// Maximum tool iterations before fallback
    pub max_tool_iterations: usize,
}

impl Default for EnrichmentConfig {
    fn default() -> Self {
        EnrichmentConfig {
            cache_ttl_seconds: 7 * 24 * 60 * 60, // 7 days
            batch_size: 5,
            max_retries: 2,
            use_tool_calling: true, // Enable by default
            max_tool_iterations: 5,
        }
    }
}

/// Enrichment service
pub struct EnrichmentService {
    db_pool: MySqlPool,
    falkordb_client: FalkorDBClient,
    llm_provider: Arc<dyn LLMProvider>,
    feature_service: Arc<FeatureService>,
    embedding_service: Option<Arc<FeatureEmbeddingService>>,
    system_prompt_service: SystemPromptService,
    cache: Option<EnrichmentCache>,
    cache_metrics: Arc<CacheMetrics>,
    config: EnrichmentConfig,
    /// Per-task model configuration from .env
    task_models: Option<TaskModelsConfig>,
    /// V2 structured summary chunk service (Phase 3)
    summary_chunk_service: Option<SummaryChunkService>,
}

impl EnrichmentService {
    /// Create a new EnrichmentService without cache
    pub fn new(
        db_pool: MySqlPool,
        falkordb_client: FalkorDBClient,
        llm_provider: Arc<dyn LLMProvider>,
        config: Option<EnrichmentConfig>,
    ) -> Self {
        let feature_service = Arc::new(FeatureService::new(falkordb_client.clone()));
        let system_prompt_service = SystemPromptService::new(db_pool.clone());

        EnrichmentService {
            db_pool,
            falkordb_client: falkordb_client.clone(),
            llm_provider,
            feature_service,
            embedding_service: None,
            system_prompt_service,
            cache: None,
            cache_metrics: Arc::new(CacheMetrics::new()),
            config: config.unwrap_or_default(),
            task_models: None,
            summary_chunk_service: Some(SummaryChunkService::new(falkordb_client)),
        }
    }

    /// Create a new EnrichmentService with Redis cache
    pub fn with_cache(
        db_pool: MySqlPool,
        falkordb_client: FalkorDBClient,
        llm_provider: Arc<dyn LLMProvider>,
        cache: EnrichmentCache,
        config: Option<EnrichmentConfig>,
    ) -> Self {
        let feature_service = Arc::new(FeatureService::new(falkordb_client.clone()));
        let system_prompt_service = SystemPromptService::new(db_pool.clone());

        EnrichmentService {
            db_pool,
            falkordb_client: falkordb_client.clone(),
            llm_provider,
            feature_service,
            embedding_service: None,
            system_prompt_service,
            cache: Some(cache),
            cache_metrics: Arc::new(CacheMetrics::new()),
            config: config.unwrap_or_default(),
            task_models: None,
            summary_chunk_service: Some(SummaryChunkService::new(falkordb_client)),
        }
    }

    /// Create a new EnrichmentService with tool-calling support
    ///
    /// This constructor enables feature discovery via LLM tool-calling
    /// instead of passing all features in the prompt.
    pub fn with_tool_calling(
        db_pool: MySqlPool,
        falkordb_client: FalkorDBClient,
        llm_provider: Arc<dyn LLMProvider>,
        embedding_service: Arc<FeatureEmbeddingService>,
        cache: Option<EnrichmentCache>,
        config: Option<EnrichmentConfig>,
    ) -> Self {
        let feature_service = Arc::new(FeatureService::new(falkordb_client.clone()));
        let system_prompt_service = SystemPromptService::new(db_pool.clone());

        EnrichmentService {
            db_pool,
            falkordb_client: falkordb_client.clone(),
            llm_provider,
            feature_service,
            embedding_service: Some(embedding_service),
            system_prompt_service,
            cache,
            cache_metrics: Arc::new(CacheMetrics::new()),
            config: config.unwrap_or_default(),
            task_models: None,
            summary_chunk_service: Some(SummaryChunkService::new(falkordb_client)),
        }
    }

    /// Set task model configuration from .env
    pub fn with_task_models(mut self, task_models: TaskModelsConfig) -> Self {
        self.task_models = Some(task_models);
        self
    }

    /// Get model name for class enrichment from task_models config
    fn get_class_model(&self) -> String {
        self.task_models
            .as_ref()
            .map(|c| c.enrichment_class.model.clone())
            .unwrap_or_default()
    }

    /// Get model name for method enrichment from task_models config
    fn get_method_model(&self) -> String {
        self.task_models
            .as_ref()
            .map(|c| c.enrichment_method.model.clone())
            .unwrap_or_default()
    }

    /// Get model name for module enrichment from task_models config
    fn get_module_model(&self) -> String {
        self.task_models
            .as_ref()
            .map(|c| c.enrichment_module.model.clone())
            .unwrap_or_default()
    }

    /// Get cache hit/miss statistics
    pub fn get_cache_stats(&self) -> (u64, u64, f64) {
        self.cache_metrics.get_stats()
    }

    /// Enrich a class with LLM analysis + feature assignment
    pub async fn enrich_class(
        &self,
        project_id: &str,
        input: ClassEnrichmentInput,
    ) -> Result<EnrichmentResult<ClassEnrichmentOutput>, AppError> {
        let start = Instant::now();

        // Check cache first (P5-009)
        if let Some(ref cache) = self.cache {
            if let Ok(Some(cached)) = cache
                .get::<ClassEnrichmentOutput>(
                    project_id,
                    "Class",
                    &input.qualified_name,
                    &input.source_code,
                )
                .await
            {
                self.cache_metrics.record_hit();
                log::debug!("Cache hit for class: {}", input.qualified_name);

                // Still need to create relationship and update properties
                if let Some(ref feature_code) = cached.data.feature_code {
                    self.create_feature_relationship(
                        project_id,
                        &input.qualified_name,
                        feature_code,
                        cached.data.feature_confidence,
                        cached.data.feature_reasoning.as_deref(),
                    ).await?;
                }
                self.update_class_properties(project_id, &input.qualified_name, &cached.data).await?;

                return Ok(EnrichmentResult {
                    data: cached.data,
                    qualified_name: input.qualified_name,
                    entity_type: "Class".to_string(),
                    tokens_used: cached.tokens_used,
                    processing_time_ms: start.elapsed().as_millis() as u64,
                    cache_hit: true,
                });
            }
            self.cache_metrics.record_miss();
        }

        // Build the prompt
        let prompt = self.build_class_enrichment_prompt(&input)?;

        // Call LLM with per-task model from config
        let model = self.get_class_model();
        debug!("Class enrichment using model: {}", if model.is_empty() { "(provider default)" } else { &model });
        let llm_config = LLMConfig {
            model,
            temperature: Some(0.1),
            max_tokens: Some(2048),
            ..Default::default()
        };

        let response: ClassEnrichmentOutput = generate_json(
            self.llm_provider.as_ref(),
            &prompt,
            None,
            Some(llm_config),
        ).await?;

        let tokens_used = 0u32; // Would come from response

        // Store in cache (P5-009)
        if let Some(ref cache) = self.cache {
            if let Err(e) = cache
                .set(
                    project_id,
                    "Class",
                    &input.qualified_name,
                    &input.source_code,
                    &response,
                    Some(tokens_used),
                )
                .await
            {
                log::warn!("Failed to cache class enrichment: {}", e);
            }
        }

        // Create BELONGS_TO_FEATURE relationship if feature_code is present
        if let Some(ref feature_code) = response.feature_code {
            self.create_feature_relationship(
                project_id,
                &input.qualified_name,
                feature_code,
                response.feature_confidence,
                response.feature_reasoning.as_deref(),
            ).await?;
        }

        // Update node properties with enrichment data
        self.update_class_properties(project_id, &input.qualified_name, &response).await?;

        Ok(EnrichmentResult {
            data: response,
            qualified_name: input.qualified_name,
            entity_type: "Class".to_string(),
            tokens_used: Some(tokens_used),
            processing_time_ms: start.elapsed().as_millis() as u64,
            cache_hit: false,
        })
    }

    /// Enrich a method with LLM analysis + feature assignment
    pub async fn enrich_method(
        &self,
        project_id: &str,
        input: MethodEnrichmentInput,
    ) -> Result<EnrichmentResult<MethodEnrichmentOutput>, AppError> {
        let start = Instant::now();

        // Check cache first (P5-009)
        if let Some(ref cache) = self.cache {
            if let Ok(Some(cached)) = cache
                .get::<MethodEnrichmentOutput>(
                    project_id,
                    "Method",
                    &input.qualified_name,
                    &input.source_code,
                )
                .await
            {
                self.cache_metrics.record_hit();
                log::debug!("Cache hit for method: {}", input.qualified_name);

                if let Some(ref feature_code) = cached.data.feature_code {
                    self.create_feature_relationship(
                        project_id,
                        &input.qualified_name,
                        feature_code,
                        cached.data.feature_confidence,
                        cached.data.feature_reasoning.as_deref(),
                    ).await?;
                }
                self.update_method_properties(project_id, &input.qualified_name, &cached.data).await?;

                return Ok(EnrichmentResult {
                    data: cached.data,
                    qualified_name: input.qualified_name,
                    entity_type: "Method".to_string(),
                    tokens_used: cached.tokens_used,
                    processing_time_ms: start.elapsed().as_millis() as u64,
                    cache_hit: true,
                });
            }
            self.cache_metrics.record_miss();
        }

        let prompt = self.build_method_enrichment_prompt(&input)?;

        // Use per-task model from config
        let model = self.get_method_model();
        debug!("Method enrichment using model: {}", if model.is_empty() { "(provider default)" } else { &model });
        let llm_config = LLMConfig {
            model,
            temperature: Some(0.1),
            max_tokens: Some(2048),
            ..Default::default()
        };

        let response: MethodEnrichmentOutput = generate_json(
            self.llm_provider.as_ref(),
            &prompt,
            None,
            Some(llm_config),
        ).await?;

        let tokens_used = 0u32;

        // Store in cache (P5-009)
        if let Some(ref cache) = self.cache {
            if let Err(e) = cache
                .set(
                    project_id,
                    "Method",
                    &input.qualified_name,
                    &input.source_code,
                    &response,
                    Some(tokens_used),
                )
                .await
            {
                log::warn!("Failed to cache method enrichment: {}", e);
            }
        }

        // Create feature relationship
        if let Some(ref feature_code) = response.feature_code {
            self.create_feature_relationship(
                project_id,
                &input.qualified_name,
                feature_code,
                response.feature_confidence,
                response.feature_reasoning.as_deref(),
            ).await?;
        }

        // Update node properties
        self.update_method_properties(project_id, &input.qualified_name, &response).await?;

        Ok(EnrichmentResult {
            data: response,
            qualified_name: input.qualified_name,
            entity_type: "Method".to_string(),
            tokens_used: Some(tokens_used),
            processing_time_ms: start.elapsed().as_millis() as u64,
            cache_hit: false,
        })
    }

    /// Enrich a module with LLM analysis + feature assignment
    pub async fn enrich_module(
        &self,
        project_id: &str,
        input: ModuleEnrichmentInput,
    ) -> Result<EnrichmentResult<ModuleEnrichmentOutput>, AppError> {
        let start = Instant::now();

        // Create a content hash from module structure (exports, classes, functions)
        let content_for_hash = format!(
            "{}:{}:{}",
            input.exports.join(","),
            input.classes.join(","),
            input.functions.join(",")
        );

        // Check cache first (P5-009)
        if let Some(ref cache) = self.cache {
            if let Ok(Some(cached)) = cache
                .get::<ModuleEnrichmentOutput>(
                    project_id,
                    "Module",
                    &input.qualified_name,
                    &content_for_hash,
                )
                .await
            {
                self.cache_metrics.record_hit();
                log::debug!("Cache hit for module: {}", input.qualified_name);

                for (i, feature_code) in cached.data.feature_codes.iter().enumerate() {
                    let confidence = cached.data.feature_confidences.get(i).copied().unwrap_or(0.85);
                    self.create_feature_relationship(
                        project_id,
                        &input.qualified_name,
                        feature_code,
                        confidence,
                        None,
                    ).await?;
                }
                self.update_module_properties(project_id, &input.qualified_name, &cached.data).await?;

                return Ok(EnrichmentResult {
                    data: cached.data,
                    qualified_name: input.qualified_name,
                    entity_type: "Module".to_string(),
                    tokens_used: cached.tokens_used,
                    processing_time_ms: start.elapsed().as_millis() as u64,
                    cache_hit: true,
                });
            }
            self.cache_metrics.record_miss();
        }

        let prompt = self.build_module_enrichment_prompt(&input)?;

        // Use per-task model from config
        let model = self.get_module_model();
        debug!("Module enrichment using model: {}", if model.is_empty() { "(provider default)" } else { &model });
        let llm_config = LLMConfig {
            model,
            temperature: Some(0.1),
            max_tokens: Some(2048),
            ..Default::default()
        };

        let response: ModuleEnrichmentOutput = generate_json(
            self.llm_provider.as_ref(),
            &prompt,
            None,
            Some(llm_config),
        ).await?;

        let tokens_used = 0u32;

        // Store in cache (P5-009)
        if let Some(ref cache) = self.cache {
            if let Err(e) = cache
                .set(
                    project_id,
                    "Module",
                    &input.qualified_name,
                    &content_for_hash,
                    &response,
                    Some(tokens_used),
                )
                .await
            {
                log::warn!("Failed to cache module enrichment: {}", e);
            }
        }

        // Modules can have multiple features
        for (i, feature_code) in response.feature_codes.iter().enumerate() {
            let confidence = response.feature_confidences.get(i).copied().unwrap_or(0.85);
            self.create_feature_relationship(
                project_id,
                &input.qualified_name,
                feature_code,
                confidence,
                None,
            ).await?;
        }

        // Update node properties
        self.update_module_properties(project_id, &input.qualified_name, &response).await?;

        Ok(EnrichmentResult {
            data: response,
            qualified_name: input.qualified_name,
            entity_type: "Module".to_string(),
            tokens_used: Some(tokens_used),
            processing_time_ms: start.elapsed().as_millis() as u64,
            cache_hit: false,
        })
    }

    // =========================================================================
    // BATCH ENRICHMENT METHODS (P5-010)
    // =========================================================================

    /// Enrich multiple classes in a single LLM call (up to batch_size)
    ///
    /// This reduces API costs by batching multiple entities per request.
    /// Cache is still checked individually for each class.
    pub async fn enrich_classes_batch(
        &self,
        project_id: &str,
        classes: Vec<BatchClassItem>,
        system_prompt: &str,
        features: Vec<FeatureInfo>,
    ) -> Result<BatchEnrichmentResult<ClassEnrichmentOutput>, AppError> {
        let start = Instant::now();
        let mut results = Vec::new();
        let mut cache_hits = 0usize;
        let mut llm_calls = 0usize;
        let mut total_tokens = 0u32;

        // Check cache for each class first
        let mut uncached_classes: Vec<(usize, BatchClassItem)> = Vec::new();

        for (idx, class) in classes.into_iter().enumerate() {
            if let Some(ref cache) = self.cache {
                if let Ok(Some(cached)) = cache
                    .get::<ClassEnrichmentOutput>(
                        project_id,
                        "Class",
                        &class.qualified_name,
                        &class.source_code,
                    )
                    .await
                {
                    self.cache_metrics.record_hit();
                    cache_hits += 1;

                    // Still need to create relationship and update properties
                    if let Some(ref feature_code) = cached.data.feature_code {
                        let _ = self.create_feature_relationship(
                            project_id,
                            &class.qualified_name,
                            feature_code,
                            cached.data.feature_confidence,
                            cached.data.feature_reasoning.as_deref(),
                        ).await;
                    }
                    let _ = self.update_class_properties(project_id, &class.qualified_name, &cached.data).await;

                    results.push(EnrichmentResult {
                        data: cached.data,
                        qualified_name: class.qualified_name,
                        entity_type: "Class".to_string(),
                        tokens_used: cached.tokens_used,
                        processing_time_ms: 0,
                        cache_hit: true,
                    });
                    continue;
                }
                self.cache_metrics.record_miss();
            }
            uncached_classes.push((idx, class));
        }

        // Process uncached classes in batches
        for batch in uncached_classes.chunks(self.config.batch_size) {
            if batch.is_empty() {
                continue;
            }

            let batch_items: Vec<_> = batch.iter()
                .enumerate()
                .map(|(i, (_, item))| BatchClassItem {
                    index: i,
                    class_name: item.class_name.clone(),
                    qualified_name: item.qualified_name.clone(),
                    file_path: item.file_path.clone(),
                    language: item.language.clone(),
                    source_code: item.source_code.clone(),
                })
                .collect();

            // Build batch prompt
            let prompt = self.build_batch_class_enrichment_prompt(system_prompt, &features, &batch_items)?;

            // Use per-task model from config
            let model = self.get_class_model();
            let llm_config = LLMConfig {
                model,
                temperature: Some(0.1),
                max_tokens: Some(4096), // Larger for batch
                ..Default::default()
            };

            // Call LLM for batch
            match generate_json::<BatchClassEnrichmentOutput>(
                self.llm_provider.as_ref(),
                &prompt,
                None,
                Some(llm_config),
            ).await {
                Ok(batch_response) => {
                    llm_calls += 1;
                    let tokens_per_item = 0u32; // Would come from response

                    // Process each result
                    for (batch_idx, result_item) in batch_response.results.into_iter().enumerate() {
                        if let Some((_, original_class)) = batch.get(batch_idx) {
                            total_tokens += tokens_per_item;

                            // Store in cache
                            if let Some(ref cache) = self.cache {
                                let _ = cache
                                    .set(
                                        project_id,
                                        "Class",
                                        &original_class.qualified_name,
                                        &original_class.source_code,
                                        &result_item.enrichment,
                                        Some(tokens_per_item),
                                    )
                                    .await;
                            }

                            // Create feature relationship
                            if let Some(ref feature_code) = result_item.enrichment.feature_code {
                                let _ = self.create_feature_relationship(
                                    project_id,
                                    &original_class.qualified_name,
                                    feature_code,
                                    result_item.enrichment.feature_confidence,
                                    result_item.enrichment.feature_reasoning.as_deref(),
                                ).await;
                            }

                            // Update properties
                            let _ = self.update_class_properties(
                                project_id,
                                &original_class.qualified_name,
                                &result_item.enrichment,
                            ).await;

                            results.push(EnrichmentResult {
                                data: result_item.enrichment,
                                qualified_name: original_class.qualified_name.clone(),
                                entity_type: "Class".to_string(),
                                tokens_used: Some(tokens_per_item),
                                processing_time_ms: 0,
                                cache_hit: false,
                            });
                        }
                    }
                }
                Err(e) => {
                    log::error!("Batch class enrichment failed: {}", e);
                    // On failure, skip this batch
                }
            }
        }

        Ok(BatchEnrichmentResult {
            results,
            total_tokens,
            total_processing_time_ms: start.elapsed().as_millis() as u64,
            cache_hits,
            llm_calls,
        })
    }

    /// Enrich multiple methods in a single LLM call (up to batch_size)
    pub async fn enrich_methods_batch(
        &self,
        project_id: &str,
        methods: Vec<BatchMethodItem>,
        system_prompt: &str,
        features: Vec<FeatureInfo>,
    ) -> Result<BatchEnrichmentResult<MethodEnrichmentOutput>, AppError> {
        let start = Instant::now();
        let mut results = Vec::new();
        let mut cache_hits = 0usize;
        let mut llm_calls = 0usize;
        let mut total_tokens = 0u32;

        // Check cache for each method first
        let mut uncached_methods: Vec<(usize, BatchMethodItem)> = Vec::new();

        for (idx, method) in methods.into_iter().enumerate() {
            if let Some(ref cache) = self.cache {
                if let Ok(Some(cached)) = cache
                    .get::<MethodEnrichmentOutput>(
                        project_id,
                        "Method",
                        &method.qualified_name,
                        &method.source_code,
                    )
                    .await
                {
                    self.cache_metrics.record_hit();
                    cache_hits += 1;

                    if let Some(ref feature_code) = cached.data.feature_code {
                        let _ = self.create_feature_relationship(
                            project_id,
                            &method.qualified_name,
                            feature_code,
                            cached.data.feature_confidence,
                            cached.data.feature_reasoning.as_deref(),
                        ).await;
                    }
                    let _ = self.update_method_properties(project_id, &method.qualified_name, &cached.data).await;

                    results.push(EnrichmentResult {
                        data: cached.data,
                        qualified_name: method.qualified_name,
                        entity_type: "Method".to_string(),
                        tokens_used: cached.tokens_used,
                        processing_time_ms: 0,
                        cache_hit: true,
                    });
                    continue;
                }
                self.cache_metrics.record_miss();
            }
            uncached_methods.push((idx, method));
        }

        // Process uncached methods in batches
        for batch in uncached_methods.chunks(self.config.batch_size) {
            if batch.is_empty() {
                continue;
            }

            let batch_items: Vec<_> = batch.iter()
                .enumerate()
                .map(|(i, (_, item))| BatchMethodItem {
                    index: i,
                    method_name: item.method_name.clone(),
                    class_name: item.class_name.clone(),
                    qualified_name: item.qualified_name.clone(),
                    file_path: item.file_path.clone(),
                    language: item.language.clone(),
                    source_code: item.source_code.clone(),
                })
                .collect();

            let prompt = self.build_batch_method_enrichment_prompt(system_prompt, &features, &batch_items)?;

            // Use per-task model from config
            let model = self.get_method_model();
            let llm_config = LLMConfig {
                model,
                temperature: Some(0.1),
                max_tokens: Some(4096),
                ..Default::default()
            };

            match generate_json::<BatchMethodEnrichmentOutput>(
                self.llm_provider.as_ref(),
                &prompt,
                None,
                Some(llm_config),
            ).await {
                Ok(batch_response) => {
                    llm_calls += 1;
                    let tokens_per_item = 0u32;

                    for (batch_idx, result_item) in batch_response.results.into_iter().enumerate() {
                        if let Some((_, original_method)) = batch.get(batch_idx) {
                            total_tokens += tokens_per_item;

                            if let Some(ref cache) = self.cache {
                                let _ = cache
                                    .set(
                                        project_id,
                                        "Method",
                                        &original_method.qualified_name,
                                        &original_method.source_code,
                                        &result_item.enrichment,
                                        Some(tokens_per_item),
                                    )
                                    .await;
                            }

                            if let Some(ref feature_code) = result_item.enrichment.feature_code {
                                let _ = self.create_feature_relationship(
                                    project_id,
                                    &original_method.qualified_name,
                                    feature_code,
                                    result_item.enrichment.feature_confidence,
                                    result_item.enrichment.feature_reasoning.as_deref(),
                                ).await;
                            }

                            let _ = self.update_method_properties(
                                project_id,
                                &original_method.qualified_name,
                                &result_item.enrichment,
                            ).await;

                            results.push(EnrichmentResult {
                                data: result_item.enrichment,
                                qualified_name: original_method.qualified_name.clone(),
                                entity_type: "Method".to_string(),
                                tokens_used: Some(tokens_per_item),
                                processing_time_ms: 0,
                                cache_hit: false,
                            });
                        }
                    }
                }
                Err(e) => {
                    log::error!("Batch method enrichment failed: {}", e);
                }
            }
        }

        Ok(BatchEnrichmentResult {
            results,
            total_tokens,
            total_processing_time_ms: start.elapsed().as_millis() as u64,
            cache_hits,
            llm_calls,
        })
    }

    /// Get project context for enrichment (system prompt + features)
    pub async fn get_project_context(
        &self,
        project_id: &str,
    ) -> Result<(String, Vec<FeatureInfo>), AppError> {
        // Get system prompt
        let system_prompt = self.system_prompt_service
            .get_active_prompt(project_id)
            .await?
            .map(|p| p.content)
            .unwrap_or_else(|| "No project context available.".to_string());

        // Get features
        let feature_list = self.feature_service.list_features(project_id).await?;
        let features: Vec<FeatureInfo> = feature_list.features
            .into_iter()
            .map(|f| FeatureInfo {
                code: f.code,
                name: f.name,
                description: f.description,
                keywords: f.keywords,
            })
            .collect();

        Ok((system_prompt, features))
    }

    // =========================================================================
    // Private helper methods
    // =========================================================================

    /// Build class enrichment prompt
    fn build_class_enrichment_prompt(&self, input: &ClassEnrichmentInput) -> Result<String, AppError> {
        let features_str = input.features
            .iter()
            .map(|f| format!("- **{}**: {} - {}", f.code, f.name, f.description))
            .collect::<Vec<_>>()
            .join("\n");

        let prompt = format!(r#"# Task: Analyze the following class and extract metadata

## Project Context
{}

## Available Features (You MUST choose from this list)
{}

## Class to Analyze
- **Name**: {}
- **Qualified Name**: {}
- **File**: {}
- **Language**: {}

```{}
{}
```

## Required Output (JSON)
Analyze this class and return a JSON object with these fields:
- feature_code: Which feature does this class belong to? (from the list above, or null if uncertain)
- feature_confidence: Confidence score 0.0-1.0
- feature_reasoning: Brief explanation of why this feature
- business_purpose: What business problem does this class solve? (1-2 sentences)
- summary: Short description for search (1 sentence)
- layer: Architectural layer (Presentation, Application, Business, DataAccess, Infrastructure, CrossCutting)
- architectural_role: Primary role (Controller, Service, Repository, Entity, DTO, Utility, Factory, Other)
- complexity_level: Complexity (Low, Medium, High, VeryHigh)
- design_patterns: Array of design patterns used
- code_smells: Array of code smells detected
- security_concerns: Array of security issues

Return ONLY valid JSON, no markdown code blocks."#,
            input.system_prompt,
            features_str,
            input.class_name,
            input.qualified_name,
            input.file_path,
            input.language,
            input.language,
            input.source_code
        );

        Ok(prompt)
    }

    /// Build method enrichment prompt
    fn build_method_enrichment_prompt(&self, input: &MethodEnrichmentInput) -> Result<String, AppError> {
        let features_str = input.features
            .iter()
            .map(|f| format!("- **{}**: {}", f.code, f.name))
            .collect::<Vec<_>>()
            .join("\n");

        let prompt = format!(r#"# Task: Analyze the following method and extract metadata

## Project Context
{}

## Available Features
{}

## Method to Analyze
- **Name**: {}
- **Class**: {}
- **Qualified Name**: {}
- **File**: {}
- **Language**: {}

```{}
{}
```

## Required Output (JSON)
- feature_code: Feature this method belongs to (or null)
- feature_confidence: 0.0-1.0
- feature_reasoning: Why this feature
- business_purpose: What does this method do?
- summary: Short description
- logic_steps: Array of step-by-step logic
- input_validation: How inputs are validated
- error_scenarios: Possible error conditions
- time_complexity: Big O time
- space_complexity: Big O space
- test_scenarios: Suggested test cases

Return ONLY valid JSON."#,
            input.system_prompt,
            features_str,
            input.method_name,
            input.class_name,
            input.qualified_name,
            input.file_path,
            input.language,
            input.language,
            input.source_code
        );

        Ok(prompt)
    }

    /// Build module enrichment prompt
    fn build_module_enrichment_prompt(&self, input: &ModuleEnrichmentInput) -> Result<String, AppError> {
        let features_str = input.features
            .iter()
            .map(|f| format!("- **{}**: {}", f.code, f.name))
            .collect::<Vec<_>>()
            .join("\n");

        let prompt = format!(r#"# Task: Analyze the following module and extract metadata

## Project Context
{}

## Available Features
{}

## Module to Analyze
- **Name**: {}
- **Qualified Name**: {}
- **File**: {}
- **Language**: {}
- **Exports**: {}

## Required Output (JSON)
- feature_codes: Array of features this module supports
- feature_confidences: Array of confidence scores
- business_capabilities: What business capabilities does this provide?
- summary: Short description
- module_role: Role (Core, Support, Integration, Utility)
- cohesion_level: High, Medium, Low
- coupling_level: Low, Medium, High

Return ONLY valid JSON."#,
            input.system_prompt,
            features_str,
            input.module_name,
            input.qualified_name,
            input.file_path,
            input.language,
            input.exports.join(", ")
        );

        Ok(prompt)
    }

    // =========================================================================
    // BATCH PROMPT BUILDERS (P5-010)
    // =========================================================================

    /// Build batch class enrichment prompt
    fn build_batch_class_enrichment_prompt(
        &self,
        system_prompt: &str,
        features: &[FeatureInfo],
        classes: &[BatchClassItem],
    ) -> Result<String, AppError> {
        let features_str = features
            .iter()
            .map(|f| format!("- **{}**: {} - {}", f.code, f.name, f.description))
            .collect::<Vec<_>>()
            .join("\n");

        let mut classes_section = String::new();
        for class in classes {
            classes_section.push_str(&format!(
                r#"
### Class {} (index: {})
- **Name**: {}
- **Qualified Name**: {}
- **File**: {}
- **Language**: {}

```{}
{}
```
"#,
                class.index,
                class.index,
                class.class_name,
                class.qualified_name,
                class.file_path,
                class.language,
                class.language,
                class.source_code
            ));
        }

        let prompt = format!(r#"# Task: Analyze multiple classes and extract metadata for each

## Project Context
{}

## Available Features (You MUST choose from this list)
{}

## Classes to Analyze
{}

## Required Output (JSON)
Return a JSON object with a "results" array. Each result must have:
- index: The class index number (0, 1, 2, etc.)
- feature_code: Which feature does this class belong to? (from the list above, or null)
- feature_confidence: Confidence score 0.0-1.0
- feature_reasoning: Brief explanation
- business_purpose: What business problem does this class solve?
- summary: Short description for search
- layer: Architectural layer (Presentation, Application, Business, DataAccess, Infrastructure, CrossCutting)
- architectural_role: Primary role (Controller, Service, Repository, Entity, DTO, Utility, Factory, Other)
- complexity_level: Complexity (Low, Medium, High, VeryHigh)
- design_patterns: Array of design patterns used
- code_smells: Array of code smells detected
- security_concerns: Array of security issues

Example output format:
{{
  "results": [
    {{
      "index": 0,
      "feature_code": "USER_AUTH",
      "feature_confidence": 0.9,
      ...
    }},
    {{
      "index": 1,
      ...
    }}
  ]
}}

Return ONLY valid JSON, no markdown code blocks."#,
            system_prompt,
            features_str,
            classes_section
        );

        Ok(prompt)
    }

    /// Build batch method enrichment prompt
    fn build_batch_method_enrichment_prompt(
        &self,
        system_prompt: &str,
        features: &[FeatureInfo],
        methods: &[BatchMethodItem],
    ) -> Result<String, AppError> {
        let features_str = features
            .iter()
            .map(|f| format!("- **{}**: {}", f.code, f.name))
            .collect::<Vec<_>>()
            .join("\n");

        let mut methods_section = String::new();
        for method in methods {
            methods_section.push_str(&format!(
                r#"
### Method {} (index: {})
- **Name**: {}
- **Class**: {}
- **Qualified Name**: {}
- **File**: {}
- **Language**: {}

```{}
{}
```
"#,
                method.index,
                method.index,
                method.method_name,
                method.class_name,
                method.qualified_name,
                method.file_path,
                method.language,
                method.language,
                method.source_code
            ));
        }

        let prompt = format!(r#"# Task: Analyze multiple methods and extract metadata for each

## Project Context
{}

## Available Features
{}

## Methods to Analyze
{}

## Required Output (JSON)
Return a JSON object with a "results" array. Each result must have:
- index: The method index number
- feature_code: Feature this method belongs to (or null)
- feature_confidence: 0.0-1.0
- feature_reasoning: Why this feature
- business_purpose: What does this method do?
- summary: Short description
- logic_steps: Array of step-by-step logic
- input_validation: How inputs are validated
- error_scenarios: Possible error conditions
- time_complexity: Big O time
- space_complexity: Big O space
- test_scenarios: Suggested test cases

Example output:
{{
  "results": [
    {{"index": 0, "feature_code": "PAYMENT", ...}},
    {{"index": 1, ...}}
  ]
}}

Return ONLY valid JSON."#,
            system_prompt,
            features_str,
            methods_section
        );

        Ok(prompt)
    }

    /// Create BELONGS_TO_FEATURE relationship
    async fn create_feature_relationship(
        &self,
        project_id: &str,
        entity_qualified_name: &str,
        feature_code: &str,
        confidence: f32,
        reasoning: Option<&str>,
    ) -> Result<(), AppError> {
        let graph_name = get_graph_name(project_id);
        let now = Utc::now().timestamp();

        // First check if feature exists
        let check_query = format!(
            "MATCH (f:{} {{code: '{}', tenant_id: '{}'}}) RETURN f",
            NodeType::Feature.as_str(),
            escape_cypher_string(feature_code),
            escape_cypher_string(project_id)
        );

        let _ = self.falkordb_client.query(&graph_name, &check_query);

        // Create or update the relationship
        // Note: Entity nodes don't have tenant_id (graph-per-tenant isolation), but Feature nodes do
        let query = format!(
            r#"MATCH (e {{qualified_name: '{}'}}),
                     (f:{} {{code: '{}', tenant_id: '{}'}})
            MERGE (e)-[r:{}]->(f)
            SET r.confidence = {},
                r.assignment_method = '{}',
                r.assigned_at = {},
                r.assigned_by = 'enrichment',
                r.reasoning = {}
            RETURN r"#,
            escape_cypher_string(entity_qualified_name),
            NodeType::Feature.as_str(),
            escape_cypher_string(feature_code),
            escape_cypher_string(project_id),
            RelationshipType::BelongsToFeature.as_str(),
            confidence,
            FeatureAssignmentMethod::Llm.as_str(),
            now,
            reasoning.map(|r| format!("'{}'", escape_cypher_string(r))).unwrap_or_else(|| "null".to_string())
        );

        self.falkordb_client
            .query(&graph_name, &query)
            .map_err(|e| AppError::InternalError(format!("Failed to create feature relationship: {}", e)))?;

        Ok(())
    }

    /// Update class node properties with enrichment data
    async fn update_class_properties(
        &self,
        project_id: &str,
        qualified_name: &str,
        enrichment: &ClassEnrichmentOutput,
    ) -> Result<(), AppError> {
        let graph_name = get_graph_name(project_id);

        let patterns_json = serde_json::to_string(&enrichment.design_patterns).unwrap_or_default();
        let smells_json = serde_json::to_string(&enrichment.code_smells).unwrap_or_default();
        let security_json = serde_json::to_string(&enrichment.security_concerns).unwrap_or_default();

        // Note: tenant_id filter removed - graph-per-tenant isolation via graph_name
        // V2 Schema: Use DefinitionNode with definition_type filter
        let query = format!(
            r#"MATCH (c:DefinitionNode {{qualified_name: '{}', definition_type: '{}'}})
            SET c.enriched = true,
                c.business_purpose = '{}',
                c.summary = '{}',
                c.layer = '{}',
                c.architectural_role = '{}',
                c.complexity_level = '{}',
                c.design_patterns = '{}',
                c.code_smells = '{}',
                c.security_concerns = '{}',
                c.enriched_at = {}
            RETURN c"#,
            escape_cypher_string(qualified_name),
            NodeType::Class.as_str(),
            escape_cypher_string(&enrichment.business_purpose),
            escape_cypher_string(&enrichment.summary),
            escape_cypher_string(&enrichment.layer),
            escape_cypher_string(&enrichment.architectural_role),
            escape_cypher_string(&enrichment.complexity_level),
            escape_cypher_string(&patterns_json),
            escape_cypher_string(&smells_json),
            escape_cypher_string(&security_json),
            Utc::now().timestamp()
        );

        self.falkordb_client
            .query(&graph_name, &query)
            .map_err(|e| AppError::InternalError(format!("Failed to update class properties: {}", e)))?;

        Ok(())
    }

    /// Update method node properties
    async fn update_method_properties(
        &self,
        project_id: &str,
        qualified_name: &str,
        enrichment: &MethodEnrichmentOutput,
    ) -> Result<(), AppError> {
        let graph_name = get_graph_name(project_id);

        let steps_json = serde_json::to_string(&enrichment.logic_steps).unwrap_or_default();
        let errors_json = serde_json::to_string(&enrichment.error_scenarios).unwrap_or_default();
        let tests_json = serde_json::to_string(&enrichment.test_scenarios).unwrap_or_default();

        // Note: tenant_id filter removed - graph-per-tenant isolation via graph_name
        // V2 Schema: Use DefinitionNode with definition_type filter
        let query = format!(
            r#"MATCH (m:DefinitionNode {{qualified_name: '{}'}})
            WHERE m.definition_type IN ['Method', 'Function']
            SET m.enriched = true,
                m.business_purpose = '{}',
                m.summary = '{}',
                m.logic_steps = '{}',
                m.error_scenarios = '{}',
                m.time_complexity = {},
                m.space_complexity = {},
                m.test_scenarios = '{}',
                m.enriched_at = {}
            RETURN m"#,
            escape_cypher_string(qualified_name),
            escape_cypher_string(&enrichment.business_purpose),
            escape_cypher_string(&enrichment.summary),
            escape_cypher_string(&steps_json),
            escape_cypher_string(&errors_json),
            enrichment.time_complexity.as_ref().map(|t| format!("'{}'", escape_cypher_string(t))).unwrap_or_else(|| "null".to_string()),
            enrichment.space_complexity.as_ref().map(|t| format!("'{}'", escape_cypher_string(t))).unwrap_or_else(|| "null".to_string()),
            escape_cypher_string(&tests_json),
            Utc::now().timestamp()
        );

        self.falkordb_client
            .query(&graph_name, &query)
            .map_err(|e| AppError::InternalError(format!("Failed to update method properties: {}", e)))?;

        Ok(())
    }

    /// Update module node properties
    async fn update_module_properties(
        &self,
        project_id: &str,
        qualified_name: &str,
        enrichment: &ModuleEnrichmentOutput,
    ) -> Result<(), AppError> {
        let graph_name = get_graph_name(project_id);

        let capabilities_json = serde_json::to_string(&enrichment.business_capabilities).unwrap_or_default();

        // Note: tenant_id filter removed - graph-per-tenant isolation via graph_name
        // V2 Schema: Use DefinitionNode with definition_type filter
        let query = format!(
            r#"MATCH (m:DefinitionNode {{qualified_name: '{}', definition_type: '{}'}})
            SET m.enriched = true,
                m.summary = '{}',
                m.business_capabilities = '{}',
                m.module_role = '{}',
                m.cohesion_level = '{}',
                m.coupling_level = '{}',
                m.enriched_at = {}
            RETURN m"#,
            escape_cypher_string(qualified_name),
            NodeType::Module.as_str(),
            escape_cypher_string(&enrichment.summary),
            escape_cypher_string(&capabilities_json),
            escape_cypher_string(&enrichment.module_role),
            escape_cypher_string(&enrichment.cohesion_level),
            escape_cypher_string(&enrichment.coupling_level),
            Utc::now().timestamp()
        );

        self.falkordb_client
            .query(&graph_name, &query)
            .map_err(|e| AppError::InternalError(format!("Failed to update module properties: {}", e)))?;

        Ok(())
    }

    // =========================================================================
    // Tool-calling enrichment methods (P5-023)
    // =========================================================================

    /// Enrich a class using tool-calling for feature discovery
    ///
    /// This method uses LLM tool-calling to let the model search for
    /// appropriate features instead of providing the full feature list
    /// in the prompt. Falls back to regular enrichment if tool-calling
    /// isn't supported or fails.
    ///
    /// # Arguments
    ///
    /// * `project_id` - Project ID
    /// * `input` - Class enrichment input (features field ignored when using tools)
    ///
    /// # Returns
    ///
    /// Enrichment result with feature assignment
    pub async fn enrich_class_with_tools(
        &self,
        project_id: &str,
        input: ClassEnrichmentInput,
    ) -> Result<EnrichmentResult<ClassEnrichmentOutput>, AppError> {
        let start = Instant::now();

        // Check if tool-calling is enabled and supported
        if !self.config.use_tool_calling || !self.llm_provider.supports_tools() {
            debug!("Tool-calling not available, falling back to regular enrichment");
            return self.enrich_class(project_id, input).await;
        }

        // Embedding service required for tool-calling
        let embedding_service = match &self.embedding_service {
            Some(svc) => svc.clone(),
            None => {
                debug!("Embedding service not configured, falling back to regular enrichment");
                return self.enrich_class(project_id, input).await;
            }
        };

        // Check cache first (P5-009)
        if let Some(ref cache) = self.cache {
            if let Ok(Some(cached)) = cache
                .get::<ClassEnrichmentOutput>(
                    project_id,
                    "Class",
                    &input.qualified_name,
                    &input.source_code,
                )
                .await
            {
                self.cache_metrics.record_hit();
                debug!("Cache hit for class: {}", input.qualified_name);

                if let Some(ref feature_code) = cached.data.feature_code {
                    self.create_feature_relationship(
                        project_id,
                        &input.qualified_name,
                        feature_code,
                        cached.data.feature_confidence,
                        cached.data.feature_reasoning.as_deref(),
                    ).await?;
                }
                self.update_class_properties(project_id, &input.qualified_name, &cached.data).await?;

                return Ok(EnrichmentResult {
                    data: cached.data,
                    qualified_name: input.qualified_name,
                    entity_type: "Class".to_string(),
                    tokens_used: cached.tokens_used,
                    processing_time_ms: start.elapsed().as_millis() as u64,
                    cache_hit: true,
                });
            }
            self.cache_metrics.record_miss();
        }

        // Build prompt WITHOUT features (LLM will discover them via tools)
        let prompt = self.build_class_enrichment_prompt_for_tools(&input)?;

        // Get tool definitions
        let tools = get_feature_tool_definitions();

        // Create tool executor
        let tool_executor = FeatureToolExecutor::new(
            self.feature_service.clone(),
            embedding_service,
        );

        // Initialize conversation with system and user messages
        let mut messages = vec![
            ChatMessageWithTools::system(
                "You are a code analysis assistant. Use the available tools to search for and \
                 discover appropriate features for the code you're analyzing. \
                 After finding a suitable feature, return your analysis as JSON."
            ),
            ChatMessageWithTools::user(&prompt),
        ];

        let llm_config = LLMConfig {
            model: String::new(), // Use default
            temperature: Some(0.1),
            max_tokens: Some(2048),
            ..Default::default()
        };

        // Tool-calling loop
        let mut iterations = 0;
        let max_iterations = self.config.max_tool_iterations;
        let mut total_tokens = 0u32;

        loop {
            iterations += 1;
            if iterations > max_iterations {
                warn!(
                    "Tool-calling exceeded max iterations ({}), falling back to regular enrichment",
                    max_iterations
                );
                return self.enrich_class(project_id, input).await;
            }

            let response = self.llm_provider
                .chat_with_tools(messages.clone(), tools.clone(), Some(llm_config.clone()))
                .await?;

            if let Some(usage) = &response.usage {
                total_tokens += usage.total_tokens;
            }

            // If no tool calls, parse the final response
            if !response.has_tool_calls() {
                debug!(
                    "Tool-calling completed after {} iterations, {} tokens",
                    iterations, total_tokens
                );

                // Parse the JSON response
                let content = response.content.trim();
                let json_str = if content.starts_with("```json") {
                    content
                        .strip_prefix("```json")
                        .and_then(|s| s.strip_suffix("```"))
                        .unwrap_or(content)
                        .trim()
                } else if content.starts_with("```") {
                    content
                        .strip_prefix("```")
                        .and_then(|s| s.strip_suffix("```"))
                        .unwrap_or(content)
                        .trim()
                } else {
                    content
                };

                let enrichment_output: ClassEnrichmentOutput = serde_json::from_str(json_str)
                    .map_err(|e| {
                        warn!("Failed to parse tool-calling response: {}", e);
                        AppError::InternalError(format!(
                            "Failed to parse LLM response: {}. Content: {}",
                            e,
                            json_str.chars().take(500).collect::<String>()
                        ))
                    })?;

                // Store in cache
                if let Some(ref cache) = self.cache {
                    if let Err(e) = cache
                        .set(
                            project_id,
                            "Class",
                            &input.qualified_name,
                            &input.source_code,
                            &enrichment_output,
                            Some(total_tokens),
                        )
                        .await
                    {
                        warn!("Failed to cache class enrichment: {}", e);
                    }
                }

                // Create feature relationship
                if let Some(ref feature_code) = enrichment_output.feature_code {
                    self.create_feature_relationship(
                        project_id,
                        &input.qualified_name,
                        feature_code,
                        enrichment_output.feature_confidence,
                        enrichment_output.feature_reasoning.as_deref(),
                    ).await?;
                }

                // Update node properties
                self.update_class_properties(project_id, &input.qualified_name, &enrichment_output).await?;

                return Ok(EnrichmentResult {
                    data: enrichment_output,
                    qualified_name: input.qualified_name,
                    entity_type: "Class".to_string(),
                    tokens_used: Some(total_tokens),
                    processing_time_ms: start.elapsed().as_millis() as u64,
                    cache_hit: false,
                });
            }

            // Execute tool calls
            debug!("Executing {} tool calls", response.tool_calls.len());

            // Add assistant message with tool calls
            messages.push(ChatMessageWithTools::assistant_with_tools(
                if response.content.is_empty() { None } else { Some(response.content.clone()) },
                response.tool_calls.clone(),
            ));

            // Execute each tool and add results
            for tool_call in &response.tool_calls {
                let result = tool_executor.execute(project_id, tool_call).await?;
                messages.push(ChatMessageWithTools::tool_result(&result, &tool_call.name));
            }
        }
    }

    /// Build class enrichment prompt for tool-calling (no feature list)
    fn build_class_enrichment_prompt_for_tools(&self, input: &ClassEnrichmentInput) -> Result<String, AppError> {
        let prompt = format!(r#"# Task: Analyze the following class and assign it to an appropriate feature

## Project Context
{}

## Instructions
1. Use the `search_features` tool to find features related to this class's functionality
2. Use `get_feature_details` to understand feature scope before assigning
3. Use `list_features` to browse available features if search doesn't find good matches
4. After finding the right feature, return your analysis as JSON

## Class to Analyze
- **Name**: {}
- **Qualified Name**: {}
- **File**: {}
- **Language**: {}

```{}
{}
```

## Required Output (JSON)
After using tools to find the appropriate feature, return a JSON object with:
- feature_code: The feature code this class belongs to (from your search, or null if no match)
- feature_confidence: Confidence score 0.0-1.0
- feature_reasoning: Brief explanation of why this feature
- business_purpose: What business problem does this class solve? (1-2 sentences)
- summary: Short description for search (1 sentence)
- layer: Architectural layer (Presentation, Application, Business, DataAccess, Infrastructure, CrossCutting)
- architectural_role: Primary role (Controller, Service, Repository, Entity, DTO, Utility, Factory, Other)
- complexity_level: Complexity (Low, Medium, High, VeryHigh)
- design_patterns: Array of design patterns used
- code_smells: Array of code smells detected
- security_concerns: Array of security issues

Return ONLY valid JSON, no markdown code blocks."#,
            input.system_prompt,
            input.class_name,
            input.qualified_name,
            input.file_path,
            input.language,
            input.language,
            input.source_code
        );

        Ok(prompt)
    }

    // =========================================================================
    // TWO-PHASE ENRICHMENT METHODS (P5-023)
    // =========================================================================

    /// Enrich a class using two-phase approach
    ///
    /// **Phase 1**: Feature Discovery
    /// - Uses tool-calling to discover the most appropriate feature
    /// - Fixed prompt optimized for feature search
    /// - Output: feature_code, feature_confidence, feature_reasoning
    ///
    /// **Phase 2**: Code Enrichment
    /// - Uses user's custom prompt (system_prompt)
    /// - No tool-calling, pure JSON output
    /// - Output: business_purpose, layer, patterns, etc.
    ///
    /// This separation allows:
    /// - Custom prompts without conflicting with tool instructions
    /// - Better feature discovery with specialized prompt
    /// - Full flexibility for enrichment customization
    pub async fn enrich_class_two_phase(
        &self,
        project_id: &str,
        input: ClassEnrichmentInput,
    ) -> Result<EnrichmentResult<ClassEnrichmentOutput>, AppError> {
        let start = Instant::now();

        // Check cache first (combined cache for both phases)
        if let Some(ref cache) = self.cache {
            if let Ok(Some(cached)) = cache
                .get::<ClassEnrichmentOutput>(
                    project_id,
                    "Class",
                    &input.qualified_name,
                    &input.source_code,
                )
                .await
            {
                self.cache_metrics.record_hit();
                debug!("Cache hit for class (two-phase): {}", input.qualified_name);

                if let Some(ref feature_code) = cached.data.feature_code {
                    self.create_feature_relationship(
                        project_id,
                        &input.qualified_name,
                        feature_code,
                        cached.data.feature_confidence,
                        cached.data.feature_reasoning.as_deref(),
                    ).await?;
                }
                self.update_class_properties(project_id, &input.qualified_name, &cached.data).await?;

                return Ok(EnrichmentResult {
                    data: cached.data,
                    qualified_name: input.qualified_name,
                    entity_type: "Class".to_string(),
                    tokens_used: cached.tokens_used,
                    processing_time_ms: start.elapsed().as_millis() as u64,
                    cache_hit: true,
                });
            }
            self.cache_metrics.record_miss();
        }

        // =======================================================================
        // PHASE 1: Feature Discovery (Tool-calling)
        // =======================================================================
        let feature_discovery = if self.config.use_tool_calling
            && self.llm_provider.supports_tools()
            && self.embedding_service.is_some()
        {
            debug!("Phase 1: Starting feature discovery for {}", input.qualified_name);
            match self.discover_feature_for_class(project_id, &input).await {
                Ok(discovery) => {
                    debug!(
                        "Phase 1 complete: feature={:?}, confidence={}",
                        discovery.feature_code, discovery.feature_confidence
                    );
                    Some(discovery)
                }
                Err(e) => {
                    warn!("Phase 1 feature discovery failed: {}, proceeding without feature", e);
                    None
                }
            }
        } else {
            debug!("Skipping Phase 1: tool-calling not available or not configured");
            None
        };

        // =======================================================================
        // PHASE 2: Code Enrichment (Custom prompt)
        // =======================================================================
        debug!("Phase 2: Starting enrichment for {}", input.qualified_name);

        let input_with_feature = ClassEnrichmentInputWithFeature {
            system_prompt: input.system_prompt.clone(),
            discovered_feature: feature_discovery.clone(),
            class_name: input.class_name.clone(),
            qualified_name: input.qualified_name.clone(),
            file_path: input.file_path.clone(),
            language: input.language.clone(),
            source_code: input.source_code.clone(),
            parent_class: input.parent_class.clone(),
            interfaces: input.interfaces.clone(),
            imports: input.imports.clone(),
        };

        let enrichment_output = self.enrich_class_phase2(project_id, &input_with_feature).await?;

        // Combine Phase 1 + Phase 2 results
        let combined_output = enrichment_output.with_feature(feature_discovery.clone());

        let tokens_used = 0u32; // Would accumulate from both phases

        // Store in cache
        if let Some(ref cache) = self.cache {
            if let Err(e) = cache
                .set(
                    project_id,
                    "Class",
                    &input.qualified_name,
                    &input.source_code,
                    &combined_output,
                    Some(tokens_used),
                )
                .await
            {
                warn!("Failed to cache class enrichment: {}", e);
            }
        }

        // Create feature relationship from Phase 1
        if let Some(ref feature) = feature_discovery {
            if let Some(ref feature_code) = feature.feature_code {
                self.create_feature_relationship(
                    project_id,
                    &input.qualified_name,
                    feature_code,
                    feature.feature_confidence,
                    feature.feature_reasoning.as_deref(),
                ).await?;
            }
        }

        // Update node properties with combined output
        self.update_class_properties(project_id, &input.qualified_name, &combined_output).await?;

        debug!(
            "Two-phase enrichment complete for {} in {}ms",
            input.qualified_name,
            start.elapsed().as_millis()
        );

        Ok(EnrichmentResult {
            data: combined_output,
            qualified_name: input.qualified_name,
            entity_type: "Class".to_string(),
            tokens_used: Some(tokens_used),
            processing_time_ms: start.elapsed().as_millis() as u64,
            cache_hit: false,
        })
    }

    /// Phase 1: Discover feature for a class using tool-calling
    ///
    /// This method uses a fixed prompt optimized for feature discovery.
    /// The LLM uses tools (search_features, list_features, get_feature_details)
    /// to find the most appropriate feature.
    async fn discover_feature_for_class(
        &self,
        project_id: &str,
        input: &ClassEnrichmentInput,
    ) -> Result<FeatureDiscoveryOutput, AppError> {
        let embedding_service = self.embedding_service.as_ref()
            .ok_or_else(|| AppError::InternalError("Embedding service not configured".to_string()))?;

        // Build fixed prompt for feature discovery (no custom content)
        let prompt = self.build_feature_discovery_prompt_for_class(input)?;

        // Get tool definitions
        let tools = get_feature_tool_definitions();

        // Create tool executor
        let tool_executor = FeatureToolExecutor::new(
            self.feature_service.clone(),
            embedding_service.clone(),
        );

        // Initialize conversation
        let mut messages = vec![
            ChatMessageWithTools::system(
                "You are a feature discovery assistant. Your ONLY task is to find the most \
                 appropriate business feature for the given code entity. Use the available tools \
                 to search and explore features. Return ONLY the feature assignment as JSON."
            ),
            ChatMessageWithTools::user(&prompt),
        ];

        let llm_config = LLMConfig {
            model: String::new(),
            temperature: Some(0.1),
            max_tokens: Some(1024), // Smaller for feature discovery
            ..Default::default()
        };

        // Tool-calling loop
        let max_iterations = self.config.max_tool_iterations;
        for iteration in 0..max_iterations {
            let response = self.llm_provider
                .chat_with_tools(messages.clone(), tools.clone(), Some(llm_config.clone()))
                .await?;

            // If no tool calls, parse the feature discovery result
            if !response.has_tool_calls() {
                debug!("Feature discovery completed after {} iterations", iteration + 1);

                let content = response.content.trim();
                let json_str = self.extract_json_from_response(content);

                return serde_json::from_str(json_str)
                    .map_err(|e| AppError::InternalError(format!(
                        "Failed to parse feature discovery response: {}. Content: {}",
                        e, json_str.chars().take(300).collect::<String>()
                    )));
            }

            // Execute tool calls
            debug!("Feature discovery iteration {}: {} tool calls", iteration + 1, response.tool_calls.len());

            messages.push(ChatMessageWithTools::assistant_with_tools(
                if response.content.is_empty() { None } else { Some(response.content.clone()) },
                response.tool_calls.clone(),
            ));

            for tool_call in &response.tool_calls {
                let result = tool_executor.execute(project_id, tool_call).await?;
                messages.push(ChatMessageWithTools::tool_result(&result, &tool_call.name));
            }
        }

        Err(AppError::InternalError(format!(
            "Feature discovery exceeded max iterations ({})",
            max_iterations
        )))
    }

    /// Build prompt for Phase 1 feature discovery (fixed, optimized for tools)
    fn build_feature_discovery_prompt_for_class(&self, input: &ClassEnrichmentInput) -> Result<String, AppError> {
        let prompt = format!(r#"# Task: Find the appropriate business feature for this class

## Class Information
- **Name**: {}
- **Qualified Name**: {}
- **File**: {}
- **Language**: {}

```{}
{}
```

## Instructions
1. Use `search_features` to find features by keywords from the class (name, methods, imports)
2. Use `get_feature_details` to verify the feature's scope matches this class
3. Use `list_features` if search doesn't find good matches

## Required Output (JSON only)
{{
  "feature_code": "FEATURE_CODE or null if no match",
  "feature_confidence": 0.0-1.0,
  "feature_reasoning": "Brief explanation"
}}

Return ONLY valid JSON."#,
            input.class_name,
            input.qualified_name,
            input.file_path,
            input.language,
            input.language,
            input.source_code
        );

        Ok(prompt)
    }

    /// Phase 2: Enrich class with custom prompt (no tools)
    ///
    /// This method uses the user's custom prompt (system_prompt) for enrichment.
    /// The discovered feature from Phase 1 is included as context, but the
    /// prompt is fully customizable.
    async fn enrich_class_phase2(
        &self,
        _project_id: &str,
        input: &ClassEnrichmentInputWithFeature,
    ) -> Result<ClassEnrichmentOutputNoFeature, AppError> {
        let prompt = self.build_class_enrichment_prompt_phase2(input)?;

        // Use per-task model from config
        let model = self.get_class_model();
        let llm_config = LLMConfig {
            model,
            temperature: Some(0.1),
            max_tokens: Some(2048),
            ..Default::default()
        };

        let response: ClassEnrichmentOutputNoFeature = generate_json(
            self.llm_provider.as_ref(),
            &prompt,
            None,
            Some(llm_config),
        ).await?;

        Ok(response)
    }

    /// Build prompt for Phase 2 class enrichment (custom prompt)
    fn build_class_enrichment_prompt_phase2(&self, input: &ClassEnrichmentInputWithFeature) -> Result<String, AppError> {
        // Include discovered feature as context (if available)
        let feature_context = match &input.discovered_feature {
            Some(f) => {
                let code = f.feature_code.as_deref().unwrap_or("(none)");
                let reasoning = f.feature_reasoning.as_deref().unwrap_or("Not specified");
                format!(
                    "\n## Assigned Feature\n- **Code**: {}\n- **Confidence**: {:.2}\n- **Reason**: {}\n",
                    code, f.feature_confidence, reasoning
                )
            }
            None => String::new(),
        };

        // User's custom prompt is used here (full flexibility)
        let prompt = format!(r#"# Task: Analyze the following class and extract metadata

## Project Context
{}
{}
## Class to Analyze
- **Name**: {}
- **Qualified Name**: {}
- **File**: {}
- **Language**: {}

```{}
{}
```

## Required Output (JSON)
Analyze this class and return a JSON object with:
- business_purpose: What business problem does this class solve? (1-2 sentences)
- summary: Short description for search (1 sentence)
- layer: Architectural layer (Presentation, Application, Business, DataAccess, Infrastructure, CrossCutting)
- architectural_role: Primary role (Controller, Service, Repository, Entity, DTO, Utility, Factory, Other)
- complexity_level: Complexity (Low, Medium, High, VeryHigh)
- design_patterns: Array of design patterns used
- code_smells: Array of code smells detected
- security_concerns: Array of security issues
- cohesion_level: Optional (High, Medium, Low)
- refactoring_suggestions: Array of suggestions
- test_recommendations: Array of test recommendations

Return ONLY valid JSON, no markdown code blocks."#,
            input.system_prompt,
            feature_context,
            input.class_name,
            input.qualified_name,
            input.file_path,
            input.language,
            input.language,
            input.source_code
        );

        Ok(prompt)
    }

    /// Enrich a method using two-phase approach
    ///
    /// Same as enrich_class_two_phase but for methods.
    pub async fn enrich_method_two_phase(
        &self,
        project_id: &str,
        input: MethodEnrichmentInput,
    ) -> Result<EnrichmentResult<MethodEnrichmentOutput>, AppError> {
        let start = Instant::now();

        // Check cache first
        if let Some(ref cache) = self.cache {
            if let Ok(Some(cached)) = cache
                .get::<MethodEnrichmentOutput>(
                    project_id,
                    "Method",
                    &input.qualified_name,
                    &input.source_code,
                )
                .await
            {
                self.cache_metrics.record_hit();
                debug!("Cache hit for method (two-phase): {}", input.qualified_name);

                if let Some(ref feature_code) = cached.data.feature_code {
                    self.create_feature_relationship(
                        project_id,
                        &input.qualified_name,
                        feature_code,
                        cached.data.feature_confidence,
                        cached.data.feature_reasoning.as_deref(),
                    ).await?;
                }
                self.update_method_properties(project_id, &input.qualified_name, &cached.data).await?;

                return Ok(EnrichmentResult {
                    data: cached.data,
                    qualified_name: input.qualified_name,
                    entity_type: "Method".to_string(),
                    tokens_used: cached.tokens_used,
                    processing_time_ms: start.elapsed().as_millis() as u64,
                    cache_hit: true,
                });
            }
            self.cache_metrics.record_miss();
        }

        // =======================================================================
        // PHASE 1: Feature Discovery
        // =======================================================================
        let feature_discovery = if self.config.use_tool_calling
            && self.llm_provider.supports_tools()
            && self.embedding_service.is_some()
        {
            debug!("Phase 1: Starting feature discovery for method {}", input.qualified_name);
            match self.discover_feature_for_method(project_id, &input).await {
                Ok(discovery) => {
                    debug!(
                        "Phase 1 complete: feature={:?}, confidence={}",
                        discovery.feature_code, discovery.feature_confidence
                    );
                    Some(discovery)
                }
                Err(e) => {
                    warn!("Phase 1 feature discovery failed: {}, proceeding without feature", e);
                    None
                }
            }
        } else {
            None
        };

        // =======================================================================
        // PHASE 2: Code Enrichment
        // =======================================================================
        debug!("Phase 2: Starting enrichment for method {}", input.qualified_name);

        let input_with_feature = MethodEnrichmentInputWithFeature {
            system_prompt: input.system_prompt.clone(),
            discovered_feature: feature_discovery.clone(),
            method_name: input.method_name.clone(),
            class_name: input.class_name.clone(),
            qualified_name: input.qualified_name.clone(),
            file_path: input.file_path.clone(),
            language: input.language.clone(),
            source_code: input.source_code.clone(),
            signature: input.signature.clone(),
            parameters: input.parameters.clone(),
            return_type: input.return_type.clone(),
            callees: input.callees.clone(),
            callers: input.callers.clone(),
        };

        let enrichment_output = self.enrich_method_phase2(project_id, &input_with_feature).await?;

        // Combine Phase 1 + Phase 2 results
        let combined_output = enrichment_output.with_feature(feature_discovery.clone());

        let tokens_used = 0u32;

        // Store in cache
        if let Some(ref cache) = self.cache {
            if let Err(e) = cache
                .set(
                    project_id,
                    "Method",
                    &input.qualified_name,
                    &input.source_code,
                    &combined_output,
                    Some(tokens_used),
                )
                .await
            {
                warn!("Failed to cache method enrichment: {}", e);
            }
        }

        // Create feature relationship
        if let Some(ref feature) = feature_discovery {
            if let Some(ref feature_code) = feature.feature_code {
                self.create_feature_relationship(
                    project_id,
                    &input.qualified_name,
                    feature_code,
                    feature.feature_confidence,
                    feature.feature_reasoning.as_deref(),
                ).await?;
            }
        }

        // Update node properties
        self.update_method_properties(project_id, &input.qualified_name, &combined_output).await?;

        Ok(EnrichmentResult {
            data: combined_output,
            qualified_name: input.qualified_name,
            entity_type: "Method".to_string(),
            tokens_used: Some(tokens_used),
            processing_time_ms: start.elapsed().as_millis() as u64,
            cache_hit: false,
        })
    }

    /// Phase 1: Discover feature for a method using tool-calling
    async fn discover_feature_for_method(
        &self,
        project_id: &str,
        input: &MethodEnrichmentInput,
    ) -> Result<FeatureDiscoveryOutput, AppError> {
        let embedding_service = self.embedding_service.as_ref()
            .ok_or_else(|| AppError::InternalError("Embedding service not configured".to_string()))?;

        let prompt = self.build_feature_discovery_prompt_for_method(input)?;
        let tools = get_feature_tool_definitions();

        let tool_executor = FeatureToolExecutor::new(
            self.feature_service.clone(),
            embedding_service.clone(),
        );

        let mut messages = vec![
            ChatMessageWithTools::system(
                "You are a feature discovery assistant. Your ONLY task is to find the most \
                 appropriate business feature for the given method. Use the available tools \
                 to search and explore features. Return ONLY the feature assignment as JSON."
            ),
            ChatMessageWithTools::user(&prompt),
        ];

        let llm_config = LLMConfig {
            model: String::new(),
            temperature: Some(0.1),
            max_tokens: Some(1024),
            ..Default::default()
        };

        let max_iterations = self.config.max_tool_iterations;
        for iteration in 0..max_iterations {
            let response = self.llm_provider
                .chat_with_tools(messages.clone(), tools.clone(), Some(llm_config.clone()))
                .await?;

            if !response.has_tool_calls() {
                debug!("Method feature discovery completed after {} iterations", iteration + 1);

                let content = response.content.trim();
                let json_str = self.extract_json_from_response(content);

                return serde_json::from_str(json_str)
                    .map_err(|e| AppError::InternalError(format!(
                        "Failed to parse feature discovery response: {}",
                        e
                    )));
            }

            messages.push(ChatMessageWithTools::assistant_with_tools(
                if response.content.is_empty() { None } else { Some(response.content.clone()) },
                response.tool_calls.clone(),
            ));

            for tool_call in &response.tool_calls {
                let result = tool_executor.execute(project_id, tool_call).await?;
                messages.push(ChatMessageWithTools::tool_result(&result, &tool_call.name));
            }
        }

        Err(AppError::InternalError(format!(
            "Method feature discovery exceeded max iterations ({})",
            max_iterations
        )))
    }

    /// Build prompt for Phase 1 method feature discovery
    fn build_feature_discovery_prompt_for_method(&self, input: &MethodEnrichmentInput) -> Result<String, AppError> {
        let prompt = format!(r#"# Task: Find the appropriate business feature for this method

## Method Information
- **Name**: {}
- **Class**: {}
- **Qualified Name**: {}
- **File**: {}

```{}
{}
```

## Instructions
1. Use `search_features` with keywords from method name, class name, or functionality
2. Use `get_feature_details` to verify the feature scope
3. Use `list_features` if needed

## Required Output (JSON only)
{{
  "feature_code": "FEATURE_CODE or null",
  "feature_confidence": 0.0-1.0,
  "feature_reasoning": "Brief explanation"
}}

Return ONLY valid JSON."#,
            input.method_name,
            input.class_name,
            input.qualified_name,
            input.file_path,
            input.language,
            input.source_code
        );

        Ok(prompt)
    }

    /// Phase 2: Enrich method with custom prompt
    async fn enrich_method_phase2(
        &self,
        _project_id: &str,
        input: &MethodEnrichmentInputWithFeature,
    ) -> Result<MethodEnrichmentOutputNoFeature, AppError> {
        let prompt = self.build_method_enrichment_prompt_phase2(input)?;

        // Use per-task model from config
        let model = self.get_method_model();
        let llm_config = LLMConfig {
            model,
            temperature: Some(0.1),
            max_tokens: Some(2048),
            ..Default::default()
        };

        let response: MethodEnrichmentOutputNoFeature = generate_json(
            self.llm_provider.as_ref(),
            &prompt,
            None,
            Some(llm_config),
        ).await?;

        Ok(response)
    }

    /// Build prompt for Phase 2 method enrichment
    fn build_method_enrichment_prompt_phase2(&self, input: &MethodEnrichmentInputWithFeature) -> Result<String, AppError> {
        let feature_context = match &input.discovered_feature {
            Some(f) => {
                let code = f.feature_code.as_deref().unwrap_or("(none)");
                let reasoning = f.feature_reasoning.as_deref().unwrap_or("Not specified");
                format!(
                    "\n## Assigned Feature\n- **Code**: {}\n- **Confidence**: {:.2}\n- **Reason**: {}\n",
                    code, f.feature_confidence, reasoning
                )
            }
            None => String::new(),
        };

        let prompt = format!(r#"# Task: Analyze the following method and extract metadata

## Project Context
{}
{}
## Method to Analyze
- **Name**: {}
- **Class**: {}
- **Qualified Name**: {}
- **File**: {}
- **Language**: {}

```{}
{}
```

## Required Output (JSON)
- business_purpose: What does this method do?
- summary: Short description
- logic_steps: Array of step-by-step logic
- input_validation: How inputs are validated
- error_scenarios: Possible error conditions
- time_complexity: Big O time
- space_complexity: Big O space
- test_scenarios: Suggested test cases
- edge_cases: Edge cases to test
- security_concerns: Security issues

Return ONLY valid JSON."#,
            input.system_prompt,
            feature_context,
            input.method_name,
            input.class_name,
            input.qualified_name,
            input.file_path,
            input.language,
            input.language,
            input.source_code
        );

        Ok(prompt)
    }

    /// Helper to extract JSON from LLM response (handles markdown blocks)
    fn extract_json_from_response<'a>(&self, content: &'a str) -> &'a str {
        let trimmed = content.trim();
        if trimmed.starts_with("```json") {
            trimmed
                .strip_prefix("```json")
                .and_then(|s| s.strip_suffix("```"))
                .unwrap_or(trimmed)
                .trim()
        } else if trimmed.starts_with("```") {
            trimmed
                .strip_prefix("```")
                .and_then(|s| s.strip_suffix("```"))
                .unwrap_or(trimmed)
                .trim()
        } else {
            trimmed
        }
    }

    // ========================================================================
    // V2 ENRICHMENT METHODS (Phase 3 - Structured Summary with Chunking)
    // ========================================================================

    /// Enrich a function/method with V2 template (structured summary + chunking)
    ///
    /// This method uses the unified function_enrichment template that applies
    /// to both Function and Method node types. It creates SummaryChunk nodes
    /// for semantic search.
    pub async fn enrich_function_v2(
        &self,
        project_id: &str,
        input: MethodEnrichmentInput,
        embedding_model: Option<&str>,
    ) -> Result<EnrichmentResult<FunctionEnrichmentOutputV2>, AppError> {
        let start = Instant::now();

        // Build the V2 prompt with structured summary format
        let prompt = self.build_function_enrichment_v2_prompt(&input)?;

        // Call LLM with per-task model from config
        let model = self.get_method_model();
        debug!("Function V2 enrichment using model: {}", if model.is_empty() { "(provider default)" } else { &model });
        let llm_config = LLMConfig {
            model,
            temperature: Some(0.1),
            max_tokens: Some(4096), // Larger for detailed pseudo-code
            ..Default::default()
        };

        let response: FunctionEnrichmentOutputV2 = generate_json(
            self.llm_provider.as_ref(),
            &prompt,
            None,
            Some(llm_config),
        ).await?;

        // Store structured summary as chunks using SummaryChunkService
        if let Some(ref chunk_service) = self.summary_chunk_service {
            chunk_service.store_function_enrichment(
                project_id,
                &input.qualified_name,
                &response,
                embedding_model,
            ).await?;
        }

        Ok(EnrichmentResult {
            data: response,
            qualified_name: input.qualified_name,
            entity_type: "Function".to_string(),
            tokens_used: None,
            processing_time_ms: start.elapsed().as_millis() as u64,
            cache_hit: false,
        })
    }

    /// Enrich a class with V2 template (structured summary + chunking)
    pub async fn enrich_class_v2(
        &self,
        project_id: &str,
        input: ClassEnrichmentInput,
        embedding_model: Option<&str>,
    ) -> Result<EnrichmentResult<ClassEnrichmentOutputV2>, AppError> {
        let start = Instant::now();

        // Build the V2 prompt
        let prompt = self.build_class_enrichment_v2_prompt(&input)?;

        let model = self.get_class_model();
        debug!("Class V2 enrichment using model: {}", if model.is_empty() { "(provider default)" } else { &model });
        let llm_config = LLMConfig {
            model,
            temperature: Some(0.1),
            max_tokens: Some(4096),
            ..Default::default()
        };

        let response: ClassEnrichmentOutputV2 = generate_json(
            self.llm_provider.as_ref(),
            &prompt,
            None,
            Some(llm_config),
        ).await?;

        // Store structured summary as chunks
        if let Some(ref chunk_service) = self.summary_chunk_service {
            chunk_service.store_class_enrichment(
                project_id,
                &input.qualified_name,
                &response,
                embedding_model,
            ).await?;
        }

        Ok(EnrichmentResult {
            data: response,
            qualified_name: input.qualified_name,
            entity_type: "Class".to_string(),
            tokens_used: None,
            processing_time_ms: start.elapsed().as_millis() as u64,
            cache_hit: false,
        })
    }

    /// Enrich a module with V2 template (structured summary + chunking)
    pub async fn enrich_module_v2(
        &self,
        project_id: &str,
        input: ModuleEnrichmentInput,
        embedding_model: Option<&str>,
    ) -> Result<EnrichmentResult<ModuleEnrichmentOutputV2>, AppError> {
        let start = Instant::now();

        // Build the V2 prompt
        let prompt = self.build_module_enrichment_v2_prompt(&input)?;

        let model = self.get_module_model();
        debug!("Module V2 enrichment using model: {}", if model.is_empty() { "(provider default)" } else { &model });
        let llm_config = LLMConfig {
            model,
            temperature: Some(0.1),
            max_tokens: Some(3072),
            ..Default::default()
        };

        let response: ModuleEnrichmentOutputV2 = generate_json(
            self.llm_provider.as_ref(),
            &prompt,
            None,
            Some(llm_config),
        ).await?;

        // Store structured summary as chunks
        if let Some(ref chunk_service) = self.summary_chunk_service {
            chunk_service.store_module_enrichment(
                project_id,
                &input.qualified_name,
                &response,
                embedding_model,
            ).await?;
        }

        Ok(EnrichmentResult {
            data: response,
            qualified_name: input.qualified_name,
            entity_type: "Module".to_string(),
            tokens_used: None,
            processing_time_ms: start.elapsed().as_millis() as u64,
            cache_hit: false,
        })
    }

    // ========================================================================
    // V2 PROMPT BUILDERS
    // ========================================================================

    /// Build V2 prompt for function/method enrichment with structured summary
    fn build_function_enrichment_v2_prompt(
        &self,
        input: &MethodEnrichmentInput,
    ) -> Result<String, AppError> {
        let prompt = format!(
            r#"Analyze this method/function and provide a comprehensive structured summary for semantic search.

**Code Entity Information:**
- Qualified Name: {}
- Method Name: {}
- Class: {}
- Language: {}

**Source Code:**
```{}
{}
```

**Output Requirements:**
Provide a JSON response with the following structure:

{{
  "summary": {{
    "overview": "Business purpose and what this function does. Explain the 'why' not just the 'what'. (200-400 words)",
    "logic_steps": "Detailed pseudo-code explaining the algorithm step by step. This is critical for codebases with unclear variable names. Number each step. (500-1500 words)",
    "io_description": "Input parameters with types and purpose. Return value description. Side effects.",
    "error_handling": "Error cases, exceptions thrown, edge cases handled.",
    "dependencies": "External services, databases, or other functions called. State modifications."
  }},
  "keywords": ["keyword1", "keyword2", ...],
  "business_domain": "primary_domain",
  "complexity_indicators": {{
    "time_complexity": "O(n)",
    "space_complexity": "O(1)",
    "cognitive_complexity": "low|medium|high"
  }}
}}

**Guidelines:**
1. Write in English but include original terms (especially Japanese) in keywords
2. Focus on business logic, not syntax
3. Be detailed in logic_steps - this helps search when variable names are cryptic
4. Include 15-30 keywords covering: function purpose, domain terms, actions performed
5. complexity_indicators is optional but helpful"#,
            input.qualified_name,
            input.method_name,
            input.class_name,
            input.language,
            input.language,
            input.source_code
        );

        Ok(prompt)
    }

    /// Build V2 prompt for class enrichment with structured summary
    fn build_class_enrichment_v2_prompt(
        &self,
        input: &ClassEnrichmentInput,
    ) -> Result<String, AppError> {
        let prompt = format!(
            r#"Analyze this class and provide a comprehensive structured summary for semantic search.

**Code Entity Information:**
- Qualified Name: {}
- Language: {}

**Source Code:**
```{}
{}
```

**Output Requirements:**
Provide a JSON response with the following structure:

{{
  "summary": {{
    "overview": "Class purpose, responsibilities, and role in the system. (200-400 words)",
    "key_methods": "Important public methods and their purposes. Focus on the interface this class provides.",
    "relationships": "Inheritance, composition, dependencies with other classes.",
    "state_management": "Key fields/properties and how state is managed."
  }},
  "keywords": ["keyword1", "keyword2", ...],
  "business_domain": "primary_domain",
  "architectural_layer": "presentation|application|domain|infrastructure|utility",
  "class_stereotype": "entity|service|repository|controller|dto|utility|factory|builder|adapter|other"
}}

**Guidelines:**
1. Write in English but include original terms in keywords
2. Focus on business responsibility, not implementation details
3. Include 15-30 keywords covering: class purpose, domain terms, patterns used
4. Be specific about architectural_layer and class_stereotype"#,
            input.qualified_name,
            input.language,
            input.language,
            input.source_code
        );

        Ok(prompt)
    }

    /// Build V2 prompt for module enrichment with structured summary
    fn build_module_enrichment_v2_prompt(
        &self,
        input: &ModuleEnrichmentInput,
    ) -> Result<String, AppError> {
        // Build components list from available data
        let classes_str = if input.classes.is_empty() {
            "None".to_string()
        } else {
            input.classes.join(", ")
        };
        let functions_str = if input.functions.is_empty() {
            "None".to_string()
        } else {
            input.functions.join(", ")
        };
        let exports_str = if input.exports.is_empty() {
            "None".to_string()
        } else {
            input.exports.join(", ")
        };

        let prompt = format!(
            r#"Analyze this module/file and provide a comprehensive structured summary for semantic search.

**Code Entity Information:**
- Qualified Name: {}
- Module Name: {}
- File Path: {}
- Language: {}
- Classes Defined: {}
- Functions Defined: {}
- Exports: {}

**Output Requirements:**
Provide a JSON response with the following structure:

{{
  "summary": {{
    "overview": "Module purpose in the system and what functionality it provides. (150-300 words)",
    "key_components": "Main classes, functions, and sub-modules defined here.",
    "external_dependencies": "External packages and libraries imported/used.",
    "module_role": "Role in the architecture (e.g., entry point, utility, domain logic, API layer)."
  }},
  "keywords": ["keyword1", "keyword2", ...],
  "business_domain": "primary_domain",
  "module_type": "core_module|utility_module|integration_module|configuration|test_module",
  "cohesion_level": "high|medium|low"
}}

**Guidelines:**
1. Focus on the module's role in the larger system
2. Include 10-20 keywords covering: module purpose, main functionality, domain terms
3. Be specific about module_type classification
4. Infer purpose from the classes, functions, and exports listed"#,
            input.qualified_name,
            input.module_name,
            input.file_path,
            input.language,
            classes_str,
            functions_str,
            exports_str
        );

        Ok(prompt)
    }
}

/// Escape special characters for Cypher string
fn escape_cypher_string(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('\'', "\\'")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_escape_cypher_string() {
        assert_eq!(escape_cypher_string("test"), "test");
        assert_eq!(escape_cypher_string("it's"), "it\\'s");
        assert_eq!(escape_cypher_string("line\nbreak"), "line\\nbreak");
    }
}
