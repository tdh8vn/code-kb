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
use sqlx::MySqlPool;

use crate::db::falkordb::FalkorDBClient;
use crate::db::graph_schema::{get_graph_name, NodeType, RelationshipType, FeatureAssignmentMethod};
use crate::error::AppError;
use crate::services::{FeatureService, SystemPromptService};

use super::{
    ClassEnrichmentInput, ClassEnrichmentOutput, MethodEnrichmentInput, MethodEnrichmentOutput,
    ModuleEnrichmentInput, ModuleEnrichmentOutput, EnrichmentResult, FeatureInfo,
    LLMProvider, LLMConfig, generate_json,
    EnrichmentCache, CacheMetrics,
    // Batch models (P5-010)
    BatchClassItem, BatchClassEnrichmentOutput, BatchEnrichmentResult,
    BatchMethodItem, BatchMethodEnrichmentOutput,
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
}

impl Default for EnrichmentConfig {
    fn default() -> Self {
        EnrichmentConfig {
            cache_ttl_seconds: 7 * 24 * 60 * 60, // 7 days
            batch_size: 5,
            max_retries: 2,
        }
    }
}

/// Enrichment service
pub struct EnrichmentService {
    db_pool: MySqlPool,
    falkordb_client: FalkorDBClient,
    llm_provider: Arc<dyn LLMProvider>,
    feature_service: FeatureService,
    system_prompt_service: SystemPromptService,
    cache: Option<EnrichmentCache>,
    cache_metrics: Arc<CacheMetrics>,
    config: EnrichmentConfig,
}

impl EnrichmentService {
    /// Create a new EnrichmentService without cache
    pub fn new(
        db_pool: MySqlPool,
        falkordb_client: FalkorDBClient,
        llm_provider: Arc<dyn LLMProvider>,
        config: Option<EnrichmentConfig>,
    ) -> Self {
        let feature_service = FeatureService::new(falkordb_client.clone());
        let system_prompt_service = SystemPromptService::new(db_pool.clone());

        EnrichmentService {
            db_pool,
            falkordb_client,
            llm_provider,
            feature_service,
            system_prompt_service,
            cache: None,
            cache_metrics: Arc::new(CacheMetrics::new()),
            config: config.unwrap_or_default(),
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
        let feature_service = FeatureService::new(falkordb_client.clone());
        let system_prompt_service = SystemPromptService::new(db_pool.clone());

        EnrichmentService {
            db_pool,
            falkordb_client,
            llm_provider,
            feature_service,
            system_prompt_service,
            cache: Some(cache),
            cache_metrics: Arc::new(CacheMetrics::new()),
            config: config.unwrap_or_default(),
        }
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

        // Call LLM
        let llm_config = LLMConfig {
            model: "gemini-2.0-flash".to_string(),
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

        let llm_config = LLMConfig {
            model: "gemini-2.0-flash".to_string(),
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

        let llm_config = LLMConfig {
            model: "gemini-2.0-flash".to_string(),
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

            let llm_config = LLMConfig {
                model: "gemini-2.0-flash".to_string(),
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

            let llm_config = LLMConfig {
                model: "gemini-2.0-flash".to_string(),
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
        let query = format!(
            r#"MATCH (e {{qualified_name: '{}', tenant_id: '{}'}}),
                     (f:{} {{code: '{}', tenant_id: '{}'}})
            MERGE (e)-[r:{}]->(f)
            SET r.confidence = {},
                r.assignment_method = '{}',
                r.assigned_at = {},
                r.assigned_by = 'enrichment',
                r.reasoning = {}
            RETURN r"#,
            escape_cypher_string(entity_qualified_name),
            escape_cypher_string(project_id),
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

        let query = format!(
            r#"MATCH (c:{} {{qualified_name: '{}', tenant_id: '{}'}})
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
            NodeType::Class.as_str(),
            escape_cypher_string(qualified_name),
            escape_cypher_string(project_id),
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

        let query = format!(
            r#"MATCH (m {{qualified_name: '{}', tenant_id: '{}'}})
            WHERE m:Method OR m:Function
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
            escape_cypher_string(project_id),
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

        let query = format!(
            r#"MATCH (m:{} {{qualified_name: '{}', tenant_id: '{}'}})
            SET m.enriched = true,
                m.summary = '{}',
                m.business_capabilities = '{}',
                m.module_role = '{}',
                m.cohesion_level = '{}',
                m.coupling_level = '{}',
                m.enriched_at = {}
            RETURN m"#,
            NodeType::Module.as_str(),
            escape_cypher_string(qualified_name),
            escape_cypher_string(project_id),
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
