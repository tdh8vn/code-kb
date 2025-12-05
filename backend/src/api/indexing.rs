//! Indexing API endpoints (P3-010 to P3-015)
//!
//! This module provides HTTP endpoints for code indexing operations.
//!
//! # Endpoints
//!
//! - POST /api/projects/{id}/index - Start indexing job
//! - GET /api/projects/{id}/index/status - Get indexing job status
//! - POST /api/projects/{id}/index/cancel - Cancel indexing job
//! - GET /api/projects/{id}/index/estimate - Get cost estimate

use actix_web::{web, HttpResponse, Responder};
use serde::{Deserialize, Serialize};

use crate::error::AppError;
use crate::models::ProjectStatus;
use crate::services::{
    ProjectService, IndexingJobService, IndexingJobConfig,
    IndexingJob, IndexingStage, CostEstimate, StorageService,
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
    /// Maximum cost limit for enrichment in USD (default: 100.0)
    #[serde(default = "default_max_cost")]
    pub max_enrichment_cost: Option<f64>,
    /// Batch size for enrichment (default: 5)
    #[serde(default = "default_batch_size")]
    pub enrichment_batch_size: usize,
    /// Embedding model to use (optional)
    pub embedding_model: Option<String>,
}

fn default_true() -> bool { true }
fn default_max_cost() -> Option<f64> { Some(100.0) }
fn default_batch_size() -> usize { 5 }

impl Default for StartIndexingRequest {
    fn default() -> Self {
        Self {
            enable_enrichment: true,
            enable_embedding: true,
            max_enrichment_cost: Some(100.0),
            enrichment_batch_size: 5,
            embedding_model: None,
        }
    }
}

impl From<StartIndexingRequest> for IndexingJobConfig {
    fn from(req: StartIndexingRequest) -> Self {
        IndexingJobConfig {
            enable_enrichment: req.enable_enrichment,
            enable_embedding: req.enable_embedding,
            max_enrichment_cost: req.max_enrichment_cost,
            enrichment_batch_size: req.enrichment_batch_size,
            embedding_model: req.embedding_model,
        }
    }
}

/// Indexing job response
#[derive(Debug, Serialize)]
pub struct IndexingJobResponse {
    pub job_id: String,
    pub project_id: String,
    pub stage: IndexingStage,
    pub progress: f64,
    pub stats: JobStatsResponse,
    pub cost_estimate: CostEstimate,
    pub error: Option<String>,
    pub created_at: String,
    pub started_at: Option<String>,
    pub completed_at: Option<String>,
}

impl From<IndexingJob> for IndexingJobResponse {
    fn from(job: IndexingJob) -> Self {
        // Calculate progress before moving any fields
        let progress = job.overall_progress();
        let created_at = job.created_at.to_rfc3339();
        let started_at = job.started_at.map(|t| t.to_rfc3339());
        let completed_at = job.completed_at.map(|t| t.to_rfc3339());

        Self {
            job_id: job.id,
            project_id: job.project_id,
            stage: job.stage,
            progress,
            stats: JobStatsResponse {
                files_scanned: job.stats.files_scanned,
                classes_found: job.stats.classes_found,
                functions_found: job.stats.functions_found,
                methods_found: job.stats.methods_found,
                relationships_created: job.stats.relationships_created,
                entities_enriched: job.stats.entities_enriched,
                embeddings_generated: job.stats.embeddings_generated,
                enrichment_cost_spent: job.stats.enrichment_cost_spent,
            },
            cost_estimate: job.cost_estimate,
            error: job.error,
            created_at,
            started_at,
            completed_at,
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

/// Cost estimate response
#[derive(Debug, Serialize)]
pub struct CostEstimateResponse {
    pub project_id: String,
    pub file_count: usize,
    pub estimated_entities: usize,
    pub estimated_cost: f64,
    pub estimated_time_seconds: u64,
    pub cost_per_1k_entities: f64,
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

    // Check project status - must be Uploaded
    match project.status {
        ProjectStatus::Uploaded => {}
        ProjectStatus::Indexing => {
            return Err(AppError::BadRequest(
                "Project is already being indexed".to_string()
            ));
        }
        _ => {
            return Err(AppError::BadRequest(format!(
                "Cannot index project in '{}' status. Project must have source code uploaded.",
                format!("{:?}", project.status).to_lowercase()
            )));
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

    Ok(HttpResponse::Accepted().json(IndexingJobResponse::from(job)))
}

/// GET /api/projects/{id}/index/status
///
/// Get the current indexing job status for a project.
///
/// Response: 200 OK with IndexingJobResponse, or 404 if no job found
pub async fn get_indexing_status(
    project_service: web::Data<ProjectService>,
    job_service: web::Data<IndexingJobService>,
    user_id: web::ReqData<String>,
    path: web::Path<String>,
) -> Result<impl Responder, AppError> {
    let project_id = path.into_inner();

    // Validate project exists and user owns it
    let _ = project_service.get_project(&user_id, &project_id).await?;

    // Get job status
    match job_service.get_project_job_status(&project_id).await? {
        Some(job) => Ok(HttpResponse::Ok().json(IndexingJobResponse::from(job))),
        None => Err(AppError::NotFound(
            "No indexing job found for project".to_string()
        )),
    }
}

/// GET /api/projects/{id}/index/job/{job_id}
///
/// Get a specific indexing job by ID.
///
/// Response: 200 OK with IndexingJobResponse, or 404 if not found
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
            Ok(HttpResponse::Ok().json(IndexingJobResponse::from(job)))
        }
        None => Err(AppError::NotFound("Job not found".to_string())),
    }
}

/// POST /api/projects/{id}/index/cancel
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

    Ok(HttpResponse::Ok().json(CostEstimateResponse {
        project_id,
        file_count,
        estimated_entities: estimate.estimated_entities,
        estimated_cost: estimate.estimated_cost,
        estimated_time_seconds: estimate.estimated_time_seconds,
        cost_per_1k_entities: estimate.cost_per_1k_entities,
    }))
}

/// Query parameters for cost estimate
#[derive(Debug, Deserialize)]
pub struct EstimateQuery {
    pub enable_enrichment: Option<bool>,
    pub enable_embedding: Option<bool>,
}

/// Configure indexing routes
///
/// Note: These routes should be added to the /api/projects scope.
pub fn configure_indexing(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/projects")
            .route("/{id}/index", web::post().to(start_indexing))
            .route("/{id}/index/status", web::get().to(get_indexing_status))
            .route("/{id}/index/job/{job_id}", web::get().to(get_indexing_job))
            .route("/{id}/index/cancel", web::post().to(cancel_indexing))
            .route("/{id}/index/estimate", web::get().to(get_cost_estimate)),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_start_indexing_request_default() {
        let req = StartIndexingRequest::default();
        assert!(req.enable_enrichment);
        assert!(req.enable_embedding);
        assert_eq!(req.max_enrichment_cost, Some(100.0));
        assert_eq!(req.enrichment_batch_size, 5);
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
            max_enrichment_cost: Some(25.0),
            enrichment_batch_size: 10,
            embedding_model: Some("custom-model".to_string()),
        };

        let config: IndexingJobConfig = req.into();
        assert!(!config.enable_enrichment);
        assert!(config.enable_embedding);
        assert_eq!(config.max_enrichment_cost, Some(25.0));
        assert_eq!(config.enrichment_batch_size, 10);
        assert_eq!(config.embedding_model, Some("custom-model".to_string()));
    }

    #[test]
    fn test_cost_estimate_response_serialization() {
        let response = CostEstimateResponse {
            project_id: "project-123".to_string(),
            file_count: 1000,
            estimated_entities: 5000,
            estimated_cost: 0.10,
            estimated_time_seconds: 120,
            cost_per_1k_entities: 0.02,
        };

        let json = serde_json::to_string(&response).unwrap();
        assert!(json.contains("\"file_count\":1000"));
        assert!(json.contains("\"estimated_entities\":5000"));
    }
}
