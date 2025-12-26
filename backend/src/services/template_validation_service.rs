//! Template Validation Service (P5-032, P5-033)
//!
//! This module provides validation for:
//! - Enrichment template structure and placeholders (P5-032)
//! - LLM output against FieldDefinition schema (P5-033)

use regex::Regex;
use serde_json::Value;
use std::collections::{HashMap, HashSet};

use crate::error::AppError;
use crate::models::{
    EnrichmentTemplateResponse, FieldDefinition, FieldType, ValidationRule, ValidationRuleType,
};

// ============================================================================
// VALIDATION RESULT TYPES
// ============================================================================

/// Result of template validation
#[derive(Debug, Clone, serde::Serialize)]
pub struct TemplateValidationResult {
    /// Is the template valid?
    pub is_valid: bool,
    /// Validation errors
    pub errors: Vec<ValidationError>,
    /// Validation warnings
    pub warnings: Vec<ValidationWarning>,
    /// Detected placeholders in the template
    pub detected_placeholders: Vec<String>,
    /// Required placeholders that are missing
    pub missing_placeholders: Vec<String>,
}

/// Validation error
#[derive(Debug, Clone, serde::Serialize)]
pub struct ValidationError {
    pub code: String,
    pub message: String,
    pub field: Option<String>,
    pub location: Option<String>,
}

/// Validation warning (non-fatal)
#[derive(Debug, Clone, serde::Serialize)]
pub struct ValidationWarning {
    pub code: String,
    pub message: String,
    pub suggestion: Option<String>,
}

/// Result of LLM output validation
#[derive(Debug, Clone, serde::Serialize)]
pub struct OutputValidationResult {
    /// Is the output valid?
    pub is_valid: bool,
    /// Validation errors
    pub errors: Vec<ValidationError>,
    /// Missing required fields
    pub missing_fields: Vec<String>,
    /// Fields with invalid types
    pub type_errors: Vec<TypeValidationError>,
    /// Fields with invalid enum values
    pub enum_errors: Vec<EnumValidationError>,
    /// Validated and normalized output
    pub normalized_output: Option<Value>,
}

/// Type validation error
#[derive(Debug, Clone, serde::Serialize)]
pub struct TypeValidationError {
    pub field: String,
    pub expected_type: String,
    pub actual_type: String,
    pub value: Value,
}

/// Enum validation error
#[derive(Debug, Clone, serde::Serialize)]
pub struct EnumValidationError {
    pub field: String,
    pub allowed_values: Vec<String>,
    pub actual_value: String,
}

// ============================================================================
// TEMPLATE VALIDATION SERVICE (P5-032)
// ============================================================================

/// Template validation service
#[derive(Clone)]
pub struct TemplateValidationService {
    /// Required placeholders for each entity type
    required_placeholders: HashMap<String, Vec<String>>,
}

impl Default for TemplateValidationService {
    fn default() -> Self {
        Self::new()
    }
}

impl TemplateValidationService {
    /// Create a new TemplateValidationService
    pub fn new() -> Self {
        let mut required_placeholders = HashMap::new();

        // Class templates require these placeholders
        required_placeholders.insert(
            "Class".to_string(),
            vec![
                "system_prompt".to_string(),
                "class_name".to_string(),
                "qualified_name".to_string(),
                "file_path".to_string(),
                "language".to_string(),
                "source_code".to_string(),
            ],
        );

        // Method templates require these placeholders
        required_placeholders.insert(
            "Method".to_string(),
            vec![
                "system_prompt".to_string(),
                "method_name".to_string(),
                "class_name".to_string(),
                "qualified_name".to_string(),
                "file_path".to_string(),
                "language".to_string(),
                "source_code".to_string(),
            ],
        );

        // Module templates require these placeholders
        required_placeholders.insert(
            "Module".to_string(),
            vec![
                "system_prompt".to_string(),
                "module_name".to_string(),
                "qualified_name".to_string(),
                "file_path".to_string(),
                "language".to_string(),
            ],
        );

        Self {
            required_placeholders,
        }
    }

    /// Validate an enrichment template
    pub fn validate_template(
        &self,
        template: &EnrichmentTemplateResponse,
    ) -> TemplateValidationResult {
        let mut errors = Vec::new();
        let mut warnings = Vec::new();

        // 1. Validate template name
        if template.template_name.trim().is_empty() {
            errors.push(ValidationError {
                code: "EMPTY_NAME".to_string(),
                message: "Template name cannot be empty".to_string(),
                field: Some("template_name".to_string()),
                location: None,
            });
        }

        // 2. Validate prompt template
        if template.prompt_template.trim().is_empty() {
            errors.push(ValidationError {
                code: "EMPTY_PROMPT".to_string(),
                message: "Prompt template cannot be empty".to_string(),
                field: Some("prompt_template".to_string()),
                location: None,
            });
        }

        // 3. Validate required fields
        if template.required_fields.is_empty() {
            errors.push(ValidationError {
                code: "NO_FIELDS".to_string(),
                message: "At least one required field must be defined".to_string(),
                field: Some("required_fields".to_string()),
                location: None,
            });
        }

        // 4. Validate each field definition
        for (idx, field) in template.required_fields.iter().enumerate() {
            self.validate_field_definition(field, idx, &mut errors, &mut warnings);
        }

        if let Some(ref custom_fields) = template.custom_fields {
            for (idx, field) in custom_fields.iter().enumerate() {
                self.validate_field_definition(field, idx, &mut errors, &mut warnings);
            }
        }

        // 5. Validate Handlebars placeholders
        let detected_placeholders = self.extract_placeholders(&template.prompt_template);
        let required = self
            .required_placeholders
            .get(&template.entity_type)
            .cloned()
            .unwrap_or_default();

        let missing_placeholders: Vec<String> = required
            .iter()
            .filter(|p| !detected_placeholders.contains(*p))
            .cloned()
            .collect();

        for missing in &missing_placeholders {
            warnings.push(ValidationWarning {
                code: "MISSING_PLACEHOLDER".to_string(),
                message: format!("Recommended placeholder '{{{{{}}}}}' is missing", missing),
                suggestion: Some(format!(
                    "Add '{{{{{}}}}}' to your template for better context",
                    missing
                )),
            });
        }

        // 6. Validate Handlebars syntax
        self.validate_handlebars_syntax(&template.prompt_template, &mut errors);

        // 7. Validate validation rules if present
        if let Some(ref rules) = template.validation_rules {
            self.validate_validation_rules(rules, &template.required_fields, &mut errors);
        }

        TemplateValidationResult {
            is_valid: errors.is_empty(),
            errors,
            warnings,
            detected_placeholders,
            missing_placeholders,
        }
    }

    /// Validate a field definition
    fn validate_field_definition(
        &self,
        field: &FieldDefinition,
        idx: usize,
        errors: &mut Vec<ValidationError>,
        warnings: &mut Vec<ValidationWarning>,
    ) {
        // Check field name
        if field.field_name.trim().is_empty() {
            errors.push(ValidationError {
                code: "EMPTY_FIELD_NAME".to_string(),
                message: format!("Field {} has empty name", idx),
                field: Some(format!("required_fields[{}].field_name", idx)),
                location: None,
            });
        }

        // Check field name format (snake_case recommended)
        if !field.field_name.is_empty() && !is_valid_field_name(&field.field_name) {
            warnings.push(ValidationWarning {
                code: "INVALID_FIELD_NAME_FORMAT".to_string(),
                message: format!(
                    "Field name '{}' should use snake_case format",
                    field.field_name
                ),
                suggestion: Some(to_snake_case(&field.field_name)),
            });
        }

        // Check description
        if field.description.trim().is_empty() {
            warnings.push(ValidationWarning {
                code: "EMPTY_DESCRIPTION".to_string(),
                message: format!("Field '{}' has no description", field.field_name),
                suggestion: Some("Add a description to help the LLM understand what to extract".to_string()),
            });
        }

        // Validate field type
        self.validate_field_type(&field.field_type, &field.field_name, errors);
    }

    /// Validate field type
    fn validate_field_type(
        &self,
        field_type: &FieldType,
        field_name: &str,
        errors: &mut Vec<ValidationError>,
    ) {
        match field_type {
            FieldType::Simple(t) => {
                let valid_types = ["String", "Integer", "Float", "Boolean"];
                if !valid_types.contains(&t.as_str()) {
                    errors.push(ValidationError {
                        code: "INVALID_SIMPLE_TYPE".to_string(),
                        message: format!(
                            "Invalid type '{}' for field '{}'. Must be one of: {:?}",
                            t, field_name, valid_types
                        ),
                        field: Some(field_name.to_string()),
                        location: None,
                    });
                }
            }
            FieldType::Enum { Enum: values } => {
                if values.is_empty() {
                    errors.push(ValidationError {
                        code: "EMPTY_ENUM".to_string(),
                        message: format!("Enum for field '{}' has no values", field_name),
                        field: Some(field_name.to_string()),
                        location: None,
                    });
                }
            }
            FieldType::Array { Array: inner } => {
                let valid_inner = ["String", "Integer", "Float", "Boolean"];
                if !valid_inner.contains(&inner.as_str()) {
                    errors.push(ValidationError {
                        code: "INVALID_ARRAY_TYPE".to_string(),
                        message: format!(
                            "Invalid array element type '{}' for field '{}'",
                            inner, field_name
                        ),
                        field: Some(field_name.to_string()),
                        location: None,
                    });
                }
            }
            FieldType::Object { Object: fields } => {
                for nested in fields {
                    self.validate_field_type(&nested.field_type, &nested.field_name, errors);
                }
            }
        }
    }

    /// Extract Handlebars placeholders from template
    fn extract_placeholders(&self, template: &str) -> Vec<String> {
        let re = Regex::new(r"\{\{([^{}#/]+?)\}\}").unwrap();
        let mut placeholders = HashSet::new();

        for cap in re.captures_iter(template) {
            let placeholder = cap[1].trim();
            // Handle nested access like "this.name"
            let base = placeholder.split('.').next().unwrap_or(placeholder);
            if base != "this" {
                placeholders.insert(placeholder.to_string());
            }
        }

        placeholders.into_iter().collect()
    }

    /// Validate Handlebars syntax
    fn validate_handlebars_syntax(&self, template: &str, errors: &mut Vec<ValidationError>) {
        // Check for unmatched {{ or }}
        let open_count = template.matches("{{").count();
        let close_count = template.matches("}}").count();

        if open_count != close_count {
            errors.push(ValidationError {
                code: "UNMATCHED_BRACES".to_string(),
                message: format!(
                    "Unmatched braces: {} opening '{{{{' and {} closing '}}}}'",
                    open_count, close_count
                ),
                field: Some("prompt_template".to_string()),
                location: None,
            });
        }

        // Check for unmatched #each blocks
        let each_open = template.matches("{{#each").count();
        let each_close = template.matches("{{/each}}").count();

        if each_open != each_close {
            errors.push(ValidationError {
                code: "UNMATCHED_EACH".to_string(),
                message: format!(
                    "Unmatched {{{{#each}} blocks: {} opening and {} closing",
                    each_open, each_close
                ),
                field: Some("prompt_template".to_string()),
                location: None,
            });
        }

        // Check for unmatched #if blocks
        let if_open = template.matches("{{#if").count();
        let if_close = template.matches("{{/if}}").count();

        if if_open != if_close {
            errors.push(ValidationError {
                code: "UNMATCHED_IF".to_string(),
                message: format!(
                    "Unmatched {{{{#if}} blocks: {} opening and {} closing",
                    if_open, if_close
                ),
                field: Some("prompt_template".to_string()),
                location: None,
            });
        }
    }

    /// Validate validation rules reference valid fields
    fn validate_validation_rules(
        &self,
        rules: &[ValidationRule],
        fields: &[FieldDefinition],
        errors: &mut Vec<ValidationError>,
    ) {
        let field_names: HashSet<_> = fields.iter().map(|f| f.field_name.as_str()).collect();

        for rule in rules {
            if !field_names.contains(rule.field_name.as_str()) {
                errors.push(ValidationError {
                    code: "INVALID_RULE_FIELD".to_string(),
                    message: format!(
                        "Validation rule references unknown field '{}'",
                        rule.field_name
                    ),
                    field: Some("validation_rules".to_string()),
                    location: None,
                });
            }
        }
    }

    /// Validate that system required fields are present in the template.
    /// When customizing a template, users cannot remove system required fields.
    ///
    /// # Arguments
    /// * `template` - The template being validated/updated
    /// * `system_required_fields` - List of field names that cannot be removed
    ///
    /// # Returns
    /// * `Ok(())` if all system required fields are present
    /// * `Err(ValidationError)` with details of missing fields
    pub fn validate_system_required_fields(
        &self,
        template: &EnrichmentTemplateResponse,
        system_required_fields: &[String],
    ) -> Result<(), Vec<ValidationError>> {
        if system_required_fields.is_empty() {
            return Ok(());
        }

        let mut errors = Vec::new();

        // Get all field names from both required_fields and custom_fields
        let mut all_field_names: HashSet<String> = template
            .required_fields
            .iter()
            .map(|f| f.field_name.clone())
            .collect();

        if let Some(ref custom_fields) = template.custom_fields {
            for field in custom_fields {
                all_field_names.insert(field.field_name.clone());
            }
        }

        // Check each system required field is present
        for required_field in system_required_fields {
            if !all_field_names.contains(required_field) {
                errors.push(ValidationError {
                    code: "MISSING_SYSTEM_REQUIRED_FIELD".to_string(),
                    message: format!(
                        "System required field '{}' cannot be removed from template. This field is required for data consistency.",
                        required_field
                    ),
                    field: Some(required_field.clone()),
                    location: Some("required_fields".to_string()),
                });
            }
        }

        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors)
        }
    }

    /// Validate template update against system required fields.
    /// This is a convenience method for validating a template update request.
    ///
    /// # Arguments
    /// * `current_template` - The existing template
    /// * `update_fields` - The fields from the update request (if provided)
    /// * `system_required_fields` - List of field names that cannot be removed
    ///
    /// # Returns
    /// * `Ok(())` if the update is valid
    /// * `Err(ValidationError)` with details of missing fields
    pub fn validate_template_update(
        &self,
        update_fields: Option<&Vec<FieldDefinition>>,
        system_required_fields: Option<&Vec<String>>,
    ) -> Result<(), Vec<ValidationError>> {
        // If no system required fields, no validation needed
        let required = match system_required_fields {
            Some(fields) if !fields.is_empty() => fields,
            _ => return Ok(()),
        };

        // If no update to fields, no validation needed
        let new_fields = match update_fields {
            Some(fields) => fields,
            None => return Ok(()),
        };

        let mut errors = Vec::new();

        // Get all field names from the update
        let new_field_names: HashSet<&str> = new_fields
            .iter()
            .map(|f| f.field_name.as_str())
            .collect();

        // Check each system required field is present in the update
        for required_field in required {
            if !new_field_names.contains(required_field.as_str()) {
                errors.push(ValidationError {
                    code: "MISSING_SYSTEM_REQUIRED_FIELD".to_string(),
                    message: format!(
                        "Cannot remove system required field '{}'. This field is essential for enrichment data consistency and cannot be removed when customizing the template.",
                        required_field
                    ),
                    field: Some(required_field.clone()),
                    location: Some("required_fields".to_string()),
                });
            }
        }

        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors)
        }
    }
}

// ============================================================================
// LLM OUTPUT VALIDATION (P5-033)
// ============================================================================

/// LLM Output Validator
#[derive(Clone, Default)]
pub struct LLMOutputValidator;

impl LLMOutputValidator {
    /// Create a new LLMOutputValidator
    pub fn new() -> Self {
        Self
    }

    /// Validate LLM output against field definitions
    pub fn validate_output(
        &self,
        output: &Value,
        template: &EnrichmentTemplateResponse,
    ) -> OutputValidationResult {
        let mut errors = Vec::new();
        let mut missing_fields = Vec::new();
        let mut type_errors = Vec::new();
        let mut enum_errors = Vec::new();

        // Must be an object
        let obj = match output.as_object() {
            Some(o) => o,
            None => {
                errors.push(ValidationError {
                    code: "NOT_OBJECT".to_string(),
                    message: "LLM output must be a JSON object".to_string(),
                    field: None,
                    location: None,
                });
                return OutputValidationResult {
                    is_valid: false,
                    errors,
                    missing_fields,
                    type_errors,
                    enum_errors,
                    normalized_output: None,
                };
            }
        };

        // Validate required fields
        for field in &template.required_fields {
            self.validate_field(
                field,
                obj.get(&field.field_name),
                &mut errors,
                &mut missing_fields,
                &mut type_errors,
                &mut enum_errors,
            );
        }

        // Validate custom fields if present
        if let Some(ref custom_fields) = template.custom_fields {
            for field in custom_fields {
                self.validate_field(
                    field,
                    obj.get(&field.field_name),
                    &mut errors,
                    &mut missing_fields,
                    &mut type_errors,
                    &mut enum_errors,
                );
            }
        }

        // Apply validation rules if present
        if let Some(ref rules) = template.validation_rules {
            for rule in rules {
                if let Some(value) = obj.get(&rule.field_name) {
                    self.apply_validation_rule(rule, value, &mut errors);
                }
            }
        }

        let is_valid = errors.is_empty()
            && missing_fields.is_empty()
            && type_errors.is_empty()
            && enum_errors.is_empty();

        // Normalize output (apply defaults for missing optional fields)
        let normalized = if is_valid {
            Some(self.normalize_output(output.clone(), template))
        } else {
            None
        };

        OutputValidationResult {
            is_valid,
            errors,
            missing_fields,
            type_errors,
            enum_errors,
            normalized_output: normalized,
        }
    }

    /// Validate a single field
    fn validate_field(
        &self,
        field: &FieldDefinition,
        value: Option<&Value>,
        errors: &mut Vec<ValidationError>,
        missing_fields: &mut Vec<String>,
        type_errors: &mut Vec<TypeValidationError>,
        enum_errors: &mut Vec<EnumValidationError>,
    ) {
        match value {
            None => {
                if field.is_required {
                    missing_fields.push(field.field_name.clone());
                }
            }
            Some(v) => {
                // Check for null
                if v.is_null() {
                    if field.is_required {
                        missing_fields.push(field.field_name.clone());
                    }
                    return;
                }

                // Validate type
                self.validate_type(&field.field_name, &field.field_type, v, type_errors, enum_errors);
            }
        }
    }

    /// Validate value type
    fn validate_type(
        &self,
        field_name: &str,
        expected_type: &FieldType,
        value: &Value,
        type_errors: &mut Vec<TypeValidationError>,
        enum_errors: &mut Vec<EnumValidationError>,
    ) {
        match expected_type {
            FieldType::Simple(t) => {
                let is_valid = match t.as_str() {
                    "String" => value.is_string(),
                    "Integer" => value.is_i64() || value.is_u64(),
                    "Float" => value.is_f64() || value.is_i64(),
                    "Boolean" => value.is_boolean(),
                    _ => true, // Unknown types pass through
                };

                if !is_valid {
                    type_errors.push(TypeValidationError {
                        field: field_name.to_string(),
                        expected_type: t.clone(),
                        actual_type: get_json_type(value),
                        value: value.clone(),
                    });
                }
            }
            FieldType::Enum { Enum: allowed } => {
                if let Some(s) = value.as_str() {
                    if !allowed.contains(&s.to_string()) {
                        enum_errors.push(EnumValidationError {
                            field: field_name.to_string(),
                            allowed_values: allowed.clone(),
                            actual_value: s.to_string(),
                        });
                    }
                } else {
                    type_errors.push(TypeValidationError {
                        field: field_name.to_string(),
                        expected_type: format!("Enum({:?})", allowed),
                        actual_type: get_json_type(value),
                        value: value.clone(),
                    });
                }
            }
            FieldType::Array { Array: inner } => {
                if let Some(arr) = value.as_array() {
                    for (idx, item) in arr.iter().enumerate() {
                        let inner_type = FieldType::Simple(inner.clone());
                        self.validate_type(
                            &format!("{}[{}]", field_name, idx),
                            &inner_type,
                            item,
                            type_errors,
                            enum_errors,
                        );
                    }
                } else {
                    type_errors.push(TypeValidationError {
                        field: field_name.to_string(),
                        expected_type: format!("Array<{}>", inner),
                        actual_type: get_json_type(value),
                        value: value.clone(),
                    });
                }
            }
            FieldType::Object { Object: fields } => {
                if let Some(obj) = value.as_object() {
                    for nested_field in fields {
                        if let Some(nested_value) = obj.get(&nested_field.field_name) {
                            self.validate_type(
                                &format!("{}.{}", field_name, nested_field.field_name),
                                &nested_field.field_type,
                                nested_value,
                                type_errors,
                                enum_errors,
                            );
                        } else if nested_field.is_required {
                            // Missing required nested field - handled elsewhere
                        }
                    }
                } else {
                    type_errors.push(TypeValidationError {
                        field: field_name.to_string(),
                        expected_type: "Object".to_string(),
                        actual_type: get_json_type(value),
                        value: value.clone(),
                    });
                }
            }
        }
    }

    /// Apply a validation rule
    fn apply_validation_rule(
        &self,
        rule: &ValidationRule,
        value: &Value,
        errors: &mut Vec<ValidationError>,
    ) {
        let is_valid = match &rule.rule_type {
            ValidationRuleType::NotEmpty => {
                if let Some(s) = value.as_str() {
                    !s.trim().is_empty()
                } else if let Some(arr) = value.as_array() {
                    !arr.is_empty()
                } else {
                    true
                }
            }
            ValidationRuleType::OneOf(allowed) => {
                if let Some(s) = value.as_str() {
                    allowed.contains(&s.to_string())
                } else {
                    true
                }
            }
            ValidationRuleType::Length { min, max } => {
                if let Some(s) = value.as_str() {
                    let len = s.len();
                    min.map_or(true, |m| len >= m) && max.map_or(true, |m| len <= m)
                } else {
                    true
                }
            }
            ValidationRuleType::Range { min, max } => {
                if let Some(n) = value.as_f64() {
                    min.map_or(true, |m| n >= m) && max.map_or(true, |m| n <= m)
                } else {
                    true
                }
            }
            ValidationRuleType::Pattern(pattern) => {
                if let Some(s) = value.as_str() {
                    Regex::new(pattern).map_or(true, |re| re.is_match(s))
                } else {
                    true
                }
            }
            ValidationRuleType::ArrayLength { min, max } => {
                if let Some(arr) = value.as_array() {
                    let len = arr.len();
                    min.map_or(true, |m| len >= m) && max.map_or(true, |m| len <= m)
                } else {
                    true
                }
            }
        };

        if !is_valid {
            errors.push(ValidationError {
                code: "VALIDATION_RULE_FAILED".to_string(),
                message: rule
                    .error_message
                    .clone()
                    .unwrap_or_else(|| format!("Validation failed for field '{}'", rule.field_name)),
                field: Some(rule.field_name.clone()),
                location: None,
            });
        }
    }

    /// Normalize output by applying defaults
    fn normalize_output(&self, mut output: Value, template: &EnrichmentTemplateResponse) -> Value {
        if let Some(obj) = output.as_object_mut() {
            // Apply defaults for missing optional fields
            for field in &template.required_fields {
                if !obj.contains_key(&field.field_name) {
                    if let Some(ref default) = field.default_value {
                        obj.insert(field.field_name.clone(), default.clone());
                    }
                }
            }

            if let Some(ref custom_fields) = template.custom_fields {
                for field in custom_fields {
                    if !obj.contains_key(&field.field_name) {
                        if let Some(ref default) = field.default_value {
                            obj.insert(field.field_name.clone(), default.clone());
                        }
                    }
                }
            }
        }

        output
    }

    /// Parse and validate JSON string from LLM
    pub fn parse_and_validate(
        &self,
        json_str: &str,
        template: &EnrichmentTemplateResponse,
    ) -> Result<OutputValidationResult, AppError> {
        // Try to extract JSON from possible markdown code blocks
        let clean_json = extract_json_from_response(json_str);

        // Parse JSON
        let value: Value = serde_json::from_str(&clean_json).map_err(|e| {
            AppError::BadRequest(format!("Invalid JSON from LLM: {}", e))
        })?;

        Ok(self.validate_output(&value, template))
    }
}

// ============================================================================
// HELPER FUNCTIONS
// ============================================================================

/// Check if field name follows valid naming convention
fn is_valid_field_name(name: &str) -> bool {
    let re = Regex::new(r"^[a-z][a-z0-9_]*$").unwrap();
    re.is_match(name)
}

/// Convert string to snake_case
fn to_snake_case(s: &str) -> String {
    let mut result = String::new();
    for (i, c) in s.chars().enumerate() {
        if c.is_uppercase() {
            if i > 0 {
                result.push('_');
            }
            result.push(c.to_ascii_lowercase());
        } else {
            result.push(c);
        }
    }
    result
}

/// Get JSON value type as string
fn get_json_type(value: &Value) -> String {
    match value {
        Value::Null => "null".to_string(),
        Value::Bool(_) => "boolean".to_string(),
        Value::Number(n) => {
            if n.is_i64() {
                "integer".to_string()
            } else {
                "float".to_string()
            }
        }
        Value::String(_) => "string".to_string(),
        Value::Array(_) => "array".to_string(),
        Value::Object(_) => "object".to_string(),
    }
}

/// Extract JSON from LLM response that might be wrapped in markdown
fn extract_json_from_response(response: &str) -> String {
    let trimmed = response.trim();

    // Check for markdown code blocks
    if trimmed.starts_with("```json") {
        if let Some(end) = trimmed.rfind("```") {
            let start = "```json".len();
            if end > start {
                return trimmed[start..end].trim().to_string();
            }
        }
    }

    if trimmed.starts_with("```") {
        if let Some(end) = trimmed.rfind("```") {
            // Find the end of the first line (after ```)
            if let Some(newline) = trimmed.find('\n') {
                if end > newline {
                    return trimmed[newline + 1..end].trim().to_string();
                }
            }
        }
    }

    // Return as-is if no code block found
    trimmed.to_string()
}

// ============================================================================
// TESTS
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_json_from_markdown() {
        let input = r#"```json
{"field": "value"}
```"#;
        assert_eq!(extract_json_from_response(input), r#"{"field": "value"}"#);
    }

    #[test]
    fn test_extract_json_plain() {
        let input = r#"{"field": "value"}"#;
        assert_eq!(extract_json_from_response(input), r#"{"field": "value"}"#);
    }

    #[test]
    fn test_is_valid_field_name() {
        assert!(is_valid_field_name("business_purpose"));
        assert!(is_valid_field_name("field1"));
        assert!(!is_valid_field_name("BusinessPurpose"));
        assert!(!is_valid_field_name("1field"));
        assert!(!is_valid_field_name("field-name"));
    }

    #[test]
    fn test_to_snake_case() {
        assert_eq!(to_snake_case("BusinessPurpose"), "business_purpose");
        assert_eq!(to_snake_case("featureCode"), "feature_code");
        assert_eq!(to_snake_case("already_snake"), "already_snake");
    }

    #[test]
    fn test_get_json_type() {
        assert_eq!(get_json_type(&Value::Null), "null");
        assert_eq!(get_json_type(&Value::Bool(true)), "boolean");
        assert_eq!(get_json_type(&serde_json::json!(42)), "integer");
        assert_eq!(get_json_type(&serde_json::json!(3.14)), "float");
        assert_eq!(get_json_type(&serde_json::json!("hello")), "string");
        assert_eq!(get_json_type(&serde_json::json!([1, 2, 3])), "array");
        assert_eq!(get_json_type(&serde_json::json!({"a": 1})), "object");
    }

    #[test]
    fn test_validate_simple_type() {
        let validator = LLMOutputValidator::new();
        let mut type_errors = Vec::new();
        let mut enum_errors = Vec::new();

        // Valid string
        validator.validate_type(
            "field",
            &FieldType::Simple("String".to_string()),
            &serde_json::json!("hello"),
            &mut type_errors,
            &mut enum_errors,
        );
        assert!(type_errors.is_empty());

        // Invalid - expected string, got number
        validator.validate_type(
            "field",
            &FieldType::Simple("String".to_string()),
            &serde_json::json!(42),
            &mut type_errors,
            &mut enum_errors,
        );
        assert_eq!(type_errors.len(), 1);
        assert_eq!(type_errors[0].expected_type, "String");
    }

    #[test]
    fn test_validate_enum() {
        let validator = LLMOutputValidator::new();
        let mut type_errors = Vec::new();
        let mut enum_errors = Vec::new();

        let enum_type = FieldType::Enum {
            Enum: vec!["Low".to_string(), "Medium".to_string(), "High".to_string()],
        };

        // Valid enum value
        validator.validate_type(
            "complexity",
            &enum_type,
            &serde_json::json!("Medium"),
            &mut type_errors,
            &mut enum_errors,
        );
        assert!(enum_errors.is_empty());

        // Invalid enum value
        validator.validate_type(
            "complexity",
            &enum_type,
            &serde_json::json!("VeryHigh"),
            &mut type_errors,
            &mut enum_errors,
        );
        assert_eq!(enum_errors.len(), 1);
        assert_eq!(enum_errors[0].actual_value, "VeryHigh");
    }
}
