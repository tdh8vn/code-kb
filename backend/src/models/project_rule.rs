//! Project Rule models for YAML ast-grep rules management
//!
//! Allows users to create, edit, and manage custom parsing rules per project.
//! Rules are stored in the database and loaded during parsing.

use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use std::collections::HashMap;

// ============================================================================
// DATABASE ROW MODEL
// ============================================================================

/// Database row for project_rules table
#[derive(Debug, Clone, FromRow)]
pub struct ProjectRuleRow {
    pub id: String,
    pub project_id: String,
    pub rule_name: String,
    pub rule_id: String,
    pub description: Option<String>,
    pub language: String,
    /// Glob pattern for matching files (e.g., **/*.py, src/**/*.ts)
    /// If provided, the rule applies only to files matching this pattern
    pub file_pattern: Option<String>,
    pub rule_type: String,
    pub yaml_content: String,
    pub is_enabled: bool,
    pub priority: i32,
    pub overrides_builtin: bool,
    pub created_by: Option<String>,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

// ============================================================================
// API RESPONSE MODELS
// ============================================================================

/// Project rule response (API format)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectRuleResponse {
    pub id: String,
    pub project_id: String,
    pub rule_name: String,
    pub rule_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub language: String,
    /// Glob pattern for matching files (e.g., **/*.py, src/**/*.ts)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_pattern: Option<String>,
    pub rule_type: String,
    pub yaml_content: String,
    pub is_enabled: bool,
    pub priority: i32,
    pub overrides_builtin: bool,
    pub created_at: String,
    pub updated_at: String,
}

impl From<ProjectRuleRow> for ProjectRuleResponse {
    fn from(row: ProjectRuleRow) -> Self {
        ProjectRuleResponse {
            id: row.id,
            project_id: row.project_id,
            rule_name: row.rule_name,
            rule_id: row.rule_id,
            description: row.description,
            language: row.language,
            file_pattern: row.file_pattern,
            rule_type: row.rule_type,
            yaml_content: row.yaml_content,
            is_enabled: row.is_enabled,
            priority: row.priority,
            overrides_builtin: row.overrides_builtin,
            created_at: row.created_at.to_rfc3339(),
            updated_at: row.updated_at.to_rfc3339(),
        }
    }
}

/// Rules grouped by language
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GroupedRulesResponse {
    pub languages: HashMap<String, LanguageRules>,
    pub total_count: usize,
}

/// Rules for a specific language grouped by type
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct LanguageRules {
    pub definitions: Vec<ProjectRuleResponse>,
    pub calls: Vec<ProjectRuleResponse>,
    pub imports: Vec<ProjectRuleResponse>,
    pub custom: Vec<ProjectRuleResponse>,
}

/// Information about a builtin rule (read-only)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuiltinRuleInfo {
    pub id: String,
    pub language: String,
    pub rule_type: String,
    pub yaml_content: String,
    pub capture_variables: Vec<String>,
}

// ============================================================================
// API REQUEST MODELS
// ============================================================================

/// Request to create a project rule
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateProjectRuleRequest {
    /// User-friendly name for the rule
    pub rule_name: String,
    /// Target language (python, javascript, java, etc.)
    /// Can be inferred from file_pattern if not provided
    #[serde(default)]
    pub language: String,
    /// Glob pattern for matching files (e.g., **/*.py, src/**/*.ts)
    /// If provided, the rule applies only to files matching this pattern
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_pattern: Option<String>,
    /// Rule type (definitions, calls, imports, or custom_*)
    pub rule_type: String,
    /// Full YAML content of the rule
    pub yaml_content: String,
    /// Optional description
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Whether the rule is enabled (default: true)
    #[serde(default = "default_true")]
    pub is_enabled: bool,
    /// Priority for rule ordering (default: 0)
    #[serde(default)]
    pub priority: i32,
    /// Whether this rule overrides builtin rules with the same ID
    #[serde(default)]
    pub overrides_builtin: bool,
}

fn default_true() -> bool {
    true
}

/// Request to update a project rule
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateProjectRuleRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rule_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub yaml_content: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Glob pattern for matching files (e.g., **/*.py, src/**/*.ts)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_pattern: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_enabled: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub priority: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub overrides_builtin: Option<bool>,
}

/// Request to test a rule against sample code
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestProjectRuleRequest {
    /// YAML content of the rule to test
    pub yaml_content: String,
    /// Target language
    pub language: String,
    /// Sample code to test against
    pub sample_code: String,
}

/// Response from testing a rule
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestProjectRuleResponse {
    pub success: bool,
    pub matches: Vec<RuleTestMatch>,
    pub match_count: usize,
    pub parse_time_ms: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

/// A single match result from rule testing
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuleTestMatch {
    pub line: usize,
    pub column: usize,
    pub end_line: usize,
    pub end_column: usize,
    pub matched_text: String,
    pub captures: HashMap<String, String>,
}

/// Query parameters for listing rules
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ListProjectRulesQuery {
    /// Filter by language
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    /// Filter by rule type
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rule_type: Option<String>,
    /// Filter by enabled status
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_enabled: Option<bool>,
}

/// Request to import rules from YAML content
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportProjectRulesRequest {
    /// YAML content containing one or more rules (separated by ---)
    pub yaml_content: String,
    /// Rule type for all imported rules
    pub rule_type: String,
}

/// Result of importing rules
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportProjectRulesResult {
    pub imported: usize,
    pub skipped: usize,
    pub errors: Vec<ProjectRuleImportError>,
}

/// Error during rule import
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectRuleImportError {
    pub rule_index: usize,
    pub rule_id: Option<String>,
    pub message: String,
}

/// Result of YAML validation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationResult {
    pub valid: bool,
    pub rule_id: Option<String>,
    pub language: Option<String>,
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
}

/// Request to toggle rule enabled status
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToggleProjectRuleRequest {
    pub is_enabled: bool,
}

// ============================================================================
// SUPPORTED LANGUAGES
// ============================================================================

/// List of supported languages for rules
pub const SUPPORTED_LANGUAGES: &[&str] = &[
    "python",
    "javascript",
    "typescript",
    "java",
    "kotlin",
    "rust",
    "go",
    "cpp",
    "c",
    "csharp",
    "ruby",
    "php",
    "swift",
    "scala",
    "bash",
    "html",
    "lua",
    "elixir",
    "haskell",
    "ocaml",
    "zig",
];

/// Check if a language is supported
pub fn is_supported_language(language: &str) -> bool {
    SUPPORTED_LANGUAGES.iter().any(|&l| l.eq_ignore_ascii_case(language))
}

/// Standard rule types
pub const STANDARD_RULE_TYPES: &[&str] = &["definitions", "calls", "imports"];

/// Check if a rule type is standard (not custom)
pub fn is_standard_rule_type(rule_type: &str) -> bool {
    STANDARD_RULE_TYPES.iter().any(|&t| t.eq_ignore_ascii_case(rule_type))
}

/// Infer language from file pattern extension
/// Examples:
/// - **/*.py -> python
/// - src/**/*.ts -> typescript
/// - *.java -> java
pub fn infer_language_from_pattern(pattern: &str) -> Option<String> {
    // Extract extension from pattern
    let ext = pattern
        .rsplit('.')
        .next()
        .map(|s| s.to_lowercase())?;

    match ext.as_str() {
        "py" => Some("python".to_string()),
        "js" => Some("javascript".to_string()),
        "ts" | "tsx" => Some("typescript".to_string()),
        "java" => Some("java".to_string()),
        "kt" | "kts" => Some("kotlin".to_string()),
        "rs" => Some("rust".to_string()),
        "go" => Some("go".to_string()),
        "cpp" | "cc" | "cxx" | "hpp" | "hxx" => Some("cpp".to_string()),
        "c" | "h" => Some("c".to_string()),
        "cs" => Some("csharp".to_string()),
        "rb" => Some("ruby".to_string()),
        "php" => Some("php".to_string()),
        "swift" => Some("swift".to_string()),
        "scala" | "sc" => Some("scala".to_string()),
        "sh" | "bash" => Some("bash".to_string()),
        "html" | "htm" => Some("html".to_string()),
        "lua" => Some("lua".to_string()),
        "ex" | "exs" => Some("elixir".to_string()),
        "hs" | "lhs" => Some("haskell".to_string()),
        "ml" | "mli" => Some("ocaml".to_string()),
        "zig" => Some("zig".to_string()),
        _ => None,
    }
}

/// Common file patterns for each language
pub const LANGUAGE_PATTERNS: &[(&str, &str)] = &[
    ("python", "**/*.py"),
    ("javascript", "**/*.js"),
    ("typescript", "**/*.{ts,tsx}"),
    ("java", "**/*.java"),
    ("kotlin", "**/*.{kt,kts}"),
    ("rust", "**/*.rs"),
    ("go", "**/*.go"),
    ("cpp", "**/*.{cpp,cc,cxx,hpp,hxx}"),
    ("c", "**/*.{c,h}"),
    ("csharp", "**/*.cs"),
    ("ruby", "**/*.rb"),
    ("php", "**/*.php"),
    ("swift", "**/*.swift"),
    ("scala", "**/*.{scala,sc}"),
    ("bash", "**/*.{sh,bash}"),
    ("html", "**/*.{html,htm}"),
    ("lua", "**/*.lua"),
    ("elixir", "**/*.{ex,exs}"),
    ("haskell", "**/*.{hs,lhs}"),
    ("ocaml", "**/*.{ml,mli}"),
    ("zig", "**/*.zig"),
];

// ============================================================================
// TESTS
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_supported_language() {
        assert!(is_supported_language("python"));
        assert!(is_supported_language("Python"));
        assert!(is_supported_language("PYTHON"));
        assert!(is_supported_language("javascript"));
        assert!(!is_supported_language("unknown"));
    }

    #[test]
    fn test_is_standard_rule_type() {
        assert!(is_standard_rule_type("definitions"));
        assert!(is_standard_rule_type("calls"));
        assert!(is_standard_rule_type("imports"));
        assert!(!is_standard_rule_type("custom_something"));
    }

    #[test]
    fn test_create_request_defaults() {
        let json = r#"{
            "rule_name": "Test Rule",
            "language": "python",
            "rule_type": "definitions",
            "yaml_content": "id: test\nlanguage: python\nrule:\n  kind: function_definition"
        }"#;

        let req: CreateProjectRuleRequest = serde_json::from_str(json).unwrap();
        assert!(req.is_enabled);
        assert_eq!(req.priority, 0);
        assert!(!req.overrides_builtin);
    }

    #[test]
    fn test_language_rules_default() {
        let rules = LanguageRules::default();
        assert!(rules.definitions.is_empty());
        assert!(rules.calls.is_empty());
        assert!(rules.imports.is_empty());
        assert!(rules.custom.is_empty());
    }
}
