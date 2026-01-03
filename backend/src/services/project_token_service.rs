/// Project Token Service
///
/// This module provides project token management for MCP API authentication.
/// Project tokens allow external tools (like Claude Code) to access project data.

use chrono::{DateTime, Utc};
use sqlx::MySqlPool;
use uuid::Uuid;

use crate::error::AppError;
use crate::models::{
    CreateProjectTokenRequest, ProjectToken, ProjectTokenListResponse, ProjectTokenResponse,
};
use crate::utils::{hash_password, verify_password};

/// Token prefix for project tokens
const TOKEN_PREFIX: &str = "pkt_";

#[derive(Clone)]
pub struct ProjectTokenService {
    db_pool: MySqlPool,
}

impl ProjectTokenService {
    pub fn new(db_pool: MySqlPool) -> Self {
        ProjectTokenService { db_pool }
    }

    /// Generate a secure project token
    fn generate_token() -> String {
        let random_part = format!("{}{}", Uuid::new_v4(), Uuid::new_v4()).replace("-", "");
        format!("{}{}", TOKEN_PREFIX, random_part)
    }

    /// Create a new project token
    pub async fn create_token(
        &self,
        project_id: &str,
        user_id: &str,
        request: CreateProjectTokenRequest,
    ) -> Result<ProjectTokenResponse, AppError> {
        // Verify user has access to the project (is owner or member)
        self.verify_project_access(project_id, user_id).await?;

        // Generate token
        let token = Self::generate_token();
        let token_hash = hash_password(&token)?;
        let token_id = Uuid::new_v4().to_string();

        // Insert into database (also store token_value for internal tools)
        sqlx::query(
            r#"INSERT INTO project_tokens (id, project_id, token_hash, token_value, name, created_by, expires_at)
               VALUES (?, ?, ?, ?, ?, ?, ?)"#,
        )
        .bind(&token_id)
        .bind(project_id)
        .bind(&token_hash)
        .bind(&token)  // Store full token value
        .bind(&request.name)
        .bind(user_id)
        .bind(request.get_expires_at())
        .execute(&self.db_pool)
        .await
        .map_err(|e| AppError::Database(format!("Failed to create project token: {}", e)))?;

        // Fetch created token
        let created_token = sqlx::query_as::<_, ProjectToken>(
            "SELECT * FROM project_tokens WHERE id = ?"
        )
        .bind(&token_id)
        .fetch_one(&self.db_pool)
        .await
        .map_err(|e| AppError::Database(format!("Failed to fetch created token: {}", e)))?;

        Ok(ProjectTokenResponse {
            id: created_token.id,
            project_id: created_token.project_id,
            name: created_token.name,
            token, // Only returned once!
            expires_at: created_token.expires_at,
            created_at: created_token.created_at,
        })
    }

    /// List all tokens for a project
    pub async fn list_tokens(
        &self,
        project_id: &str,
        user_id: &str,
    ) -> Result<Vec<ProjectTokenListResponse>, AppError> {
        // Verify user has access to the project
        self.verify_project_access(project_id, user_id).await?;

        let tokens = sqlx::query_as::<_, ProjectToken>(
            "SELECT * FROM project_tokens WHERE project_id = ? ORDER BY created_at DESC"
        )
        .bind(project_id)
        .fetch_all(&self.db_pool)
        .await
        .map_err(|e| AppError::Database(format!("Failed to list project tokens: {}", e)))?;

        Ok(tokens.into_iter().map(ProjectTokenListResponse::from).collect())
    }

    /// Revoke a project token
    pub async fn revoke_token(
        &self,
        project_id: &str,
        token_id: &str,
        user_id: &str,
    ) -> Result<(), AppError> {
        // Verify user has access to the project
        self.verify_project_access(project_id, user_id).await?;

        // Update token to set revoked_at
        let result = sqlx::query(
            "UPDATE project_tokens SET revoked_at = NOW() WHERE id = ? AND project_id = ? AND revoked_at IS NULL"
        )
        .bind(token_id)
        .bind(project_id)
        .execute(&self.db_pool)
        .await
        .map_err(|e| AppError::Database(format!("Failed to revoke token: {}", e)))?;

        if result.rows_affected() == 0 {
            return Err(AppError::NotFound("Token not found or already revoked".to_string()));
        }

        Ok(())
    }

    /// Validate a project token and return the associated project_id
    /// This is used by the MCP auth middleware
    pub async fn validate_token(&self, token: &str) -> Result<String, AppError> {
        // Check token prefix
        if !token.starts_with(TOKEN_PREFIX) {
            return Err(AppError::Unauthorized("Invalid token format".to_string()));
        }

        // Fetch all active tokens (not expired, not revoked)
        let tokens = sqlx::query_as::<_, ProjectToken>(
            r#"SELECT * FROM project_tokens
               WHERE revoked_at IS NULL
               AND (expires_at IS NULL OR expires_at > NOW())"#
        )
        .fetch_all(&self.db_pool)
        .await
        .map_err(|e| AppError::Database(format!("Failed to fetch tokens: {}", e)))?;

        // Find matching token
        for token_record in tokens {
            if verify_password(token, &token_record.token_hash)? {
                // Update last_used_at
                let _ = sqlx::query("UPDATE project_tokens SET last_used_at = NOW() WHERE id = ?")
                    .bind(&token_record.id)
                    .execute(&self.db_pool)
                    .await;

                return Ok(token_record.project_id);
            }
        }

        Err(AppError::Unauthorized("Invalid or expired token".to_string()))
    }

    /// Get token info by ID (for display purposes, no token value)
    pub async fn get_token(
        &self,
        project_id: &str,
        token_id: &str,
        user_id: &str,
    ) -> Result<ProjectTokenListResponse, AppError> {
        // Verify user has access to the project
        self.verify_project_access(project_id, user_id).await?;

        let token = sqlx::query_as::<_, ProjectToken>(
            "SELECT * FROM project_tokens WHERE id = ? AND project_id = ?"
        )
        .bind(token_id)
        .bind(project_id)
        .fetch_optional(&self.db_pool)
        .await
        .map_err(|e| AppError::Database(format!("Failed to fetch token: {}", e)))?
        .ok_or_else(|| AppError::NotFound("Token not found".to_string()))?;

        Ok(ProjectTokenListResponse::from(token))
    }

    /// Verify that a user has access to a project (is owner)
    async fn verify_project_access(&self, project_id: &str, user_id: &str) -> Result<(), AppError> {
        let project = sqlx::query_scalar::<_, String>(
            "SELECT id FROM projects WHERE id = ? AND user_id = ?"
        )
        .bind(project_id)
        .bind(user_id)
        .fetch_optional(&self.db_pool)
        .await
        .map_err(|e| AppError::Database(format!("Failed to verify project access: {}", e)))?;

        if project.is_none() {
            return Err(AppError::Forbidden(
                "You don't have access to this project".to_string(),
            ));
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_token() {
        let token = ProjectTokenService::generate_token();
        assert!(token.starts_with(TOKEN_PREFIX));
        assert!(token.len() > TOKEN_PREFIX.len() + 32);
    }

    #[test]
    fn test_token_prefix() {
        assert_eq!(TOKEN_PREFIX, "pkt_");
    }
}
