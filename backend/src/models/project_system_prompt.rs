//! Project System Prompt model (P5-021, P5-024)
//!
//! Stores Claude.MD-style system prompts for each project.
//! These prompts provide context to the LLM during code analysis and enrichment.

use serde::{Deserialize, Serialize};
use sqlx::FromRow;

/// How was the system prompt created
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, sqlx::Type)]
#[sqlx(type_name = "ENUM", rename_all = "PascalCase")]
#[serde(rename_all = "PascalCase")]
pub enum PromptCreationMethod {
    Template,
    LLMGenerated,
    Manual,
    Hybrid,
}

impl Default for PromptCreationMethod {
    fn default() -> Self {
        PromptCreationMethod::Manual
    }
}

/// Database row for project_system_prompts table
#[derive(Debug, Clone, FromRow)]
pub struct ProjectSystemPromptRow {
    pub id: String,
    pub project_id: String,
    pub version: String,
    pub content: String,
    pub creation_method: String,
    pub template_id: Option<String>,
    pub generated_by_model: Option<String>,
    pub last_edited_by: Option<String>,
    pub codebase_hash: Option<String>,
    pub is_active: bool,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

/// Request to create/update a system prompt
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateSystemPromptRequest {
    /// The actual system prompt content (Markdown format)
    pub content: String,
    /// Creation method
    #[serde(default)]
    pub creation_method: PromptCreationMethod,
    /// Template used (if any)
    pub template_id: Option<String>,
}

/// Request to update a system prompt
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateSystemPromptRequest {
    /// The actual system prompt content (Markdown format)
    pub content: String,
}

/// Request to generate system prompt using LLM
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GenerateSystemPromptRequest {
    /// Base template to use (optional)
    pub template_id: Option<String>,
    /// Additional context to include
    pub additional_context: Option<String>,
}

/// System prompt response (API response format)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectSystemPromptResponse {
    pub id: String,
    pub project_id: String,
    pub version: String,
    pub content: String,
    pub creation_method: String,
    pub template_id: Option<String>,
    pub generated_by_model: Option<String>,
    pub last_edited_by: Option<String>,
    pub codebase_hash: Option<String>,
    pub is_active: bool,
    pub is_stale: bool,
    pub created_at: String,
    pub updated_at: String,
}

impl From<ProjectSystemPromptRow> for ProjectSystemPromptResponse {
    fn from(row: ProjectSystemPromptRow) -> Self {
        ProjectSystemPromptResponse {
            id: row.id,
            project_id: row.project_id,
            version: row.version,
            content: row.content,
            creation_method: row.creation_method,
            template_id: row.template_id,
            generated_by_model: row.generated_by_model,
            last_edited_by: row.last_edited_by,
            codebase_hash: row.codebase_hash.clone(),
            is_active: row.is_active,
            is_stale: false, // Calculated separately
            created_at: row.created_at.to_rfc3339(),
            updated_at: row.updated_at.to_rfc3339(),
        }
    }
}

/// System prompt template (for template selection)
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct SystemPromptTemplate {
    pub id: String,
    pub name: String,
    pub description: String,
    pub template_content: String,
    pub category: String,
    pub variables: String, // JSON array of variable names
    pub is_system: bool,
    pub display_order: i32,
}

/// Simplified template info for listing
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemPromptTemplateInfo {
    pub id: String,
    pub name: String,
    pub description: String,
    pub category: String,
    pub variables: Vec<String>,
}

impl From<SystemPromptTemplate> for SystemPromptTemplateInfo {
    fn from(template: SystemPromptTemplate) -> Self {
        let variables: Vec<String> = serde_json::from_str(&template.variables)
            .unwrap_or_default();

        SystemPromptTemplateInfo {
            id: template.id,
            name: template.name,
            description: template.description,
            category: template.category,
            variables,
        }
    }
}

/// Request to create prompt from template
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateFromTemplateRequest {
    /// Template ID to use
    pub template_id: String,
    /// Template variables (key-value pairs)
    pub variables: std::collections::HashMap<String, serde_json::Value>,
}

/// Version history entry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemPromptVersionInfo {
    pub id: String,
    pub version: String,
    pub creation_method: String,
    pub is_active: bool,
    pub created_at: String,
    pub updated_at: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_creation_method_default() {
        let method = PromptCreationMethod::default();
        assert_eq!(method, PromptCreationMethod::Manual);
    }

    #[test]
    fn test_creation_method_serialization() {
        let method = PromptCreationMethod::LLMGenerated;
        let json = serde_json::to_string(&method).unwrap();
        assert_eq!(json, "\"LLMGenerated\"");
    }
}
