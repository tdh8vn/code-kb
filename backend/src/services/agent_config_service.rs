//! Agent Config Service (P9-011)
//!
//! This module provides services for managing project-level agent configuration:
//! - Agent.md content (system prompt for AI agent)
//! - Features raw text (for bulk import)

use chrono::Utc;
use sqlx::{FromRow, MySqlPool};

use crate::error::AppError;
use crate::models::{AgentConfigResponse, UpdateAgentConfigRequest, DEFAULT_AGENT_MD};

/// Database row for agent config
#[derive(Debug, Clone, FromRow)]
struct AgentConfigRow {
    project_id: String,
    agent_md_content: Option<String>,
    features_raw: Option<String>,
    created_at: i64,
    updated_at: i64,
}

impl From<AgentConfigRow> for AgentConfigResponse {
    fn from(row: AgentConfigRow) -> Self {
        AgentConfigResponse {
            project_id: row.project_id,
            agent_md_content: row.agent_md_content,
            features_raw: row.features_raw,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

/// Agent configuration service for managing project agent configs.
#[derive(Clone)]
pub struct AgentConfigService {
    db_pool: MySqlPool,
}

impl AgentConfigService {
    /// Create a new AgentConfigService.
    pub fn new(db_pool: MySqlPool) -> Self {
        Self { db_pool }
    }

    /// Get agent configuration for a project.
    /// Creates a default configuration if none exists.
    pub async fn get_config(&self, project_id: &str) -> Result<AgentConfigResponse, AppError> {
        // Try to get existing config
        let config = sqlx::query_as::<_, AgentConfigRow>(
            "SELECT project_id, agent_md_content, features_raw, created_at, updated_at
             FROM project_agent_configs
             WHERE project_id = ?"
        )
        .bind(project_id)
        .fetch_optional(&self.db_pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        match config {
            Some(c) => Ok(c.into()),
            None => {
                // Create default config
                self.create_default_config(project_id).await
            }
        }
    }

    /// Create a default agent configuration for a project.
    async fn create_default_config(&self, project_id: &str) -> Result<AgentConfigResponse, AppError> {
        let now = Utc::now().timestamp();

        sqlx::query(
            "INSERT INTO project_agent_configs (project_id, agent_md_content, features_raw, created_at, updated_at)
             VALUES (?, ?, NULL, ?, ?)"
        )
        .bind(project_id)
        .bind(DEFAULT_AGENT_MD)
        .bind(now)
        .bind(now)
        .execute(&self.db_pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(AgentConfigResponse {
            project_id: project_id.to_string(),
            agent_md_content: Some(DEFAULT_AGENT_MD.to_string()),
            features_raw: None,
            created_at: now,
            updated_at: now,
        })
    }

    /// Update agent configuration for a project.
    /// Creates the config if it doesn't exist.
    pub async fn update_config(
        &self,
        project_id: &str,
        request: UpdateAgentConfigRequest,
    ) -> Result<AgentConfigResponse, AppError> {
        let now = Utc::now().timestamp();

        // Check if config exists
        let existing: Option<(i64,)> = sqlx::query_as(
            "SELECT COUNT(*) FROM project_agent_configs WHERE project_id = ?"
        )
        .bind(project_id)
        .fetch_optional(&self.db_pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        let count = existing.map(|(c,)| c).unwrap_or(0);

        if count == 0 {
            // Insert new config
            sqlx::query(
                "INSERT INTO project_agent_configs (project_id, agent_md_content, features_raw, created_at, updated_at)
                 VALUES (?, ?, ?, ?, ?)"
            )
            .bind(project_id)
            .bind(&request.agent_md_content)
            .bind(&request.features_raw)
            .bind(now)
            .bind(now)
            .execute(&self.db_pool)
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))?;
        } else {
            // Update existing config
            // Only update fields that are provided
            if let Some(ref agent_md) = request.agent_md_content {
                sqlx::query(
                    "UPDATE project_agent_configs
                     SET agent_md_content = ?, updated_at = ?
                     WHERE project_id = ?"
                )
                .bind(agent_md)
                .bind(now)
                .bind(project_id)
                .execute(&self.db_pool)
                .await
                .map_err(|e| AppError::DatabaseError(e.to_string()))?;
            }

            if let Some(ref features_raw) = request.features_raw {
                sqlx::query(
                    "UPDATE project_agent_configs
                     SET features_raw = ?, updated_at = ?
                     WHERE project_id = ?"
                )
                .bind(features_raw)
                .bind(now)
                .bind(project_id)
                .execute(&self.db_pool)
                .await
                .map_err(|e| AppError::DatabaseError(e.to_string()))?;
            }
        }

        // Return the updated config
        self.get_config(project_id).await
    }

    /// Delete agent configuration for a project.
    /// Called when project is deleted.
    pub async fn delete_config(&self, project_id: &str) -> Result<(), AppError> {
        sqlx::query(
            "DELETE FROM project_agent_configs WHERE project_id = ?"
        )
        .bind(project_id)
        .execute(&self.db_pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_agent_md() {
        assert!(DEFAULT_AGENT_MD.contains("# Project Agent Configuration"));
        assert!(DEFAULT_AGENT_MD.contains("## Overview"));
        assert!(DEFAULT_AGENT_MD.contains("## Tech Stack"));
    }

    #[test]
    fn test_update_request_serialization() {
        let request = UpdateAgentConfigRequest {
            agent_md_content: Some("# My Project".to_string()),
            features_raw: Some("AUTH - Authentication".to_string()),
        };

        let json = serde_json::to_string(&request).unwrap();
        assert!(json.contains("agent_md_content"));
        assert!(json.contains("features_raw"));
    }

    #[test]
    fn test_agent_config_row_to_response() {
        let row = AgentConfigRow {
            project_id: "test-project".to_string(),
            agent_md_content: Some("# Test".to_string()),
            features_raw: Some("AUTH - Auth".to_string()),
            created_at: 1700000000,
            updated_at: 1700000100,
        };

        let response: AgentConfigResponse = row.into();
        assert_eq!(response.project_id, "test-project");
        assert_eq!(response.agent_md_content, Some("# Test".to_string()));
        assert_eq!(response.features_raw, Some("AUTH - Auth".to_string()));
    }
}
