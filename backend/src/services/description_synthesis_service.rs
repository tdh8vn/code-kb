//! Description Synthesis Service
//!
//! This service synthesizes optimized descriptions from enriched node data.
//! It runs after enrichment to generate descriptions optimized for semantic search.
//!
//! Key Features:
//! - Takes all enriched fields from custom_enrichment_data
//! - Generates comprehensive description via LLM
//! - Stores description field on graph nodes
//! - Configurable LLM model via TaskModelsConfig.description_synthesis

use std::sync::Arc;
use chrono::Utc;
use log::{debug, info, warn};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::MySqlPool;

use crate::ai::{LLMProvider, LLMConfig};
use crate::config::TaskModelsConfig;
use crate::db::falkordb::FalkorDBClient;
use crate::db::graph_schema::get_graph_name;
use crate::error::AppError;

// ============================================================================
// TYPES
// ============================================================================

/// Input for description synthesis
#[derive(Debug, Clone, Serialize)]
pub struct DescriptionSynthesisInput {
    /// Node qualified name
    pub qualified_name: String,
    /// Node type (Class, Method, Module, Function)
    pub node_type: String,
    /// Node short name
    pub name: String,
    /// File path
    pub file_path: String,
    /// Enriched data (from custom_enrichment_data JSON)
    pub enrichment_data: Value,
    /// Node classifications (e.g., ["Entity"], ["Controller"])
    pub classifications: Vec<String>,
}

/// Output from description synthesis
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DescriptionSynthesisOutput {
    /// Generated description optimized for semantic search
    pub description: String,
}

/// Result of batch synthesis
#[derive(Debug, Clone, Default)]
pub struct SynthesisResult {
    pub total: i32,
    pub synthesized: i32,
    pub skipped: i32,
    pub failed: i32,
}

// ============================================================================
// SERVICE
// ============================================================================

/// Service for synthesizing descriptions from enriched data
#[derive(Clone)]
pub struct DescriptionSynthesisService {
    db_pool: MySqlPool,
    falkordb_client: FalkorDBClient,
    llm_provider: Arc<dyn LLMProvider>,
    task_models: Option<TaskModelsConfig>,
}

impl DescriptionSynthesisService {
    /// Create a new DescriptionSynthesisService
    pub fn new(
        db_pool: MySqlPool,
        falkordb_client: FalkorDBClient,
        llm_provider: Arc<dyn LLMProvider>,
    ) -> Self {
        Self {
            db_pool,
            falkordb_client,
            llm_provider,
            task_models: None,
        }
    }

    /// Create with task-specific model configuration
    pub fn with_task_models(
        db_pool: MySqlPool,
        falkordb_client: FalkorDBClient,
        llm_provider: Arc<dyn LLMProvider>,
        task_models: TaskModelsConfig,
    ) -> Self {
        Self {
            db_pool,
            falkordb_client,
            llm_provider,
            task_models: Some(task_models),
        }
    }

    /// Get LLM config for description synthesis task
    fn get_llm_config(&self) -> Option<LLMConfig> {
        self.task_models.as_ref().map(|tm| LLMConfig {
            model: tm.description_synthesis.model.clone(),
            temperature: Some(0.3), // Low temperature for consistent output
            max_tokens: Some(2000), // Allow longer descriptions
            ..Default::default()
        })
    }

    /// Synthesize description for a single node
    pub async fn synthesize_description(
        &self,
        project_id: &str,
        input: &DescriptionSynthesisInput,
    ) -> Result<DescriptionSynthesisOutput, AppError> {
        // Build prompt from enrichment data
        let prompt = self.build_synthesis_prompt(input);
        let system_prompt = self.get_system_prompt();

        debug!(
            "Synthesizing description for {} ({})",
            input.qualified_name, input.node_type
        );

        // Call LLM
        let config = self.get_llm_config();
        let response = self.llm_provider
            .generate(&prompt, Some(&system_prompt), config)
            .await?;

        let description = response.content.trim().to_string();

        // Store description on node
        self.store_description(project_id, &input.qualified_name, &input.node_type, &description)
            .await?;

        info!(
            "Synthesized description for {} ({} chars)",
            input.qualified_name,
            description.len()
        );

        Ok(DescriptionSynthesisOutput { description })
    }

    /// Synthesize descriptions for all enriched nodes in a project
    pub async fn synthesize_all_descriptions(
        &self,
        project_id: &str,
        force_override: bool,
    ) -> Result<SynthesisResult, AppError> {
        let graph_name = get_graph_name(project_id);

        // Query all enriched nodes that need description synthesis
        let nodes = self.query_nodes_for_synthesis(&graph_name, force_override).await?;

        let mut result = SynthesisResult {
            total: nodes.len() as i32,
            ..Default::default()
        };

        for node in nodes {
            match self.synthesize_description(project_id, &node).await {
                Ok(_) => result.synthesized += 1,
                Err(e) => {
                    warn!(
                        "Failed to synthesize description for {}: {}",
                        node.qualified_name, e
                    );
                    result.failed += 1;
                }
            }
        }

        info!(
            "Description synthesis complete: {} synthesized, {} failed out of {} total",
            result.synthesized, result.failed, result.total
        );

        Ok(result)
    }

    /// Build the prompt for description synthesis
    fn build_synthesis_prompt(&self, input: &DescriptionSynthesisInput) -> String {
        let prompt = format!(
            r#"Generate a comprehensive description for the following {} that is optimized for semantic search and code understanding.

## Node Information
- **Name**: {}
- **Qualified Name**: {}
- **Type**: {}
- **File**: {}
- **Classifications**: {}

## Enriched Metadata
{}

## Instructions
Write a detailed description that:
1. Clearly explains what this {} does and its purpose
2. Mentions key technical details (dependencies, patterns, algorithms)
3. Includes business context and domain terminology
4. Uses keywords that developers would search for
5. Describes relationships with other components

Write the description as a single coherent paragraph or multiple paragraphs. Do not use markdown formatting, bullet points, or headers. Just plain text optimized for embedding and semantic search.

Description:"#,
            input.node_type,
            input.name,
            input.qualified_name,
            input.node_type,
            input.file_path,
            if input.classifications.is_empty() {
                "None".to_string()
            } else {
                input.classifications.join(", ")
            },
            self.format_enrichment_data(&input.enrichment_data),
            input.node_type.to_lowercase(),
        );

        prompt
    }

    /// Format enrichment data for the prompt
    fn format_enrichment_data(&self, data: &Value) -> String {
        match data {
            Value::Object(map) => {
                let mut lines = Vec::new();
                for (key, value) in map {
                    let formatted_value = match value {
                        Value::String(s) => s.clone(),
                        Value::Array(arr) => {
                            let items: Vec<String> = arr.iter()
                                .filter_map(|v| match v {
                                    Value::String(s) => Some(s.clone()),
                                    _ => Some(v.to_string()),
                                })
                                .collect();
                            items.join(", ")
                        }
                        Value::Null => continue,
                        _ => value.to_string(),
                    };

                    if !formatted_value.is_empty() && formatted_value != "null" {
                        // Convert snake_case to readable format
                        let readable_key = key.replace('_', " ");
                        lines.push(format!("- **{}**: {}", readable_key, formatted_value));
                    }
                }
                lines.join("\n")
            }
            _ => data.to_string(),
        }
    }

    /// Get system prompt for description synthesis
    fn get_system_prompt(&self) -> String {
        r#"You are a technical documentation expert specializing in code analysis and semantic search optimization.
Your task is to generate descriptions that:
- Are comprehensive yet concise
- Use precise technical terminology
- Include relevant keywords for search
- Explain both the "what" and "why" of the code
- Are written in clear, professional English

Output only the description text, no formatting or metadata."#.to_string()
    }

    /// Query nodes that need description synthesis
    async fn query_nodes_for_synthesis(
        &self,
        graph_name: &str,
        force_override: bool,
    ) -> Result<Vec<DescriptionSynthesisInput>, AppError> {
        // Query enriched nodes without description (or all if force_override)
        let where_clause = if force_override {
            "WHERE n.custom_enriched = true"
        } else {
            "WHERE n.custom_enriched = true AND (n.description IS NULL OR n.description = '')"
        };

        let query = format!(
            r#"MATCH (n:DefinitionNode)
               {}
               RETURN n.qualified_name as qualified_name,
                      n.name as name,
                      n.definition_type as node_type,
                      n.file_path as file_path,
                      n.custom_enrichment_data as enrichment_data,
                      n.node_classifications as classifications
               LIMIT 1000"#,
            where_clause
        );

        let result = self.falkordb_client
            .query_with_stats(graph_name, &query)
            .map_err(|e| AppError::DatabaseError(format!("FalkorDB query failed: {}", e)))?;

        let mut nodes = Vec::new();

        // Skip header row
        for row in result.data.iter().skip(1) {
            if row.len() >= 6 {
                let enrichment_data: Value = row.get(4)
                    .and_then(|s| if s.is_empty() || s == "null" { None } else { serde_json::from_str(s).ok() })
                    .unwrap_or(Value::Null);

                let classifications: Vec<String> = row.get(5)
                    .and_then(|s| if s.is_empty() || s == "null" { None } else { serde_json::from_str(s).ok() })
                    .unwrap_or_default();

                nodes.push(DescriptionSynthesisInput {
                    qualified_name: row.get(0).cloned().unwrap_or_default(),
                    name: row.get(1).cloned().unwrap_or_default(),
                    node_type: row.get(2).cloned().unwrap_or_default(),
                    file_path: row.get(3).cloned().unwrap_or_default(),
                    enrichment_data,
                    classifications,
                });
            }
        }

        Ok(nodes)
    }

    /// Store description on node in FalkorDB
    async fn store_description(
        &self,
        project_id: &str,
        qualified_name: &str,
        node_type: &str,
        description: &str,
    ) -> Result<(), AppError> {
        let graph_name = get_graph_name(project_id);
        let now = Utc::now().timestamp();

        // Escape for Cypher
        let escaped_qn = qualified_name.replace('\'', "\\'");
        let escaped_desc = description.replace('\'', "\\'").replace('\n', "\\n");

        let query = format!(
            r#"MATCH (n:DefinitionNode {{qualified_name: '{}', definition_type: '{}'}})
               SET n.description = '{}',
                   n.description_synthesized_at = {}
               RETURN n"#,
            escaped_qn,
            node_type,
            escaped_desc,
            now
        );

        self.falkordb_client
            .query(&graph_name, &query)
            .map_err(|e| AppError::InternalError(format!(
                "Failed to store description for {}: {}",
                qualified_name, e
            )))?;

        debug!("Stored description for {}", qualified_name);

        Ok(())
    }

    /// Synthesize description for a single node by qualified name
    /// Fetches node data from graph and synthesizes description
    pub async fn synthesize_for_node(
        &self,
        project_id: &str,
        qualified_name: &str,
    ) -> Result<DescriptionSynthesisOutput, AppError> {
        let graph_name = get_graph_name(project_id);

        // Query node data
        let escaped_qn = qualified_name.replace('\'', "\\'");
        let query = format!(
            r#"MATCH (n:DefinitionNode {{qualified_name: '{}'}})
               RETURN n.qualified_name as qualified_name,
                      n.name as name,
                      n.definition_type as node_type,
                      n.file_path as file_path,
                      n.custom_enrichment_data as enrichment_data,
                      n.node_classifications as classifications"#,
            escaped_qn
        );

        let result = self.falkordb_client
            .query_with_stats(&graph_name, &query)
            .map_err(|e| AppError::DatabaseError(format!("FalkorDB query failed: {}", e)))?;

        // Parse first result row
        let row = result.data.get(1)
            .ok_or_else(|| AppError::NotFound(format!("Node not found: {}", qualified_name)))?;

        if row.len() < 6 {
            return Err(AppError::InternalError("Incomplete node data".to_string()));
        }

        let enrichment_data: Value = row.get(4)
            .and_then(|s| if s.is_empty() || s == "null" { None } else { serde_json::from_str(s).ok() })
            .unwrap_or(Value::Null);

        let classifications: Vec<String> = row.get(5)
            .and_then(|s| if s.is_empty() || s == "null" { None } else { serde_json::from_str(s).ok() })
            .unwrap_or_default();

        let input = DescriptionSynthesisInput {
            qualified_name: row.get(0).cloned().unwrap_or_default(),
            name: row.get(1).cloned().unwrap_or_default(),
            node_type: row.get(2).cloned().unwrap_or_default(),
            file_path: row.get(3).cloned().unwrap_or_default(),
            enrichment_data,
            classifications,
        };

        self.synthesize_description(project_id, &input).await
    }
}

// ============================================================================
// HELPER FUNCTIONS
// ============================================================================

/// Escape string for Cypher query
fn escape_cypher_string(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('\'', "\\'")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
        .replace('\t', "\\t")
}
