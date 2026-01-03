//! Processing API endpoints (P9-035)
//!
//! This module provides HTTP endpoints for standalone processing operations:
//! - POST /api/projects/{id}/enrich - Run data enrichment synchronously (deprecated)
//! - POST /api/projects/{id}/enrichment/start - Start enrichment as background job
//! - GET /api/projects/{id}/enrichment/status - Get enrichment job status (same as indexing status)
//!
//! The indexing step (AST + Dynamic Nodes) is handled by the main indexing endpoint.

use actix_web::{web, HttpResponse, Responder};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use uuid::Uuid;

use crate::error::AppError;
use crate::models::{ProjectStatus, EnrichmentEntityType};
use crate::services::{
    ProjectService, CustomEnrichmentService, CustomEnrichmentInput,
    IndexingPubSubService, IndexingJobService, IndexingJobConfig,
};
use crate::db::falkordb::FalkorDBClient;
use crate::ai::LLMProvider;
use crate::api::indexing::IndexingJobApiResponse;

/// Request for data enrichment
#[derive(Debug, Deserialize)]
pub struct EnrichRequest {
    /// Entity types to enrich (default: all - Class, Method, Module)
    #[serde(default)]
    pub entity_types: Vec<String>,
    /// Only enrich entities that haven't been enriched yet
    #[serde(default = "default_true")]
    pub only_unenriched: bool,
    /// Maximum entities to enrich (default: unlimited)
    pub max_entities: Option<usize>,
    /// Maximum cost limit in USD (default: 100.0)
    #[serde(default = "default_max_cost")]
    pub max_cost: Option<f64>,
    /// Batch size for enrichment requests (default: 5)
    #[serde(default = "default_batch_size")]
    pub batch_size: usize,
}

fn default_true() -> bool { true }
fn default_max_cost() -> Option<f64> { Some(100.0) }
fn default_batch_size() -> usize { 5 }

impl Default for EnrichRequest {
    fn default() -> Self {
        Self {
            entity_types: Vec::new(),
            only_unenriched: true,
            max_entities: None,
            max_cost: Some(100.0),
            batch_size: 5,
        }
    }
}

/// Response for data enrichment
#[derive(Debug, Serialize)]
pub struct EnrichResponse {
    pub success: bool,
    pub job_id: String,
    pub message: String,
    pub stats: EnrichmentStats,
}

/// Statistics from enrichment
#[derive(Debug, Serialize, Default)]
pub struct EnrichmentStats {
    pub entities_processed: usize,
    pub entities_enriched: usize,
    pub entities_skipped: usize,
    pub errors: usize,
    pub cost_spent: f64,
}

/// Shared state for LLM provider (passed via app_data)
#[derive(Clone)]
pub struct LLMProviderData {
    pub provider: Option<Arc<dyn LLMProvider>>,
}

impl LLMProviderData {
    pub fn new(provider: Option<Arc<dyn LLMProvider>>) -> Self {
        Self { provider }
    }
}

/// POST /api/projects/{id}/enrich
///
/// Run data enrichment as a standalone step.
/// Uses LLM to enrich entities in the graph with additional metadata.
///
/// Request body:
/// ```json
/// {
///     "entity_types": [],       // Optional: specific types (Class, Method, Module)
///     "only_unenriched": true,  // Only process entities without enrichment
///     "max_entities": null,     // Optional: limit number of entities
///     "max_cost": 100.0,        // Maximum cost in USD
///     "batch_size": 5           // Entities per LLM request
/// }
/// ```
///
/// Response: 200 OK with EnrichResponse
pub async fn enrich_entities(
    project_service: web::Data<ProjectService>,
    custom_enrichment_service: web::Data<Option<CustomEnrichmentService>>,
    falkordb_client: web::Data<FalkorDBClient>,
    pubsub_service: web::Data<IndexingPubSubService>,
    user_id: web::ReqData<String>,
    path: web::Path<String>,
    body: web::Json<EnrichRequest>,
) -> Result<impl Responder, AppError> {
    let project_id = path.into_inner();
    let request = body.into_inner();

    // Validate project exists and user owns it
    let project = project_service.get_project(&user_id, &project_id).await?;

    // Check project status
    match project.status {
        ProjectStatus::Indexed | ProjectStatus::Uploaded => {}
        ProjectStatus::Created => {
            return Err(AppError::BadRequest(
                "Project has no source code. Upload and index first.".to_string()
            ));
        }
        ProjectStatus::Indexing => {
            return Err(AppError::BadRequest(
                "Project is currently being indexed. Wait for indexing to complete.".to_string()
            ));
        }
        _ => {
            return Err(AppError::BadRequest(format!(
                "Cannot enrich project in '{}' status",
                format!("{:?}", project.status).to_lowercase()
            )));
        }
    }

    // Check if enrichment service is available
    let Some(ref enrichment_service) = **custom_enrichment_service else {
        return Err(AppError::BadRequest(
            "Enrichment service not configured. Set OPENROUTER_API_KEY or another API key.".to_string()
        ));
    };

    // Parse entity types
    let entity_types: Vec<EnrichmentEntityType> = if request.entity_types.is_empty() {
        vec![
            EnrichmentEntityType::Class,
            EnrichmentEntityType::Method,
            EnrichmentEntityType::Module,
        ]
    } else {
        request.entity_types.iter()
            .filter_map(|t| match t.to_lowercase().as_str() {
                "class" => Some(EnrichmentEntityType::Class),
                "method" => Some(EnrichmentEntityType::Method),
                "module" => Some(EnrichmentEntityType::Module),
                _ => None,
            })
            .collect()
    };

    if entity_types.is_empty() {
        return Err(AppError::BadRequest(
            "No valid entity types specified".to_string()
        ));
    }

    let job_id = Uuid::new_v4().to_string();

    log::info!(
        "Starting enrichment for project {} with types: {:?}",
        project_id,
        entity_types.iter().map(|t| format!("{:?}", t)).collect::<Vec<_>>()
    );

    // Get entities from graph
    let graph_name = crate::db::graph_schema::get_graph_name(&project_id);
    let mut total_enriched = 0;
    let mut total_skipped = 0;
    let mut total_errors = 0;
    let mut cost_spent = 0.0;
    let mut total_to_process = 0;

    for entity_type in &entity_types {
        // Map entity type to definition_type value
        // Schema V2: Use DefinitionNode with definition_type property
        let definition_type = match entity_type {
            EnrichmentEntityType::Class => "Class",
            EnrichmentEntityType::Method => "Method",
            EnrichmentEntityType::Module => "Module",
            EnrichmentEntityType::File => "File",
        };

        // Build query to get entities with all required fields
        // V2 pattern: Query DefinitionNode by definition_type property
        let unenriched_filter = if request.only_unenriched {
            " AND (n.is_enriched IS NULL OR n.is_enriched = false)"
        } else {
            ""
        };

        // First try V2 pattern
        let v2_query = format!(
            r#"MATCH (n:DefinitionNode {{definition_type: '{}'}})
            WHERE (n.qualified_name IS NOT NULL){}
            RETURN n.qualified_name as qname, n.name as name, n.file_path as file_path,
                   n.language as language, n.source_code as source_code, n.docstring as docstring
            LIMIT {}"#,
            definition_type,
            unenriched_filter,
            request.max_entities.unwrap_or(1000)
        );

        // Try V2 query first, fall back to V1 if needed
        let query_result = falkordb_client.query_with_stats(&graph_name, &v2_query);

        // Process query result - if V2 fails or returns empty, fallback to V1
        let result = match query_result {
            Ok(r) if !r.data.is_empty() => Ok(r),  // V2 succeeded
            _ => {
                // V1 fallback: Query using legacy label
                let v1_query = format!(
                    r#"MATCH (n:{})
                    WHERE (n.qualified_name IS NOT NULL){}
                    RETURN n.qualified_name as qname, n.name as name, n.file_path as file_path,
                           n.language as language, n.source_code as source_code, n.docstring as docstring
                    LIMIT {}"#,
                    definition_type,
                    unenriched_filter,
                    request.max_entities.unwrap_or(1000)
                );
                falkordb_client.query_with_stats(&graph_name, &v1_query)
            }
        };

        match result {
            Ok(result) => {
                // Parse results
                // Result format: [qname, name, file_path, language, source_code, docstring]
                let entities: Vec<CustomEnrichmentInput> = result.data.iter().filter_map(|row| {
                    if row.len() < 3 {
                        return None;
                    }
                    let qname = row.get(0)?.clone();
                    let name = row.get(1)?.clone();
                    let file_path = row.get(2)?.clone();
                    let language = row.get(3).cloned().unwrap_or_else(|| "unknown".to_string());
                    let source_code = row.get(4).cloned().unwrap_or_default();
                    let docstring = row.get(5).cloned().filter(|s| !s.is_empty());

                    if qname.is_empty() {
                        return None;
                    }

                    Some(CustomEnrichmentInput {
                        qualified_name: qname,
                        entity_type: entity_type.clone(),
                        name,
                        file_path,
                        language,
                        source_code,
                        context: docstring,
                        ..Default::default()
                    })
                }).collect();

                let entity_count = entities.len();
                total_to_process += entity_count;

                log::info!(
                    "Found {} {} entities to enrich",
                    entity_count,
                    definition_type
                );

                // Enrich one by one (service handles batching internally if needed)
                // Cost estimation: ~$0.001 per entity (rough estimate)
                let cost_per_entity = 0.001;

                for (i, input) in entities.into_iter().enumerate() {
                    // Check cost limit
                    if let Some(max_cost) = request.max_cost {
                        if cost_spent >= max_cost {
                            log::warn!("Cost limit reached: ${:.2} >= ${:.2}", cost_spent, max_cost);
                            total_skipped += entity_count - i;
                            break;
                        }
                    }

                    // Run enrichment
                    match enrichment_service.enrich_entity(&project_id, input).await {
                        Ok(result) => {
                            // Result is successful if we got enrichment data
                            if result.validation_passed {
                                total_enriched += 1;
                                cost_spent += cost_per_entity;
                            } else {
                                // Validation failed but processing succeeded
                                total_errors += 1;
                                log::warn!(
                                    "Enrichment validation failed for {}: {:?}",
                                    result.qualified_name,
                                    result.validation_errors
                                );
                            }
                        }
                        Err(e) => {
                            log::error!("Entity enrichment failed: {}", e);
                            total_errors += 1;
                        }
                    }

                    // Publish progress periodically
                    if (i + 1) % 10 == 0 || i == entity_count - 1 {
                        let _ = pubsub_service.publish_enrichment_progress(
                            &project_id,
                            &job_id,
                            total_enriched + total_errors + total_skipped,
                            total_to_process,
                            cost_spent,
                        ).await;
                    }
                }
            }
            Err(e) => {
                log::error!("Failed to query {} entities: {}", definition_type, e);
                total_errors += 1;
            }
        }
    }

    log::info!(
        "Enrichment completed: {} enriched, {} skipped, {} errors, ${:.4} spent",
        total_enriched, total_skipped, total_errors, cost_spent
    );

    Ok(HttpResponse::Ok().json(EnrichResponse {
        success: true,
        job_id,
        message: format!(
            "Enrichment complete: {} entities enriched, {} skipped, {} errors",
            total_enriched, total_skipped, total_errors
        ),
        stats: EnrichmentStats {
            entities_processed: total_enriched + total_errors,
            entities_enriched: total_enriched,
            entities_skipped: total_skipped,
            errors: total_errors,
            cost_spent,
        },
    }))
}

// =============================================================================
// Background Enrichment Job API (P9-035 Enhancement)
// =============================================================================

/// Request for starting background enrichment job
#[derive(Debug, Deserialize)]
pub struct StartEnrichmentRequest {
    /// Entity types to enrich (default: all - Class, Method, Module)
    #[serde(default)]
    pub entity_types: Vec<String>,
    /// Only enrich entities that haven't been enriched yet
    #[serde(default = "default_true")]
    pub only_unenriched: bool,
    /// Maximum cost limit in USD (default: 100.0)
    #[serde(default = "default_max_cost")]
    pub max_cost: Option<f64>,
    /// Batch size for enrichment requests (default: 5)
    #[serde(default = "default_batch_size")]
    pub batch_size: usize,
    /// Enable embedding generation after enrichment (default: false)
    #[serde(default)]
    pub enable_embedding: bool,
}

impl Default for StartEnrichmentRequest {
    fn default() -> Self {
        Self {
            entity_types: Vec::new(),
            only_unenriched: true,
            max_cost: Some(100.0),
            batch_size: 5,
            enable_embedding: false,
        }
    }
}

/// POST /api/projects/{id}/enrichment/start
///
/// Start enrichment as a background job (like indexing).
/// This endpoint creates a job that skips parsing and only runs enrichment.
///
/// Request body:
/// ```json
/// {
///     "entity_types": [],       // Optional: specific types (Class, Method, Module)
///     "only_unenriched": true,  // Only process entities without enrichment
///     "max_cost": 100.0,        // Maximum cost in USD
///     "batch_size": 5,          // Entities per LLM request
///     "enable_embedding": false // Generate embeddings after enrichment
/// }
/// ```
///
/// Response: 202 Accepted with { job: IndexingJob }
pub async fn start_enrichment(
    project_service: web::Data<ProjectService>,
    job_service: web::Data<IndexingJobService>,
    custom_enrichment_service: web::Data<Option<CustomEnrichmentService>>,
    user_id: web::ReqData<String>,
    path: web::Path<String>,
    body: web::Json<StartEnrichmentRequest>,
) -> Result<impl Responder, AppError> {
    let project_id = path.into_inner();
    let request = body.into_inner();

    // Validate project exists and user owns it
    let project = project_service.get_project(&user_id, &project_id).await?;

    // Check project status - must be indexed (has graph data)
    match project.status {
        ProjectStatus::Indexed | ProjectStatus::Enriched | ProjectStatus::Configured => {}
        ProjectStatus::Created => {
            return Err(AppError::BadRequest(
                "Project has no source code. Upload and index first.".to_string()
            ));
        }
        ProjectStatus::Uploaded => {
            return Err(AppError::BadRequest(
                "Project has not been indexed yet. Run indexing first.".to_string()
            ));
        }
        ProjectStatus::Indexing => {
            return Err(AppError::BadRequest(
                "Project is currently being indexed. Wait for indexing to complete.".to_string()
            ));
        }
        ProjectStatus::Enriching => {
            return Err(AppError::BadRequest(
                "Project is already being enriched.".to_string()
            ));
        }
        _ => {
            return Err(AppError::BadRequest(format!(
                "Cannot start enrichment for project in '{}' status",
                format!("{:?}", project.status).to_lowercase()
            )));
        }
    }

    // Check if enrichment service is available
    if custom_enrichment_service.is_none() {
        return Err(AppError::BadRequest(
            "Enrichment service not configured. Set OPENROUTER_API_KEY or another LLM API key.".to_string()
        ));
    }

    // Check for existing active job
    if job_service.has_active_job(&project_id).await? {
        return Err(AppError::BadRequest(
            "Project already has an active job running".to_string()
        ));
    }

    // Create job config for enrichment-only mode
    let config = IndexingJobConfig {
        enable_enrichment: true, // Force enable enrichment
        enable_embedding: request.enable_embedding,
        enable_dynamic_nodes: false, // Skip for enrichment-only
        max_enrichment_cost: request.max_cost,
        enrichment_batch_size: request.batch_size,
        enrichment_concurrency: 15, // Default concurrency for parallel LLM calls
        skip_trivial_accessors: true, // Auto-enrich getters/setters without LLM
        embedding_model: None,
        incremental: false,
        enrichment_only: true, // Key flag - skip parsing
        enrichment_entity_types: request.entity_types,
    };

    // Create the job
    let job = job_service.create_job(&project_id, &user_id, config).await?;

    // Update project status to Enriching
    project_service
        .update_status(&project_id, ProjectStatus::Enriching)
        .await?;

    log::info!(
        "Started enrichment job {} for project {}",
        job.id,
        project_id
    );

    // Return response matching indexing API format
    Ok(HttpResponse::Accepted().json(serde_json::json!({
        "job": IndexingJobApiResponse::from(job)
    })))
}

/// GET /api/projects/{id}/enrichment/status
///
/// Get the current enrichment/indexing job status.
/// This is an alias for /indexing/status for convenience.
///
/// Response: 200 OK with { job: IndexingJob | null }
pub async fn get_enrichment_status(
    project_service: web::Data<ProjectService>,
    job_service: web::Data<IndexingJobService>,
    user_id: web::ReqData<String>,
    path: web::Path<String>,
) -> Result<impl Responder, AppError> {
    let project_id = path.into_inner();

    // Validate project exists and user owns it
    let _ = project_service.get_project(&user_id, &project_id).await?;

    // Get job status
    match job_service.get_project_job_status(&project_id).await? {
        Some(job) => Ok(HttpResponse::Ok().json(serde_json::json!({
            "job": IndexingJobApiResponse::from(job)
        }))),
        None => Ok(HttpResponse::Ok().json(serde_json::json!({
            "job": null
        }))),
    }
}

/// POST /api/projects/{id}/enrichment/cancel
///
/// Cancel the current enrichment job.
///
/// Response: 200 OK on success
pub async fn cancel_enrichment(
    project_service: web::Data<ProjectService>,
    job_service: web::Data<IndexingJobService>,
    user_id: web::ReqData<String>,
    path: web::Path<String>,
) -> Result<impl Responder, AppError> {
    let project_id = path.into_inner();

    // Validate project exists and user owns it
    let _ = project_service.get_project(&user_id, &project_id).await?;

    // Get active job
    match job_service.get_project_job_status(&project_id).await? {
        Some(job) => {
            if job.stage.is_terminal() {
                return Err(AppError::BadRequest(
                    "Job has already completed".to_string()
                ));
            }

            job_service.cancel_job(&job.id).await?;

            // Reset project status to Indexed (since graph still exists)
            project_service
                .update_status(&project_id, ProjectStatus::Indexed)
                .await?;

            log::info!("Cancelled enrichment job {} for project {}", job.id, project_id);

            Ok(HttpResponse::Ok().json(serde_json::json!({
                "success": true,
                "job_id": job.id,
                "message": "Enrichment job cancelled"
            })))
        }
        None => Err(AppError::NotFound(
            "No active job found for project".to_string()
        )),
    }
}

/// Configure processing routes
pub fn configure_processing(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/projects/{id}")
            // Legacy synchronous enrichment (kept for backward compatibility)
            .route("/enrich", web::post().to(enrich_entities))
            // New background job-based enrichment
            .route("/enrichment/start", web::post().to(start_enrichment))
            .route("/enrichment/status", web::get().to(get_enrichment_status))
            .route("/enrichment/cancel", web::post().to(cancel_enrichment))
    );
}
