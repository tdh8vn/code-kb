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
use super::project_service::ProjectService;
use super::storage_service::StorageService;
use super::custom_enrichment_service::{CustomEnrichmentService, CustomEnrichmentInput};
use super::dynamic_node_type_service::DynamicNodeTypeService;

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
    /// Optional DynamicNodeTypeService for dynamic node processing
    dynamic_node_type_service: Option<DynamicNodeTypeService>,
    /// Optional LLMProvider for dynamic node extraction
    llm_provider: Option<Arc<dyn LLMProvider>>,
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
            dynamic_node_type_service: None,
            llm_provider: None,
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
            dynamic_node_type_service: None,
            llm_provider: None,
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
    ) -> Self {
        let (shutdown_tx, _) = broadcast::channel(1);
        Self {
            job_service,
            pubsub_service,
            storage_service,
            project_service,
            falkordb_client,
            custom_enrichment_service,
            dynamic_node_type_service: None,
            llm_provider: None,
            config: WorkerConfig::default(),
            state: Arc::new(RwLock::new(WorkerState::Idle)),
            shutdown_tx,
            active_jobs: Arc::new(RwLock::new(Vec::new())),
        }
    }

    /// Create with all services including dynamic node processing
    pub fn with_all_services(
        job_service: IndexingJobService,
        pubsub_service: IndexingPubSubService,
        storage_service: StorageService,
        project_service: ProjectService,
        falkordb_client: FalkorDBClient,
        custom_enrichment_service: Option<CustomEnrichmentService>,
        dynamic_node_type_service: Option<DynamicNodeTypeService>,
        llm_provider: Option<Arc<dyn LLMProvider>>,
    ) -> Self {
        let (shutdown_tx, _) = broadcast::channel(1);
        Self {
            job_service,
            pubsub_service,
            storage_service,
            project_service,
            falkordb_client,
            custom_enrichment_service,
            dynamic_node_type_service,
            llm_provider,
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

        log::info!("Starting LLM enrichment for job {} with batch size {}", job_id, batch_size);

        // Query entities from FalkorDB that need enrichment
        // Get Classes, Methods, and Modules
        let entities = self.query_entities_for_enrichment(project_id, &graph_name).await?;
        let total_entities = entities.len();

        if total_entities == 0 {
            log::info!("No entities to enrich for job {}", job_id);
            return Ok(());
        }

        log::info!("Found {} entities to enrich for job {}", total_entities, job_id);

        let mut entities_done = 0;
        let mut cost_spent = 0.0;

        // Process entities in batches
        for batch in entities.chunks(batch_size) {
            // Check cost limit
            if let Some(max_cost) = job.config.max_enrichment_cost {
                if cost_spent > max_cost {
                    log::warn!("Cost limit reached for job {}: ${:.2}", job_id, cost_spent);
                    break;
                }
            }

            // Enrich batch
            let inputs: Vec<CustomEnrichmentInput> = batch.to_vec();
            match enrichment_service.enrich_entities_batch(project_id, inputs).await {
                Ok(result) => {
                    entities_done += result.success_count + result.failed_count;
                    cost_spent += (result.success_count as f64) * 0.00002; // $0.02 per 1K

                    if result.failed_count > 0 {
                        log::warn!(
                            "Enrichment batch had {} failures out of {} for job {}",
                            result.failed_count,
                            result.results.len(),
                            job_id
                        );
                    }
                }
                Err(e) => {
                    log::error!("Enrichment batch failed for job {}: {}", job_id, e);
                    entities_done += batch.len();
                }
            }

            // Update progress
            self.job_service.update_progress(job_id, entities_done, total_entities, None).await?;
            self.pubsub_service.publish_enrichment_progress(
                project_id,
                job_id,
                entities_done,
                total_entities,
                cost_spent,
            ).await?;
        }

        log::info!(
            "LLM enrichment completed for job {}: {} entities, ${:.4} cost",
            job_id, entities_done, cost_spent
        );

        Ok(())
    }

    /// Query entities from FalkorDB for enrichment
    async fn query_entities_for_enrichment(
        &self,
        project_id: &str,
        graph_name: &str,
    ) -> Result<Vec<CustomEnrichmentInput>, AppError> {
        let mut entities = Vec::new();

        // Query Classes
        let class_query = format!(
            r#"MATCH (c:Class {{tenant_id: '{}'}})
            WHERE c.custom_enriched IS NULL OR c.custom_enriched = false
            RETURN c.qualified_name as qn, c.name as name, c.file_path as file_path,
                   c.language as language, c.source_code as source_code, c.docstring as docstring
            LIMIT 1000"#,
            project_id
        );

        if let Ok(result) = self.falkordb_client.query_with_stats(graph_name, &class_query) {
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
                }
            }
        }

        // Query Methods
        let method_query = format!(
            r#"MATCH (m:Method {{tenant_id: '{}'}})
            WHERE m.custom_enriched IS NULL OR m.custom_enriched = false
            RETURN m.qualified_name as qn, m.name as name, m.file_path as file_path,
                   m.language as language, m.source_code as source_code, m.docstring as docstring
            LIMIT 1000"#,
            project_id
        );

        if let Ok(result) = self.falkordb_client.query_with_stats(graph_name, &method_query) {
            for row in result.data.iter().skip(1) {
                if row.len() >= 5 {
                    entities.push(CustomEnrichmentInput {
                        qualified_name: row.get(0).cloned().unwrap_or_default(),
                        entity_type: EnrichmentEntityType::Method,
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

        // Query Modules
        let module_query = format!(
            r#"MATCH (m:Module {{tenant_id: '{}'}})
            WHERE m.custom_enriched IS NULL OR m.custom_enriched = false
            RETURN m.qualified_name as qn, m.name as name, m.file_path as file_path,
                   m.language as language, m.source_code as source_code, m.docstring as docstring
            LIMIT 500"#,
            project_id
        );

        if let Ok(result) = self.falkordb_client.query_with_stats(graph_name, &module_query) {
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

        Ok(entities)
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

        // Query for File nodes count
        let query = format!(
            r#"MATCH (f:File {{tenant_id: '{}'}}) RETURN count(f) as count"#,
            project_id
        );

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
        let query = format!(
            r#"MATCH (n {{tenant_id: '{}'}})
            WHERE (n:Class OR n:Method OR n:Module)
            AND (n.custom_enriched IS NULL OR n.custom_enriched = false)
            RETURN count(n) as count"#,
            project_id
        );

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
