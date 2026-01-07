//! Error types for the YAML Rules system.
//!
//! This module provides structured error handling for all operations
//! in the rules system, including YAML parsing, rule validation, and execution.

use std::fmt;
use std::path::PathBuf;
use thiserror::Error;

/// Errors that can occur when working with YAML rules.
#[derive(Debug, Error)]
pub enum RuleError {
    /// Invalid YAML syntax in a rule file.
    #[error("Invalid YAML syntax: {0}")]
    InvalidYaml(String),

    /// The specified language is not supported by ast-grep.
    #[error("Unsupported language: {0}")]
    UnsupportedLanguage(String),

    /// The rule structure is invalid (missing required fields, etc.).
    #[error("Invalid rule structure: {0}")]
    InvalidStructure(String),

    /// A rule with this ID already exists.
    #[error("Duplicate rule ID: {0}")]
    DuplicateRuleId(String),

    /// The rule file was not found.
    #[error("Rule file not found: {0}")]
    FileNotFound(PathBuf),

    /// IO error when reading/writing rule files.
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    /// Error parsing source code with the rule.
    #[error("Parse error: {0}")]
    ParseError(String),

    /// Error executing rules against AST.
    #[error("Execution error: {0}")]
    ExecutionError(String),

    /// Rule compilation failed.
    #[error("Rule compilation failed: {0}")]
    CompilationError(String),

    /// Invalid metavariable reference in rule.
    #[error("Invalid metavariable: {0}")]
    InvalidMetavariable(String),
}

impl RuleError {
    /// Create an InvalidYaml error.
    pub fn invalid_yaml(msg: impl Into<String>) -> Self {
        Self::InvalidYaml(msg.into())
    }

    /// Create an UnsupportedLanguage error.
    pub fn unsupported_language(lang: impl Into<String>) -> Self {
        Self::UnsupportedLanguage(lang.into())
    }

    /// Create an InvalidStructure error.
    pub fn invalid_structure(msg: impl Into<String>) -> Self {
        Self::InvalidStructure(msg.into())
    }

    /// Create a DuplicateRuleId error.
    pub fn duplicate_rule_id(id: impl Into<String>) -> Self {
        Self::DuplicateRuleId(id.into())
    }

    /// Create a FileNotFound error.
    pub fn file_not_found(path: impl Into<PathBuf>) -> Self {
        Self::FileNotFound(path.into())
    }

    /// Create a ParseError.
    pub fn parse_error(msg: impl Into<String>) -> Self {
        Self::ParseError(msg.into())
    }

    /// Create an ExecutionError.
    pub fn execution_error(msg: impl Into<String>) -> Self {
        Self::ExecutionError(msg.into())
    }

    /// Create a CompilationError.
    pub fn compilation_error(msg: impl Into<String>) -> Self {
        Self::CompilationError(msg.into())
    }

    /// Check if this is a recoverable error.
    pub fn is_recoverable(&self) -> bool {
        matches!(
            self,
            Self::FileNotFound(_) | Self::UnsupportedLanguage(_)
        )
    }
}

/// Detailed validation error for a specific rule.
#[derive(Debug, Clone)]
pub struct RuleValidationError {
    /// ID of the rule that failed validation.
    pub rule_id: String,
    /// Field or aspect that failed validation.
    pub field: String,
    /// Human-readable error message.
    pub message: String,
    /// Line number in the YAML file (if available).
    pub line: Option<usize>,
    /// Column number in the YAML file (if available).
    pub column: Option<usize>,
}

impl RuleValidationError {
    /// Create a new validation error.
    pub fn new(
        rule_id: impl Into<String>,
        field: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            rule_id: rule_id.into(),
            field: field.into(),
            message: message.into(),
            line: None,
            column: None,
        }
    }

    /// Create a validation error with location information.
    pub fn with_location(
        rule_id: impl Into<String>,
        field: impl Into<String>,
        message: impl Into<String>,
        line: usize,
        column: usize,
    ) -> Self {
        Self {
            rule_id: rule_id.into(),
            field: field.into(),
            message: message.into(),
            line: Some(line),
            column: Some(column),
        }
    }

    /// Add location information to an existing error.
    pub fn at_location(mut self, line: usize, column: usize) -> Self {
        self.line = Some(line);
        self.column = Some(column);
        self
    }
}

impl fmt::Display for RuleValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Rule '{}' validation error in '{}': {}",
            self.rule_id, self.field, self.message
        )?;
        if let (Some(line), Some(col)) = (self.line, self.column) {
            write!(f, " at line {}, column {}", line, col)?;
        }
        Ok(())
    }
}

impl std::error::Error for RuleValidationError {}

/// Result type for rule operations.
pub type RuleResult<T> = Result<T, RuleError>;

/// Collection of validation errors from validating multiple rules.
#[derive(Debug, Default)]
pub struct ValidationErrors {
    errors: Vec<RuleValidationError>,
}

impl ValidationErrors {
    /// Create a new empty error collection.
    pub fn new() -> Self {
        Self { errors: Vec::new() }
    }

    /// Add an error to the collection.
    pub fn add(&mut self, error: RuleValidationError) {
        self.errors.push(error);
    }

    /// Check if there are any errors.
    pub fn is_empty(&self) -> bool {
        self.errors.is_empty()
    }

    /// Get the number of errors.
    pub fn len(&self) -> usize {
        self.errors.len()
    }

    /// Get all errors.
    pub fn errors(&self) -> &[RuleValidationError] {
        &self.errors
    }

    /// Convert to a RuleError if there are any errors.
    pub fn into_result(self) -> RuleResult<()> {
        if self.is_empty() {
            Ok(())
        } else {
            let msg = self
                .errors
                .iter()
                .map(|e| e.to_string())
                .collect::<Vec<_>>()
                .join("; ");
            Err(RuleError::invalid_structure(msg))
        }
    }

    /// Get errors for a specific rule.
    pub fn errors_for_rule(&self, rule_id: &str) -> Vec<&RuleValidationError> {
        self.errors
            .iter()
            .filter(|e| e.rule_id == rule_id)
            .collect()
    }
}

impl IntoIterator for ValidationErrors {
    type Item = RuleValidationError;
    type IntoIter = std::vec::IntoIter<RuleValidationError>;

    fn into_iter(self) -> Self::IntoIter {
        self.errors.into_iter()
    }
}

impl<'a> IntoIterator for &'a ValidationErrors {
    type Item = &'a RuleValidationError;
    type IntoIter = std::slice::Iter<'a, RuleValidationError>;

    fn into_iter(self) -> Self::IntoIter {
        self.errors.iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rule_error_invalid_yaml() {
        let err = RuleError::invalid_yaml("missing colon");
        assert!(err.to_string().contains("Invalid YAML"));
        assert!(err.to_string().contains("missing colon"));
    }

    #[test]
    fn test_rule_error_unsupported_language() {
        let err = RuleError::unsupported_language("brainfuck");
        assert!(err.to_string().contains("Unsupported language"));
        assert!(err.to_string().contains("brainfuck"));
    }

    #[test]
    fn test_rule_error_duplicate_id() {
        let err = RuleError::duplicate_rule_id("my-rule");
        assert!(err.to_string().contains("Duplicate rule ID"));
        assert!(err.to_string().contains("my-rule"));
    }

    #[test]
    fn test_rule_error_io() {
        let io_err = std::io::Error::new(std::io::ErrorKind::NotFound, "file not found");
        let rule_err: RuleError = io_err.into();
        assert!(matches!(rule_err, RuleError::Io(_)));
    }

    #[test]
    fn test_rule_error_recoverable() {
        assert!(RuleError::file_not_found("/path").is_recoverable());
        assert!(RuleError::unsupported_language("x").is_recoverable());
        assert!(!RuleError::invalid_yaml("x").is_recoverable());
    }

    #[test]
    fn test_validation_error_basic() {
        let err = RuleValidationError::new("rule-1", "pattern", "invalid pattern syntax");
        assert_eq!(err.rule_id, "rule-1");
        assert_eq!(err.field, "pattern");
        assert!(err.message.contains("invalid pattern"));
        assert!(err.line.is_none());
    }

    #[test]
    fn test_validation_error_with_location() {
        let err = RuleValidationError::with_location("rule-1", "kind", "unknown node kind", 10, 5);
        assert_eq!(err.line, Some(10));
        assert_eq!(err.column, Some(5));
        assert!(err.to_string().contains("line 10"));
        assert!(err.to_string().contains("column 5"));
    }

    #[test]
    fn test_validation_error_at_location() {
        let err = RuleValidationError::new("rule-1", "field", "error").at_location(20, 15);
        assert_eq!(err.line, Some(20));
        assert_eq!(err.column, Some(15));
    }

    #[test]
    fn test_validation_errors_collection() {
        let mut errors = ValidationErrors::new();
        assert!(errors.is_empty());
        assert_eq!(errors.len(), 0);

        errors.add(RuleValidationError::new("rule-1", "field1", "error1"));
        errors.add(RuleValidationError::new("rule-1", "field2", "error2"));
        errors.add(RuleValidationError::new("rule-2", "field1", "error3"));

        assert!(!errors.is_empty());
        assert_eq!(errors.len(), 3);

        let rule1_errors = errors.errors_for_rule("rule-1");
        assert_eq!(rule1_errors.len(), 2);

        let rule2_errors = errors.errors_for_rule("rule-2");
        assert_eq!(rule2_errors.len(), 1);
    }

    #[test]
    fn test_validation_errors_into_result() {
        let empty = ValidationErrors::new();
        assert!(empty.into_result().is_ok());

        let mut with_errors = ValidationErrors::new();
        with_errors.add(RuleValidationError::new("rule-1", "field", "error"));
        assert!(with_errors.into_result().is_err());
    }

    #[test]
    fn test_validation_errors_iteration() {
        let mut errors = ValidationErrors::new();
        errors.add(RuleValidationError::new("rule-1", "f1", "e1"));
        errors.add(RuleValidationError::new("rule-2", "f2", "e2"));

        let count = errors.into_iter().count();
        assert_eq!(count, 2);
    }
}
