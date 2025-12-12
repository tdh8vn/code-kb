//! Integration tests for CustomEnrichmentService edge creation (P9-032)
//!
//! Tests the full flow of:
//! 1. Dynamic Node creation (JSP → View nodes)
//! 2. Enrichment with edge_rules (Controller → View relationships)
//! 3. Edge resolution from LLM extracted data
//!
//! Uses mock LLM provider and in-memory data structures to simulate
//! the full pipeline without external dependencies.

use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use async_trait::async_trait;
use serde_json::{json, Value};

use code_graph_rag::ai::{LLMProvider, LLMConfig, LLMResponse, ChatMessage, TokenUsage};
use code_graph_rag::error::AppError;
use code_graph_rag::models::dynamic_node_type::{EdgeRule, MatchStrategy, OutputFieldDef, OutputFieldType};

// ============================================================================
// MOCK LLM PROVIDER
// ============================================================================

/// Mock LLM Provider for testing
///
/// Returns predefined responses based on prompt content matching.
pub struct MockLLMProvider {
    /// Predefined responses keyed by prompt substring
    responses: HashMap<String, Value>,
    /// Call history for verification
    call_history: RwLock<Vec<String>>,
    /// Default response if no match found
    default_response: Value,
}

impl MockLLMProvider {
    pub fn new() -> Self {
        Self {
            responses: HashMap::new(),
            call_history: RwLock::new(Vec::new()),
            default_response: json!({}),
        }
    }

    /// Add a response for prompts containing the given key
    pub fn with_response(mut self, key: impl Into<String>, response: Value) -> Self {
        self.responses.insert(key.into(), response);
        self
    }

    /// Set default response
    pub fn with_default_response(mut self, response: Value) -> Self {
        self.default_response = response;
        self
    }

    /// Get call history
    pub fn get_call_history(&self) -> Vec<String> {
        self.call_history.read().unwrap().clone()
    }

    /// Get call count
    pub fn call_count(&self) -> usize {
        self.call_history.read().unwrap().len()
    }

    fn find_response(&self, prompt: &str) -> Value {
        for (key, response) in &self.responses {
            if prompt.contains(key) {
                return response.clone();
            }
        }
        self.default_response.clone()
    }
}

#[async_trait]
impl LLMProvider for MockLLMProvider {
    fn name(&self) -> &str {
        "mock"
    }

    async fn chat(
        &self,
        messages: Vec<ChatMessage>,
        _config: Option<LLMConfig>,
    ) -> Result<LLMResponse, AppError> {
        // Combine all message content for matching
        let combined_prompt: String = messages
            .iter()
            .map(|m| m.content.clone())
            .collect::<Vec<_>>()
            .join("\n");

        // Record the call
        self.call_history.write().unwrap().push(combined_prompt.clone());

        // Find matching response
        let response_data = self.find_response(&combined_prompt);
        let content = serde_json::to_string(&response_data).unwrap();

        Ok(LLMResponse {
            content,
            usage: Some(TokenUsage {
                prompt_tokens: 100,
                completion_tokens: 50,
                total_tokens: 150,
            }),
            model: "mock-model".to_string(),
            finish_reason: Some("stop".to_string()),
        })
    }
}

// ============================================================================
// MOCK GRAPH DATABASE
// ============================================================================

/// Mock graph node
#[derive(Debug, Clone)]
pub struct MockNode {
    pub node_type: String,
    pub qualified_name: String,
    pub name: String,
    pub tenant_id: String,
    pub file_path: Option<String>,
    pub properties: HashMap<String, String>,
}

/// Mock graph edge
#[derive(Debug, Clone)]
pub struct MockEdge {
    pub source_qn: String,
    pub target_qn: String,
    pub edge_type: String,
    pub tenant_id: String,
}

/// Mock FalkorDB-like graph store
pub struct MockGraphStore {
    nodes: RwLock<Vec<MockNode>>,
    edges: RwLock<Vec<MockEdge>>,
}

impl MockGraphStore {
    pub fn new() -> Self {
        Self {
            nodes: RwLock::new(Vec::new()),
            edges: RwLock::new(Vec::new()),
        }
    }

    /// Add a node to the graph
    pub fn add_node(&self, node: MockNode) {
        self.nodes.write().unwrap().push(node);
    }

    /// Add a View node (convenience method)
    pub fn add_view_node(&self, name: &str, tenant_id: &str) {
        self.add_node(MockNode {
            node_type: "View".to_string(),
            qualified_name: format!("views/{}.jsp::View", name),
            name: name.to_string(),
            tenant_id: tenant_id.to_string(),
            file_path: Some(format!("src/main/webapp/WEB-INF/views/{}.jsp", name)),
            properties: HashMap::new(),
        });
    }

    /// Add a Class node (convenience method)
    pub fn add_class_node(&self, qualified_name: &str, name: &str, tenant_id: &str) {
        self.add_node(MockNode {
            node_type: "Class".to_string(),
            qualified_name: qualified_name.to_string(),
            name: name.to_string(),
            tenant_id: tenant_id.to_string(),
            file_path: None,
            properties: HashMap::new(),
        });
    }

    /// Add an edge to the graph
    pub fn add_edge(&self, edge: MockEdge) {
        self.edges.write().unwrap().push(edge);
    }

    /// Find node by property
    pub fn find_node_by_property(
        &self,
        node_type: &str,
        property: &str,
        value: &str,
        tenant_id: &str,
    ) -> Option<MockNode> {
        let nodes = self.nodes.read().unwrap();
        nodes.iter()
            .find(|n| {
                n.node_type == node_type &&
                n.tenant_id == tenant_id &&
                match property {
                    "name" => n.name == value,
                    "qualified_name" => n.qualified_name == value,
                    "file_path" => n.file_path.as_deref() == Some(value),
                    _ => n.properties.get(property) == Some(&value.to_string()),
                }
            })
            .cloned()
    }

    /// Get all edges
    pub fn get_edges(&self) -> Vec<MockEdge> {
        self.edges.read().unwrap().clone()
    }

    /// Get edges by source
    pub fn get_edges_from(&self, source_qn: &str) -> Vec<MockEdge> {
        self.edges.read().unwrap()
            .iter()
            .filter(|e| e.source_qn == source_qn)
            .cloned()
            .collect()
    }

    /// Count edges
    pub fn edge_count(&self) -> usize {
        self.edges.read().unwrap().len()
    }

    /// Count nodes
    pub fn node_count(&self) -> usize {
        self.nodes.read().unwrap().len()
    }
}

// ============================================================================
// EDGE RESOLUTION LOGIC (Extracted for testing)
// ============================================================================

/// Simulates the edge resolution logic from CustomEnrichmentService
pub struct EdgeResolver {
    graph_store: Arc<MockGraphStore>,
}

impl EdgeResolver {
    pub fn new(graph_store: Arc<MockGraphStore>) -> Self {
        Self { graph_store }
    }

    /// Extract field values from JSON (same logic as service)
    pub fn get_field_values(&self, data: &Value, field_name: &str) -> Vec<String> {
        data.get(field_name)
            .map(|v| {
                if let Some(arr) = v.as_array() {
                    arr.iter()
                        .filter_map(|item| item.as_str().map(String::from))
                        .collect()
                } else if let Some(s) = v.as_str() {
                    vec![s.to_string()]
                } else {
                    vec![]
                }
            })
            .unwrap_or_default()
    }

    /// Find target node based on match strategy
    pub fn find_target_node(
        &self,
        tenant_id: &str,
        value: &str,
        target_node_type: &str,
        match_strategy: &MatchStrategy,
        regex_pattern: Option<&str>,
        target_property: Option<&str>,
    ) -> Option<String> {
        // Determine property to match
        let property = match (match_strategy, target_property) {
            (_, Some(prop)) => prop,
            (MatchStrategy::QualifiedName, None) => "qualified_name",
            (MatchStrategy::SimpleName, None) => "name",
            (MatchStrategy::FilePath, None) => "file_path",
            (MatchStrategy::Regex, None) => "qualified_name",
        };

        // Transform value based on strategy
        let match_value = match match_strategy {
            MatchStrategy::Regex => {
                if let Some(pattern) = regex_pattern {
                    regex::Regex::new(pattern)
                        .ok()
                        .and_then(|re| {
                            re.captures(value)
                                .and_then(|caps| caps.get(1).or(caps.get(0)))
                                .map(|m| m.as_str().to_string())
                        })
                        .unwrap_or_else(|| value.to_string())
                } else {
                    value.to_string()
                }
            }
            _ => value.to_string(),
        };

        // Find the node
        self.graph_store
            .find_node_by_property(target_node_type, property, &match_value, tenant_id)
            .map(|n| n.qualified_name)
    }

    /// Create edges from edge rules
    pub fn create_edges_from_rules(
        &self,
        tenant_id: &str,
        source_qn: &str,
        enrichment_data: &Value,
        edge_rules: &[EdgeRule],
    ) -> Vec<MockEdge> {
        let mut created_edges = Vec::new();

        for rule in edge_rules {
            let values = self.get_field_values(enrichment_data, &rule.field);

            for value in values {
                if let Some(target_qn) = self.find_target_node(
                    tenant_id,
                    &value,
                    &rule.target_node_type,
                    &rule.match_strategy,
                    rule.regex_pattern.as_deref(),
                    rule.target_property.as_deref(),
                ) {
                    let edge = MockEdge {
                        source_qn: source_qn.to_string(),
                        target_qn,
                        edge_type: rule.edge_type.clone(),
                        tenant_id: tenant_id.to_string(),
                    };
                    self.graph_store.add_edge(edge.clone());
                    created_edges.push(edge);
                }
            }
        }

        created_edges
    }
}

// ============================================================================
// INTEGRATION TESTS
// ============================================================================

#[test]
fn test_mock_llm_provider_returns_predefined_response() {
    let provider = MockLLMProvider::new()
        .with_response("HomeController", json!({
            "description": "Home page controller",
            "view_references": ["home", "dashboard"]
        }))
        .with_default_response(json!({"description": "Unknown"}));

    // Test matching response
    let response = provider.find_response("Analyze HomeController class");
    assert_eq!(response["view_references"], json!(["home", "dashboard"]));

    // Test default response
    let response = provider.find_response("Some other prompt");
    assert_eq!(response["description"], "Unknown");
}

#[test]
fn test_mock_graph_store_find_by_name() {
    let store = MockGraphStore::new();
    store.add_view_node("home", "project_1");
    store.add_view_node("dashboard", "project_1");

    // Find by name
    let node = store.find_node_by_property("View", "name", "home", "project_1");
    assert!(node.is_some());
    assert_eq!(node.unwrap().name, "home");

    // Not found
    let node = store.find_node_by_property("View", "name", "nonexistent", "project_1");
    assert!(node.is_none());

    // Wrong tenant
    let node = store.find_node_by_property("View", "name", "home", "project_2");
    assert!(node.is_none());
}

#[test]
fn test_edge_resolver_extract_string_array() {
    let store = Arc::new(MockGraphStore::new());
    let resolver = EdgeResolver::new(store);

    let data = json!({
        "view_references": ["home", "dashboard", "settings"]
    });

    let values = resolver.get_field_values(&data, "view_references");
    assert_eq!(values.len(), 3);
    assert!(values.contains(&"home".to_string()));
}

#[test]
fn test_edge_resolver_extract_single_string() {
    let store = Arc::new(MockGraphStore::new());
    let resolver = EdgeResolver::new(store);

    let data = json!({
        "entity_class": "com.example.User"
    });

    let values = resolver.get_field_values(&data, "entity_class");
    assert_eq!(values.len(), 1);
    assert_eq!(values[0], "com.example.User");
}

#[test]
fn test_edge_resolver_find_by_simple_name() {
    let store = Arc::new(MockGraphStore::new());
    store.add_view_node("home", "project_1");
    store.add_view_node("dashboard", "project_1");

    let resolver = EdgeResolver::new(store);

    let target = resolver.find_target_node(
        "project_1",
        "home",
        "View",
        &MatchStrategy::SimpleName,
        None,
        None,
    );

    assert!(target.is_some());
    assert_eq!(target.unwrap(), "views/home.jsp::View");
}

#[test]
fn test_edge_resolver_find_by_qualified_name() {
    let store = Arc::new(MockGraphStore::new());
    store.add_class_node("com.example.UserService", "UserService", "project_1");
    store.add_class_node("com.example.EmailService", "EmailService", "project_1");

    let resolver = EdgeResolver::new(store);

    let target = resolver.find_target_node(
        "project_1",
        "com.example.UserService",
        "Class",
        &MatchStrategy::QualifiedName,
        None,
        None,
    );

    assert!(target.is_some());
    assert_eq!(target.unwrap(), "com.example.UserService");
}

// ============================================================================
// CONTROLLER → VIEW RELATIONSHIP INTEGRATION TESTS
// ============================================================================

#[test]
fn test_controller_to_view_edge_creation() {
    // Setup: Create View nodes (simulating Dynamic Node step)
    let store = Arc::new(MockGraphStore::new());
    store.add_view_node("login", "project_1");
    store.add_view_node("register", "project_1");
    store.add_view_node("forgot-password", "project_1");

    let resolver = EdgeResolver::new(store.clone());

    // Simulate LLM enrichment response for Controller
    let enrichment_data = json!({
        "description": "Handles user authentication",
        "business_purpose": "Login and authentication management",
        "layer": "Presentation",
        "view_references": ["login", "register", "forgot-password"]
    });

    // Edge rules from template
    let edge_rules = vec![
        EdgeRule {
            field: "view_references".to_string(),
            edge_type: "RENDERS".to_string(),
            target_node_type: "View".to_string(),
            match_strategy: MatchStrategy::SimpleName,
            regex_pattern: None,
            target_property: None,
        },
    ];

    // Create edges
    let edges = resolver.create_edges_from_rules(
        "project_1",
        "com.example.AuthController",
        &enrichment_data,
        &edge_rules,
    );

    // Verify
    assert_eq!(edges.len(), 3);
    assert_eq!(store.edge_count(), 3);

    // Check edge details
    let login_edge = edges.iter().find(|e| e.target_qn.contains("login"));
    assert!(login_edge.is_some());
    assert_eq!(login_edge.unwrap().edge_type, "RENDERS");
    assert_eq!(login_edge.unwrap().source_qn, "com.example.AuthController");
}

#[test]
fn test_service_to_repository_edge_creation() {
    // Setup: Create Class nodes
    let store = Arc::new(MockGraphStore::new());
    store.add_class_node("com.example.UserRepository", "UserRepository", "project_1");
    store.add_class_node("com.example.EmailService", "EmailService", "project_1");

    let resolver = EdgeResolver::new(store.clone());

    // Simulate LLM enrichment response for Service
    let enrichment_data = json!({
        "description": "User management service",
        "layer": "Business",
        "dependencies": [
            "com.example.UserRepository",
            "com.example.EmailService"
        ]
    });

    // Edge rules
    let edge_rules = vec![
        EdgeRule {
            field: "dependencies".to_string(),
            edge_type: "DEPENDS_ON".to_string(),
            target_node_type: "Class".to_string(),
            match_strategy: MatchStrategy::QualifiedName,
            regex_pattern: None,
            target_property: None,
        },
    ];

    // Create edges
    let edges = resolver.create_edges_from_rules(
        "project_1",
        "com.example.UserService",
        &enrichment_data,
        &edge_rules,
    );

    // Verify
    assert_eq!(edges.len(), 2);

    // Check for DEPENDS_ON edges
    for edge in &edges {
        assert_eq!(edge.edge_type, "DEPENDS_ON");
        assert_eq!(edge.source_qn, "com.example.UserService");
    }
}

#[test]
fn test_multiple_edge_rules_on_single_entity() {
    // Setup graph
    let store = Arc::new(MockGraphStore::new());

    // View nodes
    store.add_view_node("users/list", "project_1");
    store.add_view_node("users/detail", "project_1");

    // Service nodes (using simple name match)
    store.add_node(MockNode {
        node_type: "Class".to_string(),
        qualified_name: "com.example.UserService".to_string(),
        name: "UserService".to_string(),
        tenant_id: "project_1".to_string(),
        file_path: None,
        properties: HashMap::new(),
    });
    store.add_node(MockNode {
        node_type: "Class".to_string(),
        qualified_name: "com.example.AuditService".to_string(),
        name: "AuditService".to_string(),
        tenant_id: "project_1".to_string(),
        file_path: None,
        properties: HashMap::new(),
    });

    let resolver = EdgeResolver::new(store.clone());

    // Enrichment data with multiple relationship types
    let enrichment_data = json!({
        "description": "User management controller",
        "view_references": ["users/list", "users/detail"],
        "service_dependencies": ["UserService", "AuditService"]
    });

    // Multiple edge rules
    let edge_rules = vec![
        EdgeRule {
            field: "view_references".to_string(),
            edge_type: "RENDERS".to_string(),
            target_node_type: "View".to_string(),
            match_strategy: MatchStrategy::SimpleName,
            regex_pattern: None,
            target_property: None,
        },
        EdgeRule {
            field: "service_dependencies".to_string(),
            edge_type: "USES".to_string(),
            target_node_type: "Class".to_string(),
            match_strategy: MatchStrategy::SimpleName,
            regex_pattern: None,
            target_property: None,
        },
    ];

    // Create all edges
    let edges = resolver.create_edges_from_rules(
        "project_1",
        "com.example.UserController",
        &enrichment_data,
        &edge_rules,
    );

    // Should have 4 edges total: 2 RENDERS + 2 USES
    assert_eq!(edges.len(), 4);

    let renders_count = edges.iter().filter(|e| e.edge_type == "RENDERS").count();
    let uses_count = edges.iter().filter(|e| e.edge_type == "USES").count();

    assert_eq!(renders_count, 2);
    assert_eq!(uses_count, 2);
}

#[test]
fn test_edge_not_created_when_target_not_found() {
    let store = Arc::new(MockGraphStore::new());
    // Note: NOT adding any View nodes

    let resolver = EdgeResolver::new(store.clone());

    let enrichment_data = json!({
        "view_references": ["nonexistent_view"]
    });

    let edge_rules = vec![
        EdgeRule {
            field: "view_references".to_string(),
            edge_type: "RENDERS".to_string(),
            target_node_type: "View".to_string(),
            match_strategy: MatchStrategy::SimpleName,
            regex_pattern: None,
            target_property: None,
        },
    ];

    let edges = resolver.create_edges_from_rules(
        "project_1",
        "com.example.Controller",
        &enrichment_data,
        &edge_rules,
    );

    // No edges should be created
    assert_eq!(edges.len(), 0);
    assert_eq!(store.edge_count(), 0);
}

#[test]
fn test_partial_edge_creation_when_some_targets_not_found() {
    let store = Arc::new(MockGraphStore::new());
    store.add_view_node("home", "project_1");
    // Note: "nonexistent" view NOT added

    let resolver = EdgeResolver::new(store.clone());

    let enrichment_data = json!({
        "view_references": ["home", "nonexistent"]
    });

    let edge_rules = vec![
        EdgeRule {
            field: "view_references".to_string(),
            edge_type: "RENDERS".to_string(),
            target_node_type: "View".to_string(),
            match_strategy: MatchStrategy::SimpleName,
            regex_pattern: None,
            target_property: None,
        },
    ];

    let edges = resolver.create_edges_from_rules(
        "project_1",
        "com.example.Controller",
        &enrichment_data,
        &edge_rules,
    );

    // Only 1 edge should be created (for "home")
    assert_eq!(edges.len(), 1);
    assert!(edges[0].target_qn.contains("home"));
}

#[test]
fn test_regex_match_strategy() {
    let store = Arc::new(MockGraphStore::new());
    store.add_class_node("com.example.service.UserService", "UserService", "project_1");

    let resolver = EdgeResolver::new(store.clone());

    // Value contains full import statement
    let enrichment_data = json!({
        "imports": ["import com.example.service.UserService;"]
    });

    let edge_rules = vec![
        EdgeRule {
            field: "imports".to_string(),
            edge_type: "IMPORTS".to_string(),
            target_node_type: "Class".to_string(),
            match_strategy: MatchStrategy::Regex,
            regex_pattern: Some(r"import\s+(.+);".to_string()),
            target_property: None,
        },
    ];

    let edges = resolver.create_edges_from_rules(
        "project_1",
        "com.example.MyClass",
        &enrichment_data,
        &edge_rules,
    );

    assert_eq!(edges.len(), 1);
    assert_eq!(edges[0].edge_type, "IMPORTS");
    assert_eq!(edges[0].target_qn, "com.example.service.UserService");
}

#[test]
fn test_file_path_match_strategy() {
    let store = Arc::new(MockGraphStore::new());
    store.add_node(MockNode {
        node_type: "File".to_string(),
        qualified_name: "templates/header.html::File".to_string(),
        name: "header.html".to_string(),
        tenant_id: "project_1".to_string(),
        file_path: Some("src/main/resources/templates/header.html".to_string()),
        properties: HashMap::new(),
    });

    let resolver = EdgeResolver::new(store.clone());

    let enrichment_data = json!({
        "template_files": ["src/main/resources/templates/header.html"]
    });

    let edge_rules = vec![
        EdgeRule {
            field: "template_files".to_string(),
            edge_type: "INCLUDES".to_string(),
            target_node_type: "File".to_string(),
            match_strategy: MatchStrategy::FilePath,
            regex_pattern: None,
            target_property: None,
        },
    ];

    let edges = resolver.create_edges_from_rules(
        "project_1",
        "some.Template",
        &enrichment_data,
        &edge_rules,
    );

    assert_eq!(edges.len(), 1);
    assert_eq!(edges[0].edge_type, "INCLUDES");
}

#[test]
fn test_custom_target_property() {
    let store = Arc::new(MockGraphStore::new());
    store.add_node(MockNode {
        node_type: "Feature".to_string(),
        qualified_name: "feature::AUTH".to_string(),
        name: "Authentication".to_string(),
        tenant_id: "project_1".to_string(),
        file_path: None,
        properties: [("code".to_string(), "AUTH".to_string())].into_iter().collect(),
    });

    let resolver = EdgeResolver::new(store.clone());

    let enrichment_data = json!({
        "feature_codes": ["AUTH"]
    });

    let edge_rules = vec![
        EdgeRule {
            field: "feature_codes".to_string(),
            edge_type: "IMPLEMENTS".to_string(),
            target_node_type: "Feature".to_string(),
            match_strategy: MatchStrategy::QualifiedName,
            regex_pattern: None,
            target_property: Some("code".to_string()),
        },
    ];

    let edges = resolver.create_edges_from_rules(
        "project_1",
        "com.example.AuthService",
        &enrichment_data,
        &edge_rules,
    );

    assert_eq!(edges.len(), 1);
    assert_eq!(edges[0].edge_type, "IMPLEMENTS");
    assert_eq!(edges[0].target_qn, "feature::AUTH");
}

#[test]
fn test_tenant_isolation() {
    let store = Arc::new(MockGraphStore::new());
    store.add_view_node("home", "project_1");
    store.add_view_node("home", "project_2");

    let resolver = EdgeResolver::new(store.clone());

    let enrichment_data = json!({
        "view_references": ["home"]
    });

    let edge_rules = vec![
        EdgeRule {
            field: "view_references".to_string(),
            edge_type: "RENDERS".to_string(),
            target_node_type: "View".to_string(),
            match_strategy: MatchStrategy::SimpleName,
            regex_pattern: None,
            target_property: None,
        },
    ];

    // Create edges for project_1
    let edges = resolver.create_edges_from_rules(
        "project_1",
        "com.example.Controller",
        &enrichment_data,
        &edge_rules,
    );

    assert_eq!(edges.len(), 1);
    assert_eq!(edges[0].tenant_id, "project_1");

    // Verify tenant isolation - edge should only connect to project_1's View
    let target = &edges[0].target_qn;
    let target_node = store.find_node_by_property("View", "qualified_name", target, "project_1");
    assert!(target_node.is_some());
}

#[test]
fn test_empty_field_values() {
    let store = Arc::new(MockGraphStore::new());
    store.add_view_node("home", "project_1");

    let resolver = EdgeResolver::new(store.clone());

    // Empty array
    let enrichment_data = json!({
        "view_references": []
    });

    let edge_rules = vec![
        EdgeRule {
            field: "view_references".to_string(),
            edge_type: "RENDERS".to_string(),
            target_node_type: "View".to_string(),
            match_strategy: MatchStrategy::SimpleName,
            regex_pattern: None,
            target_property: None,
        },
    ];

    let edges = resolver.create_edges_from_rules(
        "project_1",
        "com.example.Controller",
        &enrichment_data,
        &edge_rules,
    );

    assert_eq!(edges.len(), 0);
}

#[test]
fn test_missing_field() {
    let store = Arc::new(MockGraphStore::new());
    store.add_view_node("home", "project_1");

    let resolver = EdgeResolver::new(store.clone());

    // No view_references field
    let enrichment_data = json!({
        "description": "Some description"
    });

    let edge_rules = vec![
        EdgeRule {
            field: "view_references".to_string(),
            edge_type: "RENDERS".to_string(),
            target_node_type: "View".to_string(),
            match_strategy: MatchStrategy::SimpleName,
            regex_pattern: None,
            target_property: None,
        },
    ];

    let edges = resolver.create_edges_from_rules(
        "project_1",
        "com.example.Controller",
        &enrichment_data,
        &edge_rules,
    );

    assert_eq!(edges.len(), 0);
}

// ============================================================================
// FULL PIPELINE SIMULATION TESTS
// ============================================================================

#[test]
fn test_full_pipeline_dynamic_node_then_enrichment() {
    // Step 1: Simulate Dynamic Node creation (JSP → View)
    let store = Arc::new(MockGraphStore::new());

    // These would be created by DynamicNodeProcessor from JSP files
    let jsp_files = vec![
        ("login", "src/main/webapp/WEB-INF/views/login.jsp"),
        ("dashboard", "src/main/webapp/WEB-INF/views/dashboard.jsp"),
        ("profile", "src/main/webapp/WEB-INF/views/profile.jsp"),
    ];

    for (name, _path) in &jsp_files {
        store.add_view_node(name, "project_1");
    }

    assert_eq!(store.node_count(), 3);

    // Step 2: Simulate enrichment of Java Controller with edge_rules
    let resolver = EdgeResolver::new(store.clone());

    // LLM would extract these view references from the controller code
    let llm_response = json!({
        "description": "Main application controller",
        "business_purpose": "Handles main navigation and user flows",
        "layer": "Presentation",
        "view_references": ["login", "dashboard", "profile"],
        "patterns": ["MVC Controller", "Front Controller"]
    });

    // Template's edge rules
    let edge_rules = vec![
        EdgeRule {
            field: "view_references".to_string(),
            edge_type: "RENDERS".to_string(),
            target_node_type: "View".to_string(),
            match_strategy: MatchStrategy::SimpleName,
            regex_pattern: None,
            target_property: None,
        },
    ];

    // Create edges
    let edges = resolver.create_edges_from_rules(
        "project_1",
        "com.example.MainController",
        &llm_response,
        &edge_rules,
    );

    // Verify all 3 edges created
    assert_eq!(edges.len(), 3);
    assert_eq!(store.edge_count(), 3);

    // Verify edge structure
    for edge in &edges {
        assert_eq!(edge.edge_type, "RENDERS");
        assert_eq!(edge.source_qn, "com.example.MainController");
        assert!(edge.target_qn.contains("View"));
    }
}

#[test]
fn test_complex_java_spring_scenario() {
    // Simulate a full Spring MVC application structure
    let store = Arc::new(MockGraphStore::new());

    // Entities
    store.add_class_node("com.example.entity.User", "User", "project_1");
    store.add_class_node("com.example.entity.Order", "Order", "project_1");

    // Repositories
    store.add_class_node("com.example.repository.UserRepository", "UserRepository", "project_1");
    store.add_class_node("com.example.repository.OrderRepository", "OrderRepository", "project_1");

    // Services
    store.add_class_node("com.example.service.UserService", "UserService", "project_1");
    store.add_class_node("com.example.service.OrderService", "OrderService", "project_1");
    store.add_class_node("com.example.service.EmailService", "EmailService", "project_1");

    // Views
    store.add_view_node("users/list", "project_1");
    store.add_view_node("users/detail", "project_1");
    store.add_view_node("orders/list", "project_1");

    let resolver = EdgeResolver::new(store.clone());

    // Enrich UserController
    let user_controller_enrichment = json!({
        "description": "REST controller for user management",
        "layer": "Presentation",
        "view_references": ["users/list", "users/detail"],
        "service_dependencies": ["UserService", "EmailService"]
    });

    let controller_rules = vec![
        EdgeRule {
            field: "view_references".to_string(),
            edge_type: "RENDERS".to_string(),
            target_node_type: "View".to_string(),
            match_strategy: MatchStrategy::SimpleName,
            regex_pattern: None,
            target_property: None,
        },
        EdgeRule {
            field: "service_dependencies".to_string(),
            edge_type: "USES".to_string(),
            target_node_type: "Class".to_string(),
            match_strategy: MatchStrategy::SimpleName,
            regex_pattern: None,
            target_property: None,
        },
    ];

    let controller_edges = resolver.create_edges_from_rules(
        "project_1",
        "com.example.controller.UserController",
        &user_controller_enrichment,
        &controller_rules,
    );

    // 2 RENDERS + 2 USES = 4 edges
    assert_eq!(controller_edges.len(), 4);

    // Enrich UserService
    let user_service_enrichment = json!({
        "description": "Business logic for user operations",
        "layer": "Business",
        "repository_dependencies": [
            "com.example.repository.UserRepository"
        ],
        "entity_managed": "com.example.entity.User"
    });

    let service_rules = vec![
        EdgeRule {
            field: "repository_dependencies".to_string(),
            edge_type: "DEPENDS_ON".to_string(),
            target_node_type: "Class".to_string(),
            match_strategy: MatchStrategy::QualifiedName,
            regex_pattern: None,
            target_property: None,
        },
        EdgeRule {
            field: "entity_managed".to_string(),
            edge_type: "MANAGES".to_string(),
            target_node_type: "Class".to_string(),
            match_strategy: MatchStrategy::QualifiedName,
            regex_pattern: None,
            target_property: None,
        },
    ];

    let service_edges = resolver.create_edges_from_rules(
        "project_1",
        "com.example.service.UserService",
        &user_service_enrichment,
        &service_rules,
    );

    // 1 DEPENDS_ON + 1 MANAGES = 2 edges
    assert_eq!(service_edges.len(), 2);

    // Total edges in graph: 4 + 2 = 6
    assert_eq!(store.edge_count(), 6);

    // Verify specific edges
    let controller_outgoing = store.get_edges_from("com.example.controller.UserController");
    assert_eq!(controller_outgoing.len(), 4);

    let service_outgoing = store.get_edges_from("com.example.service.UserService");
    assert_eq!(service_outgoing.len(), 2);
}
