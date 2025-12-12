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

        // Serialize JSON fields as serde_json::Value for JSON column type
        let file_patterns_json = serde_json::to_value(&request.file_patterns)
            .map_err(|e| AppError::InternalError(format!("Failed to serialize file_patterns: {}", e)))?;

        let output_fields_json = serde_json::to_value(&request.output_fields)
            .map_err(|e| AppError::InternalError(format!("Failed to serialize output_fields: {}", e)))?;

        let edge_rules_json: Option<serde_json::Value> = if request.edge_rules.is_empty() {
            None
        } else {
            Some(serde_json::to_value(&request.edge_rules)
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
                      file_patterns, target_node_type,
                      extraction_prompt, output_fields, edge_rules,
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
                      file_patterns, target_node_type,
                      extraction_prompt, output_fields, edge_rules,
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
                      file_patterns, target_node_type,
                      extraction_prompt, output_fields, edge_rules,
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

        // Validate and prepare update values
        let rule_name = request.rule_name.as_ref().map(|v| {
            if v.trim().is_empty() {
                Err(AppError::ValidationError("Rule name cannot be empty".to_string()))
            } else {
                Ok(v.clone())
            }
        }).transpose()?;

        let description = request.description.clone();

        let file_patterns_json = if let Some(ref patterns) = request.file_patterns {
            if patterns.is_empty() {
                return Err(AppError::ValidationError("At least one file pattern is required".to_string()));
            }
            for pattern in patterns {
                super::pattern_matcher::validate_pattern(pattern)
                    .map_err(|e| AppError::ValidationError(format!("Invalid pattern '{}': {}", pattern, e)))?;
            }
            Some(serde_json::to_value(patterns)
                .map_err(|e| AppError::InternalError(format!("Failed to serialize file_patterns: {}", e)))?)
        } else {
            None
        };

        let target_node_type = request.target_node_type.as_ref().map(|v| {
            if v.trim().is_empty() {
                Err(AppError::ValidationError("Target node type cannot be empty".to_string()))
            } else {
                Ok(v.clone())
            }
        }).transpose()?;

        let extraction_prompt = request.extraction_prompt.as_ref().map(|v| {
            if v.trim().is_empty() {
                Err(AppError::ValidationError("Extraction prompt cannot be empty".to_string()))
            } else {
                Ok(v.clone())
            }
        }).transpose()?;

        let output_fields_json = if let Some(ref fields) = request.output_fields {
            self.validate_output_fields(fields)?;
            Some(serde_json::to_value(fields)
                .map_err(|e| AppError::InternalError(format!("Failed to serialize output_fields: {}", e)))?)
        } else {
            None
        };

        let (edge_rules_json, edge_rules_set_null) = if let Some(ref rules) = request.edge_rules {
            let output_fields = request.output_fields.as_ref()
                .unwrap_or(&existing.output_fields);
            self.validate_edge_rules(rules, output_fields)?;
            if rules.is_empty() {
                (None, true)
            } else {
                (Some(serde_json::to_value(rules)
                    .map_err(|e| AppError::InternalError(format!("Failed to serialize edge_rules: {}", e)))?), false)
            }
        } else {
            (None, false)
        };

        // Check if there are any updates
        let has_updates = rule_name.is_some()
            || description.is_some()
            || file_patterns_json.is_some()
            || target_node_type.is_some()
            || extraction_prompt.is_some()
            || output_fields_json.is_some()
            || edge_rules_json.is_some()
            || edge_rules_set_null
            || request.priority.is_some()
            || request.is_active.is_some();

        if !has_updates {
            return Ok(existing);
        }

        // Use a simpler approach: full update query with COALESCE-style logic
        sqlx::query(
            r#"UPDATE dynamic_node_types SET
                rule_name = COALESCE(?, rule_name),
                description = COALESCE(?, description),
                file_patterns = COALESCE(?, file_patterns),
                target_node_type = COALESCE(?, target_node_type),
                extraction_prompt = COALESCE(?, extraction_prompt),
                output_fields = COALESCE(?, output_fields),
                edge_rules = CASE
                    WHEN ? = TRUE THEN NULL
                    WHEN ? IS NOT NULL THEN ?
                    ELSE edge_rules
                END,
                priority = COALESCE(?, priority),
                is_active = COALESCE(?, is_active),
                updated_at = ?
            WHERE id = ?"#
        )
        .bind(rule_name)
        .bind(description)
        .bind(file_patterns_json)
        .bind(target_node_type)
        .bind(extraction_prompt)
        .bind(output_fields_json)
        .bind(edge_rules_set_null)
        .bind(&edge_rules_json)
        .bind(&edge_rules_json)
        .bind(request.priority)
        .bind(request.is_active)
        .bind(now)
        .bind(id)
        .execute(&self.db_pool)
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

    /// Validate output field definitions (P9-033: with nested schema support).
    ///
    /// Validates:
    /// - Field names are non-empty and unique at each level
    /// - Nested field depth doesn't exceed MAX_NESTING_DEPTH (5)
    /// - Nested fields also pass validation recursively
    fn validate_output_fields(&self, fields: &[OutputFieldDef]) -> Result<(), AppError> {
        self.validate_output_fields_recursive(fields, "", 0)
    }

    /// Maximum allowed nesting depth for output fields
    const MAX_NESTING_DEPTH: usize = 5;

    /// Recursively validate output fields at any nesting level
    fn validate_output_fields_recursive(
        &self,
        fields: &[OutputFieldDef],
        parent_path: &str,
        depth: usize,
    ) -> Result<(), AppError> {
        // Check nesting depth
        if depth > Self::MAX_NESTING_DEPTH {
            return Err(AppError::ValidationError(
                format!(
                    "Output field nesting depth exceeds maximum of {} at '{}'",
                    Self::MAX_NESTING_DEPTH,
                    parent_path
                )
            ));
        }

        let mut field_names = std::collections::HashSet::new();

        for field in fields {
            let field_path = if parent_path.is_empty() {
                field.name.clone()
            } else {
                format!("{}.{}", parent_path, field.name)
            };

            // Field name is required
            if field.name.trim().is_empty() {
                return Err(AppError::ValidationError(
                    format!("Output field name is required at '{}'", parent_path)
                ));
            }

            // Field name must be unique at this level
            if !field_names.insert(&field.name) {
                return Err(AppError::ValidationError(
                    format!("Duplicate output field name: {}", field_path)
                ));
            }

            // Validate nested fields if present (P9-033)
            if let Some(nested_fields) = field.field_type.get_nested_fields() {
                if nested_fields.is_empty() {
                    return Err(AppError::ValidationError(
                        format!(
                            "Object schema at '{}' must have at least one field",
                            field_path
                        )
                    ));
                }
                self.validate_output_fields_recursive(nested_fields, &field_path, depth + 1)?;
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
    // P9-033: Updated to support nested schema validation

    const MAX_NESTING_DEPTH: usize = 5;

    fn validate_output_fields_test(fields: &[OutputFieldDef]) -> Result<(), AppError> {
        validate_output_fields_recursive_test(fields, "", 0)
    }

    fn validate_output_fields_recursive_test(
        fields: &[OutputFieldDef],
        parent_path: &str,
        depth: usize,
    ) -> Result<(), AppError> {
        if depth > MAX_NESTING_DEPTH {
            return Err(AppError::ValidationError(
                format!(
                    "Output field nesting depth exceeds maximum of {} at '{}'",
                    MAX_NESTING_DEPTH,
                    parent_path
                )
            ));
        }

        let mut field_names = std::collections::HashSet::new();

        for field in fields {
            let field_path = if parent_path.is_empty() {
                field.name.clone()
            } else {
                format!("{}.{}", parent_path, field.name)
            };

            if field.name.trim().is_empty() {
                return Err(AppError::ValidationError(
                    format!("Output field name is required at '{}'", parent_path)
                ));
            }
            if !field_names.insert(&field.name) {
                return Err(AppError::ValidationError(
                    format!("Duplicate output field name: {}", field_path)
                ));
            }

            // P9-033: Validate nested fields
            if let Some(nested_fields) = field.field_type.get_nested_fields() {
                if nested_fields.is_empty() {
                    return Err(AppError::ValidationError(
                        format!("Object schema at '{}' must have at least one field", field_path)
                    ));
                }
                validate_output_fields_recursive_test(nested_fields, &field_path, depth + 1)?;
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
            OutputFieldDef::string("", None, false),
        ];

        let result = validate_output_fields_test(&fields);
        assert!(result.is_err());
    }

    #[test]
    fn test_validate_output_fields_duplicate_names() {
        let fields = vec![
            OutputFieldDef::string("title", None, false),
            OutputFieldDef::string("title", None, false),
        ];

        let result = validate_output_fields_test(&fields);
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("Duplicate"));
    }

    #[test]
    fn test_validate_output_fields_valid() {
        let fields = vec![
            OutputFieldDef::string("title", Some("Page title"), true),
            OutputFieldDef::string_array("imports", None, false),
        ];

        let result = validate_output_fields_test(&fields);
        assert!(result.is_ok());
    }

    // =========================================================================
    // P9-033: Nested Schema Validation Tests
    // =========================================================================

    #[test]
    fn test_validate_nested_fields_valid() {
        let fields = vec![
            OutputFieldDef::object_with_schema(
                "endpoint",
                Some("API endpoint"),
                true,
                vec![
                    OutputFieldDef::string("path", None, true),
                    OutputFieldDef::string("method", None, true),
                ],
            ),
        ];

        let result = validate_output_fields_test(&fields);
        assert!(result.is_ok());
    }

    #[test]
    fn test_validate_nested_fields_empty_schema() {
        let fields = vec![
            OutputFieldDef::object_with_schema(
                "config",
                None,
                false,
                vec![], // Empty schema should fail
            ),
        ];

        let result = validate_output_fields_test(&fields);
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("must have at least one field"));
    }

    #[test]
    fn test_validate_nested_fields_duplicate_nested_names() {
        let fields = vec![
            OutputFieldDef::object_with_schema(
                "config",
                None,
                false,
                vec![
                    OutputFieldDef::string("name", None, true),
                    OutputFieldDef::string("name", None, false), // Duplicate
                ],
            ),
        ];

        let result = validate_output_fields_test(&fields);
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("Duplicate"));
    }

    #[test]
    fn test_validate_deeply_nested_valid() {
        // 3 levels of nesting (within limit of 5)
        let fields = vec![
            OutputFieldDef::object_with_schema(
                "level1",
                None,
                true,
                vec![
                    OutputFieldDef::object_with_schema(
                        "level2",
                        None,
                        true,
                        vec![
                            OutputFieldDef::object_with_schema(
                                "level3",
                                None,
                                true,
                                vec![
                                    OutputFieldDef::string("value", None, true),
                                ],
                            ),
                        ],
                    ),
                ],
            ),
        ];

        let result = validate_output_fields_test(&fields);
        assert!(result.is_ok());
    }

    #[test]
    fn test_validate_object_array_with_schema() {
        let fields = vec![
            OutputFieldDef::object_array_with_schema(
                "endpoints",
                Some("List of API endpoints"),
                true,
                vec![
                    OutputFieldDef::string("path", None, true),
                    OutputFieldDef::string("method", None, true),
                    OutputFieldDef::string_array("parameters", None, false),
                ],
            ),
        ];

        let result = validate_output_fields_test(&fields);
        assert!(result.is_ok());
    }

    #[test]
    fn test_validate_mixed_nested_and_simple() {
        let fields = vec![
            OutputFieldDef::string("name", Some("Controller name"), true),
            OutputFieldDef::string_array("dependencies", None, false),
            OutputFieldDef::object_array_with_schema(
                "endpoints",
                None,
                true,
                vec![
                    OutputFieldDef::string("path", None, true),
                    OutputFieldDef::object_with_schema(
                        "response",
                        None,
                        false,
                        vec![
                            OutputFieldDef::string("status", None, true),
                        ],
                    ),
                ],
            ),
        ];

        let result = validate_output_fields_test(&fields);
        assert!(result.is_ok());
    }

    #[test]
    fn test_validate_edge_rules_unknown_field() {
        let fields = vec![
            OutputFieldDef::string("title", None, false),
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
            OutputFieldDef::string_array("imports", None, false),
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
            OutputFieldDef::string_array("imports", None, false),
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
