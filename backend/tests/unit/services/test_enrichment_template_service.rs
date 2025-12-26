//! Unit tests for EnrichmentTemplateService models and utilities.
//!
//! Tests cover:
//! - Field type conversion
//! - Entity type handling
//! - Template response structure
//! - Field definition validation

use serde_json::json;

use code_graph_rag::models::{
    EnrichmentEntityType, EnrichmentTemplateResponse, FieldDefinition, FieldType,
};

// ============================================================================
// Test Data Helpers
// ============================================================================

/// Create a sample EnrichmentTemplateResponse for testing
fn create_sample_template() -> EnrichmentTemplateResponse {
    EnrichmentTemplateResponse {
        id: "template_001".to_string(),
        project_id: "project_001".to_string(),
        entity_type: "Class".to_string(),
        entity_types: Some(vec!["Class".to_string()]),
        template_name: "Class Enrichment".to_string(),
        template_version: "1.0.0".to_string(),
        system_prompt: Some("You are a code analyzer.".to_string()),
        prompt_template: r#"Analyze the following class:

{{system_prompt}}

Class Info:
{{#each features}}
- Feature: {{this.code}} - {{this.name}}
{{/each}}

Extract the following information in JSON format."#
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
                        "Entity".to_string(),
                        "Utility".to_string(),
                    ],
                },
                description: "Architectural layer".to_string(),
                is_required: true,
                default_value: None,
                example: Some(json!("Service")),
            },
            FieldDefinition {
                field_name: "patterns".to_string(),
                field_type: FieldType::Array {
                    Array: "String".to_string(),
                },
                description: "Design patterns used".to_string(),
                is_required: false,
                default_value: Some(json!([])),
                example: Some(json!(["Singleton", "Factory"])),
            },
            FieldDefinition {
                field_name: "complexity_level".to_string(),
                field_type: FieldType::Enum {
                    Enum: vec!["Low".to_string(), "Medium".to_string(), "High".to_string()],
                },
                description: "Code complexity level".to_string(),
                is_required: true,
                default_value: None,
                example: Some(json!("Medium")),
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

// ============================================================================
// Entity Type Tests
// ============================================================================

#[test]
fn test_enrichment_entity_type_parsing() {
    let class_type: EnrichmentEntityType = "Class".parse().unwrap();
    assert_eq!(class_type, EnrichmentEntityType::Class);

    let method_type: EnrichmentEntityType = "Method".parse().unwrap();
    assert_eq!(method_type, EnrichmentEntityType::Method);

    let module_type: EnrichmentEntityType = "Module".parse().unwrap();
    assert_eq!(module_type, EnrichmentEntityType::Module);
}

#[test]
fn test_enrichment_entity_type_to_string() {
    assert_eq!(EnrichmentEntityType::Class.to_string(), "Class");
    assert_eq!(EnrichmentEntityType::Method.to_string(), "Method");
    assert_eq!(EnrichmentEntityType::Module.to_string(), "Module");
}

#[test]
fn test_enrichment_entity_type_invalid_parse() {
    let result: Result<EnrichmentEntityType, _> = "Invalid".parse();
    assert!(result.is_err());
}

#[test]
fn test_enrichment_entity_type_case_insensitivity() {
    // FromStr implementation is case-insensitive
    let result: Result<EnrichmentEntityType, _> = "class".parse();
    assert!(result.is_ok());
    assert_eq!(result.unwrap(), EnrichmentEntityType::Class);

    let result: Result<EnrichmentEntityType, _> = "CLASS".parse();
    assert!(result.is_ok());
    assert_eq!(result.unwrap(), EnrichmentEntityType::Class);

    let result: Result<EnrichmentEntityType, _> = "Method".parse();
    assert!(result.is_ok());
    assert_eq!(result.unwrap(), EnrichmentEntityType::Method);
}

#[test]
fn test_enrichment_entity_type_equality() {
    assert_eq!(EnrichmentEntityType::Class, EnrichmentEntityType::Class);
    assert_ne!(EnrichmentEntityType::Class, EnrichmentEntityType::Method);
    assert_ne!(EnrichmentEntityType::Method, EnrichmentEntityType::Module);
}

#[test]
fn test_enrichment_entity_type_clone() {
    let original = EnrichmentEntityType::Class;
    let cloned = original.clone();
    assert_eq!(original, cloned);
}

// ============================================================================
// Field Definition Tests
// ============================================================================

#[test]
fn test_field_definition_simple_type() {
    let field = FieldDefinition {
        field_name: "name".to_string(),
        field_type: FieldType::Simple("String".to_string()),
        description: "Name field".to_string(),
        is_required: true,
        default_value: None,
        example: Some(json!("John Doe")),
    };

    assert_eq!(field.field_name, "name");
    assert!(field.is_required);
    assert!(field.default_value.is_none());
    assert!(field.example.is_some());
}

#[test]
fn test_field_definition_with_default() {
    let field = FieldDefinition {
        field_name: "count".to_string(),
        field_type: FieldType::Simple("Integer".to_string()),
        description: "Count field".to_string(),
        is_required: false,
        default_value: Some(json!(0)),
        example: None,
    };

    assert!(!field.is_required);
    assert_eq!(field.default_value, Some(json!(0)));
}

#[test]
fn test_field_definition_integer_type() {
    let field = FieldDefinition {
        field_name: "count".to_string(),
        field_type: FieldType::Simple("Integer".to_string()),
        description: "Count".to_string(),
        is_required: true,
        default_value: None,
        example: Some(json!(42)),
    };

    assert_eq!(field.example, Some(json!(42)));
}

#[test]
fn test_field_definition_boolean_type() {
    let field = FieldDefinition {
        field_name: "is_active".to_string(),
        field_type: FieldType::Simple("Boolean".to_string()),
        description: "Is active".to_string(),
        is_required: true,
        default_value: None,
        example: Some(json!(true)),
    };

    assert_eq!(field.example, Some(json!(true)));
}

#[test]
fn test_field_definition_float_type() {
    let field = FieldDefinition {
        field_name: "score".to_string(),
        field_type: FieldType::Simple("Float".to_string()),
        description: "Score".to_string(),
        is_required: true,
        default_value: None,
        example: Some(json!(3.14)),
    };

    assert_eq!(field.example, Some(json!(3.14)));
}

// ============================================================================
// Field Type Tests
// ============================================================================

#[test]
fn test_field_type_enum_serialization() {
    let field_type = FieldType::Enum {
        Enum: vec!["A".to_string(), "B".to_string(), "C".to_string()],
    };

    let json = serde_json::to_value(&field_type).unwrap();
    assert!(json.get("Enum").is_some());

    let enum_values = json.get("Enum").unwrap().as_array().unwrap();
    assert_eq!(enum_values.len(), 3);
}

#[test]
fn test_field_type_array_serialization() {
    let field_type = FieldType::Array {
        Array: "String".to_string(),
    };

    let json = serde_json::to_value(&field_type).unwrap();
    assert!(json.get("Array").is_some());
    assert_eq!(json.get("Array").unwrap(), "String");
}

#[test]
fn test_field_type_object_serialization() {
    let field_type = FieldType::Object {
        Object: vec![
            FieldDefinition {
                field_name: "x".to_string(),
                field_type: FieldType::Simple("Integer".to_string()),
                description: "X coordinate".to_string(),
                is_required: true,
                default_value: None,
                example: None,
            },
            FieldDefinition {
                field_name: "y".to_string(),
                field_type: FieldType::Simple("Integer".to_string()),
                description: "Y coordinate".to_string(),
                is_required: true,
                default_value: None,
                example: None,
            },
        ],
    };

    let json = serde_json::to_value(&field_type).unwrap();
    assert!(json.get("Object").is_some());

    let fields = json.get("Object").unwrap().as_array().unwrap();
    assert_eq!(fields.len(), 2);
}

#[test]
fn test_field_type_simple_default() {
    let field_type: FieldType = Default::default();
    match field_type {
        FieldType::Simple(s) => assert_eq!(s, "String"),
        _ => panic!("Expected Simple type"),
    }
}

// ============================================================================
// Template Response Tests
// ============================================================================

#[test]
fn test_template_response_serialization() {
    let template = create_sample_template();
    let json = serde_json::to_value(&template).unwrap();

    assert_eq!(json.get("id").unwrap(), "template_001");
    assert_eq!(json.get("entity_type").unwrap(), "Class");
    assert!(json.get("required_fields").unwrap().is_array());
}

#[test]
fn test_template_response_with_all_fields() {
    let mut template = create_sample_template();
    template.custom_fields = Some(vec![FieldDefinition {
        field_name: "extra".to_string(),
        field_type: FieldType::Simple("String".to_string()),
        description: "Extra field".to_string(),
        is_required: false,
        default_value: None,
        example: None,
    }]);

    let json = serde_json::to_value(&template).unwrap();
    assert!(json.get("custom_fields").unwrap().is_array());
}

#[test]
fn test_template_response_deserialization() {
    let json_str = r#"{
        "id": "test_001",
        "project_id": "project_001",
        "entity_type": "Class",
        "template_name": "Test",
        "template_version": "1.0",
        "system_prompt": null,
        "prompt_template": "Test prompt",
        "required_fields": [],
        "custom_fields": null,
        "validation_rules": null,
        "output_fields": null,
        "edge_rules": null,
        "is_active": true,
        "is_system": false,
        "priority": 50,
        "match_condition": null,
        "description": null,
        "node_classifications": null,
        "override_existing": false,
        "created_at": "2024-01-01T00:00:00Z",
        "updated_at": "2024-01-01T00:00:00Z"
    }"#;

    let template: EnrichmentTemplateResponse = serde_json::from_str(json_str).unwrap();
    assert_eq!(template.id, "test_001");
    assert_eq!(template.entity_type, "Class");
    assert!(template.is_active);
}

#[test]
fn test_template_response_required_fields() {
    let template = create_sample_template();

    // Count required fields
    let required_count = template
        .required_fields
        .iter()
        .filter(|f| f.is_required)
        .count();

    assert_eq!(required_count, 3); // business_purpose, layer, complexity_level
}

#[test]
fn test_template_response_optional_fields() {
    let template = create_sample_template();

    // Count optional fields
    let optional_count = template
        .required_fields
        .iter()
        .filter(|f| !f.is_required)
        .count();

    assert_eq!(optional_count, 1); // patterns
}

// ============================================================================
// Field Name Validation Tests
// ============================================================================

#[test]
fn test_valid_field_names() {
    let valid_names = vec![
        "business_purpose",
        "layer",
        "patterns",
        "complexity_level",
        "test_field_1",
    ];

    for name in valid_names {
        let field = FieldDefinition {
            field_name: name.to_string(),
            field_type: FieldType::Simple("String".to_string()),
            description: "Test".to_string(),
            is_required: false,
            default_value: None,
            example: None,
        };

        assert!(!field.field_name.is_empty());
    }
}

#[test]
fn test_field_with_nested_type() {
    let field = FieldDefinition {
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
                    description: "Cyclomatic complexity".to_string(),
                    is_required: true,
                    default_value: None,
                    example: Some(json!(5)),
                },
            ],
        },
        description: "Code metrics".to_string(),
        is_required: true,
        default_value: None,
        example: Some(json!({"loc": 100, "complexity": 5})),
    };

    match &field.field_type {
        FieldType::Object { Object: fields } => {
            assert_eq!(fields.len(), 2);
            assert_eq!(fields[0].field_name, "loc");
            assert_eq!(fields[1].field_name, "complexity");
        }
        _ => panic!("Expected Object type"),
    }
}

// ============================================================================
// Template Version Tests
// ============================================================================

#[test]
fn test_template_versioning() {
    let mut template = create_sample_template();

    assert_eq!(template.template_version, "1.0.0");

    // Simulate version update
    template.template_version = "1.0.1".to_string();
    assert_eq!(template.template_version, "1.0.1");

    // Major version bump
    template.template_version = "2.0.0".to_string();
    assert_eq!(template.template_version, "2.0.0");
}

// ============================================================================
// Prompt Template Tests
// ============================================================================

#[test]
fn test_prompt_template_placeholders() {
    let template = create_sample_template();

    // Check for common placeholders
    assert!(template.prompt_template.contains("{{system_prompt}}"));
    assert!(template.prompt_template.contains("{{#each features}}"));
    assert!(template.prompt_template.contains("{{this.code}}"));
}

#[test]
fn test_prompt_template_not_empty() {
    let template = create_sample_template();
    assert!(!template.prompt_template.is_empty());
    assert!(template.prompt_template.len() > 10);
}
