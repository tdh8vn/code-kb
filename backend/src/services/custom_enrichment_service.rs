//! Custom Enrichment Service (P5-034, P5-035, P9-018, P9-032)
//!
//! This module provides custom template-based enrichment that stores
//! enrichment data directly to FalkorDB nodes.
//!
//! Key Features:
//! - Uses custom templates from EnrichmentTemplateService
//! - Stores custom_enrichment_data (JSON) on nodes
//! - Generates custom_enrichment_text for embedding (P5-035)
//! - Validates LLM output against template schema
//! - Rule-based template selection (P9-018)
//! - Edge creation from output_fields using edge_rules (P9-032)
//!
//! ## P9-032: Edge Resolution from Enrichment
//!
//! Templates can now define `output_fields` and `edge_rules` to create
//! relationships between enriched entities and other nodes in the graph.
//!
//! Example use case: Java Controller → JSP View relationship
//! 1. Template defines output_field: "view_references" (string_array)
//! 2. Template defines edge_rule: view_references → View (RENDERS edge)
//! 3. During enrichment, LLM extracts view names from controller code
//! 4. Service creates RENDERS edges to matching View nodes

use std::sync::Arc;
use chrono::Utc;
use log::{debug, warn};
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::MySqlPool;

use crate::config::TaskModelsConfig;
use crate::db::falkordb::FalkorDBClient;
use crate::db::graph_schema::{get_graph_name, CustomEnrichmentProperties, NodeType};
use crate::error::AppError;
use crate::models::{EnrichmentEntityType, EnrichmentTemplateResponse, EdgeRule, MatchStrategy};
use crate::services::{EnrichmentTemplateService, LLMOutputValidator, EnrichmentRuleService};
use crate::ai::{LLMProvider, LLMConfig, generate_json};

// ============================================================================
// CUSTOM ENRICHMENT TYPES
// ============================================================================

/// Input for custom enrichment
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomEnrichmentInput {
    /// Entity qualified name
    pub qualified_name: String,
    /// Entity type (Class, Method, Module, Function)
    pub entity_type: EnrichmentEntityType,
    /// Entity name (short name)
    pub name: String,
    /// File path
    pub file_path: String,
    /// Programming language
    pub language: String,
    /// Source code
    pub source_code: String,
    /// Additional context (docstring, signature, etc.)
    pub context: Option<String>,
}

/// Edge created during enrichment (P9-032)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreatedEdge {
    /// Type of edge created (e.g., "RENDERS", "REFERENCES")
    pub edge_type: String,
    /// Target node qualified name
    pub target_qualified_name: String,
    /// Target node type (e.g., "View", "Class")
    pub target_node_type: String,
    /// Source field from which the edge was created
    pub source_field: String,
}

/// Result of custom enrichment
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomEnrichmentResult {
    /// Entity qualified name
    pub qualified_name: String,
    /// Entity type
    pub entity_type: String,
    /// Template ID used
    pub template_id: String,
    /// Template version
    pub template_version: String,
    /// Enrichment data (JSON)
    pub enrichment_data: Value,
    /// Flattened text for embedding (P5-035)
    pub enrichment_text: String,
    /// Validation passed
    pub validation_passed: bool,
    /// Validation errors (if any)
    pub validation_errors: Vec<String>,
    /// Edges created from edge_rules (P9-032)
    pub edges_created: Vec<CreatedEdge>,
    /// Processing time in ms
    pub processing_time_ms: u64,
}

/// Batch custom enrichment result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatchCustomEnrichmentResult {
    /// Individual results
    pub results: Vec<CustomEnrichmentResult>,
    /// Successfully enriched count
    pub success_count: usize,
    /// Failed count
    pub failed_count: usize,
    /// Total processing time
    pub total_processing_time_ms: u64,
}

// ============================================================================
// CUSTOM ENRICHMENT SERVICE
// ============================================================================

/// Custom Enrichment Service
///
/// Handles template-based enrichment with custom fields
/// and stores results in FalkorDB.
#[derive(Clone)]
pub struct CustomEnrichmentService {
    #[allow(dead_code)]
    db_pool: MySqlPool,
    falkordb_client: FalkorDBClient,
    llm_provider: Arc<dyn LLMProvider>,
    template_service: EnrichmentTemplateService,
    rule_service: EnrichmentRuleService,
    output_validator: LLMOutputValidator,
    /// Per-task model configuration from .env
    task_models: Option<TaskModelsConfig>,
}

impl CustomEnrichmentService {
    /// Create a new CustomEnrichmentService
    pub fn new(
        db_pool: MySqlPool,
        falkordb_client: FalkorDBClient,
        llm_provider: Arc<dyn LLMProvider>,
    ) -> Self {
        let template_service = EnrichmentTemplateService::new(db_pool.clone());
        let rule_service = EnrichmentRuleService::new(db_pool.clone());
        let output_validator = LLMOutputValidator::new();

        Self {
            db_pool,
            falkordb_client,
            llm_provider,
            template_service,
            rule_service,
            output_validator,
            task_models: None,
        }
    }

    /// Create with task model configuration from .env
    pub fn with_task_models(
        db_pool: MySqlPool,
        falkordb_client: FalkorDBClient,
        llm_provider: Arc<dyn LLMProvider>,
        task_models: TaskModelsConfig,
    ) -> Self {
        let template_service = EnrichmentTemplateService::new(db_pool.clone());
        let rule_service = EnrichmentRuleService::new(db_pool.clone());
        let output_validator = LLMOutputValidator::new();

        Self {
            db_pool,
            falkordb_client,
            llm_provider,
            template_service,
            rule_service,
            output_validator,
            task_models: Some(task_models),
        }
    }

    /// Get model name for entity type from task_models config
    fn get_model_for_entity_type(&self, entity_type: &EnrichmentEntityType) -> String {
        if let Some(ref config) = self.task_models {
            match entity_type {
                EnrichmentEntityType::Class => config.enrichment_class.model.clone(),
                EnrichmentEntityType::Method => config.enrichment_method.model.clone(),
                EnrichmentEntityType::Module => config.enrichment_module.model.clone(),
            }
        } else {
            // Fallback to empty string (provider will use its default)
            String::new()
        }
    }

    /// Enrich an entity using custom template
    ///
    /// Template selection order (P9-018):
    /// 1. Match enrichment rules by file path and node type (highest priority first)
    /// 2. If rule matches with should_skip=true, return skipped result
    /// 3. If rule matches with template_id, use that template
    /// 4. Otherwise, use default template for entity type
    pub async fn enrich_entity(
        &self,
        project_id: &str,
        input: CustomEnrichmentInput,
    ) -> Result<CustomEnrichmentResult, AppError> {
        let start = std::time::Instant::now();

        // Convert entity type to node type string for rule matching
        let node_type_str = input.entity_type.to_string();

        // Check enrichment rules first (P9-018)
        let rule_result = self.rule_service
            .match_rules(project_id, &input.file_path, &node_type_str)
            .await?;

        // If rule says to skip, return skipped result
        if rule_result.should_skip {
            log::info!(
                "Skipping enrichment for {} due to rule: {}",
                input.qualified_name,
                rule_result.matched_rule.map(|r| r.rule_name).unwrap_or_default()
            );
            return Ok(CustomEnrichmentResult {
                qualified_name: input.qualified_name,
                entity_type: input.entity_type.to_string(),
                template_id: String::new(),
                template_version: String::new(),
                enrichment_data: Value::Null,
                enrichment_text: String::new(),
                validation_passed: true,
                validation_errors: vec!["Skipped by enrichment rule".to_string()],
                edges_created: Vec::new(),
                processing_time_ms: start.elapsed().as_millis() as u64,
            });
        }

        // Get template - either from rule or default
        let template = if let Some(ref template_id) = rule_result.template_id {
            // Use template from matching rule
            log::debug!(
                "Using template {} from rule for {}",
                template_id,
                input.qualified_name
            );
            self.template_service
                .get_template_by_id(project_id, template_id)
                .await?
        } else {
            // Fall back to default template for entity type
            self.template_service
                .get_active_template(project_id, input.entity_type.clone())
                .await?
        };

        // Build the entity context for prompt rendering
        let entity_context = serde_json::json!({
            "entity_name": input.name,
            "entity_type": input.entity_type.to_string(),
            "qualified_name": input.qualified_name,
            "file_path": input.file_path,
            "language": input.language,
            "source_code": input.source_code,
            "docstring": input.context,
        });

        // Build LLM request with schema
        let schema = self.template_service.generate_output_schema(&template);
        let model = self.get_model_for_entity_type(&input.entity_type);
        log::debug!("Using model '{}' for {} enrichment", model, input.entity_type);
        let llm_config = LLMConfig {
            model,
            temperature: Some(0.1),
            max_tokens: Some(2048),
            ..Default::default()
        };

        // Build the full prompt using template
        let full_prompt = self.build_enrichment_prompt(&template, &entity_context, &schema)?;

        // Call LLM
        let response: Value = generate_json(
            self.llm_provider.as_ref(),
            &full_prompt,
            None,
            Some(llm_config),
        ).await?;

        // Validate output against template schema
        let validation_result = self.output_validator.validate_output(&response, &template);
        let mut validation_errors: Vec<String> = Vec::new();

        // Collect all validation errors
        for error in &validation_result.errors {
            validation_errors.push(error.message.clone());
        }
        for field in &validation_result.missing_fields {
            validation_errors.push(format!("Missing required field: {}", field));
        }
        for type_err in &validation_result.type_errors {
            validation_errors.push(format!("{}: expected {} but got {}",
                type_err.field, type_err.expected_type, type_err.actual_type));
        }
        for enum_err in &validation_result.enum_errors {
            validation_errors.push(format!("{}: invalid value '{}', expected one of {:?}",
                enum_err.field, enum_err.actual_value, enum_err.allowed_values));
        }

        // Generate text for embedding (P5-035)
        let enrichment_text = CustomEnrichmentProperties::extract_text_from_json(&response);

        // Store in FalkorDB
        self.store_custom_enrichment(
            project_id,
            &input.qualified_name,
            &input.entity_type,
            &response,
            &enrichment_text,
            &template.id,
            &template.template_version,
        ).await?;

        // P9-032: Create edges from edge_rules if defined
        let edges_created = if let Some(ref edge_rules) = template.edge_rules {
            self.create_edges_from_rules(
                project_id,
                &input.qualified_name,
                &response,
                edge_rules,
            )?
        } else {
            Vec::new()
        };

        Ok(CustomEnrichmentResult {
            qualified_name: input.qualified_name,
            entity_type: input.entity_type.to_string(),
            template_id: template.id,
            template_version: template.template_version,
            enrichment_data: response,
            enrichment_text,
            validation_passed: validation_errors.is_empty(),
            validation_errors,
            edges_created,
            processing_time_ms: start.elapsed().as_millis() as u64,
        })
    }

    /// Build enrichment prompt from template
    fn build_enrichment_prompt(
        &self,
        template: &EnrichmentTemplateResponse,
        entity_context: &Value,
        schema: &Value,
    ) -> Result<String, AppError> {
        let system_prompt = template.system_prompt.clone()
            .unwrap_or_else(|| "You are a code analysis assistant.".to_string());

        // Replace template placeholders with entity context values
        let mut prompt = template.prompt_template.clone();

        if let Value::Object(obj) = entity_context {
            for (key, value) in obj {
                let placeholder = format!("{{{{{}}}}}", key);
                let replacement = match value {
                    Value::String(s) => s.clone(),
                    other => other.to_string(),
                };
                prompt = prompt.replace(&placeholder, &replacement);
            }
        }

        Ok(format!(
            "{}\n\n## ENTITY TO ANALYZE\n{}\n\n## REQUIRED OUTPUT (JSON Schema)\n{}\n\nReturn ONLY valid JSON, no markdown code blocks.",
            system_prompt,
            prompt,
            serde_json::to_string_pretty(schema).unwrap_or_default()
        ))
    }

    /// Enrich multiple entities in batch
    pub async fn enrich_entities_batch(
        &self,
        project_id: &str,
        inputs: Vec<CustomEnrichmentInput>,
    ) -> Result<BatchCustomEnrichmentResult, AppError> {
        let start = std::time::Instant::now();
        let mut results = Vec::new();
        let mut success_count = 0;
        let mut failed_count = 0;

        for input in inputs {
            match self.enrich_entity(project_id, input.clone()).await {
                Ok(result) => {
                    if result.validation_passed {
                        success_count += 1;
                    } else {
                        failed_count += 1;
                    }
                    results.push(result);
                }
                Err(e) => {
                    log::error!("Failed to enrich {}: {}", input.qualified_name, e);
                    failed_count += 1;
                    // Create a failed result
                    results.push(CustomEnrichmentResult {
                        qualified_name: input.qualified_name,
                        entity_type: input.entity_type.to_string(),
                        template_id: String::new(),
                        template_version: String::new(),
                        enrichment_data: Value::Null,
                        enrichment_text: String::new(),
                        validation_passed: false,
                        validation_errors: vec![e.to_string()],
                        edges_created: Vec::new(),
                        processing_time_ms: 0,
                    });
                }
            }
        }

        Ok(BatchCustomEnrichmentResult {
            results,
            success_count,
            failed_count,
            total_processing_time_ms: start.elapsed().as_millis() as u64,
        })
    }

    /// Store custom enrichment data in FalkorDB (P5-034)
    async fn store_custom_enrichment(
        &self,
        project_id: &str,
        qualified_name: &str,
        entity_type: &EnrichmentEntityType,
        data: &Value,
        text: &str,
        template_id: &str,
        template_version: &str,
    ) -> Result<(), AppError> {
        let graph_name = get_graph_name(project_id);
        let now = Utc::now().timestamp();

        // Determine node type
        // Note: Functions are handled similar to Methods in the enrichment schema
        let node_type = match entity_type {
            EnrichmentEntityType::Class => NodeType::Class,
            EnrichmentEntityType::Method => NodeType::Method,
            EnrichmentEntityType::Module => NodeType::Module,
        };

        // Escape strings for Cypher
        let data_json = serde_json::to_string(data).unwrap_or_default();
        let escaped_data = escape_cypher_string(&data_json);
        let escaped_text = escape_cypher_string(text);
        let escaped_template_id = escape_cypher_string(template_id);
        let escaped_template_version = escape_cypher_string(template_version);
        let escaped_qn = escape_cypher_string(qualified_name);
        let escaped_project_id = escape_cypher_string(project_id);

        // Update node with custom enrichment properties
        let query = format!(
            r#"MATCH (n:{} {{qualified_name: '{}', tenant_id: '{}'}})
            SET n.custom_enrichment_data = '{}',
                n.custom_enrichment_text = '{}',
                n.enrichment_template_id = '{}',
                n.enrichment_template_version = '{}',
                n.custom_enriched_at = {},
                n.custom_enriched = true
            RETURN n"#,
            node_type.as_str(),
            escaped_qn,
            escaped_project_id,
            escaped_data,
            escaped_text,
            escaped_template_id,
            escaped_template_version,
            now
        );

        self.falkordb_client
            .query(&graph_name, &query)
            .map_err(|e| AppError::InternalError(format!(
                "Failed to store custom enrichment for {}: {}",
                qualified_name, e
            )))?;

        log::debug!(
            "Stored custom enrichment for {} (template: {}, version: {})",
            qualified_name,
            template_id,
            template_version
        );

        Ok(())
    }

    /// Get custom enrichment data from a node
    pub async fn get_custom_enrichment(
        &self,
        project_id: &str,
        qualified_name: &str,
    ) -> Result<Option<CustomEnrichmentProperties>, AppError> {
        let graph_name = get_graph_name(project_id);
        let escaped_qn = escape_cypher_string(qualified_name);
        let escaped_project_id = escape_cypher_string(project_id);

        let query = format!(
            r#"MATCH (n {{qualified_name: '{}', tenant_id: '{}'}})
            RETURN n.custom_enrichment_data as data,
                   n.custom_enrichment_text as text,
                   n.enrichment_template_id as template_id,
                   n.enrichment_template_version as template_version,
                   n.custom_enriched_at as enriched_at"#,
            escaped_qn,
            escaped_project_id
        );

        let result = self.falkordb_client
            .query_with_stats(&graph_name, &query)
            .map_err(|e| AppError::InternalError(format!(
                "Failed to get custom enrichment: {}",
                e
            )))?;

        // Parse result
        if result.data.len() > 1 {
            let row = &result.data[1]; // Skip header
            if row.len() >= 5 {
                let data = row.get(0).cloned();
                let text = row.get(1).cloned();
                let template_id = row.get(2).cloned();
                let template_version = row.get(3).cloned();
                let enriched_at = row.get(4).and_then(|s| s.parse::<i64>().ok());

                if data.is_some() || text.is_some() {
                    return Ok(Some(CustomEnrichmentProperties {
                        custom_enrichment_data: data.filter(|s| !s.is_empty() && s != "null"),
                        custom_enrichment_text: text.filter(|s| !s.is_empty() && s != "null"),
                        enrichment_template_id: template_id.filter(|s| !s.is_empty() && s != "null"),
                        enrichment_template_version: template_version.filter(|s| !s.is_empty() && s != "null"),
                        custom_enriched_at: enriched_at,
                    }));
                }
            }
        }

        Ok(None)
    }

    /// Clear custom enrichment data from a node
    pub async fn clear_custom_enrichment(
        &self,
        project_id: &str,
        qualified_name: &str,
    ) -> Result<(), AppError> {
        let graph_name = get_graph_name(project_id);
        let escaped_qn = escape_cypher_string(qualified_name);
        let escaped_project_id = escape_cypher_string(project_id);

        let query = format!(
            r#"MATCH (n {{qualified_name: '{}', tenant_id: '{}'}})
            REMOVE n.custom_enrichment_data,
                   n.custom_enrichment_text,
                   n.enrichment_template_id,
                   n.enrichment_template_version,
                   n.custom_enriched_at,
                   n.custom_enriched
            RETURN n"#,
            escaped_qn,
            escaped_project_id
        );

        self.falkordb_client
            .query(&graph_name, &query)
            .map_err(|e| AppError::InternalError(format!(
                "Failed to clear custom enrichment: {}",
                e
            )))?;

        Ok(())
    }

    // =========================================================================
    // P9-032: Edge Resolution from Enrichment Output
    // =========================================================================

    /// Create edges based on edge rules from enrichment output (P9-032)
    ///
    /// This method processes the LLM enrichment response and creates edges
    /// to other nodes based on the template's edge_rules configuration.
    ///
    /// # Example
    /// If the enrichment response contains:
    /// ```json
    /// { "view_references": ["home", "dashboard"] }
    /// ```
    /// And the edge_rule defines:
    /// - field: "view_references"
    /// - edge_type: "RENDERS"
    /// - target_node_type: "View"
    /// - match_strategy: "simple_name"
    ///
    /// This will create RENDERS edges from the source entity to View nodes
    /// named "home" and "dashboard".
    fn create_edges_from_rules(
        &self,
        project_id: &str,
        source_qualified_name: &str,
        enrichment_data: &Value,
        edge_rules: &[EdgeRule],
    ) -> Result<Vec<CreatedEdge>, AppError> {
        let mut created_edges = Vec::new();
        let graph_name = get_graph_name(project_id);

        for rule in edge_rules {
            // Get values from the specified field in enrichment data
            let values = self.get_field_values(enrichment_data, &rule.field);

            if values.is_empty() {
                debug!(
                    "No values found for field '{}' in enrichment data for edge rule",
                    rule.field
                );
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
                        "No target node found for value '{}' (type: {}, strategy: {})",
                        value, rule.target_node_type, rule.match_strategy
                    );
                }
            }
        }

        Ok(created_edges)
    }

    /// Get values from enrichment data for a given field
    ///
    /// Supports both single string values and string arrays
    fn get_field_values(&self, data: &Value, field_name: &str) -> Vec<String> {
        data.get(field_name)
            .map(|v| {
                if let Some(arr) = v.as_array() {
                    // Field is an array of values
                    arr.iter()
                        .filter_map(|item| item.as_str().map(String::from))
                        .collect()
                } else if let Some(s) = v.as_str() {
                    // Field is a single string
                    vec![s.to_string()]
                } else {
                    vec![]
                }
            })
            .unwrap_or_default()
    }

    /// Find a target node based on match strategy
    ///
    /// # Match Strategies
    /// - `QualifiedName`: Match by qualified_name property (exact match)
    /// - `SimpleName`: Match by name property (entity name only)
    /// - `FilePath`: Match by file_path property
    /// - `Regex`: Apply regex pattern to extract matching part, then match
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
                        Err(e) => {
                            warn!("Invalid regex pattern '{}': {}", pattern, e);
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
            let qn = result.data[1][0].clone();
            if !qn.is_empty() && qn != "null" {
                return Ok(Some(qn));
            }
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

    /// Find target nodes using CONTAINS/LIKE matching (for partial matches)
    ///
    /// Useful when the extracted value is a partial name and you need
    /// fuzzy matching against target nodes.
    #[allow(dead_code)]
    fn find_target_node_contains(
        &self,
        project_id: &str,
        value: &str,
        target_node_type: &str,
        property: &str,
    ) -> Result<Vec<String>, AppError> {
        let graph_name = get_graph_name(project_id);

        let query = format!(
            r#"MATCH (n:{} {{tenant_id: '{}'}})
            WHERE n.{} CONTAINS '{}'
            RETURN n.qualified_name as qn
            LIMIT 10"#,
            target_node_type,
            escape_cypher_string(project_id),
            property,
            escape_cypher_string(value)
        );

        let result = self.falkordb_client
            .query_with_stats(&graph_name, &query)
            .map_err(|e| AppError::DatabaseError(format!("Failed to find target nodes: {}", e)))?;

        let mut qualified_names = Vec::new();
        for row in result.data.iter().skip(1) {
            if !row.is_empty() {
                let qn = row[0].clone();
                if !qn.is_empty() && qn != "null" {
                    qualified_names.push(qn);
                }
            }
        }

        Ok(qualified_names)
    }
}

/// Escape special characters for Cypher string
fn escape_cypher_string(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('\'', "\\'")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
}

// ============================================================================
// TESTS
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::dynamic_node_type::OutputFieldType;

    // =========================================================================
    // Basic Utility Tests
    // =========================================================================

    #[test]
    fn test_escape_cypher_string() {
        assert_eq!(escape_cypher_string("test"), "test");
        assert_eq!(escape_cypher_string("it's"), "it\\'s");
        assert_eq!(escape_cypher_string("line\nbreak"), "line\\nbreak");
        assert_eq!(escape_cypher_string("path\\to\\file"), "path\\\\to\\\\file");
    }

    #[test]
    fn test_custom_enrichment_input() {
        let input = CustomEnrichmentInput {
            qualified_name: "com.example.UserService".to_string(),
            entity_type: EnrichmentEntityType::Class,
            name: "UserService".to_string(),
            file_path: "src/main/java/com/example/UserService.java".to_string(),
            language: "java".to_string(),
            source_code: "public class UserService { }".to_string(),
            context: Some("Service for user management".to_string()),
        };

        assert_eq!(input.name, "UserService");
        assert_eq!(input.entity_type, EnrichmentEntityType::Class);
    }

    #[test]
    fn test_custom_enrichment_result_serialization() {
        let result = CustomEnrichmentResult {
            qualified_name: "test.Class".to_string(),
            entity_type: "Class".to_string(),
            template_id: "template_1".to_string(),
            template_version: "1.0.0".to_string(),
            enrichment_data: serde_json::json!({
                "business_purpose": "Test purpose",
                "layer": "Service"
            }),
            enrichment_text: "business_purpose: Test purpose | layer: Service".to_string(),
            validation_passed: true,
            validation_errors: vec![],
            edges_created: vec![],
            processing_time_ms: 100,
        };

        let json = serde_json::to_string(&result).unwrap();
        assert!(json.contains("business_purpose"));
        assert!(json.contains("Test purpose"));
    }

    // =========================================================================
    // P9-032: CreatedEdge Tests
    // =========================================================================

    #[test]
    fn test_created_edge_serialization() {
        let edge = CreatedEdge {
            edge_type: "RENDERS".to_string(),
            target_qualified_name: "views/home.jsp::View".to_string(),
            target_node_type: "View".to_string(),
            source_field: "view_references".to_string(),
        };

        let json = serde_json::to_string(&edge).unwrap();
        assert!(json.contains("RENDERS"));
        assert!(json.contains("View"));
        assert!(json.contains("view_references"));
    }

    #[test]
    fn test_enrichment_result_with_edges() {
        let result = CustomEnrichmentResult {
            qualified_name: "com.example.HomeController".to_string(),
            entity_type: "Class".to_string(),
            template_id: "controller_template".to_string(),
            template_version: "1.0".to_string(),
            enrichment_data: serde_json::json!({
                "description": "Home page controller",
                "view_references": ["home", "dashboard"]
            }),
            enrichment_text: "Home page controller".to_string(),
            validation_passed: true,
            validation_errors: vec![],
            edges_created: vec![
                CreatedEdge {
                    edge_type: "RENDERS".to_string(),
                    target_qualified_name: "views/home.jsp::View".to_string(),
                    target_node_type: "View".to_string(),
                    source_field: "view_references".to_string(),
                },
                CreatedEdge {
                    edge_type: "RENDERS".to_string(),
                    target_qualified_name: "views/dashboard.jsp::View".to_string(),
                    target_node_type: "View".to_string(),
                    source_field: "view_references".to_string(),
                },
            ],
            processing_time_ms: 150,
        };

        assert_eq!(result.edges_created.len(), 2);
        assert_eq!(result.edges_created[0].edge_type, "RENDERS");
        assert_eq!(result.edges_created[1].target_qualified_name, "views/dashboard.jsp::View");
    }

    // =========================================================================
    // P9-032: get_field_values Tests
    // =========================================================================

    #[test]
    fn test_get_field_values_string_array() {
        // Simulate getting field values from enrichment data
        let data = serde_json::json!({
            "view_references": ["home", "dashboard", "settings"]
        });

        let values = get_field_values_test(&data, "view_references");
        assert_eq!(values.len(), 3);
        assert_eq!(values[0], "home");
        assert_eq!(values[1], "dashboard");
        assert_eq!(values[2], "settings");
    }

    #[test]
    fn test_get_field_values_single_string() {
        let data = serde_json::json!({
            "view_reference": "single_view"
        });

        let values = get_field_values_test(&data, "view_reference");
        assert_eq!(values.len(), 1);
        assert_eq!(values[0], "single_view");
    }

    #[test]
    fn test_get_field_values_missing_field() {
        let data = serde_json::json!({
            "other_field": "value"
        });

        let values = get_field_values_test(&data, "view_references");
        assert!(values.is_empty());
    }

    #[test]
    fn test_get_field_values_empty_array() {
        let data = serde_json::json!({
            "view_references": []
        });

        let values = get_field_values_test(&data, "view_references");
        assert!(values.is_empty());
    }

    #[test]
    fn test_get_field_values_mixed_types_in_array() {
        // Only string values should be extracted
        let data = serde_json::json!({
            "mixed": ["string_value", 123, true, "another_string"]
        });

        let values = get_field_values_test(&data, "mixed");
        assert_eq!(values.len(), 2);
        assert_eq!(values[0], "string_value");
        assert_eq!(values[1], "another_string");
    }

    // Helper function to test get_field_values logic
    fn get_field_values_test(data: &Value, field_name: &str) -> Vec<String> {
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

    // =========================================================================
    // P9-032: EdgeRule Tests
    // =========================================================================

    #[test]
    fn test_edge_rule_creation() {
        let rule = EdgeRule {
            field: "view_references".to_string(),
            edge_type: "RENDERS".to_string(),
            target_node_type: "View".to_string(),
            match_strategy: MatchStrategy::SimpleName,
            regex_pattern: None,
            target_property: None,
        };

        assert_eq!(rule.field, "view_references");
        assert_eq!(rule.edge_type, "RENDERS");
        assert_eq!(rule.match_strategy, MatchStrategy::SimpleName);
    }

    #[test]
    fn test_edge_rule_with_regex() {
        let rule = EdgeRule {
            field: "java_imports".to_string(),
            edge_type: "IMPORTS".to_string(),
            target_node_type: "Class".to_string(),
            match_strategy: MatchStrategy::Regex,
            regex_pattern: Some(r"import\s+(.+);".to_string()),
            target_property: Some("qualified_name".to_string()),
        };

        assert_eq!(rule.match_strategy, MatchStrategy::Regex);
        assert!(rule.regex_pattern.is_some());
    }

    #[test]
    fn test_edge_rule_serialization() {
        let rule = EdgeRule {
            field: "dependencies".to_string(),
            edge_type: "DEPENDS_ON".to_string(),
            target_node_type: "Class".to_string(),
            match_strategy: MatchStrategy::QualifiedName,
            regex_pattern: None,
            target_property: None,
        };

        let json = serde_json::to_string(&rule).unwrap();
        assert!(json.contains("dependencies"));
        assert!(json.contains("DEPENDS_ON"));
        assert!(json.contains("qualified_name"));
    }

    #[test]
    fn test_edge_rule_deserialization() {
        let json = r#"{
            "field": "view_references",
            "edge_type": "RENDERS",
            "target_node_type": "View",
            "match_strategy": "simple_name"
        }"#;

        let rule: EdgeRule = serde_json::from_str(json).unwrap();
        assert_eq!(rule.field, "view_references");
        assert_eq!(rule.edge_type, "RENDERS");
        assert_eq!(rule.match_strategy, MatchStrategy::SimpleName);
    }

    // =========================================================================
    // P9-032: MatchStrategy Tests
    // =========================================================================

    #[test]
    fn test_match_strategy_qualified_name() {
        let strategy = MatchStrategy::QualifiedName;
        assert_eq!(format!("{}", strategy), "qualified_name");
    }

    #[test]
    fn test_match_strategy_simple_name() {
        let strategy = MatchStrategy::SimpleName;
        assert_eq!(format!("{}", strategy), "simple_name");
    }

    #[test]
    fn test_match_strategy_file_path() {
        let strategy = MatchStrategy::FilePath;
        assert_eq!(format!("{}", strategy), "file_path");
    }

    #[test]
    fn test_match_strategy_regex() {
        let strategy = MatchStrategy::Regex;
        assert_eq!(format!("{}", strategy), "regex");
    }

    #[test]
    fn test_match_strategy_serialization() {
        let strategies = vec![
            MatchStrategy::QualifiedName,
            MatchStrategy::SimpleName,
            MatchStrategy::FilePath,
            MatchStrategy::Regex,
        ];

        for strategy in strategies {
            let json = serde_json::to_string(&strategy).unwrap();
            let deserialized: MatchStrategy = serde_json::from_str(&json).unwrap();
            assert_eq!(strategy, deserialized);
        }
    }

    // =========================================================================
    // P9-032: Regex Matching Tests
    // =========================================================================

    #[test]
    fn test_regex_extract_java_import() {
        let pattern = r"import\s+(.+);";
        let value = "import com.example.UserService;";

        let re = Regex::new(pattern).unwrap();
        let captured = re
            .captures(value)
            .and_then(|caps| caps.get(1))
            .map(|m| m.as_str().to_string())
            .unwrap();

        assert_eq!(captured, "com.example.UserService");
    }

    #[test]
    fn test_regex_extract_view_name_from_return() {
        // Extract view name from Spring MVC return statement
        let pattern = r#"return\s+"([^"]+)""#;
        let value = r#"return "home""#;

        let re = Regex::new(pattern).unwrap();
        let captured = re
            .captures(value)
            .and_then(|caps| caps.get(1))
            .map(|m| m.as_str().to_string())
            .unwrap();

        assert_eq!(captured, "home");
    }

    #[test]
    fn test_regex_no_match_returns_original() {
        let pattern = r"import\s+(.+);";
        let value = "not an import statement";

        let re = Regex::new(pattern).unwrap();
        let result = re
            .captures(value)
            .and_then(|caps| caps.get(1).or(caps.get(0)))
            .map(|m| m.as_str().to_string())
            .unwrap_or_else(|| value.to_string());

        assert_eq!(result, value);
    }

    // =========================================================================
    // P9-032: Controller → View Relationship Use Case Tests
    // =========================================================================

    #[test]
    fn test_controller_view_enrichment_scenario() {
        // Simulates the enrichment data extracted from a Java Controller
        let enrichment_data = serde_json::json!({
            "description": "Handles user authentication",
            "business_purpose": "Login and authentication management",
            "layer": "Presentation",
            "view_references": ["login", "register", "forgot-password"],
            "api_calls": []
        });

        // Edge rules for Controller template
        let edge_rules = vec![
            EdgeRule {
                field: "view_references".to_string(),
                edge_type: "RENDERS".to_string(),
                target_node_type: "View".to_string(),
                match_strategy: MatchStrategy::SimpleName,
                regex_pattern: None,
                target_property: None,
            },
        ];

        // Extract view references
        let views = get_field_values_test(&enrichment_data, "view_references");
        assert_eq!(views.len(), 3);
        assert!(views.contains(&"login".to_string()));
        assert!(views.contains(&"register".to_string()));
        assert!(views.contains(&"forgot-password".to_string()));

        // Verify edge rule configuration
        assert_eq!(edge_rules[0].edge_type, "RENDERS");
        assert_eq!(edge_rules[0].target_node_type, "View");
    }

    #[test]
    fn test_service_class_enrichment_scenario() {
        // Simulates the enrichment data extracted from a Service class
        let enrichment_data = serde_json::json!({
            "description": "User management service",
            "business_purpose": "CRUD operations for users",
            "layer": "Business",
            "dependencies": [
                "com.example.UserRepository",
                "com.example.EmailService"
            ],
            "api_endpoints": []
        });

        // Edge rules for Service template
        let edge_rules = vec![
            EdgeRule {
                field: "dependencies".to_string(),
                edge_type: "DEPENDS_ON".to_string(),
                target_node_type: "Class".to_string(),
                match_strategy: MatchStrategy::QualifiedName,
                regex_pattern: None,
                target_property: None,
            },
        ];

        // Extract dependencies
        let deps = get_field_values_test(&enrichment_data, "dependencies");
        assert_eq!(deps.len(), 2);
        assert_eq!(deps[0], "com.example.UserRepository");
        assert_eq!(deps[1], "com.example.EmailService");

        // Verify edge rule configuration
        assert_eq!(edge_rules[0].edge_type, "DEPENDS_ON");
        assert_eq!(edge_rules[0].match_strategy, MatchStrategy::QualifiedName);
    }

    #[test]
    fn test_repository_enrichment_with_entity_reference() {
        // Simulates the enrichment data for a Repository class
        let enrichment_data = serde_json::json!({
            "description": "Data access for User entity",
            "business_purpose": "Persistence operations",
            "layer": "DataAccess",
            "entity_class": "com.example.entity.User",
            "custom_queries": [
                "findByEmail",
                "findByActiveStatus"
            ]
        });

        // Edge rules for Repository template
        let edge_rules = vec![
            EdgeRule {
                field: "entity_class".to_string(),
                edge_type: "MANAGES".to_string(),
                target_node_type: "Class".to_string(),
                match_strategy: MatchStrategy::QualifiedName,
                regex_pattern: None,
                target_property: None,
            },
        ];

        // Single entity reference
        let entity = get_field_values_test(&enrichment_data, "entity_class");
        assert_eq!(entity.len(), 1);
        assert_eq!(entity[0], "com.example.entity.User");

        // Verify edge rule
        assert_eq!(edge_rules[0].edge_type, "MANAGES");
    }

    // =========================================================================
    // P9-032: Multiple Edge Rules Tests
    // =========================================================================

    #[test]
    fn test_multiple_edge_rules_scenario() {
        // A controller might have multiple types of relationships
        let enrichment_data = serde_json::json!({
            "description": "API Controller",
            "view_references": ["users/list", "users/detail"],
            "service_dependencies": ["UserService", "AuditService"],
            "api_endpoints": ["/api/users", "/api/users/{id}"]
        });

        let edge_rules = vec![
            EdgeRule {
                field: "view_references".to_string(),
                edge_type: "RENDERS".to_string(),
                target_node_type: "View".to_string(),
                match_strategy: MatchStrategy::SimpleName,
                regex_pattern: None,
                target_property: None,
            },
            EdgeRule {
                field: "service_dependencies".to_string(),
                edge_type: "USES".to_string(),
                target_node_type: "Class".to_string(),
                match_strategy: MatchStrategy::SimpleName,
                regex_pattern: None,
                target_property: None,
            },
        ];

        assert_eq!(edge_rules.len(), 2);

        // First rule for views
        let views = get_field_values_test(&enrichment_data, "view_references");
        assert_eq!(views.len(), 2);

        // Second rule for services
        let services = get_field_values_test(&enrichment_data, "service_dependencies");
        assert_eq!(services.len(), 2);
    }

    // =========================================================================
    // P9-032: OutputFieldDef Tests for Edge Creation
    // =========================================================================

    #[test]
    fn test_output_field_for_edge_creation() {
        use crate::models::dynamic_node_type::OutputFieldDef;

        let output_field = OutputFieldDef::string_array(
            "view_references",
            Some("JSP view names returned by controller methods"),
            false,
        );

        assert_eq!(output_field.name, "view_references");
        assert_eq!(output_field.field_type, OutputFieldType::StringArray);
        assert!(!output_field.required);
    }

    #[test]
    fn test_complete_template_for_controller() {
        // Simulate a complete controller enrichment template configuration
        use crate::models::dynamic_node_type::OutputFieldDef;

        let output_fields = vec![
            OutputFieldDef::string_array("view_references", Some("View names"), false),
            OutputFieldDef::string_array("service_dependencies", Some("Service class names"), false),
        ];

        let edge_rules = vec![
            EdgeRule {
                field: "view_references".to_string(),
                edge_type: "RENDERS".to_string(),
                target_node_type: "View".to_string(),
                match_strategy: MatchStrategy::SimpleName,
                regex_pattern: None,
                target_property: None,
            },
            EdgeRule {
                field: "service_dependencies".to_string(),
                edge_type: "USES".to_string(),
                target_node_type: "Class".to_string(),
                match_strategy: MatchStrategy::SimpleName,
                regex_pattern: None,
                target_property: None,
            },
        ];

        // Verify output fields match edge rules
        assert_eq!(output_fields.len(), edge_rules.len());
        assert_eq!(output_fields[0].name, edge_rules[0].field);
        assert_eq!(output_fields[1].name, edge_rules[1].field);
    }

    // =========================================================================
    // P9-032: Edge Deduplication Tests
    // =========================================================================

    #[test]
    fn test_duplicate_values_in_enrichment() {
        let enrichment_data = serde_json::json!({
            "view_references": ["home", "home", "dashboard", "home"]
        });

        let views = get_field_values_test(&enrichment_data, "view_references");
        // Note: Current implementation doesn't deduplicate - this tests current behavior
        // In production, edges are created with MERGE so duplicates are handled at DB level
        assert_eq!(views.len(), 4);
    }

    // =========================================================================
    // P9-032: File Path Match Strategy Tests
    // =========================================================================

    #[test]
    fn test_file_path_match_strategy() {
        let rule = EdgeRule {
            field: "template_files".to_string(),
            edge_type: "USES_TEMPLATE".to_string(),
            target_node_type: "File".to_string(),
            match_strategy: MatchStrategy::FilePath,
            regex_pattern: None,
            target_property: None,
        };

        assert_eq!(rule.match_strategy, MatchStrategy::FilePath);

        // Simulate enrichment data with file paths
        let enrichment_data = serde_json::json!({
            "template_files": [
                "src/main/resources/templates/header.html",
                "src/main/resources/templates/footer.html"
            ]
        });

        let files = get_field_values_test(&enrichment_data, "template_files");
        assert_eq!(files.len(), 2);
        assert!(files[0].contains("header.html"));
    }

    // =========================================================================
    // P9-032: Custom Target Property Tests
    // =========================================================================

    #[test]
    fn test_custom_target_property() {
        let rule = EdgeRule {
            field: "feature_codes".to_string(),
            edge_type: "IMPLEMENTS".to_string(),
            target_node_type: "Feature".to_string(),
            match_strategy: MatchStrategy::QualifiedName,
            regex_pattern: None,
            target_property: Some("code".to_string()), // Match by 'code' property instead of qualified_name
        };

        assert_eq!(rule.target_property, Some("code".to_string()));
    }
}
