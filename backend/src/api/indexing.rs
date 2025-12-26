//! Indexing API endpoints (P3-010 to P3-015)
//!
//! This module provides HTTP endpoints for code indexing operations.
//!
//! # Endpoints
//!
//! - POST /api/projects/{id}/index - Start indexing job
//! - GET /api/projects/{id}/indexing/status - Get indexing job status
//! - POST /api/projects/{id}/indexing/cancel - Cancel indexing job
//! - GET /api/projects/{id}/index/estimate - Get cost estimate

use actix_web::{web, HttpResponse, Responder};
use serde::{Deserialize, Serialize};

use crate::error::AppError;
use crate::models::ProjectStatus;
use crate::services::{
    ProjectService, IndexingJobService, IndexingJobConfig,
    IndexingJob, IndexingStage, CostEstimate, StorageService,
    DynamicNodeTypeService,
};

/// Start indexing request
#[derive(Debug, Deserialize)]
pub struct StartIndexingRequest {
    /// Enable LLM enrichment (default: true)
    #[serde(default = "default_true")]
    pub enable_enrichment: bool,
    /// Enable embedding generation (default: true)
    #[serde(default = "default_true")]
    pub enable_embedding: bool,
    /// Enable dynamic node processing (P9-033, default: true)
    #[serde(default = "default_true")]
    pub enable_dynamic_nodes: bool,
    /// Maximum cost limit for enrichment in USD (default: 100.0)
    #[serde(default = "default_max_cost")]
    pub max_enrichment_cost: Option<f64>,
    /// Batch size for enrichment (default: 20)
    #[serde(default = "default_batch_size")]
    pub enrichment_batch_size: usize,
    /// Concurrency level for parallel LLM calls (default: 15)
    #[serde(default = "default_concurrency")]
    pub enrichment_concurrency: usize,
    /// Skip trivial accessors (getters/setters) - auto-enrich without LLM (default: true)
    #[serde(default = "default_true")]
    pub skip_trivial_accessors: bool,
    /// Embedding model to use (optional)
    pub embedding_model: Option<String>,
    /// Incremental indexing - only process files not yet indexed or that had errors (default: false)
    #[serde(default)]
    pub incremental: bool,
}

fn default_true() -> bool { true }
fn default_max_cost() -> Option<f64> { Some(100.0) }
fn default_batch_size() -> usize { 20 }
fn default_concurrency() -> usize { 15 }

impl Default for StartIndexingRequest {
    fn default() -> Self {
        Self {
            // Enrichment and embedding are OFF by default
            // User must explicitly enable them or use separate API endpoints
            enable_enrichment: false,
            enable_embedding: false,
            enable_dynamic_nodes: true,
            max_enrichment_cost: Some(100.0),
            enrichment_batch_size: 20,
            enrichment_concurrency: 15,
            skip_trivial_accessors: true,
            embedding_model: None,
            incremental: false,
        }
    }
}

impl From<StartIndexingRequest> for IndexingJobConfig {
    fn from(req: StartIndexingRequest) -> Self {
        IndexingJobConfig {
            enable_enrichment: req.enable_enrichment,
            enable_embedding: req.enable_embedding,
            enable_dynamic_nodes: req.enable_dynamic_nodes,
            max_enrichment_cost: req.max_enrichment_cost,
            enrichment_batch_size: req.enrichment_batch_size,
            enrichment_concurrency: req.enrichment_concurrency,
            skip_trivial_accessors: req.skip_trivial_accessors,
            embedding_model: req.embedding_model,
            incremental: req.incremental,
            enrichment_only: false, // Always false for normal indexing
            enrichment_entity_types: Vec::new(), // Default to all types
        }
    }
}

/// Indexing job response matching frontend's IndexingJob interface
#[derive(Debug, Serialize)]
pub struct IndexingJobApiResponse {
    pub id: String,
    pub project_id: String,
    pub status: String,  // Maps from stage
    pub total_files: Option<usize>,
    pub processed_files: Option<usize>,
    pub total_entities: Option<usize>,
    pub processed_entities: Option<usize>,
    pub current_stage: Option<String>,
    pub error_message: Option<String>,
    pub started_at: Option<String>,
    pub completed_at: Option<String>,
    pub created_at: String,
    // Detailed progress fields (for real-time updates)
    /// Current file being processed (during parsing)
    pub current_file: Option<String>,
    /// Progress message
    pub progress_message: Option<String>,
    /// Progress percentage (0-100)
    pub progress_percentage: Option<f64>,
}

impl From<IndexingJob> for IndexingJobApiResponse {
    fn from(job: IndexingJob) -> Self {
        let created_at = job.created_at.to_rfc3339();
        let started_at = job.started_at.map(|t| t.to_rfc3339());
        let completed_at = job.completed_at.map(|t| t.to_rfc3339());

        // Map stage to status string matching frontend's IndexingJobStatus
        let status = match job.stage {
            IndexingStage::Queued => "queued",
            IndexingStage::Running => "running",
            IndexingStage::Parsing => "parsing",
            IndexingStage::DynamicNodes => "dynamic_nodes",
            IndexingStage::Enriching => "enriching",
            IndexingStage::Embedding => "embedding",
            IndexingStage::Finalizing => "finalizing",
            IndexingStage::Completed => "completed",
            IndexingStage::Failed => "failed",
        }.to_string();

        // Calculate progress based on stage
        // During parsing: use progress.current/total for file progress
        // After parsing: use stats for entity counts
        let (total_files, processed_files) = if job.progress.total > 0 {
            // Use live progress from StageProgress (updated during parsing)
            (Some(job.progress.total), Some(job.progress.current))
        } else if job.stats.files_scanned > 0 {
            // Fallback to stats after parsing is done
            (Some(job.stats.files_scanned), Some(job.stats.files_scanned))
        } else {
            // Use estimated entities / 5 as rough file count estimate before parsing starts
            let estimated_files = job.cost_estimate.estimated_entities / 5;
            (Some(estimated_files.max(1)), Some(0))
        };

        let total_entities = Some(job.cost_estimate.estimated_entities);
        let processed_entities = Some(
            job.stats.classes_found + job.stats.functions_found + job.stats.methods_found
        );

        // Extract detailed progress info
        let current_file = job.progress.message.clone();
        let progress_message = job.progress.message.clone();
        let progress_percentage = if job.progress.total > 0 {
            Some(job.progress.percentage)
        } else {
            None
        };

        Self {
            id: job.id,
            project_id: job.project_id,
            status,
            total_files,
            processed_files,
            total_entities,
            processed_entities,
            current_stage: Some(format!("{:?}", job.stage).to_lowercase()),
            error_message: job.error,
            started_at,
            completed_at,
            created_at,
            current_file,
            progress_message,
            progress_percentage,
        }
    }
}

/// Job statistics for response
#[derive(Debug, Serialize)]
pub struct JobStatsResponse {
    pub files_scanned: usize,
    pub classes_found: usize,
    pub functions_found: usize,
    pub methods_found: usize,
    pub relationships_created: usize,
    pub entities_enriched: usize,
    pub embeddings_generated: usize,
    pub enrichment_cost_spent: f64,
}

/// Cost estimate response matching frontend's CostEstimate interface
#[derive(Debug, Serialize)]
pub struct CostEstimateApiResponse {
    pub total_files: usize,
    pub total_lines: usize,  // Estimated
    pub estimated_entities: usize,
    pub estimated_llm_cost: f64,
    pub estimated_time_seconds: u64,
}

/// POST /api/projects/{id}/index
///
/// Start an indexing job for the project.
///
/// Request: JSON body with StartIndexingRequest (all fields optional)
///
/// Response: 202 Accepted with IndexingJobResponse
pub async fn start_indexing(
    project_service: web::Data<ProjectService>,
    job_service: web::Data<IndexingJobService>,
    storage_service: web::Data<StorageService>,
    user_id: web::ReqData<String>,
    path: web::Path<String>,
    body: web::Json<StartIndexingRequest>,
) -> Result<impl Responder, AppError> {
    let project_id = path.into_inner();

    // Validate project exists and user owns it
    let project = project_service.get_project(&user_id, &project_id).await?;

    // Check project status - allow indexing for projects with source code
    // Allowed: Uploaded, Indexed, Configured, Enriched (re-indexing after config changes)
    // Not allowed: Created (no source), Uploading (in progress), Indexing (already running), Enriching (in progress), Deleted
    match project.status {
        ProjectStatus::Uploaded | ProjectStatus::Indexed | ProjectStatus::Configured | ProjectStatus::Enriched => {}
        ProjectStatus::Indexing => {
            return Err(AppError::BadRequest(
                "Project is already being indexed".to_string()
            ));
        }
        ProjectStatus::Enriching => {
            return Err(AppError::BadRequest(
                "Project is currently being enriched. Please wait for enrichment to complete.".to_string()
            ));
        }
        ProjectStatus::Created => {
            return Err(AppError::BadRequest(
                "Project has no source code uploaded yet. Please upload source code first.".to_string()
            ));
        }
        ProjectStatus::Uploading => {
            return Err(AppError::BadRequest(
                "Source code is still being uploaded. Please wait for upload to complete.".to_string()
            ));
        }
        ProjectStatus::Deleted => {
            return Err(AppError::BadRequest(
                "Project has been deleted.".to_string()
            ));
        }
        ProjectStatus::Error => {
            return Err(AppError::BadRequest(
                "Project is in error state. Please resolve the error first.".to_string()
            ));
        }
    }

    // Check for existing active job
    if job_service.has_active_job(&project_id).await? {
        return Err(AppError::BadRequest(
            "Project already has an active indexing job".to_string()
        ));
    }

    // Get file count for cost estimation
    let files = storage_service.list_source_files(&project_id)?;
    let file_count = files.len();

    if file_count == 0 {
        return Err(AppError::BadRequest(
            "No source files found in project".to_string()
        ));
    }

    // Create job config
    let config: IndexingJobConfig = body.into_inner().into();

    // Create the job
    let job = job_service.create_job(&project_id, &user_id, config).await?;

    // Update project status to Indexing
    project_service
        .update_status(&project_id, ProjectStatus::Indexing)
        .await?;

    log::info!(
        "Started indexing job {} for project {} with {} files",
        job.id,
        project_id,
        file_count
    );

    // Wrap response to match frontend's IndexingJobResponse: { job: IndexingJob }
    Ok(HttpResponse::Accepted().json(serde_json::json!({
        "job": IndexingJobApiResponse::from(job)
    })))
}

/// GET /api/projects/{id}/indexing/status
///
/// Get the current indexing job status for a project.
///
/// Response: 200 OK with { job: IndexingJob | null }
pub async fn get_indexing_status(
    project_service: web::Data<ProjectService>,
    job_service: web::Data<IndexingJobService>,
    user_id: web::ReqData<String>,
    path: web::Path<String>,
) -> Result<impl Responder, AppError> {
    let project_id = path.into_inner();

    // Validate project exists and user owns it
    let _ = project_service.get_project(&user_id, &project_id).await?;

    // Get job status - return null if no job found (not 404)
    match job_service.get_project_job_status(&project_id).await? {
        Some(job) => Ok(HttpResponse::Ok().json(serde_json::json!({
            "job": IndexingJobApiResponse::from(job)
        }))),
        None => Ok(HttpResponse::Ok().json(serde_json::json!({
            "job": null
        }))),
    }
}

/// GET /api/projects/{id}/indexing/job/{job_id}
///
/// Get a specific indexing job by ID.
///
/// Response: 200 OK with { job: IndexingJob }, or 404 if not found
pub async fn get_indexing_job(
    project_service: web::Data<ProjectService>,
    job_service: web::Data<IndexingJobService>,
    user_id: web::ReqData<String>,
    path: web::Path<(String, String)>,
) -> Result<impl Responder, AppError> {
    let (project_id, job_id) = path.into_inner();

    // Validate project exists and user owns it
    let _ = project_service.get_project(&user_id, &project_id).await?;

    // Get specific job
    match job_service.get_job(&job_id).await? {
        Some(job) => {
            // Verify job belongs to this project
            if job.project_id != project_id {
                return Err(AppError::NotFound("Job not found".to_string()));
            }
            Ok(HttpResponse::Ok().json(serde_json::json!({
                "job": IndexingJobApiResponse::from(job)
            })))
        }
        None => Err(AppError::NotFound("Job not found".to_string())),
    }
}

/// POST /api/projects/{id}/indexing/cancel
///
/// Cancel the current indexing job for a project.
///
/// Response: 200 OK on success, 404 if no active job
pub async fn cancel_indexing(
    project_service: web::Data<ProjectService>,
    job_service: web::Data<IndexingJobService>,
    user_id: web::ReqData<String>,
    path: web::Path<String>,
) -> Result<impl Responder, AppError> {
    let project_id = path.into_inner();

    // Validate project exists and user owns it
    let _ = project_service.get_project(&user_id, &project_id).await?;

    // Get active job
    match job_service.get_project_job_status(&project_id).await? {
        Some(job) => {
            if job.stage.is_terminal() {
                return Err(AppError::BadRequest(
                    "Job has already completed".to_string()
                ));
            }

            job_service.cancel_job(&job.id).await?;

            // Reset project status
            project_service
                .update_status(&project_id, ProjectStatus::Uploaded)
                .await?;

            log::info!("Cancelled indexing job {} for project {}", job.id, project_id);

            Ok(HttpResponse::Ok().json(serde_json::json!({
                "success": true,
                "job_id": job.id,
                "message": "Indexing job cancelled"
            })))
        }
        None => Err(AppError::NotFound(
            "No active indexing job found for project".to_string()
        )),
    }
}

/// GET /api/projects/{id}/index/estimate
///
/// Get cost estimate for indexing a project.
///
/// Query parameters:
/// - enable_enrichment: bool (default: true)
/// - enable_embedding: bool (default: true)
///
/// Response: 200 OK with CostEstimateResponse
pub async fn get_cost_estimate(
    project_service: web::Data<ProjectService>,
    job_service: web::Data<IndexingJobService>,
    storage_service: web::Data<StorageService>,
    user_id: web::ReqData<String>,
    path: web::Path<String>,
    query: web::Query<EstimateQuery>,
) -> Result<impl Responder, AppError> {
    let project_id = path.into_inner();

    // Validate project exists and user owns it
    let _ = project_service.get_project(&user_id, &project_id).await?;

    // Get file count
    let files = storage_service.list_source_files(&project_id)?;
    let file_count = files.len();

    if file_count == 0 {
        return Err(AppError::BadRequest(
            "No source files found in project".to_string()
        ));
    }

    // Build config from query
    let config = IndexingJobConfig {
        enable_enrichment: query.enable_enrichment.unwrap_or(true),
        enable_embedding: query.enable_embedding.unwrap_or(true),
        ..Default::default()
    };

    // Calculate estimate
    let estimate = job_service.estimate_cost(file_count, &config);

    // Wrap response to match frontend's CostEstimateResponse: { estimate: CostEstimate }
    Ok(HttpResponse::Ok().json(serde_json::json!({
        "estimate": CostEstimateApiResponse {
            total_files: file_count,
            total_lines: file_count * 100, // Rough estimate: 100 lines per file
            estimated_entities: estimate.estimated_entities,
            estimated_llm_cost: estimate.estimated_cost,
            estimated_time_seconds: estimate.estimated_time_seconds,
        }
    })))
}

/// Query parameters for cost estimate
#[derive(Debug, Deserialize)]
pub struct EstimateQuery {
    pub enable_enrichment: Option<bool>,
    pub enable_embedding: Option<bool>,
}

/// GET /api/projects/{id}/index-plan
///
/// Get the index plan for a project (file tree with processor assignments).
/// Also includes Dynamic Node Type matching for non-code files.
///
/// Response: 200 OK with IndexPlan
pub async fn get_index_plan(
    project_service: web::Data<ProjectService>,
    storage_service: web::Data<StorageService>,
    dynamic_node_type_service: web::Data<DynamicNodeTypeService>,
    user_id: web::ReqData<String>,
    path: web::Path<String>,
) -> Result<impl Responder, AppError> {
    use crate::services::IndexPlanService;
    use crate::models::dynamic_node_type::ListDynamicNodeTypesQuery;

    let project_id = path.into_inner();

    // Validate project exists and user owns it
    let project = project_service.get_project(&user_id, &project_id).await?;

    // Check project status - must have source uploaded
    match project.status {
        ProjectStatus::Created => {
            return Err(AppError::BadRequest(
                "Project has no source code uploaded yet".to_string()
            ));
        }
        ProjectStatus::Uploading => {
            return Err(AppError::BadRequest(
                "Source code is still being uploaded".to_string()
            ));
        }
        ProjectStatus::Deleted => {
            return Err(AppError::NotFound(
                "Project has been deleted".to_string()
            ));
        }
        _ => {}
    }

    // Fetch Dynamic Node Types for this project (active only)
    let dynamic_types = dynamic_node_type_service
        .list(&project_id, ListDynamicNodeTypesQuery { is_active: Some(true), ..Default::default() })
        .await
        .unwrap_or_default();

    // Generate index plan with Dynamic Node Type matching
    let index_plan_service = IndexPlanService::new(storage_service.get_ref().clone());
    let plan = index_plan_service.generate_plan_with_dynamic_types(&project_id, &dynamic_types)?;

    Ok(HttpResponse::Ok().json(plan))
}

/// Configure indexing routes
///
/// Note: These routes are added directly (not as a scope) to avoid conflicts
/// with the /projects scope from configure_projects.
/// Routes are mapped to match frontend API calls:
/// - POST /projects/{id}/index - Start indexing
/// - GET /projects/{id}/indexing/status - Get status (note: /indexing/ not /index/)
/// - POST /projects/{id}/indexing/cancel - Cancel job (note: /indexing/ not /index/)
/// - GET /projects/{id}/index/estimate - Get cost estimate
pub fn configure_indexing(cfg: &mut web::ServiceConfig) {
    cfg.route("/projects/{id}/index", web::post().to(start_indexing))
       .route("/projects/{id}/indexing/status", web::get().to(get_indexing_status))
       .route("/projects/{id}/indexing/job/{job_id}", web::get().to(get_indexing_job))
       .route("/projects/{id}/indexing/cancel", web::post().to(cancel_indexing))
       .route("/projects/{id}/index/estimate", web::get().to(get_cost_estimate));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_start_indexing_request_default() {
        let req = StartIndexingRequest::default();
        // Enrichment and embedding are OFF by default
        assert!(!req.enable_enrichment);
        assert!(!req.enable_embedding);
        assert_eq!(req.max_enrichment_cost, Some(100.0));
        assert_eq!(req.enrichment_batch_size, 20); // Increased for better throughput
        assert_eq!(req.enrichment_concurrency, 15); // Default concurrency
        assert!(req.skip_trivial_accessors); // Skip getters/setters by default
    }

    #[test]
    fn test_start_indexing_request_deserialization() {
        let json = r#"{
            "enable_enrichment": false,
            "enable_embedding": true,
            "max_enrichment_cost": 50.0
        }"#;

        let req: StartIndexingRequest = serde_json::from_str(json).unwrap();
        assert!(!req.enable_enrichment);
        assert!(req.enable_embedding);
        assert_eq!(req.max_enrichment_cost, Some(50.0));
    }

    #[test]
    fn test_start_indexing_request_to_config() {
        let req = StartIndexingRequest {
            enable_enrichment: false,
            enable_embedding: true,
            enable_dynamic_nodes: true,
            max_enrichment_cost: Some(25.0),
            enrichment_batch_size: 10,
            enrichment_concurrency: 20,
            skip_trivial_accessors: false,
            embedding_model: Some("custom-model".to_string()),
            incremental: true,
        };

        let config: IndexingJobConfig = req.into();
        assert!(!config.enable_enrichment);
        assert!(config.enable_embedding);
        assert_eq!(config.max_enrichment_cost, Some(25.0));
        assert_eq!(config.enrichment_batch_size, 10);
        assert_eq!(config.enrichment_concurrency, 20);
        assert!(!config.skip_trivial_accessors);
        assert_eq!(config.embedding_model, Some("custom-model".to_string()));
        assert!(config.incremental);
    }

    #[test]
    fn test_cost_estimate_response_serialization() {
        let response = CostEstimateApiResponse {
            total_files: 1000,
            total_lines: 50000,
            estimated_entities: 5000,
            estimated_llm_cost: 0.10,
            estimated_time_seconds: 120,
        };

        let json = serde_json::to_string(&response).unwrap();
        assert!(json.contains("\"total_files\":1000"));
        assert!(json.contains("\"estimated_entities\":5000"));
    }
}
