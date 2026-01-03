//! Integration tests for Description Synthesis Feature
//!
//! Tests the full flow of:
//! 1. Description synthesis from enriched data
//! 2. Graph API returning description, node_classifications, custom_enrichment_data
//! 3. Integration with selective enrichment pipeline
//!
//! Uses mock structures to simulate the full pipeline without external dependencies.

use std::collections::HashMap;
use std::sync::RwLock;
use serde_json::{json, Value};

// ============================================================================
// MOCK TYPES
// ============================================================================

/// Mock enrichment data representing custom_enrichment_data JSON
#[derive(Debug, Clone)]
pub struct MockEnrichmentData {
    pub business_purpose: String,
    pub complexity_level: String,
    pub dependencies: Vec<String>,
    pub error_scenarios: Vec<String>,
    pub design_patterns: Vec<String>,
}

impl MockEnrichmentData {
    pub fn to_json(&self) -> Value {
        json!({
            "business_purpose": self.business_purpose,
            "complexity_level": self.complexity_level,
            "dependencies": self.dependencies,
            "error_scenarios": self.error_scenarios,
            "design_patterns": self.design_patterns
        })
    }
}

/// Mock input for description synthesis
#[derive(Debug, Clone)]
pub struct MockDescriptionSynthesisInput {
    pub qualified_name: String,
    pub node_type: String,
    pub name: String,
    pub file_path: String,
    pub enrichment_data: Value,
    pub classifications: Vec<String>,
}

/// Mock output from description synthesis
#[derive(Debug, Clone)]
pub struct MockDescriptionSynthesisOutput {
    pub description: String,
}

/// Mock graph node with new enrichment fields
#[derive(Debug, Clone)]
pub struct MockGraphNode {
    pub id: String,
    pub node_type: String,
    pub definition_type: String,
    pub qualified_name: String,
    pub name: String,
    pub file_path: Option<String>,
    pub start_line: Option<i32>,
    pub end_line: Option<i32>,
    /// AI-generated description optimized for semantic search
    pub description: Option<String>,
    /// Node classifications from enrichment
    pub node_classifications: Option<Vec<String>>,
    /// Custom enrichment data as JSON
    pub custom_enrichment_data: Option<Value>,
}

// ============================================================================
// MOCK DESCRIPTION SYNTHESIS SERVICE
// ============================================================================

/// Mock description synthesis service
pub struct MockDescriptionSynthesisService {
    synthesis_history: RwLock<Vec<MockDescriptionSynthesisOutput>>,
}

impl MockDescriptionSynthesisService {
    pub fn new() -> Self {
        Self {
            synthesis_history: RwLock::new(Vec::new()),
        }
    }

    /// Synthesize description from enrichment data
    pub fn synthesize_description(
        &self,
        input: &MockDescriptionSynthesisInput,
    ) -> MockDescriptionSynthesisOutput {
        // Build description from enrichment data
        let description = self.build_description(input);

        let output = MockDescriptionSynthesisOutput {
            description,
        };

        self.synthesis_history.write().unwrap().push(output.clone());
        output
    }

    /// Build description optimized for semantic search
    fn build_description(&self, input: &MockDescriptionSynthesisInput) -> String {
        let mut parts = Vec::new();

        // Add basic info
        parts.push(format!(
            "{} {} is a {} located in {}.",
            input.node_type,
            input.name,
            input.node_type.to_lowercase(),
            input.file_path
        ));

        // Add classifications if present
        if !input.classifications.is_empty() {
            parts.push(format!(
                "It is classified as: {}.",
                input.classifications.join(", ")
            ));
        }

        // Add enrichment data details
        if let Some(obj) = input.enrichment_data.as_object() {
            if let Some(purpose) = obj.get("business_purpose").and_then(|v| v.as_str()) {
                if !purpose.is_empty() {
                    parts.push(format!("Business purpose: {}.", purpose));
                }
            }

            if let Some(complexity) = obj.get("complexity_level").and_then(|v| v.as_str()) {
                if !complexity.is_empty() {
                    parts.push(format!("Complexity: {}.", complexity));
                }
            }

            if let Some(deps) = obj.get("dependencies").and_then(|v| v.as_array()) {
                let dep_strs: Vec<&str> = deps.iter()
                    .filter_map(|v| v.as_str())
                    .collect();
                if !dep_strs.is_empty() {
                    parts.push(format!("Dependencies: {}.", dep_strs.join(", ")));
                }
            }

            if let Some(patterns) = obj.get("design_patterns").and_then(|v| v.as_array()) {
                let pattern_strs: Vec<&str> = patterns.iter()
                    .filter_map(|v| v.as_str())
                    .collect();
                if !pattern_strs.is_empty() {
                    parts.push(format!("Design patterns: {}.", pattern_strs.join(", ")));
                }
            }
        }

        parts.join(" ")
    }

    /// Get synthesis count
    pub fn synthesis_count(&self) -> usize {
        self.synthesis_history.read().unwrap().len()
    }

    /// Get synthesis history
    pub fn get_history(&self) -> Vec<MockDescriptionSynthesisOutput> {
        self.synthesis_history.read().unwrap().clone()
    }
}

// ============================================================================
// MOCK GRAPH STORE
// ============================================================================

/// Mock graph store for testing
pub struct MockGraphStore {
    nodes: RwLock<HashMap<String, MockGraphNode>>,
}

impl MockGraphStore {
    pub fn new() -> Self {
        Self {
            nodes: RwLock::new(HashMap::new()),
        }
    }

    /// Add a node to the graph
    pub fn add_node(&self, node: MockGraphNode) {
        self.nodes.write().unwrap().insert(node.qualified_name.clone(), node);
    }

    /// Get a node by qualified name
    pub fn get_node(&self, qualified_name: &str) -> Option<MockGraphNode> {
        self.nodes.read().unwrap().get(qualified_name).cloned()
    }

    /// Update node description
    pub fn update_description(&self, qualified_name: &str, description: &str) -> bool {
        let mut nodes = self.nodes.write().unwrap();
        if let Some(node) = nodes.get_mut(qualified_name) {
            node.description = Some(description.to_string());
            return true;
        }
        false
    }

    /// Update node enrichment data
    pub fn update_enrichment_data(
        &self,
        qualified_name: &str,
        classifications: Vec<String>,
        enrichment_data: Value,
    ) -> bool {
        let mut nodes = self.nodes.write().unwrap();
        if let Some(node) = nodes.get_mut(qualified_name) {
            node.node_classifications = Some(classifications);
            node.custom_enrichment_data = Some(enrichment_data);
            return true;
        }
        false
    }

    /// Get all nodes
    pub fn get_all_nodes(&self) -> Vec<MockGraphNode> {
        self.nodes.read().unwrap().values().cloned().collect()
    }

    /// Get nodes with description
    pub fn get_nodes_with_description(&self) -> Vec<MockGraphNode> {
        self.nodes.read().unwrap()
            .values()
            .filter(|n| n.description.is_some())
            .cloned()
            .collect()
    }

    /// Get nodes without description
    pub fn get_nodes_without_description(&self) -> Vec<MockGraphNode> {
        self.nodes.read().unwrap()
            .values()
            .filter(|n| n.description.is_none())
            .cloned()
            .collect()
    }

    /// Node count
    pub fn node_count(&self) -> usize {
        self.nodes.read().unwrap().len()
    }
}

// ============================================================================
// MOCK GRAPH API
// ============================================================================

/// Mock Graph API response
#[derive(Debug, Clone)]
pub struct MockGraphApiResponse {
    pub nodes: Vec<MockGraphNode>,
}

/// Mock Graph API
pub struct MockGraphApi {
    graph_store: std::sync::Arc<MockGraphStore>,
}

impl MockGraphApi {
    pub fn new(graph_store: std::sync::Arc<MockGraphStore>) -> Self {
        Self { graph_store }
    }

    /// GET /graph/nodes - Get all nodes
    pub fn get_nodes(&self) -> MockGraphApiResponse {
        MockGraphApiResponse {
            nodes: self.graph_store.get_all_nodes(),
        }
    }

    /// GET /graph/node/{qname} - Get single node
    pub fn get_node(&self, qualified_name: &str) -> Option<MockGraphNode> {
        self.graph_store.get_node(qualified_name)
    }

    /// GET /graph/full - Get full graph
    pub fn get_full_graph(&self) -> MockGraphApiResponse {
        MockGraphApiResponse {
            nodes: self.graph_store.get_all_nodes(),
        }
    }
}

// ============================================================================
// INTEGRATION TESTS - DESCRIPTION SYNTHESIS
// ============================================================================

#[test]
fn test_description_synthesis_from_enrichment_data() {
    let service = MockDescriptionSynthesisService::new();

    let enrichment_data = MockEnrichmentData {
        business_purpose: "Handles user authentication and session management".to_string(),
        complexity_level: "Medium".to_string(),
        dependencies: vec!["UserRepository".to_string(), "TokenService".to_string()],
        error_scenarios: vec!["Invalid credentials".to_string(), "Session expired".to_string()],
        design_patterns: vec!["Strategy Pattern".to_string(), "Factory Pattern".to_string()],
    };

    let input = MockDescriptionSynthesisInput {
        qualified_name: "com.example.service.AuthService".to_string(),
        node_type: "Class".to_string(),
        name: "AuthService".to_string(),
        file_path: "src/main/java/com/example/service/AuthService.java".to_string(),
        enrichment_data: enrichment_data.to_json(),
        classifications: vec!["Service".to_string(), "Security".to_string()],
    };

    let output = service.synthesize_description(&input);

    // Verify description contains key information
    assert!(!output.description.is_empty());
    assert!(output.description.contains("AuthService"));
    assert!(output.description.contains("Class"));
    assert!(output.description.contains("Service, Security")); // Classifications
    assert!(output.description.contains("user authentication")); // Business purpose
    assert!(output.description.contains("Medium")); // Complexity
    assert!(output.description.contains("UserRepository")); // Dependencies
    assert!(output.description.contains("Strategy Pattern")); // Design patterns
}

#[test]
fn test_description_synthesis_for_function() {
    let service = MockDescriptionSynthesisService::new();

    let enrichment_data = json!({
        "business_purpose": "Validates user input before processing",
        "complexity_level": "Low",
        "dependencies": ["Validator"],
        "error_scenarios": ["Invalid input format"],
        "design_patterns": []
    });

    let input = MockDescriptionSynthesisInput {
        qualified_name: "com.example.util.InputValidator.validate".to_string(),
        node_type: "Method".to_string(),
        name: "validate".to_string(),
        file_path: "src/main/java/com/example/util/InputValidator.java".to_string(),
        enrichment_data,
        classifications: vec!["Utility".to_string()],
    };

    let output = service.synthesize_description(&input);

    assert!(!output.description.is_empty());
    assert!(output.description.contains("validate"));
    assert!(output.description.contains("Method"));
    assert!(output.description.contains("Utility"));
    assert!(output.description.contains("Validates user input"));
}

#[test]
fn test_description_synthesis_with_empty_enrichment() {
    let service = MockDescriptionSynthesisService::new();

    let input = MockDescriptionSynthesisInput {
        qualified_name: "com.example.model.User".to_string(),
        node_type: "Class".to_string(),
        name: "User".to_string(),
        file_path: "src/main/java/com/example/model/User.java".to_string(),
        enrichment_data: json!({}),
        classifications: vec![],
    };

    let output = service.synthesize_description(&input);

    // Should still create a basic description
    assert!(!output.description.is_empty());
    assert!(output.description.contains("User"));
    assert!(output.description.contains("Class"));
}

#[test]
fn test_batch_description_synthesis() {
    let service = MockDescriptionSynthesisService::new();

    let entities = vec![
        ("Class", "com.example.service.UserService", "UserService", vec!["Service".to_string()]),
        ("Class", "com.example.repository.UserRepository", "UserRepository", vec!["Repository".to_string()]),
        ("Method", "com.example.service.UserService.createUser", "createUser", vec![]),
        ("Method", "com.example.service.UserService.deleteUser", "deleteUser", vec![]),
        ("Class", "com.example.controller.UserController", "UserController", vec!["Controller".to_string()]),
    ];

    for (node_type, qn, name, classifications) in &entities {
        let enrichment_data = json!({
            "business_purpose": format!("{} handles {} operations", name, node_type.to_lowercase()),
            "complexity_level": "Medium",
            "dependencies": [],
            "error_scenarios": [],
            "design_patterns": []
        });

        let input = MockDescriptionSynthesisInput {
            qualified_name: qn.to_string(),
            node_type: node_type.to_string(),
            name: name.to_string(),
            file_path: format!("src/{}.java", name),
            enrichment_data,
            classifications: classifications.clone(),
        };

        service.synthesize_description(&input);
    }

    // Verify all entities were synthesized
    assert_eq!(service.synthesis_count(), 5);

    // Verify each description is unique
    let history = service.get_history();
    let descriptions: Vec<&str> = history.iter().map(|h| h.description.as_str()).collect();
    let unique_count = descriptions.iter().collect::<std::collections::HashSet<_>>().len();
    assert_eq!(unique_count, 5);
}

// ============================================================================
// INTEGRATION TESTS - GRAPH API WITH NEW FIELDS
// ============================================================================

#[test]
fn test_graph_api_returns_description() {
    use std::sync::Arc;

    let graph_store = Arc::new(MockGraphStore::new());

    // Add node with description
    graph_store.add_node(MockGraphNode {
        id: "com.example.service.UserService".to_string(),
        node_type: "Class".to_string(),
        definition_type: "Class".to_string(),
        qualified_name: "com.example.service.UserService".to_string(),
        name: "UserService".to_string(),
        file_path: Some("src/main/java/com/example/service/UserService.java".to_string()),
        start_line: Some(10),
        end_line: Some(100),
        description: Some("UserService handles user account management including creation, update, and deletion. It is classified as Service. Dependencies: UserRepository, EventPublisher.".to_string()),
        node_classifications: Some(vec!["Service".to_string()]),
        custom_enrichment_data: Some(json!({
            "business_purpose": "User account management",
            "complexity_level": "Medium"
        })),
    });

    let api = MockGraphApi::new(graph_store);

    // Test get_node
    let node = api.get_node("com.example.service.UserService");
    assert!(node.is_some());

    let node = node.unwrap();
    assert!(node.description.is_some());
    assert!(node.description.as_ref().unwrap().contains("UserService"));
    assert!(node.node_classifications.is_some());
    assert!(node.node_classifications.as_ref().unwrap().contains(&"Service".to_string()));
    assert!(node.custom_enrichment_data.is_some());
}

#[test]
fn test_graph_api_returns_nodes_without_description() {
    use std::sync::Arc;

    let graph_store = Arc::new(MockGraphStore::new());

    // Add node without description (not yet enriched)
    graph_store.add_node(MockGraphNode {
        id: "com.example.model.User".to_string(),
        node_type: "Class".to_string(),
        definition_type: "Class".to_string(),
        qualified_name: "com.example.model.User".to_string(),
        name: "User".to_string(),
        file_path: Some("src/main/java/com/example/model/User.java".to_string()),
        start_line: Some(1),
        end_line: Some(50),
        description: None,
        node_classifications: None,
        custom_enrichment_data: None,
    });

    let api = MockGraphApi::new(graph_store);

    let node = api.get_node("com.example.model.User");
    assert!(node.is_some());

    let node = node.unwrap();
    assert!(node.description.is_none());
    assert!(node.node_classifications.is_none());
    assert!(node.custom_enrichment_data.is_none());
}

#[test]
fn test_graph_api_get_full_graph_with_descriptions() {
    use std::sync::Arc;

    let graph_store = Arc::new(MockGraphStore::new());

    // Add multiple nodes with varying enrichment states
    graph_store.add_node(MockGraphNode {
        id: "1".to_string(),
        node_type: "Class".to_string(),
        definition_type: "Class".to_string(),
        qualified_name: "com.example.EnrichedClass".to_string(),
        name: "EnrichedClass".to_string(),
        file_path: Some("src/EnrichedClass.java".to_string()),
        start_line: Some(1),
        end_line: Some(100),
        description: Some("Fully enriched class with description.".to_string()),
        node_classifications: Some(vec!["Entity".to_string()]),
        custom_enrichment_data: Some(json!({"field": "value"})),
    });

    graph_store.add_node(MockGraphNode {
        id: "2".to_string(),
        node_type: "Class".to_string(),
        definition_type: "Class".to_string(),
        qualified_name: "com.example.PartialClass".to_string(),
        name: "PartialClass".to_string(),
        file_path: Some("src/PartialClass.java".to_string()),
        start_line: Some(1),
        end_line: Some(50),
        description: None,
        node_classifications: Some(vec!["Service".to_string()]),
        custom_enrichment_data: None,
    });

    graph_store.add_node(MockGraphNode {
        id: "3".to_string(),
        node_type: "Method".to_string(),
        definition_type: "Method".to_string(),
        qualified_name: "com.example.EnrichedClass.process".to_string(),
        name: "process".to_string(),
        file_path: Some("src/EnrichedClass.java".to_string()),
        start_line: Some(20),
        end_line: Some(40),
        description: None,
        node_classifications: None,
        custom_enrichment_data: None,
    });

    let api = MockGraphApi::new(graph_store.clone());
    let response = api.get_full_graph();

    assert_eq!(response.nodes.len(), 3);

    // Count nodes with descriptions
    let nodes_with_desc = response.nodes.iter()
        .filter(|n| n.description.is_some())
        .count();
    assert_eq!(nodes_with_desc, 1);

    // Count nodes with classifications
    let nodes_with_class = response.nodes.iter()
        .filter(|n| n.node_classifications.is_some())
        .count();
    assert_eq!(nodes_with_class, 2);
}

// ============================================================================
// INTEGRATION TESTS - FULL PIPELINE
// ============================================================================

#[test]
fn test_full_enrichment_then_synthesis_pipeline() {
    use std::sync::Arc;

    let graph_store = Arc::new(MockGraphStore::new());
    let synthesis_service = MockDescriptionSynthesisService::new();

    // Step 1: Add raw node (from parsing)
    graph_store.add_node(MockGraphNode {
        id: "com.example.service.PaymentService".to_string(),
        node_type: "Class".to_string(),
        definition_type: "Class".to_string(),
        qualified_name: "com.example.service.PaymentService".to_string(),
        name: "PaymentService".to_string(),
        file_path: Some("src/main/java/com/example/service/PaymentService.java".to_string()),
        start_line: Some(15),
        end_line: Some(200),
        description: None,
        node_classifications: None,
        custom_enrichment_data: None,
    });

    // Step 2: Simulate enrichment (classification + custom fields)
    let enrichment_data = MockEnrichmentData {
        business_purpose: "Processes payment transactions including credit card, PayPal, and bank transfers".to_string(),
        complexity_level: "High".to_string(),
        dependencies: vec!["PaymentGateway".to_string(), "TransactionLogger".to_string(), "FraudDetector".to_string()],
        error_scenarios: vec![
            "Payment declined".to_string(),
            "Gateway timeout".to_string(),
            "Insufficient funds".to_string(),
        ],
        design_patterns: vec!["Strategy Pattern".to_string(), "Observer Pattern".to_string()],
    };

    let classifications = vec!["Service".to_string(), "Payment".to_string(), "Critical".to_string()];

    graph_store.update_enrichment_data(
        "com.example.service.PaymentService",
        classifications.clone(),
        enrichment_data.to_json(),
    );

    // Step 3: Synthesize description
    let node = graph_store.get_node("com.example.service.PaymentService").unwrap();
    let synthesis_input = MockDescriptionSynthesisInput {
        qualified_name: node.qualified_name.clone(),
        node_type: node.definition_type.clone(),
        name: node.name.clone(),
        file_path: node.file_path.unwrap_or_default(),
        enrichment_data: node.custom_enrichment_data.unwrap_or(json!({})),
        classifications: node.node_classifications.unwrap_or_default(),
    };

    let synthesis_output = synthesis_service.synthesize_description(&synthesis_input);

    // Step 4: Update node with description
    graph_store.update_description(
        "com.example.service.PaymentService",
        &synthesis_output.description,
    );

    // Step 5: Verify via API
    let api = MockGraphApi::new(graph_store.clone());
    let final_node = api.get_node("com.example.service.PaymentService").unwrap();

    // Verify all fields are populated
    assert!(final_node.description.is_some());
    assert!(final_node.node_classifications.is_some());
    assert!(final_node.custom_enrichment_data.is_some());

    // Verify description quality
    let desc = final_node.description.unwrap();
    assert!(desc.contains("PaymentService"));
    assert!(desc.contains("Service, Payment, Critical")); // Classifications
    assert!(desc.contains("payment transactions")); // Business purpose
    assert!(desc.contains("High")); // Complexity
    assert!(desc.contains("PaymentGateway")); // Dependencies
    assert!(desc.contains("Strategy Pattern")); // Design patterns
}

#[test]
fn test_batch_pipeline_multiple_entities() {
    use std::sync::Arc;

    let graph_store = Arc::new(MockGraphStore::new());
    let synthesis_service = MockDescriptionSynthesisService::new();

    // Add multiple raw nodes
    let entities = vec![
        ("Class", "com.example.entity.Order", "Order", vec!["Entity".to_string()]),
        ("Class", "com.example.service.OrderService", "OrderService", vec!["Service".to_string()]),
        ("Class", "com.example.controller.OrderController", "OrderController", vec!["Controller".to_string()]),
        ("Method", "com.example.service.OrderService.createOrder", "createOrder", vec![]),
        ("Method", "com.example.service.OrderService.cancelOrder", "cancelOrder", vec![]),
    ];

    // Step 1: Add all nodes
    for (def_type, qn, name, _) in &entities {
        graph_store.add_node(MockGraphNode {
            id: qn.to_string(),
            node_type: def_type.to_string(),
            definition_type: def_type.to_string(),
            qualified_name: qn.to_string(),
            name: name.to_string(),
            file_path: Some(format!("src/{}.java", name)),
            start_line: Some(1),
            end_line: Some(100),
            description: None,
            node_classifications: None,
            custom_enrichment_data: None,
        });
    }

    // Step 2: Enrich and synthesize each
    for (def_type, qn, name, classifications) in &entities {
        let enrichment_data = json!({
            "business_purpose": format!("{} handles {} operations", name, def_type.to_lowercase()),
            "complexity_level": "Medium",
            "dependencies": ["SomeService"],
            "error_scenarios": ["Error scenario"],
            "design_patterns": []
        });

        // Update enrichment
        graph_store.update_enrichment_data(qn, classifications.clone(), enrichment_data.clone());

        // Synthesize description
        let input = MockDescriptionSynthesisInput {
            qualified_name: qn.to_string(),
            node_type: def_type.to_string(),
            name: name.to_string(),
            file_path: format!("src/{}.java", name),
            enrichment_data,
            classifications: classifications.clone(),
        };

        let output = synthesis_service.synthesize_description(&input);
        graph_store.update_description(qn, &output.description);
    }

    // Verify all nodes have descriptions
    let nodes_with_desc = graph_store.get_nodes_with_description();
    assert_eq!(nodes_with_desc.len(), 5);

    // Verify via API
    let api = MockGraphApi::new(graph_store);
    let response = api.get_full_graph();

    for node in &response.nodes {
        assert!(node.description.is_some(), "Node {} should have description", node.qualified_name);
    }
}

// ============================================================================
// INTEGRATION TESTS - EDGE CASES
// ============================================================================

#[test]
fn test_synthesis_with_special_characters() {
    let service = MockDescriptionSynthesisService::new();

    let enrichment_data = json!({
        "business_purpose": "Handles JSON/XML parsing & serialization <data>",
        "complexity_level": "Medium",
        "dependencies": ["Jackson", "JAXB"],
        "error_scenarios": ["Invalid JSON: 'missing field'"],
        "design_patterns": []
    });

    let input = MockDescriptionSynthesisInput {
        qualified_name: "com.example.util.DataParser".to_string(),
        node_type: "Class".to_string(),
        name: "DataParser".to_string(),
        file_path: "src/main/java/com/example/util/DataParser.java".to_string(),
        enrichment_data,
        classifications: vec!["Utility".to_string()],
    };

    let output = service.synthesize_description(&input);

    assert!(!output.description.is_empty());
    assert!(output.description.contains("DataParser"));
}

#[test]
fn test_synthesis_with_unicode_content() {
    let service = MockDescriptionSynthesisService::new();

    let enrichment_data = json!({
        "business_purpose": "国际化支持 - Internationalization support for 日本語, 한국어, العربية",
        "complexity_level": "High",
        "dependencies": [],
        "error_scenarios": [],
        "design_patterns": []
    });

    let input = MockDescriptionSynthesisInput {
        qualified_name: "com.example.i18n.MessageService".to_string(),
        node_type: "Class".to_string(),
        name: "MessageService".to_string(),
        file_path: "src/main/java/com/example/i18n/MessageService.java".to_string(),
        enrichment_data,
        classifications: vec!["Service".to_string(), "i18n".to_string()],
    };

    let output = service.synthesize_description(&input);

    assert!(!output.description.is_empty());
    assert!(output.description.contains("MessageService"));
    assert!(output.description.contains("Internationalization"));
}

#[test]
fn test_synthesis_with_very_long_enrichment() {
    let service = MockDescriptionSynthesisService::new();

    // Create very long dependencies list
    let long_deps: Vec<String> = (0..50)
        .map(|i| format!("DependencyService{}", i))
        .collect();

    let enrichment_data = json!({
        "business_purpose": "A".repeat(1000), // Very long business purpose
        "complexity_level": "Critical",
        "dependencies": long_deps,
        "error_scenarios": [],
        "design_patterns": ["Pattern1", "Pattern2", "Pattern3"]
    });

    let input = MockDescriptionSynthesisInput {
        qualified_name: "com.example.mega.MegaService".to_string(),
        node_type: "Class".to_string(),
        name: "MegaService".to_string(),
        file_path: "src/main/java/com/example/mega/MegaService.java".to_string(),
        enrichment_data,
        classifications: vec!["Service".to_string()],
    };

    let output = service.synthesize_description(&input);

    // Should handle long content without panic
    assert!(!output.description.is_empty());
    assert!(output.description.contains("MegaService"));
}

// ============================================================================
// INTEGRATION TESTS - CONCURRENT ACCESS
// ============================================================================

#[test]
fn test_concurrent_synthesis_thread_safety() {
    use std::sync::Arc;
    use std::thread;

    let service = Arc::new(MockDescriptionSynthesisService::new());
    let graph_store = Arc::new(MockGraphStore::new());

    // Pre-populate graph
    for i in 0..10 {
        graph_store.add_node(MockGraphNode {
            id: format!("node_{}", i),
            node_type: "Class".to_string(),
            definition_type: "Class".to_string(),
            qualified_name: format!("com.example.Class{}", i),
            name: format!("Class{}", i),
            file_path: Some(format!("src/Class{}.java", i)),
            start_line: Some(1),
            end_line: Some(100),
            description: None,
            node_classifications: None,
            custom_enrichment_data: None,
        });
    }

    let mut handles = vec![];

    // Spawn threads to synthesize descriptions concurrently
    for i in 0..10 {
        let service_clone = Arc::clone(&service);
        let store_clone = Arc::clone(&graph_store);

        let handle = thread::spawn(move || {
            let input = MockDescriptionSynthesisInput {
                qualified_name: format!("com.example.Class{}", i),
                node_type: "Class".to_string(),
                name: format!("Class{}", i),
                file_path: format!("src/Class{}.java", i),
                enrichment_data: json!({
                    "business_purpose": format!("Class {} purpose", i),
                    "complexity_level": "Medium",
                    "dependencies": [],
                    "error_scenarios": [],
                    "design_patterns": []
                }),
                classifications: vec!["Service".to_string()],
            };

            let output = service_clone.synthesize_description(&input);
            store_clone.update_description(&format!("com.example.Class{}", i), &output.description);
        });

        handles.push(handle);
    }

    // Wait for all threads
    for handle in handles {
        handle.join().expect("Thread panicked");
    }

    // Verify all syntheses completed
    assert_eq!(service.synthesis_count(), 10);

    // Verify all nodes have descriptions
    let nodes_with_desc = graph_store.get_nodes_with_description();
    assert_eq!(nodes_with_desc.len(), 10);
}

// ============================================================================
// INTEGRATION TESTS - STATISTICS
// ============================================================================

#[test]
fn test_synthesis_statistics() {
    use std::sync::Arc;

    let graph_store = Arc::new(MockGraphStore::new());
    let synthesis_service = MockDescriptionSynthesisService::new();

    // Add nodes with varying enrichment states
    let mut enriched_count = 0;
    let mut unenriched_count = 0;

    for i in 0..20 {
        let is_enriched = i % 3 == 0; // Every 3rd node is enriched

        graph_store.add_node(MockGraphNode {
            id: format!("node_{}", i),
            node_type: "Class".to_string(),
            definition_type: "Class".to_string(),
            qualified_name: format!("com.example.Class{}", i),
            name: format!("Class{}", i),
            file_path: Some(format!("src/Class{}.java", i)),
            start_line: Some(1),
            end_line: Some(100),
            description: None,
            node_classifications: if is_enriched { Some(vec!["Service".to_string()]) } else { None },
            custom_enrichment_data: if is_enriched {
                Some(json!({"business_purpose": "Test"}))
            } else {
                None
            },
        });

        if is_enriched {
            enriched_count += 1;
        } else {
            unenriched_count += 1;
        }
    }

    // Synthesize descriptions only for enriched nodes
    for node in graph_store.get_all_nodes() {
        if node.custom_enrichment_data.is_some() {
            let input = MockDescriptionSynthesisInput {
                qualified_name: node.qualified_name.clone(),
                node_type: node.definition_type.clone(),
                name: node.name.clone(),
                file_path: node.file_path.unwrap_or_default(),
                enrichment_data: node.custom_enrichment_data.unwrap_or(json!({})),
                classifications: node.node_classifications.unwrap_or_default(),
            };

            let output = synthesis_service.synthesize_description(&input);
            graph_store.update_description(&node.qualified_name, &output.description);
        }
    }

    // Verify statistics
    assert_eq!(synthesis_service.synthesis_count(), enriched_count);
    assert_eq!(graph_store.get_nodes_with_description().len(), enriched_count);
    assert_eq!(graph_store.get_nodes_without_description().len(), unenriched_count);
}
