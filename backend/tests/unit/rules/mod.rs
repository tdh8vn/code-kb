//! Unit tests for YAML Rules system (ast-grep integration).
//!
//! This module contains tests for:
//! - Types: CaptureType, MetaVarNode, MatchInfo
//! - RuleLoader: Loading, parsing, and validating YAML rules
//! - RuleManager: Executing rules against source code
//! - RuleError: Error handling for rule operations
//! - ProjectRuleService: Project-specific rule management
//!
//! Tests follow TDD approach - written before implementation.

#[cfg(test)]
pub mod unit;

#[cfg(test)]
pub mod test_project_rule_service;
