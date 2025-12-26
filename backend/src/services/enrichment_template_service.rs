//! Enrichment Template service (P5-029)
//!
//! This module provides CRUD operations for enrichment prompt templates.
//!
//! # Features
//!
//! - Create custom enrichment templates per project
//! - Get active template for entity type (Class/Method/Module)
//! - List default and project templates
//! - Create templates from defaults
//! - Template rendering with Handlebars
//! - Output validation based on field definitions

use sqlx::MySqlPool;
use uuid::Uuid;

use crate::error::AppError;
use crate::models::{
    CreateEnrichmentTemplateRequest, CreateFromDefaultRequest, DefaultEnrichmentTemplateResponse,
    DefaultEnrichmentTemplateRow, EnrichmentEntityType, EnrichmentTemplateInfo,
    EnrichmentTemplateResponse, EnrichmentTemplateRow, ListTemplatesQuery,
    TemplateRenderContext, UpdateEnrichmentTemplateRequest,
};
use super::project_logger::{log_info, log_debug};

/// Enrichment Template management service.
///
/// Provides CRUD operations for enrichment templates with MySQL persistence.
#[derive(Clone)]
pub struct EnrichmentTemplateService {
    db_pool: MySqlPool,
}

impl EnrichmentTemplateService {
    /// Create a new EnrichmentTemplateService.
    pub fn new(db_pool: MySqlPool) -> Self {
        Self { db_pool }
    }

    // =========================================================================
    // DEFAULT TEMPLATES - System-wide templates
    // =========================================================================

    /// List all default enrichment templates.
    pub async fn list_default_templates(
        &self,
    ) -> Result<Vec<DefaultEnrichmentTemplateResponse>, AppError> {
        let rows = sqlx::query_as::<_, DefaultEnrichmentTemplateRow>(
            "SELECT * FROM default_enrichment_templates ORDER BY display_order",
        )
        .fetch_all(&self.db_pool)
        .await
        .map_err(|e| AppError::Database(format!("Failed to list default templates: {}", e)))?;

        rows.into_iter()
            .map(|row| {
                DefaultEnrichmentTemplateResponse::try_from(row)
                    .map_err(|e| AppError::InternalError(format!("Failed to parse template: {}", e)))
            })
            .collect()
    }

    /// Get a default template by ID.
    pub async fn get_default_template(
        &self,
        template_id: &str,
    ) -> Result<DefaultEnrichmentTemplateResponse, AppError> {
        let row = sqlx::query_as::<_, DefaultEnrichmentTemplateRow>(
            "SELECT * FROM default_enrichment_templates WHERE id = ?",
        )
        .bind(template_id)
        .fetch_optional(&self.db_pool)
        .await
        .map_err(|e| AppError::Database(format!("Failed to fetch default template: {}", e)))?;

        match row {
            Some(r) => DefaultEnrichmentTemplateResponse::try_from(r)
                .map_err(|e| AppError::InternalError(format!("Failed to parse template: {}", e))),
            None => Err(AppError::NotFound(format!(
                "Default template {} not found",
                template_id
            ))),
        }
    }

    /// Get default template for entity type.
    pub async fn get_default_template_for_entity(
        &self,
        entity_type: EnrichmentEntityType,
    ) -> Result<DefaultEnrichmentTemplateResponse, AppError> {
        let entity_type_str = entity_type.to_string();
        let row = sqlx::query_as::<_, DefaultEnrichmentTemplateRow>(
            "SELECT * FROM default_enrichment_templates WHERE entity_type = ?",
        )
        .bind(&entity_type_str)
        .fetch_optional(&self.db_pool)
        .await
        .map_err(|e| AppError::Database(format!("Failed to fetch default template: {}", e)))?;

        match row {
            Some(r) => DefaultEnrichmentTemplateResponse::try_from(r)
                .map_err(|e| AppError::InternalError(format!("Failed to parse template: {}", e))),
            None => Err(AppError::NotFound(format!(
                "Default template for {} not found",
                entity_type
            ))),
        }
    }

    // =========================================================================
    // PROJECT TEMPLATES - Per-project custom templates
    // =========================================================================

    /// Get active template for a project and entity type.
    ///
    /// Returns the project's custom template if one exists and is active,
    /// otherwise falls back to the default template.
    pub async fn get_active_template(
        &self,
        project_id: &str,
        entity_type: EnrichmentEntityType,
    ) -> Result<EnrichmentTemplateResponse, AppError> {
        let entity_type_str = entity_type.to_string();

        // Try to get project-specific active template
        let row = sqlx::query_as::<_, EnrichmentTemplateRow>(
            r#"
            SELECT * FROM enrichment_templates
            WHERE project_id = ? AND entity_type = ? AND is_active = TRUE
            ORDER BY updated_at DESC
            LIMIT 1
            "#,
        )
        .bind(project_id)
        .bind(&entity_type_str)
        .fetch_optional(&self.db_pool)
        .await
        .map_err(|e| AppError::Database(format!("Failed to fetch template: {}", e)))?;

        match row {
            Some(r) => EnrichmentTemplateResponse::try_from(r)
                .map_err(|e| AppError::InternalError(format!("Failed to parse template: {}", e))),
            None => {
                // Fall back to default template
                let default = self.get_default_template_for_entity(entity_type).await?;
                Ok(self.convert_default_to_response(project_id, default))
            }
        }
    }

    /// Get a specific template by ID.
    pub async fn get_template_by_id(
        &self,
        project_id: &str,
        template_id: &str,
    ) -> Result<EnrichmentTemplateResponse, AppError> {
        let row = sqlx::query_as::<_, EnrichmentTemplateRow>(
            "SELECT * FROM enrichment_templates WHERE id = ? AND project_id = ?",
        )
        .bind(template_id)
        .bind(project_id)
        .fetch_optional(&self.db_pool)
        .await
        .map_err(|e| AppError::Database(format!("Failed to fetch template: {}", e)))?;

        match row {
            Some(r) => EnrichmentTemplateResponse::try_from(r)
                .map_err(|e| AppError::InternalError(format!("Failed to parse template: {}", e))),
            None => Err(AppError::NotFound(format!(
                "Template {} not found",
                template_id
            ))),
        }
    }

    /// List all templates for a project.
    pub async fn list_templates(
        &self,
        project_id: &str,
        query: ListTemplatesQuery,
    ) -> Result<Vec<EnrichmentTemplateInfo>, AppError> {
        let mut sql = String::from(
            "SELECT * FROM enrichment_templates WHERE project_id = ?",
        );

        if let Some(ref entity_type) = query.entity_type {
            sql.push_str(&format!(" AND entity_type = '{}'", entity_type));
        }

        if let Some(is_active) = query.is_active {
            sql.push_str(&format!(" AND is_active = {}", is_active));
        }

        sql.push_str(" ORDER BY entity_type, updated_at DESC");

        let rows = sqlx::query_as::<_, EnrichmentTemplateRow>(&sql)
            .bind(project_id)
            .fetch_all(&self.db_pool)
            .await
            .map_err(|e| AppError::Database(format!("Failed to list templates: {}", e)))?;

        rows.into_iter()
            .map(|row| {
                EnrichmentTemplateInfo::try_from(row)
                    .map_err(|e| AppError::InternalError(format!("Failed to parse template: {}", e)))
            })
            .collect()
    }

    /// Create a new enrichment template.
    /// P9-031: Now supports multiple active templates per entity type with conditions.
    pub async fn create_template(
        &self,
        project_id: &str,
        request: CreateEnrichmentTemplateRequest,
    ) -> Result<EnrichmentTemplateResponse, AppError> {
        // Validate request
        self.validate_template_request(&request)?;

        // P9-031: Removed deactivate_templates_for_entity - now supports multiple active templates
        // Templates are selected based on match_condition and priority

        // Generate template ID
        let template_id = Uuid::new_v4().to_string();
        let entity_type_str = request.entity_type.to_string();

        // Serialize JSON fields
        let required_fields_json = serde_json::to_value(&request.required_fields)
            .map_err(|e| AppError::BadRequest(format!("Invalid required_fields: {}", e)))?;
        let custom_fields_json = request
            .custom_fields
            .as_ref()
            .map(|f| serde_json::to_value(f))
            .transpose()
            .map_err(|e| AppError::BadRequest(format!("Invalid custom_fields: {}", e)))?;
        let validation_rules_json = request
            .validation_rules
            .as_ref()
            .map(|r| serde_json::to_value(r))
            .transpose()
            .map_err(|e| AppError::BadRequest(format!("Invalid validation_rules: {}", e)))?;
        // P9-030: Serialize output_fields and edge_rules as JSON values (for JSON column type)
        let output_fields_json = request
            .output_fields
            .as_ref()
            .map(|f| serde_json::to_value(f))
            .transpose()
            .map_err(|e| AppError::BadRequest(format!("Invalid output_fields: {}", e)))?;
        let edge_rules_json = request
            .edge_rules
            .as_ref()
            .map(|r| serde_json::to_value(r))
            .transpose()
            .map_err(|e| AppError::BadRequest(format!("Invalid edge_rules: {}", e)))?;
        // P9-031: Serialize match_condition
        let match_condition_json = request
            .match_condition
            .as_ref()
            .map(|c| serde_json::to_value(c))
            .transpose()
            .map_err(|e| AppError::BadRequest(format!("Invalid match_condition: {}", e)))?;
        // P9-040: Serialize node_classifications
        let node_classifications_json = request
            .node_classifications
            .as_ref()
            .map(|c| serde_json::to_value(c))
            .transpose()
            .map_err(|e| AppError::BadRequest(format!("Invalid node_classifications: {}", e)))?;

        // Insert template
        sqlx::query(
            r#"
            INSERT INTO enrichment_templates
            (id, project_id, entity_type, template_name, template_version,
             system_prompt, prompt_template, required_fields, custom_fields,
             validation_rules, output_fields, edge_rules, is_active, is_system,
             priority, match_condition, description, node_classifications, override_existing)
            VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, FALSE, ?, ?, ?, ?, ?)
            "#,
        )
        .bind(&template_id)
        .bind(project_id)
        .bind(&entity_type_str)
        .bind(&request.template_name)
        .bind(&request.template_version)
        .bind(&request.system_prompt)
        .bind(&request.prompt_template)
        .bind(&required_fields_json)
        .bind(&custom_fields_json)
        .bind(&validation_rules_json)
        .bind(&output_fields_json)
        .bind(&edge_rules_json)
        .bind(request.is_active)
        .bind(request.priority)
        .bind(&match_condition_json)
        .bind(&request.description)
        .bind(&node_classifications_json)
        .bind(request.override_existing)
        .execute(&self.db_pool)
        .await
        .map_err(|e| AppError::Database(format!("Failed to create template: {}", e)))?;

        // Return created template
        self.get_template_by_id(project_id, &template_id).await
    }

    /// Update an existing template.
    pub async fn update_template(
        &self,
        project_id: &str,
        template_id: &str,
        request: UpdateEnrichmentTemplateRequest,
    ) -> Result<EnrichmentTemplateResponse, AppError> {
        // Verify template exists
        let existing = self.get_template_by_id(project_id, template_id).await?;

        // Don't allow updating system templates
        if existing.is_system {
            return Err(AppError::BadRequest(
                "Cannot modify system templates. Create a custom template instead.".to_string(),
            ));
        }

        // Build UPDATE query dynamically based on provided fields
        let mut updates = Vec::new();

        if request.template_name.is_some() {
            updates.push("template_name = ?");
        }
        if request.template_version.is_some() {
            updates.push("template_version = ?");
        }
        if request.system_prompt.is_some() {
            updates.push("system_prompt = ?");
        }
        if request.prompt_template.is_some() {
            updates.push("prompt_template = ?");
        }
        if request.required_fields.is_some() {
            updates.push("required_fields = ?");
        }
        if request.custom_fields.is_some() {
            updates.push("custom_fields = ?");
        }
        if request.validation_rules.is_some() {
            updates.push("validation_rules = ?");
        }
        // P9-030: Handle output_fields and edge_rules
        if request.output_fields.is_some() {
            updates.push("output_fields = ?");
        }
        if request.edge_rules.is_some() {
            updates.push("edge_rules = ?");
        }
        // P9-031: Handle priority, match_condition, description, is_active
        if request.priority.is_some() {
            updates.push("priority = ?");
        }
        if request.match_condition.is_some() {
            updates.push("match_condition = ?");
        }
        if request.description.is_some() {
            updates.push("description = ?");
        }
        if request.is_active.is_some() {
            updates.push("is_active = ?");
        }
        // P9-040: Handle node_classifications
        if request.node_classifications.is_some() {
            updates.push("node_classifications = ?");
        }
        // Handle override_existing
        if request.override_existing.is_some() {
            updates.push("override_existing = ?");
        }

        if updates.is_empty() {
            return Ok(existing);
        }

        updates.push("updated_at = NOW()");

        let sql = format!(
            "UPDATE enrichment_templates SET {} WHERE id = ? AND project_id = ?",
            updates.join(", ")
        );

        // Build and execute query with dynamic bindings
        let mut query = sqlx::query(&sql);

        if let Some(ref name) = request.template_name {
            query = query.bind(name);
        }
        if let Some(ref version) = request.template_version {
            query = query.bind(version);
        }
        if let Some(ref prompt) = request.system_prompt {
            query = query.bind(prompt);
        }
        if let Some(ref prompt) = request.prompt_template {
            query = query.bind(prompt);
        }
        if let Some(ref fields) = request.required_fields {
            let json = serde_json::to_value(fields)
                .map_err(|e| AppError::BadRequest(format!("Invalid required_fields: {}", e)))?;
            query = query.bind(json);
        }
        if let Some(ref fields) = request.custom_fields {
            let json = serde_json::to_value(fields)
                .map_err(|e| AppError::BadRequest(format!("Invalid custom_fields: {}", e)))?;
            query = query.bind(json);
        }
        if let Some(ref rules) = request.validation_rules {
            let json = serde_json::to_value(rules)
                .map_err(|e| AppError::BadRequest(format!("Invalid validation_rules: {}", e)))?;
            query = query.bind(json);
        }
        // P9-030: Bind output_fields and edge_rules as JSON values (for JSON column type)
        if let Some(ref fields) = request.output_fields {
            let json = serde_json::to_value(fields)
                .map_err(|e| AppError::BadRequest(format!("Invalid output_fields: {}", e)))?;
            query = query.bind(json);
        }
        if let Some(ref rules) = request.edge_rules {
            let json = serde_json::to_value(rules)
                .map_err(|e| AppError::BadRequest(format!("Invalid edge_rules: {}", e)))?;
            query = query.bind(json);
        }
        // P9-031: Bind priority, match_condition, description, is_active
        if let Some(priority) = request.priority {
            query = query.bind(priority);
        }
        if let Some(ref condition) = request.match_condition {
            let json = serde_json::to_value(condition)
                .map_err(|e| AppError::BadRequest(format!("Invalid match_condition: {}", e)))?;
            query = query.bind(json);
        }
        if let Some(ref desc) = request.description {
            query = query.bind(desc);
        }
        if let Some(is_active) = request.is_active {
            query = query.bind(is_active);
        }
        // P9-040: Bind node_classifications
        if let Some(ref classifications) = request.node_classifications {
            let json = serde_json::to_value(classifications)
                .map_err(|e| AppError::BadRequest(format!("Invalid node_classifications: {}", e)))?;
            query = query.bind(json);
        }
        // Bind override_existing
        if let Some(override_existing) = request.override_existing {
            query = query.bind(override_existing);
        }

        query = query.bind(template_id).bind(project_id);

        query
            .execute(&self.db_pool)
            .await
            .map_err(|e| AppError::Database(format!("Failed to update template: {}", e)))?;

        self.get_template_by_id(project_id, template_id).await
    }

    /// Delete a template.
    pub async fn delete_template(
        &self,
        project_id: &str,
        template_id: &str,
    ) -> Result<(), AppError> {
        // Check template exists and is not a system template
        let existing = self.get_template_by_id(project_id, template_id).await?;

        if existing.is_system {
            return Err(AppError::BadRequest(
                "Cannot delete system templates.".to_string(),
            ));
        }

        let result = sqlx::query(
            "DELETE FROM enrichment_templates WHERE id = ? AND project_id = ?",
        )
        .bind(template_id)
        .bind(project_id)
        .execute(&self.db_pool)
        .await
        .map_err(|e| AppError::Database(format!("Failed to delete template: {}", e)))?;

        if result.rows_affected() == 0 {
            return Err(AppError::NotFound(format!(
                "Template {} not found",
                template_id
            )));
        }

        Ok(())
    }

    /// Activate a template.
    /// P9-031: No longer deactivates others - multiple templates can be active per entity type.
    pub async fn activate_template(
        &self,
        project_id: &str,
        template_id: &str,
    ) -> Result<EnrichmentTemplateResponse, AppError> {
        // Verify template exists
        let _template = self.get_template_by_id(project_id, template_id).await?;

        // Activate this template
        sqlx::query(
            "UPDATE enrichment_templates SET is_active = TRUE, updated_at = NOW() WHERE id = ? AND project_id = ?",
        )
        .bind(template_id)
        .bind(project_id)
        .execute(&self.db_pool)
        .await
        .map_err(|e| AppError::Database(format!("Failed to activate template: {}", e)))?;

        self.get_template_by_id(project_id, template_id).await
    }

    /// Deactivate a template.
    /// P9-031: New method to deactivate a single template.
    pub async fn deactivate_template(
        &self,
        project_id: &str,
        template_id: &str,
    ) -> Result<EnrichmentTemplateResponse, AppError> {
        // Verify template exists
        let _template = self.get_template_by_id(project_id, template_id).await?;

        // Deactivate this template
        sqlx::query(
            "UPDATE enrichment_templates SET is_active = FALSE, updated_at = NOW() WHERE id = ? AND project_id = ?",
        )
        .bind(template_id)
        .bind(project_id)
        .execute(&self.db_pool)
        .await
        .map_err(|e| AppError::Database(format!("Failed to deactivate template: {}", e)))?;

        self.get_template_by_id(project_id, template_id).await
    }

    /// Get all active templates for an entity type, ordered by priority.
    /// P9-031: Returns multiple templates that can match an entity.
    pub async fn get_active_templates_for_entity(
        &self,
        project_id: &str,
        entity_type: EnrichmentEntityType,
    ) -> Result<Vec<EnrichmentTemplateResponse>, AppError> {
        let entity_type_str = entity_type.to_string();

        let rows = sqlx::query_as::<_, EnrichmentTemplateRow>(
            r#"
            SELECT * FROM enrichment_templates
            WHERE project_id = ? AND entity_type = ? AND is_active = TRUE
            ORDER BY priority DESC, created_at ASC
            "#,
        )
        .bind(project_id)
        .bind(&entity_type_str)
        .fetch_all(&self.db_pool)
        .await
        .map_err(|e| AppError::Database(format!("Failed to fetch templates: {}", e)))?;

        rows.into_iter()
            .map(|row| {
                EnrichmentTemplateResponse::try_from(row)
                    .map_err(|e| AppError::InternalError(format!("Failed to parse template: {}", e)))
            })
            .collect()
    }

    /// P9-040: Get template for a specific entity type and node classification.
    ///
    /// This is the core method for Two-Step Enrichment: given a node's type and
    /// its classification (from Step 1), find the appropriate template for Step 2.
    ///
    /// Selection priority:
    /// 1. Project template with matching node_classification (highest priority first)
    /// 2. Project template for entity type without classification (fallback)
    /// 3. Default template with matching node_classification
    /// 4. Default template for entity type
    pub async fn get_template_for_classification(
        &self,
        project_id: &str,
        entity_type: EnrichmentEntityType,
        node_classification: &str,
    ) -> Result<EnrichmentTemplateResponse, AppError> {
        let entity_type_str = entity_type.to_string();

        log_debug(project_id, "TEMPLATE_LOOKUP", &format!(
            "Searching template for entity_type={}, classification='{}'",
            entity_type_str, node_classification
        ));

        // Step 1: Try to find a project template with matching node_classification
        // Using JSON_CONTAINS to check if node_classifications array contains the value
        let rows = sqlx::query_as::<_, EnrichmentTemplateRow>(
            r#"
            SELECT * FROM enrichment_templates
            WHERE project_id = ?
              AND entity_type = ?
              AND is_active = TRUE
              AND node_classifications IS NOT NULL
              AND JSON_CONTAINS(node_classifications, ?)
            ORDER BY priority DESC, created_at ASC
            LIMIT 1
            "#,
        )
        .bind(project_id)
        .bind(&entity_type_str)
        .bind(serde_json::json!(node_classification))
        .fetch_optional(&self.db_pool)
        .await
        .map_err(|e| AppError::Database(format!("Failed to fetch template: {}", e)))?;

        if let Some(row) = rows {
            log_info(project_id, "TEMPLATE_LOOKUP", &format!(
                "FOUND: Project template with classification='{}' → template_name='{}' (id={})",
                node_classification, row.template_name, row.id
            ));
            return EnrichmentTemplateResponse::try_from(row)
                .map_err(|e| AppError::InternalError(format!("Failed to parse template: {}", e)));
        }

        log_debug(project_id, "TEMPLATE_LOOKUP", &format!(
            "No project template with classification='{}', trying project fallback...",
            node_classification
        ));

        // Step 2: Try to find a project template without classification (general fallback)
        let rows = sqlx::query_as::<_, EnrichmentTemplateRow>(
            r#"
            SELECT * FROM enrichment_templates
            WHERE project_id = ?
              AND entity_type = ?
              AND is_active = TRUE
              AND (node_classifications IS NULL OR JSON_LENGTH(node_classifications) = 0)
            ORDER BY priority DESC, created_at ASC
            LIMIT 1
            "#,
        )
        .bind(project_id)
        .bind(&entity_type_str)
        .fetch_optional(&self.db_pool)
        .await
        .map_err(|e| AppError::Database(format!("Failed to fetch template: {}", e)))?;

        if let Some(row) = rows {
            log_info(project_id, "TEMPLATE_LOOKUP", &format!(
                "FOUND: Project fallback template (no classification) → template_name='{}' (id={})",
                row.template_name, row.id
            ));
            return EnrichmentTemplateResponse::try_from(row)
                .map_err(|e| AppError::InternalError(format!("Failed to parse template: {}", e)));
        }

        log_debug(project_id, "TEMPLATE_LOOKUP",
            "No project template found, trying default templates..."
        );

        // Step 3: Try default template with matching node_classification
        let default_row = sqlx::query_as::<_, DefaultEnrichmentTemplateRow>(
            r#"
            SELECT * FROM default_enrichment_templates
            WHERE entity_type = ?
              AND node_classifications IS NOT NULL
              AND JSON_CONTAINS(node_classifications, ?)
            ORDER BY display_order ASC
            LIMIT 1
            "#,
        )
        .bind(&entity_type_str)
        .bind(serde_json::json!(node_classification))
        .fetch_optional(&self.db_pool)
        .await
        .map_err(|e| AppError::Database(format!("Failed to fetch default template: {}", e)))?;

        if let Some(row) = default_row {
            log_info(project_id, "TEMPLATE_LOOKUP", &format!(
                "FOUND: Default template with classification='{}' → template_name='{}' (id={})",
                node_classification, row.template_name, row.id
            ));
            let default = DefaultEnrichmentTemplateResponse::try_from(row)
                .map_err(|e| AppError::InternalError(format!("Failed to parse template: {}", e)))?;
            return Ok(self.convert_default_to_response(project_id, default));
        }

        log_debug(project_id, "TEMPLATE_LOOKUP", &format!(
            "No default template with classification='{}', using entity fallback for {}",
            node_classification, entity_type_str
        ));

        // Step 4: Fall back to default template for entity type
        let default = self.get_default_template_for_entity(entity_type).await?;
        log_info(project_id, "TEMPLATE_LOOKUP", &format!(
            "FOUND: Default fallback template for entity_type={} → template_name='{}' (id={})",
            entity_type_str, default.template_name, default.id
        ));
        Ok(self.convert_default_to_response(project_id, default))
    }

    /// P9-040: Get all templates that match a specific node classification.
    ///
    /// Returns all active templates (project + default) that have the specified
    /// classification in their node_classifications array.
    pub async fn get_templates_by_classification(
        &self,
        project_id: &str,
        node_classification: &str,
    ) -> Result<Vec<EnrichmentTemplateResponse>, AppError> {
        // Get project templates with matching classification
        let project_rows = sqlx::query_as::<_, EnrichmentTemplateRow>(
            r#"
            SELECT * FROM enrichment_templates
            WHERE project_id = ?
              AND is_active = TRUE
              AND node_classifications IS NOT NULL
              AND JSON_CONTAINS(node_classifications, ?)
            ORDER BY entity_type, priority DESC
            "#,
        )
        .bind(project_id)
        .bind(serde_json::json!(node_classification))
        .fetch_all(&self.db_pool)
        .await
        .map_err(|e| AppError::Database(format!("Failed to fetch templates: {}", e)))?;

        let mut templates: Vec<EnrichmentTemplateResponse> = project_rows
            .into_iter()
            .map(|row| {
                EnrichmentTemplateResponse::try_from(row)
                    .map_err(|e| AppError::InternalError(format!("Failed to parse template: {}", e)))
            })
            .collect::<Result<Vec<_>, _>>()?;

        // Get default templates with matching classification
        let default_rows = sqlx::query_as::<_, DefaultEnrichmentTemplateRow>(
            r#"
            SELECT * FROM default_enrichment_templates
            WHERE node_classifications IS NOT NULL
              AND JSON_CONTAINS(node_classifications, ?)
            ORDER BY entity_type, display_order ASC
            "#,
        )
        .bind(serde_json::json!(node_classification))
        .fetch_all(&self.db_pool)
        .await
        .map_err(|e| AppError::Database(format!("Failed to fetch default templates: {}", e)))?;

        for row in default_rows {
            let default = DefaultEnrichmentTemplateResponse::try_from(row)
                .map_err(|e| AppError::InternalError(format!("Failed to parse template: {}", e)))?;
            templates.push(self.convert_default_to_response(project_id, default));
        }

        Ok(templates)
    }

    /// P9-040: List all unique node classifications used across templates.
    ///
    /// Useful for UI dropdowns and rule configuration.
    pub async fn list_available_classifications(
        &self,
        project_id: &str,
    ) -> Result<Vec<String>, AppError> {
        // This is a bit complex because we need to extract values from JSON arrays
        // We'll fetch all templates and extract classifications in Rust

        let mut classifications = std::collections::HashSet::new();

        // Get from project templates
        let project_rows = sqlx::query_as::<_, EnrichmentTemplateRow>(
            r#"
            SELECT * FROM enrichment_templates
            WHERE project_id = ? AND node_classifications IS NOT NULL
            "#,
        )
        .bind(project_id)
        .fetch_all(&self.db_pool)
        .await
        .map_err(|e| AppError::Database(format!("Failed to fetch templates: {}", e)))?;

        for row in project_rows {
            if let Some(ref json) = row.node_classifications {
                if let Ok(values) = serde_json::from_value::<Vec<String>>(json.clone()) {
                    for v in values {
                        classifications.insert(v);
                    }
                }
            }
        }

        // Get from default templates
        let default_rows = sqlx::query_as::<_, DefaultEnrichmentTemplateRow>(
            "SELECT * FROM default_enrichment_templates WHERE node_classifications IS NOT NULL",
        )
        .fetch_all(&self.db_pool)
        .await
        .map_err(|e| AppError::Database(format!("Failed to fetch default templates: {}", e)))?;

        for row in default_rows {
            if let Some(ref json) = row.node_classifications {
                if let Ok(values) = serde_json::from_value::<Vec<String>>(json.clone()) {
                    for v in values {
                        classifications.insert(v);
                    }
                }
            }
        }

        let mut result: Vec<String> = classifications.into_iter().collect();
        result.sort();
        Ok(result)
    }

    /// Create a project template from a default template.
    pub async fn create_from_default(
        &self,
        project_id: &str,
        request: CreateFromDefaultRequest,
    ) -> Result<EnrichmentTemplateResponse, AppError> {
        // Get the default template
        let default = self.get_default_template(&request.default_template_id).await?;

        // Merge fields
        let mut required_fields = default.required_fields;
        if let Some(additional) = request.additional_fields {
            required_fields.extend(additional);
        }

        // Create new template - use entity_type directly as String
        let create_request = CreateEnrichmentTemplateRequest {
            entity_type: default.entity_type.clone(),
            template_name: request
                .template_name
                .unwrap_or(format!("Custom {}", default.template_name)),
            template_version: "1.0".to_string(),
            system_prompt: request.system_prompt,
            prompt_template: default.prompt_template,
            required_fields,
            custom_fields: None,
            validation_rules: None,
            // Pass through edge rules from default template for BELONGS_TO_FEATURE
            output_fields: default.output_fields,
            edge_rules: default.edge_rules,
            is_active: true,
            // P9-031: Default priority and no conditions for templates from defaults
            priority: 50,
            match_condition: None,
            description: Some(default.description),
            // P9-040: Copy node_classifications from default template
            node_classifications: default.node_classifications,
            // Copy override_existing from default template
            override_existing: default.override_existing,
        };

        self.create_template(project_id, create_request).await
    }

    // =========================================================================
    // TEMPLATE RENDERING
    // =========================================================================

    /// Render a template with context.
    ///
    /// Uses Handlebars-style variable substitution.
    pub fn render_template(
        &self,
        template: &EnrichmentTemplateResponse,
        context: &TemplateRenderContext,
    ) -> Result<String, AppError> {
        let mut result = template.prompt_template.clone();

        // Convert context to JSON for iteration
        let context_json = serde_json::to_value(context)
            .map_err(|e| AppError::InternalError(format!("Failed to serialize context: {}", e)))?;

        // Process {{#each}} blocks first
        result = self.process_each_blocks(&result, &context_json)?;

        // Replace simple {{variable}} placeholders
        result = self.replace_placeholders(&result, &context_json)?;

        Ok(result)
    }

    /// Generate the expected JSON schema from field definitions.
    ///
    /// Includes fields from:
    /// - `required_fields`: Standard enrichment fields
    /// - `custom_fields`: User-defined additional fields
    /// - `output_fields`: Fields for edge creation (automatically included as required)
    ///
    /// Fields from `output_fields` are automatically added to the schema since
    /// edge creation requires the LLM to extract these values.
    pub fn generate_output_schema(
        &self,
        template: &EnrichmentTemplateResponse,
    ) -> serde_json::Value {
        let mut properties = serde_json::Map::new();
        let mut required = Vec::new();

        for field in &template.required_fields {
            properties.insert(
                field.field_name.clone(),
                self.field_to_json_schema(&field.field_type),
            );
            if field.is_required {
                required.push(serde_json::Value::String(field.field_name.clone()));
            }
        }

        if let Some(ref custom_fields) = template.custom_fields {
            for field in custom_fields {
                properties.insert(
                    field.field_name.clone(),
                    self.field_to_json_schema(&field.field_type),
                );
                if field.is_required {
                    required.push(serde_json::Value::String(field.field_name.clone()));
                }
            }
        }

        // Automatically include output_fields in the schema for edge creation
        // These fields are required for edge creation, so they must be extracted by the LLM
        if let Some(ref output_fields) = template.output_fields {
            for field in output_fields {
                // Skip if field already exists in required_fields or custom_fields
                if properties.contains_key(&field.name) {
                    continue;
                }

                properties.insert(
                    field.name.clone(),
                    self.output_field_type_to_json_schema(&field.field_type, &field.description),
                );

                // output_fields are always required for edge creation
                if field.required {
                    required.push(serde_json::Value::String(field.name.clone()));
                }
            }
        }

        serde_json::json!({
            "type": "object",
            "properties": properties,
            "required": required
        })
    }

    // =========================================================================
    // PRIVATE HELPERS
    // =========================================================================

    /// Validate template request.
    fn validate_template_request(
        &self,
        request: &CreateEnrichmentTemplateRequest,
    ) -> Result<(), AppError> {
        if request.template_name.trim().is_empty() {
            return Err(AppError::BadRequest(
                "Template name cannot be empty".to_string(),
            ));
        }

        if request.prompt_template.trim().is_empty() {
            return Err(AppError::BadRequest(
                "Prompt template cannot be empty".to_string(),
            ));
        }

        if request.required_fields.is_empty() {
            return Err(AppError::BadRequest(
                "At least one required field must be defined".to_string(),
            ));
        }

        // Validate field definitions
        for field in &request.required_fields {
            if field.field_name.trim().is_empty() {
                return Err(AppError::BadRequest(
                    "Field name cannot be empty".to_string(),
                ));
            }
        }

        Ok(())
    }

    /// Deactivate all templates for an entity type.
    async fn deactivate_templates_for_entity(
        &self,
        project_id: &str,
        entity_type: EnrichmentEntityType,
    ) -> Result<(), AppError> {
        let entity_type_str = entity_type.to_string();

        sqlx::query(
            "UPDATE enrichment_templates SET is_active = FALSE WHERE project_id = ? AND entity_type = ?",
        )
        .bind(project_id)
        .bind(&entity_type_str)
        .execute(&self.db_pool)
        .await
        .map_err(|e| AppError::Database(format!("Failed to deactivate templates: {}", e)))?;

        Ok(())
    }

    /// Convert default template to response format.
    fn convert_default_to_response(
        &self,
        project_id: &str,
        default: DefaultEnrichmentTemplateResponse,
    ) -> EnrichmentTemplateResponse {
        EnrichmentTemplateResponse {
            id: default.id,
            project_id: project_id.to_string(),
            entity_type: default.entity_type,
            entity_types: default.entity_types,
            template_name: default.template_name,
            template_version: default.template_version,
            system_prompt: None,
            prompt_template: default.prompt_template,
            required_fields: default.required_fields,
            system_required_fields: default.system_required_fields,
            custom_fields: None,
            validation_rules: None,
            // Pass through edge rules from default template for BELONGS_TO_FEATURE etc.
            output_fields: default.output_fields,
            edge_rules: default.edge_rules,
            is_active: true,
            is_system: true,
            // Use priority from default template (lower = process first)
            priority: default.priority,
            match_condition: None,
            description: Some(default.description),
            // P9-040: Copy node_classifications from default template
            node_classifications: default.node_classifications,
            // Copy override_existing from default template
            override_existing: default.override_existing,
            created_at: chrono::Utc::now().to_rfc3339(),
            updated_at: chrono::Utc::now().to_rfc3339(),
        }
    }

    /// Process {{#each}} blocks in templates.
    fn process_each_blocks(
        &self,
        template: &str,
        context: &serde_json::Value,
    ) -> Result<String, AppError> {
        let mut result = template.to_string();

        loop {
            let start_tag = "{{#each ";
            let end_tag = "{{/each}}";

            let start_pos = match result.rfind(start_tag) {
                Some(pos) => pos,
                None => break,
            };

            let after_start = &result[start_pos + start_tag.len()..];
            let var_end = match after_start.find("}}") {
                Some(pos) => pos,
                None => break,
            };
            let var_name = after_start[..var_end].trim();

            let content_start = start_pos + start_tag.len() + var_end + 2;
            let content_end = match result[content_start..].find(end_tag) {
                Some(pos) => content_start + pos,
                None => break,
            };

            let block_content = &result[content_start..content_end];
            let full_block_end = content_end + end_tag.len();

            let rendered = if let Some(arr) = context.get(var_name).and_then(|v| v.as_array()) {
                arr.iter()
                    .map(|item| self.render_each_item(block_content, item))
                    .collect::<Vec<_>>()
                    .join("")
            } else {
                String::new()
            };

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

    /// Replace simple {{variable}} placeholders.
    fn replace_placeholders(
        &self,
        template: &str,
        context: &serde_json::Value,
    ) -> Result<String, AppError> {
        let mut result = template.to_string();

        if let Some(obj) = context.as_object() {
            for (key, value) in obj {
                let placeholder = format!("{{{{{}}}}}", key);
                let replacement = match value {
                    serde_json::Value::String(s) => s.clone(),
                    serde_json::Value::Number(n) => n.to_string(),
                    serde_json::Value::Bool(b) => b.to_string(),
                    serde_json::Value::Array(arr) => arr
                        .iter()
                        .filter_map(|v| v.as_str().map(String::from))
                        .collect::<Vec<_>>()
                        .join(", "),
                    _ => continue,
                };
                result = result.replace(&placeholder, &replacement);
            }
        }

        Ok(result)
    }

    /// Convert FieldType to JSON Schema.
    fn field_to_json_schema(&self, field_type: &crate::models::FieldType) -> serde_json::Value {
        use crate::models::FieldType;

        match field_type {
            FieldType::Simple(t) => match t.as_str() {
                "String" => serde_json::json!({"type": "string"}),
                "Integer" => serde_json::json!({"type": "integer"}),
                "Float" => serde_json::json!({"type": "number"}),
                "Boolean" => serde_json::json!({"type": "boolean"}),
                _ => serde_json::json!({"type": "string"}),
            },
            FieldType::Enum { Enum: values } => serde_json::json!({
                "type": "string",
                "enum": values
            }),
            FieldType::Array { Array: inner } => serde_json::json!({
                "type": "array",
                "items": {"type": inner.to_lowercase()}
            }),
            FieldType::Object { Object: fields } => {
                let mut properties = serde_json::Map::new();
                for field in fields {
                    properties.insert(
                        field.field_name.clone(),
                        self.field_to_json_schema(&field.field_type),
                    );
                }
                serde_json::json!({
                    "type": "object",
                    "properties": properties
                })
            }
        }
    }

    /// Convert OutputFieldType (from dynamic_node_type) to JSON Schema.
    ///
    /// This handles the field types used in output_fields for edge creation.
    fn output_field_type_to_json_schema(
        &self,
        field_type: &crate::models::dynamic_node_type::OutputFieldType,
        description: &Option<String>,
    ) -> serde_json::Value {
        use crate::models::dynamic_node_type::OutputFieldType;

        let mut schema = match field_type {
            OutputFieldType::String => serde_json::json!({"type": "string"}),
            OutputFieldType::Integer => serde_json::json!({"type": "integer"}),
            OutputFieldType::Float => serde_json::json!({"type": "number"}),
            OutputFieldType::Boolean => serde_json::json!({"type": "boolean"}),
            OutputFieldType::StringArray => serde_json::json!({
                "type": "array",
                "items": {"type": "string"}
            }),
            OutputFieldType::IntegerArray => serde_json::json!({
                "type": "array",
                "items": {"type": "integer"}
            }),
            OutputFieldType::Object => serde_json::json!({"type": "object"}),
            OutputFieldType::ObjectArray => serde_json::json!({
                "type": "array",
                "items": {"type": "object"}
            }),
            OutputFieldType::ObjectWithSchema(nested_fields) => {
                let mut properties = serde_json::Map::new();
                let mut required = Vec::new();
                for nested in nested_fields {
                    properties.insert(
                        nested.name.clone(),
                        self.output_field_type_to_json_schema(&nested.field_type, &nested.description),
                    );
                    if nested.required {
                        required.push(serde_json::Value::String(nested.name.clone()));
                    }
                }
                serde_json::json!({
                    "type": "object",
                    "properties": properties,
                    "required": required
                })
            }
            OutputFieldType::ObjectArrayWithSchema(nested_fields) => {
                let mut properties = serde_json::Map::new();
                let mut required = Vec::new();
                for nested in nested_fields {
                    properties.insert(
                        nested.name.clone(),
                        self.output_field_type_to_json_schema(&nested.field_type, &nested.description),
                    );
                    if nested.required {
                        required.push(serde_json::Value::String(nested.name.clone()));
                    }
                }
                serde_json::json!({
                    "type": "array",
                    "items": {
                        "type": "object",
                        "properties": properties,
                        "required": required
                    }
                })
            }
        };

        // Add description if provided
        if let Some(desc) = description {
            if let Some(obj) = schema.as_object_mut() {
                obj.insert("description".to_string(), serde_json::Value::String(desc.clone()));
            }
        }

        schema
    }

}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_entity_type_conversion() {
        let class_type = EnrichmentEntityType::Class;
        assert_eq!(class_type.to_string(), "Class");

        let parsed: EnrichmentEntityType = "Method".parse().unwrap();
        assert_eq!(parsed, EnrichmentEntityType::Method);
    }

    #[test]
    fn test_field_to_json_schema_simple() {
        let service = EnrichmentTemplateService {
            db_pool: sqlx::MySqlPool::connect_lazy("mysql://test").unwrap(),
        };

        use crate::models::FieldType;

        let schema = service.field_to_json_schema(&FieldType::Simple("String".to_string()));
        assert_eq!(schema, serde_json::json!({"type": "string"}));

        let schema = service.field_to_json_schema(&FieldType::Simple("Integer".to_string()));
        assert_eq!(schema, serde_json::json!({"type": "integer"}));
    }

    #[test]
    fn test_field_to_json_schema_enum() {
        let service = EnrichmentTemplateService {
            db_pool: sqlx::MySqlPool::connect_lazy("mysql://test").unwrap(),
        };

        use crate::models::FieldType;

        let schema = service.field_to_json_schema(&FieldType::Enum {
            Enum: vec!["Low".to_string(), "Medium".to_string(), "High".to_string()],
        });

        assert_eq!(
            schema,
            serde_json::json!({
                "type": "string",
                "enum": ["Low", "Medium", "High"]
            })
        );
    }

    #[test]
    fn test_field_to_json_schema_array() {
        let service = EnrichmentTemplateService {
            db_pool: sqlx::MySqlPool::connect_lazy("mysql://test").unwrap(),
        };

        use crate::models::FieldType;

        let schema = service.field_to_json_schema(&FieldType::Array {
            Array: "String".to_string(),
        });

        assert_eq!(
            schema,
            serde_json::json!({
                "type": "array",
                "items": {"type": "string"}
            })
        );
    }
}
