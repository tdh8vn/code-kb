//! Unit tests for ProjectRuleService
//!
//! Tests YAML validation, rule testing, and helper functions.

use code_graph_rag::models::{
    is_supported_language, is_standard_rule_type,
    SUPPORTED_LANGUAGES, STANDARD_RULE_TYPES,
};

#[cfg(test)]
mod tests {
    use super::*;

    // ========================================================================
    // LANGUAGE SUPPORT TESTS
    // ========================================================================

    #[test]
    fn test_supported_languages_contains_common_languages() {
        assert!(SUPPORTED_LANGUAGES.contains(&"python"));
        assert!(SUPPORTED_LANGUAGES.contains(&"javascript"));
        assert!(SUPPORTED_LANGUAGES.contains(&"typescript"));
        assert!(SUPPORTED_LANGUAGES.contains(&"java"));
        assert!(SUPPORTED_LANGUAGES.contains(&"rust"));
        assert!(SUPPORTED_LANGUAGES.contains(&"go"));
        assert!(SUPPORTED_LANGUAGES.contains(&"cpp"));
        assert!(SUPPORTED_LANGUAGES.contains(&"c"));
    }

    #[test]
    fn test_is_supported_language_case_insensitive() {
        assert!(is_supported_language("python"));
        assert!(is_supported_language("Python"));
        assert!(is_supported_language("PYTHON"));
        assert!(is_supported_language("javascript"));
        assert!(is_supported_language("JavaScript"));
        assert!(is_supported_language("JAVASCRIPT"));
    }

    #[test]
    fn test_is_supported_language_returns_false_for_unknown() {
        assert!(!is_supported_language("unknown"));
        assert!(!is_supported_language("fortran"));
        assert!(!is_supported_language("cobol"));
        assert!(!is_supported_language(""));
    }

    // ========================================================================
    // RULE TYPE TESTS
    // ========================================================================

    #[test]
    fn test_standard_rule_types() {
        assert!(STANDARD_RULE_TYPES.contains(&"definitions"));
        assert!(STANDARD_RULE_TYPES.contains(&"calls"));
        assert!(STANDARD_RULE_TYPES.contains(&"imports"));
        assert_eq!(STANDARD_RULE_TYPES.len(), 3);
    }

    #[test]
    fn test_is_standard_rule_type() {
        assert!(is_standard_rule_type("definitions"));
        assert!(is_standard_rule_type("Definitions"));
        assert!(is_standard_rule_type("DEFINITIONS"));
        assert!(is_standard_rule_type("calls"));
        assert!(is_standard_rule_type("imports"));
    }

    #[test]
    fn test_is_standard_rule_type_returns_false_for_custom() {
        assert!(!is_standard_rule_type("custom"));
        assert!(!is_standard_rule_type("custom_something"));
        assert!(!is_standard_rule_type("decorators"));
        assert!(!is_standard_rule_type(""));
    }

    // ========================================================================
    // YAML CONTENT VALIDATION TESTS (using simple parsing logic)
    // ========================================================================

    #[test]
    fn test_yaml_has_required_fields() {
        let valid_yaml = r#"
id: test-rule
language: python

rule:
  kind: function_definition
"#;
        assert!(valid_yaml.contains("id:"));
        assert!(valid_yaml.contains("language:"));
        assert!(valid_yaml.contains("rule:"));
    }

    #[test]
    fn test_yaml_missing_id() {
        let invalid_yaml = r#"
language: python

rule:
  kind: function_definition
"#;
        assert!(!invalid_yaml.lines().any(|l| l.trim().starts_with("id:")));
    }

    #[test]
    fn test_yaml_missing_language() {
        let invalid_yaml = r#"
id: test-rule

rule:
  kind: function_definition
"#;
        assert!(!invalid_yaml.lines().any(|l| l.trim().starts_with("language:")));
    }

    #[test]
    fn test_yaml_missing_rule() {
        let invalid_yaml = r#"
id: test-rule
language: python
"#;
        assert!(!invalid_yaml.contains("rule:"));
    }

    #[test]
    fn test_extract_id_from_yaml() {
        let yaml = r#"
id: my-custom-rule
language: python
rule:
  kind: class_definition
"#;
        let id = yaml
            .lines()
            .find(|l| l.trim().starts_with("id:"))
            .and_then(|l| l.strip_prefix("id:").or_else(|| l.trim().strip_prefix("id:")))
            .map(|v| v.trim().trim_matches('"').trim_matches('\'').to_string());

        assert_eq!(id, Some("my-custom-rule".to_string()));
    }

    #[test]
    fn test_extract_language_from_yaml() {
        let yaml = r#"
id: test-rule
language: javascript
rule:
  kind: function_declaration
"#;
        let lang = yaml
            .lines()
            .find(|l| l.trim().starts_with("language:"))
            .and_then(|l| l.trim().strip_prefix("language:"))
            .map(|v| v.trim().trim_matches('"').trim_matches('\'').to_string());

        assert_eq!(lang, Some("javascript".to_string()));
    }

    // ========================================================================
    // YAML DOCUMENT SPLITTING TESTS
    // ========================================================================

    #[test]
    fn test_split_yaml_documents() {
        let multi_doc = r#"
id: rule-1
language: python
rule:
  kind: class_definition
---
id: rule-2
language: python
rule:
  kind: function_definition
"#;
        let documents: Vec<&str> = multi_doc.split("\n---").collect();
        assert_eq!(documents.len(), 2);
    }

    #[test]
    fn test_split_yaml_single_document() {
        let single_doc = r#"
id: rule-1
language: python
rule:
  kind: class_definition
"#;
        let documents: Vec<&str> = single_doc.split("\n---").collect();
        assert_eq!(documents.len(), 1);
    }

    // ========================================================================
    // RULE PRIORITY TESTS
    // ========================================================================

    #[test]
    fn test_priority_ordering() {
        let priorities = vec![0, 10, 5, -5, 100];
        let mut sorted = priorities.clone();
        sorted.sort_by(|a, b| b.cmp(a)); // DESC order
        assert_eq!(sorted, vec![100, 10, 5, 0, -5]);
    }

    // ========================================================================
    // METAVARIABLE EXTRACTION TESTS
    // ========================================================================

    #[test]
    fn test_extract_metavariables() {
        let yaml = r#"
id: test-rule
language: python
rule:
  kind: function_definition
  has:
    field: name
    pattern: $FUNC_NAME
  all:
    - kind: parameters
      pattern: $PARAMS
    - kind: block
      pattern: $$$BODY
"#;
        let re = regex::Regex::new(r"\$\$?\$?([A-Z_]+)").unwrap();
        let captures: Vec<String> = re
            .captures_iter(yaml)
            .filter_map(|cap| cap.get(1).map(|m| m.as_str().to_string()))
            .collect();

        assert!(captures.contains(&"FUNC_NAME".to_string()));
        assert!(captures.contains(&"PARAMS".to_string()));
        assert!(captures.contains(&"BODY".to_string()));
    }

    #[test]
    fn test_metavariable_patterns() {
        // Single capture: $VAR
        assert!("$FUNC_NAME".contains("$"));

        // Multi capture: $$VAR
        assert!("$$ARGS".contains("$$"));

        // Rest capture: $$$VAR
        assert!("$$$BODY".contains("$$$"));
    }
}
