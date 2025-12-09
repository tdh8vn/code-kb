//! Feature API endpoints (P5-018, P9-008, P5-023)
//!
//! This module provides HTTP endpoints for feature management:
//! - POST /api/projects/{id}/features - Create a new feature
//! - GET /api/projects/{id}/features - List all features
//! - GET /api/projects/{id}/features/{code} - Get feature by code
//! - PUT /api/projects/{id}/features/{code} - Update feature
//! - DELETE /api/projects/{id}/features/{code} - Delete feature
//! - POST /api/projects/{id}/features/{code}/assign - Assign entity
//! - DELETE /api/projects/{id}/features/{code}/assign - Remove assignment
//! - GET /api/projects/{id}/features/analysis - Get clustering report
//! - GET /api/projects/{id}/features/unassigned - Get unassigned entities
//! - POST /api/projects/{id}/features/bulk-import - Bulk import features from text (P9-008)
//! - POST /api/projects/{id}/features/embed - Embed all features (P5-023)
//! - GET /api/projects/{id}/features/search - Semantic search features (P5-023)
//! - GET /api/projects/{id}/features/embedding-stats - Get embedding statistics (P5-023)

use actix_web::{web, HttpResponse, Responder};
use serde::{Deserialize, Serialize};

use crate::error::AppError;
use crate::models::{
    AssignFeatureRequest, CreateFeatureRequest, FeatureListResponse, UpdateFeatureRequest,
};
use crate::services::{FeatureService, FeatureParser, FeatureParseError, FeatureEmbeddingService};

/// Path parameters for feature operations
#[derive(Debug, Deserialize)]
pub struct FeaturePath {
    /// Project ID
    pub project_id: String,
    /// Feature code
    pub feature_code: String,
}

/// Query parameters for unassigned entities
#[derive(Debug, Deserialize)]
pub struct UnassignedQuery {
    /// Filter by entity type (Class, Method, Module)
    pub entity_type: Option<String>,
    /// Limit results
    pub limit: Option<i32>,
}

/// Request to remove entity assignment
#[derive(Debug, Deserialize)]
pub struct RemoveAssignmentRequest {
    /// Qualified name of entity to remove
    pub entity_qualified_name: String,
}

/// Request for bulk feature import from text (P9-008)
#[derive(Debug, Deserialize)]
pub struct BulkImportFeaturesRequest {
    /// Raw text with features in indented format
    /// Example:
    /// ```text
    /// AUTH - Authentication
    ///   LOGIN - User Login
    ///   REGISTER - User Registration
    /// PAYMENT - Payment Processing
    /// ```
    pub text: String,
    /// Number of spaces per indent level (default: 2)
    #[serde(default = "default_indent_size")]
    pub indent_size: usize,
    /// Whether to clear existing features first
    #[serde(default)]
    pub clear_existing: bool,
}

fn default_indent_size() -> usize {
    2
}

/// Request to embed all features (P5-023)
#[derive(Debug, Deserialize)]
pub struct EmbedFeaturesRequest {
    /// Force re-embedding even if already embedded
    #[serde(default)]
    pub force: bool,
}

/// Response for embedding operation
#[derive(Debug, Serialize)]
pub struct EmbedFeaturesResponse {
    /// Total features processed
    pub total: usize,
    /// Successfully embedded
    pub success: usize,
    /// Failed to embed
    pub failed: usize,
    /// Skipped (already embedded)
    pub skipped: usize,
}

/// Query parameters for feature search
#[derive(Debug, Deserialize)]
pub struct FeatureSearchQuery {
    /// Search query text
    pub q: String,
    /// Maximum results (default: 10)
    #[serde(default = "default_search_limit")]
    pub limit: Option<usize>,
}

fn default_search_limit() -> Option<usize> {
    Some(10)
}

/// Feature search result
#[derive(Debug, Serialize)]
pub struct FeatureSearchResultItem {
    /// Feature code
    pub code: String,
    /// Feature name
    pub name: String,
    /// Feature description
    pub description: String,
    /// Keywords
    pub keywords: Vec<String>,
    /// Similarity score (0.0-1.0)
    pub similarity: f32,
}

/// Response for feature search
#[derive(Debug, Serialize)]
pub struct FeatureSearchResponse {
    /// Search query
    pub query: String,
    /// Number of results
    pub count: usize,
    /// Search results
    pub results: Vec<FeatureSearchResultItem>,
}

/// Response for bulk feature import
#[derive(Debug, Serialize)]
pub struct BulkImportFeaturesResponse {
    /// Number of features successfully created
    pub created_count: usize,
    /// Number of features that failed to create
    pub failed_count: usize,
    /// Parse errors (if any)
    pub parse_errors: Vec<ParseErrorInfo>,
    /// Creation errors (if any)
    pub create_errors: Vec<CreateErrorInfo>,
    /// Successfully created feature codes
    pub created_features: Vec<String>,
}

/// Parse error info for API response
#[derive(Debug, Serialize)]
pub struct ParseErrorInfo {
    pub line: usize,
    pub message: String,
    pub content: String,
}

impl From<&FeatureParseError> for ParseErrorInfo {
    fn from(e: &FeatureParseError) -> Self {
        ParseErrorInfo {
            line: e.line,
            message: e.message.clone(),
            content: e.content.clone(),
        }
    }
}

/// Creation error info for API response
#[derive(Debug, Serialize)]
pub struct CreateErrorInfo {
    pub feature_code: String,
    pub message: String,
}

/// Response wrapper for feature operations
#[derive(Debug, Serialize)]
pub struct FeatureApiResponse<T> {
    pub success: bool,
    pub data: Option<T>,
    pub message: Option<String>,
}

impl<T> FeatureApiResponse<T> {
    fn success(data: T) -> Self {
        FeatureApiResponse {
            success: true,
            data: Some(data),
            message: None,
        }
    }
}

/// POST /api/projects/{project_id}/features
///
/// Create a new feature for the project.
pub async fn create_feature(
    feature_service: web::Data<FeatureService>,
    path: web::Path<String>,
    request: web::Json<CreateFeatureRequest>,
) -> Result<impl Responder, AppError> {
    let project_id = path.into_inner();
    let feature = feature_service
        .create_feature(&project_id, request.into_inner())
        .await?;

    Ok(HttpResponse::Created().json(FeatureApiResponse::success(feature)))
}

/// GET /api/projects/{project_id}/features
///
/// List all features for the project.
pub async fn list_features(
    feature_service: web::Data<FeatureService>,
    path: web::Path<String>,
) -> Result<impl Responder, AppError> {
    let project_id = path.into_inner();
    let features = feature_service.list_features(&project_id).await?;

    Ok(HttpResponse::Ok().json(features))
}

/// GET /api/projects/{project_id}/features/{feature_code}
///
/// Get a feature by its code.
pub async fn get_feature(
    feature_service: web::Data<FeatureService>,
    path: web::Path<FeaturePath>,
) -> Result<impl Responder, AppError> {
    let params = path.into_inner();
    let feature = feature_service
        .get_feature(&params.project_id, &params.feature_code)
        .await?;

    Ok(HttpResponse::Ok().json(FeatureApiResponse::success(feature)))
}

/// PUT /api/projects/{project_id}/features/{feature_code}
///
/// Update a feature.
pub async fn update_feature(
    feature_service: web::Data<FeatureService>,
    path: web::Path<FeaturePath>,
    request: web::Json<UpdateFeatureRequest>,
) -> Result<impl Responder, AppError> {
    let params = path.into_inner();
    let feature = feature_service
        .update_feature(&params.project_id, &params.feature_code, request.into_inner())
        .await?;

    Ok(HttpResponse::Ok().json(FeatureApiResponse::success(feature)))
}

/// DELETE /api/projects/{project_id}/features/{feature_code}
///
/// Delete a feature.
pub async fn delete_feature(
    feature_service: web::Data<FeatureService>,
    path: web::Path<FeaturePath>,
) -> Result<impl Responder, AppError> {
    let params = path.into_inner();
    feature_service
        .delete_feature(&params.project_id, &params.feature_code)
        .await?;

    Ok(HttpResponse::NoContent().finish())
}

/// POST /api/projects/{project_id}/features/{feature_code}/assign
///
/// Assign an entity to a feature.
pub async fn assign_entity_to_feature(
    feature_service: web::Data<FeatureService>,
    path: web::Path<FeaturePath>,
    request: web::Json<AssignFeatureRequest>,
) -> Result<impl Responder, AppError> {
    let params = path.into_inner();
    let assignment = feature_service
        .assign_entity_to_feature(&params.project_id, &params.feature_code, request.into_inner())
        .await?;

    Ok(HttpResponse::Created().json(FeatureApiResponse::success(assignment)))
}

/// DELETE /api/projects/{project_id}/features/{feature_code}/assign
///
/// Remove an entity assignment from a feature.
pub async fn remove_entity_from_feature(
    feature_service: web::Data<FeatureService>,
    path: web::Path<FeaturePath>,
    request: web::Json<RemoveAssignmentRequest>,
) -> Result<impl Responder, AppError> {
    let params = path.into_inner();
    feature_service
        .remove_entity_from_feature(
            &params.project_id,
            &params.feature_code,
            &request.entity_qualified_name,
        )
        .await?;

    Ok(HttpResponse::NoContent().finish())
}

/// GET /api/projects/{project_id}/features/analysis
///
/// Get feature clustering analysis report.
pub async fn get_clustering_report(
    feature_service: web::Data<FeatureService>,
    path: web::Path<String>,
) -> Result<impl Responder, AppError> {
    let project_id = path.into_inner();
    let report = feature_service.get_clustering_report(&project_id).await?;

    Ok(HttpResponse::Ok().json(report))
}

/// GET /api/projects/{project_id}/features/unassigned
///
/// Get entities without feature assignment.
pub async fn get_unassigned_entities(
    feature_service: web::Data<FeatureService>,
    path: web::Path<String>,
    query: web::Query<UnassignedQuery>,
) -> Result<impl Responder, AppError> {
    let project_id = path.into_inner();
    let entities = feature_service
        .get_unassigned_entities(
            &project_id,
            query.entity_type.as_deref(),
            query.limit,
        )
        .await?;

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "entities": entities,
        "count": entities.len()
    })))
}

/// POST /api/projects/{project_id}/features/bulk-import
///
/// Bulk import features from indented text format.
///
/// Example text format:
/// ```text
/// AUTH - Authentication | All authentication features | critical
///   LOGIN - User Login | User login functionality | high
///   REGISTER - User Registration
/// PAYMENT - Payment Processing
///   CHECKOUT - Checkout Flow
/// ```
pub async fn bulk_import_features(
    feature_service: web::Data<FeatureService>,
    path: web::Path<String>,
    request: web::Json<BulkImportFeaturesRequest>,
) -> Result<impl Responder, AppError> {
    let project_id = path.into_inner();
    let req = request.into_inner();

    // Parse the text
    let parser = FeatureParser::with_indent_size(req.indent_size);
    let parse_result = parser.parse(&req.text);

    // Collect parse errors
    let parse_errors: Vec<ParseErrorInfo> = parse_result.errors.iter()
        .map(ParseErrorInfo::from)
        .collect();

    // If there are parse errors and no features were parsed, return error
    if parse_result.features.is_empty() && !parse_errors.is_empty() {
        return Ok(HttpResponse::BadRequest().json(BulkImportFeaturesResponse {
            created_count: 0,
            failed_count: parse_errors.len(),
            parse_errors,
            create_errors: Vec::new(),
            created_features: Vec::new(),
        }));
    }

    // Clear existing features if requested
    if req.clear_existing {
        // Get existing features and delete them
        let existing = feature_service.list_features(&project_id).await?;
        for feature in existing.features {
            let _ = feature_service.delete_feature(&project_id, &feature.code).await;
        }
    }

    // Convert to create requests
    let create_requests = parser.to_create_requests(&parse_result.features);

    // Create features in order (parents first)
    let mut created_count = 0;
    let mut failed_count = 0;
    let mut create_errors: Vec<CreateErrorInfo> = Vec::new();
    let mut created_features: Vec<String> = Vec::new();

    for create_req in create_requests {
        let code = create_req.code.clone();
        match feature_service.create_feature(&project_id, create_req).await {
            Ok(_) => {
                created_count += 1;
                created_features.push(code);
            }
            Err(e) => {
                failed_count += 1;
                create_errors.push(CreateErrorInfo {
                    feature_code: code,
                    message: e.to_string(),
                });
            }
        }
    }

    let response = BulkImportFeaturesResponse {
        created_count,
        failed_count,
        parse_errors,
        create_errors,
        created_features,
    };

    if created_count > 0 {
        Ok(HttpResponse::Created().json(response))
    } else {
        Ok(HttpResponse::BadRequest().json(response))
    }
}

// =========================================================================
// Feature Embedding Endpoints (P5-023)
// =========================================================================

/// POST /api/projects/{project_id}/features/embed
///
/// Trigger embedding generation for all features in a project.
/// Uses OpenRouter's text-embedding-3-large model.
pub async fn embed_features(
    embedding_service: web::Data<FeatureEmbeddingService>,
    path: web::Path<String>,
    body: web::Json<EmbedFeaturesRequest>,
) -> Result<impl Responder, AppError> {
    let project_id = path.into_inner();

    let stats = embedding_service
        .embed_all_features(&project_id, body.force)
        .await?;

    let response = EmbedFeaturesResponse {
        total: stats.total,
        success: stats.success,
        failed: stats.failed,
        skipped: stats.skipped,
    };

    Ok(HttpResponse::Ok().json(response))
}

/// GET /api/projects/{project_id}/features/search
///
/// Search features by semantic similarity.
/// Uses vector search on feature embeddings.
pub async fn search_features(
    embedding_service: web::Data<FeatureEmbeddingService>,
    path: web::Path<String>,
    query: web::Query<FeatureSearchQuery>,
) -> Result<impl Responder, AppError> {
    let project_id = path.into_inner();
    let limit = query.limit.unwrap_or(10);

    let results = embedding_service
        .search_features(&project_id, &query.q, limit)
        .await?;

    let response = FeatureSearchResponse {
        query: query.q.clone(),
        count: results.len(),
        results: results
            .into_iter()
            .map(|r| FeatureSearchResultItem {
                code: r.code,
                name: r.name,
                description: r.description,
                keywords: r.keywords,
                similarity: r.similarity,
            })
            .collect(),
    };

    Ok(HttpResponse::Ok().json(response))
}

/// GET /api/projects/{project_id}/features/embedding-stats
///
/// Get embedding statistics for a project.
pub async fn get_embedding_stats(
    embedding_service: web::Data<FeatureEmbeddingService>,
    path: web::Path<String>,
) -> Result<impl Responder, AppError> {
    let project_id = path.into_inner();

    let stats = embedding_service
        .get_embedding_stats(&project_id)
        .await?;

    let response = EmbedFeaturesResponse {
        total: stats.total,
        success: stats.success,
        failed: stats.failed,
        skipped: stats.skipped,
    };

    Ok(HttpResponse::Ok().json(response))
}

/// Configure feature routes
pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/projects/{project_id}/features")
            // Analysis endpoints (must come before /{feature_code})
            .route("/analysis", web::get().to(get_clustering_report))
            .route("/unassigned", web::get().to(get_unassigned_entities))
            // Bulk import endpoint (P9-008)
            .route("/bulk-import", web::post().to(bulk_import_features))
            // Embedding endpoints (P5-023)
            .route("/embed", web::post().to(embed_features))
            .route("/search", web::get().to(search_features))
            .route("/embedding-stats", web::get().to(get_embedding_stats))
            // CRUD endpoints
            .route("", web::post().to(create_feature))
            .route("", web::get().to(list_features))
            .route("/{feature_code}", web::get().to(get_feature))
            .route("/{feature_code}", web::put().to(update_feature))
            .route("/{feature_code}", web::delete().to(delete_feature))
            // Assignment endpoints
            .route("/{feature_code}/assign", web::post().to(assign_entity_to_feature))
            .route("/{feature_code}/assign", web::delete().to(remove_entity_from_feature))
    );
}
