use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

/// Internal database row representation with status as String
#[derive(Debug, Clone, FromRow)]
pub struct ProjectRow {
    pub id: String,
    pub user_id: String,
    pub name: String,
    pub description: Option<String>,
    pub repo_path: Option<String>,
    pub status: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Project {
    pub id: String,
    pub user_id: String,
    pub name: String,
    pub description: Option<String>,
    pub repo_path: Option<String>,
    pub status: ProjectStatus,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<ProjectRow> for Project {
    fn from(row: ProjectRow) -> Self {
        Project {
            id: row.id,
            user_id: row.user_id,
            name: row.name,
            description: row.description,
            repo_path: row.repo_path,
            status: ProjectStatus::from_str(&row.status),
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

/// Project status state machine (P9-038: Added Configured, Enriching, Enriched)
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum ProjectStatus {
    Created,
    Uploading,
    Uploaded,
    Indexing,
    Indexed,
    Configured,  // P9-038: After indexed, before enriching
    Enriching,
    Enriched,
    Error,
    Deleted,
}

impl ProjectStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            ProjectStatus::Created => "created",
            ProjectStatus::Uploading => "uploading",
            ProjectStatus::Uploaded => "uploaded",
            ProjectStatus::Indexing => "indexing",
            ProjectStatus::Indexed => "indexed",
            ProjectStatus::Configured => "configured",
            ProjectStatus::Enriching => "enriching",
            ProjectStatus::Enriched => "enriched",
            ProjectStatus::Error => "error",
            ProjectStatus::Deleted => "deleted",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "created" => ProjectStatus::Created,
            "uploading" => ProjectStatus::Uploading,
            "uploaded" => ProjectStatus::Uploaded,
            "indexing" => ProjectStatus::Indexing,
            "indexed" => ProjectStatus::Indexed,
            "configured" => ProjectStatus::Configured,
            "enriching" => ProjectStatus::Enriching,
            "enriched" => ProjectStatus::Enriched,
            "error" => ProjectStatus::Error,
            "deleted" => ProjectStatus::Deleted,
            _ => ProjectStatus::Created, // Default
        }
    }
}

impl std::fmt::Display for ProjectStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

#[derive(Debug, Deserialize)]
pub struct CreateProjectRequest {
    pub name: String,
    pub description: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateProjectRequest {
    pub name: Option<String>,
    pub description: Option<String>,
    pub status: Option<ProjectStatus>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ProjectResponse {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub status: ProjectStatus,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<Project> for ProjectResponse {
    fn from(project: Project) -> Self {
        ProjectResponse {
            id: project.id,
            name: project.name,
            description: project.description,
            status: project.status,
            created_at: project.created_at,
            updated_at: project.updated_at,
        }
    }
}
