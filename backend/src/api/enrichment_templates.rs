//! Enrichment Template API endpoints (P5-029)
//!
//! This module provides HTTP endpoints for enrichment template management:
//! - GET /api/enrichment-templates/defaults - List default templates
//! - GET /api/enrichment-templates/defaults/{id} - Get default template
//! - GET /api/projects/{id}/enrichment-templates - List project templates
//! - GET /api/projects/{id}/enrichment-templates/{template_id} - Get template
//! - GET /api/projects/{id}/enrichment-templates/active/{entity_type} - Get active template for entity type
//! - POST /api/projects/{id}/enrichment-templates - Create template
//! - POST /api/projects/{id}/enrichment-templates/from-default - Create from default
//! - PUT /api/projects/{id}/enrichment-templates/{template_id} - Update template
//! - DELETE /api/projects/{id}/enrichment-templates/{template_id} - Delete template
//! - POST /api/projects/{id}/enrichment-templates/{template_id}/activate - Activate template

use actix_web::{web, HttpResponse, Responder};
use serde::{Deserialize, Serialize};

use crate::error::AppError;
use crate::models::{
    CreateEnrichmentTemplateRequest, CreateFromDefaultRequest, EnrichmentEntityType,
    ListTemplatesQuery, UpdateEnrichmentTemplateRequest,
};
use crate::services::EnrichmentTemplateService;

/// Path parameters for enrichment template operations
#[derive(Debug, Deserialize)]
pub struct EnrichmentTemplatePath {
    /// Project ID
    pub project_id: String,
    /// Template ID
    pub template_id: String,
}

/// Path parameters for default template operations
#[derive(Debug, Deserialize)]
pub struct DefaultTemplatePath {
    /// Template ID
    pub template_id: String,
}

/// Path parameters for active template by entity type
#[derive(Debug, Deserialize)]
pub struct ActiveTemplatePath {
    /// Project ID
    pub project_id: String,
    /// Entity type
    pub entity_type: String,
}

/// Response wrapper for enrichment template operations
#[derive(Debug, Serialize)]
pub struct EnrichmentTemplateApiResponse<T> {
    pub success: bool,
    pub data: Option<T>,
    pub message: Option<String>,
}

impl<T> EnrichmentTemplateApiResponse<T> {
    fn success(data: T) -> Self {
        EnrichmentTemplateApiResponse {
            success: true,
            data: Some(data),
            message: None,
        }
    }

    fn success_with_message(data: T, message: &str) -> Self {
        EnrichmentTemplateApiResponse {
            success: true,
            data: Some(data),
            message: Some(message.to_string()),
        }
    }
}

// ============================================================================
// DEFAULT TEMPLATES
// ============================================================================

/// GET /api/enrichment-templates/defaults
///
/// List all default enrichment templates.
pub async fn list_default_templates(
    service: web::Data<EnrichmentTemplateService>,
) -> Result<impl Responder, AppError> {
    let templates = service.list_default_templates().await?;

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "success": true,
        "data": {
            "templates": templates,
            "count": templates.len()
        }
    })))
}

/// GET /api/enrichment-templates/defaults/{template_id}
///
/// Get a default template by ID.
pub async fn get_default_template(
    service: web::Data<EnrichmentTemplateService>,
    path: web::Path<DefaultTemplatePath>,
) -> Result<impl Responder, AppError> {
    let template = service.get_default_template(&path.template_id).await?;

    Ok(HttpResponse::Ok().json(EnrichmentTemplateApiResponse::success(template)))
}

// ============================================================================
// PROJECT TEMPLATES
// ============================================================================

/// GET /api/projects/{project_id}/enrichment-templates
///
/// List all enrichment templates for a project.
pub async fn list_templates(
    service: web::Data<EnrichmentTemplateService>,
    path: web::Path<String>,
    query: web::Query<ListTemplatesQuery>,
) -> Result<impl Responder, AppError> {
    let project_id = path.into_inner();
    let templates = service.list_templates(&project_id, query.into_inner()).await?;

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "success": true,
        "data": {
            "templates": templates,
            "count": templates.len()
        }
    })))
}

/// GET /api/projects/{project_id}/enrichment-templates/{template_id}
///
/// Get a specific template by ID.
pub async fn get_template(
    service: web::Data<EnrichmentTemplateService>,
    path: web::Path<EnrichmentTemplatePath>,
) -> Result<impl Responder, AppError> {
    let params = path.into_inner();
    let template = service
        .get_template_by_id(&params.project_id, &params.template_id)
        .await?;

    Ok(HttpResponse::Ok().json(EnrichmentTemplateApiResponse::success(template)))
}

/// GET /api/projects/{project_id}/enrichment-templates/active/{entity_type}
///
/// Get the active template for a specific entity type.
pub async fn get_active_template(
    service: web::Data<EnrichmentTemplateService>,
    path: web::Path<ActiveTemplatePath>,
) -> Result<impl Responder, AppError> {
    let params = path.into_inner();
    let entity_type: EnrichmentEntityType = params
        .entity_type
        .parse()
        .map_err(|_| AppError::BadRequest(format!("Invalid entity type: {}", params.entity_type)))?;

    let template = service
        .get_active_template(&params.project_id, entity_type)
        .await?;

    Ok(HttpResponse::Ok().json(EnrichmentTemplateApiResponse::success(template)))
}

/// POST /api/projects/{project_id}/enrichment-templates
///
/// Create a new enrichment template.
pub async fn create_template(
    service: web::Data<EnrichmentTemplateService>,
    path: web::Path<String>,
    request: web::Json<CreateEnrichmentTemplateRequest>,
) -> Result<impl Responder, AppError> {
    let project_id = path.into_inner();
    let template = service
        .create_template(&project_id, request.into_inner())
        .await?;

    Ok(HttpResponse::Created().json(EnrichmentTemplateApiResponse::success_with_message(
        template,
        "Enrichment template created successfully",
    )))
}

/// POST /api/projects/{project_id}/enrichment-templates/from-default
///
/// Create a template from a default template.
pub async fn create_from_default(
    service: web::Data<EnrichmentTemplateService>,
    path: web::Path<String>,
    request: web::Json<CreateFromDefaultRequest>,
) -> Result<impl Responder, AppError> {
    let project_id = path.into_inner();
    let template = service
        .create_from_default(&project_id, request.into_inner())
        .await?;

    Ok(HttpResponse::Created().json(EnrichmentTemplateApiResponse::success_with_message(
        template,
        "Template created from default successfully",
    )))
}

/// PUT /api/projects/{project_id}/enrichment-templates/{template_id}
///
/// Update an existing template.
pub async fn update_template(
    service: web::Data<EnrichmentTemplateService>,
    path: web::Path<EnrichmentTemplatePath>,
    request: web::Json<UpdateEnrichmentTemplateRequest>,
) -> Result<impl Responder, AppError> {
    let params = path.into_inner();
    let template = service
        .update_template(&params.project_id, &params.template_id, request.into_inner())
        .await?;

    Ok(HttpResponse::Ok().json(EnrichmentTemplateApiResponse::success_with_message(
        template,
        "Template updated successfully",
    )))
}

/// DELETE /api/projects/{project_id}/enrichment-templates/{template_id}
///
/// Delete a template.
pub async fn delete_template(
    service: web::Data<EnrichmentTemplateService>,
    path: web::Path<EnrichmentTemplatePath>,
) -> Result<impl Responder, AppError> {
    let params = path.into_inner();
    service
        .delete_template(&params.project_id, &params.template_id)
        .await?;

    Ok(HttpResponse::NoContent().finish())
}

/// POST /api/projects/{project_id}/enrichment-templates/{template_id}/activate
///
/// Activate a template (deactivates others of same entity type).
pub async fn activate_template(
    service: web::Data<EnrichmentTemplateService>,
    path: web::Path<EnrichmentTemplatePath>,
) -> Result<impl Responder, AppError> {
    let params = path.into_inner();
    let template = service
        .activate_template(&params.project_id, &params.template_id)
        .await?;

    Ok(HttpResponse::Ok().json(EnrichmentTemplateApiResponse::success_with_message(
        template,
        "Template activated successfully",
    )))
}

/// GET /api/projects/{project_id}/enrichment-templates/{template_id}/schema
///
/// Get the JSON schema for template output.
pub async fn get_template_schema(
    service: web::Data<EnrichmentTemplateService>,
    path: web::Path<EnrichmentTemplatePath>,
) -> Result<impl Responder, AppError> {
    let params = path.into_inner();
    let template = service
        .get_template_by_id(&params.project_id, &params.template_id)
        .await?;

    let schema = service.generate_output_schema(&template);

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "success": true,
        "data": {
            "template_id": template.id,
            "entity_type": template.entity_type,
            "json_schema": schema
        }
    })))
}

// ============================================================================
// ROUTE CONFIGURATION
// ============================================================================

/// Configure enrichment template routes
pub fn configure(cfg: &mut web::ServiceConfig) {
    // Default templates routes (no project context)
    cfg.service(
        web::scope("/enrichment-templates/defaults")
            .route("", web::get().to(list_default_templates))
            .route("/{template_id}", web::get().to(get_default_template)),
    );

    // Project-specific routes
    cfg.service(
        web::scope("/projects/{project_id}/enrichment-templates")
            // Special routes (must come before /{template_id})
            .route("/from-default", web::post().to(create_from_default))
            .route("/active/{entity_type}", web::get().to(get_active_template))
            // CRUD endpoints
            .route("", web::get().to(list_templates))
            .route("", web::post().to(create_template))
            .route("/{template_id}", web::get().to(get_template))
            .route("/{template_id}", web::put().to(update_template))
            .route("/{template_id}", web::delete().to(delete_template))
            .route("/{template_id}/activate", web::post().to(activate_template))
            .route("/{template_id}/schema", web::get().to(get_template_schema)),
    );
}
