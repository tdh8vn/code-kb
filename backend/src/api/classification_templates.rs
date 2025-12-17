//! Classification Template API endpoints (P9-040)
//!
//! This module provides HTTP endpoints for classification template management:
//! - GET /api/projects/{id}/classification-templates - List classification templates
//! - GET /api/projects/{id}/classification-templates/{template_id} - Get classification template
//! - POST /api/projects/{id}/classification-templates - Create classification template
//! - PUT /api/projects/{id}/classification-templates/{template_id} - Update classification template
//! - DELETE /api/projects/{id}/classification-templates/{template_id} - Delete classification template
//! - POST /api/projects/{id}/classification-templates/test - Test classification on a sample
//! - POST /api/projects/{id}/classify - Run classification only (Step 1)

use actix_web::{web, HttpResponse, Responder};
use serde::{Deserialize, Serialize};

use crate::error::AppError;
use crate::models::classification_template::{
    CreateClassificationTemplateRequest, UpdateClassificationTemplateRequest,
    ListClassificationTemplatesQuery, TestClassificationRequest, ClassificationInput,
};
use crate::services::{ClassificationService, ProjectService};

/// Path parameters for classification template operations
#[derive(Debug, Deserialize)]
pub struct ClassificationTemplatePath {
    /// Project ID (maps to {id} in route)
    #[serde(rename = "id")]
    pub project_id: String,
    /// Template ID
    pub template_id: String,
}

/// Path parameters for project-only operations
#[derive(Debug, Deserialize)]
pub struct ProjectPath {
    /// Project ID (maps to {id} in route)
    #[serde(rename = "id")]
    pub project_id: String,
}

/// Response wrapper for classification template operations
#[derive(Debug, Serialize)]
pub struct ClassificationTemplateApiResponse<T> {
    pub success: bool,
    pub data: Option<T>,
    pub message: Option<String>,
}

impl<T> ClassificationTemplateApiResponse<T> {
    fn success(data: T) -> Self {
        ClassificationTemplateApiResponse {
            success: true,
            data: Some(data),
            message: None,
        }
    }

    fn success_with_message(data: T, message: &str) -> Self {
        ClassificationTemplateApiResponse {
            success: true,
            data: Some(data),
            message: Some(message.to_string()),
        }
    }
}

// ============================================================================
// CLASSIFICATION VALUES (DYNAMIC)
// ============================================================================

/// GET /api/projects/{id}/classifications
///
/// Get all available classification values for a project.
/// Returns a map of node_type -> list of classification values from all active templates.
/// This allows frontend to dynamically populate classification dropdowns without hardcoding.
pub async fn get_available_classifications(
    path: web::Path<ProjectPath>,
    service: web::Data<ClassificationService>,
    project_service: web::Data<ProjectService>,
) -> Result<impl Responder, AppError> {
    // Verify project exists
    project_service.get_project_internal(&path.project_id).await?;

    let classifications = service
        .get_available_classifications(&path.project_id)
        .await?;

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "success": true,
        "data": {
            "classifications": classifications
        }
    })))
}

// ============================================================================
// CLASSIFICATION TEMPLATES CRUD
// ============================================================================

/// GET /api/projects/{id}/classification-templates
///
/// List all classification templates for a project.
pub async fn list_classification_templates(
    path: web::Path<ProjectPath>,
    query: web::Query<ListClassificationTemplatesQuery>,
    service: web::Data<ClassificationService>,
    project_service: web::Data<ProjectService>,
) -> Result<impl Responder, AppError> {
    // Verify project exists
    project_service.get_project_internal(&path.project_id).await?;

    let templates = service
        .list_templates(&path.project_id, query.into_inner())
        .await?;

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "success": true,
        "data": {
            "templates": templates,
            "count": templates.len()
        }
    })))
}

/// GET /api/projects/{id}/classification-templates/{template_id}
///
/// Get a specific classification template.
pub async fn get_classification_template(
    path: web::Path<ClassificationTemplatePath>,
    service: web::Data<ClassificationService>,
    project_service: web::Data<ProjectService>,
) -> Result<impl Responder, AppError> {
    // Verify project exists
    project_service.get_project_internal(&path.project_id).await?;

    let template = service
        .get_template(&path.template_id)
        .await?;

    Ok(HttpResponse::Ok().json(ClassificationTemplateApiResponse::success(template)))
}

/// POST /api/projects/{id}/classification-templates
///
/// Create a new classification template.
pub async fn create_classification_template(
    path: web::Path<ProjectPath>,
    body: web::Json<CreateClassificationTemplateRequest>,
    service: web::Data<ClassificationService>,
    project_service: web::Data<ProjectService>,
) -> Result<impl Responder, AppError> {
    // Verify project exists
    project_service.get_project_internal(&path.project_id).await?;

    let template = service
        .create_template(&path.project_id, body.into_inner())
        .await?;

    Ok(HttpResponse::Created().json(ClassificationTemplateApiResponse::success_with_message(
        template,
        "Classification template created successfully",
    )))
}

/// PUT /api/projects/{id}/classification-templates/{template_id}
///
/// Update an existing classification template.
pub async fn update_classification_template(
    path: web::Path<ClassificationTemplatePath>,
    body: web::Json<UpdateClassificationTemplateRequest>,
    service: web::Data<ClassificationService>,
    project_service: web::Data<ProjectService>,
) -> Result<impl Responder, AppError> {
    // Verify project exists
    project_service.get_project_internal(&path.project_id).await?;

    let template = service
        .update_template(&path.template_id, body.into_inner())
        .await?;

    Ok(HttpResponse::Ok().json(ClassificationTemplateApiResponse::success_with_message(
        template,
        "Classification template updated successfully",
    )))
}

/// DELETE /api/projects/{id}/classification-templates/{template_id}
///
/// Delete a classification template.
pub async fn delete_classification_template(
    path: web::Path<ClassificationTemplatePath>,
    service: web::Data<ClassificationService>,
    project_service: web::Data<ProjectService>,
) -> Result<impl Responder, AppError> {
    // Verify project exists
    project_service.get_project_internal(&path.project_id).await?;

    service
        .delete_template(&path.template_id)
        .await?;

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "success": true,
        "message": "Classification template deleted successfully"
    })))
}

// ============================================================================
// CLASSIFICATION TESTING & EXECUTION
// ============================================================================

/// POST /api/projects/{id}/classification-templates/test
///
/// Test classification on a sample node.
pub async fn test_classification(
    path: web::Path<ProjectPath>,
    body: web::Json<TestClassificationRequest>,
    service: web::Data<ClassificationService>,
    project_service: web::Data<ProjectService>,
) -> Result<impl Responder, AppError> {
    // Verify project exists
    project_service.get_project_internal(&path.project_id).await?;

    let result = service
        .test_classification(&path.project_id, body.into_inner())
        .await?;

    Ok(HttpResponse::Ok().json(ClassificationTemplateApiResponse::success(result)))
}

/// POST /api/projects/{id}/classify
///
/// Run classification only (Step 1 of Two-Step Enrichment).
/// This endpoint allows running classification independently from enrichment.
pub async fn classify_node(
    path: web::Path<ProjectPath>,
    body: web::Json<ClassificationInput>,
    service: web::Data<ClassificationService>,
    project_service: web::Data<ProjectService>,
) -> Result<impl Responder, AppError> {
    // Verify project exists
    project_service.get_project_internal(&path.project_id).await?;

    let input = body.into_inner();
    let result = service
        .classify_node(&path.project_id, &input)
        .await?;

    Ok(HttpResponse::Ok().json(ClassificationTemplateApiResponse::success(result)))
}

/// Request to classify multiple nodes in batch
#[derive(Debug, Deserialize)]
pub struct BatchClassifyRequest {
    /// List of nodes to classify
    pub inputs: Vec<ClassificationInput>,
}

/// POST /api/projects/{id}/classify/batch
///
/// Run batch classification (Step 1 of Two-Step Enrichment for multiple nodes).
pub async fn classify_nodes_batch(
    path: web::Path<ProjectPath>,
    body: web::Json<BatchClassifyRequest>,
    service: web::Data<ClassificationService>,
    project_service: web::Data<ProjectService>,
) -> Result<impl Responder, AppError> {
    // Verify project exists
    project_service.get_project_internal(&path.project_id).await?;

    let mut results = Vec::new();
    let mut success_count = 0;
    let mut failed_count = 0;

    for input in body.into_inner().inputs {
        match service.classify_node(&path.project_id, &input).await {
            Ok(result) => {
                success_count += 1;
                results.push(serde_json::json!({
                    "qualified_name": input.qualified_name,
                    "result": result
                }));
            }
            Err(e) => {
                failed_count += 1;
                results.push(serde_json::json!({
                    "qualified_name": input.qualified_name,
                    "error": e.to_string()
                }));
            }
        }
    }

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "success": true,
        "data": {
            "results": results,
            "success_count": success_count,
            "failed_count": failed_count
        }
    })))
}

// ============================================================================
// ROUTE CONFIGURATION
// ============================================================================

/// Configure classification template routes.
///
/// Routes:
/// - GET  /api/projects/{id}/classifications - Get available classification values
/// - GET  /api/projects/{id}/classification-templates
/// - GET  /api/projects/{id}/classification-templates/{template_id}
/// - POST /api/projects/{id}/classification-templates
/// - PUT  /api/projects/{id}/classification-templates/{template_id}
/// - DELETE /api/projects/{id}/classification-templates/{template_id}
/// - POST /api/projects/{id}/classification-templates/test
/// - POST /api/projects/{id}/classify
/// - POST /api/projects/{id}/classify/batch
pub fn configure_routes(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/projects/{id}")
            .route(
                "/classifications",
                web::get().to(get_available_classifications),
            )
            .route(
                "/classification-templates",
                web::get().to(list_classification_templates),
            )
            .route(
                "/classification-templates",
                web::post().to(create_classification_template),
            )
            .route(
                "/classification-templates/test",
                web::post().to(test_classification),
            )
            .route(
                "/classification-templates/{template_id}",
                web::get().to(get_classification_template),
            )
            .route(
                "/classification-templates/{template_id}",
                web::put().to(update_classification_template),
            )
            .route(
                "/classification-templates/{template_id}",
                web::delete().to(delete_classification_template),
            )
            .route("/classify", web::post().to(classify_node))
            .route("/classify/batch", web::post().to(classify_nodes_batch)),
    );
}
