//! File Enrichment API endpoints
//!
//! This module provides HTTP endpoints for file-level enrichment:
//! - POST /api/projects/{id}/files/enrich - Enrich a single file
//! - POST /api/projects/{id}/files/enrich-batch - Enrich multiple files
//! - GET /api/projects/{id}/files/unenriched - Get files needing enrichment
//! - GET /api/projects/{id}/files/{file_qn}/enrichment - Get file enrichment data
//! - GET /api/projects/{id}/files/{file_qn}/relationships - Get file relationships

use actix_web::{web, HttpResponse, Responder};
use serde::{Deserialize, Serialize};

use crate::error::AppError;
use crate::models::ProjectStatus;
use crate::services::{
    ProjectService, FileEnrichmentService, FileEnrichmentRequest, FileEnrichmentResult,
    BatchFileEnrichmentResult,
};

// ============================================================================
// PATH PARAMETERS
// ============================================================================

/// Path parameters for project-only operations
#[derive(Debug, Deserialize)]
pub struct ProjectPath {
    /// Project ID
    #[serde(rename = "id")]
    pub project_id: String,
}

/// Path parameters for file operations
#[derive(Debug, Deserialize)]
pub struct FilePath {
    /// Project ID
    #[serde(rename = "id")]
    pub project_id: String,
    /// File qualified name (URL encoded)
    pub file_qn: String,
}

// ============================================================================
// REQUEST/RESPONSE TYPES
// ============================================================================

/// Request to enrich a single file
#[derive(Debug, Deserialize)]
pub struct EnrichFileRequest {
    /// File qualified name
    pub qualified_name: String,
    /// File path (relative to project)
    pub file_path: String,
    /// File extension
    pub extension: String,
    /// Programming language (optional)
    pub language: Option<String>,
    /// File content (optional - will load from storage if not provided)
    pub content: Option<String>,
    /// File size in bytes (optional)
    pub size_bytes: Option<i64>,
}

/// Request to enrich multiple files in batch
#[derive(Debug, Deserialize)]
pub struct EnrichFileBatchRequest {
    /// List of files to enrich
    pub files: Vec<EnrichFileRequest>,
}

/// Response for unenriched files
#[derive(Debug, Serialize)]
pub struct UnenrichedFilesResponse {
    /// List of files needing enrichment
    pub files: Vec<FileInfo>,
    /// Total count
    pub total: usize,
}

/// Basic file info
#[derive(Debug, Serialize)]
pub struct FileInfo {
    /// File qualified name
    pub qualified_name: String,
    /// File path
    pub file_path: String,
    /// File extension
    pub extension: String,
    /// Programming language
    pub language: Option<String>,
    /// File size
    pub size_bytes: i64,
}

/// Response for file enrichment data
#[derive(Debug, Serialize)]
pub struct FileEnrichmentDataResponse {
    /// File qualified name
    pub qualified_name: String,
    /// Whether file has been enriched
    pub enriched: bool,
    /// File type (from Phase 1)
    pub file_type: Option<String>,
    /// Main functions (from Phase 1)
    pub main_functions: Vec<String>,
    /// Key concepts (from Phase 1)
    pub key_concepts: Vec<String>,
    /// Dependencies (from Phase 1)
    pub dependencies: Vec<String>,
    /// Summary (from Phase 1)
    pub summary: Option<String>,
    /// Keywords (from Phase 1)
    pub keywords: Vec<String>,
}

/// Response for file relationships
#[derive(Debug, Serialize)]
pub struct FileRelationshipsResponse {
    /// File qualified name
    pub qualified_name: String,
    /// Outgoing relationships (this file -> other files)
    pub outgoing: Vec<FileRelationshipInfo>,
    /// Incoming relationships (other files -> this file)
    pub incoming: Vec<FileRelationshipInfo>,
}

/// Single file relationship info
#[derive(Debug, Serialize)]
pub struct FileRelationshipInfo {
    /// Related file qualified name
    pub file_qualified_name: String,
    /// Related file path
    pub file_path: String,
    /// Relationship type (FILE_DIRECT_MATCH, FILE_PARTIAL_MATCH, FILE_REFERENCES, FILE_UTILITY)
    pub relationship_type: String,
    /// Confidence score (0.0 - 1.0)
    pub confidence_score: f32,
    /// Helpful aspects
    pub helpful_aspects: Vec<String>,
    /// Usage suggestions
    pub usage_suggestions: Option<String>,
}

// ============================================================================
// ENDPOINTS
// ============================================================================

/// POST /api/projects/{id}/files/enrich
///
/// Enrich a single file (Phase 1 + Phase 2)
pub async fn enrich_file(
    path: web::Path<ProjectPath>,
    body: web::Json<EnrichFileRequest>,
    service: web::Data<Option<FileEnrichmentService>>,
    project_service: web::Data<ProjectService>,
    user_id: web::ReqData<String>,
) -> Result<impl Responder, AppError> {
    let project_id = &path.project_id;

    // Verify project exists and user has access
    let project = project_service.get_project(&user_id, project_id).await?;
    verify_project_status(&project.status)?;

    // Check if service is available
    let Some(ref file_service) = **service else {
        return Err(AppError::BadRequest(
            "File enrichment service not configured. Check LLM API configuration.".to_string()
        ));
    };

    // Load file content if not provided
    let content = body.content.clone().unwrap_or_else(|| {
        std::fs::read_to_string(&body.file_path).unwrap_or_default()
    });

    let request = FileEnrichmentRequest {
        qualified_name: body.qualified_name.clone(),
        file_path: body.file_path.clone(),
        extension: body.extension.clone(),
        language: body.language.clone(),
        content,
        size_bytes: body.size_bytes.unwrap_or(0),
    };

    let result = file_service.enrich_file(project_id, request).await?;

    Ok(HttpResponse::Ok().json(result))
}

/// POST /api/projects/{id}/files/enrich-batch
///
/// Enrich multiple files in batch
pub async fn enrich_files_batch(
    path: web::Path<ProjectPath>,
    body: web::Json<EnrichFileBatchRequest>,
    service: web::Data<Option<FileEnrichmentService>>,
    project_service: web::Data<ProjectService>,
    user_id: web::ReqData<String>,
) -> Result<impl Responder, AppError> {
    let project_id = &path.project_id;

    // Verify project exists and user has access
    let project = project_service.get_project(&user_id, project_id).await?;
    verify_project_status(&project.status)?;

    // Check if service is available
    let Some(ref file_service) = **service else {
        return Err(AppError::BadRequest(
            "File enrichment service not configured. Check LLM API configuration.".to_string()
        ));
    };

    let requests: Vec<FileEnrichmentRequest> = body.files
        .iter()
        .map(|f| {
            let content = f.content.clone().unwrap_or_else(|| {
                std::fs::read_to_string(&f.file_path).unwrap_or_default()
            });

            FileEnrichmentRequest {
                qualified_name: f.qualified_name.clone(),
                file_path: f.file_path.clone(),
                extension: f.extension.clone(),
                language: f.language.clone(),
                content,
                size_bytes: f.size_bytes.unwrap_or(0),
            }
        })
        .collect();

    let result = file_service.enrich_files_batch(project_id, requests).await?;

    Ok(HttpResponse::Ok().json(result))
}

/// GET /api/projects/{id}/files/unenriched
///
/// Get list of files that need enrichment
pub async fn get_unenriched_files(
    path: web::Path<ProjectPath>,
    service: web::Data<Option<FileEnrichmentService>>,
    project_service: web::Data<ProjectService>,
    user_id: web::ReqData<String>,
) -> Result<impl Responder, AppError> {
    let project_id = &path.project_id;

    // Verify project exists and user has access
    let project = project_service.get_project(&user_id, project_id).await?;
    verify_project_status(&project.status)?;

    // Check if service is available
    let Some(ref file_service) = **service else {
        return Err(AppError::BadRequest(
            "File enrichment service not configured.".to_string()
        ));
    };

    let files = file_service.get_files_for_enrichment(project_id).await?;

    let response = UnenrichedFilesResponse {
        total: files.len(),
        files: files.into_iter().map(|f| FileInfo {
            qualified_name: f.qualified_name,
            file_path: f.file_path,
            extension: f.extension,
            language: f.language,
            size_bytes: f.size_bytes,
        }).collect(),
    };

    Ok(HttpResponse::Ok().json(response))
}

/// GET /api/projects/{id}/files/{file_qn}/enrichment
///
/// Get file enrichment data (Phase 1 results)
pub async fn get_file_enrichment(
    path: web::Path<FilePath>,
    project_service: web::Data<ProjectService>,
    falkordb_client: web::Data<crate::db::falkordb::FalkorDBClient>,
    user_id: web::ReqData<String>,
) -> Result<impl Responder, AppError> {
    let project_id = &path.project_id;
    // Actix-web already decodes percent-encoded path parameters
    let file_qn = &path.file_qn;

    // Verify project exists and user has access
    let _project = project_service.get_project(&user_id, project_id).await?;

    // Query file enrichment data from FalkorDB
    let graph_name = crate::db::graph_schema::get_graph_name(project_id);
    let query = format!(
        r#"MATCH (f:File {{qualified_name: '{}'}})
        RETURN f.file_enriched, f.file_type, f.file_main_functions, f.file_key_concepts,
               f.file_dependencies, f.file_summary, f.file_keywords"#,
        escape_cypher_string(&file_qn)
    );

    let result = falkordb_client
        .query_with_stats(&graph_name, &query)
        .map_err(|e| AppError::DatabaseError(format!("Failed to query file: {}", e)))?;

    // Parse result
    if result.data.len() > 1 && !result.data[1].is_empty() {
        let row = &result.data[1];
        let enriched = row.get(0).map(|s| s == "true").unwrap_or(false);
        let file_type = row.get(1).cloned().filter(|s| !s.is_empty() && s != "null");
        let main_functions = parse_json_array(row.get(2).cloned());
        let key_concepts = parse_json_array(row.get(3).cloned());
        let dependencies = parse_json_array(row.get(4).cloned());
        let summary = row.get(5).cloned().filter(|s| !s.is_empty() && s != "null");
        let keywords = parse_json_array(row.get(6).cloned());

        Ok(HttpResponse::Ok().json(FileEnrichmentDataResponse {
            qualified_name: file_qn.to_string(),
            enriched,
            file_type,
            main_functions,
            key_concepts,
            dependencies,
            summary,
            keywords,
        }))
    } else {
        Err(AppError::NotFound(format!("File not found: {}", file_qn)))
    }
}

/// GET /api/projects/{id}/files/{file_qn}/relationships
///
/// Get file relationships (Phase 2 results)
pub async fn get_file_relationships(
    path: web::Path<FilePath>,
    project_service: web::Data<ProjectService>,
    falkordb_client: web::Data<crate::db::falkordb::FalkorDBClient>,
    user_id: web::ReqData<String>,
) -> Result<impl Responder, AppError> {
    let project_id = &path.project_id;
    // Actix-web already decodes percent-encoded path parameters
    let file_qn = &path.file_qn;

    // Verify project exists and user has access
    let _project = project_service.get_project(&user_id, project_id).await?;

    let graph_name = crate::db::graph_schema::get_graph_name(project_id);

    // V2 Schema: Use FileNode instead of File, fqn instead of qualified_name
    // Query outgoing relationships
    let outgoing_query = format!(
        r#"MATCH (source:FileNode {{fqn: '{}'}})-[r]->(target:FileNode)
        WHERE type(r) IN ['FILE_DIRECT_MATCH', 'FILE_PARTIAL_MATCH', 'FILE_REFERENCES', 'FILE_UTILITY']
        RETURN target.fqn, target.path, type(r), r.confidence_score, r.helpful_aspects, r.usage_suggestions"#,
        escape_cypher_string(&file_qn)
    );

    let outgoing_result = falkordb_client
        .query_with_stats(&graph_name, &outgoing_query)
        .map_err(|e| AppError::DatabaseError(format!("Failed to query relationships: {}", e)))?;

    let mut outgoing = Vec::new();
    for row in outgoing_result.data.iter().skip(1) {
        if row.len() >= 4 {
            outgoing.push(FileRelationshipInfo {
                file_qualified_name: row.get(0).cloned().unwrap_or_default(),
                file_path: row.get(1).cloned().unwrap_or_default(),
                relationship_type: row.get(2).cloned().unwrap_or_default(),
                confidence_score: row.get(3).and_then(|s| s.parse().ok()).unwrap_or(0.0),
                helpful_aspects: parse_json_array(row.get(4).cloned()),
                usage_suggestions: row.get(5).cloned().filter(|s| !s.is_empty() && s != "null"),
            });
        }
    }

    // V2 Schema: Use FileNode instead of File, fqn instead of qualified_name
    // Query incoming relationships
    let incoming_query = format!(
        r#"MATCH (source:FileNode)-[r]->(target:FileNode {{fqn: '{}'}})
        WHERE type(r) IN ['FILE_DIRECT_MATCH', 'FILE_PARTIAL_MATCH', 'FILE_REFERENCES', 'FILE_UTILITY']
        RETURN source.fqn, source.path, type(r), r.confidence_score, r.helpful_aspects, r.usage_suggestions"#,
        escape_cypher_string(&file_qn)
    );

    let incoming_result = falkordb_client
        .query_with_stats(&graph_name, &incoming_query)
        .map_err(|e| AppError::DatabaseError(format!("Failed to query relationships: {}", e)))?;

    let mut incoming = Vec::new();
    for row in incoming_result.data.iter().skip(1) {
        if row.len() >= 4 {
            incoming.push(FileRelationshipInfo {
                file_qualified_name: row.get(0).cloned().unwrap_or_default(),
                file_path: row.get(1).cloned().unwrap_or_default(),
                relationship_type: row.get(2).cloned().unwrap_or_default(),
                confidence_score: row.get(3).and_then(|s| s.parse().ok()).unwrap_or(0.0),
                helpful_aspects: parse_json_array(row.get(4).cloned()),
                usage_suggestions: row.get(5).cloned().filter(|s| !s.is_empty() && s != "null"),
            });
        }
    }

    Ok(HttpResponse::Ok().json(FileRelationshipsResponse {
        qualified_name: file_qn.to_string(),
        outgoing,
        incoming,
    }))
}

// ============================================================================
// HELPERS
// ============================================================================

/// Verify project status allows enrichment
fn verify_project_status(status: &ProjectStatus) -> Result<(), AppError> {
    match status {
        ProjectStatus::Indexed | ProjectStatus::Uploaded | ProjectStatus::Enriching | ProjectStatus::Enriched => Ok(()),
        ProjectStatus::Created => Err(AppError::BadRequest(
            "Project has no source code. Upload and index first.".to_string()
        )),
        ProjectStatus::Indexing => Err(AppError::BadRequest(
            "Project is currently being indexed. Wait for indexing to complete.".to_string()
        )),
        _ => Err(AppError::BadRequest(format!(
            "Cannot enrich files in '{}' status",
            format!("{:?}", status).to_lowercase()
        ))),
    }
}

/// Parse JSON array string to Vec<String>
fn parse_json_array(value: Option<String>) -> Vec<String> {
    value
        .filter(|s| !s.is_empty() && s != "null")
        .and_then(|s| serde_json::from_str::<Vec<String>>(&s).ok())
        .unwrap_or_default()
}

/// Escape special characters for Cypher string
fn escape_cypher_string(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('\'', "\\'")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
}

// ============================================================================
// ROUTE CONFIGURATION
// ============================================================================

/// Configure file enrichment routes
pub fn configure_routes(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/api/projects/{id}/files")
            .route("/enrich", web::post().to(enrich_file))
            .route("/enrich-batch", web::post().to(enrich_files_batch))
            .route("/unenriched", web::get().to(get_unenriched_files))
            .route("/{file_qn}/enrichment", web::get().to(get_file_enrichment))
            .route("/{file_qn}/relationships", web::get().to(get_file_relationships))
    );
}
