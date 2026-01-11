//! Project API endpoints (P3-002)
//!
//! This module provides HTTP endpoints for project management:
//! - POST /api/projects - Create a new project
//! - GET /api/projects - List user's projects
//! - GET /api/projects/{id} - Get project by ID
//! - PUT /api/projects/{id} - Update project
//! - DELETE /api/projects/{id} - Delete project (soft delete)

use actix_web::{web, HttpResponse, Responder};
use serde::{Deserialize, Serialize};

use crate::error::AppError;
use crate::models::{CreateProjectRequest, ProjectResponse, ProjectStatus, UpdateProjectRequest};
use crate::models::{CreateProjectTokenRequest, ProjectTokenListResponse, ProjectTokenResponse};
use crate::services::{ListProjectsQuery, ProjectListResponse, ProjectService, EnrichmentPlanService, ProjectTokenService};
use crate::models::enrichment_plan::EnrichmentPlanResponse;

/// Query parameters for listing projects (from URL query string).
#[derive(Debug, Deserialize)]
pub struct ListProjectsQueryParams {
    /// Filter by status (created, uploading, uploaded, indexing, indexed, error).
    pub status: Option<String>,
    /// Limit number of results (default: 50, max: 100).
    pub limit: Option<i32>,
    /// Offset for pagination.
    pub offset: Option<i32>,
    /// Order by field (created_at, updated_at, name).
    pub order_by: Option<String>,
    /// Order direction (asc, desc).
    pub order_dir: Option<String>,
}

impl ListProjectsQueryParams {
    /// Convert query params to service query.
    fn into_service_query(self) -> ListProjectsQuery {
        ListProjectsQuery {
            status: self.status.and_then(|s| parse_project_status(&s)),
            limit: self.limit,
            offset: self.offset,
            order_by: self.order_by,
            order_dir: self.order_dir,
        }
    }
}

/// Parse status string to ProjectStatus enum.
fn parse_project_status(s: &str) -> Option<ProjectStatus> {
    match s.to_lowercase().as_str() {
        "created" => Some(ProjectStatus::Created),
        "uploading" => Some(ProjectStatus::Uploading),
        "uploaded" => Some(ProjectStatus::Uploaded),
        "indexing" => Some(ProjectStatus::Indexing),
        "indexed" => Some(ProjectStatus::Indexed),
        "error" => Some(ProjectStatus::Error),
        "deleted" => Some(ProjectStatus::Deleted),
        _ => None,
    }
}

/// Response for paginated project list (JSON serializable).
#[derive(Debug, Serialize)]
pub struct ProjectListApiResponse {
    /// List of projects.
    pub projects: Vec<ProjectResponse>,
    /// Total count of projects matching the query.
    pub total: i64,
    /// Current page limit.
    pub limit: i32,
    /// Current offset.
    pub offset: i32,
}

impl From<ProjectListResponse> for ProjectListApiResponse {
    fn from(r: ProjectListResponse) -> Self {
        ProjectListApiResponse {
            projects: r.projects,
            total: r.total,
            limit: r.limit,
            offset: r.offset,
        }
    }
}

/// POST /api/projects
///
/// Create a new project.
///
/// Request body:
/// ```json
/// {
///     "name": "My Project",
///     "description": "Optional description"
/// }
/// ```
///
/// Response: 201 Created with ProjectResponse
pub async fn create_project(
    project_service: web::Data<ProjectService>,
    user_id: web::ReqData<String>, // Injected by JWT middleware
    request: web::Json<CreateProjectRequest>,
) -> Result<impl Responder, AppError> {
    let project = project_service
        .create_project(&user_id, request.into_inner())
        .await?;

    // Return wrapped response matching frontend's expected format
    Ok(HttpResponse::Created().json(serde_json::json!({
        "project": project
    })))
}

/// GET /api/projects
///
/// List all projects for the authenticated user.
///
/// Query parameters:
/// - status: Filter by status (created, uploading, uploaded, indexing, indexed, error)
/// - limit: Number of results (default: 50, max: 100)
/// - offset: Pagination offset
/// - order_by: Sort field (created_at, updated_at, name)
/// - order_dir: Sort direction (asc, desc)
///
/// Response: 200 OK with ProjectListApiResponse
pub async fn list_projects(
    project_service: web::Data<ProjectService>,
    user_id: web::ReqData<String>,
    query: web::Query<ListProjectsQueryParams>,
) -> Result<impl Responder, AppError> {
    let service_query = query.into_inner().into_service_query();
    let result = project_service
        .list_projects(&user_id, Some(service_query))
        .await?;

    Ok(HttpResponse::Ok().json(ProjectListApiResponse::from(result)))
}

/// GET /api/projects/{id}
///
/// Get a project by ID.
///
/// Response: 200 OK with ProjectDetailResponse, or 404 Not Found
pub async fn get_project(
    project_service: web::Data<ProjectService>,
    user_id: web::ReqData<String>,
    path: web::Path<String>,
) -> Result<impl Responder, AppError> {
    let project_id = path.into_inner();
    let project = project_service.get_project(&user_id, &project_id).await?;

    // Return wrapped response matching frontend's ProjectResponse interface
    Ok(HttpResponse::Ok().json(serde_json::json!({
        "project": project,
        "config": null,
        "latest_job": null
    })))
}

/// PUT /api/projects/{id}
///
/// Update a project.
///
/// Request body (all fields optional):
/// ```json
/// {
///     "name": "New Name",
///     "description": "New description",
///     "status": "indexing"
/// }
/// ```
///
/// Response: 200 OK with updated ProjectResponse
pub async fn update_project(
    project_service: web::Data<ProjectService>,
    user_id: web::ReqData<String>,
    path: web::Path<String>,
    request: web::Json<UpdateProjectRequest>,
) -> Result<impl Responder, AppError> {
    let project_id = path.into_inner();
    let project = project_service
        .update_project(&user_id, &project_id, request.into_inner())
        .await?;

    // Return wrapped response matching frontend's expected format
    Ok(HttpResponse::Ok().json(serde_json::json!({
        "project": project
    })))
}

/// DELETE /api/projects/{id}
///
/// Soft delete a project (sets status to 'deleted').
///
/// Response: 204 No Content
pub async fn delete_project(
    project_service: web::Data<ProjectService>,
    user_id: web::ReqData<String>,
    path: web::Path<String>,
) -> Result<impl Responder, AppError> {
    let project_id = path.into_inner();
    project_service.delete_project(&user_id, &project_id).await?;

    Ok(HttpResponse::NoContent().finish())
}

/// GET /api/projects/{id}/status
///
/// Get project status (lightweight endpoint for polling).
///
/// Response: 200 OK with status object
pub async fn get_project_status(
    project_service: web::Data<ProjectService>,
    user_id: web::ReqData<String>,
    path: web::Path<String>,
) -> Result<impl Responder, AppError> {
    let project_id = path.into_inner();
    let project = project_service.get_project(&user_id, &project_id).await?;

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "id": project.id,
        "status": project.status,
        "updated_at": project.updated_at,
    })))
}

/// GET /api/projects/{id}/enrichment-plan
///
/// Get enrichment plan for a project.
///
/// Response: 200 OK with EnrichmentPlanResponse
pub async fn get_enrichment_plan(
    project_service: web::Data<ProjectService>,
    enrichment_plan_service: web::Data<EnrichmentPlanService>,
    user_id: web::ReqData<String>,
    path: web::Path<String>,
) -> Result<impl Responder, AppError> {
    let project_id = path.into_inner();

    // Verify user owns the project
    let _project = project_service.get_project(&user_id, &project_id).await?;

    // Generate enrichment plan
    let plan = enrichment_plan_service
        .generate_enrichment_plan(&project_id)
        .await?;

    Ok(HttpResponse::Ok().json(EnrichmentPlanResponse {
        success: true,
        data: plan,
    }))
}

// ============================================================================
// PROJECT TOKEN MANAGEMENT
// ============================================================================

/// Path parameters for token operations
#[derive(Debug, Deserialize)]
pub struct TokenPath {
    /// Project ID
    #[serde(rename = "id")]
    pub project_id: String,
    /// Token ID
    pub token_id: String,
}

/// POST /api/projects/{id}/tokens
///
/// Create a new project token for MCP API access.
///
/// Request body:
/// ```json
/// {
///     "name": "Claude Code Token",
///     "expires_at": "2025-12-31T23:59:59Z"  // optional
/// }
/// ```
///
/// Response: 201 Created with token (only shown once!)
pub async fn create_project_token(
    project_service: web::Data<ProjectService>,
    token_service: web::Data<ProjectTokenService>,
    user_id: web::ReqData<String>,
    path: web::Path<String>,
    request: web::Json<CreateProjectTokenRequest>,
) -> Result<impl Responder, AppError> {
    let project_id = path.into_inner();

    // Verify project exists and user owns it
    let _ = project_service.get_project(&user_id, &project_id).await?;

    let response = token_service
        .create_token(&project_id, &user_id, request.into_inner())
        .await?;

    Ok(HttpResponse::Created().json(response))
}

/// GET /api/projects/{id}/tokens
///
/// List all tokens for a project.
pub async fn list_project_tokens(
    project_service: web::Data<ProjectService>,
    token_service: web::Data<ProjectTokenService>,
    user_id: web::ReqData<String>,
    path: web::Path<String>,
) -> Result<impl Responder, AppError> {
    let project_id = path.into_inner();

    // Verify project exists and user owns it
    let _ = project_service.get_project(&user_id, &project_id).await?;

    let tokens = token_service.list_tokens(&project_id, &user_id).await?;

    Ok(HttpResponse::Ok().json(tokens))
}

/// DELETE /api/projects/{id}/tokens/{token_id}
///
/// Revoke a project token.
pub async fn revoke_project_token(
    project_service: web::Data<ProjectService>,
    token_service: web::Data<ProjectTokenService>,
    user_id: web::ReqData<String>,
    path: web::Path<TokenPath>,
) -> Result<impl Responder, AppError> {
    let project_id = &path.project_id;
    let token_id = &path.token_id;

    // Verify project exists and user owns it
    let _ = project_service.get_project(&user_id, project_id).await?;

    token_service.revoke_token(project_id, token_id, &user_id).await?;

    Ok(HttpResponse::NoContent().finish())
}

// ============================================================================
// ROUTE CONFIGURATION
// ============================================================================

/// Configure project routes.
///
/// Registers the following routes under /projects:
/// - POST / - Create project
/// - GET / - List projects
/// - GET /{id} - Get project
/// - PUT /{id} - Update project
/// - DELETE /{id} - Delete project
/// - GET /{id}/status - Get project status
/// - POST /{id}/upload - Upload source (from upload module)
/// - POST /{id}/upload/git - Clone from git (from upload module)
/// - GET /{id}/files - List files (from upload module)
/// - DELETE /{id}/files - Delete files (from upload module)
/// - GET /{id}/storage - Storage stats (from upload module)
/// - POST /{id}/index - Start indexing (from indexing module)
/// - GET /{id}/indexing/status - Get indexing status (from indexing module)
/// - GET /{id}/indexing/job/{job_id} - Get specific job (from indexing module)
/// - POST /{id}/indexing/cancel - Cancel indexing (from indexing module)
/// - GET /{id}/index/estimate - Get cost estimate (from indexing module)
/// - GET /{id}/graph/nodes - Get graph nodes (from graph module)
/// - GET /{id}/graph/node/{qname} - Get single node (from graph module)
/// - GET /{id}/graph/edges - Get graph edges (from graph module)
/// - GET /{id}/graph/call-graph/{qname} - Get call graph (from graph module)
/// - GET /{id}/graph/stats - Get graph stats (from graph module)
/// - POST /{id}/graph/query - Execute Cypher query (from graph module)
/// - GET /{id}/index-plan - Get index plan (from indexing module)
pub fn configure_projects(cfg: &mut web::ServiceConfig) {
    use crate::api::upload::{upload_source, clone_git, list_files, delete_files, get_storage_stats};
    use crate::api::indexing::{start_indexing, get_indexing_status, get_indexing_job, cancel_indexing, get_cost_estimate, get_index_plan};
    use crate::api::graph::{get_nodes, get_node, get_edges, get_full_graph, get_call_graph, get_stats, get_node_types, get_graph_classifications, execute_query};
    use crate::api::features::{
        list_features, get_feature, create_feature, update_feature, delete_feature,
        assign_entity_to_feature, remove_entity_from_feature,
        get_clustering_report, get_unassigned_entities, bulk_import_features,
        embed_features, search_features, get_embedding_stats,
    };
    use crate::api::enrichment_templates::{
        list_enrichment_templates, get_enrichment_template, create_template, update_template, delete_template,
        create_from_default, get_active_template, activate_template, get_template_schema,
    };
    use crate::api::enrichment_rules::{
        list_rules, create_rule, get_rule, update_rule, delete_rule, delete_all_rules,
        test_match, preview_matches, suggest_rules, toggle_rule,
    };
    use crate::api::dynamic_node_types::{
        list_types, create_type, get_type, update_type, delete_type, delete_all_types,
        preview_matches as preview_node_type_matches, toggle_type, process_dynamic_nodes,
    };
    use crate::api::agent_config::{
        get_agent_config, update_agent_config,
    };
    use crate::api::classification_templates::{
        list_classification_templates, get_classification_template, create_classification_template,
        update_classification_template, delete_classification_template, test_classification,
        get_available_classifications,
    };
    use crate::api::classification_templates::{classify_node, classify_nodes_batch};
    use crate::api::processing::{enrich_entities, start_enrichment, get_enrichment_status, cancel_enrichment};
    use crate::api::export::{start_analysis_export, get_export_status, download_export};
    use crate::api::selective_enrichment::{
        run_classification_template, run_enrichment_rule, run_all_enrichment,
        preview_enrichment, list_selective_jobs, get_selective_job, cancel_selective_job,
    };
    use crate::api::summary_embedding::{
        start_embedding, get_stats as get_embedding_summary_stats,
        embed_chunks, embed_parents,
    };
    use crate::api::code_embedding::{
        start_embedding as start_code_embedding,
        get_stats as get_code_embedding_stats,
        embed_single_entity as embed_code_entity,
    };

    cfg.service(
        web::scope("/projects")
            .route("", web::post().to(create_project))
            .route("", web::get().to(list_projects))
            .route("/{id}", web::get().to(get_project))
            .route("/{id}", web::put().to(update_project))
            .route("/{id}", web::delete().to(delete_project))
            .route("/{id}/status", web::get().to(get_project_status))
            // Upload routes
            .route("/{id}/upload", web::post().to(upload_source))
            .route("/{id}/upload/git", web::post().to(clone_git))
            .route("/{id}/files", web::get().to(list_files))
            .route("/{id}/files", web::delete().to(delete_files))
            .route("/{id}/storage", web::get().to(get_storage_stats))
            // Indexing routes
            .route("/{id}/index", web::post().to(start_indexing))
            .route("/{id}/index-plan", web::get().to(get_index_plan))
            // Enrichment plan route
            .route("/{id}/enrichment-plan", web::get().to(get_enrichment_plan))
            .route("/{id}/indexing/status", web::get().to(get_indexing_status))
            .route("/{id}/indexing/job/{job_id}", web::get().to(get_indexing_job))
            .route("/{id}/indexing/cancel", web::post().to(cancel_indexing))
            .route("/{id}/index/estimate", web::get().to(get_cost_estimate))
            // Graph routes
            .route("/{id}/graph/nodes", web::get().to(get_nodes))
            .route("/{id}/graph/node/{qname:.*}", web::get().to(get_node))
            .route("/{id}/graph/edges", web::get().to(get_edges))
            .route("/{id}/graph/full", web::get().to(get_full_graph))
            .route("/{id}/graph/call-graph/{qname:.*}", web::get().to(get_call_graph))
            .route("/{id}/graph/stats", web::get().to(get_stats))
            .route("/{id}/graph/node-types", web::get().to(get_node_types))
            .route("/{id}/graph/classifications", web::get().to(get_graph_classifications))
            .route("/{id}/graph/query", web::post().to(execute_query))
            // Feature routes (P9-008) - must be in same scope to avoid conflict
            .route("/{id}/features", web::get().to(list_features))
            .route("/{id}/features", web::post().to(create_feature))
            .route("/{id}/features/analysis", web::get().to(get_clustering_report))
            .route("/{id}/features/unassigned", web::get().to(get_unassigned_entities))
            .route("/{id}/features/bulk-import", web::post().to(bulk_import_features))
            .route("/{id}/features/embed", web::post().to(embed_features))
            .route("/{id}/features/search", web::get().to(search_features))
            .route("/{id}/features/embedding-stats", web::get().to(get_embedding_stats))
            .route("/{id}/features/{feature_code}", web::get().to(get_feature))
            .route("/{id}/features/{feature_code}", web::put().to(update_feature))
            .route("/{id}/features/{feature_code}", web::delete().to(delete_feature))
            .route("/{id}/features/{feature_code}/assign", web::post().to(assign_entity_to_feature))
            .route("/{id}/features/{feature_code}/assign", web::delete().to(remove_entity_from_feature))
            // Enrichment template routes - must be in same scope to avoid conflict
            .route("/{id}/enrichment-templates", web::get().to(list_enrichment_templates))
            .route("/{id}/enrichment-templates", web::post().to(create_template))
            .route("/{id}/enrichment-templates/from-default", web::post().to(create_from_default))
            .route("/{id}/enrichment-templates/active/{entity_type}", web::get().to(get_active_template))
            .route("/{id}/enrichment-templates/{template_id}", web::get().to(get_enrichment_template))
            .route("/{id}/enrichment-templates/{template_id}", web::put().to(update_template))
            .route("/{id}/enrichment-templates/{template_id}", web::delete().to(delete_template))
            .route("/{id}/enrichment-templates/{template_id}/activate", web::post().to(activate_template))
            .route("/{id}/enrichment-templates/{template_id}/schema", web::get().to(get_template_schema))
            // Enrichment rules routes (P9-019, P9-021)
            .route("/{id}/enrichment-rules", web::get().to(list_rules))
            .route("/{id}/enrichment-rules", web::post().to(create_rule))
            .route("/{id}/enrichment-rules", web::delete().to(delete_all_rules))
            .route("/{id}/enrichment-rules/match", web::post().to(test_match))
            .route("/{id}/enrichment-rules/preview", web::post().to(preview_matches))
            .route("/{id}/enrichment-rules/suggest", web::post().to(suggest_rules))
            .route("/{id}/enrichment-rules/{rule_id}", web::get().to(get_rule))
            .route("/{id}/enrichment-rules/{rule_id}", web::put().to(update_rule))
            .route("/{id}/enrichment-rules/{rule_id}", web::delete().to(delete_rule))
            .route("/{id}/enrichment-rules/{rule_id}/toggle", web::post().to(toggle_rule))
            // Processing routes (enrichment)
            .route("/{id}/enrich", web::post().to(enrich_entities))
            .route("/{id}/enrichment/start", web::post().to(start_enrichment))
            .route("/{id}/enrichment/status", web::get().to(get_enrichment_status))
            .route("/{id}/enrichment/cancel", web::post().to(cancel_enrichment))
            // Selective enrichment routes
            .route("/{id}/enrichment/run-classification-template/{template_id}", web::post().to(run_classification_template))
            .route("/{id}/enrichment/run-enrichment-rule/{rule_id}", web::post().to(run_enrichment_rule))
            .route("/{id}/enrichment/run-all", web::post().to(run_all_enrichment))
            .route("/{id}/enrichment/preview", web::post().to(preview_enrichment))
            .route("/{id}/enrichment/selective-jobs", web::get().to(list_selective_jobs))
            .route("/{id}/enrichment/selective-jobs/{job_id}", web::get().to(get_selective_job))
            .route("/{id}/enrichment/selective-jobs/{job_id}/cancel", web::post().to(cancel_selective_job))
            // Dynamic node types routes
            .route("/{id}/dynamic-node-types", web::get().to(list_types))
            .route("/{id}/dynamic-node-types", web::post().to(create_type))
            .route("/{id}/dynamic-node-types", web::delete().to(delete_all_types))
            .route("/{id}/dynamic-node-types/preview", web::post().to(preview_node_type_matches))
            .route("/{id}/dynamic-node-types/process", web::post().to(process_dynamic_nodes))
            .route("/{id}/dynamic-node-types/{type_id}", web::get().to(get_type))
            .route("/{id}/dynamic-node-types/{type_id}", web::put().to(update_type))
            .route("/{id}/dynamic-node-types/{type_id}", web::delete().to(delete_type))
            .route("/{id}/dynamic-node-types/{type_id}/toggle", web::post().to(toggle_type))
            // Agent config routes (P9-012)
            .route("/{id}/agent-config", web::get().to(get_agent_config))
            .route("/{id}/agent-config", web::put().to(update_agent_config))
            // Classification template routes (P9-040)
            .route("/{id}/classifications", web::get().to(get_available_classifications))
            .route("/{id}/classification-templates", web::get().to(list_classification_templates))
            .route("/{id}/classification-templates", web::post().to(create_classification_template))
            .route("/{id}/classification-templates/test", web::post().to(test_classification))
            .route("/{id}/classification-templates/{template_id}", web::get().to(get_classification_template))
            .route("/{id}/classification-templates/{template_id}", web::put().to(update_classification_template))
            .route("/{id}/classification-templates/{template_id}", web::delete().to(delete_classification_template))
            // Classification routes
            .route("/{id}/classify", web::post().to(classify_node))
            .route("/{id}/classify/batch", web::post().to(classify_nodes_batch))
            // Export routes (Analysis export for presales)
            .route("/{id}/export/analysis", web::post().to(start_analysis_export))
            .route("/{id}/export/analysis/status/{job_id}", web::get().to(get_export_status))
            .route("/{id}/export/analysis/download/{job_id}", web::get().to(download_export))
            // Summary embedding routes
            .route("/{id}/embedding/summary/start", web::post().to(start_embedding))
            .route("/{id}/embedding/summary/stats", web::get().to(get_embedding_summary_stats))
            .route("/{id}/embedding/summary/chunks", web::post().to(embed_chunks))
            .route("/{id}/embedding/summary/parents", web::post().to(embed_parents))
            // Code embedding routes
            .route("/{id}/embedding/code/start", web::post().to(start_code_embedding))
            .route("/{id}/embedding/code/stats", web::get().to(get_code_embedding_stats))
            .route("/{id}/embedding/code/entity/{qualified_name:.*}", web::post().to(embed_code_entity))
            // Project token routes (MCP authentication)
            .route("/{id}/tokens", web::post().to(create_project_token))
            .route("/{id}/tokens", web::get().to(list_project_tokens))
            .route("/{id}/tokens/{token_id}", web::delete().to(revoke_project_token))
            // Project YAML rules routes (parsing rules management)
            .route("/{id}/rules", web::get().to(crate::api::project_rules::list_rules))
            .route("/{id}/rules", web::post().to(crate::api::project_rules::create_rule))
            .route("/{id}/rules/grouped", web::get().to(crate::api::project_rules::list_grouped_rules))
            .route("/{id}/rules/test", web::post().to(crate::api::project_rules::test_rule))
            .route("/{id}/rules/validate", web::post().to(crate::api::project_rules::validate_yaml))
            .route("/{id}/rules/import", web::post().to(crate::api::project_rules::import_rules))
            .route("/{id}/rules/export", web::get().to(crate::api::project_rules::export_rules))
            .route("/{id}/rules/{rule_id}", web::get().to(crate::api::project_rules::get_rule))
            .route("/{id}/rules/{rule_id}", web::put().to(crate::api::project_rules::update_rule))
            .route("/{id}/rules/{rule_id}", web::delete().to(crate::api::project_rules::delete_rule))
            .route("/{id}/rules/{rule_id}/toggle", web::patch().to(crate::api::project_rules::toggle_rule)),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_project_status_valid() {
        assert!(matches!(
            parse_project_status("created"),
            Some(ProjectStatus::Created)
        ));
        assert!(matches!(
            parse_project_status("UPLOADING"),
            Some(ProjectStatus::Uploading)
        ));
        assert!(matches!(
            parse_project_status("Indexed"),
            Some(ProjectStatus::Indexed)
        ));
    }

    #[test]
    fn test_parse_project_status_invalid() {
        assert!(parse_project_status("invalid").is_none());
        assert!(parse_project_status("").is_none());
    }

    #[test]
    fn test_query_params_conversion() {
        let params = ListProjectsQueryParams {
            status: Some("indexed".to_string()),
            limit: Some(25),
            offset: Some(10),
            order_by: Some("name".to_string()),
            order_dir: Some("asc".to_string()),
        };

        let query = params.into_service_query();

        assert!(matches!(query.status, Some(ProjectStatus::Indexed)));
        assert_eq!(query.limit, Some(25));
        assert_eq!(query.offset, Some(10));
        assert_eq!(query.order_by, Some("name".to_string()));
        assert_eq!(query.order_dir, Some("asc".to_string()));
    }

    #[test]
    fn test_query_params_conversion_defaults() {
        let params = ListProjectsQueryParams {
            status: None,
            limit: None,
            offset: None,
            order_by: None,
            order_dir: None,
        };

        let query = params.into_service_query();

        assert!(query.status.is_none());
        assert!(query.limit.is_none());
        assert!(query.offset.is_none());
    }

    #[test]
    fn test_project_list_api_response_from() {
        let service_response = ProjectListResponse {
            projects: vec![],
            total: 100,
            limit: 50,
            offset: 0,
        };

        let api_response: ProjectListApiResponse = service_response.into();

        assert_eq!(api_response.total, 100);
        assert_eq!(api_response.limit, 50);
        assert_eq!(api_response.offset, 0);
        assert!(api_response.projects.is_empty());
    }
}
