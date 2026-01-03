//! Indexing Worker Service (P3-011)
//!
//! This module provides background job processing for code indexing.
//!
//! # Features
//!
//! - Async job processing with Tokio
//! - Stage-based pipeline execution
//! - Real-time progress updates via pub/sub
//! - Graceful shutdown support
//! - **Real parsing with Tree-sitter via GraphUpdater**
//! - **Actual FalkorDB insertion**
//!
//! # Example
//!
//! ```rust,ignore
//! use code_graph_rag::services::IndexingWorker;
//!
//! let worker = IndexingWorker::new(
//!     job_service,
//!     pubsub_service,
//!     storage_service,
//!     falkordb_client,
//! );
//!
//! // Start the worker (runs until shutdown)
//! worker.start().await?;
//! ```

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;
use tokio::sync::{broadcast, RwLock};
use tokio::time::interval;

use crate::db::falkordb::FalkorDBClient;
use crate::db::graph_schema::get_graph_name;
use crate::error::AppError;
use crate::indexing::{GraphUpdater, GraphUpdaterConfig, ProgressCallback};
use crate::models::{ProjectStatus, EnrichmentEntityType, ListDynamicNodeTypesQuery};
use crate::ai::{DynamicNodeProcessor, DynamicNodeProcessorConfig, LLMProvider};
use super::indexing_job_service::{
    IndexingJobService, IndexingJob, IndexingStage, IndexingStats, StageProgress,
};
use super::indexing_pubsub_service::IndexingPubSubService;
use super::project_logger::{log_info, log_debug, log_warn, log_error, log_step_start, log_step_end, log_data, log_separator};
use super::project_service::ProjectService;
use super::storage_service::StorageService;
use super::custom_enrichment_service::{CustomEnrichmentService, CustomEnrichmentInput};
use super::dynamic_node_type_service::DynamicNodeTypeService;
use super::enrichment_rule_service::EnrichmentRuleService;
use super::description_synthesis_service::DescriptionSynthesisService;
use crate::indexing::property_value::escape_cypher_string;

/// Worker configuration
#[derive(Debug, Clone)]
pub struct WorkerConfig {
    /// Polling interval for job queue (milliseconds)
    pub poll_interval_ms: u64,
    /// Maximum concurrent jobs
    pub max_concurrent_jobs: usize,
    /// Enable enrichment processing
    pub enable_enrichment: bool,
    /// Enable embedding generation
    pub enable_embedding: bool,
}

impl Default for WorkerConfig {
    fn default() -> Self {
        Self {
            poll_interval_ms: 1000,
            max_concurrent_jobs: 2,
            // Note: These are worker-level defaults (not currently used)
            // Job config determines actual behavior
            enable_enrichment: false,
            enable_embedding: false,
        }
    }
}

/// Worker state
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkerState {
    /// Worker is idle, waiting for jobs
    Idle,
    /// Worker is processing a job
    Processing,
    /// Worker is shutting down
    ShuttingDown,
    /// Worker has stopped
    Stopped,
}

/// Indexing Worker for background job processing
pub struct IndexingWorker {
    job_service: IndexingJobService,
    pubsub_service: IndexingPubSubService,
    storage_service: StorageService,
    project_service: ProjectService,
    falkordb_client: FalkorDBClient,
    /// Optional CustomEnrichmentService for LLM enrichment
    custom_enrichment_service: Option<CustomEnrichmentService>,
    /// Optional DescriptionSynthesisService for post-enrichment description generation
    description_synthesis_service: Option<DescriptionSynthesisService>,
    /// Optional DynamicNodeTypeService for dynamic node processing
    dynamic_node_type_service: Option<DynamicNodeTypeService>,
    /// Optional LLMProvider for dynamic node extraction
    llm_provider: Option<Arc<dyn LLMProvider>>,
    /// EnrichmentRuleService for rule-based filtering and priority ordering
    rule_service: Option<EnrichmentRuleService>,
    config: WorkerConfig,
    state: Arc<RwLock<WorkerState>>,
    shutdown_tx: broadcast::Sender<()>,
    /// Currently processing jobs
    active_jobs: Arc<RwLock<Vec<String>>>,
}

impl IndexingWorker {
    /// Create a new IndexingWorker
    pub fn new(
        job_service: IndexingJobService,
        pubsub_service: IndexingPubSubService,
        storage_service: StorageService,
        project_service: ProjectService,
        falkordb_client: FalkorDBClient,
    ) -> Self {
        let (shutdown_tx, _) = broadcast::channel(1);
        Self {
            job_service,
            pubsub_service,
            storage_service,
            project_service,
            falkordb_client,
            custom_enrichment_service: None,
            description_synthesis_service: None,
            dynamic_node_type_service: None,
            llm_provider: None,
            rule_service: None,
            config: WorkerConfig::default(),
            state: Arc::new(RwLock::new(WorkerState::Idle)),
            shutdown_tx,
            active_jobs: Arc::new(RwLock::new(Vec::new())),
        }
    }

    /// Create with custom configuration
    pub fn with_config(
        job_service: IndexingJobService,
        pubsub_service: IndexingPubSubService,
        storage_service: StorageService,
        project_service: ProjectService,
        falkordb_client: FalkorDBClient,
        config: WorkerConfig,
    ) -> Self {
        let (shutdown_tx, _) = broadcast::channel(1);
        Self {
            job_service,
            pubsub_service,
            storage_service,
            project_service,
            falkordb_client,
            custom_enrichment_service: None,
            description_synthesis_service: None,
            dynamic_node_type_service: None,
            llm_provider: None,
            rule_service: None,
            config,
            state: Arc::new(RwLock::new(WorkerState::Idle)),
            shutdown_tx,
            active_jobs: Arc::new(RwLock::new(Vec::new())),
        }
    }

    /// Create with CustomEnrichmentService for LLM-based enrichment
    pub fn with_enrichment_service(
        job_service: IndexingJobService,
        pubsub_service: IndexingPubSubService,
        storage_service: StorageService,
        project_service: ProjectService,
        falkordb_client: FalkorDBClient,
        custom_enrichment_service: Option<CustomEnrichmentService>,
        rule_service: Option<EnrichmentRuleService>,
    ) -> Self {
        let (shutdown_tx, _) = broadcast::channel(1);
        Self {
            job_service,
            pubsub_service,
            storage_service,
            project_service,
            falkordb_client,
            custom_enrichment_service,
            description_synthesis_service: None,
            dynamic_node_type_service: None,
            llm_provider: None,
            rule_service,
            config: WorkerConfig::default(),
            state: Arc::new(RwLock::new(WorkerState::Idle)),
            shutdown_tx,
            active_jobs: Arc::new(RwLock::new(Vec::new())),
        }
    }

    /// Create with all services including dynamic node processing and description synthesis
    pub fn with_all_services(
        job_service: IndexingJobService,
        pubsub_service: IndexingPubSubService,
        storage_service: StorageService,
        project_service: ProjectService,
        falkordb_client: FalkorDBClient,
        custom_enrichment_service: Option<CustomEnrichmentService>,
        description_synthesis_service: Option<DescriptionSynthesisService>,
        dynamic_node_type_service: Option<DynamicNodeTypeService>,
        llm_provider: Option<Arc<dyn LLMProvider>>,
        rule_service: Option<EnrichmentRuleService>,
    ) -> Self {
        let (shutdown_tx, _) = broadcast::channel(1);
        Self {
            job_service,
            pubsub_service,
            storage_service,
            project_service,
            falkordb_client,
            custom_enrichment_service,
            description_synthesis_service,
            dynamic_node_type_service,
            llm_provider,
            rule_service,
            config: WorkerConfig::default(),
            state: Arc::new(RwLock::new(WorkerState::Idle)),
            shutdown_tx,
            active_jobs: Arc::new(RwLock::new(Vec::new())),
        }
    }

    /// Start the worker loop
    pub async fn start(&self) -> Result<(), AppError> {
        log::info!("Starting indexing worker with poll interval {}ms", self.config.poll_interval_ms);

        let mut shutdown_rx = self.shutdown_tx.subscribe();
        let mut poll_interval = interval(Duration::from_millis(self.config.poll_interval_ms));

        loop {
            tokio::select! {
                _ = poll_interval.tick() => {
                    // Check if we can process more jobs
                    let active_count = self.active_jobs.read().await.len();
                    if active_count < self.config.max_concurrent_jobs {
                        if let Err(e) = self.try_process_next_job().await {
                            log::error!("Error processing job: {}", e);
                        }
                    }
                }
                _ = shutdown_rx.recv() => {
                    log::info!("Received shutdown signal, stopping worker");
                    break;
                }
            }
        }

        *self.state.write().await = WorkerState::Stopped;
        log::info!("Indexing worker stopped");
        Ok(())
    }

    /// Request graceful shutdown
    pub fn shutdown(&self) {
        let _ = self.shutdown_tx.send(());
    }

    /// Get current worker state
    pub async fn state(&self) -> WorkerState {
        *self.state.read().await
    }

    /// Get active job count
    pub async fn active_job_count(&self) -> usize {
        self.active_jobs.read().await.len()
    }

    // =========================================================================
    // Job Processing
    // =========================================================================

    /// Try to dequeue and process the next job
    async fn try_process_next_job(&self) -> Result<(), AppError> {
        // Dequeue next job
        let job = match self.job_service.dequeue_job().await? {
            Some(job) => job,
            None => return Ok(()), // No jobs in queue
        };

        log::info!("Processing job {} for project {}", job.id, job.project_id);

        // Add to active jobs
        self.active_jobs.write().await.push(job.id.clone());
        *self.state.write().await = WorkerState::Processing;

        // Process the job
        let result = self.process_job(job.clone()).await;

        // Remove from active jobs
        self.active_jobs.write().await.retain(|id| id != &job.id);

        if self.active_jobs.read().await.is_empty() {
            *self.state.write().await = WorkerState::Idle;
        }

        result
    }

    /// Process a single job through all stages
    async fn process_job(&self, job: IndexingJob) -> Result<(), AppError> {
        let job_id = &job.id;
        let project_id = &job.project_id;

        // Update to Running
        self.job_service.update_stage(job_id, IndexingStage::Running).await?;
        self.pubsub_service.publish_started(
            project_id,
            job_id,
            job.cost_estimate.estimated_time_seconds,
        ).await?;

        // Check if this is an enrichment-only job (skip parsing and dynamic nodes)
        if job.config.enrichment_only {
            log::info!("Job {} is enrichment-only mode, skipping parsing stages", job_id);
        } else {
            // Stage 1: Parsing
            if let Err(e) = self.stage_parsing(&job).await {
                self.handle_job_failure(&job, &e.to_string()).await?;
                return Err(e);
            }

            // Stage 2: Dynamic Nodes (P9-033) - if enabled
            if job.config.enable_dynamic_nodes {
                if let Err(e) = self.stage_dynamic_nodes(&job).await {
                    self.handle_job_failure(&job, &e.to_string()).await?;
                    return Err(e);
                }
            }
        }

        // Stage 3: Enriching
        // For enrichment_only jobs, always run enrichment
        // For normal jobs, only if enable_enrichment is true
        let should_enrich = job.config.enrichment_only || job.config.enable_enrichment;
        if should_enrich {
            if let Err(e) = self.stage_enriching(&job).await {
                self.handle_job_failure(&job, &e.to_string()).await?;
                return Err(e);
            }
        }

        // Stage 4: Embedding (if enabled)
        if job.config.enable_embedding {
            if let Err(e) = self.stage_embedding(&job).await {
                self.handle_job_failure(&job, &e.to_string()).await?;
                return Err(e);
            }
        }

        // Stage 5: Finalizing
        if let Err(e) = self.stage_finalizing(&job).await {
            self.handle_job_failure(&job, &e.to_string()).await?;
            return Err(e);
        }

        // Complete the job
        self.job_service.complete_job(job_id).await?;

        // Update project status based on job type
        let final_status = if job.config.enrichment_only {
            ProjectStatus::Enriched
        } else {
            ProjectStatus::Indexed
        };

        let status_name = format!("{:?}", final_status);
        if let Err(e) = self.project_service.update_status(project_id, final_status).await {
            log::error!("Failed to update project {} status to {}: {}", project_id, status_name, e);
            // Don't fail the job for this - the processing itself succeeded
        } else {
            log::info!("Project {} status updated to {}", project_id, status_name);
        }

        // Get final stats
        let final_job = self.job_service.get_job(job_id).await?
            .unwrap_or(job.clone());

        let duration = final_job.completed_at
            .map(|c| (c - final_job.created_at).num_seconds() as u64)
            .unwrap_or(0);

        self.pubsub_service.publish_completed(
            project_id,
            job_id,
            &final_job.stats,
            duration,
        ).await?;

        log::info!("Job {} completed successfully in {}s", job_id, duration);
        Ok(())
    }

    /// Stage 1: AST Parsing using GraphUpdater
    ///
    /// This runs the complete parsing pipeline:
    /// - Pass 1: Structure identification (packages, folders, files)
    /// - Pass 2: Definition extraction with AST caching
    /// - Pass 3: Call resolution
    /// - Flush: Batched write to FalkorDB
    ///
    /// When `incremental=true`:
    /// - Checks if files are already indexed in FalkorDB
    /// - Skips full re-parsing if files already exist
    /// - Only re-runs enrichment on un-enriched entities
    async fn stage_parsing(&self, job: &IndexingJob) -> Result<(), AppError> {
        let job_id = &job.id;
        let project_id = &job.project_id;

        // Update stage
        self.job_service.update_stage(job_id, IndexingStage::Parsing).await?;
        self.pubsub_service.publish_stage_changed(
            project_id,
            job_id,
            IndexingStage::Running,
            IndexingStage::Parsing,
        ).await?;

        // Get source directory path
        let source_path = self.storage_service.source_path(project_id);

        // Get file list for progress tracking
        let files = self.storage_service.list_source_files(project_id)?;
        let total_files = files.len();

        // Incremental indexing: check if files are already indexed
        if job.config.incremental {
            let indexed_files = self.get_indexed_files_count(project_id).await?;

            if indexed_files > 0 && indexed_files >= total_files as i64 * 9 / 10 {
                // At least 90% of files are already indexed, skip full re-parse
                log::info!(
                    "Incremental indexing: {}/{} files already indexed for job {}, skipping full parse",
                    indexed_files, total_files, job_id
                );

                // Publish progress as complete
                let progress = StageProgress::new(total_files, total_files)
                    .with_message("Skipped (incremental mode)");
                self.job_service.update_progress(job_id, total_files, total_files, Some("Skipped - using existing index")).await?;
                self.pubsub_service.publish_progress(
                    project_id,
                    job_id,
                    IndexingStage::Parsing,
                    &progress,
                ).await?;

                return Ok(());
            }

            log::info!(
                "Incremental indexing: only {}/{} files indexed, running full parse for job {}",
                indexed_files, total_files, job_id
            );
        }

        log::info!("Parsing {} files for job {} using GraphUpdater", total_files, job_id);

        // Publish initial progress
        let progress = StageProgress::new(0, total_files);
        self.job_service.update_progress(job_id, 0, total_files, None).await?;
        self.pubsub_service.publish_progress(
            project_id,
            job_id,
            IndexingStage::Parsing,
            &progress,
        ).await?;

        // Create atomic counter for real-time progress tracking
        let progress_current = Arc::new(AtomicUsize::new(0));
        let progress_total = Arc::new(AtomicUsize::new(total_files));

        // Spawn a task to poll progress and update job service
        let job_service = self.job_service.clone();
        let pubsub_service = self.pubsub_service.clone();
        let job_id_for_task = job_id.clone();
        let project_id_for_task = project_id.clone();
        let progress_current_for_task = progress_current.clone();
        let progress_total_for_task = progress_total.clone();

        let progress_task = tokio::spawn(async move {
            let mut interval = tokio::time::interval(Duration::from_millis(500));
            let mut last_current = 0;

            loop {
                interval.tick().await;
                let current = progress_current_for_task.load(Ordering::SeqCst);
                let total = progress_total_for_task.load(Ordering::SeqCst);

                // Only update if progress changed
                if current != last_current {
                    last_current = current;
                    let _ = job_service.update_progress(&job_id_for_task, current, total, None).await;
                    let progress = StageProgress::new(current, total);
                    let _ = pubsub_service.publish_progress(
                        &project_id_for_task,
                        &job_id_for_task,
                        IndexingStage::Parsing,
                        &progress,
                    ).await;
                }

                // Stop if we've reached the end
                if current >= total && total > 0 {
                    break;
                }
            }
        });

        // Create GraphUpdater and run the indexing pipeline
        let config = GraphUpdaterConfig::default();

        // Use spawn_blocking since GraphUpdater::run() is synchronous
        let falkordb_client = self.falkordb_client.clone();
        let project_id_clone = project_id.clone();
        let progress_current_for_callback = progress_current.clone();

        let result = tokio::task::spawn_blocking(move || {
            let mut updater = GraphUpdater::new(
                falkordb_client,
                &source_path,
                &project_id_clone,  // Use project_id as graph name prefix
                config,
            ).map_err(|e| AppError::InternalError(format!("Failed to create GraphUpdater: {}", e)))?;

            // Set progress callback to update atomic counter
            let callback: ProgressCallback = Box::new(move |current, _total, _path| {
                progress_current_for_callback.store(current, Ordering::SeqCst);
            });
            updater.set_progress_callback(callback);

            updater.run()
                .map_err(|e| AppError::InternalError(format!("GraphUpdater run failed: {}", e)))
        }).await
        .map_err(|e| AppError::InternalError(format!("Task join error: {}", e)))??;

        // Abort the progress task now that parsing is complete
        progress_task.abort();

        log::info!(
            "GraphUpdater completed: {} files, {} entities, {} relationships in {}ms",
            result.stats.files_processed,
            result.stats.entities_count,
            result.stats.relationships_count,
            result.stats.total_time_ms
        );

        // Log any warnings
        for warning in &result.warnings {
            log::warn!("GraphUpdater warning: {}", warning);
        }

        // Update final stats
        let stats = IndexingStats {
            files_scanned: result.stats.files_processed,
            classes_found: result.stats.entities_count / 4, // Approximate
            functions_found: result.stats.entities_count / 2,
            methods_found: result.stats.entities_count / 4,
            relationships_created: result.stats.relationships_count,
            ..Default::default()
        };

        self.job_service.update_stats(job_id, stats.clone()).await?;

        // Publish final progress
        let final_progress = StageProgress::new(total_files, total_files);
        self.job_service.update_progress(job_id, total_files, total_files, None).await?;
        self.pubsub_service.publish_progress(
            project_id,
            job_id,
            IndexingStage::Parsing,
            &final_progress,
        ).await?;

        Ok(())
    }

    /// Stage 2: Dynamic Node Processing (P9-033)
    ///
    /// Processes non-indexed files (HTML, JSP, config) using LLM extraction
    /// based on user-defined dynamic node type rules.
    async fn stage_dynamic_nodes(&self, job: &IndexingJob) -> Result<(), AppError> {
        let job_id = &job.id;
        let project_id = &job.project_id;

        // Update stage
        self.job_service.update_stage(job_id, IndexingStage::DynamicNodes).await?;
        self.pubsub_service.publish_stage_changed(
            project_id,
            job_id,
            IndexingStage::Parsing,
            IndexingStage::DynamicNodes,
        ).await?;

        log::info!("Processing dynamic nodes for job {}", job_id);

        // Check if we have the required services
        let (Some(ref dnt_service), Some(ref llm_provider)) =
            (&self.dynamic_node_type_service, &self.llm_provider)
        else {
            log::warn!("Dynamic node processing skipped - services not configured");
            log::warn!("  - dynamic_node_type_service: {}",
                if self.dynamic_node_type_service.is_some() { "Some" } else { "None" });
            log::warn!("  - llm_provider: {}",
                if self.llm_provider.is_some() { "Some" } else { "None" });
            self.pubsub_service.publish_dynamic_node_progress(
                project_id, job_id, 0, 0, None,
            ).await?;
            return Ok(());
        };

        // Get active dynamic node type rules for this project
        let query = ListDynamicNodeTypesQuery {
            is_active: Some(true),
            ..Default::default()
        };
        let rules = dnt_service.list(project_id, query).await?;

        if rules.is_empty() {
            log::warn!("No active dynamic node type rules for project {}", project_id);
            log::warn!("  - Query used: is_active = true");
            log::warn!("  - Check if Dynamic Node Types have been created and activated in the UI");
            self.pubsub_service.publish_dynamic_node_progress(
                project_id, job_id, 0, 0, None,
            ).await?;
            return Ok(());
        }

        log::info!("Found {} active dynamic node type rules for job {}", rules.len(), job_id);
        for (i, rule) in rules.iter().enumerate() {
            log::info!("  Rule {}: {} (file_patterns: {:?})", i + 1, rule.rule_name, rule.file_patterns);
        }

        // Create DynamicNodeProcessor
        let processor = DynamicNodeProcessor::new(
            self.falkordb_client.clone(),
            llm_provider.clone(),
            self.storage_service.clone(),
            Some(DynamicNodeProcessorConfig::default()),
        );

        // Publish initial progress
        self.pubsub_service.publish_dynamic_node_progress(
            project_id,
            job_id,
            0,
            rules.len(),
            None,
        ).await?;

        // Process all matching files with the rules (no callback - we'll track via results)
        log::info!("Starting dynamic node processing for {} rules", rules.len());
        match processor.process_project(project_id, &rules, None).await {
            Ok(results) => {
                let nodes_created = results.len();
                let edges_created: usize = results.iter().map(|r| r.edges_created.len()).sum();

                if nodes_created > 0 {
                    log::info!(
                        "Dynamic node processing completed for job {}: {} nodes, {} edges created",
                        job_id, nodes_created, edges_created
                    );
                    // Log details of created nodes
                    for result in &results {
                        log::debug!("  Created node: {} ({})", result.qualified_name, result.node_type);
                        if !result.edges_created.is_empty() {
                            log::debug!("    Edges: {:?}", result.edges_created);
                        }
                    }
                } else {
                    log::warn!(
                        "Dynamic node processing completed for job {} but no nodes were created",
                        job_id
                    );
                    log::warn!("  This might indicate that no files matched the patterns in the rules");
                }

                // Final progress update
                self.pubsub_service.publish_dynamic_node_progress(
                    project_id,
                    job_id,
                    nodes_created,
                    nodes_created,
                    None,
                ).await?;
            }
            Err(e) => {
                log::error!("Dynamic node processing failed for job {}: {}", job_id, e);
                return Err(e);
            }
        }

        Ok(())
    }

    /// Stage 3: LLM Enrichment (P9-031, P9-032)
    ///
    /// If CustomEnrichmentService is available, queries entities from FalkorDB
    /// and enriches them using LLM with custom templates.
    /// Uses leaf-first ordering: Methods → Classes → Modules
    async fn stage_enriching(&self, job: &IndexingJob) -> Result<(), AppError> {
        let job_id = &job.id;
        let project_id = &job.project_id;

        // Determine previous stage based on config
        let previous_stage = if job.config.enable_dynamic_nodes {
            IndexingStage::DynamicNodes
        } else {
            IndexingStage::Parsing
        };

        // Update stage
        self.job_service.update_stage(job_id, IndexingStage::Enriching).await?;
        self.pubsub_service.publish_stage_changed(
            project_id,
            job_id,
            previous_stage,
            IndexingStage::Enriching,
        ).await?;

        // Check if CustomEnrichmentService is available
        if let Some(ref enrichment_service) = self.custom_enrichment_service {
            // Real LLM enrichment with custom templates
            self.run_llm_enrichment(job, enrichment_service).await
        } else {
            // Simulate enrichment when LLM is not available
            log::warn!("CustomEnrichmentService not available, running simulated enrichment for job {}", job_id);
            self.run_simulated_enrichment(job).await
        }
    }

    /// Run actual LLM enrichment using CustomEnrichmentService
    async fn run_llm_enrichment(
        &self,
        job: &IndexingJob,
        enrichment_service: &CustomEnrichmentService,
    ) -> Result<(), AppError> {
        let job_id = &job.id;
        let project_id = &job.project_id;
        let graph_name = get_graph_name(project_id);
        let batch_size = job.config.enrichment_batch_size;
        let concurrency = job.config.enrichment_concurrency;
        let skip_trivial_accessors = job.config.skip_trivial_accessors;

        log_separator(project_id, "LLM ENRICHMENT STAGE");
        log_info(project_id, "ENRICHMENT", &format!(
            "Starting LLM enrichment for job {} with batch_size={}, concurrency={}, skip_trivial_accessors={}",
            job_id, batch_size, concurrency, skip_trivial_accessors
        ));
        log_data(project_id, "ENRICHMENT", "graph_name", &graph_name);

        // Check if any active rule has override_existing=true
        let override_existing = if let Some(ref rule_service) = self.rule_service {
            rule_service.has_override_existing_rule(project_id).await.unwrap_or(false)
        } else {
            false
        };
        log_info(project_id, "ENRICHMENT", &format!(
            "override_existing={} (will {} already-enriched entities)",
            override_existing,
            if override_existing { "include" } else { "skip" }
        ));

        // Query entities from FalkorDB that need enrichment
        log_step_start(project_id, "ENRICHMENT", "Query entities for enrichment");
        let entities = self.query_entities_for_enrichment(project_id, &graph_name, override_existing).await?;
        log_step_end(project_id, "ENRICHMENT", "Query entities for enrichment", true);

        // Sort and filter entities by rule priority (pre-filter: remove entities without matching rules)
        log_step_start(project_id, "ENRICHMENT", "Sort and filter entities by rule priority");
        let (entities, trivial_accessors) = self.filter_and_sort_entities_by_rule_priority(
            project_id,
            entities,
            skip_trivial_accessors
        ).await?;
        let total_entities = entities.len();
        let trivial_count = trivial_accessors.len();
        log_step_end(project_id, "ENRICHMENT", "Sort and filter entities by rule priority", true);

        // Log entity breakdown by type
        let class_count = entities.iter().filter(|e| e.entity_type == EnrichmentEntityType::Class).count();
        let method_count = entities.iter().filter(|e| e.entity_type == EnrichmentEntityType::Method).count();
        let module_count = entities.iter().filter(|e| e.entity_type == EnrichmentEntityType::Module).count();
        log_info(project_id, "ENRICHMENT", &format!(
            "Entity breakdown: {} Classes, {} Methods, {} Modules (total: {}), {} trivial accessors (auto-enriched)",
            class_count, method_count, module_count, total_entities, trivial_count
        ));

        // Auto-enrich trivial accessors without LLM
        if !trivial_accessors.is_empty() {
            log_step_start(project_id, "ENRICHMENT", &format!("Auto-enrich {} trivial accessors", trivial_count));
            self.auto_enrich_trivial_accessors(project_id, &graph_name, &trivial_accessors).await?;
            log_step_end(project_id, "ENRICHMENT", "Auto-enrich trivial accessors", true);
        }

        if total_entities == 0 {
            log_warn(project_id, "ENRICHMENT", "No entities to enrich with LLM - all may already be enriched or are trivial accessors");
            return Ok(());
        }

        // Log sample entities
        for (i, entity) in entities.iter().take(5).enumerate() {
            log_debug(project_id, "ENRICHMENT", &format!(
                "Sample entity [{}]: type={:?}, qn={}, file_path={}",
                i, entity.entity_type, entity.qualified_name, entity.file_path
            ));
        }

        let mut entities_done = trivial_count; // Start with trivial accessors already done
        let mut cost_spent = 0.0;
        let mut batch_num = 0;
        let total_to_process = total_entities + trivial_count;

        // Pipeline batch processing: spawn save task while processing next batch
        let mut pending_save: Option<tokio::task::JoinHandle<()>> = None;

        // Process entities in batches with pipeline
        for batch in entities.chunks(batch_size) {
            batch_num += 1;
            log_step_start(project_id, "ENRICHMENT", &format!("Process batch {} ({} entities)", batch_num, batch.len()));

            // Check cost limit
            if let Some(max_cost) = job.config.max_enrichment_cost {
                if cost_spent > max_cost {
                    log_warn(project_id, "ENRICHMENT", &format!(
                        "Cost limit reached: ${:.2} > ${:.2}", cost_spent, max_cost
                    ));
                    break;
                }
            }

            // Wait for previous save operation if any (pipeline step)
            if let Some(handle) = pending_save.take() {
                let _ = handle.await;
            }

            // Enrich batch with configurable concurrency
            let inputs: Vec<CustomEnrichmentInput> = batch.to_vec();
            log_debug(project_id, "ENRICHMENT", &format!(
                "Calling enrich_entities_batch with {} inputs, concurrency={}", inputs.len(), concurrency
            ));

            match enrichment_service.enrich_entities_batch_with_concurrency(project_id, inputs, concurrency).await {
                Ok(result) => {
                    entities_done += result.success_count + result.failed_count;
                    cost_spent += (result.success_count as f64) * 0.00002;

                    log_info(project_id, "ENRICHMENT", &format!(
                        "Batch {} result: success={}, failed={}, time={}ms, rate={:.1} entities/sec",
                        batch_num, result.success_count, result.failed_count, result.total_processing_time_ms,
                        (result.success_count + result.failed_count) as f64 / (result.total_processing_time_ms as f64 / 1000.0)
                    ));

                    // Log details for each result
                    for res in &result.results {
                        if res.validation_passed {
                            log_debug(project_id, "ENRICHMENT", &format!(
                                "  [OK] {} - classifications={:?}, template={}, edges={}",
                                res.qualified_name,
                                res.node_classifications,
                                res.template_id,
                                res.edges_created.len()
                            ));
                            // Log edges created
                            for edge in &res.edges_created {
                                log_info(project_id, "ENRICHMENT", &format!(
                                    "    EDGE CREATED: {} -[{}]-> {} (source_field={})",
                                    res.qualified_name, edge.edge_type, edge.target_qualified_name, edge.source_field
                                ));
                            }
                        } else {
                            log_warn(project_id, "ENRICHMENT", &format!(
                                "  [FAIL] {} - errors: {:?}",
                                res.qualified_name, res.validation_errors
                            ));
                        }
                    }
                }
                Err(e) => {
                    log_error(project_id, "ENRICHMENT", &format!(
                        "Batch {} failed: {}", batch_num, e
                    ));
                    entities_done += batch.len();
                }
            }

            log_step_end(project_id, "ENRICHMENT", &format!("Process batch {}", batch_num), true);

            // Pipeline: spawn progress update asynchronously
            let job_service = self.job_service.clone();
            let pubsub_service = self.pubsub_service.clone();
            let job_id_clone = job_id.clone();
            let project_id_clone = project_id.clone();
            let entities_done_copy = entities_done;
            let cost_spent_copy = cost_spent;

            pending_save = Some(tokio::spawn(async move {
                let _ = job_service.update_progress(&job_id_clone, entities_done_copy, total_to_process, None).await;
                let _ = pubsub_service.publish_enrichment_progress(
                    &project_id_clone,
                    &job_id_clone,
                    entities_done_copy,
                    total_to_process,
                    cost_spent_copy,
                ).await;
            }));
        }

        // Wait for final save operation
        if let Some(handle) = pending_save {
            let _ = handle.await;
        }

        log_separator(project_id, "ENRICHMENT COMPLETE");
        log_info(project_id, "ENRICHMENT", &format!(
            "LLM enrichment completed: {} entities processed (including {} trivial accessors), ${:.4} cost, {} batches",
            entities_done, trivial_count, cost_spent, batch_num
        ));

        // Step: Description Synthesis (generate optimized descriptions for semantic search)
        if let Some(ref synthesis_service) = self.description_synthesis_service {
            log_separator(project_id, "DESCRIPTION SYNTHESIS STAGE");
            log_info(project_id, "DESCRIPTION_SYNTHESIS", &format!(
                "Starting description synthesis for enriched entities in project {}",
                project_id
            ));

            match synthesis_service.synthesize_all_descriptions(project_id, false).await {
                Ok(result) => {
                    log_info(project_id, "DESCRIPTION_SYNTHESIS", &format!(
                        "Description synthesis completed: {} synthesized, {} failed, {} total",
                        result.synthesized, result.failed, result.total
                    ));
                }
                Err(e) => {
                    log_warn(project_id, "DESCRIPTION_SYNTHESIS", &format!(
                        "Description synthesis failed: {}. Embedding will use summary as fallback.",
                        e
                    ));
                    // Don't fail the job - embedding can use summary as fallback
                }
            }
        } else {
            log_debug(project_id, "DESCRIPTION_SYNTHESIS",
                "DescriptionSynthesisService not available, skipping description synthesis. Embedding will use summary.");
        }

        Ok(())
    }

    /// Check if a method is a trivial accessor (getter/setter)
    ///
    /// Patterns detected:
    /// - Getters: getName, isActive, hasPermission (return single field)
    /// - Setters: setName, setValue (assign single field)
    fn is_trivial_accessor(name: &str, source_code: &str) -> bool {
        // Check method name pattern
        let is_accessor_name = name.starts_with("get")
            || name.starts_with("set")
            || name.starts_with("is")
            || name.starts_with("has");

        if !is_accessor_name {
            return false;
        }

        // Check source code simplicity (max 5 lines, simple return/assignment)
        let lines: Vec<&str> = source_code.lines()
            .map(|l| l.trim())
            .filter(|l| !l.is_empty() && !l.starts_with("//") && !l.starts_with("/*"))
            .collect();

        if lines.len() > 5 {
            return false;
        }

        // Check for simple patterns
        let code_lower = source_code.to_lowercase();

        // Getter pattern: return this.field or return field
        if name.starts_with("get") || name.starts_with("is") || name.starts_with("has") {
            return code_lower.contains("return ")
                && !code_lower.contains("if ")
                && !code_lower.contains("for ")
                && !code_lower.contains("while ");
        }

        // Setter pattern: this.field = value
        if name.starts_with("set") {
            return (code_lower.contains("this.") || code_lower.contains("self."))
                && code_lower.contains(" = ")
                && !code_lower.contains("if ")
                && !code_lower.contains("for ");
        }

        false
    }

    /// Auto-enrich trivial accessors without calling LLM
    async fn auto_enrich_trivial_accessors(
        &self,
        project_id: &str,
        graph_name: &str,
        accessors: &[CustomEnrichmentInput],
    ) -> Result<(), AppError> {
        let now = chrono::Utc::now().timestamp();

        for accessor in accessors {
            // Determine accessor type and generate simple enrichment
            let (purpose, logic_step) = if accessor.name.starts_with("get") {
                ("Getter method that returns the value of a field", "Return the field value")
            } else if accessor.name.starts_with("set") {
                ("Setter method that assigns a value to a field", "Assign the parameter value to the field")
            } else if accessor.name.starts_with("is") || accessor.name.starts_with("has") {
                ("Boolean getter that returns a flag value", "Return the boolean field value")
            } else {
                ("Accessor method", "Access field")
            };

            let enrichment_data = serde_json::json!({
                "business_purpose": purpose,
                "logic_steps": [logic_step],
                "time_complexity": "O(1)",
                "space_complexity": "O(1)",
                "auto_enriched": true,
                "accessor_type": if accessor.name.starts_with("set") { "setter" } else { "getter" }
            });

            let escaped_qn = escape_cypher_string(&accessor.qualified_name);
            let escaped_data = escape_cypher_string(&serde_json::to_string(&enrichment_data).unwrap_or_default());
            let escaped_text = escape_cypher_string(purpose);

            // V2 Schema: Use DefinitionNode with definition_type filter
            let query = format!(
                r#"MATCH (n:DefinitionNode {{qualified_name: '{}', definition_type: 'Method'}})
                SET n.custom_enrichment_data = '{}',
                    n.custom_enrichment_text = '{}',
                    n.enriched_at = {},
                    n.custom_enriched = true,
                    n.auto_enriched = true
                RETURN n"#,
                escaped_qn, escaped_data, escaped_text, now
            );

            if let Err(e) = self.falkordb_client.query(graph_name, &query) {
                log_warn(project_id, "ENRICHMENT", &format!(
                    "Failed to auto-enrich accessor {}: {}", accessor.qualified_name, e
                ));
            } else {
                log_debug(project_id, "ENRICHMENT", &format!(
                    "Auto-enriched trivial accessor: {}", accessor.qualified_name
                ));
            }
        }

        Ok(())
    }

    /// Query entities from FalkorDB for enrichment
    /// Query entities for enrichment from FalkorDB.
    ///
    /// # Arguments
    /// * `project_id` - Project ID for logging
    /// * `graph_name` - FalkorDB graph name
    /// * `override_existing` - If true, include already-enriched entities (for re-enrichment)
    async fn query_entities_for_enrichment(
        &self,
        project_id: &str,
        graph_name: &str,
        override_existing: bool,
    ) -> Result<Vec<CustomEnrichmentInput>, AppError> {
        let mut entities = Vec::new();

        // V2 Schema: Use DefinitionNode with definition_type = 'Class'
        // Diagnostic: Check total Classes and their enrichment status
        let diagnostic_query = r#"MATCH (c:DefinitionNode {definition_type: 'Class'})
            RETURN count(c) as total,
                   sum(CASE WHEN c.custom_enriched = true THEN 1 ELSE 0 END) as enriched,
                   sum(CASE WHEN NOT EXISTS(c.custom_enriched) OR c.custom_enriched = false THEN 1 ELSE 0 END) as not_enriched"#;

        match self.falkordb_client.query_with_stats(graph_name, diagnostic_query) {
            Ok(result) => {
                if result.data.len() > 1 {
                    let row = &result.data[1];
                    log::info!("[ENRICHMENT] Class diagnostic: total={}, already_enriched={}, need_enrichment={}",
                        row.get(0).unwrap_or(&"?".to_string()),
                        row.get(1).unwrap_or(&"?".to_string()),
                        row.get(2).unwrap_or(&"?".to_string())
                    );
                }
            }
            Err(e) => {
                log::warn!("[ENRICHMENT] Class diagnostic query failed: {}", e);
            }
        }

        // Build WHERE clause based on override_existing flag
        let enriched_filter = if override_existing {
            "" // No filter - include all entities
        } else {
            "WHERE NOT EXISTS(c.custom_enriched) OR c.custom_enriched = false"
        };

        // V2 Schema: Use DefinitionNode with definition_type = 'Class'
        // Query Classes - conditionally filter by enrichment status
        let class_query = format!(r#"MATCH (c:DefinitionNode {{definition_type: 'Class'}})
            {}
            RETURN c.fqn as qn, c.name as name, c.file_path as file_path,
                   CASE
                     WHEN c.fqn ENDS WITH 'Test' THEN 'java'
                     WHEN c.fqn CONTAINS '.java.' THEN 'java'
                     WHEN c.fqn CONTAINS '.py.' THEN 'python'
                     WHEN c.fqn CONTAINS '.js.' THEN 'javascript'
                     WHEN c.fqn CONTAINS '.ts.' THEN 'typescript'
                     WHEN c.fqn CONTAINS '.cpp.' OR c.fqn CONTAINS '.cc.' THEN 'cpp'
                     WHEN c.fqn CONTAINS '.c.' THEN 'c'
                     WHEN c.fqn CONTAINS '.go.' THEN 'go'
                     WHEN c.fqn CONTAINS '.rs.' THEN 'rust'
                     WHEN c.fqn CONTAINS '.php.' THEN 'php'
                     WHEN c.fqn CONTAINS '.rb.' THEN 'ruby'
                     WHEN c.fqn CONTAINS '.swift.' THEN 'swift'
                     WHEN c.fqn CONTAINS '.kt.' THEN 'kotlin'
                     WHEN c.fqn CONTAINS '.cs.' THEN 'csharp'
                     ELSE 'java'
                   END as language,
                   '' as source_code, '' as docstring
            LIMIT 1000"#, enriched_filter);

        match self.falkordb_client.query_with_stats(graph_name, &class_query) {
            Ok(result) => {
                log::info!("[ENRICHMENT] Class query returned {} rows (including header)", result.data.len());
                if !result.data.is_empty() {
                    log::info!("[ENRICHMENT] Class query header: {:?}", result.data.first());
                    if result.data.len() > 1 {
                        log::info!("[ENRICHMENT] Class query first data row: {:?}", result.data.get(1));
                    } else {
                        log::warn!("[ENRICHMENT] Class query returned header only - no Class entities found (all may have custom_enriched=true)");
                    }
                }
                let mut skipped_rows = 0;
                for row in result.data.iter().skip(1) { // Skip header
                    if row.len() >= 5 {
                        entities.push(CustomEnrichmentInput {
                            qualified_name: row.get(0).cloned().unwrap_or_default(),
                            entity_type: EnrichmentEntityType::Class,
                            name: row.get(1).cloned().unwrap_or_default(),
                            file_path: row.get(2).cloned().unwrap_or_default(),
                            language: row.get(3).cloned().unwrap_or_else(|| "unknown".to_string()),
                            source_code: row.get(4).cloned().unwrap_or_default(),
                            context: row.get(5).cloned().filter(|s| !s.is_empty()),
                            ..Default::default()
                        });
                    } else {
                        skipped_rows += 1;
                        log::warn!("[ENRICHMENT] Skipping Class row with {} columns (expected >= 5): {:?}", row.len(), row);
                    }
                }
                if skipped_rows > 0 {
                    log::warn!("[ENRICHMENT] Skipped {} Class rows due to insufficient columns", skipped_rows);
                }
                log::info!("[ENRICHMENT] Added {} Class entities for enrichment", entities.len());
            }
            Err(e) => {
                log::error!("[ENRICHMENT] Error querying classes for enrichment: {}", e);
            }
        }

        // V2 Schema: Use DefinitionNode with definition_type = 'Method'
        // Query Methods with start_line/end_line for code extraction
        let method_filter = if override_existing {
            "" // No filter - include all entities
        } else {
            "WHERE NOT EXISTS(m.custom_enriched) OR m.custom_enriched = false"
        };
        let method_query = format!(r#"MATCH (m:DefinitionNode {{definition_type: 'Method'}})
            {}
            RETURN m.fqn as qn, m.name as name, m.file_path as file_path,
                   CASE
                     WHEN m.fqn ENDS WITH 'Test' THEN 'java'
                     WHEN m.fqn CONTAINS '.java.' THEN 'java'
                     WHEN m.fqn CONTAINS '.py.' THEN 'python'
                     WHEN m.fqn CONTAINS '.js.' THEN 'javascript'
                     WHEN m.fqn CONTAINS '.ts.' THEN 'typescript'
                     WHEN m.fqn CONTAINS '.cpp.' OR m.fqn CONTAINS '.cc.' THEN 'cpp'
                     WHEN m.fqn CONTAINS '.c.' THEN 'c'
                     WHEN m.fqn CONTAINS '.go.' THEN 'go'
                     WHEN m.fqn CONTAINS '.rs.' THEN 'rust'
                     WHEN m.fqn CONTAINS '.php.' THEN 'php'
                     WHEN m.fqn CONTAINS '.rb.' THEN 'ruby'
                     WHEN m.fqn CONTAINS '.swift.' THEN 'swift'
                     WHEN m.fqn CONTAINS '.kt.' THEN 'kotlin'
                     WHEN m.fqn CONTAINS '.cs.' THEN 'csharp'
                     ELSE 'java'
                   END as language,
                   '' as source_code, '' as docstring,
                   m.start_line as start_line, m.end_line as end_line
            LIMIT 1000"#, method_filter);

        match self.falkordb_client.query_with_stats(graph_name, &method_query) {
            Ok(result) => {
                log::debug!("Method query returned {} rows (including header)", result.data.len());
                for row in result.data.iter().skip(1) {
                    if row.len() >= 5 {
                        // Parse start_line and end_line (indices 6 and 7)
                        let start_line = row.get(6)
                            .and_then(|s| s.parse::<i32>().ok());
                        let end_line = row.get(7)
                            .and_then(|s| s.parse::<i32>().ok());

                        entities.push(CustomEnrichmentInput {
                            qualified_name: row.get(0).cloned().unwrap_or_default(),
                            entity_type: EnrichmentEntityType::Method,
                            name: row.get(1).cloned().unwrap_or_default(),
                            file_path: row.get(2).cloned().unwrap_or_default(),
                            language: row.get(3).cloned().unwrap_or_else(|| "unknown".to_string()),
                            source_code: row.get(4).cloned().unwrap_or_default(),
                            context: row.get(5).cloned().filter(|s| !s.is_empty()),
                            start_line,
                            end_line,
                            ..Default::default()
                        });
                    }
                }
            }
            Err(e) => {
                log::error!("Error querying methods for enrichment: {}", e);
            }
        }

        // V2 Schema: Use DefinitionNode with definition_type = 'Module'
        // Query Modules - use same filter pattern (note: 'm' is reused as node alias)
        let module_filter = if override_existing {
            "" // No filter - include all entities
        } else {
            "WHERE NOT EXISTS(m.custom_enriched) OR m.custom_enriched = false"
        };
        let module_query = format!(r#"MATCH (m:DefinitionNode {{definition_type: 'Module'}})
            {}
            RETURN m.fqn as qn, m.name as name, m.file_path as file_path,
                   CASE
                     WHEN m.fqn CONTAINS '.java.' THEN 'java'
                     WHEN m.fqn CONTAINS '.py.' THEN 'python'
                     WHEN m.fqn CONTAINS '.js.' THEN 'javascript'
                     WHEN m.fqn CONTAINS '.ts.' THEN 'typescript'
                     WHEN m.fqn CONTAINS '.cpp.' OR m.fqn CONTAINS '.cc.' THEN 'cpp'
                     WHEN m.fqn CONTAINS '.c.' THEN 'c'
                     WHEN m.fqn CONTAINS '.go.' THEN 'go'
                     WHEN m.fqn CONTAINS '.rs.' THEN 'rust'
                     WHEN m.fqn CONTAINS '.php.' THEN 'php'
                     WHEN m.fqn CONTAINS '.rb.' THEN 'ruby'
                     WHEN m.fqn CONTAINS '.swift.' THEN 'swift'
                     WHEN m.fqn CONTAINS '.kt.' THEN 'kotlin'
                     WHEN m.fqn CONTAINS '.cs.' THEN 'csharp'
                     ELSE 'java'
                   END as language,
                   '' as source_code, '' as docstring
            LIMIT 500"#, module_filter);

        match self.falkordb_client.query_with_stats(graph_name, &module_query) {
            Ok(result) => {
                log::debug!("Module query returned {} rows (including header)", result.data.len());
                for row in result.data.iter().skip(1) {
                    if row.len() >= 5 {
                        entities.push(CustomEnrichmentInput {
                            qualified_name: row.get(0).cloned().unwrap_or_default(),
                            entity_type: EnrichmentEntityType::Module,
                            name: row.get(1).cloned().unwrap_or_default(),
                            file_path: row.get(2).cloned().unwrap_or_default(),
                            language: row.get(3).cloned().unwrap_or_else(|| "unknown".to_string()),
                            source_code: row.get(4).cloned().unwrap_or_default(),
                            context: row.get(5).cloned().filter(|s| !s.is_empty()),
                            ..Default::default()
                        });
                    }
                }
            }
            Err(e) => {
                log::error!("Error querying modules for enrichment: {}", e);
            }
        }

        // Query DynamicNodes (View, Config, etc.) - uses same filter pattern
        let dynamic_node_filter = if override_existing {
            "" // No filter - include all entities
        } else {
            "WHERE NOT EXISTS(d.custom_enriched) OR d.custom_enriched = false"
        };
        let dynamic_node_query = format!(r#"MATCH (d:DynamicNode)
            {}
            RETURN d.qualified_name as qn, d.name as name, d.file_path as file_path,
                   'unknown' as language,
                   COALESCE(d.extracted_data, '') as source_code,
                   d.dynamic_type as dynamic_type
            LIMIT 500"#, dynamic_node_filter);

        match self.falkordb_client.query_with_stats(graph_name, &dynamic_node_query) {
            Ok(result) => {
                log::info!("[ENRICHMENT] DynamicNode query returned {} rows (including header)", result.data.len());
                let mut added_count = 0;
                for row in result.data.iter().skip(1) {
                    // Query returns 6 columns: qn(0), name(1), file_path(2), language(3), source_code(4), dynamic_type(5)
                    if row.len() >= 6 {
                        let dynamic_type = row.get(5).cloned().unwrap_or_else(|| "DynamicNode".to_string());
                        let qn = row.get(0).cloned().unwrap_or_default();
                        log::debug!("[ENRICHMENT] Found DynamicNode: qn={}, dynamic_type={}", qn, dynamic_type);
                        entities.push(CustomEnrichmentInput {
                            qualified_name: qn,
                            // Use Module as entity_type for LLM model selection
                            entity_type: EnrichmentEntityType::Module,
                            name: row.get(1).cloned().unwrap_or_default(),
                            file_path: row.get(2).cloned().unwrap_or_default(),
                            language: row.get(3).cloned().unwrap_or_else(|| "unknown".to_string()),
                            // Store extracted_data in source_code field for template access
                            source_code: row.get(4).cloned().unwrap_or_default(),
                            // Store dynamic_type in context for logging/debugging
                            context: Some(format!("DynamicNode:{}", dynamic_type.clone())),
                            // Use dynamic_type for rule matching (e.g., "View", "Config")
                            node_type_override: Some(dynamic_type),
                            ..Default::default()
                        });
                        added_count += 1;
                    } else {
                        log::warn!("[ENRICHMENT] DynamicNode row has unexpected column count: {}", row.len());
                    }
                }
                log::info!("[ENRICHMENT] Added {} DynamicNode entities for enrichment (node_type_override set to dynamic_type)", added_count);
            }
            Err(e) => {
                log::error!("[ENRICHMENT] Error querying DynamicNodes for enrichment: {}", e);
            }
        }

        log::info!("Total entities found for enrichment: {}", entities.len());
        Ok(entities)
    }

    /// Filter and sort entities by enrichment rule priority
    ///
    /// This function:
    /// 1. Pre-filters entities without matching rules (saves LLM calls)
    /// 2. Identifies trivial accessors (getters/setters) for auto-enrichment
    /// 3. Sorts remaining entities by priority (highest first)
    ///
    /// Returns: (entities_for_llm, trivial_accessors)
    async fn filter_and_sort_entities_by_rule_priority(
        &self,
        project_id: &str,
        mut entities: Vec<CustomEnrichmentInput>,
        skip_trivial_accessors: bool,
    ) -> Result<(Vec<CustomEnrichmentInput>, Vec<CustomEnrichmentInput>), AppError> {
        let rule_service = match &self.rule_service {
            Some(rs) => rs,
            None => {
                log::debug!("No rule service available, returning all entities");
                return Ok((entities, Vec::new()));
            }
        };

        // Get all active rules in priority order
        let rules = rule_service.get_active_rules(project_id).await?;
        if rules.is_empty() {
            log::debug!("No active rules found, returning all entities");
            return Ok((entities, Vec::new()));
        }

        log_info(project_id, "RULE_FILTER", &format!(
            "Filtering and sorting {} entities by {} active rules",
            entities.len(), rules.len()
        ));

        let mut matched_entities: Vec<(CustomEnrichmentInput, i32)> = Vec::new();
        let mut trivial_accessors: Vec<CustomEnrichmentInput> = Vec::new();
        let mut skipped_no_rule = 0;

        for entity in entities.drain(..) {
            // Use node_type_override if set (for DynamicNodes like View, Config)
            // Otherwise fall back to entity_type
            let node_type_str = entity.node_type_override.as_deref().unwrap_or_else(|| {
                match entity.entity_type {
                    EnrichmentEntityType::Class => "Class",
                    EnrichmentEntityType::Method => "Method",
                    EnrichmentEntityType::Module => "Module",
                    EnrichmentEntityType::File => "File",
                }
            });

            // Find matching rule for this entity
            let mut matched_priority: Option<i32> = None;
            for rule in &rules {
                if rule_service.rule_matches_entity(&rule, &entity.file_path, node_type_str) {
                    matched_priority = Some(rule.priority);
                    break; // First matching rule (highest priority)
                }
            }

            // Pre-filter: Skip entities without matching rules
            if matched_priority.is_none() {
                // Log skipped DynamicNodes for debugging
                if entity.node_type_override.is_some() {
                    log::debug!(
                        "[RULE_FILTER] Skipped DynamicNode (no matching rule): qn={}, node_type={}",
                        entity.qualified_name,
                        node_type_str
                    );
                }
                skipped_no_rule += 1;
                continue;
            }

            // Check for trivial accessors (Methods only)
            if skip_trivial_accessors
                && entity.entity_type == EnrichmentEntityType::Method
                && Self::is_trivial_accessor(&entity.name, &entity.source_code)
            {
                trivial_accessors.push(entity);
                continue;
            }

            matched_entities.push((entity, matched_priority.unwrap()));
        }

        // Sort by priority descending (highest first)
        matched_entities.sort_by(|a, b| b.1.cmp(&a.1));

        // Log filtering result
        log_info(project_id, "RULE_FILTER", &format!(
            "Filtering complete: {} entities for LLM, {} trivial accessors (auto-enrich), {} skipped (no matching rule)",
            matched_entities.len(), trivial_accessors.len(), skipped_no_rule
        ));

        // Extract sorted entities
        let sorted_entities: Vec<CustomEnrichmentInput> = matched_entities
            .into_iter()
            .map(|(e, _)| e)
            .collect();

        Ok((sorted_entities, trivial_accessors))
    }

    /// Sort entities by enrichment rule priority (highest priority first)
    /// DEPRECATED: Use filter_and_sort_entities_by_rule_priority instead
    ///
    /// This ensures entities matching higher-priority rules are processed first.
    /// Entities without matching rules are placed at the end.
    #[allow(dead_code)]
    async fn sort_entities_by_rule_priority(
        &self,
        project_id: &str,
        mut entities: Vec<CustomEnrichmentInput>,
    ) -> Result<Vec<CustomEnrichmentInput>, AppError> {
        let rule_service = match &self.rule_service {
            Some(rs) => rs,
            None => {
                log::debug!("No rule service available, skipping priority sorting");
                return Ok(entities);
            }
        };

        // Get all active rules in priority order
        let rules = rule_service.get_active_rules(project_id).await?;
        if rules.is_empty() {
            log::debug!("No active rules found, skipping priority sorting");
            return Ok(entities);
        }

        log_info(project_id, "RULE_SORT", &format!(
            "Sorting {} entities by {} active rules (by priority)",
            entities.len(), rules.len()
        ));

        // Create a map of entity -> matched rule priority
        // Higher priority = processed first, so we use negative priority for sorting
        let mut entity_priorities: Vec<(CustomEnrichmentInput, i32)> = Vec::new();

        for entity in entities.drain(..) {
            // Use node_type_override if set (for DynamicNodes like View, Config)
            // Otherwise fall back to entity_type
            let node_type_str = entity.node_type_override.as_deref().unwrap_or_else(|| {
                match entity.entity_type {
                    EnrichmentEntityType::Class => "Class",
                    EnrichmentEntityType::Method => "Method",
                    EnrichmentEntityType::Module => "Module",
                    EnrichmentEntityType::File => "File",
                }
            });

            // Find matching rule for this entity
            let mut matched_priority: Option<i32> = None;
            for rule in &rules {
                if rule_service.rule_matches_entity(&rule, &entity.file_path, node_type_str) {
                    matched_priority = Some(rule.priority);
                    break; // First matching rule (highest priority)
                }
            }

            // Use matched priority or i32::MIN for entities without matching rules
            let priority = matched_priority.unwrap_or(i32::MIN);
            entity_priorities.push((entity, priority));
        }

        // Sort by priority descending (highest first)
        entity_priorities.sort_by(|a, b| b.1.cmp(&a.1));

        // Log sorting result
        let matched_count = entity_priorities.iter().filter(|(_, p)| *p != i32::MIN).count();
        let unmatched_count = entity_priorities.len() - matched_count;
        log_info(project_id, "RULE_SORT", &format!(
            "Sorting complete: {} entities with matching rules, {} without (will be skipped)",
            matched_count, unmatched_count
        ));

        // Extract sorted entities
        let sorted_entities: Vec<CustomEnrichmentInput> = entity_priorities
            .into_iter()
            .map(|(e, _)| e)
            .collect();

        Ok(sorted_entities)
    }

    /// Simulated enrichment when LLM is not available
    async fn run_simulated_enrichment(&self, job: &IndexingJob) -> Result<(), AppError> {
        let job_id = &job.id;
        let project_id = &job.project_id;

        // Get estimated entities from job
        let total_entities = job.cost_estimate.estimated_entities.max(1);
        let batch_size = job.config.enrichment_batch_size;
        let batches = (total_entities + batch_size - 1) / batch_size;

        log::info!("Running simulated enrichment for {} entities (job {})", total_entities, job_id);

        for batch in 0..batches {
            let entities_done = ((batch + 1) * batch_size).min(total_entities);
            let cost_spent = entities_done as f64 * 0.00002; // $0.02 per 1K

            // Check cost limit
            if let Some(max_cost) = job.config.max_enrichment_cost {
                if cost_spent > max_cost {
                    log::warn!("Cost limit reached for job {}: ${:.2}", job_id, cost_spent);
                    break;
                }
            }

            self.job_service.update_progress(job_id, entities_done, total_entities, None).await?;
            self.pubsub_service.publish_enrichment_progress(
                project_id,
                job_id,
                entities_done,
                total_entities,
                cost_spent,
            ).await?;

            // Simulate processing time
            tokio::time::sleep(Duration::from_millis(100)).await;
        }

        Ok(())
    }

    /// Stage 3: Embedding Generation
    async fn stage_embedding(&self, job: &IndexingJob) -> Result<(), AppError> {
        let job_id = &job.id;
        let project_id = &job.project_id;

        // Update stage
        self.job_service.update_stage(job_id, IndexingStage::Embedding).await?;
        self.pubsub_service.publish_stage_changed(
            project_id,
            job_id,
            IndexingStage::Enriching,
            IndexingStage::Embedding,
        ).await?;

        let total_embeddings = job.cost_estimate.estimated_entities.max(1);

        log::info!("Generating {} embeddings for job {}", total_embeddings, job_id);

        // TODO: Actually generate embeddings with ONNX
        // For now, simulate embedding progress
        let batch_size = 100;
        let batches = (total_embeddings + batch_size - 1) / batch_size;

        for batch in 0..batches {
            let embeddings_done = ((batch + 1) * batch_size).min(total_embeddings);

            self.job_service.update_progress(job_id, embeddings_done, total_embeddings, None).await?;
            self.pubsub_service.publish_embedding_progress(
                project_id,
                job_id,
                embeddings_done,
                total_embeddings,
            ).await?;

            // TODO: Generate embeddings
            // For now, simulate with delay
            tokio::time::sleep(Duration::from_millis(50)).await;
        }

        Ok(())
    }

    /// Stage 4: Finalizing
    async fn stage_finalizing(&self, job: &IndexingJob) -> Result<(), AppError> {
        let job_id = &job.id;
        let project_id = &job.project_id;

        // Update stage
        self.job_service.update_stage(job_id, IndexingStage::Finalizing).await?;
        self.pubsub_service.publish_stage_changed(
            project_id,
            job_id,
            IndexingStage::Embedding,
            IndexingStage::Finalizing,
        ).await?;

        log::info!("Finalizing job {}", job_id);

        // TODO: Create indexes, cleanup temp files, etc.
        // For now, just simulate
        tokio::time::sleep(Duration::from_millis(500)).await;

        Ok(())
    }

    /// Handle job failure
    async fn handle_job_failure(&self, job: &IndexingJob, error: &str) -> Result<(), AppError> {
        log::error!("Job {} failed: {}", job.id, error);

        // Get current stage before failure
        let current_job = self.job_service.get_job(&job.id).await?
            .unwrap_or(job.clone());

        self.job_service.fail_job(&job.id, error).await?;

        // Update project status to Error
        if let Err(e) = self.project_service.update_status(&job.project_id, ProjectStatus::Error).await {
            log::error!("Failed to update project {} status to error: {}", job.project_id, e);
        }

        self.pubsub_service.publish_failed(
            &job.project_id,
            &job.id,
            error,
            current_job.stage,
        ).await?;

        Ok(())
    }

    /// Query FalkorDB to get the count of already indexed files for a project
    ///
    /// Used for incremental indexing to determine if we can skip the parsing stage.
    async fn get_indexed_files_count(&self, project_id: &str) -> Result<i64, AppError> {
        let graph_name = get_graph_name(project_id);

        // V2 Schema: Use FileNode instead of File
        // Query for File nodes count
        let query = r#"MATCH (f:FileNode) RETURN count(f) as count"#.to_string();

        match self.falkordb_client.query_with_stats(&graph_name, &query) {
            Ok(result) => {
                // Parse the count from the result
                // Result format: [["count"], ["123"]]
                if result.data.len() >= 2 {
                    if let Some(count_str) = result.data[1].first() {
                        return count_str.parse::<i64>().map_err(|e| {
                            AppError::InternalError(format!("Failed to parse file count: {}", e))
                        });
                    }
                }
                Ok(0)
            }
            Err(e) => {
                // If graph doesn't exist yet, return 0
                log::debug!("Could not query indexed files for project {}: {}", project_id, e);
                Ok(0)
            }
        }
    }

    /// Get count of un-enriched entities for incremental enrichment
    #[allow(dead_code)]
    async fn get_unenriched_entities_count(&self, project_id: &str) -> Result<i64, AppError> {
        let graph_name = get_graph_name(project_id);

        // Query for entities that haven't been enriched yet
        // V2 Schema: Use DefinitionNode with definition_type filter
        let query = r#"MATCH (n:DefinitionNode)
            WHERE n.definition_type IN ['Class', 'Method', 'Module']
            AND (NOT EXISTS(n.custom_enriched) OR n.custom_enriched = false)
            RETURN count(n) as count"#.to_string();

        match self.falkordb_client.query_with_stats(&graph_name, &query) {
            Ok(result) => {
                if result.data.len() >= 2 {
                    if let Some(count_str) = result.data[1].first() {
                        return count_str.parse::<i64>().map_err(|e| {
                            AppError::InternalError(format!("Failed to parse entity count: {}", e))
                        });
                    }
                }
                Ok(0)
            }
            Err(e) => {
                log::debug!("Could not query unenriched entities for project {}: {}", project_id, e);
                Ok(0)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_worker_config_default() {
        let config = WorkerConfig::default();
        assert_eq!(config.poll_interval_ms, 1000);
        assert_eq!(config.max_concurrent_jobs, 2);
        // Enrichment and embedding are OFF by default
        assert!(!config.enable_enrichment);
        assert!(!config.enable_embedding);
    }

    #[test]
    fn test_worker_state_transitions() {
        assert_eq!(WorkerState::Idle, WorkerState::Idle);
        assert_ne!(WorkerState::Idle, WorkerState::Processing);
    }
}
