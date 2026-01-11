//! Unit tests for RuleLoader.
//!
//! Tests cover:
//! - Loading rules from valid YAML
//! - Handling invalid YAML syntax
//! - Language filtering during load
//! - Loading multiple rules from a single file
//! - Loading built-in rules
//! - Rule validation
//! - Merging user rules with built-in rules

// ============================================================================
// TEST CONSTANTS AND FIXTURES
// ============================================================================

/// Valid Python rule YAML for detecting class definitions
const VALID_PYTHON_RULE: &str = r#"
id: test-python-class-rule
language: python
rule:
  kind: class_definition
  has:
    field: name
    pattern: $CLASS_NAME
"#;

/// Valid Python rule YAML for detecting function definitions
const VALID_PYTHON_FUNCTION_RULE: &str = r#"
id: test-python-function-rule
language: python
rule:
  kind: function_definition
  has:
    field: name
    pattern: $FUNCTION_NAME
"#;

/// Valid Java rule YAML for detecting class definitions
const VALID_JAVA_RULE: &str = r#"
id: test-java-class-rule
language: java
rule:
  kind: class_declaration
  has:
    field: name
    pattern: $CLASS_NAME
"#;

/// Valid TypeScript rule YAML for detecting class definitions
const VALID_TYPESCRIPT_RULE: &str = r#"
id: test-typescript-class-rule
language: typescript
rule:
  kind: class_declaration
  has:
    field: name
    pattern: $CLASS_NAME
"#;

/// YAML file with multiple rules
const MULTI_RULE_YAML: &str = r#"
id: python-class-rule
language: python
rule:
  kind: class_definition
  has:
    field: name
    pattern: $CLASS_NAME
---
id: python-function-rule
language: python
rule:
  kind: function_definition
  has:
    field: name
    pattern: $FUNCTION_NAME
---
id: python-method-rule
language: python
rule:
  kind: function_definition
  inside:
    kind: class_definition
"#;

/// Invalid YAML (syntax error)
const INVALID_YAML_SYNTAX: &str = r#"
id: broken-rule
language: python
rule:
  kind: class_definition
  has:
    - invalid: yaml
    - structure:
  missing_colon
"#;

/// YAML with unsupported language
const UNSUPPORTED_LANGUAGE_RULE: &str = r#"
id: test-unknown-language-rule
language: unknown_lang
rule:
  kind: class_definition
"#;

/// Valid but minimal rule (testing defaults)
const MINIMAL_VALID_RULE: &str = r#"
id: minimal-rule
language: python
rule:
  kind: identifier
"#;

/// Rule with complex nested patterns
const COMPLEX_PATTERN_RULE: &str = r#"
id: complex-pattern-rule
language: python
rule:
  kind: class_definition
  has:
    field: name
    pattern: $CLASS_NAME
  inside:
    kind: module
    has:
      kind: import_statement
"#;

/// Rule with pattern constraints
const CONSTRAINED_RULE: &str = r#"
id: constrained-rule
language: python
severity: warning
message: "Found class $CLASS_NAME with potential issue"
rule:
  kind: class_definition
  pattern: "class $CLASS_NAME:"
  has:
    kind: function_definition
    pattern: "def __init__"
"#;

/// User override rule (same id as builtin)
const USER_OVERRIDE_RULE: &str = r#"
id: builtin-python-class-rule
language: python
rule:
  kind: class_definition
  pattern: "class $USER_PATTERN:"
"#;

// ============================================================================
// PLACEHOLDER TYPES FOR TDD
// ============================================================================

/// Placeholder RuleLoader struct for TDD.
/// Will be replaced by actual implementation.
#[allow(dead_code)]
pub struct RuleLoader {
    rules_dir: std::path::PathBuf,
}

/// Placeholder Rule struct for TDD.
/// Will be replaced by actual implementation.
#[allow(dead_code)]
#[derive(Debug, Clone, PartialEq)]
pub struct Rule {
    pub id: String,
    pub language: String,
    pub rule_content: String,
    pub severity: Option<String>,
    pub message: Option<String>,
}

/// Placeholder RuleError for TDD.
/// Will be replaced by actual implementation.
#[allow(dead_code)]
#[derive(Debug)]
pub enum RuleError {
    InvalidYaml(String),
    UnsupportedLanguage(String),
    DuplicateRuleId(String),
    IoError(String),
    ValidationError(String),
}

#[allow(dead_code)]
impl RuleLoader {
    pub fn new(_rules_dir: std::path::PathBuf) -> Self {
        Self {
            rules_dir: _rules_dir,
        }
    }

    /// Load rules from a YAML string.
    pub fn load_from_yaml(&self, _yaml_content: &str) -> Result<Vec<Rule>, RuleError> {
        // Placeholder - will fail initially per TDD
        Err(RuleError::ValidationError("Not implemented".to_string()))
    }

    /// Load rules filtered by language.
    pub fn load_from_yaml_for_language(
        &self,
        _yaml_content: &str,
        _language: &str,
    ) -> Result<Vec<Rule>, RuleError> {
        // Placeholder - will fail initially per TDD
        Err(RuleError::ValidationError("Not implemented".to_string()))
    }

    /// Load built-in rules for a language.
    pub fn load_builtin_rules(&self, _language: &str) -> Result<Vec<Rule>, RuleError> {
        // Placeholder - will fail initially per TDD
        Err(RuleError::ValidationError("Not implemented".to_string()))
    }

    /// Validate a list of rules.
    pub fn validate_rules(&self, _rules: &[Rule]) -> Result<(), RuleError> {
        // Placeholder - will fail initially per TDD
        Err(RuleError::ValidationError("Not implemented".to_string()))
    }

    /// Merge user rules with built-in rules.
    /// User rules with the same ID override built-in rules.
    pub fn merge_rules(&self, _builtin: Vec<Rule>, _user: Vec<Rule>) -> Vec<Rule> {
        // Placeholder - will fail initially per TDD
        Vec::new()
    }
}

// ============================================================================
// LOAD FROM YAML TESTS
// ============================================================================

#[test]
#[ignore = "Implementation pending - TDD stub"]
fn test_load_from_valid_yaml() {
    // Test that a valid YAML rule can be loaded successfully.
    //
    // Expected behavior:
    // - Parse YAML content into Rule struct
    // - Extract id, language, and rule content
    // - Return Ok with single Rule in vec

    let loader = RuleLoader::new(std::path::PathBuf::from("/tmp/rules"));
    let result = loader.load_from_yaml(VALID_PYTHON_RULE);

    assert!(result.is_ok(), "Valid YAML should parse successfully");
    let rules = result.unwrap();
    assert_eq!(rules.len(), 1, "Should load exactly one rule");

    let rule = &rules[0];
    assert_eq!(rule.id, "test-python-class-rule");
    assert_eq!(rule.language, "python");
    assert!(!rule.rule_content.is_empty());
}

#[test]
#[ignore = "Implementation pending - TDD stub"]
fn test_load_from_invalid_yaml() {
    // Test that invalid YAML syntax returns an error.
    //
    // Expected behavior:
    // - Attempt to parse malformed YAML
    // - Return RuleError::InvalidYaml with descriptive message

    let loader = RuleLoader::new(std::path::PathBuf::from("/tmp/rules"));
    let result = loader.load_from_yaml(INVALID_YAML_SYNTAX);

    assert!(result.is_err(), "Invalid YAML should return error");
    match result.unwrap_err() {
        RuleError::InvalidYaml(msg) => {
            assert!(!msg.is_empty(), "Error message should describe the issue");
        }
        other => panic!("Expected InvalidYaml error, got {:?}", other),
    }
}

#[test]
#[ignore = "Implementation pending - TDD stub"]
fn test_load_wrong_language_filtered() {
    // Test that loading rules for a specific language filters out other languages.
    //
    // Expected behavior:
    // - Load YAML with Python rule
    // - Filter for Java language
    // - Return empty vec (no matching rules)

    let loader = RuleLoader::new(std::path::PathBuf::from("/tmp/rules"));
    let result = loader.load_from_yaml_for_language(VALID_PYTHON_RULE, "java");

    assert!(result.is_ok(), "Should not error on valid YAML");
    let rules = result.unwrap();
    assert!(rules.is_empty(), "Should filter out non-matching languages");
}

#[test]
#[ignore = "Implementation pending - TDD stub"]
fn test_load_multiple_rules() {
    // Test loading multiple rules from a single YAML file (YAML multi-document).
    //
    // Expected behavior:
    // - Parse YAML with multiple documents (separated by ---)
    // - Return vec with all rules
    // - Each rule has correct id and language

    let loader = RuleLoader::new(std::path::PathBuf::from("/tmp/rules"));
    let result = loader.load_from_yaml(MULTI_RULE_YAML);

    assert!(result.is_ok(), "Multi-rule YAML should parse successfully");
    let rules = result.unwrap();
    assert_eq!(rules.len(), 3, "Should load all three rules");

    // Verify all rules are for Python
    for rule in &rules {
        assert_eq!(rule.language, "python");
    }

    // Verify unique IDs
    let ids: Vec<&str> = rules.iter().map(|r| r.id.as_str()).collect();
    assert!(ids.contains(&"python-class-rule"));
    assert!(ids.contains(&"python-function-rule"));
    assert!(ids.contains(&"python-method-rule"));
}

// ============================================================================
// BUILTIN RULES TESTS
// ============================================================================

#[test]
#[ignore = "Implementation pending - TDD stub"]
fn test_load_builtin_rules_exist() {
    // Test that built-in rules exist for supported languages.
    //
    // Expected behavior:
    // - Load built-in rules for Python
    // - Return non-empty vec of rules
    // - All rules have valid structure

    let loader = RuleLoader::new(std::path::PathBuf::from("/tmp/rules"));
    let result = loader.load_builtin_rules("python");

    assert!(result.is_ok(), "Loading builtin rules should succeed");
    let rules = result.unwrap();

    // We expect at least some built-in rules for class and function detection
    assert!(!rules.is_empty(), "Should have built-in rules for Python");

    // Verify all rules have required fields
    for rule in &rules {
        assert!(!rule.id.is_empty(), "Rule must have an ID");
        assert_eq!(rule.language, "python", "All rules should be for Python");
    }
}

#[test]
#[ignore = "Implementation pending - TDD stub"]
fn test_load_builtin_rules_java() {
    // Test that built-in rules exist for Java.
    //
    // Expected behavior:
    // - Load built-in rules for Java
    // - Return non-empty vec of rules

    let loader = RuleLoader::new(std::path::PathBuf::from("/tmp/rules"));
    let result = loader.load_builtin_rules("java");

    assert!(result.is_ok(), "Loading builtin rules for Java should succeed");
    let rules = result.unwrap();
    assert!(!rules.is_empty(), "Should have built-in rules for Java");
}

#[test]
#[ignore = "Implementation pending - TDD stub"]
fn test_load_builtin_rules_typescript() {
    // Test that built-in rules exist for TypeScript.
    //
    // Expected behavior:
    // - Load built-in rules for TypeScript
    // - Return non-empty vec of rules

    let loader = RuleLoader::new(std::path::PathBuf::from("/tmp/rules"));
    let result = loader.load_builtin_rules("typescript");

    assert!(result.is_ok(), "Loading builtin rules for TypeScript should succeed");
    let rules = result.unwrap();
    assert!(!rules.is_empty(), "Should have built-in rules for TypeScript");
}

// ============================================================================
// VALIDATION TESTS
// ============================================================================

#[test]
#[ignore = "Implementation pending - TDD stub"]
fn test_validate_valid_rules() {
    // Test that valid rules pass validation.
    //
    // Expected behavior:
    // - Create rules with all required fields
    // - Validation returns Ok

    let loader = RuleLoader::new(std::path::PathBuf::from("/tmp/rules"));

    let rules = vec![
        Rule {
            id: "valid-rule-1".to_string(),
            language: "python".to_string(),
            rule_content: "kind: class_definition".to_string(),
            severity: None,
            message: None,
        },
        Rule {
            id: "valid-rule-2".to_string(),
            language: "python".to_string(),
            rule_content: "kind: function_definition".to_string(),
            severity: Some("warning".to_string()),
            message: Some("Found pattern".to_string()),
        },
    ];

    let result = loader.validate_rules(&rules);
    assert!(result.is_ok(), "Valid rules should pass validation");
}

#[test]
#[ignore = "Implementation pending - TDD stub"]
fn test_validate_empty_id_fails() {
    // Test that rules with empty ID fail validation.
    //
    // Expected behavior:
    // - Rule with empty id string
    // - Validation returns Err(ValidationError)

    let loader = RuleLoader::new(std::path::PathBuf::from("/tmp/rules"));

    let rules = vec![
        Rule {
            id: "".to_string(), // Empty ID
            language: "python".to_string(),
            rule_content: "kind: class_definition".to_string(),
            severity: None,
            message: None,
        },
    ];

    let result = loader.validate_rules(&rules);
    assert!(result.is_err(), "Empty ID should fail validation");
}

#[test]
#[ignore = "Implementation pending - TDD stub"]
fn test_validate_empty_rule_content_fails() {
    // Test that rules with empty rule content fail validation.
    //
    // Expected behavior:
    // - Rule with empty rule_content
    // - Validation returns Err(ValidationError)

    let loader = RuleLoader::new(std::path::PathBuf::from("/tmp/rules"));

    let rules = vec![
        Rule {
            id: "test-rule".to_string(),
            language: "python".to_string(),
            rule_content: "".to_string(), // Empty content
            severity: None,
            message: None,
        },
    ];

    let result = loader.validate_rules(&rules);
    assert!(result.is_err(), "Empty rule content should fail validation");
}

// ============================================================================
// MERGE RULES TESTS
// ============================================================================

#[test]
#[ignore = "Implementation pending - TDD stub"]
fn test_merge_rules_user_overrides_builtin() {
    // Test that user rules override built-in rules with the same ID.
    //
    // Expected behavior:
    // - Builtin rule with id "my-rule" and pattern "builtin_pattern"
    // - User rule with id "my-rule" and pattern "user_pattern"
    // - Merged result should have user's pattern

    let loader = RuleLoader::new(std::path::PathBuf::from("/tmp/rules"));

    let builtin_rules = vec![
        Rule {
            id: "shared-rule-id".to_string(),
            language: "python".to_string(),
            rule_content: "kind: class_definition\npattern: $BUILTIN".to_string(),
            severity: None,
            message: None,
        },
        Rule {
            id: "builtin-only-rule".to_string(),
            language: "python".to_string(),
            rule_content: "kind: function_definition".to_string(),
            severity: None,
            message: None,
        },
    ];

    let user_rules = vec![
        Rule {
            id: "shared-rule-id".to_string(), // Same ID as builtin
            language: "python".to_string(),
            rule_content: "kind: class_definition\npattern: $USER_OVERRIDE".to_string(),
            severity: Some("error".to_string()),
            message: Some("User override".to_string()),
        },
        Rule {
            id: "user-only-rule".to_string(),
            language: "python".to_string(),
            rule_content: "kind: import_statement".to_string(),
            severity: None,
            message: None,
        },
    ];

    let merged = loader.merge_rules(builtin_rules, user_rules);

    // Should have 3 rules total (shared id deduped)
    assert_eq!(merged.len(), 3, "Merged should have 3 unique rules");

    // Find the shared rule and verify it's the user version
    let shared_rule = merged.iter().find(|r| r.id == "shared-rule-id");
    assert!(shared_rule.is_some(), "Should have shared rule");
    let shared = shared_rule.unwrap();
    assert!(
        shared.rule_content.contains("$USER_OVERRIDE"),
        "User rule should override builtin"
    );
    assert_eq!(shared.severity, Some("error".to_string()));
    assert_eq!(shared.message, Some("User override".to_string()));

    // Verify both unique rules are present
    assert!(
        merged.iter().any(|r| r.id == "builtin-only-rule"),
        "Builtin-only rule should be preserved"
    );
    assert!(
        merged.iter().any(|r| r.id == "user-only-rule"),
        "User-only rule should be added"
    );
}

#[test]
#[ignore = "Implementation pending - TDD stub"]
fn test_merge_rules_no_overlap() {
    // Test merging when there's no overlap between builtin and user rules.
    //
    // Expected behavior:
    // - All rules from both sources are included

    let loader = RuleLoader::new(std::path::PathBuf::from("/tmp/rules"));

    let builtin_rules = vec![
        Rule {
            id: "builtin-rule-1".to_string(),
            language: "python".to_string(),
            rule_content: "kind: class_definition".to_string(),
            severity: None,
            message: None,
        },
    ];

    let user_rules = vec![
        Rule {
            id: "user-rule-1".to_string(),
            language: "python".to_string(),
            rule_content: "kind: function_definition".to_string(),
            severity: None,
            message: None,
        },
    ];

    let merged = loader.merge_rules(builtin_rules, user_rules);
    assert_eq!(merged.len(), 2, "Should have both rules");
}

#[test]
#[ignore = "Implementation pending - TDD stub"]
fn test_merge_rules_empty_user() {
    // Test merging when user rules are empty.
    //
    // Expected behavior:
    // - All builtin rules are returned unchanged

    let loader = RuleLoader::new(std::path::PathBuf::from("/tmp/rules"));

    let builtin_rules = vec![
        Rule {
            id: "builtin-rule-1".to_string(),
            language: "python".to_string(),
            rule_content: "kind: class_definition".to_string(),
            severity: None,
            message: None,
        },
    ];

    let user_rules: Vec<Rule> = vec![];

    let merged = loader.merge_rules(builtin_rules.clone(), user_rules);
    assert_eq!(merged.len(), 1, "Should have builtin rule only");
    assert_eq!(merged[0].id, "builtin-rule-1");
}

#[test]
#[ignore = "Implementation pending - TDD stub"]
fn test_merge_rules_empty_builtin() {
    // Test merging when builtin rules are empty.
    //
    // Expected behavior:
    // - All user rules are returned

    let loader = RuleLoader::new(std::path::PathBuf::from("/tmp/rules"));

    let builtin_rules: Vec<Rule> = vec![];

    let user_rules = vec![
        Rule {
            id: "user-rule-1".to_string(),
            language: "python".to_string(),
            rule_content: "kind: function_definition".to_string(),
            severity: None,
            message: None,
        },
    ];

    let merged = loader.merge_rules(builtin_rules, user_rules);
    assert_eq!(merged.len(), 1, "Should have user rule only");
    assert_eq!(merged[0].id, "user-rule-1");
}

// ============================================================================
// EDGE CASE TESTS
// ============================================================================

#[test]
#[ignore = "Implementation pending - TDD stub"]
fn test_load_minimal_rule() {
    // Test loading a minimal valid rule with just required fields.
    //
    // Expected behavior:
    // - Minimal rule with id, language, and simple rule should parse

    let loader = RuleLoader::new(std::path::PathBuf::from("/tmp/rules"));
    let result = loader.load_from_yaml(MINIMAL_VALID_RULE);

    assert!(result.is_ok(), "Minimal rule should parse");
    let rules = result.unwrap();
    assert_eq!(rules.len(), 1);
    assert_eq!(rules[0].id, "minimal-rule");
}

#[test]
#[ignore = "Implementation pending - TDD stub"]
fn test_load_complex_pattern_rule() {
    // Test loading a rule with complex nested patterns.
    //
    // Expected behavior:
    // - Complex rule with nested patterns should parse correctly

    let loader = RuleLoader::new(std::path::PathBuf::from("/tmp/rules"));
    let result = loader.load_from_yaml(COMPLEX_PATTERN_RULE);

    assert!(result.is_ok(), "Complex pattern rule should parse");
    let rules = result.unwrap();
    assert_eq!(rules.len(), 1);
    assert_eq!(rules[0].id, "complex-pattern-rule");
}

#[test]
#[ignore = "Implementation pending - TDD stub"]
fn test_load_rule_with_severity_and_message() {
    // Test loading a rule with severity and message fields.
    //
    // Expected behavior:
    // - Rule with severity and message should have those fields populated

    let loader = RuleLoader::new(std::path::PathBuf::from("/tmp/rules"));
    let result = loader.load_from_yaml(CONSTRAINED_RULE);

    assert!(result.is_ok(), "Constrained rule should parse");
    let rules = result.unwrap();
    assert_eq!(rules.len(), 1);

    let rule = &rules[0];
    assert_eq!(rule.id, "constrained-rule");
    assert_eq!(rule.severity, Some("warning".to_string()));
    assert!(rule.message.is_some());
    assert!(rule.message.as_ref().unwrap().contains("$CLASS_NAME"));
}

#[test]
#[ignore = "Implementation pending - TDD stub"]
fn test_load_unsupported_language() {
    // Test that loading a rule with unsupported language returns an error.
    //
    // Expected behavior:
    // - Rule with unsupported language returns UnsupportedLanguage error

    let loader = RuleLoader::new(std::path::PathBuf::from("/tmp/rules"));
    let result = loader.load_from_yaml(UNSUPPORTED_LANGUAGE_RULE);

    // This could either error or filter out the rule, depending on implementation
    // If it filters, result should be empty vec
    // If it errors, should be UnsupportedLanguage
    match result {
        Ok(rules) => {
            assert!(rules.is_empty(), "Unsupported language should be filtered out");
        }
        Err(RuleError::UnsupportedLanguage(lang)) => {
            assert_eq!(lang, "unknown_lang");
        }
        Err(other) => {
            panic!("Unexpected error type: {:?}", other);
        }
    }
}

#[test]
#[ignore = "Implementation pending - TDD stub"]
fn test_load_multiple_languages_filter() {
    // Test filtering when YAML contains rules for multiple languages.
    //
    // Expected behavior:
    // - YAML with Python and Java rules
    // - Filter for Python returns only Python rules
    // - Filter for Java returns only Java rules

    let multi_lang_yaml = r#"
id: python-rule
language: python
rule:
  kind: class_definition
---
id: java-rule
language: java
rule:
  kind: class_declaration
"#;

    let loader = RuleLoader::new(std::path::PathBuf::from("/tmp/rules"));

    // Filter for Python
    let python_result = loader.load_from_yaml_for_language(multi_lang_yaml, "python");
    assert!(python_result.is_ok());
    let python_rules = python_result.unwrap();
    assert_eq!(python_rules.len(), 1);
    assert_eq!(python_rules[0].id, "python-rule");
    assert_eq!(python_rules[0].language, "python");

    // Filter for Java
    let java_result = loader.load_from_yaml_for_language(multi_lang_yaml, "java");
    assert!(java_result.is_ok());
    let java_rules = java_result.unwrap();
    assert_eq!(java_rules.len(), 1);
    assert_eq!(java_rules[0].id, "java-rule");
    assert_eq!(java_rules[0].language, "java");
}
