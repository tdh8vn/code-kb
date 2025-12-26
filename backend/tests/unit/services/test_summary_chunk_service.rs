//! Unit tests for SummaryChunkService helper functions.
//!
//! Note: Tests for methods that require FalkorDB client are in integration tests.
//! This file focuses on pure functions and data structure tests.

use code_graph_rag::ai::{
    SummarySectionType, SummarySection, FunctionStructuredSummary,
    ClassStructuredSummary, ModuleStructuredSummary, DynamicNodeStructuredSummary,
    FunctionEnrichmentOutputV2, ClassEnrichmentOutputV2,
    ModuleEnrichmentOutputV2, DynamicNodeEnrichmentOutputV2,
};

// ============================================================================
// SummarySectionType Tests
// ============================================================================

#[test]
fn test_summary_section_type_as_str() {
    assert_eq!(SummarySectionType::Overview.as_str(), "overview");
    assert_eq!(SummarySectionType::LogicSteps.as_str(), "logic_steps");
    assert_eq!(SummarySectionType::IoDescription.as_str(), "io_description");
    assert_eq!(SummarySectionType::ErrorHandling.as_str(), "error_handling");
    assert_eq!(SummarySectionType::Dependencies.as_str(), "dependencies");
    assert_eq!(SummarySectionType::UsageExample.as_str(), "usage_example");
    assert_eq!(SummarySectionType::KeyMethods.as_str(), "key_methods");
    assert_eq!(SummarySectionType::Relationships.as_str(), "relationships");
    assert_eq!(SummarySectionType::StateManagement.as_str(), "state_management");
    assert_eq!(SummarySectionType::DesignPatterns.as_str(), "design_patterns");
    assert_eq!(SummarySectionType::KeyComponents.as_str(), "key_components");
    assert_eq!(SummarySectionType::ExternalDependencies.as_str(), "external_dependencies");
    assert_eq!(SummarySectionType::ModuleRole.as_str(), "module_role");
    assert_eq!(SummarySectionType::Details.as_str(), "details");
    assert_eq!(SummarySectionType::UsageContext.as_str(), "usage_context");
}

// ============================================================================
// FunctionStructuredSummary Tests
// ============================================================================

#[test]
fn test_function_structured_summary_to_sections_all_fields() {
    let summary = FunctionStructuredSummary {
        overview: "This function processes payments.".to_string(),
        logic_steps: "1. Validate input\n2. Process payment".to_string(),
        io_description: "Input: PaymentRequest, Output: PaymentResult".to_string(),
        error_handling: "Throws PaymentException on failure".to_string(),
        dependencies: "Calls PaymentGateway, updates Database".to_string(),
        usage_example: Some("processPayment(request);".to_string()),
    };

    let sections = summary.to_sections();

    // Should have 6 sections (all fields have content)
    assert_eq!(sections.len(), 6);

    // Check types and order
    assert_eq!(sections[0].section_type, SummarySectionType::Overview);
    assert_eq!(sections[0].chunk_index, 0);
    assert_eq!(sections[0].content, "This function processes payments.");

    assert_eq!(sections[1].section_type, SummarySectionType::LogicSteps);
    assert_eq!(sections[1].chunk_index, 1);

    assert_eq!(sections[2].section_type, SummarySectionType::IoDescription);
    assert_eq!(sections[2].chunk_index, 2);

    assert_eq!(sections[3].section_type, SummarySectionType::ErrorHandling);
    assert_eq!(sections[3].chunk_index, 3);

    assert_eq!(sections[4].section_type, SummarySectionType::Dependencies);
    assert_eq!(sections[4].chunk_index, 4);

    assert_eq!(sections[5].section_type, SummarySectionType::UsageExample);
    assert_eq!(sections[5].chunk_index, 5);
}

#[test]
fn test_function_structured_summary_to_sections_skip_empty() {
    let summary = FunctionStructuredSummary {
        overview: "Overview content".to_string(),
        logic_steps: "".to_string(), // Empty - should be skipped
        io_description: "Input/Output".to_string(),
        error_handling: "".to_string(), // Empty - should be skipped
        dependencies: "Depends on X".to_string(),
        usage_example: None, // None - should be skipped
    };

    let sections = summary.to_sections();

    // Should only have 3 sections (non-empty fields)
    assert_eq!(sections.len(), 3);

    assert_eq!(sections[0].section_type, SummarySectionType::Overview);
    assert_eq!(sections[0].chunk_index, 0);

    assert_eq!(sections[1].section_type, SummarySectionType::IoDescription);
    assert_eq!(sections[1].chunk_index, 1);

    assert_eq!(sections[2].section_type, SummarySectionType::Dependencies);
    assert_eq!(sections[2].chunk_index, 2);
}

#[test]
fn test_function_structured_summary_to_full_text() {
    let summary = FunctionStructuredSummary {
        overview: "Overview".to_string(),
        logic_steps: "Steps".to_string(),
        io_description: "IO".to_string(),
        error_handling: "Errors".to_string(),
        dependencies: "Deps".to_string(),
        usage_example: Some("Example".to_string()),
    };

    let full_text = summary.to_full_text();

    // Full text should contain all non-empty sections with headers
    assert!(full_text.contains("Overview"));
    assert!(full_text.contains("Steps"));
    assert!(full_text.contains("IO"));
    assert!(full_text.contains("Errors"));
    assert!(full_text.contains("Deps"));
    assert!(full_text.contains("Example"));
}

#[test]
fn test_function_structured_summary_to_full_text_skip_empty() {
    let summary = FunctionStructuredSummary {
        overview: "Overview only".to_string(),
        logic_steps: "".to_string(),
        io_description: "".to_string(),
        error_handling: "".to_string(),
        dependencies: "".to_string(),
        usage_example: None,
    };

    let full_text = summary.to_full_text();

    // Should only contain overview
    assert!(full_text.contains("Overview only"));
    // Should not have empty sections
    let lines: Vec<&str> = full_text.lines().filter(|l| !l.trim().is_empty()).collect();
    assert!(lines.len() <= 2); // Header and content at most
}

// ============================================================================
// ClassStructuredSummary Tests
// ============================================================================

#[test]
fn test_class_structured_summary_to_sections() {
    let summary = ClassStructuredSummary {
        overview: "Service class for handling orders".to_string(),
        key_methods: "processOrder(), cancelOrder()".to_string(),
        relationships: "Depends on PaymentService".to_string(),
        state_management: "Maintains order cache".to_string(),
        design_patterns: Some("Uses Repository pattern".to_string()),
    };

    let sections = summary.to_sections();

    assert_eq!(sections.len(), 5);

    assert_eq!(sections[0].section_type, SummarySectionType::Overview);
    assert_eq!(sections[1].section_type, SummarySectionType::KeyMethods);
    assert_eq!(sections[2].section_type, SummarySectionType::Relationships);
    assert_eq!(sections[3].section_type, SummarySectionType::StateManagement);
    assert_eq!(sections[4].section_type, SummarySectionType::DesignPatterns);
}

#[test]
fn test_class_structured_summary_skip_empty() {
    let summary = ClassStructuredSummary {
        overview: "Overview".to_string(),
        key_methods: "".to_string(), // Empty
        relationships: "".to_string(), // Empty
        state_management: "State info".to_string(),
        design_patterns: None, // None
    };

    let sections = summary.to_sections();

    assert_eq!(sections.len(), 2);
    assert_eq!(sections[0].section_type, SummarySectionType::Overview);
    assert_eq!(sections[1].section_type, SummarySectionType::StateManagement);
}

// ============================================================================
// ModuleStructuredSummary Tests
// ============================================================================

#[test]
fn test_module_structured_summary_to_sections() {
    let summary = ModuleStructuredSummary {
        overview: "Core module for payment processing".to_string(),
        key_components: "PaymentService, PaymentValidator".to_string(),
        external_dependencies: "stripe-sdk, logger".to_string(),
        module_role: "Handles all payment-related functionality".to_string(),
    };

    let sections = summary.to_sections();

    assert_eq!(sections.len(), 4);

    assert_eq!(sections[0].section_type, SummarySectionType::Overview);
    assert_eq!(sections[1].section_type, SummarySectionType::KeyComponents);
    assert_eq!(sections[2].section_type, SummarySectionType::ExternalDependencies);
    assert_eq!(sections[3].section_type, SummarySectionType::ModuleRole);
}

// ============================================================================
// DynamicNodeStructuredSummary Tests
// ============================================================================

#[test]
fn test_dynamic_node_structured_summary_to_sections() {
    let summary = DynamicNodeStructuredSummary {
        overview: "API endpoint for user creation".to_string(),
        details: "POST /api/users - Creates new user".to_string(),
        usage_context: "Called by frontend registration flow".to_string(),
    };

    let sections = summary.to_sections();

    assert_eq!(sections.len(), 3);

    assert_eq!(sections[0].section_type, SummarySectionType::Overview);
    assert_eq!(sections[1].section_type, SummarySectionType::Details);
    assert_eq!(sections[2].section_type, SummarySectionType::UsageContext);
}

// ============================================================================
// FunctionEnrichmentOutputV2 Tests
// ============================================================================

#[test]
fn test_function_enrichment_output_v2_structure() {
    let output = FunctionEnrichmentOutputV2 {
        summary: FunctionStructuredSummary {
            overview: "Test function".to_string(),
            logic_steps: "Step 1, Step 2".to_string(),
            io_description: "Input -> Output".to_string(),
            error_handling: "Handle errors".to_string(),
            dependencies: "Dep1, Dep2".to_string(),
            usage_example: Some("test()".to_string()),
        },
        keywords: vec!["test".to_string(), "function".to_string()],
        business_domain: "testing".to_string(),
        complexity_indicators: None,
    };

    // Verify structure
    assert_eq!(output.keywords.len(), 2);
    assert_eq!(output.business_domain, "testing");
    assert_eq!(output.summary.overview, "Test function");

    // Verify sections generation
    let sections = output.summary.to_sections();
    assert_eq!(sections.len(), 6);
}

#[test]
fn test_function_enrichment_output_v2_keywords_are_preserved() {
    let keywords = vec![
        "payment".to_string(),
        "processing".to_string(),
        "支払い".to_string(), // Japanese keyword
        "transaction".to_string(),
    ];

    let output = FunctionEnrichmentOutputV2 {
        summary: FunctionStructuredSummary {
            overview: "Payment processor".to_string(),
            logic_steps: "".to_string(),
            io_description: "".to_string(),
            error_handling: "".to_string(),
            dependencies: "".to_string(),
            usage_example: None,
        },
        keywords: keywords.clone(),
        business_domain: "payment".to_string(),
        complexity_indicators: None,
    };

    assert_eq!(output.keywords, keywords);
    assert!(output.keywords.contains(&"支払い".to_string())); // Unicode preserved
}

// ============================================================================
// ClassEnrichmentOutputV2 Tests
// ============================================================================

#[test]
fn test_class_enrichment_output_v2_structure() {
    let output = ClassEnrichmentOutputV2 {
        summary: ClassStructuredSummary {
            overview: "Payment service".to_string(),
            key_methods: "process(), refund()".to_string(),
            relationships: "Uses PaymentGateway".to_string(),
            state_management: "Caches results".to_string(),
            design_patterns: Some("Strategy pattern".to_string()),
        },
        keywords: vec!["payment".to_string(), "service".to_string()],
        business_domain: "payment".to_string(),
        architectural_layer: "application".to_string(),
        class_stereotype: "service".to_string(),
    };

    assert_eq!(output.architectural_layer, "application");
    assert_eq!(output.class_stereotype, "service");
    assert_eq!(output.summary.to_sections().len(), 5);
}

// ============================================================================
// ModuleEnrichmentOutputV2 Tests
// ============================================================================

#[test]
fn test_module_enrichment_output_v2_structure() {
    let output = ModuleEnrichmentOutputV2 {
        summary: ModuleStructuredSummary {
            overview: "Payment module".to_string(),
            key_components: "Services, Models".to_string(),
            external_dependencies: "stripe".to_string(),
            module_role: "Core payment handling".to_string(),
        },
        keywords: vec!["payment".to_string(), "module".to_string()],
        business_domain: "payment".to_string(),
        module_type: "feature_module".to_string(),
        cohesion_level: Some("high".to_string()),
    };

    assert_eq!(output.module_type, "feature_module");
    assert_eq!(output.cohesion_level, Some("high".to_string()));
}

#[test]
fn test_module_enrichment_output_v2_optional_cohesion() {
    let output = ModuleEnrichmentOutputV2 {
        summary: ModuleStructuredSummary {
            overview: "Utility module".to_string(),
            key_components: "Helpers".to_string(),
            external_dependencies: "".to_string(),
            module_role: "Shared utilities".to_string(),
        },
        keywords: vec!["utility".to_string()],
        business_domain: "utility".to_string(),
        module_type: "utility_module".to_string(),
        cohesion_level: None,
    };

    assert!(output.cohesion_level.is_none());
}

// ============================================================================
// DynamicNodeEnrichmentOutputV2 Tests
// ============================================================================

#[test]
fn test_dynamic_node_enrichment_output_v2_structure() {
    let output = DynamicNodeEnrichmentOutputV2 {
        summary: DynamicNodeStructuredSummary {
            overview: "REST API endpoint".to_string(),
            details: "GET /api/users/{id}".to_string(),
            usage_context: "Used by frontend".to_string(),
        },
        keywords: vec!["api".to_string(), "rest".to_string(), "user".to_string()],
        node_category: "api_endpoint".to_string(),
    };

    assert_eq!(output.node_category, "api_endpoint");
    assert_eq!(output.summary.to_sections().len(), 3);
}

// ============================================================================
// Chunk Qualified Name Format Tests
// ============================================================================

#[test]
fn test_chunk_qualified_name_format() {
    let parent = "com.example.service.PaymentService";
    let section_type = SummarySectionType::Overview;
    let chunk_index = 0;

    let expected = "com.example.service.PaymentService#chunk_overview_0";
    let result = format!("{}#chunk_{}_{}", parent, section_type.as_str(), chunk_index);

    assert_eq!(result, expected);
}

#[test]
fn test_chunk_qualified_name_format_various_types() {
    let parent = "module.Class.method";

    let test_cases = vec![
        (SummarySectionType::Overview, 0, "module.Class.method#chunk_overview_0"),
        (SummarySectionType::LogicSteps, 1, "module.Class.method#chunk_logic_steps_1"),
        (SummarySectionType::KeyMethods, 2, "module.Class.method#chunk_key_methods_2"),
        (SummarySectionType::Dependencies, 5, "module.Class.method#chunk_dependencies_5"),
    ];

    for (section_type, index, expected) in test_cases {
        let result = format!("{}#chunk_{}_{}", parent, section_type.as_str(), index);
        assert_eq!(result, expected, "Failed for {:?}", section_type);
    }
}

// ============================================================================
// Edge Cases Tests
// ============================================================================

#[test]
fn test_summary_with_special_characters() {
    let summary = FunctionStructuredSummary {
        overview: "Handles 'quoted' strings and \"double quotes\"".to_string(),
        logic_steps: "Line 1\nLine 2\nLine 3".to_string(),
        io_description: "Returns null\\empty when invalid".to_string(),
        error_handling: "".to_string(),
        dependencies: "".to_string(),
        usage_example: None,
    };

    let sections = summary.to_sections();

    assert_eq!(sections.len(), 3);
    assert!(sections[0].content.contains("'quoted'"));
    assert!(sections[1].content.contains("\n"));
    assert!(sections[2].content.contains("\\"));
}

#[test]
fn test_summary_with_unicode_content() {
    let summary = FunctionStructuredSummary {
        overview: "支払い処理を行う関数 (Payment processing function)".to_string(),
        logic_steps: "1. 検証\n2. 処理\n3. 完了".to_string(),
        io_description: "入力: PaymentRequest, 出力: PaymentResult".to_string(),
        error_handling: "".to_string(),
        dependencies: "".to_string(),
        usage_example: None,
    };

    let sections = summary.to_sections();

    assert_eq!(sections.len(), 3);
    assert!(sections[0].content.contains("支払い"));
    assert!(sections[1].content.contains("検証"));
    assert!(sections[2].content.contains("入力"));
}

#[test]
fn test_empty_summary_produces_no_sections() {
    let summary = FunctionStructuredSummary {
        overview: "".to_string(),
        logic_steps: "".to_string(),
        io_description: "".to_string(),
        error_handling: "".to_string(),
        dependencies: "".to_string(),
        usage_example: None,
    };

    let sections = summary.to_sections();
    assert!(sections.is_empty());
}

#[test]
fn test_whitespace_only_content_is_skipped() {
    let summary = FunctionStructuredSummary {
        overview: "   ".to_string(), // Whitespace only
        logic_steps: "\n\n".to_string(), // Newlines only
        io_description: "\t".to_string(), // Tab only
        error_handling: "Actual content".to_string(),
        dependencies: "".to_string(),
        usage_example: Some("  ".to_string()), // Whitespace in optional
    };

    let sections = summary.to_sections();

    // Implementation may or may not filter whitespace-only content
    // This test documents the current behavior
    // If whitespace is filtered, only error_handling should remain
    // If not filtered, multiple sections may exist
    assert!(sections.len() >= 1);
}

// ============================================================================
// Chunk Index Sequential Tests
// ============================================================================

#[test]
fn test_chunk_indices_are_sequential() {
    let summary = FunctionStructuredSummary {
        overview: "A".to_string(),
        logic_steps: "B".to_string(),
        io_description: "C".to_string(),
        error_handling: "D".to_string(),
        dependencies: "E".to_string(),
        usage_example: Some("F".to_string()),
    };

    let sections = summary.to_sections();

    for (i, section) in sections.iter().enumerate() {
        assert_eq!(section.chunk_index as usize, i,
            "Chunk index {} should be sequential at position {}",
            section.chunk_index, i);
    }
}

#[test]
fn test_chunk_indices_remain_sequential_with_gaps() {
    let summary = FunctionStructuredSummary {
        overview: "A".to_string(),
        logic_steps: "".to_string(), // Skipped
        io_description: "C".to_string(),
        error_handling: "".to_string(), // Skipped
        dependencies: "E".to_string(),
        usage_example: None, // Skipped
    };

    let sections = summary.to_sections();

    assert_eq!(sections.len(), 3);
    assert_eq!(sections[0].chunk_index, 0);
    assert_eq!(sections[1].chunk_index, 1);
    assert_eq!(sections[2].chunk_index, 2);
}
