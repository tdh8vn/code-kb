use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

/// Project token for MCP API authentication
/// Each token is scoped to a single project
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct ProjectToken {
    pub id: String,
    pub project_id: String,
    #[serde(skip_serializing)]
    pub token_hash: String,
    /// Full token value (stored for internal tools)
    pub token_value: Option<String>,
    pub name: String,
    pub created_by: String,
    pub created_at: DateTime<Utc>,
    pub expires_at: Option<DateTime<Utc>>,
    pub last_used_at: Option<DateTime<Utc>>,
    pub revoked_at: Option<DateTime<Utc>>,
}

/// Request to create a new project token
#[derive(Debug, Deserialize)]
pub struct CreateProjectTokenRequest {
    pub name: String,
    /// Optional expiration in days. If not set, token never expires.
    pub expires_in_days: Option<i64>,
}

impl CreateProjectTokenRequest {
    /// Convert expires_in_days to expires_at DateTime
    pub fn get_expires_at(&self) -> Option<DateTime<Utc>> {
        self.expires_in_days.map(|days| {
            Utc::now() + chrono::Duration::days(days)
        })
    }
}

/// Response when creating a project token (includes the actual token)
#[derive(Debug, Serialize)]
pub struct ProjectTokenResponse {
    pub id: String,
    pub project_id: String,
    pub name: String,
    /// The actual token value - only returned once on creation
    pub token: String,
    pub expires_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

/// Response for listing project tokens (includes token value for internal tools)
#[derive(Debug, Serialize)]
pub struct ProjectTokenListResponse {
    pub id: String,
    pub project_id: String,
    pub name: String,
    /// Full token value for display
    pub token_value: Option<String>,
    pub created_by: String,
    pub created_at: DateTime<Utc>,
    pub expires_at: Option<DateTime<Utc>>,
    pub last_used_at: Option<DateTime<Utc>>,
    pub is_active: bool,
}

impl ProjectToken {
    /// Check if token is currently valid (not expired and not revoked)
    pub fn is_valid(&self) -> bool {
        if self.revoked_at.is_some() {
            return false;
        }

        if let Some(expires_at) = self.expires_at {
            if expires_at < Utc::now() {
                return false;
            }
        }

        true
    }
}

impl From<ProjectToken> for ProjectTokenListResponse {
    fn from(token: ProjectToken) -> Self {
        let is_active = token.is_valid();
        ProjectTokenListResponse {
            id: token.id,
            project_id: token.project_id,
            name: token.name,
            token_value: token.token_value,
            created_by: token.created_by,
            created_at: token.created_at,
            expires_at: token.expires_at,
            last_used_at: token.last_used_at,
            is_active,
        }
    }
}
