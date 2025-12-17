//! Classification Service (P9-040)
//!
//! This module provides services for Step 1 of the Two-Step Enrichment Process:
//! - Node classification using detection rules (heuristics)
//! - LLM-based classification fallback with tech stack context
//! - Classification template management
//! - Classification result storage

use std::sync::Arc;
use std::time::Instant;
use chrono::Utc;
use log::{debug, warn, info};
use regex::Regex;
use serde::{Deserialize, Serialize};
use sqlx::MySqlPool;
use uuid::Uuid;

use crate::ai::{LLMProvider, LLMConfig};
use crate::error::AppError;
use crate::models::classification_template::{
    ClassificationTemplateRow, ClassificationTemplateResponse, ClassificationTemplateInfo,
    CreateClassificationTemplateRequest, UpdateClassificationTemplateRequest,
    ListClassificationTemplatesQuery, ClassificationInput,
    ClassificationTemplateContext, TestClassificationRequest, TestClassificationResponse,
};
use crate::models::node_classification::{
    DetectionRule, DetectionConditions, DetectionMethod, ClassificationResult,
};
use crate::models::project_config::ProjectConfigRow;
use super::project_logger::{log_info, log_debug, log_error, log_step_start, log_step_end, log_data};

/// LLM response for classification
#[derive(Debug, Clone, Serialize, Deserialize)]
struct LLMClassificationResponse {
    /// The classification value
    classification: String,
    /// Confidence score (0.0 - 1.0)
    confidence: f32,
    /// Reason for this classification
    reason: String,
}

/// Project context for classification (tech stack, domains, etc.)
#[derive(Debug, Clone, Default)]
struct ProjectContext {
    /// Technology stack (e.g., ["Spring Boot", "Java 17", "PostgreSQL"])
    pub tech_stack: Vec<String>,
    /// Business domains (e.g., ["E-commerce", "Payment Processing"])
    pub business_domains: Vec<String>,
    /// System overview description
    pub system_overview: Option<String>,
}

/// Default classification prompt template for Classes
/// Supports multi-language and multi-framework classification with tech stack context
pub const DEFAULT_CLASS_CLASSIFICATION_PROMPT: &str = r#"Classify the following {{node_type}} from a software project.

## PROJECT CONTEXT
- **Technology Stack**: {{tech_stack}}
- **Business Domains**: {{business_domains}}
- **System Overview**: {{system_overview}}

## CODE ELEMENT TO CLASSIFY
- **Name**: {{name}}
- **Qualified Name**: {{qualified_name}}
- **File Path**: {{file_path}}
- **Package**: {{package}}
- **Annotations**: {{annotations}}
- **Extends**: {{extends}}
- **Implements**: {{implements}}

### Source Code:
```
{{source_code}}
```

## CLASSIFICATION TASK
Based on the technology stack and code patterns, classify this {{node_type}} into ONE of these categories:
{{classification_values}}

Consider:
1. Framework-specific patterns (Spring Boot: @Entity, @Service, @Controller; Django: models.Model; Rails: ActiveRecord::Base)
2. Naming conventions (UserService, OrderRepository, PaymentController)
3. Inheritance and interfaces (Exception, Repository, EventListener)
4. Package/module location (controller/, service/, model/, entity/)
5. Annotations and decorators
6. The project's business domain context

Respond with JSON: {"classification": "<value>", "confidence": <0.0-1.0>, "reason": "<explanation>"}
"#;

/// Default classification prompt template for Methods
pub const DEFAULT_METHOD_CLASSIFICATION_PROMPT: &str = r#"Classify the following {{node_type}} from a software project.

## PROJECT CONTEXT
- **Technology Stack**: {{tech_stack}}
- **Business Domains**: {{business_domains}}

## CODE ELEMENT TO CLASSIFY
- **Name**: {{name}}
- **Qualified Name**: {{qualified_name}}
- **Annotations**: {{annotations}}

### Source Code:
```
{{source_code}}
```

## CLASSIFICATION TASK
Based on the technology stack and code patterns, classify this {{node_type}} into ONE of these categories:
{{classification_values}}

Consider:
1. HTTP method annotations (@GetMapping, @PostMapping, @app.route)
2. Method naming patterns (get*, set*, find*, create*, update*, delete*, handle*, on*)
3. Return type and parameters
4. Business logic vs utility operations
5. Event handlers and callbacks

Respond with JSON: {"classification": "<value>", "confidence": <0.0-1.0>, "reason": "<explanation>"}
"#;

/// Classification service for managing classification templates and performing node classification.
#[derive(Clone)]
pub struct ClassificationService {
    db_pool: MySqlPool,
    llm_provider: Option<Arc<dyn LLMProvider>>,
}

impl ClassificationService {
    /// Create a new ClassificationService without LLM (detection rules only).
    pub fn new(db_pool: MySqlPool) -> Self {
        Self {
            db_pool,
            llm_provider: None,
        }
    }

    /// Create a new ClassificationService with LLM support.
    pub fn with_llm(db_pool: MySqlPool, llm_provider: Arc<dyn LLMProvider>) -> Self {
        Self {
            db_pool,
            llm_provider: Some(llm_provider),
        }
    }

    /// Get project config (tech stack, domains, etc.) for enriching classification context.
    async fn get_project_context(&self, project_id: &str) -> Result<ProjectContext, AppError> {
        let row = sqlx::query_as::<_, ProjectConfigRow>(
            r#"SELECT project_id, system_overview, tech_stack, domains,
                      feature_mapping, critical_components, created_at, updated_at
               FROM project_configs
               WHERE project_id = ?"#
        )
        .bind(project_id)
        .fetch_optional(&self.db_pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        match row {
            Some(r) => {
                let tech_stack: Vec<String> = r.tech_stack
                    .as_ref()
                    .and_then(|v| serde_json::from_value(v.clone()).ok())
                    .unwrap_or_default();

                let business_domains: Vec<String> = r.domains
                    .as_ref()
                    .and_then(|v| serde_json::from_value(v.clone()).ok())
                    .unwrap_or_default();

                let system_overview: Option<String> = r.system_overview
                    .as_ref()
                    .and_then(|v| {
                        if v.is_string() {
                            v.as_str().map(|s| s.to_string())
                        } else {
                            serde_json::to_string(v).ok()
                        }
                    });

                Ok(ProjectContext {
                    tech_stack,
                    business_domains,
                    system_overview,
                })
            }
            None => Ok(ProjectContext::default()),
        }
    }

    // =========================================================================
    // CLASSIFICATION TEMPLATE CRUD
    // =========================================================================

    /// Create a new classification template.
    pub async fn create_template(
        &self,
        project_id: &str,
        request: CreateClassificationTemplateRequest,
    ) -> Result<ClassificationTemplateResponse, AppError> {
        let id = Uuid::new_v4().to_string();
        let now = Utc::now();

        let classification_values = serde_json::to_value(&request.classification_values)
            .map_err(|e| AppError::InternalError(format!("Failed to serialize classification values: {}", e)))?;
        let detection_rules = request.detection_rules
            .as_ref()
            .map(|r| serde_json::to_value(r))
            .transpose()
            .map_err(|e| AppError::InternalError(format!("Failed to serialize detection rules: {}", e)))?;
        let model_config = request.model_config
            .as_ref()
            .map(|c| serde_json::to_value(c))
            .transpose()
            .map_err(|e| AppError::InternalError(format!("Failed to serialize model config: {}", e)))?;

        sqlx::query(
            r#"INSERT INTO classification_templates
               (id, project_id, node_type, template_name, classification_values,
                detection_rules, prompt_template, model_config, is_active, created_at, updated_at)
               VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"#
        )
        .bind(&id)
        .bind(project_id)
        .bind(request.node_type.to_string())
        .bind(&request.template_name)
        .bind(&classification_values)
        .bind(&detection_rules)
        .bind(&request.prompt_template)
        .bind(&model_config)
        .bind(request.is_active)
        .bind(&now)
        .bind(&now)
        .execute(&self.db_pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        self.get_template(&id).await
    }

    /// Get a single classification template by ID.
    pub async fn get_template(&self, template_id: &str) -> Result<ClassificationTemplateResponse, AppError> {
        let row = sqlx::query_as::<_, ClassificationTemplateRow>(
            r#"SELECT id, project_id, node_type, template_name, classification_values,
                      detection_rules, prompt_template, model_config, is_active,
                      created_at, updated_at
               FROM classification_templates
               WHERE id = ?"#
        )
        .bind(template_id)
        .fetch_optional(&self.db_pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?
        .ok_or_else(|| AppError::NotFound(format!("Classification template not found: {}", template_id)))?;

        row.try_into()
            .map_err(|e: serde_json::Error| AppError::InternalError(e.to_string()))
    }

    /// Get all available classification values for a project.
    /// Returns a map of node_type -> list of classification values from all active templates.
    pub async fn get_available_classifications(
        &self,
        project_id: &str,
    ) -> Result<std::collections::HashMap<String, Vec<String>>, AppError> {
        let rows = sqlx::query_as::<_, ClassificationTemplateRow>(
            r#"SELECT id, project_id, node_type, template_name, classification_values,
                      detection_rules, prompt_template, model_config, is_active,
                      created_at, updated_at
               FROM classification_templates
               WHERE project_id = ? AND is_active = TRUE
               ORDER BY node_type"#
        )
        .bind(project_id)
        .fetch_all(&self.db_pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        let mut classifications: std::collections::HashMap<String, Vec<String>> = std::collections::HashMap::new();

        for row in rows {
            let node_type = row.node_type.clone();
            // classification_values is serde_json::Value (not optional)
            if let Ok(values) = serde_json::from_value::<Vec<String>>(row.classification_values.clone()) {
                let entry = classifications.entry(node_type).or_insert_with(Vec::new);
                for v in values {
                    if !entry.contains(&v) {
                        entry.push(v);
                    }
                }
            }
        }

        Ok(classifications)
    }

    /// List classification templates for a project.
    pub async fn list_templates(
        &self,
        project_id: &str,
        query: ListClassificationTemplatesQuery,
    ) -> Result<Vec<ClassificationTemplateInfo>, AppError> {
        let mut sql = String::from(
            r#"SELECT id, project_id, node_type, template_name, classification_values,
                      detection_rules, prompt_template, model_config, is_active,
                      created_at, updated_at
               FROM classification_templates
               WHERE project_id = ?"#
        );

        if let Some(ref node_type) = query.node_type {
            sql.push_str(" AND node_type = '");
            sql.push_str(&node_type.to_string());
            sql.push('\'');
        }

        if let Some(is_active) = query.is_active {
            sql.push_str(&format!(" AND is_active = {}", if is_active { 1 } else { 0 }));
        }

        sql.push_str(" ORDER BY node_type, template_name");

        let rows = sqlx::query_as::<_, ClassificationTemplateRow>(&sql)
            .bind(project_id)
            .fetch_all(&self.db_pool)
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        let templates: Result<Vec<ClassificationTemplateInfo>, _> = rows
            .into_iter()
            .map(|r| r.try_into())
            .collect();

        templates.map_err(|e: serde_json::Error| AppError::InternalError(e.to_string()))
    }

    /// Get active classification template for a node type.
    pub async fn get_active_template(
        &self,
        project_id: &str,
        node_type: &str,
    ) -> Result<Option<ClassificationTemplateResponse>, AppError> {
        let row = sqlx::query_as::<_, ClassificationTemplateRow>(
            r#"SELECT id, project_id, node_type, template_name, classification_values,
                      detection_rules, prompt_template, model_config, is_active,
                      created_at, updated_at
               FROM classification_templates
               WHERE project_id = ? AND node_type = ? AND is_active = TRUE
               LIMIT 1"#
        )
        .bind(project_id)
        .bind(node_type)
        .fetch_optional(&self.db_pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        match row {
            Some(r) => r.try_into()
                .map(Some)
                .map_err(|e: serde_json::Error| AppError::InternalError(e.to_string())),
            None => Ok(None),
        }
    }

    /// Update a classification template.
    pub async fn update_template(
        &self,
        template_id: &str,
        request: UpdateClassificationTemplateRequest,
    ) -> Result<ClassificationTemplateResponse, AppError> {
        // Build dynamic UPDATE query
        let mut updates = Vec::new();
        let mut values: Vec<Box<dyn std::any::Any + Send + Sync>> = Vec::new();

        if let Some(ref template_name) = request.template_name {
            updates.push("template_name = ?");
            values.push(Box::new(template_name.clone()));
        }

        if let Some(ref classification_values) = request.classification_values {
            let json = serde_json::to_value(classification_values)
                .map_err(|e| AppError::InternalError(format!("Failed to serialize: {}", e)))?;
            updates.push("classification_values = ?");
            values.push(Box::new(json));
        }

        if let Some(ref detection_rules) = request.detection_rules {
            let json = serde_json::to_value(detection_rules)
                .map_err(|e| AppError::InternalError(format!("Failed to serialize: {}", e)))?;
            updates.push("detection_rules = ?");
            values.push(Box::new(json));
        }

        if let Some(ref prompt_template) = request.prompt_template {
            updates.push("prompt_template = ?");
            values.push(Box::new(prompt_template.clone()));
        }

        if let Some(ref model_config) = request.model_config {
            let json = serde_json::to_value(model_config)
                .map_err(|e| AppError::InternalError(format!("Failed to serialize: {}", e)))?;
            updates.push("model_config = ?");
            values.push(Box::new(json));
        }

        if let Some(is_active) = request.is_active {
            updates.push("is_active = ?");
            values.push(Box::new(is_active));
        }

        if updates.is_empty() {
            return self.get_template(template_id).await;
        }

        updates.push("updated_at = ?");

        let sql = format!(
            "UPDATE classification_templates SET {} WHERE id = ?",
            updates.join(", ")
        );

        // Execute with simple approach - re-fetch after update
        let now = Utc::now();

        // Simple update - only handle the common cases
        if let Some(ref name) = request.template_name {
            sqlx::query("UPDATE classification_templates SET template_name = ?, updated_at = ? WHERE id = ?")
                .bind(name)
                .bind(&now)
                .bind(template_id)
                .execute(&self.db_pool)
                .await
                .map_err(|e| AppError::DatabaseError(e.to_string()))?;
        }

        if let Some(ref prompt) = request.prompt_template {
            sqlx::query("UPDATE classification_templates SET prompt_template = ?, updated_at = ? WHERE id = ?")
                .bind(prompt)
                .bind(&now)
                .bind(template_id)
                .execute(&self.db_pool)
                .await
                .map_err(|e| AppError::DatabaseError(e.to_string()))?;
        }

        if let Some(is_active) = request.is_active {
            sqlx::query("UPDATE classification_templates SET is_active = ?, updated_at = ? WHERE id = ?")
                .bind(is_active)
                .bind(&now)
                .bind(template_id)
                .execute(&self.db_pool)
                .await
                .map_err(|e| AppError::DatabaseError(e.to_string()))?;
        }

        if let Some(ref classification_values) = request.classification_values {
            let json = serde_json::to_value(classification_values)
                .map_err(|e| AppError::InternalError(format!("Failed to serialize: {}", e)))?;
            sqlx::query("UPDATE classification_templates SET classification_values = ?, updated_at = ? WHERE id = ?")
                .bind(&json)
                .bind(&now)
                .bind(template_id)
                .execute(&self.db_pool)
                .await
                .map_err(|e| AppError::DatabaseError(e.to_string()))?;
        }

        if let Some(ref detection_rules) = request.detection_rules {
            let json = serde_json::to_value(detection_rules)
                .map_err(|e| AppError::InternalError(format!("Failed to serialize: {}", e)))?;
            sqlx::query("UPDATE classification_templates SET detection_rules = ?, updated_at = ? WHERE id = ?")
                .bind(&json)
                .bind(&now)
                .bind(template_id)
                .execute(&self.db_pool)
                .await
                .map_err(|e| AppError::DatabaseError(e.to_string()))?;
        }

        if let Some(ref model_config) = request.model_config {
            let json = serde_json::to_value(model_config)
                .map_err(|e| AppError::InternalError(format!("Failed to serialize: {}", e)))?;
            sqlx::query("UPDATE classification_templates SET model_config = ?, updated_at = ? WHERE id = ?")
                .bind(&json)
                .bind(&now)
                .bind(template_id)
                .execute(&self.db_pool)
                .await
                .map_err(|e| AppError::DatabaseError(e.to_string()))?;
        }

        self.get_template(template_id).await
    }

    /// Delete a classification template.
    pub async fn delete_template(&self, template_id: &str) -> Result<(), AppError> {
        let result = sqlx::query("DELETE FROM classification_templates WHERE id = ?")
            .bind(template_id)
            .execute(&self.db_pool)
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        if result.rows_affected() == 0 {
            return Err(AppError::NotFound(format!("Classification template not found: {}", template_id)));
        }

        Ok(())
    }

    // =========================================================================
    // CLASSIFICATION LOGIC
    // =========================================================================

    /// Classify a node using detection rules first, then LLM fallback.
    /// This is Step 1 of the Two-Step Enrichment Process.
    pub async fn classify_node(
        &self,
        project_id: &str,
        input: &ClassificationInput,
    ) -> Result<ClassificationResult, AppError> {
        let start = Instant::now();

        // Get active classification template for this node type
        let template = self.get_active_template(project_id, &input.node_type).await?;

        let template = match template {
            Some(t) => t,
            None => {
                // No template found - return Unknown classification
                return Ok(ClassificationResult {
                    node_classification: "Unknown".to_string(),
                    confidence: 0.0,
                    detection_method: DetectionMethod::Rule,
                    matched_rule: None,
                    reason: Some("No classification template configured for this node type".to_string()),
                });
            }
        };

        // Step 1: Try detection rules first (heuristics)
        if let Some(ref detection_rules) = template.detection_rules {
            if let Some(result) = self.apply_detection_rules(detection_rules, input) {
                // Debug: Classified via rule
                return Ok(result);
            }
        }

        // Step 2: Fall back to LLM classification
        if let Some(ref llm_provider) = self.llm_provider {
            // Get project context for better classification
            let project_context = self.get_project_context(project_id).await?;

            // Build context and render prompt
            let context = ClassificationTemplateContext::from_input(
                input,
                &template.classification_values,
            );

            let prompt = self.render_classification_prompt(
                &template.prompt_template,
                &context,
                &project_context,
                &template.classification_values,
            )?;

            debug!("Classifying {} via LLM with {} classification values",
                input.qualified_name, template.classification_values.len());

            // Log LLM classification request
            log_step_start(project_id, "CLASSIFY_LLM", &format!(
                "Classification for {} ({})", input.qualified_name, input.node_type
            ));
            log_debug(project_id, "CLASSIFY_REQUEST", &format!(
                "Valid classifications: {:?}", template.classification_values
            ));
            log_data(project_id, "CLASSIFY_PROMPT", "prompt", &prompt);

            // Call LLM
            match self.classify_with_llm(llm_provider.as_ref(), &prompt, &template.classification_values).await {
                Ok(result) => {
                    let elapsed = start.elapsed();
                    // Log LLM classification response
                    log_info(project_id, "CLASSIFY_RESPONSE", &format!(
                        "Classification: {}, Confidence: {:.2}, Reason: {:?}",
                        result.node_classification, result.confidence, result.reason
                    ));
                    log_step_end(project_id, "CLASSIFY_LLM", &format!(
                        "Classification for {}", input.qualified_name
                    ), true);

                    info!("LLM classified {} as {} (conf: {:.2}) in {:?}",
                        input.qualified_name, result.node_classification, result.confidence, elapsed);
                    return Ok(result);
                }
                Err(e) => {
                    log_error(project_id, "CLASSIFY_LLM", &format!(
                        "LLM classification failed for {}: {}", input.qualified_name, e
                    ));
                    log_step_end(project_id, "CLASSIFY_LLM", &format!(
                        "Classification for {}", input.qualified_name
                    ), false);

                    warn!("LLM classification failed for {}: {}", input.qualified_name, e);
                    // Fall through to Unknown
                }
            }
        } else {
            debug!("No LLM provider configured, skipping LLM classification for {}", input.qualified_name);
        }

        // No detection rule matched and no LLM available - return Unknown
        let result = ClassificationResult {
            node_classification: "Unknown".to_string(),
            confidence: 0.0,
            detection_method: DetectionMethod::Default,
            matched_rule: None,
            reason: Some("No detection rule matched and no LLM available".to_string()),
        };

        let _elapsed = start.elapsed();
        Ok(result)
    }

    /// Render the classification prompt with project context.
    fn render_classification_prompt(
        &self,
        template: &str,
        context: &ClassificationTemplateContext,
        project_context: &ProjectContext,
        classification_values: &[String],
    ) -> Result<String, AppError> {
        let mut result = template.to_string();

        // Basic substitutions
        result = result.replace("{{node_type}}", &context.node_type);
        result = result.replace("{{qualified_name}}", &context.qualified_name);
        result = result.replace("{{name}}", &context.name);
        result = result.replace("{{file_path}}", &context.file_path);
        result = result.replace("{{source_code}}", &context.source_code);
        result = result.replace("{{annotations}}", &context.annotations);
        result = result.replace("{{extends}}", &context.extends);
        result = result.replace("{{implements}}", &context.implements);
        result = result.replace("{{package}}", &context.package);
        result = result.replace("{{classification_values}}", &classification_values.join(", "));

        // Project context substitutions
        let tech_stack_str = if project_context.tech_stack.is_empty() {
            "Not specified".to_string()
        } else {
            project_context.tech_stack.join(", ")
        };
        result = result.replace("{{tech_stack}}", &tech_stack_str);

        let domains_str = if project_context.business_domains.is_empty() {
            "Not specified".to_string()
        } else {
            project_context.business_domains.join(", ")
        };
        result = result.replace("{{business_domains}}", &domains_str);

        let overview_str = project_context.system_overview.clone().unwrap_or_else(|| "Not specified".to_string());
        result = result.replace("{{system_overview}}", &overview_str);

        Ok(result)
    }

    /// Classify a node using LLM.
    async fn classify_with_llm(
        &self,
        llm_provider: &dyn LLMProvider,
        prompt: &str,
        valid_classifications: &[String],
    ) -> Result<ClassificationResult, AppError> {
        // Build system prompt for classification
        let system_prompt = format!(
            r#"You are a code classification expert. Your task is to classify code elements into predefined categories.

IMPORTANT RULES:
1. You MUST respond with ONLY a valid JSON object, no markdown code blocks
2. The "classification" field MUST be one of these exact values: {}
3. The "confidence" must be a number between 0.0 and 1.0
4. The "reason" should explain why this classification was chosen

JSON Format:
{{"classification": "<one of the valid values>", "confidence": <0.0-1.0>, "reason": "<explanation>"}}

VALID CLASSIFICATION VALUES:
{}

If you cannot determine the classification with confidence, use the most generic category available.
"#,
            valid_classifications.join(", "),
            valid_classifications.iter().map(|c| format!("- {}", c)).collect::<Vec<_>>().join("\n")
        );

        // Configure LLM for classification (low temperature for consistency)
        let config = LLMConfig {
            temperature: Some(0.1),
            max_tokens: Some(256),
            ..Default::default()
        };

        // Call LLM
        let response = llm_provider.generate(prompt, Some(&system_prompt), Some(config)).await?;

        // Parse response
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

        let llm_response: LLMClassificationResponse = serde_json::from_str(json_str).map_err(|e| {
            AppError::InternalError(format!(
                "Failed to parse LLM classification response: {}. Response: {}",
                e,
                json_str.chars().take(500).collect::<String>()
            ))
        })?;

        // Validate classification is in the allowed list
        let classification = if valid_classifications.contains(&llm_response.classification) {
            llm_response.classification
        } else {
            // Try case-insensitive match
            valid_classifications
                .iter()
                .find(|c| c.eq_ignore_ascii_case(&llm_response.classification))
                .cloned()
                .unwrap_or_else(|| {
                    warn!("LLM returned invalid classification '{}', defaulting to Unknown",
                        llm_response.classification);
                    "Unknown".to_string()
                })
        };

        Ok(ClassificationResult {
            node_classification: classification,
            confidence: llm_response.confidence.clamp(0.0, 1.0),
            detection_method: DetectionMethod::Llm,
            matched_rule: None,
            reason: Some(llm_response.reason),
        })
    }

    /// Apply detection rules to classify a node.
    /// Returns the first matching rule's classification.
    fn apply_detection_rules(
        &self,
        rules: &[DetectionRule],
        input: &ClassificationInput,
    ) -> Option<ClassificationResult> {
        // Sort rules by confidence (higher first) - they should already be sorted
        // but we'll ensure the highest confidence match is returned
        let mut best_match: Option<ClassificationResult> = None;

        for rule in rules {
            if self.matches_detection_rule(&rule.conditions, input) {
                let result = ClassificationResult {
                    node_classification: rule.classification.clone(),
                    confidence: rule.confidence,
                    detection_method: DetectionMethod::Rule,
                    matched_rule: Some(format!("{} (conf: {:.2})", rule.classification, rule.confidence)),
                    reason: Some(self.describe_rule_match(&rule.conditions, input)),
                };

                // Keep the highest confidence match
                if best_match.as_ref().map(|b| b.confidence).unwrap_or(0.0) < rule.confidence {
                    best_match = Some(result);
                }
            }
        }

        best_match
    }

    /// Check if a detection rule's conditions match the input.
    fn matches_detection_rule(&self, conditions: &DetectionConditions, input: &ClassificationInput) -> bool {
        // All specified conditions must match (AND logic)

        // Check annotations
        if let Some(ref required_annotations) = conditions.annotations {
            if required_annotations.is_empty() {
                // Empty list means no annotation requirement
            } else {
                let has_match = required_annotations.iter().any(|ann| {
                    input.metadata.annotations.iter().any(|input_ann| {
                        input_ann.contains(ann) || input_ann == ann
                    })
                });
                if !has_match {
                    return false;
                }
            }
        }

        // Check name patterns
        if let Some(ref name_patterns) = conditions.name_patterns {
            if !name_patterns.is_empty() {
                let has_match = name_patterns.iter().any(|pattern| {
                    // Support both simple suffix matching and regex
                    if pattern.starts_with('^') || pattern.ends_with('$') || pattern.contains('*') {
                        // Regex pattern
                        let regex_pattern = pattern.replace("*", ".*");
                        Regex::new(&regex_pattern)
                            .map(|re| re.is_match(&input.name))
                            .unwrap_or(false)
                    } else {
                        // Simple contains/suffix match
                        input.name.contains(pattern) || input.name.ends_with(pattern)
                    }
                });
                if !has_match {
                    return false;
                }
            }
        }

        // Check extends classes
        if let Some(ref extends_classes) = conditions.extends_classes {
            if !extends_classes.is_empty() {
                if let Some(ref parent) = input.metadata.extends {
                    let has_match = extends_classes.iter().any(|c| parent.contains(c) || parent == c);
                    if !has_match {
                        return false;
                    }
                } else {
                    return false;
                }
            }
        }

        // Check implements interfaces
        if let Some(ref implements_interfaces) = conditions.implements_interfaces {
            if !implements_interfaces.is_empty() {
                let has_match = implements_interfaces.iter().any(|iface| {
                    input.metadata.implements.iter().any(|impl_iface| {
                        impl_iface.contains(iface) || impl_iface == iface
                    })
                });
                if !has_match {
                    return false;
                }
            }
        }

        // Check path patterns
        if let Some(ref path_patterns) = conditions.path_patterns {
            if !path_patterns.is_empty() {
                let has_match = path_patterns.iter().any(|pattern| {
                    let normalized_path = input.file_path.replace('\\', "/");
                    // Simple glob-like matching
                    if pattern.contains("**") {
                        // Double star matches any path segment
                        let regex_pattern = pattern
                            .replace("**", ".*")
                            .replace("*", "[^/]*");
                        Regex::new(&regex_pattern)
                            .map(|re| re.is_match(&normalized_path))
                            .unwrap_or(false)
                    } else if pattern.contains('*') {
                        let regex_pattern = pattern.replace("*", "[^/]*");
                        Regex::new(&regex_pattern)
                            .map(|re| re.is_match(&normalized_path))
                            .unwrap_or(false)
                    } else {
                        normalized_path.contains(pattern)
                    }
                });
                if !has_match {
                    return false;
                }
            }
        }

        // Check parameter count (for methods)
        if let Some(required_param_count) = conditions.parameter_count {
            if let Some(actual_count) = input.metadata.parameter_count {
                if actual_count != required_param_count {
                    return false;
                }
            }
        }

        // Check max lines
        if let Some(max_lines) = conditions.max_lines {
            if let Some(line_count) = input.metadata.line_count {
                if line_count > max_lines {
                    return false;
                }
            }
        }

        true
    }

    /// Describe why a rule matched for debugging/transparency.
    fn describe_rule_match(&self, conditions: &DetectionConditions, input: &ClassificationInput) -> String {
        let mut reasons = Vec::new();

        if let Some(ref annotations) = conditions.annotations {
            if !annotations.is_empty() {
                let matched: Vec<_> = annotations.iter()
                    .filter(|ann| input.metadata.annotations.iter().any(|a| a.contains(*ann)))
                    .collect();
                if !matched.is_empty() {
                    reasons.push(format!("annotations: {:?}", matched));
                }
            }
        }

        if let Some(ref patterns) = conditions.name_patterns {
            if !patterns.is_empty() {
                reasons.push(format!("name matches: {:?}", patterns));
            }
        }

        if let Some(ref extends) = conditions.extends_classes {
            if !extends.is_empty() {
                reasons.push(format!("extends: {:?}", extends));
            }
        }

        if let Some(ref implements) = conditions.implements_interfaces {
            if !implements.is_empty() {
                reasons.push(format!("implements: {:?}", implements));
            }
        }

        if reasons.is_empty() {
            "Matched default rule".to_string()
        } else {
            format!("Matched: {}", reasons.join(", "))
        }
    }

    /// Test classification on a sample input.
    pub async fn test_classification(
        &self,
        project_id: &str,
        request: TestClassificationRequest,
    ) -> Result<TestClassificationResponse, AppError> {
        let start = Instant::now();

        // Get template to use
        let template = if let Some(ref template_id) = request.template_id {
            self.get_template(template_id).await?
        } else {
            self.get_active_template(project_id, &request.input.node_type)
                .await?
                .ok_or_else(|| AppError::NotFound(
                    format!("No active classification template for node type: {}", request.input.node_type)
                ))?
        };

        // Classify
        let result = self.classify_node(project_id, &request.input).await?;

        // Render prompt for debugging (with project context)
        let context = ClassificationTemplateContext::from_input(
            &request.input,
            &template.classification_values,
        );
        let project_context = self.get_project_context(project_id).await?;
        let rendered_prompt = self.render_classification_prompt(
            &template.prompt_template,
            &context,
            &project_context,
            &template.classification_values,
        )?;

        let elapsed = start.elapsed();

        Ok(TestClassificationResponse {
            result,
            template_id: template.id,
            template_name: template.template_name,
            rendered_prompt: Some(rendered_prompt),
            processing_time_ms: elapsed.as_millis() as u64,
        })
    }

    // =========================================================================
    // BATCH CLASSIFICATION
    // =========================================================================

    /// Classify multiple nodes in batch.
    /// Returns a map of qualified_name -> ClassificationResult.
    pub async fn classify_nodes_batch(
        &self,
        project_id: &str,
        inputs: Vec<ClassificationInput>,
    ) -> Result<std::collections::HashMap<String, ClassificationResult>, AppError> {
        let mut results = std::collections::HashMap::new();

        for input in inputs {
            let result = self.classify_node(project_id, &input).await?;
            results.insert(input.qualified_name.clone(), result);
        }

        Ok(results)
    }
}

// ============================================================================
// TESTS
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_input() -> ClassificationInput {
        ClassificationInput {
            node_type: "Class".to_string(),
            qualified_name: "com.example.UserEntity".to_string(),
            name: "UserEntity".to_string(),
            file_path: "src/main/java/com/example/UserEntity.java".to_string(),
            source_code: "@Entity\n@Table(name=\"users\")\npublic class UserEntity {}".to_string(),
            metadata: ClassificationMetadata {
                annotations: vec!["@Entity".to_string(), "@Table".to_string()],
                modifiers: vec!["public".to_string()],
                extends: None,
                implements: vec!["Serializable".to_string()],
                package: Some("com.example".to_string()),
                parameter_count: None,
                return_type: None,
                line_count: Some(50),
            },
        }
    }

    /// Standalone function for testing detection rule matching without requiring service instance.
    /// This duplicates the logic from ClassificationService::matches_detection_rule for testing purposes.
    fn matches_detection_rule_test(conditions: &DetectionConditions, input: &ClassificationInput) -> bool {
        // Check annotations
        if let Some(ref required_annotations) = conditions.annotations {
            if !required_annotations.is_empty() {
                let has_match = required_annotations.iter().any(|ann| {
                    input.metadata.annotations.iter().any(|input_ann| {
                        input_ann.contains(ann) || input_ann == ann
                    })
                });
                if !has_match {
                    return false;
                }
            }
        }

        // Check name patterns
        if let Some(ref name_patterns) = conditions.name_patterns {
            if !name_patterns.is_empty() {
                let has_match = name_patterns.iter().any(|pattern| {
                    if pattern.starts_with('^') || pattern.ends_with('$') || pattern.contains('*') {
                        let regex_pattern = pattern.replace("*", ".*");
                        Regex::new(&regex_pattern)
                            .map(|re| re.is_match(&input.name))
                            .unwrap_or(false)
                    } else {
                        input.name.contains(pattern) || input.name.ends_with(pattern)
                    }
                });
                if !has_match {
                    return false;
                }
            }
        }

        // Check extends classes
        if let Some(ref extends_classes) = conditions.extends_classes {
            if !extends_classes.is_empty() {
                if let Some(ref parent) = input.metadata.extends {
                    let has_match = extends_classes.iter().any(|c| parent.contains(c) || parent == c);
                    if !has_match {
                        return false;
                    }
                } else {
                    return false;
                }
            }
        }

        // Check implements interfaces
        if let Some(ref implements_interfaces) = conditions.implements_interfaces {
            if !implements_interfaces.is_empty() {
                let has_match = implements_interfaces.iter().any(|iface| {
                    input.metadata.implements.iter().any(|impl_iface| {
                        impl_iface.contains(iface) || impl_iface == iface
                    })
                });
                if !has_match {
                    return false;
                }
            }
        }

        // Check path patterns
        if let Some(ref path_patterns) = conditions.path_patterns {
            if !path_patterns.is_empty() {
                let has_match = path_patterns.iter().any(|pattern| {
                    let normalized_path = input.file_path.replace('\\', "/");
                    if pattern.contains("**") {
                        let regex_pattern = pattern
                            .replace("**", ".*")
                            .replace("*", "[^/]*");
                        Regex::new(&regex_pattern)
                            .map(|re| re.is_match(&normalized_path))
                            .unwrap_or(false)
                    } else if pattern.contains('*') {
                        let regex_pattern = pattern.replace("*", "[^/]*");
                        Regex::new(&regex_pattern)
                            .map(|re| re.is_match(&normalized_path))
                            .unwrap_or(false)
                    } else {
                        normalized_path.contains(pattern)
                    }
                });
                if !has_match {
                    return false;
                }
            }
        }

        // Check parameter count (for methods)
        if let Some(required_param_count) = conditions.parameter_count {
            if let Some(actual_count) = input.metadata.parameter_count {
                if actual_count != required_param_count {
                    return false;
                }
            }
        }

        // Check max lines
        if let Some(max_lines) = conditions.max_lines {
            if let Some(line_count) = input.metadata.line_count {
                if line_count > max_lines {
                    return false;
                }
            }
        }

        true
    }

    #[test]
    fn test_annotation_matching() {
        let conditions = DetectionConditions {
            annotations: Some(vec!["@Entity".to_string()]),
            name_patterns: None,
            extends_classes: None,
            implements_interfaces: None,
            path_patterns: None,
            parameter_count: None,
            max_lines: None,
            return_type_not_void: None,
        };

        let input = create_test_input();
        assert!(matches_detection_rule_test(&conditions, &input));
    }

    #[test]
    fn test_name_pattern_matching() {
        let conditions = DetectionConditions {
            annotations: None,
            name_patterns: Some(vec!["Entity".to_string()]),
            extends_classes: None,
            implements_interfaces: None,
            path_patterns: None,
            parameter_count: None,
            max_lines: None,
            return_type_not_void: None,
        };

        let input = create_test_input();
        assert!(matches_detection_rule_test(&conditions, &input));
    }

    #[test]
    fn test_implements_matching() {
        let conditions = DetectionConditions {
            annotations: None,
            name_patterns: None,
            extends_classes: None,
            implements_interfaces: Some(vec!["Serializable".to_string()]),
            path_patterns: None,
            parameter_count: None,
            max_lines: None,
            return_type_not_void: None,
        };

        let input = create_test_input();
        assert!(matches_detection_rule_test(&conditions, &input));
    }

    #[test]
    fn test_combined_conditions() {
        // All conditions must match
        let conditions = DetectionConditions {
            annotations: Some(vec!["@Entity".to_string()]),
            name_patterns: Some(vec!["Entity".to_string()]),
            extends_classes: None,
            implements_interfaces: Some(vec!["Serializable".to_string()]),
            path_patterns: None,
            parameter_count: None,
            max_lines: None,
            return_type_not_void: None,
        };

        let input = create_test_input();
        assert!(matches_detection_rule_test(&conditions, &input));
    }

    #[test]
    fn test_no_match_wrong_annotation() {
        let conditions = DetectionConditions {
            annotations: Some(vec!["@Controller".to_string()]), // UserEntity doesn't have this
            name_patterns: None,
            extends_classes: None,
            implements_interfaces: None,
            path_patterns: None,
            parameter_count: None,
            max_lines: None,
            return_type_not_void: None,
        };

        let input = create_test_input();
        assert!(!matches_detection_rule_test(&conditions, &input));
    }
}
