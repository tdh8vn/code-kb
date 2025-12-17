//! Enrichment Rule Service (P9-016)
//!
//! This module provides services for managing enrichment rules:
//! - CRUD operations for enrichment rules
//! - Rule matching against file paths and node types
//! - Priority-based rule evaluation
//! - Git-ignore style pattern matching (P9-017)

use chrono::Utc;
use sqlx::MySqlPool;
use uuid::Uuid;

use crate::error::AppError;
use crate::models::{
    CreateEnrichmentRuleRequest, EnrichmentRuleResponse, EnrichmentRuleRow,
    ListRulesQuery, RuleMatchResult, UpdateEnrichmentRuleRequest,
    ActionType,
};
use super::pattern_matcher::PatternMatcher;

/// Enrichment rule service for managing project enrichment rules.
#[derive(Clone)]
pub struct EnrichmentRuleService {
    db_pool: MySqlPool,
}

impl EnrichmentRuleService {
    /// Create a new EnrichmentRuleService.
    pub fn new(db_pool: MySqlPool) -> Self {
        Self { db_pool }
    }

    /// Create a new enrichment rule.
    pub async fn create_rule(
        &self,
        project_id: &str,
        request: CreateEnrichmentRuleRequest,
    ) -> Result<EnrichmentRuleResponse, AppError> {
        // Validate request
        self.validate_rule_request(&request)?;

        let id = Uuid::new_v4().to_string();
        let now = Utc::now().timestamp();

        sqlx::query(
            r#"INSERT INTO enrichment_rules
               (id, project_id, rule_name, description, rule_type, path_pattern, node_type,
                node_classification, action_type, template_id, priority, is_active, created_at, updated_at)
               VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"#
        )
        .bind(&id)
        .bind(project_id)
        .bind(&request.rule_name)
        .bind(&request.description)
        .bind(request.rule_type.to_string())
        .bind(&request.path_pattern)
        .bind(&request.node_type)
        .bind(&request.node_classification) // P9-040
        .bind(request.action_type.to_string())
        .bind(&request.template_id)
        .bind(request.priority)
        .bind(request.is_active)
        .bind(now)
        .bind(now)
        .execute(&self.db_pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        self.get_rule(&id).await
    }

    /// Get a single enrichment rule by ID.
    pub async fn get_rule(&self, rule_id: &str) -> Result<EnrichmentRuleResponse, AppError> {
        let row = sqlx::query_as::<_, EnrichmentRuleRow>(
            r#"SELECT id, project_id, rule_name, description, rule_type, path_pattern, node_type,
                      node_classification, action_type, template_id, priority, is_active, created_at, updated_at
               FROM enrichment_rules
               WHERE id = ?"#
        )
        .bind(rule_id)
        .fetch_optional(&self.db_pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?
        .ok_or_else(|| AppError::NotFound(format!("Enrichment rule not found: {}", rule_id)))?;

        let mut response: EnrichmentRuleResponse = row.try_into()
            .map_err(|e: String| AppError::InternalError(e))?;

        // Populate template name if template_id exists
        if let Some(ref template_id) = response.template_id {
            response.template_name = self.get_template_name(template_id).await.ok();
        }

        Ok(response)
    }

    /// Get template name by ID.
    async fn get_template_name(&self, template_id: &str) -> Result<String, AppError> {
        let name: (String,) = sqlx::query_as(
            "SELECT template_name FROM enrichment_templates WHERE id = ?"
        )
        .bind(template_id)
        .fetch_one(&self.db_pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(name.0)
    }

    /// List all enrichment rules for a project.
    pub async fn list_rules(
        &self,
        project_id: &str,
        query: ListRulesQuery,
    ) -> Result<Vec<EnrichmentRuleResponse>, AppError> {
        let mut sql = String::from(
            r#"SELECT id, project_id, rule_name, description, rule_type, path_pattern, node_type,
                      node_classification, action_type, template_id, priority, is_active, created_at, updated_at
               FROM enrichment_rules
               WHERE project_id = ?"#
        );

        // Add filters
        if let Some(ref rule_type) = query.rule_type {
            sql.push_str(&format!(" AND rule_type = '{}'", rule_type));
        }
        if let Some(is_active) = query.is_active {
            sql.push_str(&format!(" AND is_active = {}", if is_active { 1 } else { 0 }));
        }
        if let Some(ref node_type) = query.node_type {
            sql.push_str(&format!(" AND node_type = '{}'", node_type));
        }
        // P9-040: Filter by node_classification
        if let Some(ref node_classification) = query.node_classification {
            sql.push_str(&format!(" AND node_classification = '{}'", node_classification));
        }

        sql.push_str(" ORDER BY priority DESC, created_at ASC");

        let rows = sqlx::query_as::<_, EnrichmentRuleRow>(&sql)
            .bind(project_id)
            .fetch_all(&self.db_pool)
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        let mut rules = Vec::with_capacity(rows.len());
        for row in rows {
            let mut response: EnrichmentRuleResponse = row.try_into()
                .map_err(|e: String| AppError::InternalError(e))?;

            // Populate template name if template_id exists
            if let Some(ref template_id) = response.template_id {
                response.template_name = self.get_template_name(template_id).await.ok();
            }

            rules.push(response);
        }

        Ok(rules)
    }

    /// Update an enrichment rule.
    pub async fn update_rule(
        &self,
        rule_id: &str,
        request: UpdateEnrichmentRuleRequest,
    ) -> Result<EnrichmentRuleResponse, AppError> {
        // Get existing rule to verify it exists
        let existing = self.get_rule(rule_id).await?;

        let now = Utc::now().timestamp();

        // Build dynamic update query
        let mut updates = Vec::new();
        let mut params: Vec<String> = Vec::new();

        if let Some(ref rule_name) = request.rule_name {
            updates.push("rule_name = ?");
            params.push(rule_name.clone());
        }
        if let Some(ref description) = request.description {
            updates.push("description = ?");
            params.push(description.clone());
        }
        if let Some(ref rule_type) = request.rule_type {
            updates.push("rule_type = ?");
            params.push(rule_type.to_string());
        }
        if let Some(ref path_pattern) = request.path_pattern {
            updates.push("path_pattern = ?");
            params.push(path_pattern.clone());
        }
        if let Some(ref node_type) = request.node_type {
            updates.push("node_type = ?");
            params.push(node_type.clone());
        }
        // P9-040: Support node_classification update
        if let Some(ref node_classification) = request.node_classification {
            updates.push("node_classification = ?");
            params.push(node_classification.clone());
        }
        if let Some(ref action_type) = request.action_type {
            updates.push("action_type = ?");
            params.push(action_type.to_string());
        }
        if let Some(ref template_id) = request.template_id {
            updates.push("template_id = ?");
            params.push(template_id.clone());
        }
        if let Some(priority) = request.priority {
            updates.push("priority = ?");
            params.push(priority.to_string());
        }
        if let Some(is_active) = request.is_active {
            updates.push("is_active = ?");
            params.push(if is_active { "1" } else { "0" }.to_string());
        }

        if updates.is_empty() {
            // No updates to apply
            return Ok(existing);
        }

        // Add updated_at
        updates.push("updated_at = ?");

        let sql = format!(
            "UPDATE enrichment_rules SET {} WHERE id = ?",
            updates.join(", ")
        );

        // Build and execute query dynamically
        let mut query = sqlx::query(&sql);
        for param in params {
            query = query.bind(param);
        }
        query = query.bind(now);
        query = query.bind(rule_id);

        query.execute(&self.db_pool)
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        self.get_rule(rule_id).await
    }

    /// Delete an enrichment rule.
    pub async fn delete_rule(&self, rule_id: &str) -> Result<(), AppError> {
        let result = sqlx::query(
            "DELETE FROM enrichment_rules WHERE id = ?"
        )
        .bind(rule_id)
        .execute(&self.db_pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        if result.rows_affected() == 0 {
            return Err(AppError::NotFound(format!("Enrichment rule not found: {}", rule_id)));
        }

        Ok(())
    }

    /// Delete all enrichment rules for a project.
    pub async fn delete_rules_for_project(&self, project_id: &str) -> Result<u64, AppError> {
        let result = sqlx::query(
            "DELETE FROM enrichment_rules WHERE project_id = ?"
        )
        .bind(project_id)
        .execute(&self.db_pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(result.rows_affected())
    }

    /// Toggle active status for a rule.
    pub async fn toggle_active(&self, rule_id: &str) -> Result<EnrichmentRuleResponse, AppError> {
        let existing = self.get_rule(rule_id).await?;
        let now = Utc::now().timestamp();

        sqlx::query(
            "UPDATE enrichment_rules SET is_active = ?, updated_at = ? WHERE id = ?"
        )
        .bind(!existing.is_active)
        .bind(now)
        .bind(rule_id)
        .execute(&self.db_pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        self.get_rule(rule_id).await
    }

    /// Validate a rule request.
    fn validate_rule_request(&self, request: &CreateEnrichmentRuleRequest) -> Result<(), AppError> {
        // Rule name is required
        if request.rule_name.trim().is_empty() {
            return Err(AppError::ValidationError("Rule name is required".to_string()));
        }

        // If action is use_template, template_id is required
        if request.action_type == ActionType::UseTemplate && request.template_id.is_none() {
            return Err(AppError::ValidationError(
                "Template ID is required when action type is 'use_template'".to_string()
            ));
        }

        // At least one condition (path_pattern, node_type, or node_classification) should be specified
        // P9-040: Added node_classification as a valid condition
        if request.path_pattern.is_none() && request.node_type.is_none() && request.node_classification.is_none() {
            return Err(AppError::ValidationError(
                "At least one condition (path_pattern, node_type, or node_classification) must be specified".to_string()
            ));
        }

        Ok(())
    }

    /// Get active rules for a project, ordered by priority.
    pub async fn get_active_rules(&self, project_id: &str) -> Result<Vec<EnrichmentRuleResponse>, AppError> {
        let query = ListRulesQuery {
            is_active: Some(true),
            ..Default::default()
        };
        self.list_rules(project_id, query).await
    }

    /// Match rules against a file path and node type.
    /// Returns the first matching rule (highest priority).
    pub async fn match_rules(
        &self,
        project_id: &str,
        file_path: &str,
        node_type: &str,
    ) -> Result<RuleMatchResult, AppError> {
        self.match_rules_with_classification(project_id, file_path, node_type, None).await
    }

    /// Match rules against a file path, node type, and optional node classification.
    /// P9-040: Extended to support node_classification matching for Two-Step Enrichment.
    /// Returns the first matching rule (highest priority).
    pub async fn match_rules_with_classification(
        &self,
        project_id: &str,
        file_path: &str,
        node_type: &str,
        node_classification: Option<&str>,
    ) -> Result<RuleMatchResult, AppError> {
        let rules = self.get_active_rules(project_id).await?;

        for rule in rules {
            if self.rule_matches(&rule, file_path, node_type, node_classification) {
                let should_skip = rule.action_type == ActionType::Skip;
                let template_id = if should_skip { None } else { rule.template_id.clone() };

                return Ok(RuleMatchResult {
                    matched_rule: Some(rule),
                    template_id,
                    should_skip,
                });
            }
        }

        // No rule matched, use defaults
        Ok(RuleMatchResult::default())
    }

    /// Check if a single rule matches the given path, node type, and optional classification.
    /// Uses globset-based pattern matching (P9-017).
    /// P9-040: Extended to support node_classification matching.
    fn rule_matches(
        &self,
        rule: &EnrichmentRuleResponse,
        file_path: &str,
        node_type: &str,
        node_classification: Option<&str>,
    ) -> bool {
        use crate::models::RuleType;

        // P9-040: Check node_classification match first if the rule specifies one
        let classification_match = match (&rule.node_classification, node_classification) {
            (Some(rule_class), Some(input_class)) => {
                // Rule has classification requirement and we have input classification
                rule_class.eq_ignore_ascii_case(input_class)
            }
            (Some(_), None) => {
                // Rule requires classification but none provided - no match
                false
            }
            (None, _) => {
                // Rule doesn't care about classification - always match this condition
                true
            }
        };

        if !classification_match {
            return false;
        }

        match rule.rule_type {
            RuleType::Path => {
                // Only match on path
                rule.path_pattern.as_ref()
                    .map(|p| Self::pattern_match(p, file_path))
                    .unwrap_or(false)
            }
            RuleType::NodeType => {
                // Only match on node type
                rule.node_type.as_ref()
                    .map(|t| t.eq_ignore_ascii_case(node_type))
                    .unwrap_or(false)
            }
            RuleType::Combined => {
                // Match on both path and node_type
                let path_match = rule.path_pattern.as_ref()
                    .map(|p| Self::pattern_match(p, file_path))
                    .unwrap_or(true);  // If no pattern, always match
                let type_match = rule.node_type.as_ref()
                    .map(|t| t.eq_ignore_ascii_case(node_type))
                    .unwrap_or(true);  // If no type, always match

                path_match && type_match
            }
        }
    }

    /// Git-ignore style pattern matching using globset (P9-017).
    /// Supports patterns like: *.ts, **/*.test.ts, src/services/**, etc.
    fn pattern_match(pattern: &str, path: &str) -> bool {
        PatternMatcher::matches_static(pattern, path).unwrap_or(false)
    }

    /// Validate a pattern syntax.
    /// Returns Ok if the pattern is valid, Err with message otherwise.
    pub fn validate_pattern(pattern: &str) -> Result<(), String> {
        super::pattern_matcher::validate_pattern(pattern)
            .map_err(|e| e.to_string())
    }

    /// Public method to check if a rule matches an entity (without classification).
    /// Used by indexing worker for priority-based sorting.
    pub fn rule_matches_entity(
        &self,
        rule: &EnrichmentRuleResponse,
        file_path: &str,
        node_type: &str,
    ) -> bool {
        self.rule_matches(rule, file_path, node_type, None)
    }

    /// Check if any active enrichment rule references a template with override_existing=true.
    ///
    /// This is used to determine whether to include already-enriched entities in the
    /// enrichment query. If ANY active rule uses a template that has override_existing=true,
    /// then we should query all entities (including already enriched ones).
    pub async fn has_override_existing_rule(&self, project_id: &str) -> Result<bool, AppError> {
        // Query: join enrichment_rules with enrichment_templates
        // where rule is active, action_type = 'use_template', and template has override_existing = true
        let result = sqlx::query_scalar::<_, i64>(
            r#"
            SELECT COUNT(*) FROM enrichment_rules r
            INNER JOIN enrichment_templates t ON r.template_id = t.id
            WHERE r.project_id = ?
              AND r.is_active = true
              AND r.action_type = 'use_template'
              AND t.override_existing = true
            "#,
        )
        .bind(project_id)
        .fetch_one(&self.db_pool)
        .await
        .map_err(|e| AppError::Database(format!("Failed to check override_existing: {}", e)))?;

        log::info!("[ENRICHMENT] override_existing check: {} rules with override_existing=true for project {}",
            result, project_id);

        Ok(result > 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{RuleType, ActionType};

    // Pattern matching tests (using globset via PatternMatcher)
    // These tests don't need a database connection

    #[test]
    fn test_pattern_exact_match() {
        // Note: exact match requires pattern to work with globset normalization
        assert!(EnrichmentRuleService::pattern_match("src/main.rs", "src/main.rs"));
    }

    #[test]
    fn test_pattern_extension_match() {
        // *.rs matches any .rs file anywhere
        assert!(EnrichmentRuleService::pattern_match("*.rs", "src/main.rs"));
        assert!(EnrichmentRuleService::pattern_match("*.ts", "src/app.ts"));
        assert!(EnrichmentRuleService::pattern_match("*.ts", "app.ts"));
        assert!(EnrichmentRuleService::pattern_match("*.ts", "deep/nested/file.ts"));
        assert!(!EnrichmentRuleService::pattern_match("*.rs", "src/main.ts"));
    }

    #[test]
    fn test_pattern_directory_match() {
        // src/* matches direct children of src
        assert!(EnrichmentRuleService::pattern_match("src/*", "src/main.rs"));
        assert!(!EnrichmentRuleService::pattern_match("src/*", "test/main.rs"));
    }

    #[test]
    fn test_pattern_globstar() {
        // src/**/*.ts matches .ts files anywhere under src
        assert!(EnrichmentRuleService::pattern_match("src/**/*.ts", "src/app.ts"));
        assert!(EnrichmentRuleService::pattern_match("src/**/*.ts", "src/components/App.ts"));
        assert!(EnrichmentRuleService::pattern_match("src/**/*.ts", "src/deep/nested/file.ts"));
        assert!(!EnrichmentRuleService::pattern_match("src/**/*.ts", "test/app.ts"));

        // **/*.test.ts matches test files anywhere
        assert!(EnrichmentRuleService::pattern_match("**/*.test.ts", "file.test.ts"));
        assert!(EnrichmentRuleService::pattern_match("**/*.test.ts", "src/file.test.ts"));
        assert!(EnrichmentRuleService::pattern_match("**/*.test.ts", "src/deep/nested/file.test.ts"));

        // src/services/** matches everything under src/services
        assert!(EnrichmentRuleService::pattern_match("src/services/**", "src/services/auth.ts"));
        assert!(EnrichmentRuleService::pattern_match("src/services/**", "src/services/auth/login.ts"));
    }

    #[test]
    fn test_pattern_brace_expansion() {
        // *.{ts,tsx} matches both .ts and .tsx files
        assert!(EnrichmentRuleService::pattern_match("*.{ts,tsx}", "app.ts"));
        assert!(EnrichmentRuleService::pattern_match("*.{ts,tsx}", "Component.tsx"));
        assert!(!EnrichmentRuleService::pattern_match("*.{ts,tsx}", "app.js"));
    }

    #[test]
    fn test_pattern_windows_paths() {
        // Windows-style paths should work
        assert!(EnrichmentRuleService::pattern_match("src/**/*.ts", "src\\app.ts"));
        assert!(EnrichmentRuleService::pattern_match("src/**/*.ts", "src\\deep\\app.ts"));
    }

    #[test]
    fn test_validate_pattern() {
        assert!(EnrichmentRuleService::validate_pattern("*.ts").is_ok());
        assert!(EnrichmentRuleService::validate_pattern("src/**/*.ts").is_ok());
        assert!(EnrichmentRuleService::validate_pattern("**/*.{ts,tsx}").is_ok());
        // Invalid patterns
        assert!(EnrichmentRuleService::validate_pattern("[invalid").is_err());
    }

    // Rule matching tests - these use helper functions that test the logic
    // without needing a database connection

    #[test]
    fn test_rule_matches_path_only() {
        let rule = create_test_rule(RuleType::Path, Some("*.ts".to_string()), None);

        assert!(rule_matches_test(&rule, "app.ts", "Function"));
        assert!(rule_matches_test(&rule, "src/app.ts", "Function"));
        assert!(!rule_matches_test(&rule, "app.rs", "Function"));
    }

    #[test]
    fn test_rule_matches_node_type_only() {
        let rule = create_test_rule(RuleType::NodeType, None, Some("Function".to_string()));

        assert!(rule_matches_test(&rule, "app.ts", "Function"));
        assert!(rule_matches_test(&rule, "app.rs", "Function"));
        assert!(!rule_matches_test(&rule, "app.ts", "Class"));
    }

    #[test]
    fn test_rule_matches_combined() {
        let rule = create_test_rule(
            RuleType::Combined,
            Some("src/**/*.ts".to_string()),
            Some("Function".to_string())
        );

        assert!(rule_matches_test(&rule, "src/app.ts", "Function"));
        assert!(!rule_matches_test(&rule, "src/app.ts", "Class"));
        assert!(!rule_matches_test(&rule, "test/app.ts", "Function"));
    }

    // Validation tests - these don't need database either

    #[test]
    fn test_validate_rule_request_empty_name() {
        let request = CreateEnrichmentRuleRequest {
            rule_name: "".to_string(),
            description: None,
            rule_type: RuleType::Path,
            path_pattern: Some("*.ts".to_string()),
            node_type: None,
            node_classification: None,
            action_type: ActionType::Skip,
            template_id: None,
            priority: 0,
            is_active: true,
        };

        let result = validate_rule_request_test(&request);
        assert!(result.is_err());
    }

    #[test]
    fn test_validate_rule_request_use_template_no_id() {
        let request = CreateEnrichmentRuleRequest {
            rule_name: "Test Rule".to_string(),
            description: None,
            rule_type: RuleType::Path,
            path_pattern: Some("*.ts".to_string()),
            node_type: None,
            node_classification: None,
            action_type: ActionType::UseTemplate,
            template_id: None,  // Missing!
            priority: 0,
            is_active: true,
        };

        let result = validate_rule_request_test(&request);
        assert!(result.is_err());
    }

    #[test]
    fn test_validate_rule_request_no_conditions() {
        let request = CreateEnrichmentRuleRequest {
            rule_name: "Test Rule".to_string(),
            description: None,
            rule_type: RuleType::Combined,
            path_pattern: None,  // No pattern
            node_type: None,      // No type
            node_classification: None,
            action_type: ActionType::Skip,
            template_id: None,
            priority: 0,
            is_active: true,
        };

        let result = validate_rule_request_test(&request);
        assert!(result.is_err());
    }

    #[test]
    fn test_validate_rule_request_valid() {
        let request = CreateEnrichmentRuleRequest {
            rule_name: "Skip test files".to_string(),
            description: Some("Skip enrichment for test files".to_string()),
            rule_type: RuleType::Path,
            path_pattern: Some("**/*.test.ts".to_string()),
            node_type: None,
            node_classification: None,
            action_type: ActionType::Skip,
            template_id: None,
            priority: 10,
            is_active: true,
        };

        let result = validate_rule_request_test(&request);
        assert!(result.is_ok());
    }

    // Test helper functions - duplicates logic to avoid needing service instance

    /// Test rule matching without needing a service instance
    fn rule_matches_test(rule: &EnrichmentRuleResponse, file_path: &str, node_type: &str) -> bool {
        match rule.rule_type {
            RuleType::Path => {
                rule.path_pattern.as_ref()
                    .map(|p| EnrichmentRuleService::pattern_match(p, file_path))
                    .unwrap_or(false)
            }
            RuleType::NodeType => {
                rule.node_type.as_ref()
                    .map(|t| t.eq_ignore_ascii_case(node_type))
                    .unwrap_or(false)
            }
            RuleType::Combined => {
                let path_match = rule.path_pattern.as_ref()
                    .map(|p| EnrichmentRuleService::pattern_match(p, file_path))
                    .unwrap_or(true);
                let type_match = rule.node_type.as_ref()
                    .map(|t| t.eq_ignore_ascii_case(node_type))
                    .unwrap_or(true);
                path_match && type_match
            }
        }
    }

    /// Test validation without needing a service instance
    fn validate_rule_request_test(request: &CreateEnrichmentRuleRequest) -> Result<(), AppError> {
        if request.rule_name.trim().is_empty() {
            return Err(AppError::ValidationError("Rule name is required".to_string()));
        }
        if request.action_type == ActionType::UseTemplate && request.template_id.is_none() {
            return Err(AppError::ValidationError(
                "Template ID is required when action type is 'use_template'".to_string()
            ));
        }
        if request.path_pattern.is_none() && request.node_type.is_none() {
            return Err(AppError::ValidationError(
                "At least one condition (path_pattern or node_type) must be specified".to_string()
            ));
        }
        Ok(())
    }

    fn create_test_rule(
        rule_type: RuleType,
        path_pattern: Option<String>,
        node_type: Option<String>
    ) -> EnrichmentRuleResponse {
        EnrichmentRuleResponse {
            id: "test-rule".to_string(),
            project_id: "test-project".to_string(),
            rule_name: "Test Rule".to_string(),
            description: None,
            rule_type,
            path_pattern,
            node_type,
            node_classification: None,
            action_type: ActionType::UseTemplate,
            template_id: Some("template-1".to_string()),
            template_name: None,
            priority: 0,
            is_active: true,
            created_at: 1700000000,
            updated_at: 1700000000,
        }
    }
}
