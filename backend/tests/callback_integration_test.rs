//! Integration tests for callback body call tracking (REQ-16).
//!
//! Tests that calls inside callbacks are properly extracted with context.

use code_graph_rag::parsers::{
    call_extractors::{JavaScriptCallExtractor, common::CallExtractor},
    callback_traverser::CallbackType,
    language_config::Language,
    parser_pool::ParserPool,
    processor_traits::CallType,
};
use std::path::PathBuf;

/// Helper function to parse JavaScript source code.
fn parse_js(source: &str) -> tree_sitter::Tree {
    let pool = ParserPool::new();
    pool.parse(Language::JavaScript, source.as_bytes())
        .expect("Failed to parse JavaScript")
}

#[test]
fn test_arrow_function_callback_calls() {
    // Test: users.map(u => u.getName())
    // Expected: 2 calls - users.map AND u.getName (inside callback)
    let source = r#"
        const names = users.map(u => u.getName());
    "#;

    let tree = parse_js(source);
    let extractor = JavaScriptCallExtractor::new();
    let calls = extractor.extract_calls(tree.root_node(), source.as_bytes(), &PathBuf::new());

    // Should find: users.map (top-level) and u.getName (in callback body)
    assert!(calls.len() >= 2, "Should find at least 2 calls (map + getName), found {}", calls.len());

    // Find the map call
    let map_call = calls.iter().find(|c| c.call_name == "map");
    assert!(map_call.is_some(), "Should find 'map' call");
    assert_eq!(map_call.unwrap().call_type, CallType::Method);

    // Find the getName call
    let get_name_call = calls.iter().find(|c| c.call_name == "getName");
    assert!(get_name_call.is_some(), "Should find 'getName' call inside callback");
    assert_eq!(get_name_call.unwrap().call_type, CallType::Method);

    // Verify getName has callback_context
    let get_name = get_name_call.unwrap();
    assert!(get_name.callback_context.is_some(), "getName should have callback_context");

    let ctx = get_name.callback_context.as_ref().unwrap();
    assert_eq!(ctx.callback_type, CallbackType::ArrowFunction);
    assert!(ctx.synthetic_name.starts_with("anonymous_"), "Synthetic name should start with 'anonymous_'");
}

#[test]
fn test_promise_then_callback_calls() {
    // Test: fetch('/api').then(response => response.json())
    // Expected: fetch, then (method), response.json (in callback)
    let source = r#"
        fetch('/api/users')
            .then(response => response.json());
    "#;

    let tree = parse_js(source);
    let extractor = JavaScriptCallExtractor::new();
    let calls = extractor.extract_calls(tree.root_node(), source.as_bytes(), &PathBuf::new());

    // Should find: fetch, then, response.json
    assert!(calls.len() >= 3, "Should find at least 3 calls, found {}", calls.len());

    // Verify fetch call
    let fetch_call = calls.iter().find(|c| c.call_name == "fetch");
    assert!(fetch_call.is_some(), "Should find 'fetch' call");

    // Verify then call
    let then_call = calls.iter().find(|c| c.call_name == "then");
    assert!(then_call.is_some(), "Should find 'then' call");

    // Verify response.json call (inside callback)
    let json_call = calls.iter().find(|c| c.call_name == "json");
    assert!(json_call.is_some(), "Should find 'json' call inside then callback");

    let json = json_call.unwrap();
    assert!(json.callback_context.is_some(), "json call should have callback_context");
    assert_eq!(json.callback_context.as_ref().unwrap().callback_type, CallbackType::ArrowFunction);
}

#[test]
fn test_nested_callback_calls() {
    // Test: users.map(u => u.orders.filter(o => o.isValid()))
    // Expected: map, u.orders.filter (in first callback), o.isValid() (in nested callback)
    let source = r#"
        users.map(u => u.orders.filter(o => o.isValid()))
    "#;

    let tree = parse_js(source);
    let extractor = JavaScriptCallExtractor::new();
    let calls = extractor.extract_calls(tree.root_node(), source.as_bytes(), &PathBuf::new());

    // Debug: print all calls
    println!("Found {} calls:", calls.len());
    for (i, call) in calls.iter().enumerate() {
        println!("  {}: {} (type: {:?}, has_ctx: {})",
            i, call.call_name, call.call_type, call.callback_context.is_some());
    }

    // Should find: users.map, u.orders.filter, o.isValid
    assert!(calls.len() >= 3, "Should find at least 3 calls (map + filter + isValid), found {}", calls.len());

    // All calls after map should have callback_context
    let calls_with_context: Vec<_> = calls.iter()
        .filter(|c| c.callback_context.is_some())
        .collect();

    assert!(calls_with_context.len() >= 2, "Should have at least 2 calls with callback context");

    // Check for filter call (in first callback)
    let filter_call = calls.iter().find(|c| c.call_name == "filter");
    assert!(filter_call.is_some(), "Should find 'filter' call");
    assert!(filter_call.unwrap().callback_context.is_some());

    // Check for isValid call (in nested callback)
    let is_valid_call = calls.iter().find(|c| c.call_name == "isValid");
    assert!(is_valid_call.is_some(), "Should find 'isValid' call in nested callback");
    assert!(is_valid_call.unwrap().callback_context.is_some());
}

#[test]
fn test_function_expression_callback() {
    // Test: setTimeout(function() { console.log('hello'); }, 100)
    // Expected: setTimeout, console.log (in function_expression callback)
    let source = r#"
        setTimeout(function() {
            console.log('hello');
        }, 100);
    "#;

    let tree = parse_js(source);
    let extractor = JavaScriptCallExtractor::new();
    let calls = extractor.extract_calls(tree.root_node(), source.as_bytes(), &PathBuf::new());

    // Should find: setTimeout, console.log
    assert!(calls.len() >= 2, "Should find at least 2 calls, found {}", calls.len());

    // Verify setTimeout
    let set_timeout = calls.iter().find(|c| c.call_name == "setTimeout");
    assert!(set_timeout.is_some());

    // Verify console.log
    let console_log = calls.iter().find(|c| c.call_name == "log");
    assert!(console_log.is_some(), "Should find 'log' call inside function expression");

    let log_call = console_log.unwrap();
    assert!(log_call.callback_context.is_some(), "log call should have callback_context");
    assert_eq!(log_call.callback_context.as_ref().unwrap().callback_type, CallbackType::FunctionExpression);
}

#[test]
fn test_array_reduce_callback() {
    // Test: items.reduce((sum, item) => sum + item.getValue(), 0)
    // Expected: items.reduce, item.getValue (in callback)
    let source = r#"
        const total = items.reduce((sum, item) => sum + item.getValue(), 0);
    "#;

    let tree = parse_js(source);
    let extractor = JavaScriptCallExtractor::new();
    let calls = extractor.extract_calls(tree.root_node(), source.as_bytes(), &PathBuf::new());

    // Should find: items.reduce, item.getValue
    assert!(calls.len() >= 2, "Should find at least 2 calls, found {}", calls.len());

    let get_value = calls.iter().find(|c| c.call_name == "getValue");
    assert!(get_value.is_some(), "Should find 'getValue' call in reduce callback");
    assert!(get_value.unwrap().callback_context.is_some());
}

#[test]
fn test_callback_in_callback_chaining() {
    // Test promise chain with multiple callbacks
    let source = r#"
        fetch('/api')
            .then(r => r.json())
            .then(data => processData(data))
            .catch(err => logError(err));
    "#;

    let tree = parse_js(source);
    let extractor = JavaScriptCallExtractor::new();
    let calls = extractor.extract_calls(tree.root_node(), source.as_bytes(), &PathBuf::new());

    // Should find: fetch, then (x2), catch, r.json, processData, logError
    assert!(calls.len() >= 7, "Should find at least 7 calls, found {}", calls.len());

    // Verify calls with callback context
    let json_call = calls.iter().find(|c| c.call_name == "json");
    let process_call = calls.iter().find(|c| c.call_name == "processData");
    let log_call = calls.iter().find(|c| c.call_name == "logError");

    assert!(json_call.is_some() && json_call.unwrap().callback_context.is_some());
    assert!(process_call.is_some() && process_call.unwrap().callback_context.is_some());
    assert!(log_call.is_some() && log_call.unwrap().callback_context.is_some());
}

#[test]
fn test_no_duplicate_calls() {
    // Ensure same call isn't extracted multiple times
    let source = r#"
        const result = items.map(item => item.process());
    "#;

    let tree = parse_js(source);
    let extractor = JavaScriptCallExtractor::new();
    let calls = extractor.extract_calls(tree.root_node(), source.as_bytes(), &PathBuf::new());

    // Count occurrences of 'process' call
    let process_count = calls.iter().filter(|c| c.call_name == "process").count();
    assert_eq!(process_count, 1, "process() should only appear once, found {} times", process_count);
}
