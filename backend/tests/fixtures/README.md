# Test Fixtures - Code Samples for Testing

This directory contains code samples used for testing the Code-KB parser and indexing engine across multiple programming languages.

## Directory Structure

```
fixtures/
├── README.md (this file)
├── java_samples/         # Java test files
├── python_samples/       # Python test files
└── js_samples/           # JavaScript/TypeScript test files
```

## Purpose

These fixtures are used for:

1. **Unit Tests**: Testing individual processors (DefinitionProcessor, CallProcessor, etc.)
2. **Integration Tests**: End-to-end parsing and indexing workflows
3. **Benchmarks**: Performance testing with realistic code samples
4. **Edge Case Testing**: Special patterns (generics, lambdas, callbacks, method references)

## Adding New Fixtures

When adding new test files, follow these guidelines:

### File Naming Convention

```
<language>_<feature>_<variant>.ext

Examples:
- java_generics_simple.java
- java_generics_nested.java
- java_method_reference_static.java
- python_class_basic.py
- js_callback_nested.js
```

### File Content Requirements

Each fixture file should:

1. **Be self-contained**: No external dependencies
2. **Be well-commented**: Explain what's being tested
3. **Include expected results**: Comment what qualified names, calls, or types should be extracted
4. **Cover edge cases**: Test boundary conditions and special patterns

### Example Fixture Structure

```java
// java_generics_simple.java
// Tests: Basic generic type tracking (List<User>)
// Expected:
//   - Variable: users → Type: List<User>
//   - Call: users.get(0) → Returns: User

package com.example;

public class UserService {
    public void processUsers() {
        List<User> users = new ArrayList<>();
        User firstUser = users.get(0);  // Should resolve: User
    }
}
```

## Language-Specific Guidelines

### Java Samples (`java_samples/`)

Focus on:
- **Generics**: `List<T>`, `Map<K,V>`, nested generics
- **Method References**: `Class::method`, `instance::method`, `Class::new`
- **Lambdas**: Stream API, functional interfaces
- **Inheritance**: Class hierarchies, interface implementations
- **Annotations**: Spring, JPA annotations

Example files:
- `java_generics_simple.java` - Basic `List<User>`
- `java_generics_nested.java` - `Map<String, List<User>>`
- `java_method_reference.java` - `User::getName`, `System.out::println`
- `java_lambda_streams.java` - `users.stream().filter(...).map(...)`
- `java_constructor_chaining.java` - `new User().withName(...).build()`

### Python Samples (`python_samples/`)

Focus on:
- **Functions**: Regular functions, nested functions, decorators
- **Classes**: Class definitions, methods, inheritance
- **Imports**: Absolute imports, relative imports, from imports
- **Magic Methods**: `__init__`, `__str__`, `__call__`
- **Type Hints**: Function annotations, variable annotations

Example files:
- `python_function_basic.py` - Simple function with docstring
- `python_class_basic.py` - Class with methods and properties
- `python_imports_complex.py` - Various import styles
- `python_decorator.py` - Decorated functions
- `python_type_hints.py` - Type annotations

### JavaScript/TypeScript Samples (`js_samples/`)

Focus on:
- **Arrow Functions**: `() => {}`, callback bodies
- **Callbacks**: Event listeners, promise chains
- **Async/Await**: Async functions, promise handling
- **Classes**: ES6 classes, methods, inheritance
- **Modules**: Import/export, dynamic imports
- **TypeScript Generics**: Generic types, interfaces

Example files:
- `js_arrow_function_simple.js` - Basic arrow function
- `js_callback_nested.js` - Callback hell example
- `js_promise_chain.js` - `.then()` chains
- `js_async_await.js` - Async/await patterns
- `ts_generics.ts` - TypeScript generic types
- `ts_interface.ts` - TypeScript interfaces

## Test Data Size Guidelines

### Small Files (10-50 LOC)
Use for:
- Unit tests of specific features
- Edge case testing
- Quick iteration during development

### Medium Files (50-200 LOC)
Use for:
- Integration tests
- Realistic code structure
- Multiple feature interactions

### Large Files (200-1000 LOC)
Use for:
- Performance benchmarks
- Stress testing
- Real-world scenarios

**Note**: For files >1000 LOC, consider using external repositories as test subjects instead of committing large files to fixtures.

## Expected Results Documentation

Each fixture should document expected parsing results in comments:

```java
// EXPECTED RESULTS:
// Definitions:
//   - Class: com.example.UserService
//   - Method: com.example.UserService.processUsers
//   - Method: com.example.UserService.findUser
//
// Calls:
//   - processUsers → findUser (line 15)
//   - processUsers → users.get (line 16)
//
// Types:
//   - users: List<User>
//   - firstUser: User
```

## Updating Fixtures

When parser behavior changes:

1. **Run tests**: Verify all tests still pass
2. **Update expected results**: Adjust comments if behavior intentionally changed
3. **Add regression tests**: Create fixtures for any bugs fixed
4. **Document breaking changes**: Note incompatible changes in commit messages

## Performance Baseline

Fixtures in `benchmarks/` directory are used for performance regression testing:

| File | Size | Target Parse Time | Target Index Time |
|------|------|------------------|------------------|
| `java_large.java` | 1000 LOC | <100ms | <200ms |
| `python_large.py` | 1000 LOC | <80ms | <150ms |
| `js_large.js` | 1000 LOC | <70ms | <130ms |

Update these baselines when implementing REQ-1 (Parallel AST Parsing) performance improvements.

## Integration with Tests

### Unit Tests

```rust
#[test]
fn test_parse_java_generics() {
    let fixture = PathBuf::from("tests/fixtures/java_samples/java_generics_simple.java");
    let parser = Parser::new();
    let tree = parser.parse_file(&fixture).unwrap();

    // Assert expected nodes exist
    assert!(tree.root_node().kind() == "program");
}
```

### Integration Tests

```rust
#[tokio::test]
async fn test_end_to_end_java_parsing() {
    let fixture_dir = PathBuf::from("tests/fixtures/java_samples/");
    let files = glob(&format!("{}/*.java", fixture_dir.display())).unwrap();

    for file in files {
        let result = parse_and_index(file.unwrap()).await;
        assert!(result.is_ok(), "Failed to process fixture");
    }
}
```

### Benchmarks

```rust
use criterion::{black_box, criterion_group, criterion_main, Criterion};

fn bench_parse_java_large(c: &mut Criterion) {
    let fixture = PathBuf::from("tests/fixtures/benchmarks/java_large.java");

    c.bench_function("parse_java_large", |b| {
        b.iter(|| {
            parser.parse_file(black_box(&fixture))
        });
    });
}
```

## Contributing

When contributing new fixtures:

1. Follow naming conventions
2. Add expected results in comments
3. Keep files focused on specific features
4. Avoid external dependencies
5. Test on multiple platforms if using platform-specific features

## License

All fixture code is for testing purposes only and is not intended for production use.
