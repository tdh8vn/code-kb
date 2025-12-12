//! System Prompt API endpoints (P5-024, P5-023, P5-025)
//!
//! This module provides HTTP endpoints for project system prompt management:
//! - GET /api/projects/{id}/system-prompt - Get active system prompt
//! - POST /api/projects/{id}/system-prompt - Create a new system prompt
//! - PUT /api/projects/{id}/system-prompt/{prompt_id} - Update system prompt
//! - DELETE /api/projects/{id}/system-prompt/{prompt_id} - Delete system prompt
//! - GET /api/projects/{id}/system-prompt/versions - List all versions
//! - POST /api/projects/{id}/system-prompt/{prompt_id}/activate - Activate a version
//! - GET /api/system-prompt/templates - List available templates
//! - GET /api/system-prompt/templates/{id} - Get template details
//! - POST /api/projects/{id}/system-prompt/from-template - Create from template
//! - POST /api/projects/{id}/system-prompt/generate - LLM-assisted prompt generation (P5-023)
//! - GET /api/projects/{id}/system-prompt/staleness - Check prompt staleness (P5-025)

use actix_web::{web, HttpResponse, Responder};
use serde::{Deserialize, Serialize};

use crate::ai::{GeneratePromptRequest, PromptGenerator};
use crate::error::AppError;
use crate::models::{
    CreateFromTemplateRequest, CreateSystemPromptRequest, UpdateSystemPromptRequest,
};
use crate::services::{StalenessService, SystemPromptService};

/// Path parameters for system prompt operations
#[derive(Debug, Deserialize)]
pub struct PromptPath {
    /// Project ID (maps to {id} in route)
    #[serde(rename = "id")]
    pub project_id: String,
    /// System prompt ID
    pub prompt_id: String,
}

/// Path parameters for template operations
#[derive(Debug, Deserialize)]
pub struct TemplatePath {
    /// Template ID
    pub template_id: String,
}

/// Response wrapper for system prompt operations
#[derive(Debug, Serialize)]
pub struct SystemPromptApiResponse<T> {
    pub success: bool,
    pub data: Option<T>,
    pub message: Option<String>,
}

impl<T> SystemPromptApiResponse<T> {
    fn success(data: T) -> Self {
        SystemPromptApiResponse {
            success: true,
            data: Some(data),
            message: None,
        }
    }

    fn success_with_message(data: T, message: &str) -> Self {
        SystemPromptApiResponse {
            success: true,
            data: Some(data),
            message: Some(message.to_string()),
        }
    }
}

/// GET /api/projects/{project_id}/system-prompt
///
/// Get the active system prompt for the project.
pub async fn get_active_prompt(
    system_prompt_service: web::Data<SystemPromptService>,
    path: web::Path<String>,
) -> Result<impl Responder, AppError> {
    let project_id = path.into_inner();
    let prompt = system_prompt_service.get_active_prompt(&project_id).await?;

    match prompt {
        Some(p) => {
            let message = if p.is_stale {
                Some("This prompt may be out of date. The codebase has changed since it was last updated.")
            } else {
                None
            };
            Ok(HttpResponse::Ok().json(SystemPromptApiResponse {
                success: true,
                data: Some(p),
                message: message.map(String::from),
            }))
        }
        None => Ok(HttpResponse::Ok().json(serde_json::json!({
            "success": true,
            "data": null,
            "message": "No system prompt found for this project. Create one using POST or use a template."
        }))),
    }
}

/// POST /api/projects/{project_id}/system-prompt
///
/// Create a new system prompt for the project.
pub async fn create_prompt(
    system_prompt_service: web::Data<SystemPromptService>,
    path: web::Path<String>,
    user_id: web::ReqData<String>,
    request: web::Json<CreateSystemPromptRequest>,
) -> Result<impl Responder, AppError> {
    let project_id = path.into_inner();
    let prompt = system_prompt_service
        .create_prompt(&project_id, &user_id, request.into_inner())
        .await?;

    Ok(HttpResponse::Created().json(SystemPromptApiResponse::success(prompt)))
}

/// GET /api/projects/{project_id}/system-prompt/{prompt_id}
///
/// Get a specific system prompt by ID.
pub async fn get_prompt_by_id(
    system_prompt_service: web::Data<SystemPromptService>,
    path: web::Path<PromptPath>,
) -> Result<impl Responder, AppError> {
    let params = path.into_inner();
    let prompt = system_prompt_service
        .get_prompt_by_id(&params.project_id, &params.prompt_id)
        .await?;

    Ok(HttpResponse::Ok().json(SystemPromptApiResponse::success(prompt)))
}

/// PUT /api/projects/{project_id}/system-prompt/{prompt_id}
///
/// Update a system prompt.
pub async fn update_prompt(
    system_prompt_service: web::Data<SystemPromptService>,
    path: web::Path<PromptPath>,
    user_id: web::ReqData<String>,
    request: web::Json<UpdateSystemPromptRequest>,
) -> Result<impl Responder, AppError> {
    let params = path.into_inner();
    let prompt = system_prompt_service
        .update_prompt(
            &params.project_id,
            &params.prompt_id,
            &user_id,
            request.into_inner(),
        )
        .await?;

    Ok(HttpResponse::Ok().json(SystemPromptApiResponse::success(prompt)))
}

/// DELETE /api/projects/{project_id}/system-prompt/{prompt_id}
///
/// Delete a system prompt.
pub async fn delete_prompt(
    system_prompt_service: web::Data<SystemPromptService>,
    path: web::Path<PromptPath>,
) -> Result<impl Responder, AppError> {
    let params = path.into_inner();
    system_prompt_service
        .delete_prompt(&params.project_id, &params.prompt_id)
        .await?;

    Ok(HttpResponse::NoContent().finish())
}

/// GET /api/projects/{project_id}/system-prompt/versions
///
/// List all system prompt versions for the project.
pub async fn list_versions(
    system_prompt_service: web::Data<SystemPromptService>,
    path: web::Path<String>,
) -> Result<impl Responder, AppError> {
    let project_id = path.into_inner();
    let versions = system_prompt_service.list_versions(&project_id).await?;

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "success": true,
        "data": {
            "versions": versions,
            "count": versions.len()
        }
    })))
}

/// POST /api/projects/{project_id}/system-prompt/{prompt_id}/activate
///
/// Activate a specific system prompt version.
pub async fn activate_version(
    system_prompt_service: web::Data<SystemPromptService>,
    path: web::Path<PromptPath>,
) -> Result<impl Responder, AppError> {
    let params = path.into_inner();
    let prompt = system_prompt_service
        .activate_version(&params.project_id, &params.prompt_id)
        .await?;

    Ok(HttpResponse::Ok().json(SystemPromptApiResponse::success_with_message(
        prompt,
        "System prompt activated successfully",
    )))
}

/// GET /api/system-prompt/templates
///
/// List available system prompt templates.
pub async fn list_system_prompt_templates(
    system_prompt_service: web::Data<SystemPromptService>,
) -> Result<impl Responder, AppError> {
    let templates = system_prompt_service.list_templates().await?;

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "success": true,
        "data": {
            "templates": templates,
            "count": templates.len()
        }
    })))
}

/// GET /api/system-prompt/templates/{template_id}
///
/// Get a template by ID.
pub async fn get_system_prompt_template(
    system_prompt_service: web::Data<SystemPromptService>,
    path: web::Path<TemplatePath>,
) -> Result<impl Responder, AppError> {
    let template = system_prompt_service
        .get_template(&path.template_id)
        .await?;

    Ok(HttpResponse::Ok().json(SystemPromptApiResponse::success(template)))
}

/// POST /api/projects/{project_id}/system-prompt/from-template
///
/// Create a system prompt from a template.
pub async fn create_from_template(
    system_prompt_service: web::Data<SystemPromptService>,
    path: web::Path<String>,
    user_id: web::ReqData<String>,
    request: web::Json<CreateFromTemplateRequest>,
) -> Result<impl Responder, AppError> {
    let project_id = path.into_inner();
    let prompt = system_prompt_service
        .create_from_template(&project_id, &user_id, request.into_inner())
        .await?;

    Ok(HttpResponse::Created().json(SystemPromptApiResponse::success_with_message(
        prompt,
        "System prompt created from template successfully",
    )))
}

/// POST /api/projects/{project_id}/system-prompt/generate (P5-023)
///
/// Generate a system prompt using LLM analysis of the codebase.
///
/// This endpoint analyzes the project's codebase structure and generates
/// a context-aware system prompt using an LLM.
pub async fn generate_prompt(
    prompt_generator: web::Data<PromptGenerator>,
    path: web::Path<String>,
    request: web::Json<GeneratePromptRequest>,
) -> Result<impl Responder, AppError> {
    let project_id = path.into_inner();
    let response = prompt_generator
        .generate_prompt(&project_id, request.into_inner())
        .await?;

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "success": true,
        "data": response,
        "message": "System prompt generated successfully. Review and adjust as needed before saving."
    })))
}

/// GET /api/projects/{project_id}/system-prompt/staleness (P5-025)
///
/// Check if the system prompt is stale due to codebase changes.
///
/// Returns staleness level, reason, and recommendations.
pub async fn check_staleness(
    staleness_service: web::Data<StalenessService>,
    path: web::Path<String>,
) -> Result<impl Responder, AppError> {
    let project_id = path.into_inner();
    let report = staleness_service.get_staleness_report(&project_id).await?;

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "success": true,
        "data": report,
        "message": if report.staleness.is_stale {
            report.staleness.recommendation.as_deref().unwrap_or("Consider regenerating the system prompt")
        } else {
            "System prompt is up to date"
        }
    })))
}

/// Configure system prompt routes
pub fn configure_system_prompts(cfg: &mut web::ServiceConfig) {
    // Template routes (no project context required)
    cfg.service(
        web::scope("/system-prompt/templates")
            .route("", web::get().to(list_system_prompt_templates))
            .route("/{template_id}", web::get().to(get_system_prompt_template)),
    );

    // Project-specific routes
    cfg.service(
        web::scope("/projects/{project_id}/system-prompt")
            // Special routes (must come before /{prompt_id})
            .route("/versions", web::get().to(list_versions))
            .route("/from-template", web::post().to(create_from_template))
            .route("/generate", web::post().to(generate_prompt)) // P5-023
            .route("/staleness", web::get().to(check_staleness)) // P5-025
            // CRUD endpoints
            .route("", web::get().to(get_active_prompt))
            .route("", web::post().to(create_prompt))
            .route("/{prompt_id}", web::get().to(get_prompt_by_id))
            .route("/{prompt_id}", web::put().to(update_prompt))
            .route("/{prompt_id}", web::delete().to(delete_prompt))
            .route("/{prompt_id}/activate", web::post().to(activate_version)),
    );
}
