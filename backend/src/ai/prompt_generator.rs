//! LLM-assisted prompt generation (P5-023)
//!
//! This module provides AI-assisted system prompt generation for projects.
//! It analyzes the codebase structure and generates context-aware prompts.

use std::sync::Arc;
use serde::{Deserialize, Serialize};

use crate::config::TaskModelsConfig;
use crate::db::falkordb::FalkorDBClient;
use crate::db::graph_schema::{get_graph_name, NodeType};
use crate::error::AppError;
use super::{LLMProvider, LLMConfig, generate_json};

/// Request for prompt generation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeneratePromptRequest {
    /// Project name
    pub project_name: String,
    /// Brief description of the project
    pub project_description: Option<String>,
    /// Technology stack hints (e.g., ["rust", "react", "postgres"])
    #[serde(default)]
    pub tech_stack: Vec<String>,
    /// Business domain hints
    pub domain: Option<String>,
    /// Specific focus areas for the prompt
    #[serde(default)]
    pub focus_areas: Vec<String>,
}

/// Response from prompt generation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeneratePromptResponse {
    /// Generated system prompt content
    pub content: String,
    /// Detected project characteristics
    pub detected: DetectedCharacteristics,
    /// Confidence score (0-1)
    pub confidence: f32,
    /// Suggestions for improvement
    #[serde(default)]
    pub suggestions: Vec<String>,
}

/// Detected characteristics from codebase analysis
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DetectedCharacteristics {
    /// Project architecture type
    pub architecture: String,
    /// Main technologies/languages
    #[serde(default)]
    pub technologies: Vec<String>,
    /// Business domains
    #[serde(default)]
    pub domains: Vec<String>,
    /// Number of packages
    pub package_count: i64,
    /// Number of classes/modules
    pub class_count: i64,
    /// Number of functions/methods
    pub function_count: i64,
}

/// LLM output for prompt generation
#[derive(Debug, Clone, Serialize, Deserialize)]
struct LLMPromptGenerationOutput {
    /// Generated system prompt
    pub system_prompt: String,
    /// Detected architecture
    pub architecture: String,
    /// Detected business domains
    #[serde(default)]
    pub domains: Vec<String>,
    /// Confidence score
    #[serde(default = "default_confidence")]
    pub confidence: f32,
    /// Suggestions
    #[serde(default)]
    pub suggestions: Vec<String>,
}

fn default_confidence() -> f32 {
    0.8
}

/// Prompt generator service
pub struct PromptGenerator {
    falkordb_client: FalkorDBClient,
    llm_provider: Arc<dyn LLMProvider>,
    /// Per-task model configuration from .env
    task_models: Option<TaskModelsConfig>,
}

impl PromptGenerator {
    /// Create a new PromptGenerator
    pub fn new(
        falkordb_client: FalkorDBClient,
        llm_provider: Arc<dyn LLMProvider>,
    ) -> Self {
        Self {
            falkordb_client,
            llm_provider,
            task_models: None,
        }
    }

    /// Create with task model configuration from .env
    pub fn with_task_models(
        falkordb_client: FalkorDBClient,
        llm_provider: Arc<dyn LLMProvider>,
        task_models: TaskModelsConfig,
    ) -> Self {
        Self {
            falkordb_client,
            llm_provider,
            task_models: Some(task_models),
        }
    }

    /// Get model name for system prompt generation from task_models config
    fn get_system_prompt_model(&self) -> String {
        self.task_models
            .as_ref()
            .map(|c| c.system_prompt.model.clone())
            .unwrap_or_default()
    }

    /// Generate a system prompt for a project using LLM analysis
    pub async fn generate_prompt(
        &self,
        project_id: &str,
        request: GeneratePromptRequest,
    ) -> Result<GeneratePromptResponse, AppError> {
        // Analyze codebase structure from FalkorDB
        let stats = self.get_codebase_stats(project_id).await?;
        let sample_packages = self.get_sample_packages(project_id, 10).await?;
        let sample_classes = self.get_sample_classes(project_id, 15).await?;

        // Build analysis prompt
        let prompt = self.build_generation_prompt(
            &request,
            &stats,
            &sample_packages,
            &sample_classes,
        );

        // Use per-task model from config
        let model = self.get_system_prompt_model();
        let llm_config = LLMConfig {
            model,
            temperature: Some(0.3), // Slightly creative but still focused
            max_tokens: Some(2048),
            ..Default::default()
        };

        let response: LLMPromptGenerationOutput = generate_json(
            self.llm_provider.as_ref(),
            &prompt,
            None,
            Some(llm_config),
        ).await?;

        // Collect technologies from stats
        let mut technologies = request.tech_stack.clone();
        // Add detected languages from the codebase
        technologies.extend(self.detect_languages(project_id).await?);
        technologies.sort();
        technologies.dedup();

        Ok(GeneratePromptResponse {
            content: response.system_prompt,
            detected: DetectedCharacteristics {
                architecture: response.architecture,
                technologies,
                domains: response.domains,
                package_count: stats.package_count,
                class_count: stats.class_count,
                function_count: stats.function_count,
            },
            confidence: response.confidence,
            suggestions: response.suggestions,
        })
    }

    /// Get codebase statistics
    async fn get_codebase_stats(&self, project_id: &str) -> Result<CodebaseStats, AppError> {
        let graph_name = get_graph_name(project_id);
        // Note: tenant_id filter removed - graph-per-tenant isolation via graph_name

        // Count packages
        let package_query = format!(
            "MATCH (p:{}) RETURN count(p) as count",
            NodeType::Package.as_str()
        );
        let package_result = self.falkordb_client
            .query_with_stats(&graph_name, &package_query)
            .map_err(|e| AppError::InternalError(format!("Failed to count packages: {}", e)))?;
        let package_count = parse_count(&package_result.data);

        // Count classes (Schema V2: DefinitionNode with definition_type)
        let class_query = "MATCH (c:DefinitionNode {definition_type: 'Class'}) RETURN count(c) as count";
        let class_result = self.falkordb_client
            .query_with_stats(&graph_name, class_query)
            .map_err(|e| AppError::InternalError(format!("Failed to count classes: {}", e)))?;
        let class_count = parse_count(&class_result.data);

        // Count functions (Schema V2: DefinitionNode with definition_type in ['Function', 'Method'])
        let func_query = "MATCH (f:DefinitionNode) WHERE f.definition_type IN ['Function', 'Method'] RETURN count(f) as count";
        let func_result = self.falkordb_client
            .query_with_stats(&graph_name, func_query)
            .map_err(|e| AppError::InternalError(format!("Failed to count functions: {}", e)))?;
        let function_count = parse_count(&func_result.data);

        // Count modules (Schema V2: DefinitionNode with definition_type)
        let module_query = "MATCH (m:DefinitionNode {definition_type: 'Module'}) RETURN count(m) as count";
        let module_result = self.falkordb_client
            .query_with_stats(&graph_name, &module_query)
            .map_err(|e| AppError::InternalError(format!("Failed to count modules: {}", e)))?;
        let module_count = parse_count(&module_result.data);

        // Count files
        let file_query = format!(
            "MATCH (f:{}) RETURN count(f) as count",
            NodeType::File.as_str()
        );
        let file_result = self.falkordb_client
            .query_with_stats(&graph_name, &file_query)
            .map_err(|e| AppError::InternalError(format!("Failed to count files: {}", e)))?;
        let file_count = parse_count(&file_result.data);

        Ok(CodebaseStats {
            package_count,
            class_count,
            module_count,
            function_count,
            file_count,
        })
    }

    /// Get sample package names
    async fn get_sample_packages(&self, project_id: &str, limit: i64) -> Result<Vec<String>, AppError> {
        let graph_name = get_graph_name(project_id);
        // Note: tenant_id filter removed - graph-per-tenant isolation via graph_name

        let query = format!(
            "MATCH (p:{}) RETURN p.name as name LIMIT {}",
            NodeType::Package.as_str(),
            limit
        );

        let result = self.falkordb_client
            .query_with_stats(&graph_name, &query)
            .map_err(|e| AppError::InternalError(format!("Failed to get packages: {}", e)))?;

        Ok(result.data.iter().skip(1).filter_map(|row| row.first().cloned()).collect())
    }

    /// Get sample class names with their packages
    async fn get_sample_classes(&self, project_id: &str, limit: i64) -> Result<Vec<String>, AppError> {
        let graph_name = get_graph_name(project_id);
        // Note: tenant_id filter removed - graph-per-tenant isolation via graph_name
        // Schema V2: Using DefinitionNode with definition_type property

        let query = format!(
            "MATCH (c:DefinitionNode {{definition_type: 'Class'}}) RETURN c.qualified_name as qn LIMIT {}",
            limit
        );

        let result = self.falkordb_client
            .query_with_stats(&graph_name, &query)
            .map_err(|e| AppError::InternalError(format!("Failed to get classes: {}", e)))?;

        Ok(result.data.iter().skip(1).filter_map(|row| row.first().cloned()).collect())
    }

    /// Detect programming languages from file extensions
    async fn detect_languages(&self, project_id: &str) -> Result<Vec<String>, AppError> {
        let graph_name = get_graph_name(project_id);
        // Note: tenant_id filter removed - graph-per-tenant isolation via graph_name

        let query = format!(
            "MATCH (f:{}) RETURN DISTINCT f.language as lang LIMIT 20",
            NodeType::File.as_str()
        );

        let result = self.falkordb_client
            .query_with_stats(&graph_name, &query)
            .map_err(|e| AppError::InternalError(format!("Failed to get languages: {}", e)))?;

        Ok(result.data.iter()
            .skip(1)
            .filter_map(|row| row.first().cloned())
            .filter(|s| !s.is_empty() && s != "null")
            .collect())
    }

    /// Build the prompt for LLM-based generation
    fn build_generation_prompt(
        &self,
        request: &GeneratePromptRequest,
        stats: &CodebaseStats,
        sample_packages: &[String],
        sample_classes: &[String],
    ) -> String {
        let tech_stack_str = if request.tech_stack.is_empty() {
            "Not specified".to_string()
        } else {
            request.tech_stack.join(", ")
        };

        let focus_str = if request.focus_areas.is_empty() {
            "General code analysis and understanding".to_string()
        } else {
            request.focus_areas.join(", ")
        };

        let packages_str = if sample_packages.is_empty() {
            "No packages detected".to_string()
        } else {
            sample_packages.join("\n  - ")
        };

        let classes_str = if sample_classes.is_empty() {
            "No classes detected".to_string()
        } else {
            sample_classes.iter().take(10).cloned().collect::<Vec<_>>().join("\n  - ")
        };

        format!(r#"# Task: Generate a System Prompt for Code Analysis

## Project Information
- **Name**: {}
- **Description**: {}
- **Tech Stack**: {}
- **Domain**: {}
- **Focus Areas**: {}

## Codebase Statistics
- Packages: {}
- Classes: {}
- Modules: {}
- Functions/Methods: {}
- Files: {}

## Sample Package Names
  - {}

## Sample Class Names
  - {}

## Instructions
Based on the project information and codebase analysis above, generate a comprehensive system prompt
that will be used to guide AI code analysis for this project.

The system prompt should:
1. Describe the project's purpose and architecture
2. List key technologies and frameworks used
3. Identify business domains and main features
4. Provide context for understanding code semantics
5. Define coding conventions and patterns likely used

## Required Output (JSON)
Return a JSON object with these fields:
- system_prompt: The generated system prompt (2-4 paragraphs, comprehensive but concise)
- architecture: Detected architecture type (Monolith, Microservices, ModularMonolith, Library, CLI, WebApp, API)
- domains: Array of detected business domains
- confidence: Confidence score 0.0-1.0
- suggestions: Array of suggestions for improving the prompt with more context

Return ONLY valid JSON, no markdown code blocks."#,
            request.project_name,
            request.project_description.as_deref().unwrap_or("No description provided"),
            tech_stack_str,
            request.domain.as_deref().unwrap_or("General"),
            focus_str,
            stats.package_count,
            stats.class_count,
            stats.module_count,
            stats.function_count,
            stats.file_count,
            packages_str,
            classes_str,
        )
    }
}

/// Internal codebase statistics
struct CodebaseStats {
    package_count: i64,
    class_count: i64,
    module_count: i64,
    function_count: i64,
    file_count: i64,
}

/// Parse count from query result
fn parse_count(data: &[Vec<String>]) -> i64 {
    data.iter()
        .skip(1)
        .next()
        .and_then(|row| row.first())
        .and_then(|s| s.parse::<i64>().ok())
        .unwrap_or(0)
}

/// Escape special characters for Cypher string
fn escape_cypher_string(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('\'', "\\'")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_count() {
        let data = vec![
            vec!["count".to_string()],
            vec!["42".to_string()],
        ];
        assert_eq!(parse_count(&data), 42);
    }

    #[test]
    fn test_parse_count_empty() {
        let data: Vec<Vec<String>> = vec![];
        assert_eq!(parse_count(&data), 0);
    }

    #[test]
    fn test_escape_cypher_string() {
        assert_eq!(escape_cypher_string("test"), "test");
        assert_eq!(escape_cypher_string("it's"), "it\\'s");
    }
}
