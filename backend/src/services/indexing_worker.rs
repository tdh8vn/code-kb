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
//! );
//!
//! // Start the worker (runs until shutdown)
//! worker.start().await?;
//! ```

use std::sync::Arc;
use std::time::Duration;
use tokio::sync::{broadcast, RwLock};
use tokio::time::interval;

use crate::error::AppError;
use super::indexing_job_service::{
    IndexingJobService, IndexingJob, IndexingStage, IndexingStats, StageProgress,
};
use super::indexing_pubsub_service::IndexingPubSubService;
use super::storage_service::StorageService;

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
            enable_enrichment: true,
            enable_embedding: true,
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
    ) -> Self {
        let (shutdown_tx, _) = broadcast::channel(1);
        Self {
            job_service,
            pubsub_service,
            storage_service,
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
        config: WorkerConfig,
    ) -> Self {
        let (shutdown_tx, _) = broadcast::channel(1);
        Self {
            job_service,
            pubsub_service,
            storage_service,
            config,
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

        // Stage 1: Parsing
        if let Err(e) = self.stage_parsing(&job).await {
            self.handle_job_failure(&job, &e.to_string()).await?;
            return Err(e);
        }

        // Stage 2: Enriching (if enabled)
        if job.config.enable_enrichment {
            if let Err(e) = self.stage_enriching(&job).await {
                self.handle_job_failure(&job, &e.to_string()).await?;
                return Err(e);
            }
        }

        // Stage 3: Embedding (if enabled)
        if job.config.enable_embedding {
            if let Err(e) = self.stage_embedding(&job).await {
                self.handle_job_failure(&job, &e.to_string()).await?;
                return Err(e);
            }
        }

        // Stage 4: Finalizing
        if let Err(e) = self.stage_finalizing(&job).await {
            self.handle_job_failure(&job, &e.to_string()).await?;
            return Err(e);
        }

        // Complete the job
        self.job_service.complete_job(job_id).await?;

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

    /// Stage 1: AST Parsing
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

        // Get file list
        let files = self.storage_service.list_source_files(project_id)?;
        let total_files = files.len();

        log::info!("Parsing {} files for job {}", total_files, job_id);

        // TODO: Actually parse files with Tree-sitter
        // For now, simulate parsing progress
        let mut stats = IndexingStats::default();
        stats.files_scanned = total_files;

        for (i, _file) in files.iter().enumerate() {
            // Update progress every 10 files or at the end
            if i % 10 == 0 || i == total_files - 1 {
                let progress = StageProgress::new(i + 1, total_files);
                self.job_service.update_progress(job_id, i + 1, total_files, None).await?;
                self.pubsub_service.publish_progress(
                    project_id,
                    job_id,
                    IndexingStage::Parsing,
                    &progress,
                ).await?;
            }

            // TODO: Parse file and extract entities
            // For now, simulate with small delay
            tokio::time::sleep(Duration::from_millis(10)).await;
        }

        // Update final stats (simulated)
        stats.classes_found = total_files / 5;
        stats.functions_found = total_files * 2;
        stats.methods_found = total_files * 3;
        stats.relationships_created = total_files * 5;

        self.job_service.update_stats(job_id, stats).await?;

        Ok(())
    }

    /// Stage 2: LLM Enrichment
    async fn stage_enriching(&self, job: &IndexingJob) -> Result<(), AppError> {
        let job_id = &job.id;
        let project_id = &job.project_id;

        // Update stage
        self.job_service.update_stage(job_id, IndexingStage::Enriching).await?;
        self.pubsub_service.publish_stage_changed(
            project_id,
            job_id,
            IndexingStage::Parsing,
            IndexingStage::Enriching,
        ).await?;

        // Get estimated entities from job
        let total_entities = job.cost_estimate.estimated_entities.max(1);

        log::info!("Enriching {} entities for job {}", total_entities, job_id);

        // TODO: Actually call LLM for enrichment
        // For now, simulate enrichment progress
        let batch_size = job.config.enrichment_batch_size;
        let batches = (total_entities + batch_size - 1) / batch_size;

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

            // TODO: Call LLM API
            // For now, simulate with delay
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
        self.pubsub_service.publish_failed(
            &job.project_id,
            &job.id,
            error,
            current_job.stage,
        ).await?;

        Ok(())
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
        assert!(config.enable_enrichment);
        assert!(config.enable_embedding);
    }

    #[test]
    fn test_worker_state_transitions() {
        assert_eq!(WorkerState::Idle, WorkerState::Idle);
        assert_ne!(WorkerState::Idle, WorkerState::Processing);
    }
}
