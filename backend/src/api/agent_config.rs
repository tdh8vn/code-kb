//! Agent Config API endpoints (P9-012)
//!
//! This module provides HTTP endpoints for managing project agent configuration:
//! - GET /api/projects/{id}/agent-config - Get agent configuration
//! - PUT /api/projects/{id}/agent-config - Update agent configuration

use actix_web::{web, HttpResponse, Responder};

use crate::error::AppError;
use crate::models::UpdateAgentConfigRequest;
use crate::services::{AgentConfigService, ProjectService};

/// GET /api/projects/{project_id}/agent-config
///
/// Get the agent configuration for a project.
/// Creates a default configuration if none exists.
///
/// Response: 200 OK with AgentConfigResponse
pub async fn get_agent_config(
    agent_config_service: web::Data<AgentConfigService>,
    project_service: web::Data<ProjectService>,
    user_id: web::ReqData<String>,
    path: web::Path<String>,
) -> Result<impl Responder, AppError> {
    let project_id = path.into_inner();

    // Validate project exists and user owns it
    let _ = project_service.get_project(&user_id, &project_id).await?;

    // Get agent config (creates default if not exists)
    let config = agent_config_service.get_config(&project_id).await?;

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "config": config
    })))
}

/// PUT /api/projects/{project_id}/agent-config
///
/// Update the agent configuration for a project.
///
/// Request body:
/// ```json
/// {
///     "agent_md_content": "# My Project\n...",
///     "features_raw": "AUTH - Authentication\n  LOGIN - Login"
/// }
/// ```
///
/// Response: 200 OK with updated AgentConfigResponse
pub async fn update_agent_config(
    agent_config_service: web::Data<AgentConfigService>,
    project_service: web::Data<ProjectService>,
    user_id: web::ReqData<String>,
    path: web::Path<String>,
    request: web::Json<UpdateAgentConfigRequest>,
) -> Result<impl Responder, AppError> {
    let project_id = path.into_inner();

    // Validate project exists and user owns it
    let _ = project_service.get_project(&user_id, &project_id).await?;

    // Update agent config
    let config = agent_config_service
        .update_config(&project_id, request.into_inner())
        .await?;

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "config": config
    })))
}

/// Configure agent config routes
pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/projects/{project_id}/agent-config")
            .route("", web::get().to(get_agent_config))
            .route("", web::put().to(update_agent_config))
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_update_agent_config_request_deserialize() {
        let json = r##"{"agent_md_content": "# Test Project", "features_raw": "AUTH - Auth"}"##;

        let request: UpdateAgentConfigRequest = serde_json::from_str(json).unwrap();
        assert_eq!(request.agent_md_content, Some("# Test Project".to_string()));
        assert_eq!(request.features_raw, Some("AUTH - Auth".to_string()));
    }

    #[test]
    fn test_update_agent_config_request_partial() {
        let json = r##"{"agent_md_content": "# Test Project"}"##;

        let request: UpdateAgentConfigRequest = serde_json::from_str(json).unwrap();
        assert_eq!(request.agent_md_content, Some("# Test Project".to_string()));
        assert_eq!(request.features_raw, None);
    }
}
