use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value as JsonValue;
use sqlx::FromRow;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct ProjectConfig {
    pub project_id: String,
    pub system_overview: Option<JsonValue>,
    pub tech_stack: Option<JsonValue>,
    pub domains: Option<JsonValue>,
    pub feature_mapping: Option<JsonValue>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateProjectConfigRequest {
    pub system_overview: Option<JsonValue>,
    pub tech_stack: Option<JsonValue>,
    pub domains: Option<JsonValue>,
    pub feature_mapping: Option<JsonValue>,
}

#[derive(Debug, Serialize)]
pub struct ProjectConfigResponse {
    pub project_id: String,
    pub system_overview: Option<JsonValue>,
    pub tech_stack: Option<JsonValue>,
    pub domains: Option<JsonValue>,
    pub feature_mapping: Option<JsonValue>,
}

impl From<ProjectConfig> for ProjectConfigResponse {
    fn from(config: ProjectConfig) -> Self {
        ProjectConfigResponse {
            project_id: config.project_id,
            system_overview: config.system_overview,
            tech_stack: config.tech_stack,
            domains: config.domains,
            feature_mapping: config.feature_mapping,
        }
    }
}
