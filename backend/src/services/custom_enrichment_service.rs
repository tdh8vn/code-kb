//! Custom Enrichment Service (P5-034, P5-035, P9-018)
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

use std::sync::Arc;
use chrono::Utc;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::MySqlPool;

use crate::db::falkordb::FalkorDBClient;
use crate::db::graph_schema::{get_graph_name, CustomEnrichmentProperties, NodeType};
use crate::error::AppError;
use crate::models::{EnrichmentEntityType, EnrichmentTemplateResponse};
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
pub struct CustomEnrichmentService {
    #[allow(dead_code)]
    db_pool: MySqlPool,
    falkordb_client: FalkorDBClient,
    llm_provider: Arc<dyn LLMProvider>,
    template_service: EnrichmentTemplateService,
    rule_service: EnrichmentRuleService,
    output_validator: LLMOutputValidator,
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
        let llm_config = LLMConfig {
            model: "gemini-2.0-flash".to_string(),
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

        Ok(CustomEnrichmentResult {
            qualified_name: input.qualified_name,
            entity_type: input.entity_type.to_string(),
            template_id: template.id,
            template_version: template.template_version,
            enrichment_data: response,
            enrichment_text,
            validation_passed: validation_errors.is_empty(),
            validation_errors,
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
            processing_time_ms: 100,
        };

        let json = serde_json::to_string(&result).unwrap();
        assert!(json.contains("business_purpose"));
        assert!(json.contains("Test purpose"));
    }
}
