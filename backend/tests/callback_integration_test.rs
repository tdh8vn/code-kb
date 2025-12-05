//! Integration tests for callback body call tracking (REQ-16).
//!
//! Tests that calls inside callbacks are properly extracted with context.

use code_graph_rag::parsers::{
    call_extractors::{JavaScriptCallExtractor, JavaCallExtractor, common::CallExtractor},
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

/// Helper function to parse Java source code.
fn parse_java(source: &str) -> tree_sitter::Tree {
    let pool = ParserPool::new();
    pool.parse(Language::Java, source.as_bytes())
        .expect("Failed to parse Java")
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

// ==================== Java Lambda Tests ====================

#[test]
fn test_java_stream_filter_lambda() {
    // Test: users.stream().filter(user -> user.isActive())
    // Expected: stream(), filter() (top-level), user.isActive() (in lambda callback)
    let source = r#"
        class Test {
            void test(List<User> users) {
                users.stream().filter(user -> user.isActive());
            }
        }
    "#;

    let tree = parse_java(source);
    let extractor = JavaCallExtractor::new();
    let calls = extractor.extract_calls(tree.root_node(), source.as_bytes(), &PathBuf::new());

    // Should find: users.stream(), filter(), user.isActive()
    assert!(calls.len() >= 3, "Should find at least 3 calls, found {}", calls.len());

    // Verify stream call
    let stream_call = calls.iter().find(|c| c.call_name == "stream");
    assert!(stream_call.is_some(), "Should find 'stream' call");

    // Verify filter call
    let filter_call = calls.iter().find(|c| c.call_name == "filter");
    assert!(filter_call.is_some(), "Should find 'filter' call");

    // Verify isActive call (inside lambda)
    let is_active = calls.iter().find(|c| c.call_name == "isActive");
    assert!(is_active.is_some(), "Should find 'isActive' call inside lambda");

    let is_active_call = is_active.unwrap();
    assert!(is_active_call.callback_context.is_some(), "isActive should have callback_context");
    assert_eq!(is_active_call.callback_context.as_ref().unwrap().callback_type, CallbackType::Lambda);
}

#[test]
fn test_java_stream_map_lambda() {
    // Test: users.stream().map(user -> user.getName())
    let source = r#"
        class Test {
            void test(List<User> users) {
                users.stream().map(user -> user.getName());
            }
        }
    "#;

    let tree = parse_java(source);
    let extractor = JavaCallExtractor::new();
    let calls = extractor.extract_calls(tree.root_node(), source.as_bytes(), &PathBuf::new());

    // Should find: users.stream(), map(), user.getName()
    assert!(calls.len() >= 3, "Should find at least 3 calls, found {}", calls.len());

    // Verify getName call (inside lambda)
    let get_name = calls.iter().find(|c| c.call_name == "getName");
    assert!(get_name.is_some(), "Should find 'getName' call inside map lambda");
    assert!(get_name.unwrap().callback_context.is_some());
}

#[test]
fn test_java_nested_stream_lambdas() {
    // Test: categories.flatMap(cat -> cat.getProducts().stream().filter(p -> p.inStock()))
    // Expected: flatMap, cat.getProducts() (in flatMap), stream() (in flatMap), filter() (in flatMap), p.inStock() (in nested lambda)
    let source = r#"
        class Test {
            void test(List<Category> categories) {
                categories.stream()
                    .flatMap(cat -> cat.getProducts().stream().filter(p -> p.inStock()));
            }
        }
    "#;

    let tree = parse_java(source);
    let extractor = JavaCallExtractor::new();
    let calls = extractor.extract_calls(tree.root_node(), source.as_bytes(), &PathBuf::new());

    println!("Found {} calls:", calls.len());
    for (i, call) in calls.iter().enumerate() {
        println!("  {}: {} (type: {:?}, has_ctx: {})",
            i, call.call_name, call.call_type, call.callback_context.is_some());
    }

    // Should find: categories.stream(), flatMap(), cat.getProducts(), stream(), filter(), p.inStock()
    assert!(calls.len() >= 6, "Should find at least 6 calls, found {}", calls.len());

    // All calls after flatMap should have callback_context
    let calls_with_context: Vec<_> = calls.iter()
        .filter(|c| c.callback_context.is_some())
        .collect();
    assert!(calls_with_context.len() >= 3, "Should have at least 3 calls with callback context");

    // Verify getProducts call (in first lambda)
    let get_products = calls.iter().find(|c| c.call_name == "getProducts");
    assert!(get_products.is_some(), "Should find 'getProducts' call");
    assert!(get_products.unwrap().callback_context.is_some());

    // Verify inStock call (in nested lambda)
    let in_stock = calls.iter().find(|c| c.call_name == "inStock");
    assert!(in_stock.is_some(), "Should find 'inStock' call in nested lambda");
    assert!(in_stock.unwrap().callback_context.is_some());
}

#[test]
fn test_java_lambda_with_block_body() {
    // Test: items.map(item -> { validate(item); return process(item); })
    let source = r#"
        class Test {
            void test(List<Item> items) {
                items.stream().map(item -> {
                    validate(item);
                    return process(item);
                });
            }
        }
    "#;

    let tree = parse_java(source);
    let extractor = JavaCallExtractor::new();
    let calls = extractor.extract_calls(tree.root_node(), source.as_bytes(), &PathBuf::new());

    // Should find: items.stream(), map(), validate(), process()
    assert!(calls.len() >= 4, "Should find at least 4 calls, found {}", calls.len());

    // Both validate and process should have callback_context
    let validate = calls.iter().find(|c| c.call_name == "validate");
    assert!(validate.is_some(), "Should find 'validate' call");
    assert!(validate.unwrap().callback_context.is_some());

    let process = calls.iter().find(|c| c.call_name == "process");
    assert!(process.is_some(), "Should find 'process' call");
    assert!(process.unwrap().callback_context.is_some());
}

#[test]
fn test_java_anonymous_class_callback() {
    // Test: new Runnable() { public void run() { processData(); cleanup(); } }
    let source = r#"
        class Test {
            void test() {
                executor.submit(new Runnable() {
                    @Override
                    public void run() {
                        processData();
                        cleanup();
                    }
                });
            }
        }
    "#;

    let tree = parse_java(source);
    let extractor = JavaCallExtractor::new();
    let calls = extractor.extract_calls(tree.root_node(), source.as_bytes(), &PathBuf::new());

    println!("Found {} calls:", calls.len());
    for (i, call) in calls.iter().enumerate() {
        println!("  {}: {} (type: {:?}, has_ctx: {}, cb_type: {:?})",
            i, call.call_name, call.call_type, call.callback_context.is_some(),
            call.callback_context.as_ref().map(|ctx| &ctx.callback_type));
    }

    // Should find: executor.submit(), new Runnable(), processData(), cleanup()
    assert!(calls.len() >= 4, "Should find at least 4 calls, found {}", calls.len());

    // Verify submit call
    let submit = calls.iter().find(|c| c.call_name == "submit");
    assert!(submit.is_some(), "Should find 'submit' call");

    // Verify Runnable constructor
    let runnable = calls.iter().find(|c| c.call_name == "Runnable");
    assert!(runnable.is_some(), "Should find 'Runnable' constructor");

    // Verify processData call (inside anonymous class)
    let process_data = calls.iter().find(|c| c.call_name == "processData");
    assert!(process_data.is_some(), "Should find 'processData' call inside anonymous class");

    let process_call = process_data.unwrap();
    assert!(process_call.callback_context.is_some(), "processData should have callback_context");
    assert_eq!(process_call.callback_context.as_ref().unwrap().callback_type, CallbackType::AnonymousClass);

    // Verify cleanup call
    let cleanup = calls.iter().find(|c| c.call_name == "cleanup");
    assert!(cleanup.is_some(), "Should find 'cleanup' call inside anonymous class");
    assert!(cleanup.unwrap().callback_context.is_some());
}

#[test]
fn test_java_stream_reduce_lambda() {
    // Test: numbers.stream().reduce(0, (acc, num) -> calculateSum(acc, num))
    let source = r#"
        class Test {
            void test(List<Integer> numbers) {
                numbers.stream().reduce(0, (acc, num) -> calculateSum(acc, num));
            }
        }
    "#;

    let tree = parse_java(source);
    let extractor = JavaCallExtractor::new();
    let calls = extractor.extract_calls(tree.root_node(), source.as_bytes(), &PathBuf::new());

    // Should find: numbers.stream(), reduce(), calculateSum()
    assert!(calls.len() >= 3, "Should find at least 3 calls, found {}", calls.len());

    // Verify calculateSum call (inside lambda)
    let calc_sum = calls.iter().find(|c| c.call_name == "calculateSum");
    assert!(calc_sum.is_some(), "Should find 'calculateSum' call inside reduce lambda");
    assert!(calc_sum.unwrap().callback_context.is_some());
}

#[test]
fn test_java_stream_sorted_comparator_lambda() {
    // Test: items.sorted((a, b) -> a.getPriority() - b.getPriority())
    let source = r#"
        class Test {
            void test(List<Item> items) {
                items.stream()
                    .sorted((a, b) -> a.getPriority() - b.getPriority());
            }
        }
    "#;

    let tree = parse_java(source);
    let extractor = JavaCallExtractor::new();
    let calls = extractor.extract_calls(tree.root_node(), source.as_bytes(), &PathBuf::new());

    // Should find: items.stream(), sorted(), a.getPriority(), b.getPriority()
    assert!(calls.len() >= 4, "Should find at least 4 calls, found {}", calls.len());

    // Both getPriority calls should have callback_context
    let priority_calls: Vec<_> = calls.iter()
        .filter(|c| c.call_name == "getPriority")
        .collect();
    assert_eq!(priority_calls.len(), 2, "Should find 2 getPriority calls");
    assert!(priority_calls.iter().all(|c| c.callback_context.is_some()));
}

// ============================================================================
// Method Reference Tests (Java 8+ REQ-15)
// ============================================================================

#[test]
fn test_java_method_reference_static() {
    // Test: Math::abs - static method reference
    let source = r#"
        import java.util.*;
        import java.util.stream.*;
        class Test {
            List<Integer> test(List<Integer> numbers) {
                return numbers.stream()
                    .map(Math::abs)
                    .collect(Collectors.toList());
            }
        }
    "#;

    let tree = parse_java(source);
    let extractor = JavaCallExtractor::new();
    let calls = extractor.extract_calls(tree.root_node(), source.as_bytes(), &PathBuf::new());

    println!("Found {} calls:", calls.len());
    for (i, call) in calls.iter().enumerate() {
        println!("  {}: {} (type: {:?}, receiver: {:?})",
            i, call.call_name, call.call_type, call.receiver);
    }

    // Should find: stream(), map(), abs (method ref), collect(), toList()
    let abs_call = calls.iter().find(|c| c.call_name == "abs");
    assert!(abs_call.is_some(), "Should find 'abs' method reference");
    assert_eq!(abs_call.unwrap().call_type, CallType::StaticMethod);
    assert_eq!(abs_call.unwrap().receiver, Some("Math".to_string()));
}

#[test]
fn test_java_method_reference_type() {
    // Test: User::getName - type method reference
    let source = r#"
        import java.util.*;
        import java.util.stream.*;
        class Test {
            List<String> test(List<User> users) {
                return users.stream()
                    .map(User::getName)
                    .collect(Collectors.toList());
            }
        }
        class User { String getName() { return ""; } }
    "#;

    let tree = parse_java(source);
    let extractor = JavaCallExtractor::new();
    let calls = extractor.extract_calls(tree.root_node(), source.as_bytes(), &PathBuf::new());

    println!("Found {} calls:", calls.len());
    for (i, call) in calls.iter().enumerate() {
        println!("  {}: {} (type: {:?}, receiver: {:?})",
            i, call.call_name, call.call_type, call.receiver);
    }

    // Should find User::getName as a method reference
    let get_name_call = calls.iter().find(|c| c.call_name == "getName");
    assert!(get_name_call.is_some(), "Should find 'getName' method reference");
    assert_eq!(get_name_call.unwrap().receiver, Some("User".to_string()));
}

#[test]
fn test_java_method_reference_constructor() {
    // Test: ArrayList::new - constructor reference
    let source = r#"
        import java.util.*;
        import java.util.function.*;
        class Test {
            void test() {
                Supplier<ArrayList> supplier = ArrayList::new;
            }
        }
    "#;

    let tree = parse_java(source);
    let extractor = JavaCallExtractor::new();
    let calls = extractor.extract_calls(tree.root_node(), source.as_bytes(), &PathBuf::new());

    println!("Found {} calls:", calls.len());
    for (i, call) in calls.iter().enumerate() {
        println!("  {}: {} (type: {:?})",
            i, call.call_name, call.call_type);
    }

    // Should find ArrayList::new as constructor
    let constructor_call = calls.iter().find(|c| c.call_name == "ArrayList");
    assert!(constructor_call.is_some(), "Should find 'ArrayList' constructor reference");
    assert_eq!(constructor_call.unwrap().call_type, CallType::Constructor);
}

#[test]
fn test_java_method_reference_instance() {
    // Test: validator::isValid - instance method reference
    let source = r#"
        import java.util.*;
        import java.util.stream.*;
        class Test {
            List<User> test(List<User> users, Validator validator) {
                return users.stream()
                    .filter(validator::isValid)
                    .collect(Collectors.toList());
            }
        }
        class Validator { boolean isValid(User u) { return true; } }
        class User {}
    "#;

    let tree = parse_java(source);
    let extractor = JavaCallExtractor::new();
    let calls = extractor.extract_calls(tree.root_node(), source.as_bytes(), &PathBuf::new());

    println!("Found {} calls:", calls.len());
    for (i, call) in calls.iter().enumerate() {
        println!("  {}: {} (type: {:?}, receiver: {:?})",
            i, call.call_name, call.call_type, call.receiver);
    }

    // Should find validator::isValid as instance method reference
    let is_valid_call = calls.iter().find(|c| c.call_name == "isValid");
    assert!(is_valid_call.is_some(), "Should find 'isValid' instance method reference");
    assert_eq!(is_valid_call.unwrap().call_type, CallType::Method);
    assert_eq!(is_valid_call.unwrap().receiver, Some("validator".to_string()));
}

#[test]
fn test_java_method_reference_println() {
    // Test: System.out::println - field access method reference
    let source = r#"
        import java.util.*;
        class Test {
            void test(List<String> messages) {
                messages.forEach(System.out::println);
            }
        }
    "#;

    let tree = parse_java(source);
    let extractor = JavaCallExtractor::new();
    let calls = extractor.extract_calls(tree.root_node(), source.as_bytes(), &PathBuf::new());

    println!("Found {} calls:", calls.len());
    for (i, call) in calls.iter().enumerate() {
        println!("  {}: {} (type: {:?}, receiver: {:?})",
            i, call.call_name, call.call_type, call.receiver);
    }

    // Should find System.out::println
    let println_call = calls.iter().find(|c| c.call_name == "println");
    assert!(println_call.is_some(), "Should find 'println' method reference");
}

#[test]
fn test_java_multiple_method_references() {
    // Test: Multiple method references in stream chain
    let source = r#"
        import java.util.*;
        import java.util.stream.*;
        class Test {
            List<User> test(List<User> users) {
                return users.stream()
                    .filter(User::isActive)
                    .sorted(Comparator.comparing(User::getName))
                    .collect(Collectors.toList());
            }
        }
        class User {
            boolean isActive() { return true; }
            String getName() { return ""; }
        }
    "#;

    let tree = parse_java(source);
    let extractor = JavaCallExtractor::new();
    let calls = extractor.extract_calls(tree.root_node(), source.as_bytes(), &PathBuf::new());

    println!("Found {} calls:", calls.len());
    for (i, call) in calls.iter().enumerate() {
        println!("  {}: {} (type: {:?}, receiver: {:?})",
            i, call.call_name, call.call_type, call.receiver);
    }

    // Should find User::isActive and User::getName as method references
    let is_active_call = calls.iter().find(|c| c.call_name == "isActive");
    assert!(is_active_call.is_some(), "Should find 'isActive' method reference");

    let get_name_call = calls.iter().find(|c| c.call_name == "getName");
    assert!(get_name_call.is_some(), "Should find 'getName' method reference");
}
