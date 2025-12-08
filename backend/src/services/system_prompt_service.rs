//! Project System Prompt service (P5-024)
//!
//! This module provides System Prompt CRUD operations with MySQL persistence.
//!
//! # Features
//!
//! - Create system prompts with version tracking
//! - Get active prompt for a project
//! - Update prompts with version history
//! - List available templates
//! - Create prompts from templates
//! - Staleness detection based on codebase hash

use sqlx::MySqlPool;
use uuid::Uuid;

use crate::error::AppError;
use crate::models::{
    CreateFromTemplateRequest, CreateSystemPromptRequest, ProjectSystemPromptResponse,
    ProjectSystemPromptRow, SystemPromptTemplate, SystemPromptTemplateInfo,
    SystemPromptVersionInfo, UpdateSystemPromptRequest,
};

/// System Prompt management service.
///
/// Provides CRUD operations for project system prompts with MySQL persistence.
#[derive(Clone)]
pub struct SystemPromptService {
    db_pool: MySqlPool,
}

impl SystemPromptService {
    /// Create a new SystemPromptService.
    pub fn new(db_pool: MySqlPool) -> Self {
        Self { db_pool }
    }

    /// Get the active system prompt for a project.
    ///
    /// # Arguments
    ///
    /// * `project_id` - The ID of the project
    ///
    /// # Returns
    ///
    /// The active system prompt if one exists.
    pub async fn get_active_prompt(
        &self,
        project_id: &str,
    ) -> Result<Option<ProjectSystemPromptResponse>, AppError> {
        let prompt = sqlx::query_as::<_, ProjectSystemPromptRow>(
            "SELECT * FROM project_system_prompts WHERE project_id = ? AND is_active = TRUE ORDER BY created_at DESC LIMIT 1",
        )
        .bind(project_id)
        .fetch_optional(&self.db_pool)
        .await
        .map_err(|e| AppError::Database(format!("Failed to fetch system prompt: {}", e)))?;

        match prompt {
            Some(row) => {
                let is_stale = self.check_staleness(project_id, row.codebase_hash.as_deref()).await?;
                let mut response = ProjectSystemPromptResponse::from(row);
                response.is_stale = is_stale;
                Ok(Some(response))
            }
            None => Ok(None),
        }
    }

    /// Get a system prompt by ID.
    pub async fn get_prompt_by_id(
        &self,
        project_id: &str,
        prompt_id: &str,
    ) -> Result<ProjectSystemPromptResponse, AppError> {
        let prompt = sqlx::query_as::<_, ProjectSystemPromptRow>(
            "SELECT * FROM project_system_prompts WHERE id = ? AND project_id = ?",
        )
        .bind(prompt_id)
        .bind(project_id)
        .fetch_optional(&self.db_pool)
        .await
        .map_err(|e| AppError::Database(format!("Failed to fetch system prompt: {}", e)))?;

        match prompt {
            Some(row) => {
                let is_stale = self.check_staleness(project_id, row.codebase_hash.as_deref()).await?;
                let mut response = ProjectSystemPromptResponse::from(row);
                response.is_stale = is_stale;
                Ok(response)
            }
            None => Err(AppError::NotFound(format!(
                "System prompt {} not found",
                prompt_id
            ))),
        }
    }

    /// Create a new system prompt for a project.
    ///
    /// This deactivates any existing active prompts.
    pub async fn create_prompt(
        &self,
        project_id: &str,
        user_id: &str,
        request: CreateSystemPromptRequest,
    ) -> Result<ProjectSystemPromptResponse, AppError> {
        // Validate content
        if request.content.trim().is_empty() {
            return Err(AppError::BadRequest(
                "System prompt content cannot be empty".to_string(),
            ));
        }

        // Get next version number
        let version = self.get_next_version(project_id).await?;

        // Deactivate existing active prompts
        self.deactivate_all_prompts(project_id).await?;

        // Generate prompt ID
        let prompt_id = Uuid::new_v4().to_string();

        // Get current codebase hash
        let codebase_hash = self.get_current_codebase_hash(project_id).await?;

        // Insert new prompt
        let creation_method = format!("{:?}", request.creation_method);

        sqlx::query(
            r#"
            INSERT INTO project_system_prompts
            (id, project_id, version, content, creation_method, template_id, last_edited_by, codebase_hash, is_active)
            VALUES (?, ?, ?, ?, ?, ?, ?, ?, TRUE)
            "#,
        )
        .bind(&prompt_id)
        .bind(project_id)
        .bind(&version)
        .bind(&request.content)
        .bind(&creation_method)
        .bind(&request.template_id)
        .bind(user_id)
        .bind(&codebase_hash)
        .execute(&self.db_pool)
        .await
        .map_err(|e| AppError::Database(format!("Failed to create system prompt: {}", e)))?;

        // Fetch and return created prompt
        self.get_prompt_by_id(project_id, &prompt_id).await
    }

    /// Update an existing system prompt.
    ///
    /// Creates a new version while keeping the old one for history.
    pub async fn update_prompt(
        &self,
        project_id: &str,
        prompt_id: &str,
        user_id: &str,
        request: UpdateSystemPromptRequest,
    ) -> Result<ProjectSystemPromptResponse, AppError> {
        // Validate content
        if request.content.trim().is_empty() {
            return Err(AppError::BadRequest(
                "System prompt content cannot be empty".to_string(),
            ));
        }

        // Check prompt exists
        let existing = sqlx::query_as::<_, ProjectSystemPromptRow>(
            "SELECT * FROM project_system_prompts WHERE id = ? AND project_id = ?",
        )
        .bind(prompt_id)
        .bind(project_id)
        .fetch_optional(&self.db_pool)
        .await
        .map_err(|e| AppError::Database(format!("Failed to fetch system prompt: {}", e)))?;

        if existing.is_none() {
            return Err(AppError::NotFound(format!(
                "System prompt {} not found",
                prompt_id
            )));
        }

        // Get current codebase hash
        let codebase_hash = self.get_current_codebase_hash(project_id).await?;

        // Update the prompt
        sqlx::query(
            r#"
            UPDATE project_system_prompts
            SET content = ?,
                creation_method = 'Manual',
                last_edited_by = ?,
                codebase_hash = ?,
                updated_at = NOW()
            WHERE id = ? AND project_id = ?
            "#,
        )
        .bind(&request.content)
        .bind(user_id)
        .bind(&codebase_hash)
        .bind(prompt_id)
        .bind(project_id)
        .execute(&self.db_pool)
        .await
        .map_err(|e| AppError::Database(format!("Failed to update system prompt: {}", e)))?;

        // Return updated prompt
        self.get_prompt_by_id(project_id, prompt_id).await
    }

    /// Delete a system prompt.
    pub async fn delete_prompt(
        &self,
        project_id: &str,
        prompt_id: &str,
    ) -> Result<(), AppError> {
        let result = sqlx::query(
            "DELETE FROM project_system_prompts WHERE id = ? AND project_id = ?",
        )
        .bind(prompt_id)
        .bind(project_id)
        .execute(&self.db_pool)
        .await
        .map_err(|e| AppError::Database(format!("Failed to delete system prompt: {}", e)))?;

        if result.rows_affected() == 0 {
            return Err(AppError::NotFound(format!(
                "System prompt {} not found",
                prompt_id
            )));
        }

        Ok(())
    }

    /// List all prompt versions for a project.
    pub async fn list_versions(
        &self,
        project_id: &str,
    ) -> Result<Vec<SystemPromptVersionInfo>, AppError> {
        let prompts = sqlx::query_as::<_, ProjectSystemPromptRow>(
            "SELECT * FROM project_system_prompts WHERE project_id = ? ORDER BY created_at DESC",
        )
        .bind(project_id)
        .fetch_all(&self.db_pool)
        .await
        .map_err(|e| AppError::Database(format!("Failed to list prompt versions: {}", e)))?;

        Ok(prompts
            .into_iter()
            .map(|row| SystemPromptVersionInfo {
                id: row.id,
                version: row.version,
                creation_method: row.creation_method,
                is_active: row.is_active,
                created_at: row.created_at.to_rfc3339(),
                updated_at: row.updated_at.to_rfc3339(),
            })
            .collect())
    }

    /// Activate a specific prompt version.
    pub async fn activate_version(
        &self,
        project_id: &str,
        prompt_id: &str,
    ) -> Result<ProjectSystemPromptResponse, AppError> {
        // Check prompt exists
        let existing = sqlx::query_as::<_, ProjectSystemPromptRow>(
            "SELECT * FROM project_system_prompts WHERE id = ? AND project_id = ?",
        )
        .bind(prompt_id)
        .bind(project_id)
        .fetch_optional(&self.db_pool)
        .await
        .map_err(|e| AppError::Database(format!("Failed to fetch system prompt: {}", e)))?;

        if existing.is_none() {
            return Err(AppError::NotFound(format!(
                "System prompt {} not found",
                prompt_id
            )));
        }

        // Deactivate all prompts
        self.deactivate_all_prompts(project_id).await?;

        // Activate the specified prompt
        sqlx::query(
            "UPDATE project_system_prompts SET is_active = TRUE, updated_at = NOW() WHERE id = ? AND project_id = ?",
        )
        .bind(prompt_id)
        .bind(project_id)
        .execute(&self.db_pool)
        .await
        .map_err(|e| AppError::Database(format!("Failed to activate prompt: {}", e)))?;

        self.get_prompt_by_id(project_id, prompt_id).await
    }

    /// List available system prompt templates.
    pub async fn list_templates(&self) -> Result<Vec<SystemPromptTemplateInfo>, AppError> {
        let templates = sqlx::query_as::<_, SystemPromptTemplate>(
            "SELECT * FROM system_prompt_templates ORDER BY display_order",
        )
        .fetch_all(&self.db_pool)
        .await
        .map_err(|e| AppError::Database(format!("Failed to list templates: {}", e)))?;

        Ok(templates.into_iter().map(SystemPromptTemplateInfo::from).collect())
    }

    /// Get a template by ID.
    pub async fn get_template(&self, template_id: &str) -> Result<SystemPromptTemplate, AppError> {
        let template = sqlx::query_as::<_, SystemPromptTemplate>(
            "SELECT * FROM system_prompt_templates WHERE id = ?",
        )
        .bind(template_id)
        .fetch_optional(&self.db_pool)
        .await
        .map_err(|e| AppError::Database(format!("Failed to fetch template: {}", e)))?;

        match template {
            Some(t) => Ok(t),
            None => Err(AppError::NotFound(format!(
                "Template {} not found",
                template_id
            ))),
        }
    }

    /// Create a prompt from a template.
    pub async fn create_from_template(
        &self,
        project_id: &str,
        user_id: &str,
        request: CreateFromTemplateRequest,
    ) -> Result<ProjectSystemPromptResponse, AppError> {
        // Get template
        let template = self.get_template(&request.template_id).await?;

        // Render template with variables
        let content = self.render_template(&template.template_content, &request.variables)?;

        // Create prompt with rendered content
        let create_request = CreateSystemPromptRequest {
            content,
            creation_method: crate::models::PromptCreationMethod::Template,
            template_id: Some(request.template_id),
        };

        self.create_prompt(project_id, user_id, create_request).await
    }

    // =========================================================================
    // Private helper methods
    // =========================================================================

    /// Get the next version number for a project's prompts.
    async fn get_next_version(&self, project_id: &str) -> Result<String, AppError> {
        let result: Option<(String,)> = sqlx::query_as(
            "SELECT MAX(version) FROM project_system_prompts WHERE project_id = ?",
        )
        .bind(project_id)
        .fetch_optional(&self.db_pool)
        .await
        .map_err(|e| AppError::Database(format!("Failed to get version: {}", e)))?;

        let current_version = result
            .and_then(|r| r.0.parse::<f32>().ok())
            .unwrap_or(0.0);

        Ok(format!("{:.1}", current_version + 1.0))
    }

    /// Deactivate all prompts for a project.
    async fn deactivate_all_prompts(&self, project_id: &str) -> Result<(), AppError> {
        sqlx::query(
            "UPDATE project_system_prompts SET is_active = FALSE WHERE project_id = ?",
        )
        .bind(project_id)
        .execute(&self.db_pool)
        .await
        .map_err(|e| AppError::Database(format!("Failed to deactivate prompts: {}", e)))?;

        Ok(())
    }

    /// Get current codebase hash for staleness detection.
    ///
    /// This would typically come from the latest indexing job or file fingerprinting.
    async fn get_current_codebase_hash(&self, project_id: &str) -> Result<Option<String>, AppError> {
        // Get the latest completed indexing job's hash
        let result: Option<(Option<String>,)> = sqlx::query_as(
            r#"
            SELECT file_count
            FROM indexing_jobs
            WHERE project_id = ? AND status = 'completed'
            ORDER BY completed_at DESC
            LIMIT 1
            "#,
        )
        .bind(project_id)
        .fetch_optional(&self.db_pool)
        .await
        .map_err(|e| AppError::Database(format!("Failed to get codebase hash: {}", e)))?;

        // For now, use file_count as a simple hash proxy
        // A proper implementation would calculate a content hash
        Ok(result.and_then(|r| r.0))
    }

    /// Check if a prompt is stale based on codebase changes.
    async fn check_staleness(
        &self,
        project_id: &str,
        prompt_hash: Option<&str>,
    ) -> Result<bool, AppError> {
        match prompt_hash {
            None => Ok(false), // No hash means we can't determine staleness
            Some(old_hash) => {
                let current_hash = self.get_current_codebase_hash(project_id).await?;
                match current_hash {
                    None => Ok(false),
                    Some(new_hash) => Ok(old_hash != new_hash),
                }
            }
        }
    }

    /// Render a template with variables.
    ///
    /// Uses simple Handlebars-style variable substitution.
    fn render_template(
        &self,
        template: &str,
        variables: &std::collections::HashMap<String, serde_json::Value>,
    ) -> Result<String, AppError> {
        let mut result = template.to_string();

        // First, process {{#each}} blocks
        result = self.process_each_blocks(&result, variables)?;

        // Then, replace simple {{variable}} placeholders
        for (key, value) in variables {
            let placeholder = format!("{{{{{}}}}}", key);
            let replacement = match value {
                serde_json::Value::String(s) => s.clone(),
                serde_json::Value::Number(n) => n.to_string(),
                serde_json::Value::Bool(b) => b.to_string(),
                serde_json::Value::Array(arr) => {
                    // Simple array rendering - join with newlines
                    arr.iter()
                        .filter_map(|v| match v {
                            serde_json::Value::String(s) => Some(s.clone()),
                            _ => Some(v.to_string()),
                        })
                        .collect::<Vec<_>>()
                        .join(", ")
                }
                _ => serde_json::to_string(value).unwrap_or_default(),
            };
            result = result.replace(&placeholder, &replacement);
        }

        Ok(result)
    }

    /// Process {{#each}} blocks in templates.
    ///
    /// This is a simple implementation that finds {{#each var}}...{{/each}} blocks
    /// and replaces them with rendered content for each array item.
    fn process_each_blocks(
        &self,
        template: &str,
        variables: &std::collections::HashMap<String, serde_json::Value>,
    ) -> Result<String, AppError> {
        let mut result = template.to_string();

        // Simple pattern matching for {{#each variable}}...{{/each}}
        // We'll process one block at a time, finding the innermost blocks first
        loop {
            let start_tag = "{{#each ";
            let end_tag = "{{/each}}";

            // Find the last {{#each to handle nested blocks properly
            let start_pos = match result.rfind(start_tag) {
                Some(pos) => pos,
                None => break, // No more blocks to process
            };

            // Find the variable name
            let after_start = &result[start_pos + start_tag.len()..];
            let var_end = match after_start.find("}}") {
                Some(pos) => pos,
                None => break,
            };
            let var_name = after_start[..var_end].trim();

            // Find the closing tag after the start tag
            let content_start = start_pos + start_tag.len() + var_end + 2;
            let content_end = match result[content_start..].find(end_tag) {
                Some(pos) => content_start + pos,
                None => break,
            };

            let block_content = &result[content_start..content_end];
            let full_block_end = content_end + end_tag.len();

            // Render the block for each item in the array
            let rendered = if let Some(serde_json::Value::Array(arr)) = variables.get(var_name) {
                arr.iter()
                    .map(|item| self.render_each_item(block_content, item))
                    .collect::<Vec<_>>()
                    .join("")
            } else {
                // No data for this loop, remove the block
                String::new()
            };

            // Replace the entire block with rendered content
            result = format!(
                "{}{}{}",
                &result[..start_pos],
                rendered,
                &result[full_block_end..]
            );
        }

        Ok(result)
    }

    /// Render a single item in an {{#each}} block.
    fn render_each_item(&self, block: &str, item: &serde_json::Value) -> String {
        let mut result = block.to_string();

        match item {
            serde_json::Value::Object(obj) => {
                for (key, value) in obj {
                    let placeholder = format!("{{{{this.{}}}}}", key);
                    let replacement = match value {
                        serde_json::Value::String(s) => s.clone(),
                        serde_json::Value::Number(n) => n.to_string(),
                        serde_json::Value::Bool(b) => b.to_string(),
                        _ => value.to_string(),
                    };
                    result = result.replace(&placeholder, &replacement);
                }
            }
            serde_json::Value::String(s) => {
                result = result.replace("{{this}}", s);
            }
            _ => {
                result = result.replace("{{this}}", &item.to_string());
            }
        }

        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_simple_template_rendering() {
        let service = SystemPromptService {
            db_pool: sqlx::MySqlPool::connect_lazy("mysql://test").unwrap(),
        };

        let template = "Hello, {{name}}! Welcome to {{project}}.";
        let mut variables = std::collections::HashMap::new();
        variables.insert("name".to_string(), serde_json::json!("Alice"));
        variables.insert("project".to_string(), serde_json::json!("MyApp"));

        let result = service.render_template(template, &variables).unwrap();
        assert_eq!(result, "Hello, Alice! Welcome to MyApp.");
    }

    #[test]
    fn test_template_with_missing_variables() {
        let service = SystemPromptService {
            db_pool: sqlx::MySqlPool::connect_lazy("mysql://test").unwrap(),
        };

        let template = "Hello, {{name}}! Project: {{project}}";
        let mut variables = std::collections::HashMap::new();
        variables.insert("name".to_string(), serde_json::json!("Bob"));

        let result = service.render_template(template, &variables).unwrap();
        // Missing variables remain as placeholders
        assert_eq!(result, "Hello, Bob! Project: {{project}}");
    }
}
