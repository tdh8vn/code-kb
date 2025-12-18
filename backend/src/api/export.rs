//! Export Analysis API endpoints
//!
//! This module provides HTTP endpoints for exporting project analysis to Excel:
//! - POST /api/projects/{id}/export/analysis - Start analysis export job
//! - GET /api/projects/{id}/export/analysis/status/{job_id} - Get export job status
//! - GET /api/projects/{id}/export/analysis/download/{job_id} - Download export file

use actix_files::NamedFile;
use actix_web::{web, HttpResponse, Responder};

use crate::error::AppError;
use crate::models::export::{ExportAnalysisRequest, ExportJobResponse};
use crate::services::{ExportService, ProjectService};

/// POST /api/projects/{id}/export/analysis
///
/// Start an analysis export job. Returns immediately with a job_id.
/// The export is generated asynchronously in the background.
///
/// Request body:
/// ```json
/// {
///     "include_features": true,
///     "include_screens": true,
///     "include_batch_jobs": true,
///     "include_api_endpoints": true,
///     "include_database_tables": true,
///     "include_common_functions": true,
///     "include_common_classes": true,
///     "min_usage_count": 3
/// }
/// ```
///
/// Response:
/// ```json
/// {
///     "job_id": "uuid",
///     "status": "pending",
///     "message": "Export job started"
/// }
/// ```
pub async fn start_analysis_export(
    export_service: web::Data<ExportService>,
    project_service: web::Data<ProjectService>,
    user_id: web::ReqData<String>,
    path: web::Path<String>,
    body: web::Json<ExportAnalysisRequest>,
) -> Result<impl Responder, AppError> {
    let project_id = path.into_inner();
    let user_id = user_id.into_inner();

    // Verify project access
    let _ = project_service.get_project(&user_id, &project_id).await?;

    // Start export job
    let job_id = export_service
        .start_analysis_export(&project_id, body.into_inner())
        .await?;

    Ok(HttpResponse::Accepted().json(ExportJobResponse {
        job_id,
        status: "pending".to_string(),
        message: "Export job started".to_string(),
    }))
}

/// GET /api/projects/{id}/export/analysis/status/{job_id}
///
/// Get the status of an export job.
///
/// Response:
/// ```json
/// {
///     "job_id": "uuid",
///     "status": "processing",
///     "progress": 50,
///     "message": "Analyzing screens...",
///     "error": null,
///     "download_url": null
/// }
/// ```
pub async fn get_export_status(
    export_service: web::Data<ExportService>,
    project_service: web::Data<ProjectService>,
    user_id: web::ReqData<String>,
    path: web::Path<(String, String)>,
) -> Result<impl Responder, AppError> {
    let (project_id, job_id) = path.into_inner();
    let user_id = user_id.into_inner();

    // Verify project access
    let _ = project_service.get_project(&user_id, &project_id).await?;

    let status = export_service.get_job_status(&job_id).await?;

    Ok(HttpResponse::Ok().json(status))
}

/// GET /api/projects/{id}/export/analysis/download/{job_id}
///
/// Download the generated Excel file.
/// Returns 400 if job is not completed yet.
pub async fn download_export(
    export_service: web::Data<ExportService>,
    project_service: web::Data<ProjectService>,
    user_id: web::ReqData<String>,
    path: web::Path<(String, String)>,
) -> Result<impl Responder, AppError> {
    let (project_id, job_id) = path.into_inner();
    let user_id = user_id.into_inner();

    // Verify project access
    let project = project_service.get_project(&user_id, &project_id).await?;

    // Get file path
    let file_path = export_service.get_export_file(&job_id).await?;

    // Open file
    let file = NamedFile::open(&file_path)
        .map_err(|e| AppError::InternalError(format!("Failed to open export file: {}", e)))?;

    // Generate filename
    let filename = format!(
        "{}_analysis_{}.xlsx",
        project.name.replace(' ', "_").replace('/', "_"),
        chrono::Utc::now().format("%Y%m%d_%H%M%S")
    );

    Ok(file
        .use_last_modified(true)
        .set_content_disposition(actix_web::http::header::ContentDisposition {
            disposition: actix_web::http::header::DispositionType::Attachment,
            parameters: vec![actix_web::http::header::DispositionParam::Filename(
                filename,
            )],
        }))
}

/// Configure export routes
///
/// Routes:
/// - POST /api/projects/{id}/export/analysis
/// - GET /api/projects/{id}/export/analysis/status/{job_id}
/// - GET /api/projects/{id}/export/analysis/download/{job_id}
pub fn configure_export(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/export")
            .route("/analysis", web::post().to(start_analysis_export))
            .route("/analysis/status/{job_id}", web::get().to(get_export_status))
            .route("/analysis/download/{job_id}", web::get().to(download_export)),
    );
}
