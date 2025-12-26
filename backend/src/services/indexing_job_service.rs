//! Indexing Job Service (P3-010, P3-012)
//!
//! This module provides job queue management for code indexing operations.
//!
//! # Features
//!
//! - Redis-backed job queue for reliable processing
//! - 8-stage job state machine (queued → completed/failed)
//! - Job status tracking with progress metrics
//! - Cost estimation for LLM enrichment
//!
//! # Job Stages
//!
//! 1. `queued` - Job waiting for worker
//! 2. `running` - Job started
//! 3. `parsing` - AST parsing + call resolution
//! 4. `enriching` - LLM-based enrichment
//! 5. `embedding` - Vector generation
//! 6. `finalizing` - Creating indexes, cleanup
//! 7. `completed` - Job finished successfully
//! 8. `failed` - Job failed with error
//!
//! # Example
//!
//! ```rust,ignore
//! use code_graph_rag::services::IndexingJobService;
//!
//! let service = IndexingJobService::new(redis_client);
//!
//! // Create a new indexing job
//! let job_id = service.create_job("project-123", config).await?;
//!
//! // Update job progress
//! service.update_progress(job_id, IndexingStage::Parsing, 50, 100).await?;
//!
//! // Get job status
//! let status = service.get_job_status(job_id).await?;
//! ```

use std::collections::HashMap;
use std::sync::Arc;

use chrono::{DateTime, Utc};
use redis::{AsyncCommands, Client as RedisClient};
use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;
use uuid::Uuid;

use crate::error::AppError;

/// Job queue key prefix in Redis
const JOB_QUEUE_KEY: &str = "indexing:queue";
/// Job data key prefix in Redis
const JOB_DATA_PREFIX: &str = "indexing:job:";
/// Job TTL in seconds (24 hours for completed jobs)
const JOB_TTL_SECONDS: i64 = 86400;
/// Active jobs set key
const ACTIVE_JOBS_KEY: &str = "indexing:active";

/// Indexing job stages (9 stages as per spec - P9-033)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum IndexingStage {
    /// Job queued, waiting for worker
    Queued,
    /// Job started, no specific stage yet
    Running,
    /// AST parsing + call resolution
    Parsing,
    /// Dynamic node processing (P9-033) - after parsing, before enrichment
    DynamicNodes,
    /// LLM-based enrichment
    Enriching,
    /// Vector generation
    Embedding,
    /// Creating indexes, cleanup
    Finalizing,
    /// Job finished successfully
    Completed,
    /// Job failed with error
    Failed,
}

impl IndexingStage {
    /// Check if this is a terminal stage
    pub fn is_terminal(&self) -> bool {
        matches!(self, IndexingStage::Completed | IndexingStage::Failed)
    }

    /// Get the next stage in the pipeline
    pub fn next(&self) -> Option<IndexingStage> {
        match self {
            IndexingStage::Queued => Some(IndexingStage::Running),
            IndexingStage::Running => Some(IndexingStage::Parsing),
            IndexingStage::Parsing => Some(IndexingStage::DynamicNodes),
            IndexingStage::DynamicNodes => Some(IndexingStage::Enriching),
            IndexingStage::Enriching => Some(IndexingStage::Embedding),
            IndexingStage::Embedding => Some(IndexingStage::Finalizing),
            IndexingStage::Finalizing => Some(IndexingStage::Completed),
            IndexingStage::Completed | IndexingStage::Failed => None,
        }
    }

    /// Convert to string for display
    pub fn as_str(&self) -> &'static str {
        match self {
            IndexingStage::Queued => "queued",
            IndexingStage::Running => "running",
            IndexingStage::Parsing => "parsing",
            IndexingStage::DynamicNodes => "dynamic_nodes",
            IndexingStage::Enriching => "enriching",
            IndexingStage::Embedding => "embedding",
            IndexingStage::Finalizing => "finalizing",
            IndexingStage::Completed => "completed",
            IndexingStage::Failed => "failed",
        }
    }
}

impl std::fmt::Display for IndexingStage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

/// Configuration for an indexing job
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IndexingJobConfig {
    /// Enable LLM enrichment
    pub enable_enrichment: bool,
    /// Enable embedding generation
    pub enable_embedding: bool,
    /// Enable dynamic node processing (P9-033)
    pub enable_dynamic_nodes: bool,
    /// Maximum cost limit for enrichment (USD)
    pub max_enrichment_cost: Option<f64>,
    /// Batch size for enrichment (default: 20)
    pub enrichment_batch_size: usize,
    /// Concurrency level for parallel LLM calls within a batch (default: 15)
    pub enrichment_concurrency: usize,
    /// Skip trivial accessors (getters/setters) - auto-enrich without LLM (default: true)
    pub skip_trivial_accessors: bool,
    /// Embedding model to use
    pub embedding_model: Option<String>,
    /// Incremental indexing - only process files not yet indexed or that had errors
    #[serde(default)]
    pub incremental: bool,
    /// Enrichment-only mode - skip parsing, only run enrichment on existing graph
    /// Used when calling POST /projects/{id}/enrichment/start
    #[serde(default)]
    pub enrichment_only: bool,
    /// Entity types to enrich (Class, Method, Module) - used in enrichment_only mode
    #[serde(default)]
    pub enrichment_entity_types: Vec<String>,
}

impl Default for IndexingJobConfig {
    fn default() -> Self {
        Self {
            // Enrichment and embedding are OFF by default
            // Indexing only does parsing + dynamic nodes
            // User must explicitly start enrichment/embedding later
            enable_enrichment: false,
            enable_embedding: false,
            enable_dynamic_nodes: true, // Enable by default (P9-033)
            max_enrichment_cost: Some(100.0), // $100 default limit
            enrichment_batch_size: 20, // Increased from 5 for better throughput
            enrichment_concurrency: 15, // Parallel LLM calls within batch
            skip_trivial_accessors: true, // Auto-enrich getters/setters without LLM
            embedding_model: None, // Use default model
            incremental: false, // Full re-index by default
            enrichment_only: false, // Full indexing by default
            enrichment_entity_types: Vec::new(), // All entity types
        }
    }
}

/// Progress metrics for a stage
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct StageProgress {
    /// Current item being processed
    pub current: usize,
    /// Total items to process
    pub total: usize,
    /// Percentage complete (0-100)
    pub percentage: f64,
    /// Stage-specific message
    pub message: Option<String>,
}

impl StageProgress {
    pub fn new(current: usize, total: usize) -> Self {
        let percentage = if total > 0 {
            (current as f64 / total as f64) * 100.0
        } else {
            0.0
        };
        Self {
            current,
            total,
            percentage,
            message: None,
        }
    }

    pub fn with_message(mut self, message: impl Into<String>) -> Self {
        self.message = Some(message.into());
        self
    }
}

/// Statistics for an indexing job
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct IndexingStats {
    /// Number of files scanned
    pub files_scanned: usize,
    /// Number of classes found
    pub classes_found: usize,
    /// Number of functions found
    pub functions_found: usize,
    /// Number of methods found
    pub methods_found: usize,
    /// Number of relationships created
    pub relationships_created: usize,
    /// Number of entities enriched
    pub entities_enriched: usize,
    /// Number of embeddings generated
    pub embeddings_generated: usize,
    /// Enrichment cost spent (USD)
    pub enrichment_cost_spent: f64,
}

/// Cost estimation for an indexing job
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CostEstimate {
    /// Estimated number of entities to enrich
    pub estimated_entities: usize,
    /// Estimated cost for enrichment (USD)
    pub estimated_cost: f64,
    /// Estimated time in seconds
    pub estimated_time_seconds: u64,
    /// Cost per 1000 entities (USD)
    pub cost_per_1k_entities: f64,
}

impl Default for CostEstimate {
    fn default() -> Self {
        Self {
            estimated_entities: 0,
            estimated_cost: 0.0,
            estimated_time_seconds: 0,
            cost_per_1k_entities: 0.02, // $0.02 per 1K entities (rough estimate)
        }
    }
}

/// Full indexing job data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IndexingJob {
    /// Unique job ID
    pub id: String,
    /// Project ID being indexed
    pub project_id: String,
    /// User who triggered the job
    pub user_id: String,
    /// Job configuration
    pub config: IndexingJobConfig,
    /// Current stage
    pub stage: IndexingStage,
    /// Progress for current stage
    pub progress: StageProgress,
    /// Job statistics
    pub stats: IndexingStats,
    /// Cost estimate
    pub cost_estimate: CostEstimate,
    /// Error message if failed
    pub error: Option<String>,
    /// When job was created
    pub created_at: DateTime<Utc>,
    /// When job was started
    pub started_at: Option<DateTime<Utc>>,
    /// When job was completed
    pub completed_at: Option<DateTime<Utc>>,
    /// Estimated completion time
    pub estimated_completion_at: Option<DateTime<Utc>>,
}

impl IndexingJob {
    /// Create a new indexing job
    pub fn new(project_id: &str, user_id: &str, config: IndexingJobConfig) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            project_id: project_id.to_string(),
            user_id: user_id.to_string(),
            config,
            stage: IndexingStage::Queued,
            progress: StageProgress::default(),
            stats: IndexingStats::default(),
            cost_estimate: CostEstimate::default(),
            error: None,
            created_at: Utc::now(),
            started_at: None,
            completed_at: None,
            estimated_completion_at: None,
        }
    }

    /// Calculate overall progress percentage
    pub fn overall_progress(&self) -> f64 {
        // Weight each stage (updated for P9-033 DynamicNodes)
        let stage_weight = match self.stage {
            IndexingStage::Queued => 0.0,
            IndexingStage::Running => 5.0,
            IndexingStage::Parsing => 10.0 + (self.progress.percentage * 0.25),
            IndexingStage::DynamicNodes => 35.0 + (self.progress.percentage * 0.05),
            IndexingStage::Enriching => 40.0 + (self.progress.percentage * 0.3),
            IndexingStage::Embedding => 70.0 + (self.progress.percentage * 0.2),
            IndexingStage::Finalizing => 90.0 + (self.progress.percentage * 0.1),
            IndexingStage::Completed => 100.0,
            IndexingStage::Failed => self.progress.percentage,
        };
        stage_weight.min(100.0)
    }
}

/// Indexing Job Service for managing the job queue
#[derive(Clone)]
pub struct IndexingJobService {
    redis_client: RedisClient,
    /// In-memory cache for active jobs (for fast lookups)
    active_jobs: Arc<RwLock<HashMap<String, IndexingJob>>>,
}

impl IndexingJobService {
    /// Create a new IndexingJobService
    pub fn new(redis_client: RedisClient) -> Self {
        Self {
            redis_client,
            active_jobs: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Create a new indexing job and add to queue
    pub async fn create_job(
        &self,
        project_id: &str,
        user_id: &str,
        config: IndexingJobConfig,
    ) -> Result<IndexingJob, AppError> {
        let job = IndexingJob::new(project_id, user_id, config);

        // Store job in Redis
        self.save_job(&job).await?;

        // Add to queue
        self.enqueue_job(&job.id).await?;

        // Cache in memory
        self.active_jobs.write().await.insert(job.id.clone(), job.clone());

        log::info!("Created indexing job {} for project {}", job.id, project_id);

        Ok(job)
    }

    /// Get a job by ID
    pub async fn get_job(&self, job_id: &str) -> Result<Option<IndexingJob>, AppError> {
        // Check memory cache first
        if let Some(job) = self.active_jobs.read().await.get(job_id) {
            return Ok(Some(job.clone()));
        }

        // Fall back to Redis
        self.load_job(job_id).await
    }

    /// Get job status for a project (active or most recent)
    pub async fn get_project_job_status(&self, project_id: &str) -> Result<Option<IndexingJob>, AppError> {
        // Check in-memory cache first (includes both active and recently completed jobs)
        let jobs = self.active_jobs.read().await;

        // First, try to find an active (non-terminal) job
        for job in jobs.values() {
            if job.project_id == project_id && !job.stage.is_terminal() {
                return Ok(Some(job.clone()));
            }
        }

        // If no active job, return the most recent job (including completed/failed)
        // This ensures frontend can see the final status
        let mut most_recent: Option<&IndexingJob> = None;
        for job in jobs.values() {
            if job.project_id == project_id {
                match most_recent {
                    None => most_recent = Some(job),
                    Some(current) => {
                        if job.created_at > current.created_at {
                            most_recent = Some(job);
                        }
                    }
                }
            }
        }

        if let Some(job) = most_recent {
            return Ok(Some(job.clone()));
        }

        // Fall back to Redis for jobs that have been removed from memory cache
        self.load_most_recent_job_for_project(project_id).await
    }

    /// Load the most recent job for a project from Redis
    async fn load_most_recent_job_for_project(&self, project_id: &str) -> Result<Option<IndexingJob>, AppError> {
        let mut conn = self.redis_client.get_multiplexed_async_connection().await
            .map_err(|e| AppError::Database(format!("Redis connection failed: {}", e)))?;

        // Get all job keys and find matching project
        // Note: In production, you'd want a more efficient index structure
        let pattern = format!("{}*", JOB_DATA_PREFIX);
        let keys: Vec<String> = redis::cmd("KEYS")
            .arg(&pattern)
            .query_async(&mut conn)
            .await
            .map_err(|e| AppError::Database(format!("Redis KEYS failed: {}", e)))?;

        let mut most_recent: Option<IndexingJob> = None;

        for key in keys {
            let data: Option<String> = conn.get(&key).await
                .map_err(|e| AppError::Database(format!("Redis GET failed: {}", e)))?;

            if let Some(json) = data {
                if let Ok(job) = serde_json::from_str::<IndexingJob>(&json) {
                    if job.project_id == project_id {
                        match &most_recent {
                            None => most_recent = Some(job),
                            Some(current) => {
                                if job.created_at > current.created_at {
                                    most_recent = Some(job);
                                }
                            }
                        }
                    }
                }
            }
        }

        Ok(most_recent)
    }

    /// Check if project has an active indexing job
    pub async fn has_active_job(&self, project_id: &str) -> Result<bool, AppError> {
        let jobs = self.active_jobs.read().await;
        Ok(jobs.values().any(|j| j.project_id == project_id && !j.stage.is_terminal()))
    }

    /// Dequeue the next job to process
    pub async fn dequeue_job(&self) -> Result<Option<IndexingJob>, AppError> {
        let mut conn = self.redis_client.get_multiplexed_async_connection().await
            .map_err(|e| AppError::Database(format!("Redis connection failed: {}", e)))?;

        // Pop from queue (LPOP for FIFO)
        let job_id: Option<String> = conn.lpop(JOB_QUEUE_KEY, None).await
            .map_err(|e| AppError::Database(format!("Redis LPOP failed: {}", e)))?;

        match job_id {
            Some(id) => self.get_job(&id).await,
            None => Ok(None),
        }
    }

    /// Update job stage
    pub async fn update_stage(
        &self,
        job_id: &str,
        stage: IndexingStage,
    ) -> Result<(), AppError> {
        let mut jobs = self.active_jobs.write().await;

        if let Some(job) = jobs.get_mut(job_id) {
            let old_stage = job.stage;
            job.stage = stage;
            job.progress = StageProgress::default();

            if stage == IndexingStage::Running && job.started_at.is_none() {
                job.started_at = Some(Utc::now());
            }

            if stage.is_terminal() {
                job.completed_at = Some(Utc::now());
            }

            // Save to Redis
            let job_clone = job.clone();
            drop(jobs);
            self.save_job(&job_clone).await?;

            log::info!("Job {} stage changed: {} -> {}", job_id, old_stage, stage);
        }

        Ok(())
    }

    /// Update job progress
    pub async fn update_progress(
        &self,
        job_id: &str,
        current: usize,
        total: usize,
        message: Option<&str>,
    ) -> Result<(), AppError> {
        let mut jobs = self.active_jobs.write().await;

        if let Some(job) = jobs.get_mut(job_id) {
            job.progress = StageProgress::new(current, total);
            if let Some(msg) = message {
                job.progress.message = Some(msg.to_string());
            }

            // Save to Redis periodically (every 10% progress)
            let should_save = (current % (total / 10).max(1)) == 0;
            if should_save {
                let job_clone = job.clone();
                drop(jobs);
                self.save_job(&job_clone).await?;
            }
        }

        Ok(())
    }

    /// Update job statistics
    pub async fn update_stats(
        &self,
        job_id: &str,
        stats: IndexingStats,
    ) -> Result<(), AppError> {
        let mut jobs = self.active_jobs.write().await;

        if let Some(job) = jobs.get_mut(job_id) {
            job.stats = stats;
            let job_clone = job.clone();
            drop(jobs);
            self.save_job(&job_clone).await?;
        }

        Ok(())
    }

    /// Mark job as failed
    pub async fn fail_job(
        &self,
        job_id: &str,
        error: &str,
    ) -> Result<(), AppError> {
        let mut jobs = self.active_jobs.write().await;

        if let Some(job) = jobs.get_mut(job_id) {
            job.stage = IndexingStage::Failed;
            job.error = Some(error.to_string());
            job.completed_at = Some(Utc::now());

            let job_clone = job.clone();
            drop(jobs);
            self.save_job(&job_clone).await?;

            // Remove from active jobs set
            self.remove_from_active(&job_clone.id).await?;

            log::error!("Job {} failed: {}", job_id, error);
        }

        Ok(())
    }

    /// Mark job as completed
    pub async fn complete_job(&self, job_id: &str) -> Result<(), AppError> {
        self.update_stage(job_id, IndexingStage::Completed).await?;
        self.remove_from_active(job_id).await?;

        // Remove from in-memory cache after a delay
        let jobs = self.active_jobs.clone();
        let job_id = job_id.to_string();
        tokio::spawn(async move {
            tokio::time::sleep(std::time::Duration::from_secs(60)).await;
            jobs.write().await.remove(&job_id);
        });

        Ok(())
    }

    /// Cancel a job
    pub async fn cancel_job(&self, job_id: &str) -> Result<(), AppError> {
        self.fail_job(job_id, "Job cancelled by user").await
    }

    /// Estimate cost for indexing a project
    pub fn estimate_cost(&self, file_count: usize, config: &IndexingJobConfig) -> CostEstimate {
        // Rough estimates based on typical code patterns
        let avg_entities_per_file = 5; // classes, functions, methods per file
        let estimated_entities = file_count * avg_entities_per_file;

        let cost_per_1k = 0.02; // $0.02 per 1K entities (Gemini Flash pricing)
        let estimated_cost = if config.enable_enrichment {
            (estimated_entities as f64 / 1000.0) * cost_per_1k
        } else {
            0.0
        };

        // Time estimates
        let parsing_time = (file_count as f64 / 100.0).ceil() as u64; // ~100 files/sec
        let enrichment_time = if config.enable_enrichment {
            (estimated_entities as f64 / 10.0).ceil() as u64 // ~10 entities/sec with batching
        } else {
            0
        };
        let embedding_time = if config.enable_embedding {
            (estimated_entities as f64 / 100.0).ceil() as u64 // ~100 embeddings/sec
        } else {
            0
        };

        CostEstimate {
            estimated_entities,
            estimated_cost,
            estimated_time_seconds: parsing_time + enrichment_time + embedding_time + 10, // +10 for overhead
            cost_per_1k_entities: cost_per_1k,
        }
    }

    // =========================================================================
    // Private Helper Methods
    // =========================================================================

    /// Save job to Redis
    async fn save_job(&self, job: &IndexingJob) -> Result<(), AppError> {
        let mut conn = self.redis_client.get_multiplexed_async_connection().await
            .map_err(|e| AppError::Database(format!("Redis connection failed: {}", e)))?;

        let key = format!("{}{}", JOB_DATA_PREFIX, job.id);
        let data = serde_json::to_string(job)
            .map_err(|e| AppError::Internal(format!("Failed to serialize job: {}", e)))?;

        // Set with TTL for completed jobs
        if job.stage.is_terminal() {
            conn.set_ex(&key, &data, JOB_TTL_SECONDS as u64).await
                .map_err(|e| AppError::Database(format!("Redis SET failed: {}", e)))?;
        } else {
            conn.set(&key, &data).await
                .map_err(|e| AppError::Database(format!("Redis SET failed: {}", e)))?;
        }

        Ok(())
    }

    /// Load job from Redis
    async fn load_job(&self, job_id: &str) -> Result<Option<IndexingJob>, AppError> {
        let mut conn = self.redis_client.get_multiplexed_async_connection().await
            .map_err(|e| AppError::Database(format!("Redis connection failed: {}", e)))?;

        let key = format!("{}{}", JOB_DATA_PREFIX, job_id);
        let data: Option<String> = conn.get(&key).await
            .map_err(|e| AppError::Database(format!("Redis GET failed: {}", e)))?;

        match data {
            Some(json) => {
                let job: IndexingJob = serde_json::from_str(&json)
                    .map_err(|e| AppError::Internal(format!("Failed to deserialize job: {}", e)))?;
                Ok(Some(job))
            }
            None => Ok(None),
        }
    }

    /// Add job to queue
    async fn enqueue_job(&self, job_id: &str) -> Result<(), AppError> {
        let mut conn = self.redis_client.get_multiplexed_async_connection().await
            .map_err(|e| AppError::Database(format!("Redis connection failed: {}", e)))?;

        // Add to queue (RPUSH for FIFO)
        conn.rpush(JOB_QUEUE_KEY, job_id).await
            .map_err(|e| AppError::Database(format!("Redis RPUSH failed: {}", e)))?;

        // Add to active jobs set
        conn.sadd(ACTIVE_JOBS_KEY, job_id).await
            .map_err(|e| AppError::Database(format!("Redis SADD failed: {}", e)))?;

        Ok(())
    }

    /// Remove job from active set
    async fn remove_from_active(&self, job_id: &str) -> Result<(), AppError> {
        let mut conn = self.redis_client.get_multiplexed_async_connection().await
            .map_err(|e| AppError::Database(format!("Redis connection failed: {}", e)))?;

        conn.srem(ACTIVE_JOBS_KEY, job_id).await
            .map_err(|e| AppError::Database(format!("Redis SREM failed: {}", e)))?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_indexing_stage_progression() {
        assert_eq!(IndexingStage::Queued.next(), Some(IndexingStage::Running));
        assert_eq!(IndexingStage::Running.next(), Some(IndexingStage::Parsing));
        assert_eq!(IndexingStage::Parsing.next(), Some(IndexingStage::DynamicNodes));
        assert_eq!(IndexingStage::DynamicNodes.next(), Some(IndexingStage::Enriching));
        assert_eq!(IndexingStage::Enriching.next(), Some(IndexingStage::Embedding));
        assert_eq!(IndexingStage::Embedding.next(), Some(IndexingStage::Finalizing));
        assert_eq!(IndexingStage::Finalizing.next(), Some(IndexingStage::Completed));
        assert_eq!(IndexingStage::Completed.next(), None);
        assert_eq!(IndexingStage::Failed.next(), None);
    }

    #[test]
    fn test_indexing_stage_terminal() {
        assert!(!IndexingStage::Queued.is_terminal());
        assert!(!IndexingStage::Running.is_terminal());
        assert!(!IndexingStage::Parsing.is_terminal());
        assert!(!IndexingStage::DynamicNodes.is_terminal());
        assert!(IndexingStage::Completed.is_terminal());
        assert!(IndexingStage::Failed.is_terminal());
    }

    #[test]
    fn test_stage_progress() {
        let progress = StageProgress::new(50, 100);
        assert_eq!(progress.current, 50);
        assert_eq!(progress.total, 100);
        assert_eq!(progress.percentage, 50.0);

        let progress_with_msg = progress.with_message("Processing files");
        assert_eq!(progress_with_msg.message, Some("Processing files".to_string()));
    }

    #[test]
    fn test_indexing_job_creation() {
        let config = IndexingJobConfig::default();
        let job = IndexingJob::new("project-123", "user-456", config);

        assert!(!job.id.is_empty());
        assert_eq!(job.project_id, "project-123");
        assert_eq!(job.user_id, "user-456");
        assert_eq!(job.stage, IndexingStage::Queued);
        assert!(job.started_at.is_none());
        assert!(job.completed_at.is_none());
    }

    #[test]
    fn test_overall_progress_calculation() {
        let config = IndexingJobConfig::default();
        let mut job = IndexingJob::new("project-123", "user-456", config);

        job.stage = IndexingStage::Queued;
        assert_eq!(job.overall_progress(), 0.0);

        job.stage = IndexingStage::Parsing;
        job.progress = StageProgress::new(50, 100);
        let progress = job.overall_progress();
        assert!(progress > 10.0 && progress < 40.0);

        job.stage = IndexingStage::Completed;
        assert_eq!(job.overall_progress(), 100.0);
    }

    #[test]
    fn test_cost_estimation() {
        let redis_url = "redis://localhost:6379";
        let client = RedisClient::open(redis_url).unwrap();
        let service = IndexingJobService::new(client);

        let config = IndexingJobConfig::default();
        let estimate = service.estimate_cost(1000, &config);

        assert_eq!(estimate.estimated_entities, 5000); // 1000 files * 5 entities
        assert!(estimate.estimated_cost > 0.0);
        assert!(estimate.estimated_time_seconds > 0);
    }

    #[test]
    fn test_cost_estimation_no_enrichment() {
        let redis_url = "redis://localhost:6379";
        let client = RedisClient::open(redis_url).unwrap();
        let service = IndexingJobService::new(client);

        let config = IndexingJobConfig {
            enable_enrichment: false,
            ..Default::default()
        };
        let estimate = service.estimate_cost(1000, &config);

        assert_eq!(estimate.estimated_cost, 0.0); // No enrichment = no cost
    }

    #[test]
    fn test_job_config_default() {
        let config = IndexingJobConfig::default();
        // Enrichment and embedding are OFF by default
        assert!(!config.enable_enrichment);
        assert!(!config.enable_embedding);
        assert_eq!(config.max_enrichment_cost, Some(100.0));
        assert_eq!(config.enrichment_batch_size, 20); // Increased for better throughput
        assert_eq!(config.enrichment_concurrency, 15); // Default concurrency
        assert!(config.skip_trivial_accessors); // Skip getters/setters by default
    }
}
