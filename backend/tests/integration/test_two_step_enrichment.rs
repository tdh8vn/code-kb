//! Integration tests for Two-Step Enrichment (P9-040)
//!
//! Tests the full flow of:
//! 1. Step 1: Classification using detection rules (heuristics) → LLM fallback
//! 2. Step 2: Deep Enrichment using template selection based on {node_type, classification}
//! 3. Template selection based on node_classifications filter
//!
//! Uses mock structures to simulate the full pipeline without external dependencies.

use std::collections::HashMap;
use std::sync::RwLock;
use serde_json::{json, Value};

use code_graph_rag::models::node_classification::{
    ClassificationResult, DetectionConditions, DetectionMethod, DetectionRule,
};

// ============================================================================
// MOCK CLASSIFICATION SERVICE
// ============================================================================

/// Mock classification service for testing
pub struct MockClassificationService {
    /// Detection rules by node type
    rules: HashMap<String, Vec<DetectionRule>>,
    /// Classification history for verification
    classification_history: RwLock<Vec<ClassificationEvent>>,
}

#[derive(Debug, Clone)]
pub struct ClassificationEvent {
    pub node_type: String,
    pub qualified_name: String,
    pub result: ClassificationResult,
}

impl MockClassificationService {
    pub fn new() -> Self {
        Self {
            rules: HashMap::new(),
            classification_history: RwLock::new(Vec::new()),
        }
    }

    /// Add detection rules for a node type
    pub fn with_rules(mut self, node_type: &str, rules: Vec<DetectionRule>) -> Self {
        // Pre-sort rules by confidence (descending) for efficient classify()
        let mut sorted_rules = rules;
        sorted_rules.sort_by(|a, b| b.confidence.partial_cmp(&a.confidence).unwrap_or(std::cmp::Ordering::Equal));
        self.rules.insert(node_type.to_string(), sorted_rules);
        self
    }

    /// Add default rules for common Java patterns
    pub fn with_java_defaults(mut self) -> Self {
        // Class rules
        self.rules.insert("Class".to_string(), vec![
            DetectionRule {
                classification: "Entity".to_string(),
                conditions: DetectionConditions {
                    annotations: Some(vec!["@Entity".to_string()]),
                    ..Default::default()
                },
                confidence: 0.95,
            },
            DetectionRule {
                classification: "Controller".to_string(),
                conditions: DetectionConditions {
                    annotations: Some(vec!["@Controller".to_string(), "@RestController".to_string()]),
                    ..Default::default()
                },
                confidence: 0.95,
            },
            DetectionRule {
                classification: "Service".to_string(),
                conditions: DetectionConditions {
                    annotations: Some(vec!["@Service".to_string()]),
                    ..Default::default()
                },
                confidence: 0.9,
            },
            DetectionRule {
                classification: "Repository".to_string(),
                conditions: DetectionConditions {
                    annotations: Some(vec!["@Repository".to_string()]),
                    ..Default::default()
                },
                confidence: 0.9,
            },
            DetectionRule {
                classification: "Exception".to_string(),
                conditions: DetectionConditions {
                    extends_classes: Some(vec!["Exception".to_string(), "RuntimeException".to_string()]),
                    name_patterns: Some(vec!["Exception$".to_string()]),
                    ..Default::default()
                },
                confidence: 0.95,
            },
            DetectionRule {
                classification: "DTO".to_string(),
                conditions: DetectionConditions {
                    name_patterns: Some(vec!["DTO$".to_string(), "Dto$".to_string(), "Request$".to_string(), "Response$".to_string()]),
                    ..Default::default()
                },
                confidence: 0.8,
            },
        ]);

        // Method rules
        self.rules.insert("Method".to_string(), vec![
            DetectionRule {
                classification: "APIHandler".to_string(),
                conditions: DetectionConditions {
                    annotations: Some(vec![
                        "@GetMapping".to_string(),
                        "@PostMapping".to_string(),
                        "@PutMapping".to_string(),
                        "@DeleteMapping".to_string(),
                        "@RequestMapping".to_string(),
                    ]),
                    ..Default::default()
                },
                confidence: 0.95,
            },
            DetectionRule {
                classification: "Getter".to_string(),
                conditions: DetectionConditions {
                    name_patterns: Some(vec!["^get.*".to_string(), "^is.*".to_string()]),
                    parameter_count: Some(0),
                    max_lines: Some(5),
                    ..Default::default()
                },
                confidence: 0.85,
            },
            DetectionRule {
                classification: "Setter".to_string(),
                conditions: DetectionConditions {
                    name_patterns: Some(vec!["^set.*".to_string()]),
                    parameter_count: Some(1),
                    max_lines: Some(5),
                    ..Default::default()
                },
                confidence: 0.85,
            },
        ]);

        self
    }

    /// Classify a node using detection rules
    pub fn classify(&self, input: &ClassificationInput) -> ClassificationResult {
        let rules = self.rules.get(&input.node_type);

        if let Some(rules) = rules {
            // Rules are already sorted by confidence (descending) in with_rules()
            // Try each rule in confidence order
            for rule in rules {
                if self.matches_rule(&rule.conditions, input) {
                    let result = ClassificationResult {
                        node_classification: rule.classification.clone(),
                        confidence: rule.confidence,
                        detection_method: DetectionMethod::Rule,
                        matched_rule: Some(format!("{} rule", rule.classification)),
                        reason: Some("Matched detection rule".to_string()),
                    };

                    // Record classification
                    self.classification_history.write().unwrap().push(ClassificationEvent {
                        node_type: input.node_type.clone(),
                        qualified_name: input.qualified_name.clone(),
                        result: result.clone(),
                    });

                    return result;
                }
            }
        }

        // No rule matched - return Unknown (would go to LLM in real system)
        let result = ClassificationResult {
            node_classification: "Unknown".to_string(),
            confidence: 0.5,
            detection_method: DetectionMethod::Default,
            matched_rule: None,
            reason: Some("No detection rule matched".to_string()),
        };

        self.classification_history.write().unwrap().push(ClassificationEvent {
            node_type: input.node_type.clone(),
            qualified_name: input.qualified_name.clone(),
            result: result.clone(),
        });

        result
    }

    /// Check if conditions match the input
    fn matches_rule(&self, conditions: &DetectionConditions, input: &ClassificationInput) -> bool {
        // Check annotations
        if let Some(ref required_annotations) = conditions.annotations {
            if !required_annotations.is_empty() {
                let has_match = required_annotations.iter().any(|ann| {
                    input.annotations.iter().any(|input_ann| {
                        input_ann.contains(ann) || input_ann == ann
                    })
                });
                if !has_match {
                    return false;
                }
            }
        }

        // Check name patterns
        if let Some(ref patterns) = conditions.name_patterns {
            if !patterns.is_empty() {
                let has_match = patterns.iter().any(|pattern| {
                    if pattern.starts_with('^') || pattern.ends_with('$') {
                        regex::Regex::new(pattern)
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
                if let Some(ref parent) = input.extends_class {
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
                    input.implements_interfaces.iter().any(|input_iface| {
                        input_iface.contains(iface) || input_iface == iface
                    })
                });
                if !has_match {
                    return false;
                }
            }
        }

        // Check parameter count (for methods)
        if let Some(required_count) = conditions.parameter_count {
            if let Some(actual_count) = input.parameter_count {
                if actual_count != required_count {
                    return false;
                }
            }
        }

        // Check max lines (for methods)
        if let Some(max_lines) = conditions.max_lines {
            if let Some(line_count) = input.line_count {
                if line_count > max_lines {
                    return false;
                }
            }
        }

        true
    }

    /// Get classification history
    pub fn get_history(&self) -> Vec<ClassificationEvent> {
        self.classification_history.read().unwrap().clone()
    }

    /// Get classification count
    pub fn classification_count(&self) -> usize {
        self.classification_history.read().unwrap().len()
    }
}

/// Classification input for mock service
#[derive(Debug, Clone)]
pub struct ClassificationInput {
    pub node_type: String,
    pub qualified_name: String,
    pub name: String,
    pub annotations: Vec<String>,
    pub extends_class: Option<String>,
    pub implements_interfaces: Vec<String>,
    pub parameter_count: Option<usize>,
    pub line_count: Option<usize>,
}

// ============================================================================
// MOCK TEMPLATE SELECTOR
// ============================================================================

/// Mock enrichment template
#[derive(Debug, Clone)]
pub struct MockEnrichmentTemplate {
    pub id: String,
    pub template_name: String,
    pub entity_type: String,
    pub node_classifications: Vec<String>,
    pub priority: i32,
}

/// Mock template selector that matches templates based on {node_type, classification}
pub struct MockTemplateSelector {
    templates: Vec<MockEnrichmentTemplate>,
}

impl MockTemplateSelector {
    pub fn new() -> Self {
        Self {
            templates: Vec::new(),
        }
    }

    /// Add a template
    pub fn with_template(mut self, template: MockEnrichmentTemplate) -> Self {
        self.templates.push(template);
        self
    }

    /// Add default templates for common patterns
    pub fn with_defaults(mut self) -> Self {
        self.templates = vec![
            // Entity-specific template
            MockEnrichmentTemplate {
                id: "tmpl_entity".to_string(),
                template_name: "Entity Deep Enrichment".to_string(),
                entity_type: "Class".to_string(),
                node_classifications: vec!["Entity".to_string()],
                priority: 100,
            },
            // DTO-specific template
            MockEnrichmentTemplate {
                id: "tmpl_dto".to_string(),
                template_name: "DTO Deep Enrichment".to_string(),
                entity_type: "Class".to_string(),
                node_classifications: vec!["DTO".to_string()],
                priority: 100,
            },
            // Controller-specific template
            MockEnrichmentTemplate {
                id: "tmpl_controller".to_string(),
                template_name: "Controller Deep Enrichment".to_string(),
                entity_type: "Class".to_string(),
                node_classifications: vec!["Controller".to_string()],
                priority: 100,
            },
            // Service-specific template
            MockEnrichmentTemplate {
                id: "tmpl_service".to_string(),
                template_name: "Service Deep Enrichment".to_string(),
                entity_type: "Class".to_string(),
                node_classifications: vec!["Service".to_string()],
                priority: 100,
            },
            // Generic class template (fallback)
            MockEnrichmentTemplate {
                id: "tmpl_class_generic".to_string(),
                template_name: "Generic Class Enrichment".to_string(),
                entity_type: "Class".to_string(),
                node_classifications: vec![], // Matches all
                priority: 10,
            },
            // API Handler method template
            MockEnrichmentTemplate {
                id: "tmpl_api_handler".to_string(),
                template_name: "API Handler Deep Enrichment".to_string(),
                entity_type: "Method".to_string(),
                node_classifications: vec!["APIHandler".to_string()],
                priority: 100,
            },
            // Generic method template
            MockEnrichmentTemplate {
                id: "tmpl_method_generic".to_string(),
                template_name: "Generic Method Enrichment".to_string(),
                entity_type: "Method".to_string(),
                node_classifications: vec![], // Matches all
                priority: 10,
            },
        ];
        self
    }

    /// Select template based on node_type and classification
    pub fn select_template(
        &self,
        node_type: &str,
        classification: &str,
    ) -> Option<&MockEnrichmentTemplate> {
        // Filter by entity_type
        let matching: Vec<_> = self.templates
            .iter()
            .filter(|t| t.entity_type == node_type)
            .filter(|t| {
                // Match if node_classifications is empty (matches all) or contains the classification
                t.node_classifications.is_empty() || t.node_classifications.contains(&classification.to_string())
            })
            .collect();

        // Return highest priority template
        matching.into_iter().max_by_key(|t| t.priority)
    }
}

// ============================================================================
// MOCK ENRICHMENT SERVICE
// ============================================================================

/// Mock enrichment result
#[derive(Debug, Clone)]
pub struct MockEnrichmentResult {
    pub qualified_name: String,
    pub classification: String,
    pub template_used: String,
    pub enrichment_data: Value,
}

/// Mock two-step enrichment service
pub struct MockTwoStepEnrichmentService {
    classification_service: MockClassificationService,
    template_selector: MockTemplateSelector,
    enrichment_history: RwLock<Vec<MockEnrichmentResult>>,
}

impl MockTwoStepEnrichmentService {
    pub fn new(
        classification_service: MockClassificationService,
        template_selector: MockTemplateSelector,
    ) -> Self {
        Self {
            classification_service,
            template_selector,
            enrichment_history: RwLock::new(Vec::new()),
        }
    }

    /// Execute two-step enrichment
    pub fn enrich(&self, input: &ClassificationInput) -> Option<MockEnrichmentResult> {
        // Step 1: Classification
        let classification = self.classification_service.classify(input);

        // Step 2: Template Selection
        let template = self.template_selector.select_template(
            &input.node_type,
            &classification.node_classification,
        )?;

        // Step 2: Deep Enrichment (mock)
        let enrichment_data = self.mock_enrichment(&input.qualified_name, template);

        let result = MockEnrichmentResult {
            qualified_name: input.qualified_name.clone(),
            classification: classification.node_classification,
            template_used: template.template_name.clone(),
            enrichment_data,
        };

        self.enrichment_history.write().unwrap().push(result.clone());

        Some(result)
    }

    /// Mock enrichment data generation
    fn mock_enrichment(&self, qualified_name: &str, template: &MockEnrichmentTemplate) -> Value {
        // Return different mock data based on template
        match template.id.as_str() {
            "tmpl_entity" => json!({
                "business_purpose": "Persistent domain entity",
                "table_name": "entities",
                "columns": ["id", "name", "created_at"],
                "relationships": ["User", "Order"],
            }),
            "tmpl_controller" => json!({
                "business_purpose": "REST API controller",
                "endpoints": ["/api/resource"],
                "view_references": ["index", "detail"],
                "service_dependencies": ["UserService"],
            }),
            "tmpl_service" => json!({
                "business_purpose": "Business logic service",
                "dependencies": ["UserRepository", "EmailService"],
                "transactions": true,
            }),
            "tmpl_api_handler" => json!({
                "http_method": "GET",
                "path": "/api/resource",
                "response_type": "JSON",
                "authentication_required": true,
            }),
            _ => json!({
                "description": format!("Enriched data for {}", qualified_name),
            }),
        }
    }

    /// Get enrichment history
    pub fn get_history(&self) -> Vec<MockEnrichmentResult> {
        self.enrichment_history.read().unwrap().clone()
    }

    /// Get enrichment count
    pub fn enrichment_count(&self) -> usize {
        self.enrichment_history.read().unwrap().len()
    }
}

// ============================================================================
// INTEGRATION TESTS
// ============================================================================

#[test]
fn test_classification_with_entity_annotation() {
    let service = MockClassificationService::new().with_java_defaults();

    let input = ClassificationInput {
        node_type: "Class".to_string(),
        qualified_name: "com.example.entity.UserEntity".to_string(),
        name: "UserEntity".to_string(),
        annotations: vec!["@Entity".to_string(), "@Table".to_string()],
        extends_class: Some("BaseEntity".to_string()),
        implements_interfaces: vec![],
        parameter_count: None,
        line_count: None,
    };

    let result = service.classify(&input);

    assert_eq!(result.node_classification, "Entity");
    assert_eq!(result.detection_method, DetectionMethod::Rule);
    assert!(result.confidence >= 0.9);
}

#[test]
fn test_classification_with_controller_annotation() {
    let service = MockClassificationService::new().with_java_defaults();

    let input = ClassificationInput {
        node_type: "Class".to_string(),
        qualified_name: "com.example.controller.UserController".to_string(),
        name: "UserController".to_string(),
        annotations: vec!["@RestController".to_string(), "@RequestMapping".to_string()],
        extends_class: None,
        implements_interfaces: vec![],
        parameter_count: None,
        line_count: None,
    };

    let result = service.classify(&input);

    assert_eq!(result.node_classification, "Controller");
    assert_eq!(result.detection_method, DetectionMethod::Rule);
}

#[test]
fn test_classification_with_exception_inheritance() {
    let service = MockClassificationService::new().with_java_defaults();

    let input = ClassificationInput {
        node_type: "Class".to_string(),
        qualified_name: "com.example.exception.UserNotFoundException".to_string(),
        name: "UserNotFoundException".to_string(),
        annotations: vec![],
        extends_class: Some("RuntimeException".to_string()),
        implements_interfaces: vec![],
        parameter_count: None,
        line_count: None,
    };

    let result = service.classify(&input);

    assert_eq!(result.node_classification, "Exception");
}

#[test]
fn test_classification_getter_method() {
    let service = MockClassificationService::new().with_java_defaults();

    let input = ClassificationInput {
        node_type: "Method".to_string(),
        qualified_name: "com.example.entity.User.getName".to_string(),
        name: "getName".to_string(),
        annotations: vec![],
        extends_class: None,
        implements_interfaces: vec![],
        parameter_count: Some(0),
        line_count: Some(1),
    };

    let result = service.classify(&input);

    assert_eq!(result.node_classification, "Getter");
}

#[test]
fn test_classification_api_handler_method() {
    let service = MockClassificationService::new().with_java_defaults();

    let input = ClassificationInput {
        node_type: "Method".to_string(),
        qualified_name: "com.example.controller.UserController.getUsers".to_string(),
        name: "getUsers".to_string(),
        annotations: vec!["@GetMapping".to_string()],
        extends_class: None,
        implements_interfaces: vec![],
        parameter_count: Some(1),
        line_count: Some(10),
    };

    let result = service.classify(&input);

    assert_eq!(result.node_classification, "APIHandler");
}

#[test]
fn test_classification_unknown_fallback() {
    let service = MockClassificationService::new().with_java_defaults();

    let input = ClassificationInput {
        node_type: "Class".to_string(),
        qualified_name: "com.example.SomeUnknownClass".to_string(),
        name: "SomeUnknownClass".to_string(),
        annotations: vec![],
        extends_class: None,
        implements_interfaces: vec![],
        parameter_count: None,
        line_count: None,
    };

    let result = service.classify(&input);

    assert_eq!(result.node_classification, "Unknown");
    assert_eq!(result.detection_method, DetectionMethod::Default);
}

// ============================================================================
// TEMPLATE SELECTION TESTS
// ============================================================================

#[test]
fn test_template_selection_entity() {
    let selector = MockTemplateSelector::new().with_defaults();

    let template = selector.select_template("Class", "Entity");

    assert!(template.is_some());
    assert_eq!(template.unwrap().id, "tmpl_entity");
}

#[test]
fn test_template_selection_controller() {
    let selector = MockTemplateSelector::new().with_defaults();

    let template = selector.select_template("Class", "Controller");

    assert!(template.is_some());
    assert_eq!(template.unwrap().id, "tmpl_controller");
}

#[test]
fn test_template_selection_unknown_fallback() {
    let selector = MockTemplateSelector::new().with_defaults();

    // Unknown classification should fall back to generic template
    let template = selector.select_template("Class", "Unknown");

    assert!(template.is_some());
    assert_eq!(template.unwrap().id, "tmpl_class_generic");
}

#[test]
fn test_template_selection_api_handler() {
    let selector = MockTemplateSelector::new().with_defaults();

    let template = selector.select_template("Method", "APIHandler");

    assert!(template.is_some());
    assert_eq!(template.unwrap().id, "tmpl_api_handler");
}

#[test]
fn test_template_selection_priority() {
    let selector = MockTemplateSelector::new()
        .with_template(MockEnrichmentTemplate {
            id: "low_priority".to_string(),
            template_name: "Low Priority".to_string(),
            entity_type: "Class".to_string(),
            node_classifications: vec!["Entity".to_string()],
            priority: 10,
        })
        .with_template(MockEnrichmentTemplate {
            id: "high_priority".to_string(),
            template_name: "High Priority".to_string(),
            entity_type: "Class".to_string(),
            node_classifications: vec!["Entity".to_string()],
            priority: 100,
        });

    let template = selector.select_template("Class", "Entity");

    assert!(template.is_some());
    assert_eq!(template.unwrap().id, "high_priority");
}

// ============================================================================
// TWO-STEP ENRICHMENT PIPELINE TESTS
// ============================================================================

#[test]
fn test_two_step_enrichment_entity() {
    let classification_service = MockClassificationService::new().with_java_defaults();
    let template_selector = MockTemplateSelector::new().with_defaults();
    let enrichment_service = MockTwoStepEnrichmentService::new(classification_service, template_selector);

    let input = ClassificationInput {
        node_type: "Class".to_string(),
        qualified_name: "com.example.entity.UserEntity".to_string(),
        name: "UserEntity".to_string(),
        annotations: vec!["@Entity".to_string()],
        extends_class: None,
        implements_interfaces: vec![],
        parameter_count: None,
        line_count: None,
    };

    let result = enrichment_service.enrich(&input);

    assert!(result.is_some());
    let result = result.unwrap();
    assert_eq!(result.classification, "Entity");
    assert_eq!(result.template_used, "Entity Deep Enrichment");
    assert!(result.enrichment_data.get("table_name").is_some());
}

#[test]
fn test_two_step_enrichment_controller() {
    let classification_service = MockClassificationService::new().with_java_defaults();
    let template_selector = MockTemplateSelector::new().with_defaults();
    let enrichment_service = MockTwoStepEnrichmentService::new(classification_service, template_selector);

    let input = ClassificationInput {
        node_type: "Class".to_string(),
        qualified_name: "com.example.controller.UserController".to_string(),
        name: "UserController".to_string(),
        annotations: vec!["@RestController".to_string()],
        extends_class: None,
        implements_interfaces: vec![],
        parameter_count: None,
        line_count: None,
    };

    let result = enrichment_service.enrich(&input);

    assert!(result.is_some());
    let result = result.unwrap();
    assert_eq!(result.classification, "Controller");
    assert_eq!(result.template_used, "Controller Deep Enrichment");
    assert!(result.enrichment_data.get("view_references").is_some());
}

#[test]
fn test_two_step_enrichment_api_handler() {
    let classification_service = MockClassificationService::new().with_java_defaults();
    let template_selector = MockTemplateSelector::new().with_defaults();
    let enrichment_service = MockTwoStepEnrichmentService::new(classification_service, template_selector);

    let input = ClassificationInput {
        node_type: "Method".to_string(),
        qualified_name: "com.example.controller.UserController.getUsers".to_string(),
        name: "getUsers".to_string(),
        annotations: vec!["@GetMapping".to_string()],
        extends_class: None,
        implements_interfaces: vec![],
        parameter_count: Some(1),
        line_count: Some(10),
    };

    let result = enrichment_service.enrich(&input);

    assert!(result.is_some());
    let result = result.unwrap();
    assert_eq!(result.classification, "APIHandler");
    assert_eq!(result.template_used, "API Handler Deep Enrichment");
    assert!(result.enrichment_data.get("http_method").is_some());
}

#[test]
fn test_two_step_enrichment_unknown_uses_generic() {
    let classification_service = MockClassificationService::new().with_java_defaults();
    let template_selector = MockTemplateSelector::new().with_defaults();
    let enrichment_service = MockTwoStepEnrichmentService::new(classification_service, template_selector);

    let input = ClassificationInput {
        node_type: "Class".to_string(),
        qualified_name: "com.example.SomeClass".to_string(),
        name: "SomeClass".to_string(),
        annotations: vec![],
        extends_class: None,
        implements_interfaces: vec![],
        parameter_count: None,
        line_count: None,
    };

    let result = enrichment_service.enrich(&input);

    assert!(result.is_some());
    let result = result.unwrap();
    assert_eq!(result.classification, "Unknown");
    assert_eq!(result.template_used, "Generic Class Enrichment");
}

// ============================================================================
// BATCH CLASSIFICATION TESTS
// ============================================================================

#[test]
fn test_batch_classification() {
    let service = MockClassificationService::new().with_java_defaults();

    let inputs = vec![
        ClassificationInput {
            node_type: "Class".to_string(),
            qualified_name: "com.example.entity.User".to_string(),
            name: "User".to_string(),
            annotations: vec!["@Entity".to_string()],
            extends_class: None,
            implements_interfaces: vec![],
            parameter_count: None,
            line_count: None,
        },
        ClassificationInput {
            node_type: "Class".to_string(),
            qualified_name: "com.example.controller.UserController".to_string(),
            name: "UserController".to_string(),
            annotations: vec!["@RestController".to_string()],
            extends_class: None,
            implements_interfaces: vec![],
            parameter_count: None,
            line_count: None,
        },
        ClassificationInput {
            node_type: "Class".to_string(),
            qualified_name: "com.example.service.UserService".to_string(),
            name: "UserService".to_string(),
            annotations: vec!["@Service".to_string()],
            extends_class: None,
            implements_interfaces: vec![],
            parameter_count: None,
            line_count: None,
        },
    ];

    // Classify all
    let results: Vec<_> = inputs.iter().map(|input| service.classify(input)).collect();

    assert_eq!(results.len(), 3);
    assert_eq!(results[0].node_classification, "Entity");
    assert_eq!(results[1].node_classification, "Controller");
    assert_eq!(results[2].node_classification, "Service");

    // Verify history
    assert_eq!(service.classification_count(), 3);
}

#[test]
fn test_batch_enrichment() {
    let classification_service = MockClassificationService::new().with_java_defaults();
    let template_selector = MockTemplateSelector::new().with_defaults();
    let enrichment_service = MockTwoStepEnrichmentService::new(classification_service, template_selector);

    let inputs = vec![
        ClassificationInput {
            node_type: "Class".to_string(),
            qualified_name: "com.example.entity.User".to_string(),
            name: "User".to_string(),
            annotations: vec!["@Entity".to_string()],
            extends_class: None,
            implements_interfaces: vec![],
            parameter_count: None,
            line_count: None,
        },
        ClassificationInput {
            node_type: "Class".to_string(),
            qualified_name: "com.example.controller.UserController".to_string(),
            name: "UserController".to_string(),
            annotations: vec!["@RestController".to_string()],
            extends_class: None,
            implements_interfaces: vec![],
            parameter_count: None,
            line_count: None,
        },
        ClassificationInput {
            node_type: "Method".to_string(),
            qualified_name: "com.example.controller.UserController.getUsers".to_string(),
            name: "getUsers".to_string(),
            annotations: vec!["@GetMapping".to_string()],
            extends_class: None,
            implements_interfaces: vec![],
            parameter_count: Some(0),
            line_count: Some(5),
        },
    ];

    // Enrich all
    let results: Vec<_> = inputs.iter()
        .filter_map(|input| enrichment_service.enrich(input))
        .collect();

    assert_eq!(results.len(), 3);

    // Verify different templates were used
    let templates: Vec<_> = results.iter().map(|r| r.template_used.clone()).collect();
    assert!(templates.contains(&"Entity Deep Enrichment".to_string()));
    assert!(templates.contains(&"Controller Deep Enrichment".to_string()));
    assert!(templates.contains(&"API Handler Deep Enrichment".to_string()));
}

// ============================================================================
// CLASSIFICATION DISTRIBUTION TESTS
// ============================================================================

#[test]
fn test_classification_distribution() {
    let service = MockClassificationService::new().with_java_defaults();

    // Simulate a typical Java project
    let inputs = vec![
        // Entities
        ("Class", "User", vec!["@Entity".to_string()], None),
        ("Class", "Order", vec!["@Entity".to_string()], None),
        ("Class", "Product", vec!["@Entity".to_string()], None),
        // Controllers
        ("Class", "UserController", vec!["@RestController".to_string()], None),
        ("Class", "OrderController", vec!["@RestController".to_string()], None),
        // Services
        ("Class", "UserService", vec!["@Service".to_string()], None),
        ("Class", "OrderService", vec!["@Service".to_string()], None),
        // DTOs
        ("Class", "UserDTO", vec![], None),
        ("Class", "CreateUserRequest", vec![], None),
        // Exceptions
        ("Class", "UserNotFoundException", vec![], Some("RuntimeException".to_string())),
        // Unknown
        ("Class", "SomeHelper", vec![], None),
    ];

    let mut distribution: HashMap<String, usize> = HashMap::new();

    for (node_type, name, annotations, extends) in inputs {
        let input = ClassificationInput {
            node_type: node_type.to_string(),
            qualified_name: format!("com.example.{}", name),
            name: name.to_string(),
            annotations,
            extends_class: extends,
            implements_interfaces: vec![],
            parameter_count: None,
            line_count: None,
        };

        let result = service.classify(&input);
        *distribution.entry(result.node_classification).or_insert(0) += 1;
    }

    // Verify distribution
    assert_eq!(distribution.get("Entity"), Some(&3));
    assert_eq!(distribution.get("Controller"), Some(&2));
    assert_eq!(distribution.get("Service"), Some(&2));
    assert_eq!(distribution.get("DTO"), Some(&2));
    assert_eq!(distribution.get("Exception"), Some(&1));
    assert_eq!(distribution.get("Unknown"), Some(&1));
}

// ============================================================================
// CONFIDENCE ORDERING TESTS
// ============================================================================

#[test]
fn test_higher_confidence_rule_wins() {
    // Create service with overlapping rules
    let service = MockClassificationService::new()
        .with_rules("Class", vec![
            // Lower confidence generic pattern
            DetectionRule {
                classification: "Service".to_string(),
                conditions: DetectionConditions {
                    name_patterns: Some(vec!["Service$".to_string()]),
                    ..Default::default()
                },
                confidence: 0.7,
            },
            // Higher confidence annotation
            DetectionRule {
                classification: "Repository".to_string(),
                conditions: DetectionConditions {
                    annotations: Some(vec!["@Repository".to_string()]),
                    ..Default::default()
                },
                confidence: 0.95,
            },
        ]);

    let input = ClassificationInput {
        node_type: "Class".to_string(),
        qualified_name: "com.example.UserRepositoryService".to_string(),
        name: "UserRepositoryService".to_string(),
        annotations: vec!["@Repository".to_string()],
        extends_class: None,
        implements_interfaces: vec![],
        parameter_count: None,
        line_count: None,
    };

    let result = service.classify(&input);

    // Should match Repository (higher confidence) even though name ends with Service
    assert_eq!(result.node_classification, "Repository");
    assert!(result.confidence >= 0.9);
}

// ============================================================================
// IMPLEMENTS INTERFACE MATCHING TESTS
// ============================================================================

#[test]
fn test_implements_interface_exact_match() {
    let service = MockClassificationService::new()
        .with_rules("Class", vec![
            DetectionRule {
                classification: "Repository".to_string(),
                conditions: DetectionConditions {
                    implements_interfaces: Some(vec!["JpaRepository".to_string()]),
                    ..Default::default()
                },
                confidence: 0.95,
            },
        ]);

    let input = ClassificationInput {
        node_type: "Class".to_string(),
        qualified_name: "com.example.repository.UserRepository".to_string(),
        name: "UserRepository".to_string(),
        annotations: vec![],
        extends_class: None,
        implements_interfaces: vec!["JpaRepository".to_string()],
        parameter_count: None,
        line_count: None,
    };

    let result = service.classify(&input);

    assert_eq!(result.node_classification, "Repository");
    assert!(result.confidence >= 0.9);
}

#[test]
fn test_implements_interface_partial_match() {
    // Test that "org.springframework.data.jpa.repository.JpaRepository" matches "JpaRepository"
    let service = MockClassificationService::new()
        .with_rules("Class", vec![
            DetectionRule {
                classification: "Repository".to_string(),
                conditions: DetectionConditions {
                    implements_interfaces: Some(vec!["JpaRepository".to_string()]),
                    ..Default::default()
                },
                confidence: 0.95,
            },
        ]);

    let input = ClassificationInput {
        node_type: "Class".to_string(),
        qualified_name: "com.example.repository.UserRepository".to_string(),
        name: "UserRepository".to_string(),
        annotations: vec![],
        extends_class: None,
        implements_interfaces: vec!["org.springframework.data.jpa.repository.JpaRepository".to_string()],
        parameter_count: None,
        line_count: None,
    };

    let result = service.classify(&input);

    // Should match because "org.springframework...JpaRepository" contains "JpaRepository"
    assert_eq!(result.node_classification, "Repository");
}

#[test]
fn test_implements_interface_multiple_interfaces() {
    let service = MockClassificationService::new()
        .with_rules("Class", vec![
            DetectionRule {
                classification: "Repository".to_string(),
                conditions: DetectionConditions {
                    implements_interfaces: Some(vec!["CrudRepository".to_string()]),
                    ..Default::default()
                },
                confidence: 0.95,
            },
        ]);

    let input = ClassificationInput {
        node_type: "Class".to_string(),
        qualified_name: "com.example.repository.UserRepository".to_string(),
        name: "UserRepository".to_string(),
        annotations: vec![],
        extends_class: None,
        implements_interfaces: vec![
            "Serializable".to_string(),
            "CrudRepository".to_string(),
            "Cloneable".to_string(),
        ],
        parameter_count: None,
        line_count: None,
    };

    let result = service.classify(&input);

    // Should match because one of the interfaces is CrudRepository
    assert_eq!(result.node_classification, "Repository");
}

#[test]
fn test_implements_interface_no_match() {
    let service = MockClassificationService::new()
        .with_rules("Class", vec![
            DetectionRule {
                classification: "Repository".to_string(),
                conditions: DetectionConditions {
                    implements_interfaces: Some(vec!["JpaRepository".to_string()]),
                    ..Default::default()
                },
                confidence: 0.95,
            },
        ]);

    let input = ClassificationInput {
        node_type: "Class".to_string(),
        qualified_name: "com.example.service.UserService".to_string(),
        name: "UserService".to_string(),
        annotations: vec![],
        extends_class: None,
        implements_interfaces: vec!["Serializable".to_string()], // Not JpaRepository
        parameter_count: None,
        line_count: None,
    };

    let result = service.classify(&input);

    // Should NOT match - returns Unknown
    assert_eq!(result.node_classification, "Unknown");
}

#[test]
fn test_implements_interface_empty_input() {
    let service = MockClassificationService::new()
        .with_rules("Class", vec![
            DetectionRule {
                classification: "Repository".to_string(),
                conditions: DetectionConditions {
                    implements_interfaces: Some(vec!["JpaRepository".to_string()]),
                    ..Default::default()
                },
                confidence: 0.95,
            },
        ]);

    let input = ClassificationInput {
        node_type: "Class".to_string(),
        qualified_name: "com.example.service.UserService".to_string(),
        name: "UserService".to_string(),
        annotations: vec![],
        extends_class: None,
        implements_interfaces: vec![], // No interfaces
        parameter_count: None,
        line_count: None,
    };

    let result = service.classify(&input);

    // Should NOT match - returns Unknown
    assert_eq!(result.node_classification, "Unknown");
}

#[test]
fn test_implements_interface_combined_with_annotation() {
    // Test that both annotation AND implements_interfaces must match
    let service = MockClassificationService::new()
        .with_rules("Class", vec![
            DetectionRule {
                classification: "SpringDataRepository".to_string(),
                conditions: DetectionConditions {
                    annotations: Some(vec!["@Repository".to_string()]),
                    implements_interfaces: Some(vec!["JpaRepository".to_string()]),
                    ..Default::default()
                },
                confidence: 0.98,
            },
            DetectionRule {
                classification: "Repository".to_string(),
                conditions: DetectionConditions {
                    annotations: Some(vec!["@Repository".to_string()]),
                    ..Default::default()
                },
                confidence: 0.9,
            },
        ]);

    // Input with both annotation AND interface
    let input_both = ClassificationInput {
        node_type: "Class".to_string(),
        qualified_name: "com.example.repository.UserRepository".to_string(),
        name: "UserRepository".to_string(),
        annotations: vec!["@Repository".to_string()],
        extends_class: None,
        implements_interfaces: vec!["JpaRepository".to_string()],
        parameter_count: None,
        line_count: None,
    };

    let result = service.classify(&input_both);
    assert_eq!(result.node_classification, "SpringDataRepository");
    assert!(result.confidence >= 0.98);

    // Input with only annotation (no interface)
    let input_annotation_only = ClassificationInput {
        node_type: "Class".to_string(),
        qualified_name: "com.example.repository.SimpleRepository".to_string(),
        name: "SimpleRepository".to_string(),
        annotations: vec!["@Repository".to_string()],
        extends_class: None,
        implements_interfaces: vec![],
        parameter_count: None,
        line_count: None,
    };

    let result2 = service.classify(&input_annotation_only);
    // Should match the lower confidence "Repository" rule since SpringDataRepository requires interface
    assert_eq!(result2.node_classification, "Repository");
    assert!(result2.confidence >= 0.9 && result2.confidence < 0.98);
}

// ============================================================================
// FULL PIPELINE SIMULATION
// ============================================================================

#[test]
fn test_full_spring_mvc_project_simulation() {
    let classification_service = MockClassificationService::new().with_java_defaults();
    let template_selector = MockTemplateSelector::new().with_defaults();
    let enrichment_service = MockTwoStepEnrichmentService::new(classification_service, template_selector);

    // Simulate a Spring MVC project structure
    let project_classes = vec![
        // Domain layer
        ClassificationInput {
            node_type: "Class".to_string(),
            qualified_name: "com.example.domain.User".to_string(),
            name: "User".to_string(),
            annotations: vec!["@Entity".to_string(), "@Table".to_string()],
            extends_class: None,
            implements_interfaces: vec![],
            parameter_count: None,
            line_count: None,
        },
        ClassificationInput {
            node_type: "Class".to_string(),
            qualified_name: "com.example.domain.Order".to_string(),
            name: "Order".to_string(),
            annotations: vec!["@Entity".to_string()],
            extends_class: None,
            implements_interfaces: vec![],
            parameter_count: None,
            line_count: None,
        },
        // Repository layer
        ClassificationInput {
            node_type: "Class".to_string(),
            qualified_name: "com.example.repository.UserRepository".to_string(),
            name: "UserRepository".to_string(),
            annotations: vec!["@Repository".to_string()],
            extends_class: None,
            implements_interfaces: vec![],
            parameter_count: None,
            line_count: None,
        },
        // Service layer
        ClassificationInput {
            node_type: "Class".to_string(),
            qualified_name: "com.example.service.UserService".to_string(),
            name: "UserService".to_string(),
            annotations: vec!["@Service".to_string()],
            extends_class: None,
            implements_interfaces: vec![],
            parameter_count: None,
            line_count: None,
        },
        // Controller layer
        ClassificationInput {
            node_type: "Class".to_string(),
            qualified_name: "com.example.controller.UserController".to_string(),
            name: "UserController".to_string(),
            annotations: vec!["@RestController".to_string()],
            extends_class: None,
            implements_interfaces: vec![],
            parameter_count: None,
            line_count: None,
        },
        // DTOs
        ClassificationInput {
            node_type: "Class".to_string(),
            qualified_name: "com.example.dto.UserDTO".to_string(),
            name: "UserDTO".to_string(),
            annotations: vec![],
            extends_class: None,
            implements_interfaces: vec![],
            parameter_count: None,
            line_count: None,
        },
        // Exceptions
        ClassificationInput {
            node_type: "Class".to_string(),
            qualified_name: "com.example.exception.UserNotFoundException".to_string(),
            name: "UserNotFoundException".to_string(),
            annotations: vec![],
            extends_class: Some("RuntimeException".to_string()),
            implements_interfaces: vec![],
            parameter_count: None,
            line_count: None,
        },
    ];

    // Enrich all classes
    let results: Vec<_> = project_classes.iter()
        .filter_map(|input| enrichment_service.enrich(input))
        .collect();

    // All should be enriched
    assert_eq!(results.len(), 7);

    // Verify correct classifications
    let classifications: HashMap<_, _> = results.iter()
        .map(|r| (r.qualified_name.clone(), r.classification.clone()))
        .collect();

    assert_eq!(classifications.get("com.example.domain.User"), Some(&"Entity".to_string()));
    assert_eq!(classifications.get("com.example.domain.Order"), Some(&"Entity".to_string()));
    assert_eq!(classifications.get("com.example.repository.UserRepository"), Some(&"Repository".to_string()));
    assert_eq!(classifications.get("com.example.service.UserService"), Some(&"Service".to_string()));
    assert_eq!(classifications.get("com.example.controller.UserController"), Some(&"Controller".to_string()));
    assert_eq!(classifications.get("com.example.dto.UserDTO"), Some(&"DTO".to_string()));
    assert_eq!(classifications.get("com.example.exception.UserNotFoundException"), Some(&"Exception".to_string()));

    // Verify correct template selection
    let templates: HashMap<_, _> = results.iter()
        .map(|r| (r.qualified_name.clone(), r.template_used.clone()))
        .collect();

    assert_eq!(templates.get("com.example.domain.User"), Some(&"Entity Deep Enrichment".to_string()));
    assert_eq!(templates.get("com.example.controller.UserController"), Some(&"Controller Deep Enrichment".to_string()));
    assert_eq!(templates.get("com.example.service.UserService"), Some(&"Service Deep Enrichment".to_string()));
}

#[test]
fn test_method_classification_in_controller() {
    let classification_service = MockClassificationService::new().with_java_defaults();
    let template_selector = MockTemplateSelector::new().with_defaults();
    let enrichment_service = MockTwoStepEnrichmentService::new(classification_service, template_selector);

    // Simulate methods in a controller
    let methods = vec![
        // API Handlers
        ClassificationInput {
            node_type: "Method".to_string(),
            qualified_name: "com.example.UserController.getUsers".to_string(),
            name: "getUsers".to_string(),
            annotations: vec!["@GetMapping".to_string()],
            extends_class: None,
            implements_interfaces: vec![],
            parameter_count: Some(0),
            line_count: Some(10),
        },
        ClassificationInput {
            node_type: "Method".to_string(),
            qualified_name: "com.example.UserController.createUser".to_string(),
            name: "createUser".to_string(),
            annotations: vec!["@PostMapping".to_string()],
            extends_class: None,
            implements_interfaces: vec![],
            parameter_count: Some(1),
            line_count: Some(15),
        },
        // Getters in entity
        ClassificationInput {
            node_type: "Method".to_string(),
            qualified_name: "com.example.User.getName".to_string(),
            name: "getName".to_string(),
            annotations: vec![],
            extends_class: None,
            implements_interfaces: vec![],
            parameter_count: Some(0),
            line_count: Some(1),
        },
        // Setters in entity
        ClassificationInput {
            node_type: "Method".to_string(),
            qualified_name: "com.example.User.setName".to_string(),
            name: "setName".to_string(),
            annotations: vec![],
            extends_class: None,
            implements_interfaces: vec![],
            parameter_count: Some(1),
            line_count: Some(1),
        },
    ];

    let results: Vec<_> = methods.iter()
        .filter_map(|input| enrichment_service.enrich(input))
        .collect();

    assert_eq!(results.len(), 4);

    // Verify classifications
    let classifications: HashMap<_, _> = results.iter()
        .map(|r| (r.qualified_name.clone(), r.classification.clone()))
        .collect();

    assert_eq!(classifications.get("com.example.UserController.getUsers"), Some(&"APIHandler".to_string()));
    assert_eq!(classifications.get("com.example.UserController.createUser"), Some(&"APIHandler".to_string()));
    assert_eq!(classifications.get("com.example.User.getName"), Some(&"Getter".to_string()));
    assert_eq!(classifications.get("com.example.User.setName"), Some(&"Setter".to_string()));
}
