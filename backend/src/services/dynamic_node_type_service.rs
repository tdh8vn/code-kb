//! Dynamic Node Type Service (P9-024)
//!
//! This module provides services for managing dynamic node types:
//! - CRUD operations for dynamic node type definitions
//! - File pattern matching for identifying files to process
//! - Validation of output fields and edge rules

use chrono::Utc;
use sqlx::MySqlPool;
use uuid::Uuid;

use crate::error::AppError;
use crate::models::{
    CreateDynamicNodeTypeRequest, DynamicNodeTypeResponse, DynamicNodeTypeRow,
    DynamicNodeTypeInfo, ListDynamicNodeTypesQuery, UpdateDynamicNodeTypeRequest,
    OutputFieldDef, EdgeRule, MatchStrategy,
};
use super::pattern_matcher::PatternMatcher;

/// Dynamic node type service for managing project dynamic node types.
#[derive(Clone)]
pub struct DynamicNodeTypeService {
    db_pool: MySqlPool,
}

impl DynamicNodeTypeService {
    /// Create a new DynamicNodeTypeService.
    pub fn new(db_pool: MySqlPool) -> Self {
        Self { db_pool }
    }

    /// Create a new dynamic node type.
    pub async fn create(
        &self,
        project_id: &str,
        request: CreateDynamicNodeTypeRequest,
    ) -> Result<DynamicNodeTypeResponse, AppError> {
        // Validate request
        self.validate_request(&request)?;

        let id = Uuid::new_v4().to_string();
        let now = Utc::now().timestamp();

        // Serialize JSON fields
        let file_patterns_json = serde_json::to_string(&request.file_patterns)
            .map_err(|e| AppError::InternalError(format!("Failed to serialize file_patterns: {}", e)))?;

        let output_fields_json = serde_json::to_string(&request.output_fields)
            .map_err(|e| AppError::InternalError(format!("Failed to serialize output_fields: {}", e)))?;

        let edge_rules_json = if request.edge_rules.is_empty() {
            None
        } else {
            Some(serde_json::to_string(&request.edge_rules)
                .map_err(|e| AppError::InternalError(format!("Failed to serialize edge_rules: {}", e)))?)
        };

        sqlx::query(
            r#"INSERT INTO dynamic_node_types
               (id, project_id, rule_name, description, file_patterns, target_node_type,
                extraction_prompt, output_fields, edge_rules, priority, is_active, created_at, updated_at)
               VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"#
        )
        .bind(&id)
        .bind(project_id)
        .bind(&request.rule_name)
        .bind(&request.description)
        .bind(&file_patterns_json)
        .bind(&request.target_node_type)
        .bind(&request.extraction_prompt)
        .bind(&output_fields_json)
        .bind(&edge_rules_json)
        .bind(request.priority)
        .bind(request.is_active)
        .bind(now)
        .bind(now)
        .execute(&self.db_pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        self.get(&id).await
    }

    /// Get a single dynamic node type by ID.
    pub async fn get(&self, id: &str) -> Result<DynamicNodeTypeResponse, AppError> {
        let row = sqlx::query_as::<_, DynamicNodeTypeRow>(
            r#"SELECT id, project_id, rule_name, description,
                      CAST(file_patterns AS CHAR) AS file_patterns, target_node_type,
                      extraction_prompt,
                      CAST(output_fields AS CHAR) AS output_fields,
                      CAST(edge_rules AS CHAR) AS edge_rules,
                      priority, is_active, created_at, updated_at
               FROM dynamic_node_types
               WHERE id = ?"#
        )
        .bind(id)
        .fetch_optional(&self.db_pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?
        .ok_or_else(|| AppError::NotFound(format!("Dynamic node type not found: {}", id)))?;

        row.try_into()
            .map_err(|e: String| AppError::InternalError(e))
    }

    /// List all dynamic node types for a project.
    pub async fn list(
        &self,
        project_id: &str,
        query: ListDynamicNodeTypesQuery,
    ) -> Result<Vec<DynamicNodeTypeResponse>, AppError> {
        let mut sql = String::from(
            r#"SELECT id, project_id, rule_name, description,
                      CAST(file_patterns AS CHAR) AS file_patterns, target_node_type,
                      extraction_prompt,
                      CAST(output_fields AS CHAR) AS output_fields,
                      CAST(edge_rules AS CHAR) AS edge_rules,
                      priority, is_active, created_at, updated_at
               FROM dynamic_node_types
               WHERE project_id = ?"#
        );

        // Add filters
        if let Some(is_active) = query.is_active {
            sql.push_str(&format!(" AND is_active = {}", if is_active { 1 } else { 0 }));
        }
        if let Some(ref target_node_type) = query.target_node_type {
            sql.push_str(&format!(" AND target_node_type = '{}'", target_node_type));
        }

        sql.push_str(" ORDER BY priority DESC, created_at ASC");

        let rows = sqlx::query_as::<_, DynamicNodeTypeRow>(&sql)
            .bind(project_id)
            .fetch_all(&self.db_pool)
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        let mut results = Vec::with_capacity(rows.len());
        for row in rows {
            let response: DynamicNodeTypeResponse = row.try_into()
                .map_err(|e: String| AppError::InternalError(e))?;
            results.push(response);
        }

        Ok(results)
    }

    /// List all dynamic node types for a project (simplified info).
    pub async fn list_info(
        &self,
        project_id: &str,
        query: ListDynamicNodeTypesQuery,
    ) -> Result<Vec<DynamicNodeTypeInfo>, AppError> {
        let mut sql = String::from(
            r#"SELECT id, project_id, rule_name, description,
                      CAST(file_patterns AS CHAR) AS file_patterns, target_node_type,
                      extraction_prompt,
                      CAST(output_fields AS CHAR) AS output_fields,
                      CAST(edge_rules AS CHAR) AS edge_rules,
                      priority, is_active, created_at, updated_at
               FROM dynamic_node_types
               WHERE project_id = ?"#
        );

        // Add filters
        if let Some(is_active) = query.is_active {
            sql.push_str(&format!(" AND is_active = {}", if is_active { 1 } else { 0 }));
        }
        if let Some(ref target_node_type) = query.target_node_type {
            sql.push_str(&format!(" AND target_node_type = '{}'", target_node_type));
        }

        sql.push_str(" ORDER BY priority DESC, created_at ASC");

        let rows = sqlx::query_as::<_, DynamicNodeTypeRow>(&sql)
            .bind(project_id)
            .fetch_all(&self.db_pool)
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        let mut results = Vec::with_capacity(rows.len());
        for row in rows {
            let info: DynamicNodeTypeInfo = row.try_into()
                .map_err(|e: String| AppError::InternalError(e))?;
            results.push(info);
        }

        Ok(results)
    }

    /// Update a dynamic node type.
    pub async fn update(
        &self,
        id: &str,
        request: UpdateDynamicNodeTypeRequest,
    ) -> Result<DynamicNodeTypeResponse, AppError> {
        // Get existing to verify it exists
        let existing = self.get(id).await?;

        let now = Utc::now().timestamp();

        // Build dynamic update query
        let mut updates = Vec::new();
        let mut params: Vec<String> = Vec::new();

        if let Some(ref rule_name) = request.rule_name {
            if rule_name.trim().is_empty() {
                return Err(AppError::ValidationError("Rule name cannot be empty".to_string()));
            }
            updates.push("rule_name = ?");
            params.push(rule_name.clone());
        }
        if let Some(ref description) = request.description {
            updates.push("description = ?");
            params.push(description.clone());
        }
        if let Some(ref file_patterns) = request.file_patterns {
            if file_patterns.is_empty() {
                return Err(AppError::ValidationError("At least one file pattern is required".to_string()));
            }
            // Validate patterns
            for pattern in file_patterns {
                super::pattern_matcher::validate_pattern(pattern)
                    .map_err(|e| AppError::ValidationError(format!("Invalid pattern '{}': {}", pattern, e)))?;
            }
            let json = serde_json::to_string(file_patterns)
                .map_err(|e| AppError::InternalError(format!("Failed to serialize file_patterns: {}", e)))?;
            updates.push("file_patterns = ?");
            params.push(json);
        }
        if let Some(ref target_node_type) = request.target_node_type {
            if target_node_type.trim().is_empty() {
                return Err(AppError::ValidationError("Target node type cannot be empty".to_string()));
            }
            updates.push("target_node_type = ?");
            params.push(target_node_type.clone());
        }
        if let Some(ref extraction_prompt) = request.extraction_prompt {
            if extraction_prompt.trim().is_empty() {
                return Err(AppError::ValidationError("Extraction prompt cannot be empty".to_string()));
            }
            updates.push("extraction_prompt = ?");
            params.push(extraction_prompt.clone());
        }
        if let Some(ref output_fields) = request.output_fields {
            self.validate_output_fields(output_fields)?;
            let json = serde_json::to_string(output_fields)
                .map_err(|e| AppError::InternalError(format!("Failed to serialize output_fields: {}", e)))?;
            updates.push("output_fields = ?");
            params.push(json);
        }
        if let Some(ref edge_rules) = request.edge_rules {
            // Get output fields (from request or existing)
            let output_fields = request.output_fields.as_ref()
                .unwrap_or(&existing.output_fields);
            self.validate_edge_rules(edge_rules, output_fields)?;

            if edge_rules.is_empty() {
                updates.push("edge_rules = NULL");
            } else {
                let json = serde_json::to_string(edge_rules)
                    .map_err(|e| AppError::InternalError(format!("Failed to serialize edge_rules: {}", e)))?;
                updates.push("edge_rules = ?");
                params.push(json);
            }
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
            "UPDATE dynamic_node_types SET {} WHERE id = ?",
            updates.join(", ")
        );

        // Build and execute query dynamically
        let mut query = sqlx::query(&sql);
        for param in params {
            query = query.bind(param);
        }
        query = query.bind(now);
        query = query.bind(id);

        query.execute(&self.db_pool)
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        self.get(id).await
    }

    /// Delete a dynamic node type.
    pub async fn delete(&self, id: &str) -> Result<(), AppError> {
        let result = sqlx::query(
            "DELETE FROM dynamic_node_types WHERE id = ?"
        )
        .bind(id)
        .execute(&self.db_pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        if result.rows_affected() == 0 {
            return Err(AppError::NotFound(format!("Dynamic node type not found: {}", id)));
        }

        Ok(())
    }

    /// Delete all dynamic node types for a project.
    pub async fn delete_for_project(&self, project_id: &str) -> Result<u64, AppError> {
        let result = sqlx::query(
            "DELETE FROM dynamic_node_types WHERE project_id = ?"
        )
        .bind(project_id)
        .execute(&self.db_pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(result.rows_affected())
    }

    /// Toggle active status.
    pub async fn toggle_active(&self, id: &str) -> Result<DynamicNodeTypeResponse, AppError> {
        let existing = self.get(id).await?;
        let now = Utc::now().timestamp();

        sqlx::query(
            "UPDATE dynamic_node_types SET is_active = ?, updated_at = ? WHERE id = ?"
        )
        .bind(!existing.is_active)
        .bind(now)
        .bind(id)
        .execute(&self.db_pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        self.get(id).await
    }

    /// Get active dynamic node types for a project.
    pub async fn get_active(&self, project_id: &str) -> Result<Vec<DynamicNodeTypeResponse>, AppError> {
        let query = ListDynamicNodeTypesQuery {
            is_active: Some(true),
            ..Default::default()
        };
        self.list(project_id, query).await
    }

    /// Check if a file matches any dynamic node type patterns.
    /// Returns the matching dynamic node types, ordered by priority.
    pub fn matches_file(&self, file_path: &str, node_types: &[DynamicNodeTypeResponse]) -> Vec<DynamicNodeTypeResponse> {
        let mut matches: Vec<DynamicNodeTypeResponse> = node_types
            .iter()
            .filter(|nt| {
                nt.file_patterns.iter().any(|pattern| {
                    PatternMatcher::matches_static(pattern, file_path).unwrap_or(false)
                })
            })
            .cloned()
            .collect();

        // Sort by priority (already should be sorted, but ensure)
        matches.sort_by(|a, b| b.priority.cmp(&a.priority));
        matches
    }

    /// Find files in a directory that match any dynamic node type patterns.
    pub fn find_matching_files(
        &self,
        files: &[String],
        node_types: &[DynamicNodeTypeResponse]
    ) -> Vec<(String, DynamicNodeTypeResponse)> {
        let mut results = Vec::new();

        for file_path in files {
            let matches = self.matches_file(file_path, node_types);
            if let Some(best_match) = matches.into_iter().next() {
                results.push((file_path.clone(), best_match));
            }
        }

        results
    }

    /// Validate a create request.
    fn validate_request(&self, request: &CreateDynamicNodeTypeRequest) -> Result<(), AppError> {
        // Rule name is required
        if request.rule_name.trim().is_empty() {
            return Err(AppError::ValidationError("Rule name is required".to_string()));
        }

        // At least one file pattern is required
        if request.file_patterns.is_empty() {
            return Err(AppError::ValidationError("At least one file pattern is required".to_string()));
        }

        // Validate all file patterns
        for pattern in &request.file_patterns {
            super::pattern_matcher::validate_pattern(pattern)
                .map_err(|e| AppError::ValidationError(format!("Invalid pattern '{}': {}", pattern, e)))?;
        }

        // Target node type is required
        if request.target_node_type.trim().is_empty() {
            return Err(AppError::ValidationError("Target node type is required".to_string()));
        }

        // Extraction prompt is required
        if request.extraction_prompt.trim().is_empty() {
            return Err(AppError::ValidationError("Extraction prompt is required".to_string()));
        }

        // Validate output fields
        self.validate_output_fields(&request.output_fields)?;

        // Validate edge rules reference valid output fields
        self.validate_edge_rules(&request.edge_rules, &request.output_fields)?;

        Ok(())
    }

    /// Validate output field definitions.
    fn validate_output_fields(&self, fields: &[OutputFieldDef]) -> Result<(), AppError> {
        let mut field_names = std::collections::HashSet::new();

        for field in fields {
            // Field name is required
            if field.name.trim().is_empty() {
                return Err(AppError::ValidationError("Output field name is required".to_string()));
            }

            // Field name must be unique
            if !field_names.insert(&field.name) {
                return Err(AppError::ValidationError(
                    format!("Duplicate output field name: {}", field.name)
                ));
            }
        }

        Ok(())
    }

    /// Validate edge rules.
    fn validate_edge_rules(&self, rules: &[EdgeRule], fields: &[OutputFieldDef]) -> Result<(), AppError> {
        let field_names: std::collections::HashSet<_> = fields.iter()
            .map(|f| f.name.as_str())
            .collect();

        for rule in rules {
            // Field must be a valid output field
            if !field_names.contains(rule.field.as_str()) {
                return Err(AppError::ValidationError(
                    format!("Edge rule references unknown field: {}", rule.field)
                ));
            }

            // Edge type is required
            if rule.edge_type.trim().is_empty() {
                return Err(AppError::ValidationError("Edge type is required".to_string()));
            }

            // Target node type is required
            if rule.target_node_type.trim().is_empty() {
                return Err(AppError::ValidationError("Target node type is required".to_string()));
            }

            // If using regex strategy, regex_pattern is required
            if rule.match_strategy == MatchStrategy::Regex && rule.regex_pattern.is_none() {
                return Err(AppError::ValidationError(
                    "regex_pattern is required when match_strategy is 'regex'".to_string()
                ));
            }
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::OutputFieldType;

    // Standalone validation functions for testing without DB connection

    fn validate_output_fields_test(fields: &[OutputFieldDef]) -> Result<(), AppError> {
        let mut field_names = std::collections::HashSet::new();

        for field in fields {
            if field.name.trim().is_empty() {
                return Err(AppError::ValidationError("Output field name is required".to_string()));
            }
            if !field_names.insert(&field.name) {
                return Err(AppError::ValidationError(
                    format!("Duplicate output field name: {}", field.name)
                ));
            }
        }

        Ok(())
    }

    fn validate_edge_rules_test(rules: &[EdgeRule], fields: &[OutputFieldDef]) -> Result<(), AppError> {
        let field_names: std::collections::HashSet<_> = fields.iter()
            .map(|f| f.name.as_str())
            .collect();

        for rule in rules {
            if !field_names.contains(rule.field.as_str()) {
                return Err(AppError::ValidationError(
                    format!("Edge rule references unknown field: {}", rule.field)
                ));
            }
            if rule.edge_type.trim().is_empty() {
                return Err(AppError::ValidationError("Edge type is required".to_string()));
            }
            if rule.target_node_type.trim().is_empty() {
                return Err(AppError::ValidationError("Target node type is required".to_string()));
            }
            if rule.match_strategy == MatchStrategy::Regex && rule.regex_pattern.is_none() {
                return Err(AppError::ValidationError(
                    "regex_pattern is required when match_strategy is 'regex'".to_string()
                ));
            }
        }

        Ok(())
    }

    fn matches_file_test(file_path: &str, node_types: &[DynamicNodeTypeResponse]) -> Vec<DynamicNodeTypeResponse> {
        let mut matches: Vec<DynamicNodeTypeResponse> = node_types
            .iter()
            .filter(|nt| {
                nt.file_patterns.iter().any(|pattern| {
                    PatternMatcher::matches_static(pattern, file_path).unwrap_or(false)
                })
            })
            .cloned()
            .collect();

        matches.sort_by(|a, b| b.priority.cmp(&a.priority));
        matches
    }

    fn find_matching_files_test(
        files: &[String],
        node_types: &[DynamicNodeTypeResponse]
    ) -> Vec<(String, DynamicNodeTypeResponse)> {
        let mut results = Vec::new();

        for file_path in files {
            let matches = matches_file_test(file_path, node_types);
            if let Some(best_match) = matches.into_iter().next() {
                results.push((file_path.clone(), best_match));
            }
        }

        results
    }

    #[test]
    fn test_validate_output_fields_empty_name() {
        let fields = vec![
            OutputFieldDef {
                name: "".to_string(),
                field_type: OutputFieldType::String,
                description: None,
                required: false,
            }
        ];

        let result = validate_output_fields_test(&fields);
        assert!(result.is_err());
    }

    #[test]
    fn test_validate_output_fields_duplicate_names() {
        let fields = vec![
            OutputFieldDef {
                name: "title".to_string(),
                field_type: OutputFieldType::String,
                description: None,
                required: false,
            },
            OutputFieldDef {
                name: "title".to_string(),
                field_type: OutputFieldType::String,
                description: None,
                required: false,
            }
        ];

        let result = validate_output_fields_test(&fields);
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("Duplicate"));
    }

    #[test]
    fn test_validate_output_fields_valid() {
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
                description: None,
                required: false,
            }
        ];

        let result = validate_output_fields_test(&fields);
        assert!(result.is_ok());
    }

    #[test]
    fn test_validate_edge_rules_unknown_field() {
        let fields = vec![
            OutputFieldDef {
                name: "title".to_string(),
                field_type: OutputFieldType::String,
                description: None,
                required: false,
            }
        ];
        let rules = vec![
            EdgeRule {
                field: "unknown_field".to_string(),  // Not in fields!
                edge_type: "REFERENCES".to_string(),
                target_node_type: "Class".to_string(),
                match_strategy: MatchStrategy::QualifiedName,
                regex_pattern: None,
                target_property: None,
            }
        ];

        let result = validate_edge_rules_test(&rules, &fields);
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("unknown field"));
    }

    #[test]
    fn test_validate_edge_rules_regex_without_pattern() {
        let fields = vec![
            OutputFieldDef {
                name: "imports".to_string(),
                field_type: OutputFieldType::StringArray,
                description: None,
                required: false,
            }
        ];
        let rules = vec![
            EdgeRule {
                field: "imports".to_string(),
                edge_type: "REFERENCES".to_string(),
                target_node_type: "Class".to_string(),
                match_strategy: MatchStrategy::Regex,
                regex_pattern: None,  // Missing!
                target_property: None,
            }
        ];

        let result = validate_edge_rules_test(&rules, &fields);
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("regex_pattern"));
    }

    #[test]
    fn test_validate_edge_rules_valid() {
        let fields = vec![
            OutputFieldDef {
                name: "imports".to_string(),
                field_type: OutputFieldType::StringArray,
                description: None,
                required: false,
            }
        ];
        let rules = vec![
            EdgeRule {
                field: "imports".to_string(),
                edge_type: "REFERENCES".to_string(),
                target_node_type: "Class".to_string(),
                match_strategy: MatchStrategy::QualifiedName,
                regex_pattern: None,
                target_property: None,
            }
        ];

        let result = validate_edge_rules_test(&rules, &fields);
        assert!(result.is_ok());
    }

    #[test]
    fn test_matches_file() {
        let node_types = vec![
            create_test_node_type("1", vec!["*.html", "*.htm"], "Template", 10),
            create_test_node_type("2", vec!["*.jsp"], "View", 20),
            create_test_node_type("3", vec!["views/**/*.jsp"], "View", 30),
        ];

        // Match HTML file
        let matches = matches_file_test("index.html", &node_types);
        assert_eq!(matches.len(), 1);
        assert_eq!(matches[0].target_node_type, "Template");

        // Match JSP file - should match both JSP patterns
        let matches = matches_file_test("views/home.jsp", &node_types);
        assert_eq!(matches.len(), 2);
        // Should be sorted by priority (highest first)
        assert_eq!(matches[0].priority, 30);

        // No match
        let matches = matches_file_test("app.ts", &node_types);
        assert!(matches.is_empty());
    }

    #[test]
    fn test_find_matching_files() {
        let node_types = vec![
            create_test_node_type("1", vec!["*.html"], "Template", 10),
            create_test_node_type("2", vec!["*.jsp"], "View", 20),
        ];

        let files = vec![
            "index.html".to_string(),
            "app.ts".to_string(),
            "home.jsp".to_string(),
            "styles.css".to_string(),
        ];

        let matches = find_matching_files_test(&files, &node_types);
        assert_eq!(matches.len(), 2);

        // Verify the matches
        let match_map: std::collections::HashMap<_, _> = matches.into_iter().collect();
        assert!(match_map.contains_key("index.html"));
        assert!(match_map.contains_key("home.jsp"));
        assert!(!match_map.contains_key("app.ts"));
    }

    fn create_test_node_type(
        id: &str,
        file_patterns: Vec<&str>,
        target_node_type: &str,
        priority: i32,
    ) -> DynamicNodeTypeResponse {
        DynamicNodeTypeResponse {
            id: id.to_string(),
            project_id: "test-project".to_string(),
            rule_name: format!("{} rule", target_node_type),
            description: None,
            file_patterns: file_patterns.into_iter().map(|s| s.to_string()).collect(),
            target_node_type: target_node_type.to_string(),
            extraction_prompt: "Extract data...".to_string(),
            output_fields: vec![],
            edge_rules: vec![],
            priority,
            is_active: true,
            created_at: 1700000000,
            updated_at: 1700000000,
        }
    }
}
