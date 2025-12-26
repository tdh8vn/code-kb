//! Unit tests for IndexingWorker enrichment functionality.
//!
//! Tests cover:
//! - WorkerConfig settings for enrichment
//! - WorkerState transitions
//! - CustomEnrichmentInput building
//! - Cost limit enforcement
//! - Batch processing logic

use serde_json::json;

use code_graph_rag::models::EnrichmentEntityType;
use code_graph_rag::services::custom_enrichment_service::CustomEnrichmentInput;
use code_graph_rag::services::indexing_worker::{WorkerConfig, WorkerState};

// ============================================================================
// WorkerConfig Tests
// ============================================================================

#[test]
fn test_worker_config_default() {
    let config = WorkerConfig::default();

    assert_eq!(config.poll_interval_ms, 1000);
    assert_eq!(config.max_concurrent_jobs, 2);
    // Enrichment and embedding are OFF by default
    assert!(!config.enable_enrichment);
    assert!(!config.enable_embedding);
}

#[test]
fn test_worker_config_custom() {
    let config = WorkerConfig {
        poll_interval_ms: 500,
        max_concurrent_jobs: 4,
        enable_enrichment: false,
        enable_embedding: true,
    };

    assert_eq!(config.poll_interval_ms, 500);
    assert_eq!(config.max_concurrent_jobs, 4);
    assert!(!config.enable_enrichment);
    assert!(config.enable_embedding);
}

#[test]
fn test_worker_config_enrichment_only() {
    // Test explicitly enabling just enrichment
    let config = WorkerConfig {
        enable_enrichment: true,
        enable_embedding: false,
        ..WorkerConfig::default()
    };

    assert!(config.enable_enrichment);
    assert!(!config.enable_embedding);
}

#[test]
fn test_worker_config_clone() {
    let config = WorkerConfig::default();
    let cloned = config.clone();

    assert_eq!(config.poll_interval_ms, cloned.poll_interval_ms);
    assert_eq!(config.max_concurrent_jobs, cloned.max_concurrent_jobs);
}

// ============================================================================
// WorkerState Tests
// ============================================================================

#[test]
fn test_worker_state_idle() {
    let state = WorkerState::Idle;
    assert_eq!(state, WorkerState::Idle);
}

#[test]
fn test_worker_state_processing() {
    let state = WorkerState::Processing;
    assert_eq!(state, WorkerState::Processing);
}

#[test]
fn test_worker_state_shutting_down() {
    let state = WorkerState::ShuttingDown;
    assert_eq!(state, WorkerState::ShuttingDown);
}

#[test]
fn test_worker_state_stopped() {
    let state = WorkerState::Stopped;
    assert_eq!(state, WorkerState::Stopped);
}

#[test]
fn test_worker_state_transitions() {
    // Test all possible transitions
    assert_ne!(WorkerState::Idle, WorkerState::Processing);
    assert_ne!(WorkerState::Processing, WorkerState::ShuttingDown);
    assert_ne!(WorkerState::ShuttingDown, WorkerState::Stopped);
    assert_ne!(WorkerState::Idle, WorkerState::Stopped);
}

#[test]
fn test_worker_state_copy() {
    let state = WorkerState::Processing;
    let copied = state;
    assert_eq!(state, copied);
}

// ============================================================================
// CustomEnrichmentInput Building Tests
// ============================================================================

#[test]
fn test_build_class_enrichment_input() {
    let input = CustomEnrichmentInput {
        qualified_name: "com.example.UserService".to_string(),
        entity_type: EnrichmentEntityType::Class,
        name: "UserService".to_string(),
        file_path: "src/main/java/com/example/UserService.java".to_string(),
        language: "java".to_string(),
        source_code: "public class UserService {}".to_string(),
        context: Some("Service layer class".to_string()),
        markers: vec![],
        extends: None,
        implements: vec![],
        start_line: Some(1),
        end_line: Some(5),
    };

    assert_eq!(input.entity_type, EnrichmentEntityType::Class);
    assert_eq!(input.name, "UserService");
    assert!(input.context.is_some());
}

#[test]
fn test_build_method_enrichment_input() {
    let input = CustomEnrichmentInput {
        qualified_name: "com.example.UserService.findById".to_string(),
        entity_type: EnrichmentEntityType::Method,
        name: "findById".to_string(),
        file_path: "src/main/java/com/example/UserService.java".to_string(),
        language: "java".to_string(),
        source_code: "public User findById(Long id) { return repo.findById(id); }".to_string(),
        context: None,
        markers: vec![],
        extends: None,
        implements: vec![],
        start_line: Some(10),
        end_line: Some(12),
    };

    assert_eq!(input.entity_type, EnrichmentEntityType::Method);
    assert_eq!(input.name, "findById");
    assert!(input.context.is_none());
}

#[test]
fn test_build_module_enrichment_input() {
    let input = CustomEnrichmentInput {
        qualified_name: "com.example.services".to_string(),
        entity_type: EnrichmentEntityType::Module,
        name: "services".to_string(),
        file_path: "src/main/java/com/example/services/".to_string(),
        language: "java".to_string(),
        source_code: String::new(),
        context: Some("Service package".to_string()),
        markers: vec![],
        extends: None,
        implements: vec![],
        start_line: None,
        end_line: None,
    };

    assert_eq!(input.entity_type, EnrichmentEntityType::Module);
    assert!(input.source_code.is_empty());
}

#[test]
fn test_enrichment_input_from_query_row() {
    // Simulate parsing a row from FalkorDB query result
    let row = vec![
        "com.example.Test".to_string(),      // qualified_name
        "Test".to_string(),                   // name
        "src/Test.java".to_string(),          // file_path
        "java".to_string(),                   // language
        "class Test {}".to_string(),          // source_code
        "Test docstring".to_string(),         // docstring/context
    ];

    let input = CustomEnrichmentInput {
        qualified_name: row[0].clone(),
        entity_type: EnrichmentEntityType::Class,
        name: row[1].clone(),
        file_path: row[2].clone(),
        language: row[3].clone(),
        source_code: row[4].clone(),
        context: Some(row[5].clone()).filter(|s| !s.is_empty()),
        markers: vec![],
        extends: None,
        implements: vec![],
        start_line: Some(1),
        end_line: Some(1),
    };

    assert_eq!(input.qualified_name, "com.example.Test");
    assert_eq!(input.context, Some("Test docstring".to_string()));
}

#[test]
fn test_enrichment_input_empty_context_filter() {
    // Empty string should become None
    let empty_context = String::new();
    let context = Some(empty_context).filter(|s| !s.is_empty());
    assert!(context.is_none());

    // Non-empty string should remain Some
    let docstring = "This is a docstring".to_string();
    let context = Some(docstring.clone()).filter(|s| !s.is_empty());
    assert_eq!(context, Some("This is a docstring".to_string()));
}

#[test]
fn test_enrichment_input_unknown_language_fallback() {
    let language_str: Option<String> = None;
    let language = language_str.unwrap_or_else(|| "unknown".to_string());
    assert_eq!(language, "unknown");

    let language_str = Some("python".to_string());
    let language = language_str.unwrap_or_else(|| "unknown".to_string());
    assert_eq!(language, "python");
}

// ============================================================================
// Cost Limit Tests
// ============================================================================

#[test]
fn test_cost_limit_enforcement() {
    let max_cost = 10.0; // $10.00 limit
    let cost_per_entity = 0.00002; // $0.02 per 1000 entities
    let entities_processed = 500_000;

    let cost_spent = entities_processed as f64 * cost_per_entity;
    assert_eq!(cost_spent, 10.0);

    // At limit - should stop
    assert!(cost_spent >= max_cost);

    // One more would exceed
    let cost_with_one_more = (entities_processed + 1) as f64 * cost_per_entity;
    assert!(cost_with_one_more > max_cost);
}

#[test]
fn test_cost_limit_none_allows_unlimited() {
    let max_cost: Option<f64> = None;
    let cost_spent = 1000.0; // $1000 spent

    // No limit - should continue
    let should_stop = max_cost.map_or(false, |m| cost_spent > m);
    assert!(!should_stop);
}

#[test]
fn test_cost_limit_within_budget() {
    let max_cost = Some(100.0); // $100 limit
    let cost_spent = 50.0; // $50 spent

    let should_stop = max_cost.map_or(false, |m| cost_spent > m);
    assert!(!should_stop);
}

#[test]
fn test_cost_limit_exceeded() {
    let max_cost = Some(10.0); // $10 limit
    let cost_spent = 15.0; // $15 spent

    let should_stop = max_cost.map_or(false, |m| cost_spent > m);
    assert!(should_stop);
}

// ============================================================================
// Batch Processing Logic Tests
// ============================================================================

#[test]
fn test_batch_calculation() {
    let total_entities = 1000;
    let batch_size = 100;
    let batches = (total_entities + batch_size - 1) / batch_size;

    assert_eq!(batches, 10);
}

#[test]
fn test_batch_calculation_uneven() {
    let total_entities = 1050;
    let batch_size = 100;
    let batches = (total_entities + batch_size - 1) / batch_size;

    assert_eq!(batches, 11); // 10 full batches + 1 partial
}

#[test]
fn test_batch_calculation_small() {
    let total_entities = 50;
    let batch_size = 100;
    let batches = (total_entities + batch_size - 1) / batch_size;

    assert_eq!(batches, 1);
}

#[test]
fn test_batch_calculation_exact() {
    let total_entities = 500;
    let batch_size = 100;
    let batches = (total_entities + batch_size - 1) / batch_size;

    assert_eq!(batches, 5);
}

#[test]
fn test_batch_progress_calculation() {
    let batch_size = 100;
    let total_entities = 350;

    // Batch 0
    let batch = 0;
    let entities_done = ((batch + 1) * batch_size).min(total_entities);
    assert_eq!(entities_done, 100);

    // Batch 1
    let batch = 1;
    let entities_done = ((batch + 1) * batch_size).min(total_entities);
    assert_eq!(entities_done, 200);

    // Batch 2
    let batch = 2;
    let entities_done = ((batch + 1) * batch_size).min(total_entities);
    assert_eq!(entities_done, 300);

    // Batch 3 (last, partial)
    let batch = 3;
    let entities_done = ((batch + 1) * batch_size).min(total_entities);
    assert_eq!(entities_done, 350); // Capped at total
}

// ============================================================================
// Entity Type Collection Tests
// ============================================================================

#[test]
fn test_collect_entities_by_type() {
    let inputs = vec![
        CustomEnrichmentInput {
            qualified_name: "Class1".to_string(),
            entity_type: EnrichmentEntityType::Class,
            name: "Class1".to_string(),
            file_path: "".to_string(),
            language: "java".to_string(),
            source_code: "".to_string(),
            context: None,
            markers: vec![],
            extends: None,
            implements: vec![],
            start_line: None,
            end_line: None,
        },
        CustomEnrichmentInput {
            qualified_name: "Method1".to_string(),
            entity_type: EnrichmentEntityType::Method,
            name: "Method1".to_string(),
            file_path: "".to_string(),
            language: "java".to_string(),
            source_code: "".to_string(),
            context: None,
            markers: vec![],
            extends: None,
            implements: vec![],
            start_line: None,
            end_line: None,
        },
        CustomEnrichmentInput {
            qualified_name: "Class2".to_string(),
            entity_type: EnrichmentEntityType::Class,
            name: "Class2".to_string(),
            file_path: "".to_string(),
            language: "java".to_string(),
            source_code: "".to_string(),
            context: None,
            markers: vec![],
            extends: None,
            implements: vec![],
            start_line: None,
            end_line: None,
        },
    ];

    let classes: Vec<_> = inputs
        .iter()
        .filter(|i| i.entity_type == EnrichmentEntityType::Class)
        .collect();
    let methods: Vec<_> = inputs
        .iter()
        .filter(|i| i.entity_type == EnrichmentEntityType::Method)
        .collect();

    assert_eq!(classes.len(), 2);
    assert_eq!(methods.len(), 1);
}

// ============================================================================
// Batch Splitting Tests
// ============================================================================

#[test]
fn test_batch_splitting() {
    let entities: Vec<i32> = (0..250).collect();
    let batch_size = 100;

    let batches: Vec<_> = entities.chunks(batch_size).collect();

    assert_eq!(batches.len(), 3);
    assert_eq!(batches[0].len(), 100);
    assert_eq!(batches[1].len(), 100);
    assert_eq!(batches[2].len(), 50);
}

#[test]
fn test_batch_splitting_single() {
    let entities: Vec<i32> = (0..50).collect();
    let batch_size = 100;

    let batches: Vec<_> = entities.chunks(batch_size).collect();

    assert_eq!(batches.len(), 1);
    assert_eq!(batches[0].len(), 50);
}

#[test]
fn test_batch_splitting_empty() {
    let entities: Vec<i32> = vec![];
    let batch_size = 100;

    let batches: Vec<_> = entities.chunks(batch_size).collect();

    assert_eq!(batches.len(), 0);
}

// ============================================================================
// Progress Tracking Tests
// ============================================================================

#[test]
fn test_progress_percentage() {
    let current = 50;
    let total = 100;

    let percentage = if total > 0 {
        (current as f64 / total as f64) * 100.0
    } else {
        0.0
    };

    assert!((percentage - 50.0).abs() < 0.001);
}

#[test]
fn test_progress_percentage_zero_total() {
    let current = 0;
    let total = 0;

    let percentage = if total > 0 {
        (current as f64 / total as f64) * 100.0
    } else {
        0.0
    };

    assert_eq!(percentage, 0.0);
}

#[test]
fn test_progress_percentage_complete() {
    let current = 100;
    let total = 100;

    let percentage = if total > 0 {
        (current as f64 / total as f64) * 100.0
    } else {
        0.0
    };

    assert!((percentage - 100.0).abs() < 0.001);
}

// ============================================================================
// Language Detection Tests
// ============================================================================

#[test]
fn test_language_from_file_extension() {
    let test_cases = vec![
        ("src/main.java", "java"),
        ("src/app.py", "python"),
        ("src/index.ts", "typescript"),
        ("src/lib.rs", "rust"),
        ("src/main.go", "go"),
        ("src/Component.tsx", "tsx"),
        ("src/script.js", "javascript"),
    ];

    for (file_path, expected) in test_cases {
        let extension = file_path.rsplit('.').next().unwrap_or("");
        let language = match extension {
            "java" => "java",
            "py" => "python",
            "ts" => "typescript",
            "tsx" => "tsx",
            "js" => "javascript",
            "rs" => "rust",
            "go" => "go",
            _ => "unknown",
        };

        assert_eq!(language, expected, "Failed for file: {}", file_path);
    }
}
