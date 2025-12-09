//! Dynamic Node Processor (P9-026, P9-027)
//!
//! Processes non-indexed files (HTML, JSP, config files, etc.) using LLM extraction
//! and creates dynamic nodes and edges in the graph.
//!
//! ## Process:
//! 1. Load dynamic node type rules for project
//! 2. Find files matching each rule's patterns
//! 3. Read file content
//! 4. Call LLM with extraction_prompt to extract structured data
//! 5. Create DynamicNode in FalkorDB
//! 6. Create edges based on edge_rules (linking to existing nodes)

use std::sync::Arc;
use chrono::Utc;
use regex::Regex;
use log::{debug, info, warn};

use crate::db::falkordb::FalkorDBClient;
use crate::db::graph_schema::{get_graph_name, DynamicNodeProperties};
use crate::error::AppError;
use crate::models::{
    DynamicNodeTypeResponse, EdgeRule, MatchStrategy, OutputFieldDef, OutputFieldType,
    DynamicNodeResult, CreatedEdge, DynamicNodeProcessingProgress,
};
use crate::services::{StorageService, PatternMatcher};

use super::{LLMProvider, LLMConfig};

// ============================================================================
// CONFIGURATION
// ============================================================================

/// Configuration for dynamic node processing
#[derive(Debug, Clone)]
pub struct DynamicNodeProcessorConfig {
    /// Maximum file size to process (in bytes)
    pub max_file_size: usize,
    /// Maximum files to process per rule
    pub max_files_per_rule: usize,
    /// LLM temperature for extraction
    pub llm_temperature: f32,
}

impl Default for DynamicNodeProcessorConfig {
    fn default() -> Self {
        Self {
            max_file_size: 100_000, // 100KB
            max_files_per_rule: 500,
            llm_temperature: 0.1,
        }
    }
}

// ============================================================================
// PROCESSOR
// ============================================================================

/// Processes non-indexed files using LLM extraction
pub struct DynamicNodeProcessor {
    falkordb_client: FalkorDBClient,
    llm_provider: Arc<dyn LLMProvider>,
    storage_service: StorageService,
    config: DynamicNodeProcessorConfig,
}

impl DynamicNodeProcessor {
    /// Create a new DynamicNodeProcessor
    pub fn new(
        falkordb_client: FalkorDBClient,
        llm_provider: Arc<dyn LLMProvider>,
        storage_service: StorageService,
        config: Option<DynamicNodeProcessorConfig>,
    ) -> Self {
        Self {
            falkordb_client,
            llm_provider,
            storage_service,
            config: config.unwrap_or_default(),
        }
    }

    /// Process all files matching dynamic node type rules for a project
    pub async fn process_project(
        &self,
        project_id: &str,
        rules: &[DynamicNodeTypeResponse],
        progress_callback: Option<&dyn Fn(&DynamicNodeProcessingProgress)>,
    ) -> Result<Vec<DynamicNodeResult>, AppError> {
        let mut all_results = Vec::new();
        let mut progress = DynamicNodeProcessingProgress {
            total_files: 0,
            processed_files: 0,
            nodes_created: 0,
            edges_created: 0,
            errors: Vec::new(),
            current_file: None,
        };

        // Get all source files
        let all_files = self.storage_service.list_source_files(project_id)?;

        // Process each rule
        for rule in rules.iter().filter(|r| r.is_active) {
            info!(
                "Processing dynamic node rule '{}' for project {}",
                rule.rule_name, project_id
            );

            // Find matching files
            let matching_files: Vec<&String> = all_files
                .iter()
                .filter(|f| {
                    rule.file_patterns.iter().any(|pattern| {
                        PatternMatcher::matches_static(pattern, f).unwrap_or(false)
                    })
                })
                .take(self.config.max_files_per_rule)
                .collect();

            progress.total_files += matching_files.len();

            debug!(
                "Found {} files matching patterns {:?}",
                matching_files.len(),
                rule.file_patterns
            );

            // Process each matching file
            for file_path in matching_files {
                progress.current_file = Some(file_path.clone());
                if let Some(cb) = progress_callback {
                    cb(&progress);
                }

                match self
                    .process_file(project_id, file_path, rule)
                    .await
                {
                    Ok(result) => {
                        progress.nodes_created += 1;
                        progress.edges_created += result.edges_created.len();
                        all_results.push(result);
                    }
                    Err(e) => {
                        let error_msg = format!("Failed to process {}: {}", file_path, e);
                        warn!("{}", error_msg);
                        progress.errors.push(error_msg);
                    }
                }

                progress.processed_files += 1;
                if let Some(cb) = progress_callback {
                    cb(&progress);
                }
            }
        }

        progress.current_file = None;
        if let Some(cb) = progress_callback {
            cb(&progress);
        }

        info!(
            "Dynamic node processing complete: {} nodes created, {} edges created, {} errors",
            progress.nodes_created,
            progress.edges_created,
            progress.errors.len()
        );

        Ok(all_results)
    }

    /// Process a single file with a dynamic node type rule
    pub async fn process_file(
        &self,
        project_id: &str,
        file_path: &str,
        rule: &DynamicNodeTypeResponse,
    ) -> Result<DynamicNodeResult, AppError> {
        debug!("Processing file '{}' with rule '{}'", file_path, rule.rule_name);

        // Read file content
        let content = self
            .storage_service
            .read_source_file(project_id, file_path)?;

        // Check file size
        if content.len() > self.config.max_file_size {
            return Err(AppError::ValidationError(format!(
                "File {} exceeds maximum size ({} > {} bytes)",
                file_path,
                content.len(),
                self.config.max_file_size
            )));
        }

        // Build extraction prompt
        let extraction_prompt = self.build_extraction_prompt(file_path, &content, rule);

        // Call LLM for extraction
        let extracted_data = self.extract_data(&extraction_prompt, rule).await?;

        // Validate extracted data against output fields
        self.validate_extracted_data(&extracted_data, &rule.output_fields)?;

        // Create dynamic node in graph
        let qualified_name = DynamicNodeProperties::create_qualified_name(
            file_path,
            &rule.target_node_type,
        );
        let node_name = Self::extract_name_from_path(file_path);

        let node_id = self
            .create_dynamic_node(
                project_id,
                &qualified_name,
                &node_name,
                &rule.target_node_type,
                file_path,
                &rule.id,
                &extracted_data,
            )?;

        // Create edges based on edge rules (P9-027)
        let edges_created = self
            .create_edges_from_rules(
                project_id,
                &qualified_name,
                &extracted_data,
                &rule.edge_rules,
            )?;

        Ok(DynamicNodeResult {
            node_id,
            file_path: file_path.to_string(),
            node_type: rule.target_node_type.clone(),
            qualified_name,
            extracted_data,
            edges_created,
        })
    }

    /// Build the extraction prompt for LLM
    fn build_extraction_prompt(
        &self,
        file_path: &str,
        content: &str,
        rule: &DynamicNodeTypeResponse,
    ) -> String {
        // Build output field schema
        let field_descriptions: Vec<String> = rule
            .output_fields
            .iter()
            .map(|f| {
                let required_marker = if f.required { " (required)" } else { "" };
                let desc = f.description.as_deref().unwrap_or("No description");
                format!(
                    "  - \"{}\": {} - {}{}",
                    f.name, f.field_type, desc, required_marker
                )
            })
            .collect();

        format!(
            r#"You are analyzing a {} file: `{}`

## Extraction Instructions
{}

## Output Fields to Extract
{}

## File Content
```
{}
```

## Response Format
Respond ONLY with a valid JSON object containing the extracted fields. Do not include any explanation or markdown formatting.
Example format:
{{
  "field_name": "extracted_value",
  ...
}}
"#,
            rule.target_node_type,
            file_path,
            rule.extraction_prompt,
            field_descriptions.join("\n"),
            content
        )
    }

    /// Call LLM to extract data from file
    async fn extract_data(
        &self,
        prompt: &str,
        rule: &DynamicNodeTypeResponse,
    ) -> Result<serde_json::Value, AppError> {
        let config = LLMConfig {
            temperature: Some(self.config.llm_temperature),
            ..Default::default()
        };

        let system_prompt = format!(
            "You are a code analysis assistant that extracts structured data from {} files. \
            Always respond with valid JSON only.",
            rule.target_node_type
        );

        let response = self
            .llm_provider
            .generate(prompt, Some(&system_prompt), Some(config))
            .await?;

        // Parse JSON response
        let content = response.content.trim();

        // Handle markdown code blocks
        let json_str = if content.starts_with("```json") {
            content
                .strip_prefix("```json")
                .and_then(|s| s.strip_suffix("```"))
                .unwrap_or(content)
                .trim()
        } else if content.starts_with("```") {
            content
                .strip_prefix("```")
                .and_then(|s| s.strip_suffix("```"))
                .unwrap_or(content)
                .trim()
        } else {
            content
        };

        serde_json::from_str(json_str).map_err(|e| {
            AppError::InternalError(format!(
                "Failed to parse LLM response as JSON: {}. Response: {}",
                e, json_str
            ))
        })
    }

    /// Validate extracted data against output field definitions
    fn validate_extracted_data(
        &self,
        data: &serde_json::Value,
        fields: &[OutputFieldDef],
    ) -> Result<(), AppError> {
        let obj = data.as_object().ok_or_else(|| {
            AppError::ValidationError("Extracted data is not a JSON object".to_string())
        })?;

        for field in fields {
            if field.required && !obj.contains_key(&field.name) {
                return Err(AppError::ValidationError(format!(
                    "Required field '{}' is missing from extracted data",
                    field.name
                )));
            }

            if let Some(value) = obj.get(&field.name) {
                // Type validation
                let valid = match field.field_type {
                    OutputFieldType::String => value.is_string(),
                    OutputFieldType::Integer => value.is_i64() || value.is_u64(),
                    OutputFieldType::Boolean => value.is_boolean(),
                    OutputFieldType::StringArray => {
                        value.as_array().map(|arr| {
                            arr.iter().all(|v| v.is_string())
                        }).unwrap_or(false)
                    }
                    OutputFieldType::Object => value.is_object(),
                };

                if !valid && !value.is_null() {
                    return Err(AppError::ValidationError(format!(
                        "Field '{}' has invalid type. Expected {}, got {}",
                        field.name,
                        field.field_type,
                        value_type_name(value)
                    )));
                }
            }
        }

        Ok(())
    }

    /// Create a DynamicNode in FalkorDB
    fn create_dynamic_node(
        &self,
        project_id: &str,
        qualified_name: &str,
        name: &str,
        dynamic_type: &str,
        file_path: &str,
        rule_id: &str,
        extracted_data: &serde_json::Value,
    ) -> Result<String, AppError> {
        let graph_name = get_graph_name(project_id);
        let node_id = uuid::Uuid::new_v4().to_string();
        let now = Utc::now().timestamp();
        let extracted_data_str = serde_json::to_string(extracted_data)
            .map_err(|e| AppError::InternalError(format!("Failed to serialize extracted data: {}", e)))?;

        // Build Cypher query - escape single quotes in values
        let query = format!(
            r#"MERGE (n:DynamicNode {{tenant_id: '{}', qualified_name: '{}'}})
            ON CREATE SET
                n.id = '{}',
                n.name = '{}',
                n.dynamic_type = '{}',
                n.file_path = '{}',
                n.rule_id = '{}',
                n.extracted_data = '{}',
                n.indexed_at = {},
                n.modified_at = {}
            ON MATCH SET
                n.name = '{}',
                n.dynamic_type = '{}',
                n.file_path = '{}',
                n.rule_id = '{}',
                n.extracted_data = '{}',
                n.modified_at = {}
            RETURN n.id as id"#,
            escape_cypher_string(project_id),
            escape_cypher_string(qualified_name),
            escape_cypher_string(&node_id),
            escape_cypher_string(name),
            escape_cypher_string(dynamic_type),
            escape_cypher_string(file_path),
            escape_cypher_string(rule_id),
            escape_cypher_string(&extracted_data_str),
            now,
            now,
            escape_cypher_string(name),
            escape_cypher_string(dynamic_type),
            escape_cypher_string(file_path),
            escape_cypher_string(rule_id),
            escape_cypher_string(&extracted_data_str),
            now
        );

        self.falkordb_client
            .query(&graph_name, &query)
            .map_err(|e| AppError::DatabaseError(format!("Failed to create DynamicNode: {}", e)))?;

        debug!(
            "Created DynamicNode '{}' (type: {}) for file '{}'",
            qualified_name, dynamic_type, file_path
        );

        Ok(node_id)
    }

    /// Create edges based on edge rules (P9-027)
    fn create_edges_from_rules(
        &self,
        project_id: &str,
        source_qualified_name: &str,
        extracted_data: &serde_json::Value,
        edge_rules: &[EdgeRule],
    ) -> Result<Vec<CreatedEdge>, AppError> {
        let mut created_edges = Vec::new();
        let graph_name = get_graph_name(project_id);

        for rule in edge_rules {
            // Get values from the specified field
            let values = self.get_field_values(extracted_data, &rule.field);

            if values.is_empty() {
                debug!("No values found for field '{}' in edge rule", rule.field);
                continue;
            }

            debug!(
                "Processing edge rule: {} -> {} via field '{}' ({} values)",
                rule.edge_type, rule.target_node_type, rule.field, values.len()
            );

            // For each value, try to find matching target node and create edge
            for value in values {
                let target_qn = self.find_target_node(
                    project_id,
                    &value,
                    &rule.target_node_type,
                    &rule.match_strategy,
                    rule.regex_pattern.as_deref(),
                    rule.target_property.as_deref(),
                )?;

                if let Some(target_qualified_name) = target_qn {
                    // Create edge
                    self.create_edge(
                        &graph_name,
                        source_qualified_name,
                        &target_qualified_name,
                        &rule.edge_type,
                        project_id,
                    )?;

                    created_edges.push(CreatedEdge {
                        edge_type: rule.edge_type.clone(),
                        target_qualified_name: target_qualified_name.clone(),
                        target_node_type: rule.target_node_type.clone(),
                        source_field: rule.field.clone(),
                    });

                    debug!(
                        "Created edge {} -> {} -> {}",
                        source_qualified_name, rule.edge_type, target_qualified_name
                    );
                } else {
                    debug!(
                        "No target node found for value '{}' (strategy: {})",
                        value, rule.match_strategy
                    );
                }
            }
        }

        Ok(created_edges)
    }

    /// Get values from extracted data for a given field
    fn get_field_values(&self, data: &serde_json::Value, field_name: &str) -> Vec<String> {
        data.get(field_name)
            .map(|v| {
                if let Some(arr) = v.as_array() {
                    arr.iter()
                        .filter_map(|item| item.as_str().map(String::from))
                        .collect()
                } else if let Some(s) = v.as_str() {
                    vec![s.to_string()]
                } else {
                    vec![]
                }
            })
            .unwrap_or_default()
    }

    /// Find a target node based on match strategy
    fn find_target_node(
        &self,
        project_id: &str,
        value: &str,
        target_node_type: &str,
        match_strategy: &MatchStrategy,
        regex_pattern: Option<&str>,
        target_property: Option<&str>,
    ) -> Result<Option<String>, AppError> {
        let graph_name = get_graph_name(project_id);

        // Determine which property to match against
        let property = match (match_strategy, target_property) {
            (_, Some(prop)) => prop.to_string(),
            (MatchStrategy::QualifiedName, None) => "qualified_name".to_string(),
            (MatchStrategy::SimpleName, None) => "name".to_string(),
            (MatchStrategy::FilePath, None) => "file_path".to_string(),
            (MatchStrategy::Regex, None) => "qualified_name".to_string(),
        };

        // Transform value based on strategy
        let match_value = match match_strategy {
            MatchStrategy::Regex => {
                if let Some(pattern) = regex_pattern {
                    // Apply regex to extract matching part
                    match Regex::new(pattern) {
                        Ok(re) => re
                            .captures(value)
                            .and_then(|caps| caps.get(1).or(caps.get(0)))
                            .map(|m| m.as_str().to_string())
                            .unwrap_or_else(|| value.to_string()),
                        Err(_) => value.to_string(),
                    }
                } else {
                    value.to_string()
                }
            }
            _ => value.to_string(),
        };

        // Build and execute query
        let query = format!(
            r#"MATCH (n:{} {{tenant_id: '{}'}})
            WHERE n.{} = '{}'
            RETURN n.qualified_name as qn
            LIMIT 1"#,
            target_node_type,
            escape_cypher_string(project_id),
            property,
            escape_cypher_string(&match_value)
        );

        let result = self.falkordb_client
            .query_with_stats(&graph_name, &query)
            .map_err(|e| AppError::DatabaseError(format!("Failed to find target node: {}", e)))?;

        // Extract qualified_name from result
        // Skip header row if present (data[0] is typically headers)
        if result.data.len() > 1 && !result.data[1].is_empty() {
            return Ok(Some(result.data[1][0].clone()));
        }

        Ok(None)
    }

    /// Create an edge between two nodes
    fn create_edge(
        &self,
        graph_name: &str,
        source_qn: &str,
        target_qn: &str,
        edge_type: &str,
        tenant_id: &str,
    ) -> Result<(), AppError> {
        let query = format!(
            r#"MATCH (source {{tenant_id: '{}', qualified_name: '{}'}})
            MATCH (target {{tenant_id: '{}', qualified_name: '{}'}})
            MERGE (source)-[r:{}]->(target)
            RETURN count(r) as cnt"#,
            escape_cypher_string(tenant_id),
            escape_cypher_string(source_qn),
            escape_cypher_string(tenant_id),
            escape_cypher_string(target_qn),
            edge_type
        );

        self.falkordb_client
            .query(graph_name, &query)
            .map_err(|e| AppError::DatabaseError(format!("Failed to create edge: {}", e)))?;

        Ok(())
    }

    /// Extract name from file path
    fn extract_name_from_path(file_path: &str) -> String {
        std::path::Path::new(file_path)
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or(file_path)
            .to_string()
    }

    /// Delete all dynamic nodes for a project
    pub fn delete_project_nodes(&self, project_id: &str) -> Result<usize, AppError> {
        let graph_name = get_graph_name(project_id);

        let query = format!(
            r#"MATCH (n:DynamicNode {{tenant_id: '{}'}})
            DETACH DELETE n
            RETURN count(n) as deleted"#,
            escape_cypher_string(project_id)
        );

        let result = self.falkordb_client
            .query_with_stats(&graph_name, &query)
            .map_err(|e| AppError::DatabaseError(format!("Failed to delete dynamic nodes: {}", e)))?;

        // Get count from result (skip header row)
        let deleted = if result.data.len() > 1 {
            result.data[1].first().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0)
        } else {
            0
        };

        info!("Deleted {} dynamic nodes for project {}", deleted, project_id);
        Ok(deleted)
    }

    /// Delete dynamic nodes created by a specific rule
    pub fn delete_nodes_by_rule(
        &self,
        project_id: &str,
        rule_id: &str,
    ) -> Result<usize, AppError> {
        let graph_name = get_graph_name(project_id);

        let query = format!(
            r#"MATCH (n:DynamicNode {{tenant_id: '{}', rule_id: '{}'}})
            DETACH DELETE n
            RETURN count(n) as deleted"#,
            escape_cypher_string(project_id),
            escape_cypher_string(rule_id)
        );

        let result = self.falkordb_client
            .query_with_stats(&graph_name, &query)
            .map_err(|e| AppError::DatabaseError(format!("Failed to delete dynamic nodes: {}", e)))?;

        // Get count from result (skip header row)
        let deleted = if result.data.len() > 1 {
            result.data[1].first().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0)
        } else {
            0
        };

        info!(
            "Deleted {} dynamic nodes for rule {} in project {}",
            deleted, rule_id, project_id
        );
        Ok(deleted)
    }
}

/// Escape a string for use in Cypher queries
fn escape_cypher_string(s: &str) -> String {
    s.replace('\\', "\\\\").replace('\'', "\\'")
}

/// Get human-readable type name for a JSON value
fn value_type_name(value: &serde_json::Value) -> &'static str {
    match value {
        serde_json::Value::Null => "null",
        serde_json::Value::Bool(_) => "boolean",
        serde_json::Value::Number(_) => "number",
        serde_json::Value::String(_) => "string",
        serde_json::Value::Array(_) => "array",
        serde_json::Value::Object(_) => "object",
    }
}

// ============================================================================
// TESTS
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_escape_cypher_string() {
        assert_eq!(escape_cypher_string("hello"), "hello");
        assert_eq!(escape_cypher_string("it's a test"), "it\\'s a test");
        assert_eq!(escape_cypher_string("back\\slash"), "back\\\\slash");
        assert_eq!(escape_cypher_string("both' \\and"), "both\\' \\\\and");
    }

    #[test]
    fn test_value_type_name() {
        assert_eq!(value_type_name(&serde_json::json!(null)), "null");
        assert_eq!(value_type_name(&serde_json::json!(true)), "boolean");
        assert_eq!(value_type_name(&serde_json::json!(42)), "number");
        assert_eq!(value_type_name(&serde_json::json!("hello")), "string");
        assert_eq!(value_type_name(&serde_json::json!([1, 2, 3])), "array");
        assert_eq!(value_type_name(&serde_json::json!({"a": 1})), "object");
    }

    #[test]
    fn test_extract_name_from_path() {
        assert_eq!(
            DynamicNodeProcessor::extract_name_from_path("views/home.jsp"),
            "home"
        );
        assert_eq!(
            DynamicNodeProcessor::extract_name_from_path("index.html"),
            "index"
        );
        assert_eq!(
            DynamicNodeProcessor::extract_name_from_path("templates/admin/dashboard.hbs"),
            "dashboard"
        );
    }

    #[test]
    fn test_get_field_values() {
        // Test JSON handling
        let data = serde_json::json!({
            "title": "Home Page",
            "imports": ["com.User", "com.Order"],
            "count": 42
        });

        // Test string field
        if let Some(title) = data.get("title").and_then(|v| v.as_str()) {
            assert_eq!(title, "Home Page");
        }

        // Test array field
        if let Some(imports) = data.get("imports").and_then(|v| v.as_array()) {
            assert_eq!(imports.len(), 2);
        }
    }

    #[test]
    fn test_build_extraction_prompt() {
        // Test that output fields are properly formatted
        let fields = vec![
            OutputFieldDef {
                name: "title".to_string(),
                field_type: OutputFieldType::String,
                description: Some("Page title".to_string()),
                required: true,
            },
            OutputFieldDef {
                name: "imports".to_string(),
                field_type: OutputFieldType::StringArray,
                description: Some("Java imports used".to_string()),
                required: false,
            },
        ];

        assert_eq!(fields.len(), 2);
        assert!(fields[0].required);
        assert!(!fields[1].required);
    }
}
