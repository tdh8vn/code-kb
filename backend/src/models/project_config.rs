use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value as JsonValue;
use sqlx::FromRow;

/// Database row for project_configs table
#[derive(Debug, Clone, FromRow)]
pub struct ProjectConfigRow {
    pub project_id: String,
    pub system_overview: Option<JsonValue>,
    pub tech_stack: Option<JsonValue>,
    pub domains: Option<JsonValue>,  // Maps to business_domains in API
    pub feature_mapping: Option<JsonValue>,
    pub critical_components: Option<JsonValue>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Request to update project config (matches frontend interface)
#[derive(Debug, Deserialize)]
pub struct UpdateProjectConfigRequest {
    pub system_overview: Option<String>,
    pub tech_stack: Option<Vec<String>>,
    pub business_domains: Option<Vec<String>>,
    pub critical_components: Option<Vec<String>>,
    pub feature_mapping: Option<JsonValue>,
}

/// API response for project config (matches frontend interface)
#[derive(Debug, Serialize)]
pub struct ProjectConfigResponse {
    pub project_id: String,
    pub system_overview: Option<String>,
    pub tech_stack: Option<Vec<String>>,
    pub business_domains: Option<Vec<String>>,
    pub critical_components: Option<Vec<String>>,
    pub feature_mapping: Option<JsonValue>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<ProjectConfigRow> for ProjectConfigResponse {
    fn from(row: ProjectConfigRow) -> Self {
        // Convert JSON values to the expected types
        let system_overview = row.system_overview.and_then(|v| {
            if v.is_string() {
                v.as_str().map(|s| s.to_string())
            } else {
                serde_json::to_string(&v).ok()
            }
        });

        let tech_stack = row.tech_stack.and_then(|v| {
            serde_json::from_value::<Vec<String>>(v).ok()
        });

        // Map 'domains' column to 'business_domains' in response
        let business_domains = row.domains.and_then(|v| {
            serde_json::from_value::<Vec<String>>(v).ok()
        });

        let critical_components = row.critical_components.and_then(|v| {
            serde_json::from_value::<Vec<String>>(v).ok()
        });

        ProjectConfigResponse {
            project_id: row.project_id,
            system_overview,
            tech_stack,
            business_domains,
            critical_components,
            feature_mapping: row.feature_mapping,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}
