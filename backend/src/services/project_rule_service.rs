//! Project Rule Service
//!
//! This module provides services for managing project-specific YAML parsing rules:
//! - CRUD operations for project rules
//! - Rule validation and testing
//! - Import/export functionality
//! - Integration with RuleLoader

use chrono::Utc;
use log::{info, error, debug};
use sqlx::MySqlPool;
use uuid::Uuid;
use std::collections::HashMap;

use crate::error::AppError;
use crate::models::{
    CreateProjectRuleRequest, ProjectRuleResponse, ProjectRuleRow,
    UpdateProjectRuleRequest, ListProjectRulesQuery, TestProjectRuleRequest,
    TestProjectRuleResponse, RuleTestMatch, GroupedRulesResponse, LanguageRules,
    ImportProjectRulesRequest, ImportProjectRulesResult, ProjectRuleImportError,
    ValidationResult, BuiltinRuleInfo, ToggleProjectRuleRequest,
    is_supported_language, infer_language_from_pattern, STANDARD_RULE_TYPES,
};
use crate::parsers::rules::{RuleManager, RuleLoader};
use crate::parsers::Language;

/// Project rule service for managing project-specific YAML parsing rules.
#[derive(Clone)]
pub struct ProjectRuleService {
    db_pool: MySqlPool,
}

impl ProjectRuleService {
    /// Create a new ProjectRuleService.
    pub fn new(db_pool: MySqlPool) -> Self {
        Self { db_pool }
    }

    // ========================================================================
    // CRUD OPERATIONS
    // ========================================================================

    /// Create a new project rule.
    pub async fn create_rule(
        &self,
        project_id: &str,
        user_id: &str,
        request: CreateProjectRuleRequest,
    ) -> Result<ProjectRuleResponse, AppError> {
        // Determine language - use provided or infer from file_pattern
        let language = if !request.language.is_empty() {
            request.language.to_lowercase()
        } else if let Some(ref pattern) = request.file_pattern {
            infer_language_from_pattern(pattern).ok_or_else(|| {
                AppError::ValidationError(
                    "Cannot infer language from file pattern. Please provide a language or use a recognizable file extension.".to_string()
                )
            })?
        } else {
            return Err(AppError::ValidationError(
                "Either language or file_pattern must be provided".to_string()
            ));
        };

        // Validate the request with resolved language
        if !is_supported_language(&language) {
            return Err(AppError::ValidationError(format!(
                "Unsupported language: {}",
                language
            )));
        }

        // Validate YAML and extract rule_id
        let validation = self.validate_yaml_content(&request.yaml_content, &language)?;
        if !validation.valid {
            return Err(AppError::ValidationError(
                format!("Invalid YAML: {}", validation.errors.join(", "))
            ));
        }

        let rule_id = validation.rule_id.ok_or_else(|| {
            AppError::ValidationError("YAML must contain an 'id' field".to_string())
        })?;

        let id = Uuid::new_v4().to_string();
        let now = Utc::now();

        sqlx::query(
            r#"INSERT INTO project_rules
               (id, project_id, rule_name, rule_id, description, language, file_pattern, rule_type,
                yaml_content, is_enabled, priority, overrides_builtin, created_by, created_at, updated_at)
               VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"#
        )
        .bind(&id)
        .bind(project_id)
        .bind(&request.rule_name)
        .bind(&rule_id)
        .bind(&request.description)
        .bind(&language)
        .bind(&request.file_pattern)
        .bind(&request.rule_type.to_lowercase())
        .bind(&request.yaml_content)
        .bind(request.is_enabled)
        .bind(request.priority)
        .bind(request.overrides_builtin)
        .bind(user_id)
        .bind(now)
        .bind(now)
        .execute(&self.db_pool)
        .await
        .map_err(|e| {
            if e.to_string().contains("Duplicate entry") {
                AppError::ValidationError(format!(
                    "A rule with id '{}' already exists for language '{}' in this project",
                    rule_id, language
                ))
            } else {
                AppError::DatabaseError(e.to_string())
            }
        })?;

        self.get_rule_by_id(&id).await
    }

    /// Get a single project rule by ID.
    pub async fn get_rule_by_id(&self, id: &str) -> Result<ProjectRuleResponse, AppError> {
        let row = sqlx::query_as::<_, ProjectRuleRow>(
            r#"SELECT id, project_id, rule_name, rule_id, description, language, file_pattern, rule_type,
                      yaml_content, is_enabled, priority, overrides_builtin, created_by,
                      created_at, updated_at
               FROM project_rules
               WHERE id = ?"#
        )
        .bind(id)
        .fetch_optional(&self.db_pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?
        .ok_or_else(|| AppError::NotFound(format!("Project rule not found: {}", id)))?;

        Ok(row.into())
    }

    /// Get a project rule by project_id and rule_id.
    pub async fn get_rule(
        &self,
        project_id: &str,
        rule_id: &str,
    ) -> Result<ProjectRuleResponse, AppError> {
        let row = sqlx::query_as::<_, ProjectRuleRow>(
            r#"SELECT id, project_id, rule_name, rule_id, description, language, file_pattern, rule_type,
                      yaml_content, is_enabled, priority, overrides_builtin, created_by,
                      created_at, updated_at
               FROM project_rules
               WHERE project_id = ? AND id = ?"#
        )
        .bind(project_id)
        .bind(rule_id)
        .fetch_optional(&self.db_pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?
        .ok_or_else(|| AppError::NotFound(format!("Project rule not found: {}", rule_id)))?;

        Ok(row.into())
    }

    /// List all project rules with optional filters.
    pub async fn list_rules(
        &self,
        project_id: &str,
        query: ListProjectRulesQuery,
    ) -> Result<Vec<ProjectRuleResponse>, AppError> {
        info!("[PROJECT_RULE_SERVICE] list_rules called - project_id: {}", project_id);
        debug!("[PROJECT_RULE_SERVICE] list_rules query: {:?}", query);

        let mut sql = String::from(
            r#"SELECT id, project_id, rule_name, rule_id, description, language, file_pattern, rule_type,
                      yaml_content, is_enabled, priority, overrides_builtin, created_by,
                      created_at, updated_at
               FROM project_rules
               WHERE project_id = ?"#
        );

        let mut bindings: Vec<String> = vec![project_id.to_string()];

        if let Some(ref language) = query.language {
            sql.push_str(" AND language = ?");
            bindings.push(language.to_lowercase());
        }

        if let Some(ref rule_type) = query.rule_type {
            sql.push_str(" AND rule_type = ?");
            bindings.push(rule_type.to_lowercase());
        }

        if let Some(is_enabled) = query.is_enabled {
            sql.push_str(" AND is_enabled = ?");
            bindings.push(if is_enabled { "1" } else { "0" }.to_string());
        }

        sql.push_str(" ORDER BY priority DESC, created_at ASC");

        debug!("[PROJECT_RULE_SERVICE] SQL query: {}", sql);
        debug!("[PROJECT_RULE_SERVICE] Bindings: {:?}", bindings);

        // Build dynamic query
        let mut db_query = sqlx::query_as::<_, ProjectRuleRow>(&sql);
        for binding in &bindings {
            db_query = db_query.bind(binding);
        }

        info!("[PROJECT_RULE_SERVICE] Executing database query...");
        match db_query.fetch_all(&self.db_pool).await {
            Ok(rows) => {
                info!("[PROJECT_RULE_SERVICE] Query successful, found {} rules", rows.len());
                Ok(rows.into_iter().map(|r| r.into()).collect())
            }
            Err(e) => {
                error!("[PROJECT_RULE_SERVICE] Database query failed: {:?}", e);
                Err(AppError::DatabaseError(e.to_string()))
            }
        }
    }

    /// List rules grouped by language and type.
    pub async fn list_grouped_rules(
        &self,
        project_id: &str,
    ) -> Result<GroupedRulesResponse, AppError> {
        let rules = self.list_rules(project_id, ListProjectRulesQuery::default()).await?;

        let mut languages: HashMap<String, LanguageRules> = HashMap::new();
        let mut total_count = 0;

        for rule in rules {
            total_count += 1;
            let lang_rules = languages.entry(rule.language.clone()).or_default();

            match rule.rule_type.as_str() {
                "definitions" => lang_rules.definitions.push(rule),
                "calls" => lang_rules.calls.push(rule),
                "imports" => lang_rules.imports.push(rule),
                _ => lang_rules.custom.push(rule),
            }
        }

        Ok(GroupedRulesResponse {
            languages,
            total_count,
        })
    }

    /// Update a project rule.
    pub async fn update_rule(
        &self,
        project_id: &str,
        rule_id: &str,
        request: UpdateProjectRuleRequest,
    ) -> Result<ProjectRuleResponse, AppError> {
        // Get existing rule
        let existing = self.get_rule(project_id, rule_id).await?;

        // If yaml_content is being updated, validate it
        let new_rule_id = if let Some(ref yaml_content) = request.yaml_content {
            let validation = self.validate_yaml_content(yaml_content, &existing.language)?;
            if !validation.valid {
                return Err(AppError::ValidationError(
                    format!("Invalid YAML: {}", validation.errors.join(", "))
                ));
            }
            validation.rule_id
        } else {
            None
        };

        let now = Utc::now();

        // Build dynamic update query
        let mut updates = vec!["updated_at = ?"];
        let mut has_changes = false;

        if request.rule_name.is_some() {
            updates.push("rule_name = ?");
            has_changes = true;
        }
        if request.yaml_content.is_some() {
            updates.push("yaml_content = ?");
            if new_rule_id.is_some() {
                updates.push("rule_id = ?");
            }
            has_changes = true;
        }
        if request.description.is_some() {
            updates.push("description = ?");
            has_changes = true;
        }
        if request.is_enabled.is_some() {
            updates.push("is_enabled = ?");
            has_changes = true;
        }
        if request.priority.is_some() {
            updates.push("priority = ?");
            has_changes = true;
        }
        if request.overrides_builtin.is_some() {
            updates.push("overrides_builtin = ?");
            has_changes = true;
        }

        if !has_changes {
            return Ok(existing);
        }

        let sql = format!(
            "UPDATE project_rules SET {} WHERE project_id = ? AND id = ?",
            updates.join(", ")
        );

        let mut db_query = sqlx::query(&sql).bind(now);

        if let Some(ref rule_name) = request.rule_name {
            db_query = db_query.bind(rule_name);
        }
        if let Some(ref yaml_content) = request.yaml_content {
            db_query = db_query.bind(yaml_content);
            if let Some(ref rid) = new_rule_id {
                db_query = db_query.bind(rid);
            }
        }
        if let Some(ref description) = request.description {
            db_query = db_query.bind(description);
        }
        if let Some(is_enabled) = request.is_enabled {
            db_query = db_query.bind(is_enabled);
        }
        if let Some(priority) = request.priority {
            db_query = db_query.bind(priority);
        }
        if let Some(overrides_builtin) = request.overrides_builtin {
            db_query = db_query.bind(overrides_builtin);
        }

        db_query = db_query.bind(project_id).bind(rule_id);

        db_query
            .execute(&self.db_pool)
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        self.get_rule(project_id, rule_id).await
    }

    /// Delete a project rule.
    pub async fn delete_rule(
        &self,
        project_id: &str,
        rule_id: &str,
    ) -> Result<(), AppError> {
        let result = sqlx::query(
            "DELETE FROM project_rules WHERE project_id = ? AND id = ?"
        )
        .bind(project_id)
        .bind(rule_id)
        .execute(&self.db_pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        if result.rows_affected() == 0 {
            return Err(AppError::NotFound(format!("Project rule not found: {}", rule_id)));
        }

        Ok(())
    }

    /// Toggle a project rule's enabled status.
    pub async fn toggle_rule(
        &self,
        project_id: &str,
        rule_id: &str,
        request: ToggleProjectRuleRequest,
    ) -> Result<ProjectRuleResponse, AppError> {
        let now = Utc::now();

        let result = sqlx::query(
            "UPDATE project_rules SET is_enabled = ?, updated_at = ? WHERE project_id = ? AND id = ?"
        )
        .bind(request.is_enabled)
        .bind(now)
        .bind(project_id)
        .bind(rule_id)
        .execute(&self.db_pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        if result.rows_affected() == 0 {
            return Err(AppError::NotFound(format!("Project rule not found: {}", rule_id)));
        }

        self.get_rule(project_id, rule_id).await
    }

    // ========================================================================
    // TESTING & VALIDATION
    // ========================================================================

    /// Test a rule against sample code.
    pub async fn test_rule(
        &self,
        request: TestProjectRuleRequest,
    ) -> Result<TestProjectRuleResponse, AppError> {
        let start = std::time::Instant::now();

        // Parse language
        let language = Language::from_extension(&format!(".{}", request.language.to_lowercase()))
            .ok_or_else(|| AppError::ValidationError(
                format!("Unsupported language: {}", request.language)
            ))?;

        // Create rule manager and test
        let manager = RuleManager::new();

        let matches_result = manager.scan_with_yaml(
            &request.yaml_content,
            language,
            &request.sample_code,
            Some("test.tmp"),
        );

        let elapsed = start.elapsed().as_millis() as u64;

        match matches_result {
            Ok(matches) => {
                let test_matches: Vec<RuleTestMatch> = matches
                    .iter()
                    .map(|m| {
                        let captures: HashMap<String, String> = m.meta_var_map
                            .iter()
                            .map(|(k, v)| (k.clone(), v.text.clone()))
                            .collect();

                        RuleTestMatch {
                            line: m.range.start_line,
                            column: m.range.start_column,
                            end_line: m.range.end_line,
                            end_column: m.range.end_column,
                            matched_text: m.matched.clone(),
                            captures,
                        }
                    })
                    .collect();

                let match_count = test_matches.len();

                Ok(TestProjectRuleResponse {
                    success: true,
                    matches: test_matches,
                    match_count,
                    parse_time_ms: elapsed,
                    error: None,
                })
            }
            Err(e) => {
                Ok(TestProjectRuleResponse {
                    success: false,
                    matches: vec![],
                    match_count: 0,
                    parse_time_ms: elapsed,
                    error: Some(e.to_string()),
                })
            }
        }
    }

    /// Validate YAML content and extract metadata.
    pub fn validate_yaml_content(
        &self,
        yaml_content: &str,
        expected_language: &str,
    ) -> Result<ValidationResult, AppError> {
        let mut errors = Vec::new();
        let mut warnings = Vec::new();
        let mut rule_id = None;
        let mut language = None;

        // Simple YAML parsing using regex for key fields
        // This avoids adding serde_yaml dependency
        for line in yaml_content.lines() {
            let line = line.trim();

            // Parse id field
            if line.starts_with("id:") {
                let value = line.strip_prefix("id:").unwrap().trim();
                let value = value.trim_matches('"').trim_matches('\'');
                if !value.is_empty() {
                    rule_id = Some(value.to_string());
                }
            }

            // Parse language field
            if line.starts_with("language:") {
                let value = line.strip_prefix("language:").unwrap().trim();
                let value = value.trim_matches('"').trim_matches('\'');
                if !value.is_empty() {
                    language = Some(value.to_string());
                }
            }
        }

        // Check for required 'id' field
        if rule_id.is_none() {
            errors.push("Missing required field: 'id'".to_string());
        }

        // Check for required 'language' field
        if let Some(ref lang) = language {
            if !expected_language.is_empty() && !lang.eq_ignore_ascii_case(expected_language) {
                warnings.push(format!(
                    "YAML language '{}' does not match expected language '{}'",
                    lang, expected_language
                ));
            }
        } else {
            errors.push("Missing required field: 'language'".to_string());
        }

        // Check for required 'rule' field
        if !yaml_content.contains("rule:") {
            errors.push("Missing required field: 'rule'".to_string());
        }

        Ok(ValidationResult {
            valid: errors.is_empty(),
            rule_id,
            language,
            errors,
            warnings,
        })
    }

    /// Validate YAML for API endpoint.
    pub async fn validate_yaml(
        &self,
        yaml_content: &str,
        language: &str,
    ) -> Result<ValidationResult, AppError> {
        self.validate_yaml_content(yaml_content, language)
    }

    // ========================================================================
    // IMPORT/EXPORT
    // ========================================================================

    /// Import rules from YAML content.
    pub async fn import_rules(
        &self,
        project_id: &str,
        user_id: &str,
        request: ImportProjectRulesRequest,
    ) -> Result<ImportProjectRulesResult, AppError> {
        let mut imported = 0;
        let mut skipped = 0;
        let mut errors = Vec::new();

        // Split YAML by document separator
        let documents: Vec<&str> = request.yaml_content.split("\n---").collect();

        for (index, doc) in documents.iter().enumerate() {
            let doc = doc.trim();
            if doc.is_empty() || doc.starts_with('#') {
                continue;
            }

            // Try to parse and validate
            let validation = match self.validate_yaml_content(doc, "") {
                Ok(v) => v,
                Err(e) => {
                    errors.push(ProjectRuleImportError {
                        rule_index: index,
                        rule_id: None,
                        message: e.to_string(),
                    });
                    continue;
                }
            };

            if !validation.valid {
                errors.push(ProjectRuleImportError {
                    rule_index: index,
                    rule_id: validation.rule_id.clone(),
                    message: validation.errors.join(", "),
                });
                continue;
            }

            let rule_id = match validation.rule_id {
                Some(id) => id,
                None => {
                    errors.push(ProjectRuleImportError {
                        rule_index: index,
                        rule_id: None,
                        message: "Missing rule id".to_string(),
                    });
                    continue;
                }
            };

            let language = match validation.language {
                Some(lang) => lang,
                None => {
                    errors.push(ProjectRuleImportError {
                        rule_index: index,
                        rule_id: Some(rule_id),
                        message: "Missing language".to_string(),
                    });
                    continue;
                }
            };

            // Create the rule
            let create_request = CreateProjectRuleRequest {
                rule_name: rule_id.clone(),
                language,
                file_pattern: None,
                rule_type: request.rule_type.clone(),
                yaml_content: doc.to_string(),
                description: None,
                is_enabled: true,
                priority: 0,
                overrides_builtin: false,
            };

            match self.create_rule(project_id, user_id, create_request).await {
                Ok(_) => imported += 1,
                Err(e) => {
                    if e.to_string().contains("already exists") {
                        skipped += 1;
                    } else {
                        errors.push(ProjectRuleImportError {
                            rule_index: index,
                            rule_id: Some(rule_id),
                            message: e.to_string(),
                        });
                    }
                }
            }
        }

        Ok(ImportProjectRulesResult {
            imported,
            skipped,
            errors,
        })
    }

    /// Export rules to YAML format.
    pub async fn export_rules(
        &self,
        project_id: &str,
        language: Option<&str>,
    ) -> Result<String, AppError> {
        let query = ListProjectRulesQuery {
            language: language.map(|s| s.to_string()),
            rule_type: None,
            is_enabled: None,
        };

        let rules = self.list_rules(project_id, query).await?;

        if rules.is_empty() {
            return Ok(String::new());
        }

        let yaml_parts: Vec<String> = rules
            .into_iter()
            .map(|r| r.yaml_content)
            .collect();

        Ok(yaml_parts.join("\n---\n"))
    }

    // ========================================================================
    // BUILTIN RULES
    // ========================================================================

    /// List builtin rules (read-only reference).
    pub async fn list_builtin_rules(
        &self,
        language: Option<&str>,
    ) -> Result<Vec<BuiltinRuleInfo>, AppError> {
        let mut results = Vec::new();
        let mut loader = RuleLoader::new();

        let languages: Vec<Language> = if let Some(lang) = language {
            let l = Language::from_extension(&format!(".{}", lang.to_lowercase()))
                .ok_or_else(|| AppError::ValidationError(format!("Unsupported language: {}", lang)))?;
            vec![l]
        } else {
            // Get all supported languages
            vec![
                Language::Python,
                Language::JavaScript,
                Language::TypeScript,
                Language::Java,
                Language::Rust,
                Language::Go,
                Language::Cpp,
                Language::C,
            ]
        };

        for lang in languages {
            let lang_name = lang.to_string().to_lowercase();

            // Load builtin rules for each type
            for rule_type in STANDARD_RULE_TYPES {
                if let Ok(rules) = loader.load_builtin_rules(lang) {
                    for rule in rules {
                        // Extract capture variables from pattern
                        let capture_vars = self.extract_capture_variables(&rule.yaml_content);

                        results.push(BuiltinRuleInfo {
                            id: rule.id,
                            language: lang_name.clone(),
                            rule_type: rule_type.to_string(),
                            yaml_content: rule.yaml_content,
                            capture_variables: capture_vars,
                        });
                    }
                }
            }
        }

        Ok(results)
    }

    /// Get a specific builtin rule.
    pub async fn get_builtin_rule(
        &self,
        language: &str,
        rule_type: &str,
    ) -> Result<BuiltinRuleInfo, AppError> {
        let lang = Language::from_extension(&format!(".{}", language.to_lowercase()))
            .ok_or_else(|| AppError::ValidationError(format!("Unsupported language: {}", language)))?;

        let mut loader = RuleLoader::new();
        let rules = loader.load_builtin_rules(lang)
            .map_err(|e| AppError::InternalError(e.to_string()))?;

        // Find rule matching the type
        for rule in rules {
            if rule.id.contains(rule_type) {
                let capture_vars = self.extract_capture_variables(&rule.yaml_content);
                return Ok(BuiltinRuleInfo {
                    id: rule.id,
                    language: language.to_string(),
                    rule_type: rule_type.to_string(),
                    yaml_content: rule.yaml_content,
                    capture_variables: capture_vars,
                });
            }
        }

        Err(AppError::NotFound(format!(
            "Builtin rule not found: {} / {}",
            language, rule_type
        )))
    }

    // ========================================================================
    // HELPERS
    // ========================================================================

    /// Validate create request.
    fn validate_create_request(&self, request: &CreateProjectRuleRequest) -> Result<(), AppError> {
        if request.rule_name.trim().is_empty() {
            return Err(AppError::ValidationError("Rule name cannot be empty".to_string()));
        }

        if request.yaml_content.trim().is_empty() {
            return Err(AppError::ValidationError("YAML content cannot be empty".to_string()));
        }

        if !is_supported_language(&request.language) {
            return Err(AppError::ValidationError(format!(
                "Unsupported language: {}. Supported languages: {:?}",
                request.language,
                crate::models::SUPPORTED_LANGUAGES
            )));
        }

        Ok(())
    }

    /// Extract capture variables from YAML content.
    fn extract_capture_variables(&self, yaml_content: &str) -> Vec<String> {
        let mut variables = Vec::new();
        let re = regex::Regex::new(r"\$\$?\$?([A-Z_]+)").unwrap();

        for cap in re.captures_iter(yaml_content) {
            if let Some(var) = cap.get(1) {
                let var_name = var.as_str().to_string();
                if !variables.contains(&var_name) {
                    variables.push(var_name);
                }
            }
        }

        variables
    }

    /// Get rules for a specific project and language (for parsing integration).
    pub async fn get_project_rules_for_parsing(
        &self,
        project_id: &str,
        language: &str,
    ) -> Result<Vec<ProjectRuleRow>, AppError> {
        let rows = sqlx::query_as::<_, ProjectRuleRow>(
            r#"SELECT id, project_id, rule_name, rule_id, description, language, rule_type,
                      yaml_content, is_enabled, priority, overrides_builtin, created_by,
                      created_at, updated_at
               FROM project_rules
               WHERE project_id = ? AND language = ? AND is_enabled = TRUE
               ORDER BY priority DESC"#
        )
        .bind(project_id)
        .bind(language.to_lowercase())
        .fetch_all(&self.db_pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(rows)
    }
}
