//! Dynamic Node Types API endpoints (P9-028)
//!
//! This module provides HTTP endpoints for managing project dynamic node types:
//! - GET /api/projects/{id}/dynamic-node-types - List all dynamic node types
//! - POST /api/projects/{id}/dynamic-node-types - Create a dynamic node type
//! - GET /api/projects/{id}/dynamic-node-types/{type_id} - Get a single type
//! - PUT /api/projects/{id}/dynamic-node-types/{type_id} - Update a type
//! - DELETE /api/projects/{id}/dynamic-node-types/{type_id} - Delete a type
//! - POST /api/projects/{id}/dynamic-node-types/{type_id}/toggle - Toggle active status
//! - POST /api/projects/{id}/dynamic-node-types/preview - Preview matching files
//! - POST /api/projects/{id}/dynamic-node-types/process - Process dynamic nodes
//! - DELETE /api/projects/{id}/dynamic-node-types - Delete all types

use actix_web::{web, HttpResponse, Responder};

use crate::error::AppError;
use crate::models::{
    CreateDynamicNodeTypeRequest, ListDynamicNodeTypesQuery, UpdateDynamicNodeTypeRequest,
    PreviewDynamicNodeMatchesRequest, PreviewDynamicNodeMatchesResponse,
    DynamicNodeTypeResponse,
};
use crate::services::{
    DynamicNodeTypeService, ProjectService, StorageService, PatternMatcher,
};
use crate::ai::{DynamicNodeProcessor, DynamicNodeProcessorConfig};
use crate::ai::llm_provider::LLMProvider;
use crate::db::falkordb::FalkorDBClient;
use std::sync::Arc;

/// GET /api/projects/{project_id}/dynamic-node-types
///
/// List all dynamic node types for a project.
/// Optionally filter by is_active or target_node_type.
pub async fn list_types(
    type_service: web::Data<DynamicNodeTypeService>,
    project_service: web::Data<ProjectService>,
    user_id: web::ReqData<String>,
    path: web::Path<String>,
    query: web::Query<ListDynamicNodeTypesQuery>,
) -> Result<impl Responder, AppError> {
    let project_id = path.into_inner();

    // Validate project exists and user owns it
    let _ = project_service.get_project(&user_id, &project_id).await?;

    // Get types
    let types = type_service.list(&project_id, query.into_inner()).await?;

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "types": types,
        "total": types.len()
    })))
}

/// POST /api/projects/{project_id}/dynamic-node-types
///
/// Create a new dynamic node type.
pub async fn create_type(
    type_service: web::Data<DynamicNodeTypeService>,
    project_service: web::Data<ProjectService>,
    user_id: web::ReqData<String>,
    path: web::Path<String>,
    request: web::Json<CreateDynamicNodeTypeRequest>,
) -> Result<impl Responder, AppError> {
    let project_id = path.into_inner();

    // Validate project exists and user owns it
    let _ = project_service.get_project(&user_id, &project_id).await?;

    // Create type
    let node_type = type_service.create(&project_id, request.into_inner()).await?;

    Ok(HttpResponse::Created().json(serde_json::json!({
        "type": node_type
    })))
}

/// Path parameters for type operations
/// Note: `id` matches the route param `/{id}/dynamic-node-types/{type_id}`
#[derive(serde::Deserialize)]
pub struct TypePath {
    pub id: String,  // project_id from route /{id}/...
    pub type_id: String,
}

/// GET /api/projects/{project_id}/dynamic-node-types/{type_id}
///
/// Get a single dynamic node type by ID.
pub async fn get_type(
    type_service: web::Data<DynamicNodeTypeService>,
    project_service: web::Data<ProjectService>,
    user_id: web::ReqData<String>,
    path: web::Path<TypePath>,
) -> Result<impl Responder, AppError> {
    let params = path.into_inner();

    // Validate project exists and user owns it
    let _ = project_service.get_project(&user_id, &params.id).await?;

    // Get type
    let node_type = type_service.get(&params.type_id).await?;

    // Verify type belongs to project
    if node_type.project_id != params.id {
        return Err(AppError::NotFound(format!("Dynamic node type not found: {}", params.type_id)));
    }

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "type": node_type
    })))
}

/// PUT /api/projects/{project_id}/dynamic-node-types/{type_id}
///
/// Update a dynamic node type.
pub async fn update_type(
    type_service: web::Data<DynamicNodeTypeService>,
    project_service: web::Data<ProjectService>,
    user_id: web::ReqData<String>,
    path: web::Path<TypePath>,
    request: web::Json<UpdateDynamicNodeTypeRequest>,
) -> Result<impl Responder, AppError> {
    let params = path.into_inner();

    // Validate project exists and user owns it
    let _ = project_service.get_project(&user_id, &params.id).await?;

    // Verify type exists and belongs to project
    let existing = type_service.get(&params.type_id).await?;
    if existing.project_id != params.id {
        return Err(AppError::NotFound(format!("Dynamic node type not found: {}", params.type_id)));
    }

    // Update type
    let node_type = type_service.update(&params.type_id, request.into_inner()).await?;

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "type": node_type
    })))
}

/// DELETE /api/projects/{project_id}/dynamic-node-types/{type_id}
///
/// Delete a dynamic node type.
pub async fn delete_type(
    type_service: web::Data<DynamicNodeTypeService>,
    project_service: web::Data<ProjectService>,
    user_id: web::ReqData<String>,
    path: web::Path<TypePath>,
) -> Result<impl Responder, AppError> {
    let params = path.into_inner();

    // Validate project exists and user owns it
    let _ = project_service.get_project(&user_id, &params.id).await?;

    // Verify type exists and belongs to project
    let existing = type_service.get(&params.type_id).await?;
    if existing.project_id != params.id {
        return Err(AppError::NotFound(format!("Dynamic node type not found: {}", params.type_id)));
    }

    // Delete type
    type_service.delete(&params.type_id).await?;

    Ok(HttpResponse::NoContent().finish())
}

/// DELETE /api/projects/{project_id}/dynamic-node-types
///
/// Delete all dynamic node types for a project.
pub async fn delete_all_types(
    type_service: web::Data<DynamicNodeTypeService>,
    project_service: web::Data<ProjectService>,
    user_id: web::ReqData<String>,
    path: web::Path<String>,
) -> Result<impl Responder, AppError> {
    let project_id = path.into_inner();

    // Validate project exists and user owns it
    let _ = project_service.get_project(&user_id, &project_id).await?;

    // Delete all types
    let deleted_count = type_service.delete_for_project(&project_id).await?;

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "deleted_count": deleted_count
    })))
}

/// POST /api/projects/{project_id}/dynamic-node-types/{type_id}/toggle
///
/// Toggle the active status of a dynamic node type.
pub async fn toggle_type(
    type_service: web::Data<DynamicNodeTypeService>,
    project_service: web::Data<ProjectService>,
    user_id: web::ReqData<String>,
    path: web::Path<TypePath>,
) -> Result<impl Responder, AppError> {
    let params = path.into_inner();

    // Validate project exists and user owns it
    let _ = project_service.get_project(&user_id, &params.id).await?;

    // Verify type exists and belongs to project
    let existing = type_service.get(&params.type_id).await?;
    if existing.project_id != params.id {
        return Err(AppError::NotFound(format!("Dynamic node type not found: {}", params.type_id)));
    }

    // Toggle active status
    let node_type = type_service.toggle_active(&params.type_id).await?;

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "type": node_type
    })))
}

/// POST /api/projects/{project_id}/dynamic-node-types/preview
///
/// Preview which files match given patterns.
/// This helps users see what files will be processed by a dynamic node type.
pub async fn preview_matches(
    project_service: web::Data<ProjectService>,
    storage_service: web::Data<StorageService>,
    user_id: web::ReqData<String>,
    path: web::Path<String>,
    request: web::Json<PreviewDynamicNodeMatchesRequest>,
) -> Result<impl Responder, AppError> {
    let project_id = path.into_inner();

    // Validate project exists and user owns it
    let _ = project_service.get_project(&user_id, &project_id).await?;

    // List all source files in project
    let all_files = storage_service.list_source_files(&project_id)
        .map_err(|e| AppError::InternalError(format!("Failed to list source files: {}", e)))?;

    // Filter files by patterns
    let patterns = &request.file_patterns;
    let matching_files: Vec<String> = all_files
        .iter()
        .filter(|file| {
            patterns.iter().any(|pattern| {
                PatternMatcher::matches_static(pattern, file).unwrap_or(false)
            })
        })
        .cloned()
        .collect();

    let total_matches = matching_files.len();
    let sample_files: Vec<String> = matching_files
        .into_iter()
        .take(request.limit)
        .collect();

    Ok(HttpResponse::Ok().json(PreviewDynamicNodeMatchesResponse {
        total_matches,
        sample_files,
    }))
}

/// POST /api/projects/{project_id}/dynamic-node-types/process
///
/// Process dynamic nodes for all active rules in a project.
/// This endpoint allows manual triggering of dynamic node processing.
pub async fn process_dynamic_nodes(
    type_service: web::Data<DynamicNodeTypeService>,
    project_service: web::Data<ProjectService>,
    storage_service: web::Data<StorageService>,
    falkordb_client: web::Data<FalkorDBClient>,
    llm_provider: web::Data<Arc<dyn LLMProvider>>,
    user_id: web::ReqData<String>,
    path: web::Path<String>,
) -> Result<impl Responder, AppError> {
    let project_id = path.into_inner();

    // Validate project exists and user owns it
    let _ = project_service.get_project(&user_id, &project_id).await?;

    log::info!("Manual trigger: Processing dynamic nodes for project {}", project_id);

    // Get active dynamic node type rules
    let query = ListDynamicNodeTypesQuery {
        is_active: Some(true),
        ..Default::default()
    };
    let rules = type_service.list(&project_id, query).await?;

    if rules.is_empty() {
        log::warn!("No active dynamic node type rules found for project {}", project_id);
        return Ok(HttpResponse::Ok().json(serde_json::json!({
            "message": "No active dynamic node type rules found",
            "nodes_created": 0,
            "edges_created": 0
        })));
    }

    log::info!("Found {} active dynamic node type rules", rules.len());

    // Create DynamicNodeProcessor
    let processor = DynamicNodeProcessor::new(
        falkordb_client.get_ref().clone(),
        llm_provider.get_ref().clone(),
        storage_service.get_ref().clone(),
        Some(DynamicNodeProcessorConfig::default()),
    );

    // Process all matching files
    match processor.process_project(&project_id, &rules, None).await {
        Ok(results) => {
            let nodes_created = results.len();
            let edges_created: usize = results.iter().map(|r| r.edges_created.len()).sum();

            log::info!(
                "Dynamic node processing completed: {} nodes, {} edges created",
                nodes_created, edges_created
            );

            Ok(HttpResponse::Ok().json(serde_json::json!({
                "message": "Dynamic node processing completed successfully",
                "nodes_created": nodes_created,
                "edges_created": edges_created
            })))
        }
        Err(e) => {
            log::error!("Dynamic node processing failed: {}", e);
            Err(e)
        }
    }
}

/// Configure routes for dynamic node types API
pub fn configure_routes(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/projects/{project_id}/dynamic-node-types")
            .route("", web::get().to(list_types))
            .route("", web::post().to(create_type))
            .route("", web::delete().to(delete_all_types))
            .route("/preview", web::post().to(preview_matches))
            .route("/process", web::post().to(process_dynamic_nodes))
            .route("/{type_id}", web::get().to(get_type))
            .route("/{type_id}", web::put().to(update_type))
            .route("/{type_id}", web::delete().to(delete_type))
            .route("/{type_id}/toggle", web::post().to(toggle_type))
    );
}
