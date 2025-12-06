//! Upload API endpoints (P3-005, P3-007)
//!
//! This module provides HTTP endpoints for source code upload:
//! - POST /api/projects/{id}/upload - Upload source code archive
//! - POST /api/projects/{id}/upload/git - Clone from Git repository
//! - GET /api/projects/{id}/files - List project files
//! - GET /api/projects/{id}/storage - Get storage statistics

use actix_multipart::Multipart;
use actix_web::{web, HttpResponse, Responder};
use futures_util::StreamExt;
use serde::{Deserialize, Serialize};

use crate::error::AppError;
use crate::models::ProjectStatus;
use crate::services::{ProjectService, StorageService, ExtractResult, StorageStats, CloneOptions, CloneResult};

/// Upload response combining upload and extraction results.
#[derive(Debug, Serialize)]
pub struct UploadResponse {
    pub success: bool,
    pub project_id: String,
    pub upload_id: String,
    pub files_count: usize,
    pub total_size_bytes: u64,
    pub total_size_mb: f64,
    pub files_by_extension: std::collections::HashMap<String, usize>,
    pub storage_path: String,
    pub uploaded_at: String,
}

impl UploadResponse {
    fn from_extract_result(
        project_id: &str,
        upload_id: &str,
        result: ExtractResult,
    ) -> Self {
        UploadResponse {
            success: true,
            project_id: project_id.to_string(),
            upload_id: upload_id.to_string(),
            files_count: result.files_count,
            total_size_bytes: result.total_size_bytes,
            total_size_mb: result.total_size_mb,
            files_by_extension: result.files_by_extension,
            storage_path: result.source_path,
            uploaded_at: chrono::Utc::now().to_rfc3339(),
        }
    }
}

/// File list response.
#[derive(Debug, Serialize)]
pub struct FileListResponse {
    pub project_id: String,
    pub files: Vec<String>,
    pub total_count: usize,
}

/// Storage stats response.
#[derive(Debug, Serialize)]
pub struct StorageStatsResponse {
    pub project_id: String,
    #[serde(flatten)]
    pub stats: StorageStats,
}

/// Git clone request.
#[derive(Debug, Deserialize)]
pub struct GitCloneRequest {
    /// Git repository URL (https:// or git@)
    /// Accepts both 'repo_url' and 'git_url' from frontend
    #[serde(alias = "git_url")]
    pub repo_url: String,
    /// Branch to checkout (optional, defaults to default branch)
    pub branch: Option<String>,
    /// Username for authentication (optional)
    pub username: Option<String>,
    /// Password or token for authentication (optional)
    /// Accepts both 'password' and 'auth_token' from frontend
    #[serde(alias = "auth_token")]
    pub password: Option<String>,
}

/// Git clone response.
#[derive(Debug, Serialize)]
pub struct GitCloneResponse {
    pub success: bool,
    pub project_id: String,
    #[serde(flatten)]
    pub result: CloneResult,
    pub cloned_at: String,
}

/// Maximum payload size for uploads (1GB default, can be overridden)
const MAX_PAYLOAD_SIZE: usize = 1024 * 1024 * 1024; // 1GB

/// POST /api/projects/{id}/upload
///
/// Upload source code archive (ZIP or tar.gz).
///
/// Request: multipart/form-data with 'file' field containing the archive.
///
/// Response: 200 OK with UploadResponse
pub async fn upload_source(
    project_service: web::Data<ProjectService>,
    storage_service: web::Data<StorageService>,
    user_id: web::ReqData<String>,
    path: web::Path<String>,
    mut payload: Multipart,
) -> Result<impl Responder, AppError> {
    let project_id = path.into_inner();

    // Validate project exists and user owns it
    let project = project_service.get_project(&user_id, &project_id).await?;

    // Check project status - must be Created or Uploaded (for re-upload)
    match project.status {
        ProjectStatus::Created | ProjectStatus::Uploaded | ProjectStatus::Error => {}
        _ => {
            return Err(AppError::BadRequest(format!(
                "Cannot upload to project in '{}' status. Project must be in 'created', 'uploaded', or 'error' status.",
                format!("{:?}", project.status).to_lowercase()
            )));
        }
    }

    // Update status to Uploading
    project_service
        .update_status(&project_id, ProjectStatus::Uploading)
        .await?;

    // Process multipart upload
    let mut file_data: Option<Vec<u8>> = None;
    let mut filename: Option<String> = None;

    while let Some(item) = payload.next().await {
        let mut field = item.map_err(|e| {
            AppError::UploadError(format!("Failed to read upload: {}", e))
        })?;

        let content_disposition = match field.content_disposition() {
            Some(cd) => cd,
            None => continue,
        };
        let field_name = content_disposition.get_name().unwrap_or("");

        if field_name == "file" {
            // Get filename from content disposition
            filename = content_disposition.get_filename().map(|f| f.to_string());

            if filename.is_none() {
                // Revert status on error
                let _ = project_service
                    .update_status(&project_id, ProjectStatus::Error)
                    .await;
                return Err(AppError::UploadError(
                    "No filename provided for upload".to_string()
                ));
            }

            // Read file data
            let mut data = Vec::new();
            while let Some(chunk) = field.next().await {
                let chunk = chunk.map_err(|e| {
                    AppError::UploadError(format!("Failed to read chunk: {}", e))
                })?;

                // Check size limit
                if data.len() + chunk.len() > MAX_PAYLOAD_SIZE {
                    // Revert status on error
                    let _ = project_service
                        .update_status(&project_id, ProjectStatus::Error)
                        .await;
                    return Err(AppError::UploadError(
                        "File exceeds maximum upload size".to_string()
                    ));
                }

                data.extend_from_slice(&chunk);
            }

            file_data = Some(data);
        }
    }

    // Validate we got a file
    let file_data = match file_data {
        Some(data) => data,
        None => {
            let _ = project_service
                .update_status(&project_id, ProjectStatus::Error)
                .await;
            return Err(AppError::UploadError("No file provided in upload".to_string()));
        }
    };

    let filename = filename.ok_or_else(|| {
        AppError::UploadError("No filename provided".to_string())
    })?;

    // Save the upload
    let upload_result = match storage_service
        .save_upload(&project_id, file_data, &filename)
        .await
    {
        Ok(result) => result,
        Err(e) => {
            let _ = project_service
                .update_status(&project_id, ProjectStatus::Error)
                .await;
            return Err(e);
        }
    };

    // Extract the archive
    let extract_result = match storage_service.extract_archive(&project_id, &filename) {
        Ok(result) => result,
        Err(e) => {
            let _ = project_service
                .update_status(&project_id, ProjectStatus::Error)
                .await;
            return Err(e);
        }
    };

    // Update project with repo path and status
    project_service
        .update_repo_path(&project_id, &extract_result.source_path)
        .await?;

    project_service
        .update_status(&project_id, ProjectStatus::Uploaded)
        .await?;

    log::info!(
        "Upload complete for project {}: {} files, {} MB",
        project_id,
        extract_result.files_count,
        extract_result.total_size_mb
    );

    Ok(HttpResponse::Ok().json(UploadResponse::from_extract_result(
        &project_id,
        &upload_result.upload_id,
        extract_result,
    )))
}

/// GET /api/projects/{id}/files
///
/// List all files in project source directory.
///
/// Query parameters:
/// - limit: Maximum files to return (default: 1000)
/// - offset: Pagination offset
///
/// Response: 200 OK with FileListResponse
pub async fn list_files(
    project_service: web::Data<ProjectService>,
    storage_service: web::Data<StorageService>,
    user_id: web::ReqData<String>,
    path: web::Path<String>,
    query: web::Query<ListFilesQuery>,
) -> Result<impl Responder, AppError> {
    let project_id = path.into_inner();

    // Validate project exists and user owns it
    let _ = project_service.get_project(&user_id, &project_id).await?;

    // Get file list
    let all_files = storage_service.list_source_files(&project_id)?;
    let total_count = all_files.len();

    // Apply pagination
    let limit = query.limit.unwrap_or(1000).min(10000) as usize;
    let offset = query.offset.unwrap_or(0) as usize;

    let files: Vec<String> = all_files
        .into_iter()
        .skip(offset)
        .take(limit)
        .collect();

    Ok(HttpResponse::Ok().json(FileListResponse {
        project_id,
        files,
        total_count,
    }))
}

#[derive(Debug, Deserialize)]
pub struct ListFilesQuery {
    pub limit: Option<i32>,
    pub offset: Option<i32>,
}

/// GET /api/projects/{id}/storage
///
/// Get storage statistics for a project.
///
/// Response: 200 OK with StorageStatsResponse
pub async fn get_storage_stats(
    project_service: web::Data<ProjectService>,
    storage_service: web::Data<StorageService>,
    user_id: web::ReqData<String>,
    path: web::Path<String>,
) -> Result<impl Responder, AppError> {
    let project_id = path.into_inner();

    // Validate project exists and user owns it
    let _ = project_service.get_project(&user_id, &project_id).await?;

    // Get storage stats
    let stats = storage_service.get_storage_stats(&project_id)?;

    Ok(HttpResponse::Ok().json(StorageStatsResponse {
        project_id,
        stats,
    }))
}

/// DELETE /api/projects/{id}/files
///
/// Delete all source files for a project.
///
/// Response: 204 No Content
pub async fn delete_files(
    project_service: web::Data<ProjectService>,
    storage_service: web::Data<StorageService>,
    user_id: web::ReqData<String>,
    path: web::Path<String>,
) -> Result<impl Responder, AppError> {
    let project_id = path.into_inner();

    // Validate project exists and user owns it
    let _ = project_service.get_project(&user_id, &project_id).await?;

    // Delete storage
    storage_service.delete_project_storage(&project_id)?;

    // Reset project status
    project_service
        .update_status(&project_id, ProjectStatus::Created)
        .await?;

    Ok(HttpResponse::NoContent().finish())
}

/// POST /api/projects/{id}/upload/git
///
/// Clone a Git repository as project source.
///
/// Request: JSON body with GitCloneRequest
///
/// Response: 200 OK with GitCloneResponse
pub async fn clone_git(
    project_service: web::Data<ProjectService>,
    storage_service: web::Data<StorageService>,
    user_id: web::ReqData<String>,
    path: web::Path<String>,
    body: web::Json<GitCloneRequest>,
) -> Result<impl Responder, AppError> {
    let project_id = path.into_inner();

    // Validate project exists and user owns it
    let project = project_service.get_project(&user_id, &project_id).await?;

    // Check project status - must be Created, Uploaded, or Error (for re-clone)
    match project.status {
        ProjectStatus::Created | ProjectStatus::Uploaded | ProjectStatus::Error => {}
        _ => {
            return Err(AppError::BadRequest(format!(
                "Cannot clone to project in '{}' status. Project must be in 'created', 'uploaded', or 'error' status.",
                format!("{:?}", project.status).to_lowercase()
            )));
        }
    }

    // Update status to Uploading
    project_service
        .update_status(&project_id, ProjectStatus::Uploading)
        .await?;

    // Build clone options from request
    let options = CloneOptions {
        branch: body.branch.clone(),
        depth: None, // Full clone for now
        username: body.username.clone(),
        password: body.password.clone(),
    };

    // Clone the repository
    let clone_result = match storage_service.clone_repository(&project_id, &body.repo_url, options) {
        Ok(result) => result,
        Err(e) => {
            let _ = project_service
                .update_status(&project_id, ProjectStatus::Error)
                .await;
            return Err(e);
        }
    };

    // Update project with repo path and status
    project_service
        .update_repo_path(&project_id, &clone_result.source_path)
        .await?;

    project_service
        .update_status(&project_id, ProjectStatus::Uploaded)
        .await?;

    log::info!(
        "Git clone complete for project {}: {} files, {} MB from {} @ {}",
        project_id,
        clone_result.files_count,
        clone_result.total_size_mb,
        clone_result.repo_url,
        clone_result.commit_hash
    );

    Ok(HttpResponse::Ok().json(GitCloneResponse {
        success: true,
        project_id,
        result: clone_result,
        cloned_at: chrono::Utc::now().to_rfc3339(),
    }))
}

/// Configure upload routes.
///
/// Note: These routes are added to the /projects scope defined in projects.rs.
/// They use project-specific paths like /{id}/upload.
pub fn configure_upload_routes(cfg: &mut web::ServiceConfig) {
    cfg.route("/projects/{id}/upload", web::post().to(upload_source))
       .route("/projects/{id}/upload/git", web::post().to(clone_git))
       .route("/projects/{id}/files", web::get().to(list_files))
       .route("/projects/{id}/files", web::delete().to(delete_files))
       .route("/projects/{id}/storage", web::get().to(get_storage_stats));
}

/// Old function name for backward compatibility
pub fn configure_upload(cfg: &mut web::ServiceConfig) {
    configure_upload_routes(cfg);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_upload_response_creation() {
        let extract_result = ExtractResult {
            files_count: 100,
            total_size_bytes: 1_048_576,
            total_size_mb: 1.0,
            files_by_extension: std::collections::HashMap::new(),
            source_path: "/storage/test".to_string(),
        };

        let response = UploadResponse::from_extract_result(
            "project-123",
            "upload-456",
            extract_result,
        );

        assert!(response.success);
        assert_eq!(response.project_id, "project-123");
        assert_eq!(response.upload_id, "upload-456");
        assert_eq!(response.files_count, 100);
        assert_eq!(response.total_size_mb, 1.0);
    }
}
