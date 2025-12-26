//! Summary Embedding API endpoints
//!
//! This module provides HTTP endpoints for summary embedding:
//! - POST /api/projects/{id}/embedding/summary/start - Start full embedding process
//! - GET /api/projects/{id}/embedding/summary/stats - Get embedding statistics
//! - POST /api/projects/{id}/embedding/summary/chunks - Embed all chunks
//! - POST /api/projects/{id}/embedding/summary/parents - Embed all parents

use actix_web::{web, HttpResponse, Responder};
use serde::{Deserialize, Serialize};

use crate::error::AppError;
use crate::services::{ProjectService, SummaryEmbeddingService};

// ============================================================================
// PATH PARAMETERS
// ============================================================================

/// Path parameters for project operations
#[derive(Debug, Deserialize)]
pub struct ProjectPath {
    /// Project ID
    #[serde(rename = "id")]
    pub project_id: String,
}

/// Query parameters for embedding operations
#[derive(Debug, Deserialize)]
pub struct EmbeddingQuery {
    /// Force re-embedding of already embedded entities
    #[serde(default)]
    pub force: bool,
}

// ============================================================================
// RESPONSE TYPES
// ============================================================================

/// Response for start embedding operation
#[derive(Debug, Serialize)]
pub struct StartEmbeddingResponse {
    /// Status message
    pub message: String,
    /// Project ID
    pub project_id: String,
}

// ============================================================================
// ENDPOINTS
// ============================================================================

/// POST /api/projects/{id}/embedding/summary/start
///
/// Start full embedding process (chunks + parents)
/// Query params:
/// - force: bool - Force re-embedding of already embedded entities
pub async fn start_embedding(
    path: web::Path<ProjectPath>,
    query: web::Query<EmbeddingQuery>,
    service: web::Data<Option<SummaryEmbeddingService>>,
    project_service: web::Data<ProjectService>,
    user_id: web::ReqData<String>,
) -> Result<impl Responder, AppError> {
    let project_id = &path.project_id;
    let force = query.force;

    // Verify project exists and user has access
    let _project = project_service.get_project(&user_id, project_id).await?;

    // Check if service is available
    let Some(ref embedding_service) = **service else {
        return Err(AppError::BadRequest(
            "Summary embedding service not configured. Check VOYAGE_API_KEY environment variable.".to_string()
        ));
    };

    // Run full embedding process
    let result = embedding_service.run_full_embedding(project_id, force).await?;

    Ok(HttpResponse::Ok().json(result))
}

/// GET /api/projects/{id}/embedding/summary/stats
///
/// Get embedding statistics for a project
pub async fn get_stats(
    path: web::Path<ProjectPath>,
    service: web::Data<Option<SummaryEmbeddingService>>,
    project_service: web::Data<ProjectService>,
    user_id: web::ReqData<String>,
) -> Result<impl Responder, AppError> {
    let project_id = &path.project_id;

    // Verify project exists and user has access
    let _project = project_service.get_project(&user_id, project_id).await?;

    // Check if service is available
    let Some(ref embedding_service) = **service else {
        return Err(AppError::BadRequest(
            "Summary embedding service not configured.".to_string()
        ));
    };

    // Get statistics
    let stats = embedding_service.get_stats(project_id).await?;

    Ok(HttpResponse::Ok().json(stats))
}

/// POST /api/projects/{id}/embedding/summary/chunks
///
/// Embed all SummaryChunk nodes without embeddings
/// Query params:
/// - force: bool - Force re-embedding of already embedded chunks
pub async fn embed_chunks(
    path: web::Path<ProjectPath>,
    query: web::Query<EmbeddingQuery>,
    service: web::Data<Option<SummaryEmbeddingService>>,
    project_service: web::Data<ProjectService>,
    user_id: web::ReqData<String>,
) -> Result<impl Responder, AppError> {
    let project_id = &path.project_id;
    let force = query.force;

    // Verify project exists and user has access
    let _project = project_service.get_project(&user_id, project_id).await?;

    // Check if service is available
    let Some(ref embedding_service) = **service else {
        return Err(AppError::BadRequest(
            "Summary embedding service not configured. Check VOYAGE_API_KEY environment variable.".to_string()
        ));
    };

    // Embed chunks
    let count = embedding_service.embed_chunks(project_id, force).await?;

    #[derive(Serialize)]
    struct ChunkEmbeddingResponse {
        chunks_embedded: usize,
        force: bool,
        message: String,
    }

    Ok(HttpResponse::Ok().json(ChunkEmbeddingResponse {
        chunks_embedded: count,
        force,
        message: format!("Successfully embedded {} chunks{}", count, if force { " (force re-embed)" } else { "" }),
    }))
}

/// POST /api/projects/{id}/embedding/summary/parents
///
/// Embed all parent nodes without summary embeddings
/// Query params:
/// - force: bool - Force re-embedding of already embedded parents
pub async fn embed_parents(
    path: web::Path<ProjectPath>,
    query: web::Query<EmbeddingQuery>,
    service: web::Data<Option<SummaryEmbeddingService>>,
    project_service: web::Data<ProjectService>,
    user_id: web::ReqData<String>,
) -> Result<impl Responder, AppError> {
    let project_id = &path.project_id;
    let force = query.force;

    // Verify project exists and user has access
    let _project = project_service.get_project(&user_id, project_id).await?;

    // Check if service is available
    let Some(ref embedding_service) = **service else {
        return Err(AppError::BadRequest(
            "Summary embedding service not configured. Check VOYAGE_API_KEY environment variable.".to_string()
        ));
    };

    // Embed parents
    let count = embedding_service.embed_parents(project_id, force).await?;

    #[derive(Serialize)]
    struct ParentEmbeddingResponse {
        parents_embedded: usize,
        force: bool,
        message: String,
    }

    Ok(HttpResponse::Ok().json(ParentEmbeddingResponse {
        parents_embedded: count,
        force,
        message: format!("Successfully embedded {} parents{}", count, if force { " (force re-embed)" } else { "" }),
    }))
}

// ============================================================================
// ROUTE CONFIGURATION
// ============================================================================

/// Configure summary embedding routes
pub fn configure_routes(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/api/projects/{id}/embedding/summary")
            .route("/start", web::post().to(start_embedding))
            .route("/stats", web::get().to(get_stats))
            .route("/chunks", web::post().to(embed_chunks))
            .route("/parents", web::post().to(embed_parents))
    );
}
