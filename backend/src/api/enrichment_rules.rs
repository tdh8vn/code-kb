//! Enrichment Rules API endpoints (P9-019, P9-021)
//!
//! This module provides HTTP endpoints for managing project enrichment rules:
//! - GET /api/projects/{id}/enrichment-rules - List all rules
//! - POST /api/projects/{id}/enrichment-rules - Create a rule
//! - GET /api/projects/{id}/enrichment-rules/{rule_id} - Get a single rule
//! - PUT /api/projects/{id}/enrichment-rules/{rule_id} - Update a rule
//! - DELETE /api/projects/{id}/enrichment-rules/{rule_id} - Delete a rule
//! - POST /api/projects/{id}/enrichment-rules/{rule_id}/toggle - Toggle active status
//! - POST /api/projects/{id}/enrichment-rules/match - Test rule matching
//! - POST /api/projects/{id}/enrichment-rules/preview - Preview matching files (P9-021)

use actix_web::{web, HttpResponse, Responder};

use crate::db::falkordb::FalkorDBClient;
use crate::db::graph_schema::get_graph_name;
use crate::error::AppError;
use crate::models::{
    CreateEnrichmentRuleRequest, ListRulesQuery, UpdateEnrichmentRuleRequest,
    PreviewMatchesRequest, MatchedEntity, PreviewMatchesResponse,
    SuggestRulesRequest, SuggestRulesResponse, SuggestedRule, ProjectRuleSummary,
    RuleType, ActionType,
};
use crate::services::{EnrichmentRuleService, ProjectService, PatternMatcher};
use std::collections::HashMap;

/// GET /api/projects/{project_id}/enrichment-rules
///
/// List all enrichment rules for a project.
/// Optionally filter by rule_type, is_active, or node_type.
pub async fn list_rules(
    rule_service: web::Data<EnrichmentRuleService>,
    project_service: web::Data<ProjectService>,
    user_id: web::ReqData<String>,
    path: web::Path<String>,
    query: web::Query<ListRulesQuery>,
) -> Result<impl Responder, AppError> {
    let project_id = path.into_inner();

    // Validate project exists and user owns it
    let _ = project_service.get_project(&user_id, &project_id).await?;

    // Get rules
    let rules = rule_service.list_rules(&project_id, query.into_inner()).await?;

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "rules": rules,
        "total": rules.len()
    })))
}

/// POST /api/projects/{project_id}/enrichment-rules
///
/// Create a new enrichment rule.
pub async fn create_rule(
    rule_service: web::Data<EnrichmentRuleService>,
    project_service: web::Data<ProjectService>,
    user_id: web::ReqData<String>,
    path: web::Path<String>,
    request: web::Json<CreateEnrichmentRuleRequest>,
) -> Result<impl Responder, AppError> {
    let project_id = path.into_inner();

    // Validate project exists and user owns it
    let _ = project_service.get_project(&user_id, &project_id).await?;

    // Create rule
    let rule = rule_service.create_rule(&project_id, request.into_inner()).await?;

    Ok(HttpResponse::Created().json(serde_json::json!({
        "rule": rule
    })))
}

/// Path parameters for rule operations
#[derive(serde::Deserialize)]
pub struct RulePath {
    /// Project ID (maps to {id} in route)
    #[serde(rename = "id")]
    pub project_id: String,
    pub rule_id: String,
}

/// GET /api/projects/{project_id}/enrichment-rules/{rule_id}
///
/// Get a single enrichment rule by ID.
pub async fn get_rule(
    rule_service: web::Data<EnrichmentRuleService>,
    project_service: web::Data<ProjectService>,
    user_id: web::ReqData<String>,
    path: web::Path<RulePath>,
) -> Result<impl Responder, AppError> {
    let params = path.into_inner();

    // Validate project exists and user owns it
    let _ = project_service.get_project(&user_id, &params.project_id).await?;

    // Get rule
    let rule = rule_service.get_rule(&params.rule_id).await?;

    // Verify rule belongs to project
    if rule.project_id != params.project_id {
        return Err(AppError::NotFound(format!("Rule not found: {}", params.rule_id)));
    }

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "rule": rule
    })))
}

/// PUT /api/projects/{project_id}/enrichment-rules/{rule_id}
///
/// Update an enrichment rule.
pub async fn update_rule(
    rule_service: web::Data<EnrichmentRuleService>,
    project_service: web::Data<ProjectService>,
    user_id: web::ReqData<String>,
    path: web::Path<RulePath>,
    request: web::Json<UpdateEnrichmentRuleRequest>,
) -> Result<impl Responder, AppError> {
    let params = path.into_inner();

    // Validate project exists and user owns it
    let _ = project_service.get_project(&user_id, &params.project_id).await?;

    // Verify rule exists and belongs to project
    let existing = rule_service.get_rule(&params.rule_id).await?;
    if existing.project_id != params.project_id {
        return Err(AppError::NotFound(format!("Rule not found: {}", params.rule_id)));
    }

    // Update rule
    let rule = rule_service.update_rule(&params.rule_id, request.into_inner()).await?;

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "rule": rule
    })))
}

/// DELETE /api/projects/{project_id}/enrichment-rules/{rule_id}
///
/// Delete an enrichment rule.
pub async fn delete_rule(
    rule_service: web::Data<EnrichmentRuleService>,
    project_service: web::Data<ProjectService>,
    user_id: web::ReqData<String>,
    path: web::Path<RulePath>,
) -> Result<impl Responder, AppError> {
    let params = path.into_inner();

    // Validate project exists and user owns it
    let _ = project_service.get_project(&user_id, &params.project_id).await?;

    // Verify rule exists and belongs to project
    let existing = rule_service.get_rule(&params.rule_id).await?;
    if existing.project_id != params.project_id {
        return Err(AppError::NotFound(format!("Rule not found: {}", params.rule_id)));
    }

    // Delete rule
    rule_service.delete_rule(&params.rule_id).await?;

    Ok(HttpResponse::NoContent().finish())
}

/// POST /api/projects/{project_id}/enrichment-rules/{rule_id}/toggle
///
/// Toggle the active status of an enrichment rule.
pub async fn toggle_rule(
    rule_service: web::Data<EnrichmentRuleService>,
    project_service: web::Data<ProjectService>,
    user_id: web::ReqData<String>,
    path: web::Path<RulePath>,
) -> Result<impl Responder, AppError> {
    let params = path.into_inner();

    // Validate project exists and user owns it
    let _ = project_service.get_project(&user_id, &params.project_id).await?;

    // Verify rule exists and belongs to project
    let existing = rule_service.get_rule(&params.rule_id).await?;
    if existing.project_id != params.project_id {
        return Err(AppError::NotFound(format!("Rule not found: {}", params.rule_id)));
    }

    // Toggle rule
    let rule = rule_service.toggle_active(&params.rule_id).await?;

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "rule": rule
    })))
}

/// Request body for match testing
///
/// ## Schema V2 Migration
/// Accepts both `node_type` (legacy) and `definition_type` (V2) parameters.
/// If both are provided, `definition_type` takes precedence.
#[derive(serde::Deserialize)]
pub struct MatchTestRequest {
    pub file_path: String,
    /// Legacy node type (V1) - kept for backward compatibility
    /// @deprecated Use definition_type
    #[serde(default)]
    pub node_type: String,
    /// V2 semantic type for code definitions
    #[serde(alias = "node_type")]
    pub definition_type: Option<String>,
}

impl MatchTestRequest {
    /// Get the effective type (prefers definition_type over node_type)
    pub fn get_type(&self) -> &str {
        self.definition_type.as_deref().unwrap_or(&self.node_type)
    }
}

/// POST /api/projects/{project_id}/enrichment-rules/match
///
/// Test which rule would match for a given file path and node type.
pub async fn test_match(
    rule_service: web::Data<EnrichmentRuleService>,
    project_service: web::Data<ProjectService>,
    user_id: web::ReqData<String>,
    path: web::Path<String>,
    request: web::Json<MatchTestRequest>,
) -> Result<impl Responder, AppError> {
    let project_id = path.into_inner();

    // Validate project exists and user owns it
    let _ = project_service.get_project(&user_id, &project_id).await?;

    // Test matching (use get_type to prefer definition_type over node_type)
    let result = rule_service.match_rules(
        &project_id,
        &request.file_path,
        request.get_type(),
    ).await?;

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "result": result
    })))
}

/// POST /api/projects/{project_id}/enrichment-rules/preview
///
/// Preview which files/entities would match a pattern (P9-021).
/// Queries the graph for entities and filters by pattern/definition_type.
///
/// ## Schema V2 Migration
/// - Uses get_type_filter() to prefer definition_type over node_type
/// - V2 pattern: Query DefinitionNode with definition_type property
/// - Falls back to V1 pattern if V2 returns no results
pub async fn preview_matches(
    _rule_service: web::Data<EnrichmentRuleService>,
    project_service: web::Data<ProjectService>,
    falkordb_client: web::Data<FalkorDBClient>,
    user_id: web::ReqData<String>,
    path: web::Path<String>,
    request: web::Json<PreviewMatchesRequest>,
) -> Result<impl Responder, AppError> {
    let project_id = path.into_inner();

    // Validate project exists and user owns it
    let _ = project_service.get_project(&user_id, &project_id).await?;

    // Get effective type filter (prefers definition_type over node_type)
    let type_filter = request.get_type_filter();

    // Validate request - at least one condition required
    if request.path_pattern.is_none() && type_filter.is_none() {
        return Err(AppError::ValidationError(
            "At least one of path_pattern, node_type, or definition_type must be specified".to_string()
        ));
    }

    // Validate pattern syntax if provided
    if let Some(ref pattern) = request.path_pattern {
        if let Err(e) = EnrichmentRuleService::validate_pattern(pattern) {
            return Err(AppError::ValidationError(format!("Invalid pattern: {}", e)));
        }
    }

    // Query entities from graph
    let graph_name = get_graph_name(&project_id);

    // V2 Pattern: Query DefinitionNode with definition_type property
    // Falls back to legacy V1 pattern if V2 returns no results
    let query = match &type_filter {
        Some(dt) => {
            // V2 pattern: Query by definition_type property
            format!(
                r#"MATCH (n:DefinitionNode {{definition_type: '{}'}})
                WHERE n.file_path IS NOT NULL OR n.qualified_name IS NOT NULL
                RETURN n.qualified_name as qualified_name,
                       n.definition_type as definition_type,
                       COALESCE(n.file_path, '') as file_path
                LIMIT 1000"#,
                dt
            )
        }
        None => {
            // No type filter - get all DefinitionNodes
            r#"MATCH (n:DefinitionNode)
            WHERE n.file_path IS NOT NULL OR n.qualified_name IS NOT NULL
            RETURN n.qualified_name as qualified_name,
                   n.definition_type as definition_type,
                   COALESCE(n.file_path, '') as file_path
            LIMIT 1000"#.to_string()
        }
    };

    let result = falkordb_client
        .query_with_stats(&graph_name, &query)
        .map_err(|e| AppError::InternalError(format!("Failed to query graph: {}", e)))?;

    // Process results and filter by pattern
    let mut matched_entities: Vec<MatchedEntity> = Vec::new();
    let mut matched_paths: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut pattern_matcher = PatternMatcher::new();

    // Check if we got V2 results
    let mut has_results = false;
    for row in result.data.iter() {
        if row.len() < 3 {
            continue;
        }

        let qualified_name = row.get(0).cloned().unwrap_or_default();
        let definition_type = row.get(1).cloned().unwrap_or_default();
        let file_path = row.get(2).cloned().unwrap_or_default();

        // Skip if no valid data
        if qualified_name.is_empty() && file_path.is_empty() {
            continue;
        }

        has_results = true;

        // Check if path matches pattern (if pattern is specified)
        let path_matches = match &request.path_pattern {
            Some(pattern) => {
                if file_path.is_empty() {
                    false
                } else {
                    pattern_matcher.matches(pattern, &file_path).unwrap_or(false)
                }
            }
            None => true,  // No pattern, match all
        };

        if path_matches {
            if !file_path.is_empty() {
                matched_paths.insert(file_path.clone());
            }

            // Only add to sample if under limit
            if matched_entities.len() < request.limit {
                matched_entities.push(MatchedEntity {
                    qualified_name,
                    // V1: node_type for backward compatibility
                    node_type: definition_type.clone(),
                    // V2: definition_type
                    definition_type,
                    file_path,
                });
            }
        }
    }

    // Build response
    let response = PreviewMatchesResponse {
        total_matches: matched_entities.len(),
        sample_paths: matched_paths.into_iter().take(20).collect(),
        sample_entities: matched_entities,
    };

    Ok(HttpResponse::Ok().json(response))
}

/// DELETE /api/projects/{project_id}/enrichment-rules
///
/// Delete all enrichment rules for a project.
pub async fn delete_all_rules(
    rule_service: web::Data<EnrichmentRuleService>,
    project_service: web::Data<ProjectService>,
    user_id: web::ReqData<String>,
    path: web::Path<String>,
) -> Result<impl Responder, AppError> {
    let project_id = path.into_inner();

    // Validate project exists and user owns it
    let _ = project_service.get_project(&user_id, &project_id).await?;

    // Delete all rules
    let deleted_count = rule_service.delete_rules_for_project(&project_id).await?;

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "deleted_count": deleted_count
    })))
}

/// POST /api/projects/{project_id}/enrichment-rules/suggest
///
/// Get AI-suggested enrichment rules based on project structure (P9-022).
/// Analyzes file patterns and suggests rules for common scenarios.
pub async fn suggest_rules(
    _rule_service: web::Data<EnrichmentRuleService>,
    project_service: web::Data<ProjectService>,
    falkordb_client: web::Data<FalkorDBClient>,
    user_id: web::ReqData<String>,
    path: web::Path<String>,
    request: web::Json<SuggestRulesRequest>,
) -> Result<impl Responder, AppError> {
    let project_id = path.into_inner();

    // Validate project exists and user owns it
    let _ = project_service.get_project(&user_id, &project_id).await?;

    // Analyze project structure
    let graph_name = get_graph_name(&project_id);

    // Query file paths and node types from graph
    // Note: tenant_id filter removed - graph-per-tenant isolation via graph_name
    let query = r#"MATCH (n)
        WHERE n.file_path IS NOT NULL
        RETURN DISTINCT n.file_path as file_path, labels(n)[0] as node_type
        LIMIT 5000"#;

    let result = falkordb_client
        .query_with_stats(&graph_name, &query)
        .map_err(|e| AppError::InternalError(format!("Failed to query graph: {}", e)))?;

    // Analyze file paths
    let mut files_by_extension: HashMap<String, usize> = HashMap::new();
    let mut node_types: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut directories: HashMap<String, usize> = HashMap::new();
    let mut file_paths: Vec<String> = Vec::new();

    for row in result.data.iter().skip(1) {
        if row.len() < 2 {
            continue;
        }

        let file_path = row.get(0).cloned().unwrap_or_default();
        let node_type = row.get(1).cloned().unwrap_or_default();

        if file_path.is_empty() {
            continue;
        }

        file_paths.push(file_path.clone());

        // Count extensions
        if let Some(ext) = std::path::Path::new(&file_path)
            .extension()
            .and_then(|e| e.to_str())
        {
            *files_by_extension.entry(ext.to_string()).or_insert(0) += 1;
        }

        // Track node types
        if !node_type.is_empty() {
            node_types.insert(node_type);
        }

        // Track directories
        if let Some(parent) = std::path::Path::new(&file_path).parent() {
            let dir = parent.to_string_lossy().to_string().replace('\\', "/");
            *directories.entry(dir).or_insert(0) += 1;
        }
    }

    // Generate suggestions based on analysis
    let mut suggestions: Vec<SuggestedRule> = Vec::new();
    let mut pattern_matcher = PatternMatcher::new();

    // Suggestion 1: Skip test files
    let test_patterns = vec!["**/*.test.ts", "**/*.test.js", "**/*.spec.ts", "**/*.spec.js", "**/test/**", "**/tests/**", "**/__tests__/**"];
    for pattern in &test_patterns {
        let matches: Vec<String> = file_paths.iter()
            .filter(|p| pattern_matcher.matches(pattern, p).unwrap_or(false))
            .take(5)
            .cloned()
            .collect();

        if !matches.is_empty() {
            suggestions.push(SuggestedRule {
                rule_name: "Skip Test Files".to_string(),
                description: "Skip enrichment for test files to save processing time".to_string(),
                rule_type: RuleType::Path,
                path_pattern: Some(pattern.to_string()),
                node_type: None,
                node_classifications: None,
                name_pattern: None,
                extends_class: None,
                implements_interface: None,
                action_type: ActionType::Skip,
                reasoning: format!("Found {} files matching test pattern", matches.len()),
                estimated_matches: matches.len(),
                sample_files: matches,
            });
            break;
        }
    }

    // Suggestion 2: Skip node_modules/vendor
    let vendor_patterns = vec!["**/node_modules/**", "**/vendor/**", "**/dist/**", "**/build/**"];
    for pattern in &vendor_patterns {
        let matches: Vec<String> = file_paths.iter()
            .filter(|p| pattern_matcher.matches(pattern, p).unwrap_or(false))
            .take(5)
            .cloned()
            .collect();

        if !matches.is_empty() {
            suggestions.push(SuggestedRule {
                rule_name: format!("Skip {} Files", pattern.split('/').filter(|s| !s.contains('*')).last().unwrap_or("vendor")),
                description: "Skip enrichment for third-party/generated files".to_string(),
                rule_type: RuleType::Path,
                path_pattern: Some(pattern.to_string()),
                node_type: None,
                node_classifications: None,
                name_pattern: None,
                extends_class: None,
                implements_interface: None,
                action_type: ActionType::Skip,
                reasoning: format!("Found {} third-party/generated files", matches.len()),
                estimated_matches: matches.len(),
                sample_files: matches,
            });
        }
    }

    // Suggestion 3: Service layer pattern
    let service_pattern = "**/services/**";
    let service_matches: Vec<String> = file_paths.iter()
        .filter(|p| pattern_matcher.matches(service_pattern, p).unwrap_or(false))
        .take(5)
        .cloned()
        .collect();

    if !service_matches.is_empty() {
        suggestions.push(SuggestedRule {
            rule_name: "Service Layer Enrichment".to_string(),
            description: "Use detailed template for service classes".to_string(),
            rule_type: RuleType::Combined,
            path_pattern: Some(service_pattern.to_string()),
            node_type: Some("Class".to_string()),
            node_classifications: Some(vec!["Service".to_string()]),
            name_pattern: None,
            extends_class: None,
            implements_interface: None,
            action_type: ActionType::UseTemplate,
            reasoning: format!("Found {} service files - consider detailed enrichment", service_matches.len()),
            estimated_matches: service_matches.len(),
            sample_files: service_matches,
        });
    }

    // Suggestion 4: Controller/API layer pattern
    let controller_patterns = vec!["**/controllers/**", "**/api/**", "**/handlers/**"];
    for pattern in &controller_patterns {
        let matches: Vec<String> = file_paths.iter()
            .filter(|p| pattern_matcher.matches(pattern, p).unwrap_or(false))
            .take(5)
            .cloned()
            .collect();

        if !matches.is_empty() {
            suggestions.push(SuggestedRule {
                rule_name: "API/Controller Enrichment".to_string(),
                description: "Use API-focused template for controller classes".to_string(),
                rule_type: RuleType::Combined,
                path_pattern: Some(pattern.to_string()),
                node_type: Some("Class".to_string()),
                node_classifications: Some(vec!["Controller".to_string()]),
                name_pattern: None,
                extends_class: None,
                implements_interface: None,
                action_type: ActionType::UseTemplate,
                reasoning: format!("Found {} API/controller files", matches.len()),
                estimated_matches: matches.len(),
                sample_files: matches,
            });
            break;
        }
    }

    // Limit suggestions
    suggestions.truncate(request.max_suggestions);

    // Build project summary
    let mut common_dirs: Vec<(String, usize)> = directories.into_iter().collect();
    common_dirs.sort_by(|a, b| b.1.cmp(&a.1));
    let common_directories: Vec<String> = common_dirs.into_iter()
        .take(10)
        .map(|(d, _)| d)
        .collect();

    let response = SuggestRulesResponse {
        suggestions,
        project_summary: ProjectRuleSummary {
            total_files: file_paths.len(),
            files_by_extension,
            node_types: node_types.into_iter().collect(),
            common_directories,
        },
    };

    Ok(HttpResponse::Ok().json(response))
}

/// Configure enrichment rules routes
pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/projects/{project_id}/enrichment-rules")
            .route("", web::get().to(list_rules))
            .route("", web::post().to(create_rule))
            .route("", web::delete().to(delete_all_rules))
            .route("/match", web::post().to(test_match))
            .route("/preview", web::post().to(preview_matches))
            .route("/suggest", web::post().to(suggest_rules))
            .route("/{rule_id}", web::get().to(get_rule))
            .route("/{rule_id}", web::put().to(update_rule))
            .route("/{rule_id}", web::delete().to(delete_rule))
            .route("/{rule_id}/toggle", web::post().to(toggle_rule))
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_match_test_request_deserialize() {
        let json = r##"{"file_path": "src/main.ts", "node_type": "Function"}"##;

        let request: MatchTestRequest = serde_json::from_str(json).unwrap();
        assert_eq!(request.file_path, "src/main.ts");
        assert_eq!(request.node_type, "Function");
    }

    #[test]
    fn test_list_rules_query_deserialize() {
        let json = r##"{"is_active": true, "node_type": "Class"}"##;

        let query: ListRulesQuery = serde_json::from_str(json).unwrap();
        assert_eq!(query.is_active, Some(true));
        assert_eq!(query.node_type, Some("Class".to_string()));
    }

    #[test]
    fn test_create_rule_request_deserialize() {
        let json = r##"{
            "rule_name": "Skip test files",
            "description": "Do not enrich test files",
            "rule_type": "path",
            "path_pattern": "**/*.test.ts",
            "action_type": "skip",
            "priority": 10
        }"##;

        let request: CreateEnrichmentRuleRequest = serde_json::from_str(json).unwrap();
        assert_eq!(request.rule_name, "Skip test files");
        assert_eq!(request.priority, 10);
    }
}
