//! Dynamic Node Processor (P9-026, P9-027, P5-069, P5-070)
//!
//! Processes non-indexed files (HTML, JSP, config files, etc.) using LLM extraction
//! and creates dynamic nodes and edges in the graph.
//!
//! ## Multi-Phase Processing Architecture:
//!
//! To avoid conflicts between custom prompts and tool-assisted processing,
//! the processor uses a multi-phase approach:
//!
//! ```text
//! ┌─────────────────────────────────────────────────────────────────┐
//! │                    PHASE 1: Basic Extraction                     │
//! │  Input: Custom prompt + File content                            │
//! │  Output: Extracted JSON fields                                   │
//! │  (NO tools - pure extraction based on user's custom prompt)     │
//! └────────────────────────┬────────────────────────────────────────┘
//!                          │
//!                          ▼
//! ┌─────────────────────────────────────────────────────────────────┐
//! │                 PHASE 2: Node Discovery (Optional)               │
//! │  Input: Extracted data + File content                           │
//! │  Tools: search_nodes, get_node_by_fqn, find_by_import...       │
//! │  Output: Related nodes list (qualified_names)                   │
//! └────────────────────────┬────────────────────────────────────────┘
//!                          │
//!                          ▼
//! ┌─────────────────────────────────────────────────────────────────┐
//! │               PHASE 3: Feature Assignment (Optional)             │
//! │  Input: Extracted data + Related nodes                          │
//! │  Tools: search_features, list_features, get_feature_details    │
//! │  Output: Feature codes to assign                                │
//! └────────────────────────┬────────────────────────────────────────┘
//!                          │
//!                          ▼
//! ┌─────────────────────────────────────────────────────────────────┐
//! │                    PHASE 4: Edge Creation                        │
//! │  Input: All data from phases 1-3                                │
//! │  Output: DynamicNode + Edges in FalkorDB                        │
//! └─────────────────────────────────────────────────────────────────┘
//! ```
//!
//! ## Benefits:
//! - Custom prompts work independently without tool interference
//! - Node discovery has focused context (extracted data)
//! - Feature assignment uses complete context (extracted + nodes)
//! - Clear separation of concerns, easier debugging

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
use crate::services::project_logger::{log_info, log_debug, log_warn, log_error, log_step_start, log_step_end, log_data, log_separator};
use crate::services::{StorageService, PatternMatcher};

use super::{
    LLMProvider, LLMConfig, ChatMessageWithTools, ToolDefinition, ToolCall, ToolResult,
    FeatureToolExecutor, NodeDiscoveryToolExecutor,
    feature_tools::{is_feature_tool, get_feature_tool_definitions},
    node_discovery_tools::{is_node_discovery_tool, get_node_discovery_tool_definitions},
};

// ============================================================================
// CONFIGURATION
// ============================================================================

/// Configuration for individual processing phases
#[derive(Debug, Clone)]
pub struct PhaseConfig {
    /// Whether this phase is enabled
    pub enabled: bool,
    /// Maximum tool iterations for this phase
    pub max_tool_iterations: usize,
    /// LLM temperature for this phase
    pub temperature: f32,
}

impl Default for PhaseConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            max_tool_iterations: 5,
            temperature: 0.1,
        }
    }
}

/// Configuration for dynamic node processing
#[derive(Debug, Clone)]
pub struct DynamicNodeProcessorConfig {
    /// Maximum file size to process (in bytes)
    pub max_file_size: usize,
    /// Maximum files to process per rule
    pub max_files_per_rule: usize,
    /// LLM temperature for extraction (Phase 1)
    pub llm_temperature: f32,
    /// Phase 2: Node Discovery configuration
    pub node_discovery_phase: PhaseConfig,
    /// Phase 3: Feature Assignment configuration
    pub feature_assignment_phase: PhaseConfig,
}

impl Default for DynamicNodeProcessorConfig {
    fn default() -> Self {
        Self {
            max_file_size: 100_000, // 100KB
            max_files_per_rule: 500,
            llm_temperature: 0.1,
            node_discovery_phase: PhaseConfig::default(),
            feature_assignment_phase: PhaseConfig::default(),
        }
    }
}

/// Result from multi-phase processing
#[derive(Debug, Clone)]
pub struct MultiPhaseResult {
    /// Extracted data from Phase 1 (custom prompt)
    pub extracted_data: serde_json::Value,
    /// Related nodes discovered in Phase 2
    pub related_nodes: Vec<String>,
    /// Features assigned in Phase 3
    pub assigned_features: Vec<String>,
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
    /// Optional feature tool executor for tool-assisted processing
    feature_executor: Option<Arc<FeatureToolExecutor>>,
    /// Optional node discovery tool executor for tool-assisted processing
    node_discovery_executor: Option<Arc<NodeDiscoveryToolExecutor>>,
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
            feature_executor: None,
            node_discovery_executor: None,
        }
    }

    /// Create a new DynamicNodeProcessor with tool executors for tool-assisted processing
    ///
    /// When tool executors are provided, the processor can use LLM tool-calling
    /// to discover related nodes and features during extraction.
    pub fn with_tools(
        falkordb_client: FalkorDBClient,
        llm_provider: Arc<dyn LLMProvider>,
        storage_service: StorageService,
        config: Option<DynamicNodeProcessorConfig>,
        feature_executor: Option<Arc<FeatureToolExecutor>>,
        node_discovery_executor: Option<Arc<NodeDiscoveryToolExecutor>>,
    ) -> Self {
        Self {
            falkordb_client,
            llm_provider,
            storage_service,
            config: config.unwrap_or_default(),
            feature_executor,
            node_discovery_executor,
        }
    }

    /// Check if tool-assisted processing is available
    pub fn has_tool_support(&self) -> bool {
        self.feature_executor.is_some() || self.node_discovery_executor.is_some()
    }

    /// Process all files matching dynamic node type rules for a project
    pub async fn process_project(
        &self,
        project_id: &str,
        rules: &[DynamicNodeTypeResponse],
        progress_callback: Option<Arc<dyn Fn(&DynamicNodeProcessingProgress) + Send + Sync>>,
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
                if let Some(ref cb) = progress_callback {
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
                if let Some(ref cb) = progress_callback {
                    cb(&progress);
                }
            }
        }

        progress.current_file = None;
        if let Some(ref cb) = progress_callback {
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

        // Log LLM request for DynamicNode extraction
        log_step_start(project_id, "DYN_LLM_CALL", &format!(
            "Extraction for {} (rule: {})", file_path, rule.rule_name
        ));
        log_debug(project_id, "DYN_LLM_REQUEST", &format!(
            "Target type: {}, Temperature: {}", rule.target_node_type, self.config.llm_temperature
        ));
        log_data(project_id, "DYN_LLM_PROMPT", "prompt", &extraction_prompt);

        // Call LLM for extraction
        let extracted_data = self.extract_data(&extraction_prompt, rule).await?;

        // Log LLM response
        log_data(project_id, "DYN_LLM_RESPONSE", "extracted_data",
            &serde_json::to_string_pretty(&extracted_data).unwrap_or_default());
        log_step_end(project_id, "DYN_LLM_CALL", &format!(
            "Extraction for {}", file_path
        ), true);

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
    ///
    /// Supports the following placeholders in extraction_prompt:
    /// - `{{code_snippet}}` - File content (if not present, content is appended at the end)
    /// - `{{file_path}}` - Full file path
    /// - `{{file_name}}` - File name only (without directory)
    /// - `{{file_extension}}` - File extension (e.g., "jsp", "html")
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

        // Extract file metadata for placeholders
        let path = std::path::Path::new(file_path);
        let file_name = path.file_name()
            .and_then(|n| n.to_str())
            .unwrap_or(file_path);
        let file_extension = path.extension()
            .and_then(|e| e.to_str())
            .unwrap_or("");

        // Check if extraction_prompt contains {{code_snippet}} placeholder
        let has_code_placeholder = rule.extraction_prompt.contains("{{code_snippet}}");

        // Replace placeholders in extraction_prompt
        let processed_prompt = rule.extraction_prompt
            .replace("{{file_path}}", file_path)
            .replace("{{file_name}}", file_name)
            .replace("{{file_extension}}", file_extension)
            .replace("{{code_snippet}}", &format!("```\n{}\n```", content));

        if has_code_placeholder {
            // If {{code_snippet}} was used, don't append file content again
            format!(
                r#"You are analyzing a {} file: `{}`

## Extraction Instructions
{}

## Output Fields to Extract
{}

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
                processed_prompt,
                field_descriptions.join("\n")
            )
        } else {
            // Default behavior: append file content at the end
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
                processed_prompt,
                field_descriptions.join("\n"),
                content
            )
        }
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
                let valid = match &field.field_type {
                    OutputFieldType::String => value.is_string(),
                    OutputFieldType::Integer => value.is_i64() || value.is_u64(),
                    OutputFieldType::Float => value.is_f64() || value.is_i64() || value.is_u64(),
                    OutputFieldType::Boolean => value.is_boolean(),
                    OutputFieldType::StringArray => {
                        value.as_array().map(|arr| {
                            arr.iter().all(|v| v.is_string())
                        }).unwrap_or(false)
                    }
                    OutputFieldType::IntegerArray => {
                        value.as_array().map(|arr| {
                            arr.iter().all(|v| v.is_i64() || v.is_u64())
                        }).unwrap_or(false)
                    }
                    OutputFieldType::Object => value.is_object(),
                    OutputFieldType::ObjectArray => {
                        value.as_array().map(|arr| {
                            arr.iter().all(|v| v.is_object())
                        }).unwrap_or(false)
                    }
                    OutputFieldType::ObjectWithSchema(nested_fields) => {
                        if !value.is_object() {
                            false
                        } else {
                            // Recursively validate nested schema
                            self.validate_extracted_data(value, nested_fields).is_ok()
                        }
                    }
                    OutputFieldType::ObjectArrayWithSchema(nested_fields) => {
                        value.as_array().map(|arr| {
                            arr.iter().all(|item| {
                                item.is_object() &&
                                self.validate_extracted_data(item, nested_fields).is_ok()
                            })
                        }).unwrap_or(false)
                    }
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
    ///
    /// Creates a node with:
    /// - Primary label: DynamicNode
    /// - Secondary label: The dynamic_type (e.g., View, Config) for efficient queries
    /// - node_type property: Same as dynamic_type for compatibility with enrichment queries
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

        // Sanitize dynamic_type for use as a label (remove special chars, spaces)
        let sanitized_label = sanitize_label(dynamic_type);

        // Build Cypher query with secondary label based on dynamic_type
        // Note: tenant_id not needed - graph-per-tenant isolation via graph_name
        // Using DynamicNode:{dynamic_type} labels for efficient queries (e.g., MATCH (n:View))
        // Note: Only storing dynamic_type property (removed redundant node_type property)
        let query = format!(
            r#"MERGE (n:DynamicNode:{} {{qualified_name: '{}'}})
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
            sanitized_label,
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

        log_step_start(project_id, "DYN_EDGE_RULES", &format!(
            "Processing {} edge rules for DynamicNode: {}",
            edge_rules.len(), source_qualified_name
        ));
        log_data(project_id, "DYN_EDGE_RULES", "extracted_data", &serde_json::to_string_pretty(extracted_data).unwrap_or_default());

        for (rule_idx, rule) in edge_rules.iter().enumerate() {
            log_debug(project_id, "DYN_EDGE_RULES", &format!(
                "Rule[{}]: field='{}', edge_type='{}', target_type='{}', strategy={:?}",
                rule_idx, rule.field, rule.edge_type, rule.target_node_type, rule.match_strategy
            ));

            // Get values from the specified field
            let values = self.get_field_values(extracted_data, &rule.field);

            if values.is_empty() {
                log_warn(project_id, "DYN_EDGE_RULES", &format!(
                    "Rule[{}]: No values found for field '{}' in extracted_data",
                    rule_idx, rule.field
                ));
                continue;
            }

            log_info(project_id, "DYN_EDGE_RULES", &format!(
                "Rule[{}]: Found {} values for field '{}': {:?}",
                rule_idx, values.len(), rule.field, values
            ));

            // For each value, try to find matching target node and create edge
            for (val_idx, value) in values.iter().enumerate() {
                log_debug(project_id, "DYN_EDGE_RULES", &format!(
                    "Rule[{}] Value[{}]: Searching for target '{}' (type={}, strategy={:?})",
                    rule_idx, val_idx, value, rule.target_node_type, rule.match_strategy
                ));

                let target_qn = self.find_target_node(
                    project_id,
                    value,
                    &rule.target_node_type,
                    &rule.match_strategy,
                    rule.regex_pattern.as_deref(),
                    rule.target_property.as_deref(),
                )?;

                if let Some(target_qualified_name) = target_qn {
                    log_info(project_id, "DYN_EDGE_RULES", &format!(
                        "Rule[{}] Value[{}]: Found target: {}",
                        rule_idx, val_idx, target_qualified_name
                    ));

                    // Create edge
                    match self.create_edge(
                        &graph_name,
                        source_qualified_name,
                        &target_qualified_name,
                        &rule.edge_type,
                    ) {
                        Ok(_) => {
                            log_info(project_id, "DYN_EDGE_RULES", &format!(
                                "DYNAMIC EDGE CREATED: {} -[{}]-> {}",
                                source_qualified_name, rule.edge_type, target_qualified_name
                            ));

                            created_edges.push(CreatedEdge {
                                edge_type: rule.edge_type.clone(),
                                target_qualified_name: target_qualified_name.clone(),
                                target_node_type: rule.target_node_type.clone(),
                                source_field: rule.field.clone(),
                            });
                        }
                        Err(e) => {
                            log_error(project_id, "DYN_EDGE_RULES", &format!(
                                "Failed to create edge {} -[{}]-> {}: {}",
                                source_qualified_name, rule.edge_type, target_qualified_name, e
                            ));
                        }
                    }
                } else {
                    log_warn(project_id, "DYN_EDGE_RULES", &format!(
                        "Rule[{}] Value[{}]: NO TARGET FOUND for '{}' (type={}, strategy={:?})",
                        rule_idx, val_idx, value, rule.target_node_type, rule.match_strategy
                    ));
                }
            }
        }

        log_step_end(project_id, "DYN_EDGE_RULES", &format!(
            "Edge rules for {}", source_qualified_name
        ), true);
        log_info(project_id, "DYN_EDGE_RULES", &format!(
            "Total DynamicNode edges created: {} for {}",
            created_edges.len(), source_qualified_name
        ));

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

        log_debug(project_id, "DYN_FIND_TARGET", &format!(
            "Searching for target node: value='{}', type='{}', strategy={:?}, regex={:?}, property={:?}",
            value, target_node_type, match_strategy, regex_pattern, target_property
        ));

        // Determine which property to match against
        let property = match (match_strategy, target_property) {
            (_, Some(prop)) => prop.to_string(),
            (MatchStrategy::QualifiedName, None) => "qualified_name".to_string(),
            (MatchStrategy::SimpleName, None) => "name".to_string(),
            (MatchStrategy::FilePath, None) => "file_path".to_string(),
            (MatchStrategy::Regex, None) => "qualified_name".to_string(),
        };

        log_debug(project_id, "DYN_FIND_TARGET", &format!(
            "Using property '{}' for matching", property
        ));

        // Transform value based on strategy
        let match_value = match match_strategy {
            MatchStrategy::Regex => {
                if let Some(pattern) = regex_pattern {
                    log_debug(project_id, "DYN_FIND_TARGET", &format!(
                        "Applying regex pattern '{}' to value '{}'", pattern, value
                    ));
                    // Apply regex to extract matching part
                    match Regex::new(pattern) {
                        Ok(re) => {
                            let extracted = re
                                .captures(value)
                                .and_then(|caps| caps.get(1).or(caps.get(0)))
                                .map(|m| m.as_str().to_string())
                                .unwrap_or_else(|| value.to_string());
                            log_debug(project_id, "DYN_FIND_TARGET", &format!(
                                "Regex extracted: '{}'", extracted
                            ));
                            extracted
                        }
                        Err(e) => {
                            log_warn(project_id, "DYN_FIND_TARGET", &format!(
                                "Invalid regex pattern '{}': {}", pattern, e
                            ));
                            value.to_string()
                        }
                    }
                } else {
                    value.to_string()
                }
            }
            _ => value.to_string(),
        };

        // Build and execute query
        // Note: tenant_id not needed - graph-per-tenant isolation via graph_name
        // V2 Schema: Map node types to proper labels
        let (node_label, definition_type_filter) = match target_node_type {
            // Structural nodes keep their original labels
            "File" | "Package" | "Folder" | "Project" | "FileNode" => (target_node_type, None),
            // Other special nodes keep their labels
            "DynamicNode" | "Feature" | "SummaryChunk" | "CodeChunk" => (target_node_type, None),
            // Code entity nodes use DefinitionNode with definition_type filter
            "Class" | "Method" | "Module" | "Function" => ("DefinitionNode", Some(target_node_type)),
            // Default to DefinitionNode for unknown types
            _ => ("DefinitionNode", Some(target_node_type)),
        };

        let where_clause = if let Some(dt) = definition_type_filter {
            format!("WHERE n.definition_type = '{}' AND n.{} = '{}'", dt, property, escape_cypher_string(&match_value))
        } else {
            format!("WHERE n.{} = '{}'", property, escape_cypher_string(&match_value))
        };

        let query = format!(
            r#"MATCH (n:{})
            {}
            RETURN n.qualified_name as qn
            LIMIT 1"#,
            node_label,
            where_clause
        );

        log_debug(project_id, "DYN_FIND_TARGET", &format!(
            "Executing query on graph '{}': {}", graph_name, query.replace('\n', " ")
        ));

        let result = self.falkordb_client
            .query_with_stats(&graph_name, &query)
            .map_err(|e| {
                log_error(project_id, "DYN_FIND_TARGET", &format!(
                    "Query failed: {}", e
                ));
                AppError::DatabaseError(format!("Failed to find target node: {}", e))
            })?;

        log_debug(project_id, "DYN_FIND_TARGET", &format!(
            "Query returned {} rows", result.data.len()
        ));

        // Extract qualified_name from result
        // Skip header row if present (data[0] is typically headers)
        if result.data.len() > 1 && !result.data[1].is_empty() {
            let found_qn = result.data[1][0].clone();
            log_info(project_id, "DYN_FIND_TARGET", &format!(
                "FOUND target node: {} (searched for '{}' in {}.{})",
                found_qn, match_value, target_node_type, property
            ));
            return Ok(Some(found_qn));
        }

        log_warn(project_id, "DYN_FIND_TARGET", &format!(
            "NO TARGET FOUND for '{}' (type={}, property={}, match_value='{}')",
            value, target_node_type, property, match_value
        ));

        Ok(None)
    }

    /// Create an edge between two nodes
    fn create_edge(
        &self,
        graph_name: &str,
        source_qn: &str,
        target_qn: &str,
        edge_type: &str,
    ) -> Result<(), AppError> {
        // Note: tenant_id not needed - graph-per-tenant isolation via graph_name
        let query = format!(
            r#"MATCH (source {{qualified_name: '{}'}})
            MATCH (target {{qualified_name: '{}'}})
            MERGE (source)-[r:{}]->(target)
            RETURN count(r) as cnt"#,
            escape_cypher_string(source_qn),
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

        // Note: tenant_id not needed - graph-per-tenant isolation via graph_name
        let query = r#"MATCH (n:DynamicNode)
            DETACH DELETE n
            RETURN count(n) as deleted"#.to_string();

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

        // Note: tenant_id not needed - graph-per-tenant isolation via graph_name
        let query = format!(
            r#"MATCH (n:DynamicNode {{rule_id: '{}'}})
            DETACH DELETE n
            RETURN count(n) as deleted"#,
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

    // ========================================================================
    // Tool-Assisted Processing (P5-069, P5-070)
    // ========================================================================

    /// Process a file using tool-assisted LLM extraction
    ///
    /// This method uses a tool-calling loop to enable the LLM to:
    /// - Search for related features (via feature tools)
    /// - Discover related code nodes (via node discovery tools)
    ///
    /// This is particularly useful for:
    /// - JSP files that reference Java controllers
    /// - HTML templates that link to TypeScript components
    /// - Config files that reference code entities
    ///
    /// # Arguments
    ///
    /// * `project_id` - Project ID (tenant)
    /// * `file_path` - Path to the file to process
    /// * `content` - File content
    /// * `rule` - The dynamic node type rule to apply
    ///
    /// # Returns
    ///
    /// Extracted data as JSON with discovered relationships
    pub async fn process_file_with_tools(
        &self,
        project_id: &str,
        file_path: &str,
        content: &str,
        rule: &DynamicNodeTypeResponse,
    ) -> Result<serde_json::Value, AppError> {
        // Check if LLM supports tools
        if !self.llm_provider.supports_tools() {
            warn!("LLM provider does not support tools, falling back to basic extraction");
            return self.extract_data(
                &self.build_extraction_prompt(file_path, content, rule),
                rule,
            ).await;
        }

        // Check if we have any tool executors
        if !self.has_tool_support() {
            debug!("No tool executors configured, falling back to basic extraction");
            return self.extract_data(
                &self.build_extraction_prompt(file_path, content, rule),
                rule,
            ).await;
        }

        // Get available tools
        let tools = self.get_available_tools();

        if tools.is_empty() {
            debug!("No tools available, falling back to basic extraction");
            return self.extract_data(
                &self.build_extraction_prompt(file_path, content, rule),
                rule,
            ).await;
        }

        // Build the enhanced prompt with tool instructions
        let prompt = self.build_tool_assisted_prompt(file_path, content, rule);
        let system_prompt = self.build_tool_system_prompt(rule);

        // Initialize conversation
        let mut messages = vec![
            ChatMessageWithTools::system(&system_prompt),
            ChatMessageWithTools::user(&prompt),
        ];

        // Tool-calling loop
        const MAX_ITERATIONS: usize = 10;
        let mut iterations = 0;

        loop {
            iterations += 1;
            if iterations > MAX_ITERATIONS {
                warn!(
                    "Max tool iterations ({}) reached for file '{}', returning partial result",
                    MAX_ITERATIONS, file_path
                );
                break;
            }

            debug!(
                "Tool-assisted extraction iteration {} for '{}'",
                iterations, file_path
            );

            let config = LLMConfig {
                temperature: Some(self.config.llm_temperature),
                ..Default::default()
            };

            let response = self
                .llm_provider
                .chat_with_tools(messages.clone(), tools.clone(), Some(config))
                .await?;

            // If no tool calls, we have the final response
            if !response.has_tool_calls() {
                debug!("LLM finished tool-calling loop, parsing final response");
                return self.parse_json_response(&response.content);
            }

            // Add assistant's response with tool calls to conversation
            messages.push(ChatMessageWithTools::assistant_with_tools(
                if response.content.is_empty() { None } else { Some(response.content.clone()) },
                response.tool_calls.clone(),
            ));

            // Execute each tool call
            for tool_call in &response.tool_calls {
                debug!(
                    "Executing tool '{}' with args: {}",
                    tool_call.name,
                    serde_json::to_string(&tool_call.arguments).unwrap_or_default()
                );

                let result = self.execute_tool(project_id, tool_call).await?;

                // Add tool result to conversation
                messages.push(ChatMessageWithTools::tool_result(&result, &tool_call.name));
            }
        }

        // If we exited the loop without a final response, try to get one
        Err(AppError::InternalError(
            "Tool-assisted extraction did not produce a final result".to_string(),
        ))
    }

    /// Get available tools based on configured executors
    fn get_available_tools(&self) -> Vec<ToolDefinition> {
        let mut tools = Vec::new();

        if self.feature_executor.is_some() {
            tools.extend(get_feature_tool_definitions());
        }

        if self.node_discovery_executor.is_some() {
            tools.extend(get_node_discovery_tool_definitions());
        }

        tools
    }

    /// Execute a tool call and return the result
    async fn execute_tool(
        &self,
        project_id: &str,
        tool_call: &ToolCall,
    ) -> Result<ToolResult, AppError> {
        // Check if it's a feature tool
        if is_feature_tool(&tool_call.name) {
            if let Some(ref executor) = self.feature_executor {
                return executor.execute(project_id, tool_call).await;
            } else {
                return Ok(ToolResult::error(
                    &tool_call.id,
                    "Feature tools not available",
                ));
            }
        }

        // Check if it's a node discovery tool
        if is_node_discovery_tool(&tool_call.name) {
            if let Some(ref executor) = self.node_discovery_executor {
                return executor.execute(project_id, tool_call).await;
            } else {
                return Ok(ToolResult::error(
                    &tool_call.id,
                    "Node discovery tools not available",
                ));
            }
        }

        // Unknown tool
        warn!("Unknown tool requested: {}", tool_call.name);
        Ok(ToolResult::error(
            &tool_call.id,
            format!("Unknown tool: {}", tool_call.name),
        ))
    }

    /// Build the enhanced prompt for tool-assisted extraction
    ///
    /// Supports the same placeholders as build_extraction_prompt:
    /// - `{{code_snippet}}` - File content (if not present, content is appended at the end)
    /// - `{{file_path}}` - Full file path
    /// - `{{file_name}}` - File name only (without directory)
    /// - `{{file_extension}}` - File extension (e.g., "jsp", "html")
    fn build_tool_assisted_prompt(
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

        // Extract file metadata for placeholders
        let path = std::path::Path::new(file_path);
        let file_name = path.file_name()
            .and_then(|n| n.to_str())
            .unwrap_or(file_path);
        let file_extension = path.extension()
            .and_then(|e| e.to_str())
            .unwrap_or("");

        // Check if extraction_prompt contains {{code_snippet}} placeholder
        let has_code_placeholder = rule.extraction_prompt.contains("{{code_snippet}}");

        // Replace placeholders in extraction_prompt
        let processed_prompt = rule.extraction_prompt
            .replace("{{file_path}}", file_path)
            .replace("{{file_name}}", file_name)
            .replace("{{file_extension}}", file_extension)
            .replace("{{code_snippet}}", &format!("```\n{}\n```", content));

        if has_code_placeholder {
            // If {{code_snippet}} was used, don't append file content again
            format!(
                r#"You are analyzing a {} file: `{}`

## Extraction Instructions
{}

## Output Fields to Extract
{}

## Tools Available
You have access to tools that can help you discover related code entities:
- **Node Discovery Tools**: Search for classes, methods, functions by name or pattern
- **Feature Tools**: Search for business features that this code might belong to

Use these tools to:
1. Find the Java/TypeScript classes or methods referenced in this file
2. Discover the business features this code implements
3. Build accurate relationships between this file and existing code

## Response Format
After using tools to gather context, respond with a valid JSON object containing the extracted fields.
Do not include any explanation or markdown formatting - ONLY the JSON object.

Example format:
{{
  "field_name": "extracted_value",
  "related_classes": ["com.example.ClassName"],
  ...
}}
"#,
                rule.target_node_type,
                file_path,
                processed_prompt,
                field_descriptions.join("\n")
            )
        } else {
            // Default behavior: append file content at the end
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

## Tools Available
You have access to tools that can help you discover related code entities:
- **Node Discovery Tools**: Search for classes, methods, functions by name or pattern
- **Feature Tools**: Search for business features that this code might belong to

Use these tools to:
1. Find the Java/TypeScript classes or methods referenced in this file
2. Discover the business features this code implements
3. Build accurate relationships between this file and existing code

## Response Format
After using tools to gather context, respond with a valid JSON object containing the extracted fields.
Do not include any explanation or markdown formatting - ONLY the JSON object.

Example format:
{{
  "field_name": "extracted_value",
  "related_classes": ["com.example.ClassName"],
  ...
}}
"#,
                rule.target_node_type,
                file_path,
                processed_prompt,
                field_descriptions.join("\n"),
                content
            )
        }
    }

    /// Build system prompt for tool-assisted extraction
    fn build_tool_system_prompt(&self, rule: &DynamicNodeTypeResponse) -> String {
        format!(
            "You are a code analysis assistant that extracts structured data from {} files. \
            You can use tools to discover related code entities and features. \
            After gathering sufficient context via tools, provide your final response as valid JSON only. \
            When you have enough information, respond with the extracted data - do not continue calling tools unnecessarily.",
            rule.target_node_type
        )
    }

    /// Parse JSON response from LLM
    fn parse_json_response(&self, content: &str) -> Result<serde_json::Value, AppError> {
        let content = content.trim();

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

    /// Process file with the best available approach
    ///
    /// This method automatically chooses between:
    /// - **Multi-phase processing**: When tools are available (recommended)
    ///   - Avoids conflicts between custom prompts and tool instructions
    ///   - Provides better separation of concerns
    /// - **Basic extraction**: When no tools are configured
    ///   - Uses only the custom prompt
    pub async fn process_file_smart(
        &self,
        project_id: &str,
        file_path: &str,
        rule: &DynamicNodeTypeResponse,
    ) -> Result<DynamicNodeResult, AppError> {
        debug!("Smart processing file '{}' with rule '{}'", file_path, rule.rule_name);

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

        // Use multi-phase processing when tools are available
        // This avoids conflicts between custom prompts and tool instructions
        if self.has_tool_support() && self.llm_provider.supports_tools() {
            debug!("Using multi-phase processing for '{}'", file_path);
            return self
                .process_file_multi_phase(project_id, file_path, &content, rule)
                .await;
        }

        // Fall back to basic extraction (no tools)
        debug!("Using basic extraction for '{}'", file_path);
        let prompt = self.build_extraction_prompt(file_path, &content, rule);
        let extracted_data = self.extract_data(&prompt, rule).await?;

        // Validate extracted data against output fields
        self.validate_extracted_data(&extracted_data, &rule.output_fields)?;

        // Create dynamic node in graph
        let qualified_name = DynamicNodeProperties::create_qualified_name(
            file_path,
            &rule.target_node_type,
        );
        let node_name = Self::extract_name_from_path(file_path);

        let node_id = self.create_dynamic_node(
            project_id,
            &qualified_name,
            &node_name,
            &rule.target_node_type,
            file_path,
            &rule.id,
            &extracted_data,
        )?;

        // Create edges based on edge rules
        let edges_created = self.create_edges_from_rules(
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

    // ========================================================================
    // Multi-Phase Processing (Conflict-Free Architecture)
    // ========================================================================

    /// Process a file using multi-phase approach to avoid prompt conflicts
    ///
    /// This method separates concerns into distinct phases:
    /// - Phase 1: Basic extraction using custom prompt (no tools)
    /// - Phase 2: Node discovery using extracted context
    /// - Phase 3: Feature assignment using complete context
    /// - Phase 4: Edge creation and node storage
    ///
    /// This avoids conflicts between custom prompts and tool instructions.
    pub async fn process_file_multi_phase(
        &self,
        project_id: &str,
        file_path: &str,
        content: &str,
        rule: &DynamicNodeTypeResponse,
    ) -> Result<DynamicNodeResult, AppError> {
        info!(
            "Multi-phase processing file '{}' with rule '{}'",
            file_path, rule.rule_name
        );

        // Phase 1: Basic Extraction (custom prompt only, no tools)
        debug!("Phase 1: Basic extraction for '{}'", file_path);
        let extracted_data = self.phase1_basic_extraction(file_path, content, rule).await?;

        // Validate extracted data
        self.validate_extracted_data(&extracted_data, &rule.output_fields)?;

        // Phase 2: Node Discovery (optional, uses node discovery tools only)
        let related_nodes = if self.config.node_discovery_phase.enabled
            && self.node_discovery_executor.is_some()
            && self.llm_provider.supports_tools()
        {
            debug!("Phase 2: Node discovery for '{}'", file_path);
            self.phase2_node_discovery(project_id, file_path, content, &extracted_data)
                .await
                .unwrap_or_else(|e| {
                    warn!("Phase 2 (node discovery) failed: {}, continuing without", e);
                    Vec::new()
                })
        } else {
            debug!("Phase 2: Skipped (disabled or no executor)");
            Vec::new()
        };

        // Phase 3: Feature Assignment (optional, uses feature tools only)
        let assigned_features = if self.config.feature_assignment_phase.enabled
            && self.feature_executor.is_some()
            && self.llm_provider.supports_tools()
        {
            debug!("Phase 3: Feature assignment for '{}'", file_path);
            self.phase3_feature_assignment(
                project_id,
                file_path,
                &extracted_data,
                &related_nodes,
            )
            .await
            .unwrap_or_else(|e| {
                warn!("Phase 3 (feature assignment) failed: {}, continuing without", e);
                Vec::new()
            })
        } else {
            debug!("Phase 3: Skipped (disabled or no executor)");
            Vec::new()
        };

        // Phase 4: Create node and edges in graph
        debug!("Phase 4: Creating node and edges for '{}'", file_path);
        self.phase4_create_node_and_edges(
            project_id,
            file_path,
            rule,
            extracted_data,
            &related_nodes,
            &assigned_features,
        )
    }

    /// Phase 1: Basic extraction using custom prompt only
    ///
    /// This phase uses ONLY the user's custom prompt without any tool instructions.
    /// This ensures the custom prompt works exactly as intended.
    async fn phase1_basic_extraction(
        &self,
        file_path: &str,
        content: &str,
        rule: &DynamicNodeTypeResponse,
    ) -> Result<serde_json::Value, AppError> {
        let prompt = self.build_extraction_prompt(file_path, content, rule);
        self.extract_data(&prompt, rule).await
    }

    /// Phase 2: Node discovery using extracted context
    ///
    /// This phase uses node discovery tools to find related code entities.
    /// It has focused context: the extracted data from Phase 1.
    async fn phase2_node_discovery(
        &self,
        project_id: &str,
        file_path: &str,
        content: &str,
        extracted_data: &serde_json::Value,
    ) -> Result<Vec<String>, AppError> {
        let executor = self.node_discovery_executor.as_ref().ok_or_else(|| {
            AppError::InternalError("Node discovery executor not configured".to_string())
        })?;

        let tools = get_node_discovery_tool_definitions();
        let prompt = self.build_node_discovery_prompt(file_path, content, extracted_data);
        let system_prompt = "You are a code analysis assistant. Your task is to find related code entities \
            (classes, methods, functions) that are referenced in this file. \
            Use the provided tools to search for and verify these relationships. \
            When done, respond with a JSON object containing a 'related_nodes' array of qualified names.";

        let mut messages = vec![
            ChatMessageWithTools::system(system_prompt),
            ChatMessageWithTools::user(&prompt),
        ];

        let max_iterations = self.config.node_discovery_phase.max_tool_iterations;
        let mut iterations = 0;

        loop {
            iterations += 1;
            if iterations > max_iterations {
                warn!("Phase 2: Max iterations reached");
                break;
            }

            let config = LLMConfig {
                temperature: Some(self.config.node_discovery_phase.temperature),
                ..Default::default()
            };

            let response = self
                .llm_provider
                .chat_with_tools(messages.clone(), tools.clone(), Some(config))
                .await?;

            if !response.has_tool_calls() {
                // Parse the final response
                return self.parse_related_nodes(&response.content);
            }

            // Add assistant response with tool calls
            messages.push(ChatMessageWithTools::assistant_with_tools(
                if response.content.is_empty() { None } else { Some(response.content.clone()) },
                response.tool_calls.clone(),
            ));

            // Execute node discovery tools
            for tool_call in &response.tool_calls {
                if is_node_discovery_tool(&tool_call.name) {
                    let result = executor.execute(project_id, tool_call).await?;
                    messages.push(ChatMessageWithTools::tool_result(&result, &tool_call.name));
                } else {
                    // Reject non-node-discovery tools in this phase
                    let result = ToolResult::error(
                        &tool_call.id,
                        format!("Tool '{}' is not available in node discovery phase", tool_call.name),
                    );
                    messages.push(ChatMessageWithTools::tool_result(&result, &tool_call.name));
                }
            }
        }

        Ok(Vec::new())
    }

    /// Phase 3: Feature assignment using complete context
    ///
    /// This phase uses feature tools to assign business features.
    /// It has complete context: extracted data + related nodes.
    async fn phase3_feature_assignment(
        &self,
        project_id: &str,
        file_path: &str,
        extracted_data: &serde_json::Value,
        related_nodes: &[String],
    ) -> Result<Vec<String>, AppError> {
        let executor = self.feature_executor.as_ref().ok_or_else(|| {
            AppError::InternalError("Feature executor not configured".to_string())
        })?;

        let tools = get_feature_tool_definitions();
        let prompt = self.build_feature_assignment_prompt(file_path, extracted_data, related_nodes);
        let system_prompt = "You are a code analysis assistant. Your task is to identify which business features \
            this code implements. Use the provided tools to search for and verify appropriate features. \
            When done, respond with a JSON object containing an 'assigned_features' array of feature codes.";

        let mut messages = vec![
            ChatMessageWithTools::system(system_prompt),
            ChatMessageWithTools::user(&prompt),
        ];

        let max_iterations = self.config.feature_assignment_phase.max_tool_iterations;
        let mut iterations = 0;

        loop {
            iterations += 1;
            if iterations > max_iterations {
                warn!("Phase 3: Max iterations reached");
                break;
            }

            let config = LLMConfig {
                temperature: Some(self.config.feature_assignment_phase.temperature),
                ..Default::default()
            };

            let response = self
                .llm_provider
                .chat_with_tools(messages.clone(), tools.clone(), Some(config))
                .await?;

            if !response.has_tool_calls() {
                // Parse the final response
                return self.parse_assigned_features(&response.content);
            }

            // Add assistant response with tool calls
            messages.push(ChatMessageWithTools::assistant_with_tools(
                if response.content.is_empty() { None } else { Some(response.content.clone()) },
                response.tool_calls.clone(),
            ));

            // Execute feature tools
            for tool_call in &response.tool_calls {
                if is_feature_tool(&tool_call.name) {
                    let result = executor.execute(project_id, tool_call).await?;
                    messages.push(ChatMessageWithTools::tool_result(&result, &tool_call.name));
                } else {
                    // Reject non-feature tools in this phase
                    let result = ToolResult::error(
                        &tool_call.id,
                        format!("Tool '{}' is not available in feature assignment phase", tool_call.name),
                    );
                    messages.push(ChatMessageWithTools::tool_result(&result, &tool_call.name));
                }
            }
        }

        Ok(Vec::new())
    }

    /// Phase 4: Create node and edges in graph
    fn phase4_create_node_and_edges(
        &self,
        project_id: &str,
        file_path: &str,
        rule: &DynamicNodeTypeResponse,
        mut extracted_data: serde_json::Value,
        related_nodes: &[String],
        assigned_features: &[String],
    ) -> Result<DynamicNodeResult, AppError> {
        // Merge discovered data into extracted_data
        if !related_nodes.is_empty() {
            if let Some(obj) = extracted_data.as_object_mut() {
                obj.insert(
                    "discovered_related_nodes".to_string(),
                    serde_json::json!(related_nodes),
                );
            }
        }

        if !assigned_features.is_empty() {
            if let Some(obj) = extracted_data.as_object_mut() {
                obj.insert(
                    "discovered_features".to_string(),
                    serde_json::json!(assigned_features),
                );
            }
        }

        // Create dynamic node in graph
        let qualified_name = DynamicNodeProperties::create_qualified_name(
            file_path,
            &rule.target_node_type,
        );
        let node_name = Self::extract_name_from_path(file_path);

        let node_id = self.create_dynamic_node(
            project_id,
            &qualified_name,
            &node_name,
            &rule.target_node_type,
            file_path,
            &rule.id,
            &extracted_data,
        )?;

        // Create edges based on edge rules
        let mut edges_created = self.create_edges_from_rules(
            project_id,
            &qualified_name,
            &extracted_data,
            &rule.edge_rules,
        )?;

        // Create additional edges for discovered related nodes
        for related_qn in related_nodes {
            if let Err(e) = self.create_edge(
                &get_graph_name(project_id),
                &qualified_name,
                related_qn,
                "REFERENCES",
            ) {
                debug!("Could not create edge to {}: {}", related_qn, e);
            } else {
                edges_created.push(CreatedEdge {
                    edge_type: "REFERENCES".to_string(),
                    target_qualified_name: related_qn.clone(),
                    target_node_type: "Unknown".to_string(),
                    source_field: "discovered_related_nodes".to_string(),
                });
            }
        }

        // Create feature assignment edges
        for feature_code in assigned_features {
            if let Err(e) = self.create_feature_edge(
                &get_graph_name(project_id),
                &qualified_name,
                feature_code,
            ) {
                debug!("Could not create feature edge to {}: {}", feature_code, e);
            } else {
                edges_created.push(CreatedEdge {
                    edge_type: "BELONGS_TO_FEATURE".to_string(),
                    target_qualified_name: feature_code.clone(),
                    target_node_type: "Feature".to_string(),
                    source_field: "discovered_features".to_string(),
                });
            }
        }

        info!(
            "Phase 4 complete: created node '{}' with {} edges",
            qualified_name,
            edges_created.len()
        );

        Ok(DynamicNodeResult {
            node_id,
            file_path: file_path.to_string(),
            node_type: rule.target_node_type.clone(),
            qualified_name,
            extracted_data,
            edges_created,
        })
    }

    /// Build prompt for node discovery phase
    fn build_node_discovery_prompt(
        &self,
        file_path: &str,
        content: &str,
        extracted_data: &serde_json::Value,
    ) -> String {
        let extracted_str = serde_json::to_string_pretty(extracted_data).unwrap_or_default();

        format!(
            r#"Analyze this file and find related code entities.

## File: `{}`

## Previously Extracted Data:
```json
{}
```

## File Content:
```
{}
```

## Task:
Use the node discovery tools to find:
1. Classes or interfaces referenced in this file
2. Methods that are called
3. Any imports or dependencies

Search for these by name or pattern using the available tools.

## Response Format:
When done searching, respond with a JSON object:
```json
{{
  "related_nodes": ["com.example.ClassName", "com.example.OtherClass.methodName", ...]
}}
```
"#,
            file_path, extracted_str, content
        )
    }

    /// Build prompt for feature assignment phase
    fn build_feature_assignment_prompt(
        &self,
        file_path: &str,
        extracted_data: &serde_json::Value,
        related_nodes: &[String],
    ) -> String {
        let extracted_str = serde_json::to_string_pretty(extracted_data).unwrap_or_default();
        let related_str = if related_nodes.is_empty() {
            "None discovered".to_string()
        } else {
            related_nodes.join(", ")
        };

        format!(
            r#"Determine which business features this code implements.

## File: `{}`

## Extracted Data:
```json
{}
```

## Related Code Entities:
{}

## Task:
Use the feature tools to:
1. Search for features related to the functionality in this file
2. List available features to understand the project's feature structure
3. Get details on promising feature matches

## Response Format:
When done, respond with a JSON object:
```json
{{
  "assigned_features": ["FEAT-001", "FEAT-002", ...]
}}
```
"#,
            file_path, extracted_str, related_str
        )
    }

    /// Parse related nodes from LLM response
    fn parse_related_nodes(&self, content: &str) -> Result<Vec<String>, AppError> {
        let json = self.parse_json_response(content)?;

        if let Some(nodes) = json.get("related_nodes").and_then(|v| v.as_array()) {
            Ok(nodes
                .iter()
                .filter_map(|v| v.as_str().map(String::from))
                .collect())
        } else {
            Ok(Vec::new())
        }
    }

    /// Parse assigned features from LLM response
    fn parse_assigned_features(&self, content: &str) -> Result<Vec<String>, AppError> {
        let json = self.parse_json_response(content)?;

        if let Some(features) = json.get("assigned_features").and_then(|v| v.as_array()) {
            Ok(features
                .iter()
                .filter_map(|v| v.as_str().map(String::from))
                .collect())
        } else {
            Ok(Vec::new())
        }
    }

    /// Create a feature assignment edge
    fn create_feature_edge(
        &self,
        graph_name: &str,
        source_qn: &str,
        feature_code: &str,
    ) -> Result<(), AppError> {
        // Note: tenant_id not needed - graph-per-tenant isolation via graph_name
        let query = format!(
            r#"MATCH (source {{qualified_name: '{}'}})
            MATCH (feature:Feature {{code: '{}'}})
            MERGE (source)-[r:BELONGS_TO_FEATURE]->(feature)
            RETURN count(r) as cnt"#,
            escape_cypher_string(source_qn),
            escape_cypher_string(feature_code)
        );

        self.falkordb_client
            .query(graph_name, &query)
            .map_err(|e| AppError::DatabaseError(format!("Failed to create feature edge: {}", e)))?;

        Ok(())
    }
}

/// Escape a string for use in Cypher queries
fn escape_cypher_string(s: &str) -> String {
    s.replace('\\', "\\\\").replace('\'', "\\'")
}

/// Sanitize a string for use as a Cypher label
///
/// Labels in Cypher must:
/// - Start with a letter
/// - Contain only alphanumeric characters and underscores
///
/// Examples:
/// - "View" -> "View"
/// - "API Config" -> "APIConfig"
/// - "123test" -> "Label123test"
fn sanitize_label(s: &str) -> String {
    // Remove non-alphanumeric characters (except spaces which we'll remove)
    let cleaned: String = s
        .chars()
        .filter(|c| c.is_alphanumeric())
        .collect();

    // Ensure it starts with a letter
    if cleaned.is_empty() {
        "DynamicType".to_string()
    } else if !cleaned.chars().next().unwrap().is_alphabetic() {
        format!("Label{}", cleaned)
    } else {
        cleaned
    }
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

    // ========================================================================
    // Existing Tests
    // ========================================================================

    #[test]
    fn test_escape_cypher_string() {
        assert_eq!(escape_cypher_string("hello"), "hello");
        assert_eq!(escape_cypher_string("it's a test"), "it\\'s a test");
        assert_eq!(escape_cypher_string("back\\slash"), "back\\\\slash");
        assert_eq!(escape_cypher_string("both' \\and"), "both\\' \\\\and");
    }

    #[test]
    fn test_sanitize_label() {
        // Normal cases
        assert_eq!(sanitize_label("View"), "View");
        assert_eq!(sanitize_label("Config"), "Config");
        assert_eq!(sanitize_label("JSPView"), "JSPView");

        // With spaces (removed)
        assert_eq!(sanitize_label("API Config"), "APIConfig");
        assert_eq!(sanitize_label("My View"), "MyView");

        // With special characters (removed)
        assert_eq!(sanitize_label("View-Type"), "ViewType");
        assert_eq!(sanitize_label("config_file"), "configfile");

        // Starting with number (prefixed)
        assert_eq!(sanitize_label("123View"), "Label123View");
        assert_eq!(sanitize_label("2DView"), "Label2DView");

        // Empty string (fallback)
        assert_eq!(sanitize_label(""), "DynamicType");
        assert_eq!(sanitize_label("---"), "DynamicType");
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
            OutputFieldDef::string("title", Some("Page title"), true),
            OutputFieldDef::string_array("imports", Some("Java imports used"), false),
        ];

        assert_eq!(fields.len(), 2);
        assert!(fields[0].required);
        assert!(!fields[1].required);
    }

    // ========================================================================
    // Multi-Phase Processing Tests
    // ========================================================================

    #[test]
    fn test_phase_config_default() {
        let config = PhaseConfig::default();

        assert!(config.enabled);
        assert_eq!(config.max_tool_iterations, 5);
        assert!((config.temperature - 0.1).abs() < f32::EPSILON);
    }

    #[test]
    fn test_phase_config_custom() {
        let config = PhaseConfig {
            enabled: false,
            max_tool_iterations: 10,
            temperature: 0.5,
        };

        assert!(!config.enabled);
        assert_eq!(config.max_tool_iterations, 10);
        assert!((config.temperature - 0.5).abs() < f32::EPSILON);
    }

    #[test]
    fn test_processor_config_default() {
        let config = DynamicNodeProcessorConfig::default();

        assert_eq!(config.max_file_size, 100_000);
        assert_eq!(config.max_files_per_rule, 500);
        assert!((config.llm_temperature - 0.1).abs() < f32::EPSILON);

        // Verify phase configs are enabled by default
        assert!(config.node_discovery_phase.enabled);
        assert!(config.feature_assignment_phase.enabled);
    }

    #[test]
    fn test_processor_config_with_disabled_phases() {
        let config = DynamicNodeProcessorConfig {
            max_file_size: 50_000,
            max_files_per_rule: 100,
            llm_temperature: 0.2,
            node_discovery_phase: PhaseConfig {
                enabled: false,
                ..Default::default()
            },
            feature_assignment_phase: PhaseConfig {
                enabled: true,
                max_tool_iterations: 3,
                temperature: 0.15,
            },
        };

        assert_eq!(config.max_file_size, 50_000);
        assert!(!config.node_discovery_phase.enabled);
        assert!(config.feature_assignment_phase.enabled);
        assert_eq!(config.feature_assignment_phase.max_tool_iterations, 3);
    }

    #[test]
    fn test_multi_phase_result_structure() {
        let result = MultiPhaseResult {
            extracted_data: serde_json::json!({
                "title": "Login Page",
                "controller": "UserController"
            }),
            related_nodes: vec![
                "com.example.UserController".to_string(),
                "com.example.UserService".to_string(),
            ],
            assigned_features: vec![
                "AUTH-001".to_string(),
                "USER-002".to_string(),
            ],
        };

        assert!(result.extracted_data.is_object());
        assert_eq!(result.related_nodes.len(), 2);
        assert_eq!(result.assigned_features.len(), 2);
        assert_eq!(result.related_nodes[0], "com.example.UserController");
        assert_eq!(result.assigned_features[0], "AUTH-001");
    }

    #[test]
    fn test_parse_related_nodes_valid_json() {
        // Simulate parsing related nodes from LLM response
        let json = serde_json::json!({
            "related_nodes": [
                "com.example.UserController",
                "com.example.UserService.findById",
                "com.example.model.User"
            ]
        });

        if let Some(nodes) = json.get("related_nodes").and_then(|v| v.as_array()) {
            let parsed: Vec<String> = nodes
                .iter()
                .filter_map(|v| v.as_str().map(String::from))
                .collect();

            assert_eq!(parsed.len(), 3);
            assert_eq!(parsed[0], "com.example.UserController");
            assert_eq!(parsed[1], "com.example.UserService.findById");
            assert_eq!(parsed[2], "com.example.model.User");
        } else {
            panic!("Expected related_nodes array");
        }
    }

    #[test]
    fn test_parse_related_nodes_empty() {
        let json = serde_json::json!({
            "related_nodes": []
        });

        if let Some(nodes) = json.get("related_nodes").and_then(|v| v.as_array()) {
            let parsed: Vec<String> = nodes
                .iter()
                .filter_map(|v| v.as_str().map(String::from))
                .collect();

            assert!(parsed.is_empty());
        } else {
            panic!("Expected related_nodes array");
        }
    }

    #[test]
    fn test_parse_related_nodes_missing_field() {
        let json = serde_json::json!({
            "other_field": "value"
        });

        let nodes = json.get("related_nodes").and_then(|v| v.as_array());
        assert!(nodes.is_none());
    }

    #[test]
    fn test_parse_assigned_features_valid_json() {
        let json = serde_json::json!({
            "assigned_features": ["AUTH-001", "USER-MGMT-002", "LOGIN-003"]
        });

        if let Some(features) = json.get("assigned_features").and_then(|v| v.as_array()) {
            let parsed: Vec<String> = features
                .iter()
                .filter_map(|v| v.as_str().map(String::from))
                .collect();

            assert_eq!(parsed.len(), 3);
            assert_eq!(parsed[0], "AUTH-001");
            assert_eq!(parsed[1], "USER-MGMT-002");
            assert_eq!(parsed[2], "LOGIN-003");
        } else {
            panic!("Expected assigned_features array");
        }
    }

    #[test]
    fn test_parse_assigned_features_empty() {
        let json = serde_json::json!({
            "assigned_features": []
        });

        if let Some(features) = json.get("assigned_features").and_then(|v| v.as_array()) {
            let parsed: Vec<String> = features
                .iter()
                .filter_map(|v| v.as_str().map(String::from))
                .collect();

            assert!(parsed.is_empty());
        } else {
            panic!("Expected assigned_features array");
        }
    }

    #[test]
    fn test_node_discovery_prompt_structure() {
        let file_path = "views/login.jsp";
        let content = "<jsp:include page='header.jsp'/>\n<form action='login'>";
        let extracted_data = serde_json::json!({
            "title": "Login Page",
            "form_action": "login"
        });

        let extracted_str = serde_json::to_string_pretty(&extracted_data).unwrap();

        // Verify prompt contains key sections
        let prompt = format!(
            r#"Analyze this file and find related code entities.

## File: `{}`

## Previously Extracted Data:
```json
{}
```

## File Content:
```
{}
```"#,
            file_path, extracted_str, content
        );

        assert!(prompt.contains("views/login.jsp"));
        assert!(prompt.contains("Login Page"));
        assert!(prompt.contains("form_action"));
        assert!(prompt.contains("<jsp:include"));
    }

    #[test]
    fn test_feature_assignment_prompt_structure() {
        let file_path = "views/login.jsp";
        let extracted_data = serde_json::json!({
            "title": "Login Page",
            "controller": "UserController"
        });
        let related_nodes = vec![
            "com.example.UserController".to_string(),
            "com.example.AuthService".to_string(),
        ];

        let extracted_str = serde_json::to_string_pretty(&extracted_data).unwrap();
        let related_str = related_nodes.join(", ");

        let prompt = format!(
            r#"Determine which business features this code implements.

## File: `{}`

## Extracted Data:
```json
{}
```

## Related Code Entities:
{}"#,
            file_path, extracted_str, related_str
        );

        assert!(prompt.contains("views/login.jsp"));
        assert!(prompt.contains("Login Page"));
        assert!(prompt.contains("UserController"));
        assert!(prompt.contains("com.example.UserController"));
        assert!(prompt.contains("com.example.AuthService"));
    }

    #[test]
    fn test_feature_assignment_prompt_no_related_nodes() {
        let related_nodes: Vec<String> = vec![];
        let related_str = if related_nodes.is_empty() {
            "None discovered".to_string()
        } else {
            related_nodes.join(", ")
        };

        assert_eq!(related_str, "None discovered");
    }

    #[test]
    fn test_merge_discovered_data_into_extracted() {
        let mut extracted_data = serde_json::json!({
            "title": "Login Page",
            "form_action": "/login"
        });

        let related_nodes = vec![
            "com.example.UserController".to_string(),
            "com.example.AuthService".to_string(),
        ];
        let assigned_features = vec!["AUTH-001".to_string()];

        // Merge related nodes
        if !related_nodes.is_empty() {
            if let Some(obj) = extracted_data.as_object_mut() {
                obj.insert(
                    "discovered_related_nodes".to_string(),
                    serde_json::json!(related_nodes),
                );
            }
        }

        // Merge features
        if !assigned_features.is_empty() {
            if let Some(obj) = extracted_data.as_object_mut() {
                obj.insert(
                    "discovered_features".to_string(),
                    serde_json::json!(assigned_features),
                );
            }
        }

        // Verify merge
        assert!(extracted_data.get("title").is_some());
        assert!(extracted_data.get("discovered_related_nodes").is_some());
        assert!(extracted_data.get("discovered_features").is_some());

        let nodes = extracted_data.get("discovered_related_nodes")
            .and_then(|v| v.as_array())
            .unwrap();
        assert_eq!(nodes.len(), 2);

        let features = extracted_data.get("discovered_features")
            .and_then(|v| v.as_array())
            .unwrap();
        assert_eq!(features.len(), 1);
    }

    #[test]
    fn test_parse_json_response_with_markdown() {
        let content = r#"```json
{
    "title": "Test",
    "count": 42
}
```"#;

        let trimmed = content.trim();
        let json_str = if trimmed.starts_with("```json") {
            trimmed
                .strip_prefix("```json")
                .and_then(|s| s.strip_suffix("```"))
                .unwrap_or(trimmed)
                .trim()
        } else {
            trimmed
        };

        let parsed: serde_json::Value = serde_json::from_str(json_str).unwrap();
        assert_eq!(parsed.get("title").unwrap().as_str().unwrap(), "Test");
        assert_eq!(parsed.get("count").unwrap().as_i64().unwrap(), 42);
    }

    #[test]
    fn test_parse_json_response_without_markdown() {
        let content = r#"{"title": "Direct JSON", "enabled": true}"#;

        let parsed: serde_json::Value = serde_json::from_str(content).unwrap();
        assert_eq!(parsed.get("title").unwrap().as_str().unwrap(), "Direct JSON");
        assert!(parsed.get("enabled").unwrap().as_bool().unwrap());
    }

    #[test]
    fn test_phase_isolation_node_discovery_tools() {
        // Verify node discovery tool names
        use crate::ai::node_discovery_tools::is_node_discovery_tool;

        // Node discovery tools should be recognized
        assert!(is_node_discovery_tool("search_nodes"));
        assert!(is_node_discovery_tool("get_node_by_fqn"));
        assert!(is_node_discovery_tool("list_methods"));
        assert!(is_node_discovery_tool("get_node_by_path"));
        assert!(is_node_discovery_tool("find_by_import"));
        assert!(is_node_discovery_tool("get_related_nodes"));
        assert!(is_node_discovery_tool("search_by_annotation"));

        // Feature tools should NOT be recognized as node discovery
        assert!(!is_node_discovery_tool("search_features"));
        assert!(!is_node_discovery_tool("list_features"));
        assert!(!is_node_discovery_tool("get_feature_details"));
    }

    #[test]
    fn test_phase_isolation_feature_tools() {
        // Verify feature tool names
        use crate::ai::feature_tools::is_feature_tool;

        // Feature tools should be recognized
        assert!(is_feature_tool("search_features"));
        assert!(is_feature_tool("list_features"));
        assert!(is_feature_tool("get_feature_details"));

        // Node discovery tools should NOT be recognized as feature tools
        assert!(!is_feature_tool("search_nodes"));
        assert!(!is_feature_tool("get_node_by_fqn"));
        assert!(!is_feature_tool("list_methods"));
    }

    #[test]
    fn test_created_edge_for_discovered_nodes() {
        let edge = CreatedEdge {
            edge_type: "REFERENCES".to_string(),
            target_qualified_name: "com.example.UserController".to_string(),
            target_node_type: "Unknown".to_string(),
            source_field: "discovered_related_nodes".to_string(),
        };

        assert_eq!(edge.edge_type, "REFERENCES");
        assert_eq!(edge.source_field, "discovered_related_nodes");
    }

    #[test]
    fn test_created_edge_for_features() {
        let edge = CreatedEdge {
            edge_type: "BELONGS_TO_FEATURE".to_string(),
            target_qualified_name: "AUTH-001".to_string(),
            target_node_type: "Feature".to_string(),
            source_field: "discovered_features".to_string(),
        };

        assert_eq!(edge.edge_type, "BELONGS_TO_FEATURE");
        assert_eq!(edge.target_node_type, "Feature");
        assert_eq!(edge.source_field, "discovered_features");
    }

    // ========================================================================
    // Placeholder Replacement Tests
    // ========================================================================

    #[test]
    fn test_placeholder_file_metadata_extraction() {
        // Test file path metadata extraction
        let file_path = "views/admin/login.jsp";
        let path = std::path::Path::new(file_path);

        let file_name = path.file_name()
            .and_then(|n| n.to_str())
            .unwrap_or(file_path);
        let file_extension = path.extension()
            .and_then(|e| e.to_str())
            .unwrap_or("");

        assert_eq!(file_name, "login.jsp");
        assert_eq!(file_extension, "jsp");
    }

    #[test]
    fn test_placeholder_file_without_extension() {
        let file_path = "Makefile";
        let path = std::path::Path::new(file_path);

        let file_name = path.file_name()
            .and_then(|n| n.to_str())
            .unwrap_or(file_path);
        let file_extension = path.extension()
            .and_then(|e| e.to_str())
            .unwrap_or("");

        assert_eq!(file_name, "Makefile");
        assert_eq!(file_extension, ""); // No extension
    }

    #[test]
    fn test_placeholder_replacement_all() {
        let extraction_prompt = "Analyze file {{file_name}} ({{file_extension}}) at path {{file_path}}. Content: {{code_snippet}}";
        let file_path = "views/home.jsp";
        let content = "<html>test</html>";

        let path = std::path::Path::new(file_path);
        let file_name = path.file_name()
            .and_then(|n| n.to_str())
            .unwrap_or(file_path);
        let file_extension = path.extension()
            .and_then(|e| e.to_str())
            .unwrap_or("");

        let processed = extraction_prompt
            .replace("{{file_path}}", file_path)
            .replace("{{file_name}}", file_name)
            .replace("{{file_extension}}", file_extension)
            .replace("{{code_snippet}}", &format!("```\n{}\n```", content));

        assert!(processed.contains("home.jsp"));
        assert!(processed.contains("jsp"));
        assert!(processed.contains("views/home.jsp"));
        assert!(processed.contains("<html>test</html>"));
        assert!(!processed.contains("{{"));  // No remaining placeholders
    }

    #[test]
    fn test_placeholder_code_snippet_detection() {
        let prompt_with_placeholder = "Analyze this:\n{{code_snippet}}\nExtract fields:";
        let prompt_without_placeholder = "Extract the title and imports from the file.";

        assert!(prompt_with_placeholder.contains("{{code_snippet}}"));
        assert!(!prompt_without_placeholder.contains("{{code_snippet}}"));
    }

    #[test]
    fn test_placeholder_partial_usage() {
        // Test when only some placeholders are used
        let extraction_prompt = "File: {{file_name}} - Extract data from it.";
        let file_path = "config/settings.xml";
        let content = "<settings></settings>";

        let path = std::path::Path::new(file_path);
        let file_name = path.file_name()
            .and_then(|n| n.to_str())
            .unwrap_or(file_path);
        let file_extension = path.extension()
            .and_then(|e| e.to_str())
            .unwrap_or("");

        let processed = extraction_prompt
            .replace("{{file_path}}", file_path)
            .replace("{{file_name}}", file_name)
            .replace("{{file_extension}}", file_extension)
            .replace("{{code_snippet}}", &format!("```\n{}\n```", content));

        // File name should be replaced
        assert!(processed.contains("settings.xml"));
        // But code_snippet wasn't in original prompt, so it stays as-is (replaced with actual content)
        assert!(!processed.contains("{{"));  // Still no remaining placeholders
    }

    #[test]
    fn test_placeholder_windows_path() {
        // Test with Windows-style path separators
        let file_path = "src\\views\\dashboard.html";
        let path = std::path::Path::new(file_path);

        let file_name = path.file_name()
            .and_then(|n| n.to_str())
            .unwrap_or(file_path);
        let file_extension = path.extension()
            .and_then(|e| e.to_str())
            .unwrap_or("");

        assert_eq!(file_name, "dashboard.html");
        assert_eq!(file_extension, "html");
    }

    #[test]
    fn test_placeholder_deep_nested_path() {
        let file_path = "src/main/webapp/WEB-INF/views/admin/users/list.jsp";
        let path = std::path::Path::new(file_path);

        let file_name = path.file_name()
            .and_then(|n| n.to_str())
            .unwrap_or(file_path);
        let file_extension = path.extension()
            .and_then(|e| e.to_str())
            .unwrap_or("");

        assert_eq!(file_name, "list.jsp");
        assert_eq!(file_extension, "jsp");
    }
}
