//! Selective Enrichment API endpoints
//!
//! This module provides HTTP endpoints for selective enrichment operations:
//! - POST /api/projects/{id}/enrichment/run-classification-template/{template_id} - Run classification template
//! - POST /api/projects/{id}/enrichment/run-enrichment-rule/{rule_id} - Run enrichment rule
//! - POST /api/projects/{id}/enrichment/run-all - Re-run all enrichment
//! - POST /api/projects/{id}/enrichment/preview - Preview affected entities
//! - GET /api/projects/{id}/enrichment/selective-jobs - List selective jobs
//! - GET /api/projects/{id}/enrichment/selective-jobs/{job_id} - Get job status
//! - POST /api/projects/{id}/enrichment/selective-jobs/{job_id}/cancel - Cancel job

use actix_web::{web, HttpResponse, Responder};
use serde::Deserialize;

use crate::error::AppError;
use crate::models::{
    SelectiveJobType, CreateSelectiveJobRequest, EntityFilter,
    RunClassificationTemplateRequest, RunEnrichmentRuleRequest, RunAllEnrichmentRequest,
    PreviewEnrichmentRequest,
};
use crate::services::{SelectiveEnrichmentService, ProjectService};

// ============================================================================
// PATH PARAMETERS
// ============================================================================

/// Path parameters for project-only operations
#[derive(Debug, Deserialize)]
pub struct ProjectPath {
    /// Project ID (maps to {id} in route)
    #[serde(rename = "id")]
    pub project_id: String,
}

/// Path parameters for classification template operations
#[derive(Debug, Deserialize)]
pub struct ClassificationTemplatePath {
    /// Project ID
    #[serde(rename = "id")]
    pub project_id: String,
    /// Template ID
    pub template_id: String,
}

/// Path parameters for enrichment rule operations
#[derive(Debug, Deserialize)]
pub struct EnrichmentRulePath {
    /// Project ID
    #[serde(rename = "id")]
    pub project_id: String,
    /// Rule ID
    pub rule_id: String,
}

/// Path parameters for job operations
#[derive(Debug, Deserialize)]
pub struct SelectiveJobPath {
    /// Project ID
    #[serde(rename = "id")]
    pub project_id: String,
    /// Job ID
    pub job_id: String,
}

// Note: Response format matches other APIs (no wrapper, direct data)

// ============================================================================
// RUN CLASSIFICATION TEMPLATE
// ============================================================================

/// POST /api/projects/{id}/enrichment/run-classification-template/{template_id}
///
/// Run a specific classification template on matching entities.
pub async fn run_classification_template(
    path: web::Path<ClassificationTemplatePath>,
    body: web::Json<RunClassificationTemplateRequest>,
    service: web::Data<SelectiveEnrichmentService>,
    project_service: web::Data<ProjectService>,
) -> Result<impl Responder, AppError> {
    // Verify project exists and is enriched
    let project = project_service.get_project_internal(&path.project_id).await?;
    verify_project_status(&project.status)?;

    let request = CreateSelectiveJobRequest {
        project_id: path.project_id.clone(),
        job_type: SelectiveJobType::ClassificationTemplate,
        template_id: Some(path.template_id.clone()),
        rule_id: None,
        filter: body.filter.clone(),
        force_override: body.force_override,
        dry_run: body.dry_run,
        include_classification: true,
        include_enrichment: false,
    };

    let job = service.create_job(request).await?;

    // If not dry run, start execution in background
    if !body.dry_run {
        let service_clone = service.get_ref().clone();
        let job_id = job.id.clone();
        tokio::spawn(async move {
            if let Err(e) = service_clone.execute_job(&job_id).await {
                log::error!("Failed to execute selective job {}: {}", job_id, e);
            }
        });
    }

    Ok(HttpResponse::Accepted().json(serde_json::json!({
        "job": job
    })))
}

// ============================================================================
// RUN ENRICHMENT RULE
// ============================================================================

/// POST /api/projects/{id}/enrichment/run-enrichment-rule/{rule_id}
///
/// Run a specific enrichment rule on matching entities.
pub async fn run_enrichment_rule(
    path: web::Path<EnrichmentRulePath>,
    body: web::Json<RunEnrichmentRuleRequest>,
    service: web::Data<SelectiveEnrichmentService>,
    project_service: web::Data<ProjectService>,
) -> Result<impl Responder, AppError> {
    // Verify project exists and is enriched
    let project = project_service.get_project_internal(&path.project_id).await?;
    verify_project_status(&project.status)?;

    let request = CreateSelectiveJobRequest {
        project_id: path.project_id.clone(),
        job_type: SelectiveJobType::EnrichmentRule,
        template_id: None,
        rule_id: Some(path.rule_id.clone()),
        filter: body.filter.clone(),
        force_override: body.force_override,
        dry_run: body.dry_run,
        include_classification: false,
        include_enrichment: true,
    };

    let job = service.create_job(request).await?;

    // If not dry run, start execution in background
    if !body.dry_run {
        let service_clone = service.get_ref().clone();
        let job_id = job.id.clone();
        tokio::spawn(async move {
            if let Err(e) = service_clone.execute_job(&job_id).await {
                log::error!("Failed to execute selective job {}: {}", job_id, e);
            }
        });
    }

    Ok(HttpResponse::Accepted().json(serde_json::json!({
        "job": job
    })))
}

// ============================================================================
// RUN ALL ENRICHMENT
// ============================================================================

/// POST /api/projects/{id}/enrichment/run-all
///
/// Re-run all enrichment (classification + enrichment) on matching entities.
pub async fn run_all_enrichment(
    path: web::Path<ProjectPath>,
    body: web::Json<RunAllEnrichmentRequest>,
    service: web::Data<SelectiveEnrichmentService>,
    project_service: web::Data<ProjectService>,
) -> Result<impl Responder, AppError> {
    // Verify project exists and is enriched
    let project = project_service.get_project_internal(&path.project_id).await?;
    verify_project_status(&project.status)?;

    let request = CreateSelectiveJobRequest {
        project_id: path.project_id.clone(),
        job_type: SelectiveJobType::All,
        template_id: None,
        rule_id: None,
        filter: body.filter.clone(),
        force_override: body.force_override,
        dry_run: body.dry_run,
        include_classification: body.include_classification,
        include_enrichment: body.include_enrichment,
    };

    let job = service.create_job(request).await?;

    // If not dry run, start execution in background
    if !body.dry_run {
        let service_clone = service.get_ref().clone();
        let job_id = job.id.clone();
        tokio::spawn(async move {
            if let Err(e) = service_clone.execute_job(&job_id).await {
                log::error!("Failed to execute selective job {}: {}", job_id, e);
            }
        });
    }

    Ok(HttpResponse::Accepted().json(serde_json::json!({
        "job": job
    })))
}

// ============================================================================
// PREVIEW
// ============================================================================

/// Preview request body for API
#[derive(Debug, Deserialize)]
pub struct PreviewRequestBody {
    /// Type of job to preview
    pub job_type: SelectiveJobType,
    /// Template ID (for classification_template type)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template_id: Option<String>,
    /// Rule ID (for enrichment_rule type)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rule_id: Option<String>,
    /// Filter criteria for entities
    #[serde(default)]
    pub filter: EntityFilter,
    /// Include already processed entities in count
    #[serde(default)]
    pub force_override: bool,
}

/// POST /api/projects/{id}/enrichment/preview
///
/// Preview affected entities without executing.
pub async fn preview_enrichment(
    path: web::Path<ProjectPath>,
    body: web::Json<PreviewRequestBody>,
    service: web::Data<SelectiveEnrichmentService>,
    project_service: web::Data<ProjectService>,
) -> Result<impl Responder, AppError> {
    // Verify project exists
    project_service.get_project_internal(&path.project_id).await?;

    let request = PreviewEnrichmentRequest {
        job_type: body.job_type,
        project_id: Some(path.project_id.clone()),
        template_id: body.template_id.clone(),
        rule_id: body.rule_id.clone(),
        filter: body.filter.clone(),
        force_override: body.force_override,
    };

    let preview = service.preview_affected_entities(&request).await?;

    Ok(HttpResponse::Ok().json(preview))
}

// ============================================================================
// LIST JOBS
// ============================================================================

/// GET /api/projects/{id}/enrichment/selective-jobs
///
/// List all selective enrichment jobs for a project.
pub async fn list_selective_jobs(
    path: web::Path<ProjectPath>,
    service: web::Data<SelectiveEnrichmentService>,
    project_service: web::Data<ProjectService>,
) -> Result<impl Responder, AppError> {
    // Verify project exists
    project_service.get_project_internal(&path.project_id).await?;

    let jobs = service.list_jobs(&path.project_id).await?;

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "jobs": jobs,
        "count": jobs.len()
    })))
}

// ============================================================================
// GET JOB STATUS
// ============================================================================

/// GET /api/projects/{id}/enrichment/selective-jobs/{job_id}
///
/// Get status of a specific selective enrichment job.
pub async fn get_selective_job(
    path: web::Path<SelectiveJobPath>,
    service: web::Data<SelectiveEnrichmentService>,
    project_service: web::Data<ProjectService>,
) -> Result<impl Responder, AppError> {
    // Verify project exists
    project_service.get_project_internal(&path.project_id).await?;

    let job = service.get_job(&path.job_id).await?;

    // Verify job belongs to project
    if job.project_id != path.project_id {
        return Err(AppError::NotFound("Job not found".to_string()));
    }

    // Return job directly without wrapper for easier client access
    Ok(HttpResponse::Ok().json(job))
}

// ============================================================================
// CANCEL JOB
// ============================================================================

/// POST /api/projects/{id}/enrichment/selective-jobs/{job_id}/cancel
///
/// Cancel a running or pending selective enrichment job.
pub async fn cancel_selective_job(
    path: web::Path<SelectiveJobPath>,
    service: web::Data<SelectiveEnrichmentService>,
    project_service: web::Data<ProjectService>,
) -> Result<impl Responder, AppError> {
    // Verify project exists
    project_service.get_project_internal(&path.project_id).await?;

    // Verify job belongs to project
    let job = service.get_job(&path.job_id).await?;
    if job.project_id != path.project_id {
        return Err(AppError::NotFound("Job not found".to_string()));
    }

    service.cancel_job(&path.job_id).await?;

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "message": "Job cancelled successfully"
    })))
}

// ============================================================================
// HELPERS
// ============================================================================

/// Verify project is in a valid status for selective enrichment
fn verify_project_status(status: &crate::models::ProjectStatus) -> Result<(), AppError> {
    use crate::models::ProjectStatus;

    match status {
        ProjectStatus::Enriched | ProjectStatus::Indexed => Ok(()),
        _ => Err(AppError::BadRequest(format!(
            "Project must be in 'indexed' or 'enriched' status for selective enrichment. Current status: {:?}",
            status
        ))),
    }
}

// ============================================================================
// ROUTE CONFIGURATION
// ============================================================================

/// Configure selective enrichment routes
pub fn configure_selective_enrichment_routes(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/projects/{id}/enrichment")
            // Run endpoints
            .route(
                "/run-classification-template/{template_id}",
                web::post().to(run_classification_template),
            )
            .route(
                "/run-enrichment-rule/{rule_id}",
                web::post().to(run_enrichment_rule),
            )
            .route("/run-all", web::post().to(run_all_enrichment))
            // Preview endpoint
            .route("/preview", web::post().to(preview_enrichment))
            // Job management endpoints
            .route("/selective-jobs", web::get().to(list_selective_jobs))
            .route("/selective-jobs/{job_id}", web::get().to(get_selective_job))
            .route(
                "/selective-jobs/{job_id}/cancel",
                web::post().to(cancel_selective_job),
            ),
    );
}
