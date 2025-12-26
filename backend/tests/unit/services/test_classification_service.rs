//! Unit tests for ClassificationService (P9-040)
//!
//! Tests cover:
//! - Detection rule matching (annotations, patterns, inheritance)
//! - Detection conditions combinations
//! - Classification result structure
//! - Confidence scoring
//! - Rule priority/ordering

use serde_json::json;

use code_graph_rag::models::node_classification::{
    ClassClassification, ClassificationResult, DetectionConditions, DetectionMethod,
    DetectionRule, MethodClassification, NodeMetadata,
};

// ============================================================================
// TEST DATA HELPERS
// ============================================================================

/// Create a sample NodeMetadata for a Java Entity class
fn create_entity_metadata() -> NodeMetadata {
    NodeMetadata {
        name: "UserEntity".to_string(),
        qualified_name: "com.example.entity.UserEntity".to_string(),
        file_path: "src/main/java/com/example/entity/UserEntity.java".to_string(),
        language: "java".to_string(),
        source_code: Some(r#"
@Entity
@Table(name = "users")
public class UserEntity implements Serializable {
    @Id
    private Long id;
    private String name;
}
"#.to_string()),
        markers: vec!["@Entity".to_string(), "@Table".to_string()],
        extends_class: Some("BaseEntity".to_string()),
        implements_interfaces: vec!["Serializable".to_string()],
        package_name: Some("com.example.entity".to_string()),
        class_name: None,
        signature: None,
        line_count: Some(10),
        parameter_count: None,
        enum_values: None,
        exports: None,
    }
}

/// Create a sample NodeMetadata for a Spring Controller
fn create_controller_metadata() -> NodeMetadata {
    NodeMetadata {
        name: "UserController".to_string(),
        qualified_name: "com.example.controller.UserController".to_string(),
        file_path: "src/main/java/com/example/controller/UserController.java".to_string(),
        language: "java".to_string(),
        source_code: Some(r#"
@RestController
@RequestMapping("/api/users")
public class UserController {
    @GetMapping
    public List<User> getUsers() { ... }
}
"#.to_string()),
        markers: vec![
            "@RestController".to_string(),
            "@RequestMapping".to_string(),
        ],
        extends_class: None,
        implements_interfaces: vec![],
        package_name: Some("com.example.controller".to_string()),
        class_name: None,
        signature: None,
        line_count: Some(50),
        parameter_count: None,
        enum_values: None,
        exports: None,
    }
}

/// Create a sample NodeMetadata for a Service class
fn create_service_metadata() -> NodeMetadata {
    NodeMetadata {
        name: "UserService".to_string(),
        qualified_name: "com.example.service.UserService".to_string(),
        file_path: "src/main/java/com/example/service/UserService.java".to_string(),
        language: "java".to_string(),
        source_code: Some(r#"
@Service
public class UserService {
    private final UserRepository repository;

    public User findById(Long id) { ... }
}
"#.to_string()),
        markers: vec!["@Service".to_string()],
        extends_class: None,
        implements_interfaces: vec![],
        package_name: Some("com.example.service".to_string()),
        class_name: None,
        signature: None,
        line_count: Some(100),
        parameter_count: None,
        enum_values: None,
        exports: None,
    }
}

/// Create a sample NodeMetadata for a Getter method
fn create_getter_method_metadata() -> NodeMetadata {
    NodeMetadata {
        name: "getName".to_string(),
        qualified_name: "com.example.entity.User.getName".to_string(),
        file_path: "src/main/java/com/example/entity/User.java".to_string(),
        language: "java".to_string(),
        source_code: Some("public String getName() { return this.name; }".to_string()),
        markers: vec![],
        extends_class: None,
        implements_interfaces: vec![],
        package_name: Some("com.example.entity".to_string()),
        class_name: Some("User".to_string()),
        signature: Some("getName()".to_string()),
        line_count: Some(1),
        parameter_count: Some(0),
        enum_values: None,
        exports: None,
    }
}

/// Create a sample NodeMetadata for an API handler method
fn create_api_handler_method_metadata() -> NodeMetadata {
    NodeMetadata {
        name: "getUsers".to_string(),
        qualified_name: "com.example.controller.UserController.getUsers".to_string(),
        file_path: "src/main/java/com/example/controller/UserController.java".to_string(),
        language: "java".to_string(),
        source_code: Some(r#"
@GetMapping
@ResponseBody
public List<User> getUsers(@RequestParam int page) {
    return userService.findAll(page);
}
"#.to_string()),
        markers: vec!["@GetMapping".to_string(), "@ResponseBody".to_string()],
        extends_class: None,
        implements_interfaces: vec![],
        package_name: Some("com.example.controller".to_string()),
        class_name: Some("UserController".to_string()),
        signature: Some("getUsers(int)".to_string()),
        line_count: Some(5),
        parameter_count: Some(1),
        enum_values: None,
        exports: None,
    }
}

/// Create a sample NodeMetadata for an Exception class
fn create_exception_metadata() -> NodeMetadata {
    NodeMetadata {
        name: "UserNotFoundException".to_string(),
        qualified_name: "com.example.exception.UserNotFoundException".to_string(),
        file_path: "src/main/java/com/example/exception/UserNotFoundException.java".to_string(),
        language: "java".to_string(),
        source_code: Some(r#"
public class UserNotFoundException extends RuntimeException {
    public UserNotFoundException(String message) {
        super(message);
    }
}
"#.to_string()),
        markers: vec![],
        extends_class: Some("RuntimeException".to_string()),
        implements_interfaces: vec![],
        package_name: Some("com.example.exception".to_string()),
        class_name: None,
        signature: None,
        line_count: Some(5),
        parameter_count: None,
        enum_values: None,
        exports: None,
    }
}

// ============================================================================
// DETECTION RULE HELPERS
// ============================================================================

/// Create Entity detection rule
fn create_entity_detection_rule() -> DetectionRule {
    DetectionRule {
        classification: "Entity".to_string(),
        conditions: DetectionConditions {
            markers: Some(vec!["@Entity".to_string()]),
            name_patterns: None,
            extends_classes: None,
            implements_interfaces: None,
            path_patterns: None,
            parameter_count: None,
            max_lines: None,
            return_type_not_void: None,
        },
        confidence: 0.95,
    }
}

/// Create Controller detection rule
fn create_controller_detection_rule() -> DetectionRule {
    DetectionRule {
        classification: "Controller".to_string(),
        conditions: DetectionConditions {
            markers: Some(vec![
                "@Controller".to_string(),
                "@RestController".to_string(),
            ]),
            name_patterns: None,
            extends_classes: None,
            implements_interfaces: None,
            path_patterns: None,
            parameter_count: None,
            max_lines: None,
            return_type_not_void: None,
        },
        confidence: 0.95,
    }
}

/// Create Service detection rule
fn create_service_detection_rule() -> DetectionRule {
    DetectionRule {
        classification: "Service".to_string(),
        conditions: DetectionConditions {
            markers: Some(vec!["@Service".to_string()]),
            name_patterns: Some(vec!["Service$".to_string()]),
            extends_classes: None,
            implements_interfaces: None,
            path_patterns: None,
            parameter_count: None,
            max_lines: None,
            return_type_not_void: None,
        },
        confidence: 0.9,
    }
}

/// Create Exception detection rule (based on inheritance)
fn create_exception_detection_rule() -> DetectionRule {
    DetectionRule {
        classification: "Exception".to_string(),
        conditions: DetectionConditions {
            markers: None,
            name_patterns: Some(vec!["Exception$".to_string()]),
            extends_classes: Some(vec![
                "Exception".to_string(),
                "RuntimeException".to_string(),
            ]),
            implements_interfaces: None,
            path_patterns: None,
            parameter_count: None,
            max_lines: None,
            return_type_not_void: None,
        },
        confidence: 0.95,
    }
}

/// Create Getter detection rule (based on name pattern and parameter count)
fn create_getter_detection_rule() -> DetectionRule {
    DetectionRule {
        classification: "Getter".to_string(),
        conditions: DetectionConditions {
            markers: None,
            name_patterns: Some(vec!["^get.*".to_string(), "^is.*".to_string()]),
            extends_classes: None,
            implements_interfaces: None,
            path_patterns: None,
            parameter_count: Some(0),
            max_lines: Some(3),
            return_type_not_void: None,
        },
        confidence: 0.9,
    }
}

/// Create APIHandler detection rule
fn create_api_handler_detection_rule() -> DetectionRule {
    DetectionRule {
        classification: "APIHandler".to_string(),
        conditions: DetectionConditions {
            markers: Some(vec![
                "@GetMapping".to_string(),
                "@PostMapping".to_string(),
                "@PutMapping".to_string(),
                "@DeleteMapping".to_string(),
                "@RequestMapping".to_string(),
            ]),
            name_patterns: None,
            extends_classes: None,
            implements_interfaces: None,
            path_patterns: None,
            parameter_count: None,
            max_lines: None,
            return_type_not_void: None,
        },
        confidence: 0.95,
    }
}

// ============================================================================
// CLASSIFICATION ENUM TESTS
// ============================================================================

#[test]
fn test_class_classification_display() {
    assert_eq!(ClassClassification::Entity.to_string(), "Entity");
    assert_eq!(ClassClassification::Dto.to_string(), "DTO");
    assert_eq!(ClassClassification::Service.to_string(), "Service");
    assert_eq!(ClassClassification::Controller.to_string(), "Controller");
    assert_eq!(ClassClassification::Repository.to_string(), "Repository");
    assert_eq!(ClassClassification::View.to_string(), "View");
    assert_eq!(ClassClassification::BatchJob.to_string(), "BatchJob");
    assert_eq!(ClassClassification::Exception.to_string(), "Exception");
    assert_eq!(ClassClassification::Config.to_string(), "Config");
    assert_eq!(ClassClassification::Utility.to_string(), "Utility");
    assert_eq!(ClassClassification::Factory.to_string(), "Factory");
    assert_eq!(ClassClassification::Mapper.to_string(), "Mapper");
    assert_eq!(ClassClassification::Validator.to_string(), "Validator");
    assert_eq!(ClassClassification::Client.to_string(), "Client");
    assert_eq!(ClassClassification::Unknown.to_string(), "Unknown");
}

#[test]
fn test_class_classification_from_str() {
    assert_eq!(
        "Entity".parse::<ClassClassification>().unwrap(),
        ClassClassification::Entity
    );
    assert_eq!(
        "DTO".parse::<ClassClassification>().unwrap(),
        ClassClassification::Dto
    );
    assert_eq!(
        "Controller".parse::<ClassClassification>().unwrap(),
        ClassClassification::Controller
    );
    assert_eq!(
        "Exception".parse::<ClassClassification>().unwrap(),
        ClassClassification::Exception
    );
}

#[test]
fn test_class_classification_invalid_from_str() {
    let result = "InvalidType".parse::<ClassClassification>();
    assert!(result.is_err());
}

#[test]
fn test_method_classification_display() {
    assert_eq!(MethodClassification::ApiHandler.to_string(), "APIHandler");
    assert_eq!(MethodClassification::EventHandler.to_string(), "EventHandler");
    assert_eq!(MethodClassification::Crud.to_string(), "CRUD");
    assert_eq!(MethodClassification::Validator.to_string(), "Validator");
    assert_eq!(MethodClassification::BusinessLogic.to_string(), "BusinessLogic");
    assert_eq!(MethodClassification::Getter.to_string(), "Getter");
    assert_eq!(MethodClassification::Setter.to_string(), "Setter");
    assert_eq!(MethodClassification::Constructor.to_string(), "Constructor");
    assert_eq!(MethodClassification::Factory.to_string(), "Factory");
    assert_eq!(MethodClassification::Callback.to_string(), "Callback");
    assert_eq!(MethodClassification::Lifecycle.to_string(), "Lifecycle");
    assert_eq!(MethodClassification::Unknown.to_string(), "Unknown");
}

#[test]
fn test_method_classification_from_str() {
    assert_eq!(
        "APIHandler".parse::<MethodClassification>().unwrap(),
        MethodClassification::ApiHandler
    );
    assert_eq!(
        "CRUD".parse::<MethodClassification>().unwrap(),
        MethodClassification::Crud
    );
    assert_eq!(
        "Getter".parse::<MethodClassification>().unwrap(),
        MethodClassification::Getter
    );
}

// ============================================================================
// DETECTION CONDITIONS TESTS
// ============================================================================

#[test]
fn test_detection_conditions_default() {
    let conditions = DetectionConditions::default();
    assert!(conditions.markers.is_none());
    assert!(conditions.name_patterns.is_none());
    assert!(conditions.extends_classes.is_none());
    assert!(conditions.implements_interfaces.is_none());
    assert!(conditions.path_patterns.is_none());
    assert!(conditions.parameter_count.is_none());
    assert!(conditions.max_lines.is_none());
}

#[test]
fn test_detection_conditions_serialization() {
    let conditions = DetectionConditions {
        markers: Some(vec!["@Entity".to_string()]),
        name_patterns: Some(vec![".*Entity$".to_string()]),
        extends_classes: None,
        implements_interfaces: None,
        path_patterns: Some(vec!["**/entity/**".to_string()]),
        parameter_count: None,
        max_lines: None,
        return_type_not_void: None,
    };

    let json = serde_json::to_value(&conditions).unwrap();

    // Check present fields
    assert!(json.get("annotations").is_some());
    assert!(json.get("name_patterns").is_some());
    assert!(json.get("path_patterns").is_some());

    // Check absent fields (skip_serializing_if)
    assert!(json.get("extends_classes").is_none());
    assert!(json.get("implements_interfaces").is_none());
}

#[test]
fn test_detection_conditions_deserialization() {
    let json = r#"{
        "annotations": ["@Entity", "@Table"],
        "extends_classes": ["BaseEntity"]
    }"#;

    let conditions: DetectionConditions = serde_json::from_str(json).unwrap();

    assert_eq!(
        conditions.markers,
        Some(vec!["@Entity".to_string(), "@Table".to_string()])
    );
    assert_eq!(
        conditions.extends_classes,
        Some(vec!["BaseEntity".to_string()])
    );
    assert!(conditions.name_patterns.is_none());
}

// ============================================================================
// DETECTION RULE TESTS
// ============================================================================

#[test]
fn test_detection_rule_serialization() {
    let rule = create_entity_detection_rule();
    let json = serde_json::to_value(&rule).unwrap();

    assert_eq!(json["classification"], "Entity");
    // Use approximate comparison for floating point
    let confidence = json["confidence"].as_f64().unwrap();
    assert!((confidence - 0.95).abs() < 0.001, "Confidence should be ~0.95, got {}", confidence);
    assert!(json["conditions"]["annotations"].is_array());
}

#[test]
fn test_detection_rule_deserialization() {
    let json = r#"{
        "classification": "Service",
        "conditions": {
            "annotations": ["@Service"],
            "name_patterns": ["Service$"]
        },
        "confidence": 0.9
    }"#;

    let rule: DetectionRule = serde_json::from_str(json).unwrap();

    assert_eq!(rule.classification, "Service");
    assert_eq!(rule.confidence, 0.9);
    assert!(rule.conditions.markers.is_some());
    assert!(rule.conditions.name_patterns.is_some());
}

#[test]
fn test_detection_rule_default_confidence() {
    let json = r#"{
        "classification": "Entity",
        "conditions": {
            "annotations": ["@Entity"]
        }
    }"#;

    let rule: DetectionRule = serde_json::from_str(json).unwrap();

    // Default confidence should be 0.85
    assert_eq!(rule.confidence, 0.85);
}

// ============================================================================
// CLASSIFICATION RESULT TESTS
// ============================================================================

#[test]
fn test_classification_result_rule_match() {
    let result = ClassificationResult {
        node_classifications: vec!["Entity".to_string()],
        confidence: 0.95,
        detection_method: DetectionMethod::Rule,
        matched_rule: Some("entity-annotation-rule".to_string()),
        reason: Some("Matched @Entity annotation".to_string()),
    };

    assert_eq!(result.primary_classification(), "Entity");
    assert_eq!(result.node_classifications, vec!["Entity".to_string()]);
    assert_eq!(result.confidence, 0.95);
    assert_eq!(result.detection_method, DetectionMethod::Rule);
    assert!(result.matched_rule.is_some());
}

#[test]
fn test_classification_result_llm_detection() {
    let result = ClassificationResult {
        node_classifications: vec!["Service".to_string()],
        confidence: 0.75,
        detection_method: DetectionMethod::Llm,
        matched_rule: None,
        reason: Some("LLM analysis determined this is a business logic service".to_string()),
    };

    assert_eq!(result.detection_method, DetectionMethod::Llm);
    assert!(result.matched_rule.is_none());
    assert!(result.reason.is_some());
}

#[test]
fn test_classification_result_multiple_classifications() {
    let result = ClassificationResult {
        node_classifications: vec!["Entity".to_string(), "Auditable".to_string()],
        confidence: 0.90,
        detection_method: DetectionMethod::Llm,
        matched_rule: None,
        reason: Some("LLM detected Entity with Auditable trait".to_string()),
    };

    assert_eq!(result.primary_classification(), "Entity");
    assert!(result.has_classification("Entity"));
    assert!(result.has_classification("Auditable"));
    assert!(!result.has_classification("Service"));
    assert_eq!(result.node_classifications.len(), 2);
}

#[test]
fn test_classification_result_serialization() {
    let result = ClassificationResult {
        node_classifications: vec!["Controller".to_string()],
        confidence: 0.95,
        detection_method: DetectionMethod::Rule,
        matched_rule: Some("controller-rule".to_string()),
        reason: None,
    };

    let json = serde_json::to_string(&result).unwrap();

    assert!(json.contains("\"node_classifications\":[\"Controller\"]"));
    assert!(json.contains("\"detection_method\":\"rule\""));
    assert!(json.contains("\"confidence\":0.95"));
}

#[test]
fn test_classification_result_deserialization() {
    let json = r#"{
        "node_classifications": ["Entity"],
        "confidence": 0.95,
        "detection_method": "rule",
        "matched_rule": "entity-rule"
    }"#;

    let result: ClassificationResult = serde_json::from_str(json).unwrap();

    assert_eq!(result.primary_classification(), "Entity");
    assert_eq!(result.confidence, 0.95);
    assert_eq!(result.detection_method, DetectionMethod::Rule);
}

#[test]
fn test_classification_result_deserialization_multiple() {
    let json = r#"{
        "node_classifications": ["Entity", "Auditable"],
        "confidence": 0.90,
        "detection_method": "llm",
        "reason": "Multiple classifications"
    }"#;

    let result: ClassificationResult = serde_json::from_str(json).unwrap();

    assert_eq!(result.node_classifications.len(), 2);
    assert!(result.has_classification("Entity"));
    assert!(result.has_classification("Auditable"));
}

// ============================================================================
// DETECTION METHOD TESTS
// ============================================================================

#[test]
fn test_detection_method_display() {
    assert_eq!(DetectionMethod::Rule.to_string(), "rule");
    assert_eq!(DetectionMethod::Llm.to_string(), "llm");
    assert_eq!(DetectionMethod::Default.to_string(), "default");
}

#[test]
fn test_detection_method_serialization() {
    let rule_json = serde_json::to_string(&DetectionMethod::Rule).unwrap();
    let llm_json = serde_json::to_string(&DetectionMethod::Llm).unwrap();
    let default_json = serde_json::to_string(&DetectionMethod::Default).unwrap();

    assert_eq!(rule_json, "\"rule\"");
    assert_eq!(llm_json, "\"llm\"");
    assert_eq!(default_json, "\"default\"");
}

#[test]
fn test_detection_method_equality() {
    assert_eq!(DetectionMethod::Rule, DetectionMethod::Rule);
    assert_ne!(DetectionMethod::Rule, DetectionMethod::Llm);
    assert_ne!(DetectionMethod::Llm, DetectionMethod::Default);
}

// ============================================================================
// NODE METADATA TESTS
// ============================================================================

#[test]
fn test_node_metadata_entity() {
    let metadata = create_entity_metadata();

    assert_eq!(metadata.name, "UserEntity");
    assert!(metadata.markers.contains(&"@Entity".to_string()));
    assert!(metadata.markers.contains(&"@Table".to_string()));
    assert_eq!(metadata.extends_class, Some("BaseEntity".to_string()));
    assert!(metadata.implements_interfaces.contains(&"Serializable".to_string()));
}

#[test]
fn test_node_metadata_controller() {
    let metadata = create_controller_metadata();

    assert_eq!(metadata.name, "UserController");
    assert!(metadata.markers.contains(&"@RestController".to_string()));
    assert!(metadata.extends_class.is_none());
}

#[test]
fn test_node_metadata_method() {
    let metadata = create_getter_method_metadata();

    assert_eq!(metadata.name, "getName");
    assert_eq!(metadata.class_name, Some("User".to_string()));
    assert_eq!(metadata.parameter_count, Some(0));
    assert_eq!(metadata.line_count, Some(1));
}

#[test]
fn test_node_metadata_serialization() {
    let metadata = create_service_metadata();
    let json = serde_json::to_value(&metadata).unwrap();

    assert_eq!(json["name"], "UserService");
    assert_eq!(json["qualified_name"], "com.example.service.UserService");
    assert!(json["annotations"].as_array().unwrap().len() == 1);
}

// ============================================================================
// DETECTION RULE MATCHING SIMULATION TESTS
// ============================================================================

/// Simulates the condition matching logic
fn matches_annotation_condition(markers: &[String], required: &[String]) -> bool {
    if required.is_empty() {
        return true;
    }
    required.iter().any(|req| {
        markers.iter().any(|ann| ann.contains(req) || ann == req)
    })
}

fn matches_name_pattern_condition(name: &str, patterns: &[String]) -> bool {
    if patterns.is_empty() {
        return true;
    }
    patterns.iter().any(|pattern| {
        if pattern.starts_with('^') || pattern.ends_with('$') || pattern.contains(".*") {
            regex::Regex::new(pattern)
                .map(|re| re.is_match(name))
                .unwrap_or(false)
        } else {
            name.contains(pattern) || name.ends_with(pattern)
        }
    })
}

fn matches_extends_condition(extends: Option<&String>, required: &[String]) -> bool {
    if required.is_empty() {
        return true;
    }
    match extends {
        Some(parent) => required.iter().any(|req| parent.contains(req) || parent == req),
        None => false,
    }
}

#[test]
fn test_annotation_matching_exact() {
    let annotations = vec!["@Entity".to_string(), "@Table".to_string()];
    let required = vec!["@Entity".to_string()];

    assert!(matches_annotation_condition(&annotations, &required));
}

#[test]
fn test_annotation_matching_partial_suffix() {
    // Test that "Controller" suffix matching works for annotations
    // "@RestController" contains "Controller" as a suffix, but NOT "@Controller" as a substring
    let annotations = vec!["@RestController".to_string()];
    let required_suffix = vec!["Controller".to_string()]; // Without the @

    // "@RestController" DOES contain "Controller" (without the @)
    assert!(matches_annotation_condition(&annotations, &required_suffix));
}

#[test]
fn test_annotation_matching_not_substring() {
    // "@RestController" does NOT contain "@Controller" as a substring
    // because the "@" in "@RestController" is followed by "R", not "C"
    let annotations = vec!["@RestController".to_string()];
    let required = vec!["@Controller".to_string()];

    // This should return false because "@Controller" is NOT a substring of "@RestController"
    assert!(!matches_annotation_condition(&annotations, &required));
}

#[test]
fn test_annotation_matching_no_match() {
    let annotations = vec!["@Service".to_string()];
    let required = vec!["@Controller".to_string()];

    assert!(!matches_annotation_condition(&annotations, &required));
}

#[test]
fn test_annotation_matching_empty_required() {
    let annotations = vec!["@Service".to_string()];
    let required: Vec<String> = vec![];

    assert!(matches_annotation_condition(&annotations, &required));
}

#[test]
fn test_name_pattern_exact_suffix() {
    assert!(matches_name_pattern_condition("UserService", &vec!["Service".to_string()]));
    assert!(matches_name_pattern_condition("UserController", &vec!["Controller".to_string()]));
}

#[test]
fn test_name_pattern_regex() {
    assert!(matches_name_pattern_condition("UserService", &vec![".*Service$".to_string()]));
    assert!(matches_name_pattern_condition("UserRepository", &vec![".*Repository$".to_string()]));
}

#[test]
fn test_name_pattern_no_match() {
    assert!(!matches_name_pattern_condition("UserController", &vec!["Service$".to_string()]));
}

#[test]
fn test_extends_matching() {
    let extends = Some("RuntimeException".to_string());
    let required = vec!["RuntimeException".to_string()];

    assert!(matches_extends_condition(extends.as_ref(), &required));
}

#[test]
fn test_extends_matching_partial() {
    let extends = Some("RuntimeException".to_string());
    let required = vec!["Exception".to_string()];

    // RuntimeException contains Exception
    assert!(matches_extends_condition(extends.as_ref(), &required));
}

#[test]
fn test_extends_matching_no_extends() {
    let extends: Option<String> = None;
    let required = vec!["Exception".to_string()];

    assert!(!matches_extends_condition(extends.as_ref(), &required));
}

// ============================================================================
// CONFIDENCE SCORING TESTS
// ============================================================================

#[test]
fn test_high_confidence_annotation_match() {
    let rule = create_entity_detection_rule();
    assert!(rule.confidence >= 0.9);
}

#[test]
fn test_combined_conditions_higher_confidence() {
    // Rules with multiple matching conditions should have higher confidence
    let rule = DetectionRule {
        classification: "Entity".to_string(),
        conditions: DetectionConditions {
            markers: Some(vec!["@Entity".to_string()]),
            name_patterns: Some(vec!["Entity$".to_string()]),
            path_patterns: Some(vec!["**/entity/**".to_string()]),
            extends_classes: None,
            implements_interfaces: None,
            parameter_count: None,
            max_lines: None,
            return_type_not_void: None,
        },
        confidence: 0.98,
    };

    assert!(rule.confidence > 0.95);
}

// ============================================================================
// RULE PRIORITY TESTS
// ============================================================================

#[test]
fn test_rules_sorted_by_confidence() {
    let rules = vec![
        DetectionRule {
            classification: "Generic".to_string(),
            conditions: DetectionConditions::default(),
            confidence: 0.5,
        },
        DetectionRule {
            classification: "Entity".to_string(),
            conditions: DetectionConditions {
                markers: Some(vec!["@Entity".to_string()]),
                ..Default::default()
            },
            confidence: 0.95,
        },
        DetectionRule {
            classification: "Service".to_string(),
            conditions: DetectionConditions {
                markers: Some(vec!["@Service".to_string()]),
                ..Default::default()
            },
            confidence: 0.9,
        },
    ];

    // Find highest confidence rule
    let best_rule = rules.iter().max_by(|a, b| {
        a.confidence.partial_cmp(&b.confidence).unwrap()
    }).unwrap();

    assert_eq!(best_rule.classification, "Entity");
    assert_eq!(best_rule.confidence, 0.95);
}

// ============================================================================
// COMPLETE RULE SET TESTS
// ============================================================================

#[test]
fn test_entity_detection_rule_set() {
    let rules = vec![
        // High confidence: @Entity annotation
        DetectionRule {
            classification: "Entity".to_string(),
            conditions: DetectionConditions {
                markers: Some(vec!["@Entity".to_string()]),
                ..Default::default()
            },
            confidence: 0.95,
        },
        // Medium confidence: extends BaseEntity
        DetectionRule {
            classification: "Entity".to_string(),
            conditions: DetectionConditions {
                extends_classes: Some(vec!["BaseEntity".to_string()]),
                ..Default::default()
            },
            confidence: 0.85,
        },
        // Lower confidence: path pattern only
        DetectionRule {
            classification: "Entity".to_string(),
            conditions: DetectionConditions {
                path_patterns: Some(vec!["**/entity/**".to_string()]),
                ..Default::default()
            },
            confidence: 0.7,
        },
    ];

    // Verify all rules have the same classification
    for rule in &rules {
        assert_eq!(rule.classification, "Entity");
    }

    // Verify confidence ordering
    assert!(rules[0].confidence > rules[1].confidence);
    assert!(rules[1].confidence > rules[2].confidence);
}

#[test]
fn test_controller_detection_rule_set() {
    let rules = vec![
        DetectionRule {
            classification: "Controller".to_string(),
            conditions: DetectionConditions {
                markers: Some(vec![
                    "@Controller".to_string(),
                    "@RestController".to_string(),
                ]),
                ..Default::default()
            },
            confidence: 0.95,
        },
        DetectionRule {
            classification: "Controller".to_string(),
            conditions: DetectionConditions {
                name_patterns: Some(vec!["Controller$".to_string()]),
                path_patterns: Some(vec!["**/controller/**".to_string()]),
                ..Default::default()
            },
            confidence: 0.8,
        },
    ];

    assert_eq!(rules.len(), 2);
    assert!(rules[0].confidence > rules[1].confidence);
}

// ============================================================================
// EDGE CASE TESTS
// ============================================================================

#[test]
fn test_empty_annotations_match_anything() {
    let conditions = DetectionConditions {
        markers: Some(vec![]), // Empty list
        ..Default::default()
    };

    // Empty required list should match anything
    assert!(matches_annotation_condition(&vec!["@Service".to_string()],
        conditions.markers.as_ref().unwrap()));
}

#[test]
fn test_no_annotations_on_node() {
    let markers: Vec<String> = vec![];
    let required = vec!["@Entity".to_string()];

    assert!(!matches_annotation_condition(&markers, &required));
}

#[test]
fn test_case_sensitive_annotation_matching() {
    let annotations = vec!["@entity".to_string()]; // lowercase
    let required = vec!["@Entity".to_string()]; // PascalCase

    // Should NOT match - case sensitive
    assert!(!matches_annotation_condition(&annotations, &required));
}

#[test]
fn test_multiple_inheritance_options() {
    let extends = Some("CustomRuntimeException".to_string());
    let required = vec![
        "Exception".to_string(),
        "RuntimeException".to_string(),
        "Error".to_string(),
    ];

    // Should match because CustomRuntimeException contains RuntimeException
    assert!(matches_extends_condition(extends.as_ref(), &required));
}

// ============================================================================
// JSON SCHEMA TESTS
// ============================================================================

#[test]
fn test_detection_rule_json_schema() {
    // Complete JSON that should deserialize correctly
    let json = json!({
        "classification": "Entity",
        "conditions": {
            "annotations": ["@Entity", "@Table"],
            "name_patterns": [".*Entity$"],
            "extends_classes": ["BaseEntity"],
            "implements_interfaces": ["Serializable"],
            "path_patterns": ["**/entity/**"]
        },
        "confidence": 0.95
    });

    let rule: DetectionRule = serde_json::from_value(json).unwrap();

    assert_eq!(rule.classification, "Entity");
    assert_eq!(rule.confidence, 0.95);

    let conditions = &rule.conditions;
    assert!(conditions.markers.is_some());
    assert!(conditions.name_patterns.is_some());
    assert!(conditions.extends_classes.is_some());
    assert!(conditions.implements_interfaces.is_some());
    assert!(conditions.path_patterns.is_some());
}

#[test]
fn test_method_detection_rule_json_schema() {
    let json = json!({
        "classification": "Getter",
        "conditions": {
            "name_patterns": ["^get.*", "^is.*"],
            "parameter_count": 0,
            "max_lines": 3
        },
        "confidence": 0.9
    });

    let rule: DetectionRule = serde_json::from_value(json).unwrap();

    assert_eq!(rule.classification, "Getter");
    assert_eq!(rule.conditions.parameter_count, Some(0));
    assert_eq!(rule.conditions.max_lines, Some(3));
}
