//! Integration tests for V2 Enrichment Flow with Structured Summaries
//!
//! Tests the full flow of:
//! 1. V2 enrichment templates with structured summary output
//! 2. Summary chunking by section type (Overview, LogicSteps, etc.)
//! 3. Template selection based on entity type and node_classification
//! 4. Full pipeline from code entity to summary chunks
//!
//! Uses mock structures to simulate the full pipeline without external dependencies.

use std::collections::HashMap;
use std::sync::RwLock;
use serde_json::{json, Value};

use code_graph_rag::ai::{
    SummarySectionType, SummarySection, FunctionStructuredSummary,
    ClassStructuredSummary, ModuleStructuredSummary, DynamicNodeStructuredSummary,
};

// ============================================================================
// MOCK ENRICHMENT SERVICE
// ============================================================================

/// Mock enrichment result with structured summary
#[derive(Debug, Clone)]
pub struct MockV2EnrichmentResult {
    pub qualified_name: String,
    pub entity_type: String,
    pub structured_summary: Vec<SummarySection>,
    pub keywords: Vec<String>,
    pub template_used: String,
}

/// Mock V2 enrichment service that generates structured summaries
pub struct MockV2EnrichmentService {
    enrichment_history: RwLock<Vec<MockV2EnrichmentResult>>,
}

impl MockV2EnrichmentService {
    pub fn new() -> Self {
        Self {
            enrichment_history: RwLock::new(Vec::new()),
        }
    }

    /// Enrich a function and generate structured summary
    pub fn enrich_function(&self, qualified_name: &str, _code: &str) -> MockV2EnrichmentResult {
        // Simulate LLM analysis and structured summary generation
        let summary = FunctionStructuredSummary {
            overview: format!("This function handles {} operations", qualified_name.split('.').last().unwrap_or("unknown")),
            logic_steps: "1. Validate input\n2. Process data\n3. Return result".to_string(),
            io_description: "Input: parameters\nOutput: result value".to_string(),
            error_handling: "Throws IllegalArgumentException for invalid input".to_string(),
            dependencies: "Uses internal utilities".to_string(),
            usage_example: Some("result = function(param)".to_string()),
        };

        let sections = summary.to_sections();
        let keywords = vec![
            "function".to_string(),
            "process".to_string(),
            "validate".to_string(),
        ];

        let result = MockV2EnrichmentResult {
            qualified_name: qualified_name.to_string(),
            entity_type: "Function".to_string(),
            structured_summary: sections,
            keywords,
            template_used: "function_v2".to_string(),
        };

        self.enrichment_history.write().unwrap().push(result.clone());
        result
    }

    /// Enrich a class and generate structured summary
    pub fn enrich_class(&self, qualified_name: &str, _code: &str) -> MockV2EnrichmentResult {
        let summary = ClassStructuredSummary {
            overview: format!("Class {} manages business logic", qualified_name.split('.').last().unwrap_or("unknown")),
            key_methods: "- processData: Main processing method\n- validate: Input validation".to_string(),
            relationships: "Extends BaseClass\nImplements DataProcessor".to_string(),
            state_management: "Maintains internal state through private fields".to_string(),
            design_patterns: Some("Singleton, Factory".to_string()),
        };

        let sections = summary.to_sections();
        let keywords = vec![
            "class".to_string(),
            "business".to_string(),
            "logic".to_string(),
        ];

        let result = MockV2EnrichmentResult {
            qualified_name: qualified_name.to_string(),
            entity_type: "Class".to_string(),
            structured_summary: sections,
            keywords,
            template_used: "class_v2".to_string(),
        };

        self.enrichment_history.write().unwrap().push(result.clone());
        result
    }

    /// Enrich a module and generate structured summary
    pub fn enrich_module(&self, qualified_name: &str) -> MockV2EnrichmentResult {
        let summary = ModuleStructuredSummary {
            overview: format!("Module {} provides core functionality", qualified_name.split('.').last().unwrap_or("unknown")),
            key_components: "- UserService: User management\n- AuthService: Authentication".to_string(),
            external_dependencies: "spring-boot, hibernate".to_string(),
            module_role: "Business Logic Layer".to_string(),
        };

        let sections = summary.to_sections();
        let keywords = vec![
            "module".to_string(),
            "service".to_string(),
            "core".to_string(),
        ];

        let result = MockV2EnrichmentResult {
            qualified_name: qualified_name.to_string(),
            entity_type: "Module".to_string(),
            structured_summary: sections,
            keywords,
            template_used: "module_v2".to_string(),
        };

        self.enrichment_history.write().unwrap().push(result.clone());
        result
    }

    /// Get enrichment history
    pub fn get_history(&self) -> Vec<MockV2EnrichmentResult> {
        self.enrichment_history.read().unwrap().clone()
    }

    /// Get enrichment count
    pub fn enrichment_count(&self) -> usize {
        self.enrichment_history.read().unwrap().len()
    }
}

// ============================================================================
// MOCK SUMMARY CHUNK STORE
// ============================================================================

/// Mock summary chunk node
#[derive(Debug, Clone)]
pub struct MockSummaryChunk {
    pub parent_qualified_name: String,
    pub chunk_index: i32,
    pub chunk_type: SummarySectionType,
    pub content: String,
    pub tenant_id: String,
}

/// Mock store for summary chunks
pub struct MockSummaryChunkStore {
    chunks: RwLock<Vec<MockSummaryChunk>>,
}

impl MockSummaryChunkStore {
    pub fn new() -> Self {
        Self {
            chunks: RwLock::new(Vec::new()),
        }
    }

    /// Add a summary chunk
    pub fn add_chunk(&self, chunk: MockSummaryChunk) {
        self.chunks.write().unwrap().push(chunk);
    }

    /// Create chunks from enrichment result
    pub fn create_chunks_from_result(
        &self,
        result: &MockV2EnrichmentResult,
        tenant_id: &str,
    ) -> Vec<MockSummaryChunk> {
        let mut created_chunks = Vec::new();

        for (index, section) in result.structured_summary.iter().enumerate() {
            let chunk = MockSummaryChunk {
                parent_qualified_name: result.qualified_name.clone(),
                chunk_index: index as i32,
                chunk_type: section.section_type.clone(),
                content: section.content.clone(),
                tenant_id: tenant_id.to_string(),
            };
            self.add_chunk(chunk.clone());
            created_chunks.push(chunk);
        }

        created_chunks
    }

    /// Get chunks for a parent
    pub fn get_chunks_for(&self, parent_qn: &str) -> Vec<MockSummaryChunk> {
        self.chunks.read().unwrap()
            .iter()
            .filter(|c| c.parent_qualified_name == parent_qn)
            .cloned()
            .collect()
    }

    /// Get chunks by type
    pub fn get_chunks_by_type(&self, chunk_type: &SummarySectionType) -> Vec<MockSummaryChunk> {
        self.chunks.read().unwrap()
            .iter()
            .filter(|c| &c.chunk_type == chunk_type)
            .cloned()
            .collect()
    }

    /// Get chunk count
    pub fn chunk_count(&self) -> usize {
        self.chunks.read().unwrap().len()
    }
}

// ============================================================================
// INTEGRATION TESTS
// ============================================================================

#[test]
fn test_function_enrichment_creates_correct_sections() {
    let service = MockV2EnrichmentService::new();

    let result = service.enrich_function(
        "com.example.service.UserService.createUser",
        "public User createUser(String name) { ... }",
    );

    assert_eq!(result.entity_type, "Function");
    assert_eq!(result.template_used, "function_v2");

    // Function should have 6 sections (overview, logic_steps, io_description, error_handling, dependencies, usage_example)
    assert_eq!(result.structured_summary.len(), 6);

    // Verify section types
    let section_types: Vec<_> = result.structured_summary.iter()
        .map(|s| &s.section_type)
        .collect();

    assert!(section_types.contains(&&SummarySectionType::Overview));
    assert!(section_types.contains(&&SummarySectionType::LogicSteps));
    assert!(section_types.contains(&&SummarySectionType::IoDescription));
    assert!(section_types.contains(&&SummarySectionType::ErrorHandling));
    assert!(section_types.contains(&&SummarySectionType::Dependencies));
    assert!(section_types.contains(&&SummarySectionType::UsageExample));
}

#[test]
fn test_class_enrichment_creates_correct_sections() {
    let service = MockV2EnrichmentService::new();

    let result = service.enrich_class(
        "com.example.service.UserService",
        "public class UserService { ... }",
    );

    assert_eq!(result.entity_type, "Class");
    assert_eq!(result.template_used, "class_v2");

    // Class should have 5 sections (overview, key_methods, relationships, state_management, design_patterns)
    assert_eq!(result.structured_summary.len(), 5);

    // Verify section types
    let section_types: Vec<_> = result.structured_summary.iter()
        .map(|s| &s.section_type)
        .collect();

    assert!(section_types.contains(&&SummarySectionType::Overview));
    assert!(section_types.contains(&&SummarySectionType::KeyMethods));
    assert!(section_types.contains(&&SummarySectionType::Relationships));
    assert!(section_types.contains(&&SummarySectionType::StateManagement));
    assert!(section_types.contains(&&SummarySectionType::DesignPatterns));
}

#[test]
fn test_module_enrichment_creates_correct_sections() {
    let service = MockV2EnrichmentService::new();

    let result = service.enrich_module("com.example.service");

    assert_eq!(result.entity_type, "Module");
    assert_eq!(result.template_used, "module_v2");

    // Module should have 4 sections (overview, key_components, external_dependencies, module_role)
    assert_eq!(result.structured_summary.len(), 4);

    // Verify section types
    let section_types: Vec<_> = result.structured_summary.iter()
        .map(|s| &s.section_type)
        .collect();

    assert!(section_types.contains(&&SummarySectionType::Overview));
    assert!(section_types.contains(&&SummarySectionType::KeyComponents));
    assert!(section_types.contains(&&SummarySectionType::ExternalDependencies));
    assert!(section_types.contains(&&SummarySectionType::ModuleRole));
}

#[test]
fn test_summary_chunks_created_from_enrichment() {
    let service = MockV2EnrichmentService::new();
    let chunk_store = MockSummaryChunkStore::new();

    let result = service.enrich_function(
        "com.example.service.UserService.createUser",
        "public User createUser(String name) { ... }",
    );

    let chunks = chunk_store.create_chunks_from_result(&result, "project_1");

    // Should create 6 chunks (one per section for function)
    assert_eq!(chunks.len(), 6);
    assert_eq!(chunk_store.chunk_count(), 6);

    // Verify chunk indices are sequential
    let indices: Vec<_> = chunks.iter().map(|c| c.chunk_index).collect();
    assert_eq!(indices, vec![0, 1, 2, 3, 4, 5]);

    // Verify all chunks have correct parent
    for chunk in &chunks {
        assert_eq!(chunk.parent_qualified_name, "com.example.service.UserService.createUser");
        assert_eq!(chunk.tenant_id, "project_1");
    }
}

#[test]
fn test_batch_enrichment_pipeline() {
    let service = MockV2EnrichmentService::new();
    let chunk_store = MockSummaryChunkStore::new();

    // Simulate batch enrichment of a Spring project
    let entities = vec![
        ("Function", "com.example.controller.UserController.getUsers"),
        ("Function", "com.example.controller.UserController.createUser"),
        ("Class", "com.example.service.UserService"),
        ("Class", "com.example.repository.UserRepository"),
        ("Module", "com.example.service"),
    ];

    for (entity_type, qn) in &entities {
        let result = match *entity_type {
            "Function" => service.enrich_function(qn, "..."),
            "Class" => service.enrich_class(qn, "..."),
            "Module" => service.enrich_module(qn),
            _ => continue,
        };
        chunk_store.create_chunks_from_result(&result, "project_1");
    }

    // Verify all entities were enriched
    assert_eq!(service.enrichment_count(), 5);

    // Verify chunks created: 2 functions * 6 + 2 classes * 5 + 1 module * 4 = 26 chunks
    assert_eq!(chunk_store.chunk_count(), 26);

    // Verify we can retrieve chunks by parent
    let user_service_chunks = chunk_store.get_chunks_for("com.example.service.UserService");
    assert_eq!(user_service_chunks.len(), 5);
}

#[test]
fn test_overview_chunks_searchable() {
    let service = MockV2EnrichmentService::new();
    let chunk_store = MockSummaryChunkStore::new();

    // Enrich multiple entities
    let result1 = service.enrich_function("com.example.service.AuthService.login", "...");
    let result2 = service.enrich_class("com.example.service.AuthService", "...");
    let result3 = service.enrich_module("com.example.service");

    chunk_store.create_chunks_from_result(&result1, "project_1");
    chunk_store.create_chunks_from_result(&result2, "project_1");
    chunk_store.create_chunks_from_result(&result3, "project_1");

    // Query all Overview chunks (simulating vector search)
    let overview_chunks = chunk_store.get_chunks_by_type(&SummarySectionType::Overview);

    // Should have 3 overview chunks (one per entity)
    assert_eq!(overview_chunks.len(), 3);

    // All overview chunks should contain meaningful content
    for chunk in &overview_chunks {
        assert!(!chunk.content.is_empty());
        assert!(chunk.content.len() > 10);
    }
}

#[test]
fn test_logic_steps_chunks_for_functions() {
    let service = MockV2EnrichmentService::new();
    let chunk_store = MockSummaryChunkStore::new();

    // Enrich multiple functions
    let result1 = service.enrich_function("com.example.processPayment", "...");
    let result2 = service.enrich_function("com.example.validateOrder", "...");

    chunk_store.create_chunks_from_result(&result1, "project_1");
    chunk_store.create_chunks_from_result(&result2, "project_1");

    // Query all LogicSteps chunks
    let logic_chunks = chunk_store.get_chunks_by_type(&SummarySectionType::LogicSteps);

    // Should have 2 logic steps chunks (one per function)
    assert_eq!(logic_chunks.len(), 2);

    // Logic steps should contain step-by-step content
    for chunk in &logic_chunks {
        assert!(chunk.content.contains("1.") || chunk.content.contains("Step"));
    }
}

#[test]
fn test_tenant_isolation_in_chunks() {
    let service = MockV2EnrichmentService::new();
    let chunk_store = MockSummaryChunkStore::new();

    // Enrich same function for different tenants
    let result = service.enrich_function("com.example.SharedFunction", "...");

    chunk_store.create_chunks_from_result(&result, "tenant_a");
    chunk_store.create_chunks_from_result(&result, "tenant_b");

    // Should have 12 chunks (6 per tenant)
    assert_eq!(chunk_store.chunk_count(), 12);

    // Verify tenant isolation
    let all_chunks = chunk_store.get_chunks_for("com.example.SharedFunction");
    let tenant_a_chunks: Vec<_> = all_chunks.iter()
        .filter(|c| c.tenant_id == "tenant_a")
        .collect();
    let tenant_b_chunks: Vec<_> = all_chunks.iter()
        .filter(|c| c.tenant_id == "tenant_b")
        .collect();

    assert_eq!(tenant_a_chunks.len(), 6);
    assert_eq!(tenant_b_chunks.len(), 6);
}

// ============================================================================
// STRUCTURED SUMMARY CONVERSION TESTS
// ============================================================================

#[test]
fn test_function_summary_to_full_text() {
    let summary = FunctionStructuredSummary {
        overview: "Processes user payment".to_string(),
        logic_steps: "1. Validate card\n2. Charge amount\n3. Send receipt".to_string(),
        io_description: "Input: payment details\nOutput: transaction ID".to_string(),
        error_handling: "Throws PaymentException on failure".to_string(),
        dependencies: "Uses StripeClient".to_string(),
        usage_example: None,
    };

    let full_text = summary.to_full_text();

    assert!(full_text.contains("Processes user payment"));
    assert!(full_text.contains("1. Validate card"));
    assert!(full_text.contains("Input: payment details"));
    assert!(full_text.contains("PaymentException"));
    assert!(full_text.contains("StripeClient"));
}

#[test]
fn test_class_summary_to_full_text() {
    let summary = ClassStructuredSummary {
        overview: "Manages user accounts".to_string(),
        key_methods: "- createUser\n- updateUser\n- deleteUser".to_string(),
        relationships: "Extends BaseService\nUses UserRepository".to_string(),
        state_management: "Thread-safe with synchronized methods".to_string(),
        design_patterns: Some("Repository Pattern".to_string()),
    };

    let full_text = summary.to_full_text();

    assert!(full_text.contains("Manages user accounts"));
    assert!(full_text.contains("createUser"));
    assert!(full_text.contains("BaseService"));
    assert!(full_text.contains("Thread-safe"));
    assert!(full_text.contains("Repository Pattern"));
}

#[test]
fn test_summary_sections_have_sequential_indices() {
    let summary = FunctionStructuredSummary {
        overview: "Test function".to_string(),
        logic_steps: "Step 1".to_string(),
        io_description: "Input/Output".to_string(),
        error_handling: "Errors".to_string(),
        dependencies: "Deps".to_string(),
        usage_example: None,
    };

    let sections = summary.to_sections();

    // Verify indices are sequential starting from 0
    for (expected_index, section) in sections.iter().enumerate() {
        assert_eq!(section.chunk_index, expected_index as i32);
    }
}

#[test]
fn test_summary_sections_without_optional_fields() {
    let summary = FunctionStructuredSummary {
        overview: "Test function".to_string(),
        logic_steps: "Step 1".to_string(),
        io_description: "Input/Output".to_string(),
        error_handling: String::new(), // Empty means no section created
        dependencies: String::new(),   // Empty means no section created
        usage_example: None,
    };

    let sections = summary.to_sections();

    // Should have 3 sections (only non-empty fields create sections)
    assert_eq!(sections.len(), 3);

    // No error_handling section should be present (empty string)
    let error_section = sections.iter()
        .find(|s| s.section_type == SummarySectionType::ErrorHandling);
    assert!(error_section.is_none());
}

// ============================================================================
// FULL PIPELINE WITH EDGE CREATION TESTS
// ============================================================================

#[test]
fn test_enrichment_with_edge_creation() {
    use std::sync::Arc;

    // Use MockGraphStore from test_enrichment_edge_creation (simulated here)
    let service = MockV2EnrichmentService::new();
    let chunk_store = MockSummaryChunkStore::new();

    // Step 1: Enrich a controller class
    let controller_result = service.enrich_class(
        "com.example.controller.UserController",
        "@RestController class UserController { ... }",
    );

    // Step 2: Create summary chunks
    let chunks = chunk_store.create_chunks_from_result(&controller_result, "project_1");

    // Verify enrichment created proper structure
    assert_eq!(controller_result.entity_type, "Class");
    assert!(!controller_result.keywords.is_empty());
    assert_eq!(chunks.len(), 5);

    // Step 3: Verify chunks can be used for semantic search
    let overview_chunk = chunks.iter()
        .find(|c| c.chunk_type == SummarySectionType::Overview);
    assert!(overview_chunk.is_some());
    assert!(overview_chunk.unwrap().content.contains("UserController"));
}

// ============================================================================
// CONCURRENT ENRICHMENT TESTS
// ============================================================================

#[test]
fn test_concurrent_enrichment_thread_safety() {
    use std::sync::Arc;
    use std::thread;

    let service = Arc::new(MockV2EnrichmentService::new());
    let chunk_store = Arc::new(MockSummaryChunkStore::new());

    let mut handles = vec![];

    // Spawn multiple threads to enrich different entities
    for i in 0..5 {
        let service_clone = Arc::clone(&service);
        let store_clone = Arc::clone(&chunk_store);

        let handle = thread::spawn(move || {
            let qn = format!("com.example.Function{}", i);
            let result = service_clone.enrich_function(&qn, "...");
            store_clone.create_chunks_from_result(&result, "project_1");
        });

        handles.push(handle);
    }

    // Wait for all threads to complete
    for handle in handles {
        handle.join().expect("Thread panicked");
    }

    // Verify all enrichments completed
    assert_eq!(service.enrichment_count(), 5);

    // Each function creates 6 chunks, so 5 functions * 6 chunks = 30 chunks
    assert_eq!(chunk_store.chunk_count(), 30);
}

// ============================================================================
// ENRICHMENT STATISTICS TESTS
// ============================================================================

#[test]
fn test_enrichment_statistics() {
    let service = MockV2EnrichmentService::new();
    let chunk_store = MockSummaryChunkStore::new();

    // Enrich various entities
    let entities = vec![
        ("Function", "func1"),
        ("Function", "func2"),
        ("Function", "func3"),
        ("Class", "class1"),
        ("Class", "class2"),
        ("Module", "module1"),
    ];

    for (entity_type, qn) in &entities {
        let result = match *entity_type {
            "Function" => service.enrich_function(qn, "..."),
            "Class" => service.enrich_class(qn, "..."),
            "Module" => service.enrich_module(qn),
            _ => continue,
        };
        chunk_store.create_chunks_from_result(&result, "project_1");
    }

    // Calculate statistics
    let total_enriched = service.enrichment_count();
    let total_chunks = chunk_store.chunk_count();

    // Count by section type
    let overview_count = chunk_store.get_chunks_by_type(&SummarySectionType::Overview).len();
    let logic_steps_count = chunk_store.get_chunks_by_type(&SummarySectionType::LogicSteps).len();

    // Verify statistics
    assert_eq!(total_enriched, 6);
    // 3 functions * 6 + 2 classes * 5 + 1 module * 4 = 32 chunks
    assert_eq!(total_chunks, 32);

    // Each entity has one Overview section
    assert_eq!(overview_count, 6);

    // Only functions have LogicSteps
    assert_eq!(logic_steps_count, 3);
}
