//! Unit tests for TemplateValidationService and LLMOutputValidator.
//!
//! Tests cover:
//! - Template structure validation
//! - Handlebars placeholder detection
//! - LLM output validation against field definitions
//! - Type validation (simple, enum, array, object)
//! - Validation rules application

use serde_json::json;

use code_graph_rag::models::{
    EnrichmentTemplateResponse, FieldDefinition, FieldType, ValidationRule, ValidationRuleType,
};
use code_graph_rag::services::template_validation_service::{
    LLMOutputValidator, TemplateValidationService,
};

// ============================================================================
// Test Data Helpers
// ============================================================================

/// Create a valid template for testing
fn create_valid_template() -> EnrichmentTemplateResponse {
    EnrichmentTemplateResponse {
        id: "test_001".to_string(),
        project_id: "project_001".to_string(),
        entity_type: "Class".to_string(),
        entity_types: Some(vec!["Class".to_string()]),
        template_name: "Test Template".to_string(),
        template_version: "1.0.0".to_string(),
        system_prompt: Some("You are a code analyzer.".to_string()),
        prompt_template: r#"Analyze the following class:

{{system_prompt}}

Class Name: {{class_name}}
Qualified Name: {{qualified_name}}
File: {{file_path}}

Source Code:
```{{language}}
{{source_code}}
```"#
            .to_string(),
        required_fields: vec![
            FieldDefinition {
                field_name: "business_purpose".to_string(),
                field_type: FieldType::Simple("String".to_string()),
                description: "Business purpose of the class".to_string(),
                is_required: true,
                default_value: None,
                example: Some(json!("Handles user authentication")),
            },
            FieldDefinition {
                field_name: "layer".to_string(),
                field_type: FieldType::Enum {
                    Enum: vec![
                        "Controller".to_string(),
                        "Service".to_string(),
                        "Repository".to_string(),
                    ],
                },
                description: "Architectural layer".to_string(),
                is_required: true,
                default_value: None,
                example: Some(json!("Service")),
            },
        ],
        system_required_fields: None,
        custom_fields: None,
        validation_rules: None,
        output_fields: None,
        edge_rules: None,
        is_active: true,
        is_system: false,
        priority: 50,
        match_condition: None,
        description: None,
        node_classifications: None,
        override_existing: false,
        created_at: "2024-01-01T00:00:00Z".to_string(),
        updated_at: "2024-01-01T00:00:00Z".to_string(),
    }
}

/// Create a template with validation rules
fn create_template_with_rules() -> EnrichmentTemplateResponse {
    let mut template = create_valid_template();
    template.validation_rules = Some(vec![
        ValidationRule {
            field_name: "business_purpose".to_string(),
            rule_type: ValidationRuleType::NotEmpty,
            error_message: Some("Business purpose cannot be empty".to_string()),
        },
        ValidationRule {
            field_name: "business_purpose".to_string(),
            rule_type: ValidationRuleType::Length {
                min: Some(10),
                max: Some(500),
            },
            error_message: Some("Business purpose must be between 10 and 500 characters".to_string()),
        },
    ]);
    template
}

// ============================================================================
// Template Validation Tests
// ============================================================================

#[test]
fn test_validate_valid_template() {
    let service = TemplateValidationService::new();
    let template = create_valid_template();

    let result = service.validate_template(&template);

    assert!(result.is_valid);
    assert!(result.errors.is_empty());
}

#[test]
fn test_validate_template_empty_name() {
    let service = TemplateValidationService::new();
    let mut template = create_valid_template();
    template.template_name = "".to_string();

    let result = service.validate_template(&template);

    assert!(!result.is_valid);
    assert!(result.errors.iter().any(|e| e.code == "EMPTY_NAME"));
}

#[test]
fn test_validate_template_empty_prompt() {
    let service = TemplateValidationService::new();
    let mut template = create_valid_template();
    template.prompt_template = "".to_string();

    let result = service.validate_template(&template);

    assert!(!result.is_valid);
    assert!(result.errors.iter().any(|e| e.code == "EMPTY_PROMPT"));
}

#[test]
fn test_validate_template_no_fields() {
    let service = TemplateValidationService::new();
    let mut template = create_valid_template();
    template.required_fields = vec![];

    let result = service.validate_template(&template);

    assert!(!result.is_valid);
    assert!(result.errors.iter().any(|e| e.code == "NO_FIELDS"));
}

#[test]
fn test_validate_template_empty_field_name() {
    let service = TemplateValidationService::new();
    let mut template = create_valid_template();
    template.required_fields[0].field_name = "".to_string();

    let result = service.validate_template(&template);

    assert!(!result.is_valid);
    assert!(result.errors.iter().any(|e| e.code == "EMPTY_FIELD_NAME"));
}

#[test]
fn test_validate_template_invalid_simple_type() {
    let service = TemplateValidationService::new();
    let mut template = create_valid_template();
    template.required_fields[0].field_type = FieldType::Simple("InvalidType".to_string());

    let result = service.validate_template(&template);

    assert!(!result.is_valid);
    assert!(result.errors.iter().any(|e| e.code == "INVALID_SIMPLE_TYPE"));
}

#[test]
fn test_validate_template_empty_enum() {
    let service = TemplateValidationService::new();
    let mut template = create_valid_template();
    template.required_fields[1].field_type = FieldType::Enum { Enum: vec![] };

    let result = service.validate_template(&template);

    assert!(!result.is_valid);
    assert!(result.errors.iter().any(|e| e.code == "EMPTY_ENUM"));
}

// ============================================================================
// Placeholder Detection Tests
// ============================================================================

#[test]
fn test_detect_placeholders() {
    let service = TemplateValidationService::new();
    let template = create_valid_template();

    let result = service.validate_template(&template);

    assert!(result.detected_placeholders.contains(&"system_prompt".to_string()));
    assert!(result.detected_placeholders.contains(&"class_name".to_string()));
    assert!(result.detected_placeholders.contains(&"qualified_name".to_string()));
    assert!(result.detected_placeholders.contains(&"file_path".to_string()));
    assert!(result.detected_placeholders.contains(&"language".to_string()));
    assert!(result.detected_placeholders.contains(&"source_code".to_string()));
}

#[test]
fn test_missing_recommended_placeholders() {
    let service = TemplateValidationService::new();
    let mut template = create_valid_template();
    // Remove file_path from template
    template.prompt_template = "Analyze {{class_name}}".to_string();

    let result = service.validate_template(&template);

    // Should have warnings for missing recommended placeholders
    assert!(!result.warnings.is_empty());
    assert!(result
        .warnings
        .iter()
        .any(|w| w.code == "MISSING_PLACEHOLDER"));
}

// ============================================================================
// Handlebars Syntax Validation Tests
// ============================================================================

#[test]
fn test_unmatched_braces() {
    let service = TemplateValidationService::new();
    let mut template = create_valid_template();
    template.prompt_template = "{{variable without closing".to_string();

    let result = service.validate_template(&template);

    assert!(!result.is_valid);
    assert!(result.errors.iter().any(|e| e.code == "UNMATCHED_BRACES"));
}

#[test]
fn test_unmatched_each_blocks() {
    let service = TemplateValidationService::new();
    let mut template = create_valid_template();
    template.prompt_template = "{{#each items}}item{{/each}} {{#each more}}no closing".to_string();

    let result = service.validate_template(&template);

    assert!(!result.is_valid);
    assert!(result.errors.iter().any(|e| e.code == "UNMATCHED_EACH"));
}

#[test]
fn test_unmatched_if_blocks() {
    let service = TemplateValidationService::new();
    let mut template = create_valid_template();
    template.prompt_template = "{{#if condition}}content".to_string();

    let result = service.validate_template(&template);

    assert!(!result.is_valid);
    assert!(result.errors.iter().any(|e| e.code == "UNMATCHED_IF"));
}

// ============================================================================
// Validation Rules Tests
// ============================================================================

#[test]
fn test_validation_rule_references_valid_field() {
    let service = TemplateValidationService::new();
    let template = create_template_with_rules();

    let result = service.validate_template(&template);

    // business_purpose exists, so no INVALID_RULE_FIELD error
    assert!(!result.errors.iter().any(|e| e.code == "INVALID_RULE_FIELD"));
}

#[test]
fn test_validation_rule_references_invalid_field() {
    let service = TemplateValidationService::new();
    let mut template = create_valid_template();
    template.validation_rules = Some(vec![ValidationRule {
        field_name: "nonexistent_field".to_string(),
        rule_type: ValidationRuleType::NotEmpty,
        error_message: None,
    }]);

    let result = service.validate_template(&template);

    assert!(!result.is_valid);
    assert!(result
        .errors
        .iter()
        .any(|e| e.code == "INVALID_RULE_FIELD"));
}

// ============================================================================
// LLM Output Validation Tests - Basic
// ============================================================================

#[test]
fn test_validate_output_valid() {
    let validator = LLMOutputValidator::new();
    let template = create_valid_template();
    let output = json!({
        "business_purpose": "Handles user authentication and authorization",
        "layer": "Service"
    });

    let result = validator.validate_output(&output, &template);

    assert!(result.is_valid);
    assert!(result.missing_fields.is_empty());
    assert!(result.type_errors.is_empty());
    assert!(result.enum_errors.is_empty());
}

#[test]
fn test_validate_output_not_object() {
    let validator = LLMOutputValidator::new();
    let template = create_valid_template();
    let output = json!("not an object");

    let result = validator.validate_output(&output, &template);

    assert!(!result.is_valid);
    assert!(result.errors.iter().any(|e| e.code == "NOT_OBJECT"));
}

#[test]
fn test_validate_output_missing_required_field() {
    let validator = LLMOutputValidator::new();
    let template = create_valid_template();
    let output = json!({
        "business_purpose": "Test purpose"
        // missing "layer"
    });

    let result = validator.validate_output(&output, &template);

    assert!(!result.is_valid);
    assert!(result.missing_fields.contains(&"layer".to_string()));
}

#[test]
fn test_validate_output_null_required_field() {
    let validator = LLMOutputValidator::new();
    let template = create_valid_template();
    let output = json!({
        "business_purpose": null,
        "layer": "Service"
    });

    let result = validator.validate_output(&output, &template);

    assert!(!result.is_valid);
    assert!(result.missing_fields.contains(&"business_purpose".to_string()));
}

// ============================================================================
// LLM Output Validation Tests - Type Validation
// ============================================================================

#[test]
fn test_validate_output_wrong_type() {
    let validator = LLMOutputValidator::new();
    let template = create_valid_template();
    let output = json!({
        "business_purpose": 12345,  // should be string
        "layer": "Service"
    });

    let result = validator.validate_output(&output, &template);

    assert!(!result.is_valid);
    assert!(!result.type_errors.is_empty());
    assert_eq!(result.type_errors[0].field, "business_purpose");
    assert_eq!(result.type_errors[0].expected_type, "String");
}

#[test]
fn test_validate_output_invalid_enum() {
    let validator = LLMOutputValidator::new();
    let template = create_valid_template();
    let output = json!({
        "business_purpose": "Test purpose",
        "layer": "InvalidLayer"  // not in enum
    });

    let result = validator.validate_output(&output, &template);

    assert!(!result.is_valid);
    assert!(!result.enum_errors.is_empty());
    assert_eq!(result.enum_errors[0].field, "layer");
    assert_eq!(result.enum_errors[0].actual_value, "InvalidLayer");
}

#[test]
fn test_validate_output_valid_enum() {
    let validator = LLMOutputValidator::new();
    let template = create_valid_template();

    for layer in &["Controller", "Service", "Repository"] {
        let output = json!({
            "business_purpose": "Test purpose",
            "layer": layer
        });

        let result = validator.validate_output(&output, &template);
        assert!(result.is_valid, "Layer {} should be valid", layer);
    }
}

// ============================================================================
// LLM Output Validation Tests - Array Type
// ============================================================================

#[test]
fn test_validate_output_array_field() {
    let validator = LLMOutputValidator::new();
    let mut template = create_valid_template();
    template.required_fields.push(FieldDefinition {
        field_name: "patterns".to_string(),
        field_type: FieldType::Array {
            Array: "String".to_string(),
        },
        description: "Design patterns".to_string(),
        is_required: true,
        default_value: None,
        example: Some(json!(["Singleton"])),
    });

    let output = json!({
        "business_purpose": "Test",
        "layer": "Service",
        "patterns": ["Singleton", "Factory"]
    });

    let result = validator.validate_output(&output, &template);
    assert!(result.is_valid);
}

#[test]
fn test_validate_output_array_wrong_element_type() {
    let validator = LLMOutputValidator::new();
    let mut template = create_valid_template();
    template.required_fields.push(FieldDefinition {
        field_name: "numbers".to_string(),
        field_type: FieldType::Array {
            Array: "Integer".to_string(),
        },
        description: "Numbers".to_string(),
        is_required: true,
        default_value: None,
        example: Some(json!([1, 2, 3])),
    });

    let output = json!({
        "business_purpose": "Test",
        "layer": "Service",
        "numbers": [1, "two", 3]  // "two" is wrong type
    });

    let result = validator.validate_output(&output, &template);
    assert!(!result.is_valid);
    assert!(!result.type_errors.is_empty());
}

#[test]
fn test_validate_output_not_array() {
    let validator = LLMOutputValidator::new();
    let mut template = create_valid_template();
    template.required_fields.push(FieldDefinition {
        field_name: "items".to_string(),
        field_type: FieldType::Array {
            Array: "String".to_string(),
        },
        description: "Items".to_string(),
        is_required: true,
        default_value: None,
        example: None,
    });

    let output = json!({
        "business_purpose": "Test",
        "layer": "Service",
        "items": "not an array"
    });

    let result = validator.validate_output(&output, &template);
    assert!(!result.is_valid);
    assert!(result.type_errors.iter().any(|e| e.field == "items"));
}

// ============================================================================
// LLM Output Validation Tests - Object Type
// ============================================================================

#[test]
fn test_validate_output_nested_object() {
    let validator = LLMOutputValidator::new();
    let mut template = create_valid_template();
    template.required_fields.push(FieldDefinition {
        field_name: "metrics".to_string(),
        field_type: FieldType::Object {
            Object: vec![
                FieldDefinition {
                    field_name: "loc".to_string(),
                    field_type: FieldType::Simple("Integer".to_string()),
                    description: "Lines of code".to_string(),
                    is_required: true,
                    default_value: None,
                    example: Some(json!(100)),
                },
                FieldDefinition {
                    field_name: "complexity".to_string(),
                    field_type: FieldType::Simple("Integer".to_string()),
                    description: "Complexity".to_string(),
                    is_required: true,
                    default_value: None,
                    example: Some(json!(5)),
                },
            ],
        },
        description: "Metrics".to_string(),
        is_required: true,
        default_value: None,
        example: None,
    });

    let output = json!({
        "business_purpose": "Test",
        "layer": "Service",
        "metrics": {
            "loc": 150,
            "complexity": 5
        }
    });

    let result = validator.validate_output(&output, &template);
    assert!(result.is_valid);
}

#[test]
fn test_validate_output_nested_object_wrong_type() {
    let validator = LLMOutputValidator::new();
    let mut template = create_valid_template();
    template.required_fields.push(FieldDefinition {
        field_name: "metrics".to_string(),
        field_type: FieldType::Object {
            Object: vec![FieldDefinition {
                field_name: "loc".to_string(),
                field_type: FieldType::Simple("Integer".to_string()),
                description: "Lines of code".to_string(),
                is_required: true,
                default_value: None,
                example: None,
            }],
        },
        description: "Metrics".to_string(),
        is_required: true,
        default_value: None,
        example: None,
    });

    let output = json!({
        "business_purpose": "Test",
        "layer": "Service",
        "metrics": {
            "loc": "not a number"  // wrong type
        }
    });

    let result = validator.validate_output(&output, &template);
    assert!(!result.is_valid);
    assert!(result.type_errors.iter().any(|e| e.field.contains("loc")));
}

// ============================================================================
// LLM Output Validation Tests - Validation Rules
// ============================================================================

#[test]
fn test_validate_output_not_empty_rule_pass() {
    let validator = LLMOutputValidator::new();
    let template = create_template_with_rules();
    let output = json!({
        "business_purpose": "This is a valid purpose with enough characters",
        "layer": "Service"
    });

    let result = validator.validate_output(&output, &template);
    assert!(result.is_valid);
}

#[test]
fn test_validate_output_not_empty_rule_fail() {
    let validator = LLMOutputValidator::new();
    let template = create_template_with_rules();
    let output = json!({
        "business_purpose": "",  // empty, fails NotEmpty
        "layer": "Service"
    });

    let result = validator.validate_output(&output, &template);
    assert!(!result.is_valid);
    assert!(result
        .errors
        .iter()
        .any(|e| e.code == "VALIDATION_RULE_FAILED"));
}

#[test]
fn test_validate_output_length_rule_too_short() {
    let validator = LLMOutputValidator::new();
    let template = create_template_with_rules();
    let output = json!({
        "business_purpose": "Short",  // less than 10 chars
        "layer": "Service"
    });

    let result = validator.validate_output(&output, &template);
    assert!(!result.is_valid);
    assert!(result
        .errors
        .iter()
        .any(|e| e.code == "VALIDATION_RULE_FAILED"));
}

#[test]
fn test_validate_output_range_rule() {
    let validator = LLMOutputValidator::new();
    let mut template = create_valid_template();
    template.required_fields.push(FieldDefinition {
        field_name: "complexity_score".to_string(),
        field_type: FieldType::Simple("Integer".to_string()),
        description: "Complexity score".to_string(),
        is_required: true,
        default_value: None,
        example: None,
    });
    template.validation_rules = Some(vec![ValidationRule {
        field_name: "complexity_score".to_string(),
        rule_type: ValidationRuleType::Range {
            min: Some(1.0),
            max: Some(10.0),
        },
        error_message: Some("Complexity must be between 1 and 10".to_string()),
    }]);

    // Valid range
    let output = json!({
        "business_purpose": "Test purpose",
        "layer": "Service",
        "complexity_score": 5
    });
    let result = validator.validate_output(&output, &template);
    assert!(result.is_valid);

    // Out of range
    let output = json!({
        "business_purpose": "Test purpose",
        "layer": "Service",
        "complexity_score": 15
    });
    let result = validator.validate_output(&output, &template);
    assert!(!result.is_valid);
}

#[test]
fn test_validate_output_array_length_rule() {
    let validator = LLMOutputValidator::new();
    let mut template = create_valid_template();
    template.required_fields.push(FieldDefinition {
        field_name: "tags".to_string(),
        field_type: FieldType::Array {
            Array: "String".to_string(),
        },
        description: "Tags".to_string(),
        is_required: true,
        default_value: None,
        example: None,
    });
    template.validation_rules = Some(vec![ValidationRule {
        field_name: "tags".to_string(),
        rule_type: ValidationRuleType::ArrayLength {
            min: Some(1),
            max: Some(5),
        },
        error_message: Some("Must have 1-5 tags".to_string()),
    }]);

    // Valid
    let output = json!({
        "business_purpose": "Test",
        "layer": "Service",
        "tags": ["tag1", "tag2"]
    });
    let result = validator.validate_output(&output, &template);
    assert!(result.is_valid);

    // Too many
    let output = json!({
        "business_purpose": "Test",
        "layer": "Service",
        "tags": ["1", "2", "3", "4", "5", "6"]
    });
    let result = validator.validate_output(&output, &template);
    assert!(!result.is_valid);
}

// ============================================================================
// Parse and Validate Tests
// ============================================================================

#[test]
fn test_parse_and_validate_plain_json() {
    let validator = LLMOutputValidator::new();
    let template = create_valid_template();
    let json_str = r#"{"business_purpose": "Test", "layer": "Service"}"#;

    let result = validator.parse_and_validate(json_str, &template);
    assert!(result.is_ok());
    assert!(result.unwrap().is_valid);
}

#[test]
fn test_parse_and_validate_markdown_wrapped() {
    let validator = LLMOutputValidator::new();
    let template = create_valid_template();
    let json_str = r#"```json
{"business_purpose": "Test purpose here", "layer": "Service"}
```"#;

    let result = validator.parse_and_validate(json_str, &template);
    assert!(result.is_ok());
    assert!(result.unwrap().is_valid);
}

#[test]
fn test_parse_and_validate_invalid_json() {
    let validator = LLMOutputValidator::new();
    let template = create_valid_template();
    let json_str = "not valid json {";

    let result = validator.parse_and_validate(json_str, &template);
    assert!(result.is_err());
}

// ============================================================================
// Normalized Output Tests
// ============================================================================

#[test]
fn test_normalized_output_with_defaults() {
    let validator = LLMOutputValidator::new();
    let mut template = create_valid_template();
    template.required_fields.push(FieldDefinition {
        field_name: "patterns".to_string(),
        field_type: FieldType::Array {
            Array: "String".to_string(),
        },
        description: "Design patterns".to_string(),
        is_required: false,
        default_value: Some(json!([])),
        example: None,
    });

    let output = json!({
        "business_purpose": "Test",
        "layer": "Service"
        // patterns not provided, should use default
    });

    let result = validator.validate_output(&output, &template);
    assert!(result.is_valid);
    assert!(result.normalized_output.is_some());

    let normalized = result.normalized_output.unwrap();
    assert!(normalized.get("patterns").is_some());
    assert_eq!(normalized.get("patterns").unwrap(), &json!([]));
}

// ============================================================================
// System Required Fields Validation Tests
// ============================================================================

/// Create a template with system required fields for testing
fn create_template_with_system_fields() -> EnrichmentTemplateResponse {
    let mut template = create_valid_template();
    template.required_fields = vec![
        FieldDefinition {
            field_name: "summary".to_string(),
            field_type: FieldType::Simple("String".to_string()),
            description: "Summary of the entity".to_string(),
            is_required: true,
            default_value: None,
            example: None,
        },
        FieldDefinition {
            field_name: "keywords".to_string(),
            field_type: FieldType::Array {
                Array: "String".to_string(),
            },
            description: "Keywords for search".to_string(),
            is_required: true,
            default_value: None,
            example: None,
        },
        FieldDefinition {
            field_name: "business_domain".to_string(),
            field_type: FieldType::Simple("String".to_string()),
            description: "Business domain classification".to_string(),
            is_required: true,
            default_value: None,
            example: None,
        },
        FieldDefinition {
            field_name: "custom_field".to_string(),
            field_type: FieldType::Simple("String".to_string()),
            description: "A custom field that can be removed".to_string(),
            is_required: false,
            default_value: None,
            example: None,
        },
    ];
    template
}

#[test]
fn test_validate_system_required_fields_all_present() {
    let service = TemplateValidationService::new();
    let template = create_template_with_system_fields();
    let system_required = vec![
        "summary".to_string(),
        "keywords".to_string(),
        "business_domain".to_string(),
    ];

    let result = service.validate_system_required_fields(&template, &system_required);

    assert!(result.is_ok());
}

#[test]
fn test_validate_system_required_fields_missing_one() {
    let service = TemplateValidationService::new();
    let mut template = create_template_with_system_fields();
    // Remove summary field
    template.required_fields.retain(|f| f.field_name != "summary");

    let system_required = vec![
        "summary".to_string(),
        "keywords".to_string(),
        "business_domain".to_string(),
    ];

    let result = service.validate_system_required_fields(&template, &system_required);

    assert!(result.is_err());
    let errors = result.unwrap_err();
    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0].code, "MISSING_SYSTEM_REQUIRED_FIELD");
    assert_eq!(errors[0].field, Some("summary".to_string()));
}

#[test]
fn test_validate_system_required_fields_missing_multiple() {
    let service = TemplateValidationService::new();
    let mut template = create_template_with_system_fields();
    // Remove summary and keywords fields
    template.required_fields.retain(|f| {
        f.field_name != "summary" && f.field_name != "keywords"
    });

    let system_required = vec![
        "summary".to_string(),
        "keywords".to_string(),
        "business_domain".to_string(),
    ];

    let result = service.validate_system_required_fields(&template, &system_required);

    assert!(result.is_err());
    let errors = result.unwrap_err();
    assert_eq!(errors.len(), 2);

    let missing_fields: Vec<_> = errors.iter()
        .filter_map(|e| e.field.clone())
        .collect();
    assert!(missing_fields.contains(&"summary".to_string()));
    assert!(missing_fields.contains(&"keywords".to_string()));
}

#[test]
fn test_validate_system_required_fields_empty_system_required() {
    let service = TemplateValidationService::new();
    let mut template = create_template_with_system_fields();
    // Remove all fields - should pass because no system required fields
    template.required_fields = vec![];

    let system_required: Vec<String> = vec![];

    let result = service.validate_system_required_fields(&template, &system_required);

    assert!(result.is_ok());
}

#[test]
fn test_validate_system_required_fields_custom_fields_count() {
    let service = TemplateValidationService::new();
    let mut template = create_template_with_system_fields();
    // Remove summary from required_fields
    template.required_fields.retain(|f| f.field_name != "summary");
    // But add it to custom_fields
    template.custom_fields = Some(vec![
        FieldDefinition {
            field_name: "summary".to_string(),
            field_type: FieldType::Simple("String".to_string()),
            description: "Summary in custom fields".to_string(),
            is_required: true,
            default_value: None,
            example: None,
        },
    ]);

    let system_required = vec![
        "summary".to_string(),
        "keywords".to_string(),
        "business_domain".to_string(),
    ];

    // Should pass because summary is in custom_fields
    let result = service.validate_system_required_fields(&template, &system_required);

    assert!(result.is_ok());
}

// ============================================================================
// Template Update Validation Tests
// ============================================================================

#[test]
fn test_validate_template_update_no_changes() {
    let service = TemplateValidationService::new();

    // No update fields provided - should pass
    let result = service.validate_template_update(
        None,
        Some(&vec!["summary".to_string(), "keywords".to_string()]),
    );

    assert!(result.is_ok());
}

#[test]
fn test_validate_template_update_no_system_required() {
    let service = TemplateValidationService::new();
    let update_fields = vec![
        FieldDefinition {
            field_name: "any_field".to_string(),
            field_type: FieldType::Simple("String".to_string()),
            description: "Any field".to_string(),
            is_required: false,
            default_value: None,
            example: None,
        },
    ];

    // No system required fields - should pass
    let result = service.validate_template_update(
        Some(&update_fields),
        None,
    );

    assert!(result.is_ok());
}

#[test]
fn test_validate_template_update_all_required_present() {
    let service = TemplateValidationService::new();
    let system_required = vec![
        "summary".to_string(),
        "keywords".to_string(),
    ];
    let update_fields = vec![
        FieldDefinition {
            field_name: "summary".to_string(),
            field_type: FieldType::Simple("String".to_string()),
            description: "Summary".to_string(),
            is_required: true,
            default_value: None,
            example: None,
        },
        FieldDefinition {
            field_name: "keywords".to_string(),
            field_type: FieldType::Array { Array: "String".to_string() },
            description: "Keywords".to_string(),
            is_required: true,
            default_value: None,
            example: None,
        },
        FieldDefinition {
            field_name: "optional_field".to_string(),
            field_type: FieldType::Simple("String".to_string()),
            description: "Optional".to_string(),
            is_required: false,
            default_value: None,
            example: None,
        },
    ];

    let result = service.validate_template_update(
        Some(&update_fields),
        Some(&system_required),
    );

    assert!(result.is_ok());
}

#[test]
fn test_validate_template_update_missing_required() {
    let service = TemplateValidationService::new();
    let system_required = vec![
        "summary".to_string(),
        "keywords".to_string(),
    ];
    let update_fields = vec![
        FieldDefinition {
            field_name: "summary".to_string(),
            field_type: FieldType::Simple("String".to_string()),
            description: "Summary".to_string(),
            is_required: true,
            default_value: None,
            example: None,
        },
        // Missing keywords - should fail
    ];

    let result = service.validate_template_update(
        Some(&update_fields),
        Some(&system_required),
    );

    assert!(result.is_err());
    let errors = result.unwrap_err();
    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0].code, "MISSING_SYSTEM_REQUIRED_FIELD");
    assert!(errors[0].message.contains("keywords"));
}

#[test]
fn test_validate_template_update_empty_system_required() {
    let service = TemplateValidationService::new();
    let system_required: Vec<String> = vec![];
    let update_fields = vec![
        FieldDefinition {
            field_name: "any_field".to_string(),
            field_type: FieldType::Simple("String".to_string()),
            description: "Any".to_string(),
            is_required: false,
            default_value: None,
            example: None,
        },
    ];

    // Empty system required - should pass
    let result = service.validate_template_update(
        Some(&update_fields),
        Some(&system_required),
    );

    assert!(result.is_ok());
}

#[test]
fn test_validate_template_update_error_message_contains_field_name() {
    let service = TemplateValidationService::new();
    let system_required = vec!["critical_field".to_string()];
    let update_fields = vec![];

    let result = service.validate_template_update(
        Some(&update_fields),
        Some(&system_required),
    );

    assert!(result.is_err());
    let errors = result.unwrap_err();
    assert_eq!(errors.len(), 1);
    assert!(errors[0].message.contains("critical_field"));
    assert!(errors[0].message.contains("Cannot remove"));
}
