//! Project Rules API endpoints
//!
//! This module provides HTTP endpoints for managing project-specific YAML parsing rules:
//! - GET /api/projects/{id}/rules - List all rules
//! - POST /api/projects/{id}/rules - Create a rule
//! - GET /api/projects/{id}/rules/{rule_id} - Get a single rule
//! - PUT /api/projects/{id}/rules/{rule_id} - Update a rule
//! - DELETE /api/projects/{id}/rules/{rule_id} - Delete a rule
//! - PATCH /api/projects/{id}/rules/{rule_id}/toggle - Toggle enabled status
//! - POST /api/projects/{id}/rules/test - Test a rule against sample code
//! - POST /api/projects/{id}/rules/validate - Validate YAML syntax
//! - POST /api/projects/{id}/rules/import - Import rules from YAML
//! - GET /api/projects/{id}/rules/export - Export rules to YAML
//! - GET /api/rules/builtin - List builtin rules
//! - GET /api/rules/builtin/{language}/{rule_type} - Get specific builtin rule

use actix_web::{web, HttpResponse, Responder};
use log::{info, error, debug};

use crate::error::AppError;
use crate::models::{
    CreateProjectRuleRequest, UpdateProjectRuleRequest, ListProjectRulesQuery,
    TestProjectRuleRequest, ImportProjectRulesRequest, ToggleProjectRuleRequest,
};
use crate::services::{ProjectRuleService, ProjectService};

// ============================================================================
// PATH PARAMETERS
// ============================================================================

/// Path parameters for rule operations
#[derive(serde::Deserialize)]
pub struct ProjectRulePath {
    /// Project ID (maps to {id} in route)
    #[serde(rename = "id")]
    pub project_id: String,
    pub rule_id: String,
}

/// Path parameters for builtin rule operations
#[derive(serde::Deserialize)]
pub struct BuiltinRulePath {
    pub language: String,
    pub rule_type: String,
}

/// Query parameters for validation
#[derive(serde::Deserialize)]
pub struct ValidateQuery {
    pub language: String,
}

/// Query parameters for export
#[derive(serde::Deserialize)]
pub struct ExportQuery {
    pub language: Option<String>,
}

/// Query parameters for builtin rules
#[derive(serde::Deserialize)]
pub struct BuiltinRulesQuery {
    pub language: Option<String>,
}

/// Request body for validation
#[derive(serde::Deserialize)]
pub struct ValidateRequest {
    pub yaml_content: String,
    pub language: String,
}

// ============================================================================
// CRUD ENDPOINTS
// ============================================================================

/// GET /api/projects/{project_id}/rules
///
/// List all project rules with optional filters.
pub async fn list_rules(
    rule_service: web::Data<ProjectRuleService>,
    project_service: web::Data<ProjectService>,
    user_id: web::ReqData<String>,
    path: web::Path<String>,
    query: web::Query<ListProjectRulesQuery>,
) -> Result<impl Responder, AppError> {
    let project_id = path.into_inner();
    info!("[PROJECT_RULES] list_rules called - project_id: {}, user_id: {}", project_id, user_id.as_str());
    debug!("[PROJECT_RULES] list_rules query params: {:?}", query);

    // Validate project exists and user owns it
    info!("[PROJECT_RULES] Checking project ownership...");
    match project_service.get_project(&user_id, &project_id).await {
        Ok(project) => {
            info!("[PROJECT_RULES] Project found: {}", project.name);
        }
        Err(e) => {
            error!("[PROJECT_RULES] Project validation failed: {:?}", e);
            return Err(e);
        }
    }

    // Get rules
    info!("[PROJECT_RULES] Fetching rules from database...");
    match rule_service.list_rules(&project_id, query.into_inner()).await {
        Ok(rules) => {
            info!("[PROJECT_RULES] Found {} rules", rules.len());
            Ok(HttpResponse::Ok().json(serde_json::json!({
                "rules": rules,
                "total": rules.len()
            })))
        }
        Err(e) => {
            error!("[PROJECT_RULES] Failed to list rules: {:?}", e);
            Err(e)
        }
    }
}

/// GET /api/projects/{project_id}/rules/grouped
///
/// List all project rules grouped by language and type.
pub async fn list_grouped_rules(
    rule_service: web::Data<ProjectRuleService>,
    project_service: web::Data<ProjectService>,
    user_id: web::ReqData<String>,
    path: web::Path<String>,
) -> Result<impl Responder, AppError> {
    let project_id = path.into_inner();
    info!("[PROJECT_RULES] list_grouped_rules called - project_id: {}, user_id: {}", project_id, user_id.as_str());

    // Validate project exists and user owns it
    match project_service.get_project(&user_id, &project_id).await {
        Ok(project) => {
            info!("[PROJECT_RULES] Project found: {}", project.name);
        }
        Err(e) => {
            error!("[PROJECT_RULES] Project validation failed: {:?}", e);
            return Err(e);
        }
    }

    // Get grouped rules
    info!("[PROJECT_RULES] Fetching grouped rules...");
    match rule_service.list_grouped_rules(&project_id).await {
        Ok(grouped) => {
            info!("[PROJECT_RULES] Grouped rules fetched successfully");
            Ok(HttpResponse::Ok().json(grouped))
        }
        Err(e) => {
            error!("[PROJECT_RULES] Failed to list grouped rules: {:?}", e);
            Err(e)
        }
    }
}

/// POST /api/projects/{project_id}/rules
///
/// Create a new project rule.
pub async fn create_rule(
    rule_service: web::Data<ProjectRuleService>,
    project_service: web::Data<ProjectService>,
    user_id: web::ReqData<String>,
    path: web::Path<String>,
    request: web::Json<CreateProjectRuleRequest>,
) -> Result<impl Responder, AppError> {
    let project_id = path.into_inner();

    // Validate project exists and user owns it
    let _ = project_service.get_project(&user_id, &project_id).await?;

    // Create rule
    let rule = rule_service.create_rule(&project_id, &user_id, request.into_inner()).await?;

    Ok(HttpResponse::Created().json(serde_json::json!({
        "rule": rule,
        "message": "Rule created successfully"
    })))
}

/// GET /api/projects/{project_id}/rules/{rule_id}
///
/// Get a single project rule by ID.
pub async fn get_rule(
    rule_service: web::Data<ProjectRuleService>,
    project_service: web::Data<ProjectService>,
    user_id: web::ReqData<String>,
    path: web::Path<ProjectRulePath>,
) -> Result<impl Responder, AppError> {
    let params = path.into_inner();

    // Validate project exists and user owns it
    let _ = project_service.get_project(&user_id, &params.project_id).await?;

    // Get rule
    let rule = rule_service.get_rule(&params.project_id, &params.rule_id).await?;

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "rule": rule
    })))
}

/// PUT /api/projects/{project_id}/rules/{rule_id}
///
/// Update a project rule.
pub async fn update_rule(
    rule_service: web::Data<ProjectRuleService>,
    project_service: web::Data<ProjectService>,
    user_id: web::ReqData<String>,
    path: web::Path<ProjectRulePath>,
    request: web::Json<UpdateProjectRuleRequest>,
) -> Result<impl Responder, AppError> {
    let params = path.into_inner();

    // Validate project exists and user owns it
    let _ = project_service.get_project(&user_id, &params.project_id).await?;

    // Update rule
    let rule = rule_service.update_rule(
        &params.project_id,
        &params.rule_id,
        request.into_inner(),
    ).await?;

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "rule": rule,
        "message": "Rule updated successfully"
    })))
}

/// DELETE /api/projects/{project_id}/rules/{rule_id}
///
/// Delete a project rule.
pub async fn delete_rule(
    rule_service: web::Data<ProjectRuleService>,
    project_service: web::Data<ProjectService>,
    user_id: web::ReqData<String>,
    path: web::Path<ProjectRulePath>,
) -> Result<impl Responder, AppError> {
    let params = path.into_inner();

    // Validate project exists and user owns it
    let _ = project_service.get_project(&user_id, &params.project_id).await?;

    // Delete rule
    rule_service.delete_rule(&params.project_id, &params.rule_id).await?;

    Ok(HttpResponse::NoContent().finish())
}

/// PATCH /api/projects/{project_id}/rules/{rule_id}/toggle
///
/// Toggle a project rule's enabled status.
pub async fn toggle_rule(
    rule_service: web::Data<ProjectRuleService>,
    project_service: web::Data<ProjectService>,
    user_id: web::ReqData<String>,
    path: web::Path<ProjectRulePath>,
    request: web::Json<ToggleProjectRuleRequest>,
) -> Result<impl Responder, AppError> {
    let params = path.into_inner();

    // Validate project exists and user owns it
    let _ = project_service.get_project(&user_id, &params.project_id).await?;

    // Toggle rule
    let rule = rule_service.toggle_rule(
        &params.project_id,
        &params.rule_id,
        request.into_inner(),
    ).await?;

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "rule": rule,
        "message": format!("Rule {} {}", rule.rule_id, if rule.is_enabled { "enabled" } else { "disabled" })
    })))
}

// ============================================================================
// TESTING & VALIDATION ENDPOINTS
// ============================================================================

/// POST /api/projects/{project_id}/rules/test
///
/// Test a rule against sample code without saving.
pub async fn test_rule(
    rule_service: web::Data<ProjectRuleService>,
    project_service: web::Data<ProjectService>,
    user_id: web::ReqData<String>,
    path: web::Path<String>,
    request: web::Json<TestProjectRuleRequest>,
) -> Result<impl Responder, AppError> {
    let project_id = path.into_inner();

    // Validate project exists and user owns it
    let _ = project_service.get_project(&user_id, &project_id).await?;

    // Test rule
    let result = rule_service.test_rule(request.into_inner()).await?;

    Ok(HttpResponse::Ok().json(result))
}

/// POST /api/projects/{project_id}/rules/validate
///
/// Validate YAML syntax without saving.
pub async fn validate_yaml(
    rule_service: web::Data<ProjectRuleService>,
    project_service: web::Data<ProjectService>,
    user_id: web::ReqData<String>,
    path: web::Path<String>,
    request: web::Json<ValidateRequest>,
) -> Result<impl Responder, AppError> {
    let project_id = path.into_inner();

    // Validate project exists and user owns it
    let _ = project_service.get_project(&user_id, &project_id).await?;

    // Validate YAML
    let result = rule_service.validate_yaml(&request.yaml_content, &request.language).await?;

    Ok(HttpResponse::Ok().json(result))
}

// ============================================================================
// IMPORT/EXPORT ENDPOINTS
// ============================================================================

/// POST /api/projects/{project_id}/rules/import
///
/// Import rules from YAML content.
pub async fn import_rules(
    rule_service: web::Data<ProjectRuleService>,
    project_service: web::Data<ProjectService>,
    user_id: web::ReqData<String>,
    path: web::Path<String>,
    request: web::Json<ImportProjectRulesRequest>,
) -> Result<impl Responder, AppError> {
    let project_id = path.into_inner();

    // Validate project exists and user owns it
    let _ = project_service.get_project(&user_id, &project_id).await?;

    // Import rules
    let result = rule_service.import_rules(&project_id, &user_id, request.into_inner()).await?;

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "result": result,
        "message": format!("Imported {} rules, skipped {}", result.imported, result.skipped)
    })))
}

/// GET /api/projects/{project_id}/rules/export
///
/// Export rules to YAML format.
pub async fn export_rules(
    rule_service: web::Data<ProjectRuleService>,
    project_service: web::Data<ProjectService>,
    user_id: web::ReqData<String>,
    path: web::Path<String>,
    query: web::Query<ExportQuery>,
) -> Result<impl Responder, AppError> {
    let project_id = path.into_inner();

    // Validate project exists and user owns it
    let _ = project_service.get_project(&user_id, &project_id).await?;

    // Export rules
    let yaml_content = rule_service.export_rules(
        &project_id,
        query.language.as_deref(),
    ).await?;

    Ok(HttpResponse::Ok()
        .content_type("text/yaml")
        .body(yaml_content))
}

// ============================================================================
// BUILTIN RULES ENDPOINTS
// ============================================================================

/// GET /api/rules/builtin
///
/// List all builtin rules (read-only reference).
pub async fn list_builtin_rules(
    rule_service: web::Data<ProjectRuleService>,
    query: web::Query<BuiltinRulesQuery>,
) -> Result<impl Responder, AppError> {
    let rules = rule_service.list_builtin_rules(query.language.as_deref()).await?;

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "rules": rules,
        "total": rules.len()
    })))
}

/// GET /api/rules/builtin/{language}/{rule_type}
///
/// Get a specific builtin rule.
pub async fn get_builtin_rule(
    rule_service: web::Data<ProjectRuleService>,
    path: web::Path<BuiltinRulePath>,
) -> Result<impl Responder, AppError> {
    let params = path.into_inner();

    let rule = rule_service.get_builtin_rule(&params.language, &params.rule_type).await?;

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "rule": rule
    })))
}

// ============================================================================
// ROUTE CONFIGURATION
// ============================================================================

/// Configure project rules routes under /api/projects/{id}/rules
pub fn configure_project_rules(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/projects/{id}/rules")
            .route("", web::get().to(list_rules))
            .route("", web::post().to(create_rule))
            .route("/grouped", web::get().to(list_grouped_rules))
            .route("/test", web::post().to(test_rule))
            .route("/validate", web::post().to(validate_yaml))
            .route("/import", web::post().to(import_rules))
            .route("/export", web::get().to(export_rules))
            .route("/{rule_id}", web::get().to(get_rule))
            .route("/{rule_id}", web::put().to(update_rule))
            .route("/{rule_id}", web::delete().to(delete_rule))
            .route("/{rule_id}/toggle", web::patch().to(toggle_rule))
    );
}

/// Configure builtin rules routes under /api/rules/builtin
pub fn configure_builtin_rules(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/rules/builtin")
            .route("", web::get().to(list_builtin_rules))
            .route("/{language}/{rule_type}", web::get().to(get_builtin_rule))
    );
}
