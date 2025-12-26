//! Code Embedding API endpoints
//!
//! This module provides HTTP endpoints for code embedding:
//! - POST /api/projects/{id}/embedding/code/start - Start full code embedding process
//! - GET /api/projects/{id}/embedding/code/stats - Get embedding statistics
//! - POST /api/projects/{id}/embedding/code/entity/{qn} - Embed a single entity

use actix_web::{web, HttpResponse, Responder};
use serde::{Deserialize, Serialize};

use crate::error::AppError;
use crate::services::{ProjectService, CodeEmbeddingService};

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

/// Path parameters for entity operations
#[derive(Debug, Deserialize)]
pub struct EntityPath {
    /// Project ID
    #[serde(rename = "id")]
    pub project_id: String,
    /// Entity qualified name (URL encoded)
    pub qualified_name: String,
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
    /// Embedding result details
    pub result: crate::services::CodeEmbeddingResult,
}

/// Response for single entity embedding
#[derive(Debug, Serialize)]
pub struct EntityEmbeddingResponse {
    /// Status message
    pub message: String,
    /// Entity qualified name
    pub qualified_name: String,
    /// Embedding result details
    pub result: crate::services::CodeEmbeddingResult,
}

// ============================================================================
// ENDPOINTS
// ============================================================================

/// POST /api/projects/{id}/embedding/code/start
///
/// Start full code embedding process:
/// 1. Find entities needing chunking
/// 2. Extract code from source files
/// 3. Chunk code using AST-aware chunker
/// 4. Generate embeddings with voyage-code-3
///
/// Query params:
/// - force: bool - Force re-chunking and re-embedding of all entities
pub async fn start_embedding(
    path: web::Path<ProjectPath>,
    query: web::Query<EmbeddingQuery>,
    service: web::Data<Option<CodeEmbeddingService>>,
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
            "Code embedding service not configured. Check VOYAGE_API_KEY environment variable.".to_string()
        ));
    };

    // Run full embedding process
    let result = embedding_service.run_code_embedding(project_id, force).await?;

    Ok(HttpResponse::Ok().json(StartEmbeddingResponse {
        message: format!(
            "Code embedding complete: {} entities chunked, {} chunks created, {} embedded",
            result.entities_chunked, result.chunks_created, result.chunks_embedded
        ),
        project_id: project_id.clone(),
        result,
    }))
}

/// GET /api/projects/{id}/embedding/code/stats
///
/// Get code embedding statistics for a project
pub async fn get_stats(
    path: web::Path<ProjectPath>,
    service: web::Data<Option<CodeEmbeddingService>>,
    project_service: web::Data<ProjectService>,
    user_id: web::ReqData<String>,
) -> Result<impl Responder, AppError> {
    let project_id = &path.project_id;

    // Verify project exists and user has access
    let _project = project_service.get_project(&user_id, project_id).await?;

    // Check if service is available
    let Some(ref embedding_service) = **service else {
        return Err(AppError::BadRequest(
            "Code embedding service not configured.".to_string()
        ));
    };

    // Get statistics
    let stats = embedding_service.get_stats(project_id).await?;

    Ok(HttpResponse::Ok().json(stats))
}

/// POST /api/projects/{id}/embedding/code/entity/{qualified_name}
///
/// Embed code for a single entity (Function/Method)
/// The qualified_name should be URL encoded
pub async fn embed_single_entity(
    path: web::Path<EntityPath>,
    service: web::Data<Option<CodeEmbeddingService>>,
    project_service: web::Data<ProjectService>,
    user_id: web::ReqData<String>,
) -> Result<impl Responder, AppError> {
    let project_id = &path.project_id;
    let qualified_name = &path.qualified_name;

    // Verify project exists and user has access
    let _project = project_service.get_project(&user_id, project_id).await?;

    // Check if service is available
    let Some(ref embedding_service) = **service else {
        return Err(AppError::BadRequest(
            "Code embedding service not configured. Check VOYAGE_API_KEY environment variable.".to_string()
        ));
    };

    // Embed single entity
    let result = embedding_service.embed_single_entity(project_id, qualified_name).await?;

    Ok(HttpResponse::Ok().json(EntityEmbeddingResponse {
        message: format!(
            "Entity embedded successfully: {} chunks created, {} embedded",
            result.chunks_created, result.chunks_embedded
        ),
        qualified_name: qualified_name.clone(),
        result,
    }))
}

// ============================================================================
// ROUTE CONFIGURATION
// ============================================================================

/// Configure code embedding routes
pub fn configure_routes(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/api/projects/{id}/embedding/code")
            .route("/start", web::post().to(start_embedding))
            .route("/stats", web::get().to(get_stats))
            .route("/entity/{qualified_name}", web::post().to(embed_single_entity))
    );
}
