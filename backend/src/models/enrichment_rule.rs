//! Enrichment Rule models (P9-016)
//!
//! Rules for selecting enrichment templates based on path patterns and node types.
//! Uses git-ignore style pattern matching for flexible file targeting.

use serde::{Deserialize, Serialize};
use sqlx::FromRow;

// ============================================================================
// RULE TYPE ENUMS
// ============================================================================

/// Rule type - determines what conditions the rule matches on
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "ENUM", rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum RuleType {
    /// Match only on file path pattern
    Path,
    /// Match only on node type
    NodeType,
    /// Match on both path pattern AND node type
    Combined,
}

impl std::fmt::Display for RuleType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RuleType::Path => write!(f, "path"),
            RuleType::NodeType => write!(f, "node_type"),
            RuleType::Combined => write!(f, "combined"),
        }
    }
}

impl std::str::FromStr for RuleType {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "path" => Ok(RuleType::Path),
            "node_type" => Ok(RuleType::NodeType),
            "combined" => Ok(RuleType::Combined),
            _ => Err(format!("Invalid rule type: {}", s)),
        }
    }
}

/// Action type - what to do when the rule matches
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "ENUM", rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum ActionType {
    /// Use the specified enrichment template
    UseTemplate,
    /// Skip enrichment entirely for matched entities
    Skip,
}

impl std::fmt::Display for ActionType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ActionType::UseTemplate => write!(f, "use_template"),
            ActionType::Skip => write!(f, "skip"),
        }
    }
}

impl std::str::FromStr for ActionType {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "use_template" => Ok(ActionType::UseTemplate),
            "skip" => Ok(ActionType::Skip),
            _ => Err(format!("Invalid action type: {}", s)),
        }
    }
}

// ============================================================================
// DATABASE ROW MODEL
// ============================================================================

/// Database row for enrichment_rules table
#[derive(Debug, Clone, FromRow)]
pub struct EnrichmentRuleRow {
    pub id: String,
    pub project_id: String,
    pub rule_name: String,
    pub description: Option<String>,
    pub rule_type: String,
    pub path_pattern: Option<String>,
    pub node_type: Option<String>,
    /// P9-040: Node classifications to match (JSON array, e.g., ["Entity", "DTO"])
    pub node_classifications: Option<String>,
    /// Regex pattern for entity name (e.g., ".*Controller$") - case-sensitive
    pub name_pattern: Option<String>,
    /// Parent class the entity must extend
    pub extends_class: Option<String>,
    /// Interface the entity must implement
    pub implements_interface: Option<String>,
    pub action_type: String,
    pub template_id: Option<String>,
    pub priority: i32,
    pub is_active: bool,
    pub created_at: i64,
    pub updated_at: i64,
}

// ============================================================================
// API RESPONSE MODELS
// ============================================================================

/// Enrichment rule response (API format)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnrichmentRuleResponse {
    pub id: String,
    pub project_id: String,
    pub rule_name: String,
    pub description: Option<String>,
    pub rule_type: RuleType,
    pub path_pattern: Option<String>,
    pub node_type: Option<String>,
    /// P9-040: Node classifications to match (e.g., ["Entity", "DTO"])
    #[serde(skip_serializing_if = "Option::is_none")]
    pub node_classifications: Option<Vec<String>>,
    /// Regex pattern for entity name (e.g., ".*Controller$") - case-sensitive
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name_pattern: Option<String>,
    /// Parent class the entity must extend
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extends_class: Option<String>,
    /// Interface the entity must implement
    #[serde(skip_serializing_if = "Option::is_none")]
    pub implements_interface: Option<String>,
    pub action_type: ActionType,
    pub template_id: Option<String>,
    pub template_name: Option<String>,  // Populated from join
    pub priority: i32,
    pub is_active: bool,
    pub created_at: i64,
    pub updated_at: i64,
}

impl TryFrom<EnrichmentRuleRow> for EnrichmentRuleResponse {
    type Error = String;

    fn try_from(row: EnrichmentRuleRow) -> Result<Self, Self::Error> {
        let rule_type: RuleType = row.rule_type.parse()?;
        let action_type: ActionType = row.action_type.parse()?;

        // Parse node_classifications from JSON string
        let node_classifications: Option<Vec<String>> = row.node_classifications
            .as_ref()
            .and_then(|s| serde_json::from_str(s).ok());

        Ok(EnrichmentRuleResponse {
            id: row.id,
            project_id: row.project_id,
            rule_name: row.rule_name,
            description: row.description,
            rule_type,
            path_pattern: row.path_pattern,
            node_type: row.node_type,
            node_classifications,
            name_pattern: row.name_pattern,
            extends_class: row.extends_class,
            implements_interface: row.implements_interface,
            action_type,
            template_id: row.template_id,
            template_name: None,  // Set by service when joining
            priority: row.priority,
            is_active: row.is_active,
            created_at: row.created_at,
            updated_at: row.updated_at,
        })
    }
}

/// Simplified rule info for listing
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnrichmentRuleInfo {
    pub id: String,
    pub rule_name: String,
    pub rule_type: RuleType,
    pub path_pattern: Option<String>,
    pub node_type: Option<String>,
    /// P9-040: Node classifications to match (e.g., ["Entity", "DTO"])
    #[serde(skip_serializing_if = "Option::is_none")]
    pub node_classifications: Option<Vec<String>>,
    /// Regex pattern for entity name (e.g., ".*Controller$") - case-sensitive
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name_pattern: Option<String>,
    /// Parent class the entity must extend
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extends_class: Option<String>,
    /// Interface the entity must implement
    #[serde(skip_serializing_if = "Option::is_none")]
    pub implements_interface: Option<String>,
    pub action_type: ActionType,
    pub priority: i32,
    pub is_active: bool,
}

impl TryFrom<EnrichmentRuleRow> for EnrichmentRuleInfo {
    type Error = String;

    fn try_from(row: EnrichmentRuleRow) -> Result<Self, Self::Error> {
        let rule_type: RuleType = row.rule_type.parse()?;
        let action_type: ActionType = row.action_type.parse()?;

        // Parse node_classifications from JSON string
        let node_classifications: Option<Vec<String>> = row.node_classifications
            .as_ref()
            .and_then(|s| serde_json::from_str(s).ok());

        Ok(EnrichmentRuleInfo {
            id: row.id,
            rule_name: row.rule_name,
            rule_type,
            path_pattern: row.path_pattern,
            node_type: row.node_type,
            node_classifications,
            name_pattern: row.name_pattern,
            extends_class: row.extends_class,
            implements_interface: row.implements_interface,
            action_type,
            priority: row.priority,
            is_active: row.is_active,
        })
    }
}

// ============================================================================
// API REQUEST MODELS
// ============================================================================

/// Request to create an enrichment rule
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateEnrichmentRuleRequest {
    /// Rule name for identification
    pub rule_name: String,
    /// Description of what this rule does
    pub description: Option<String>,
    /// Type of matching (path, node_type, or combined)
    #[serde(default = "default_combined")]
    pub rule_type: RuleType,
    /// Git-ignore style path pattern (e.g., "src/services/**/*.ts", "*.test.ts")
    pub path_pattern: Option<String>,
    /// Node type to match (e.g., "Function", "Class", "Method")
    pub node_type: Option<String>,
    /// P9-040: Node classifications to match (e.g., ["Entity", "DTO"])
    pub node_classifications: Option<Vec<String>>,
    /// Regex pattern for entity name (e.g., ".*Controller$") - case-sensitive
    pub name_pattern: Option<String>,
    /// Parent class the entity must extend
    pub extends_class: Option<String>,
    /// Interface the entity must implement
    pub implements_interface: Option<String>,
    /// Action to take when matched
    #[serde(default = "default_use_template")]
    pub action_type: ActionType,
    /// Template ID to use (required if action_type is use_template)
    pub template_id: Option<String>,
    /// Priority (higher = evaluated first)
    #[serde(default)]
    pub priority: i32,
    /// Is this rule active?
    #[serde(default = "default_true")]
    pub is_active: bool,
}

fn default_combined() -> RuleType {
    RuleType::Combined
}

fn default_use_template() -> ActionType {
    ActionType::UseTemplate
}

fn default_true() -> bool {
    true
}

/// Request to update an enrichment rule
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateEnrichmentRuleRequest {
    pub rule_name: Option<String>,
    pub description: Option<String>,
    pub rule_type: Option<RuleType>,
    pub path_pattern: Option<String>,
    pub node_type: Option<String>,
    /// P9-040: Node classifications to match (e.g., ["Entity", "DTO"])
    pub node_classifications: Option<Vec<String>>,
    /// Regex pattern for entity name (e.g., ".*Controller$") - case-sensitive
    pub name_pattern: Option<String>,
    /// Parent class the entity must extend
    pub extends_class: Option<String>,
    /// Interface the entity must implement
    pub implements_interface: Option<String>,
    pub action_type: Option<ActionType>,
    pub template_id: Option<String>,
    pub priority: Option<i32>,
    pub is_active: Option<bool>,
}

/// Request to import rules from text (bulk)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportRulesFromTextRequest {
    /// Rules in text format (one rule per line)
    /// Format: pattern -> action (template_name)
    /// Examples:
    ///   src/services/**/*.ts -> use:ServiceMethodTemplate
    ///   *.test.ts -> skip
    ///   Class:src/models/** -> use:EntityTemplate
    pub text: String,
}

/// Result of bulk import
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportRulesResult {
    pub created_count: usize,
    pub failed_count: usize,
    pub errors: Vec<ImportRuleError>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportRuleError {
    pub line: usize,
    pub content: String,
    pub message: String,
}

/// Query parameters for listing rules
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ListRulesQuery {
    /// Filter by rule type
    pub rule_type: Option<RuleType>,
    /// Filter by active status
    pub is_active: Option<bool>,
    /// Filter by node type
    pub node_type: Option<String>,
    /// P9-040: Filter by node classifications
    pub node_classifications: Option<Vec<String>>,
}

// ============================================================================
// RULE MATCHING
// ============================================================================

/// Result of matching an entity against rules
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuleMatchResult {
    /// The matched rule (if any)
    pub matched_rule: Option<EnrichmentRuleResponse>,
    /// Template to use (None = use default, Some(id) = use specific template)
    pub template_id: Option<String>,
    /// Should enrichment be skipped?
    pub should_skip: bool,
}

impl Default for RuleMatchResult {
    fn default() -> Self {
        RuleMatchResult {
            matched_rule: None,
            template_id: None,
            should_skip: false,
        }
    }
}

/// Request to preview which files/entities match a pattern
///
/// ## Schema V2 Migration
/// Accepts both `node_type` (legacy) and `definition_type` (V2) parameters.
/// If both are provided, `definition_type` takes precedence.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PreviewMatchesRequest {
    /// Path pattern to test
    pub path_pattern: Option<String>,
    /// Legacy node type filter (V1) - kept for backward compatibility
    /// @deprecated Use definition_type
    pub node_type: Option<String>,
    /// V2 semantic type filter
    /// Values: Class, Interface, Enum, Function, Method, Constructor, etc.
    #[serde(alias = "node_type")]
    pub definition_type: Option<String>,
    /// Maximum number of results to return
    #[serde(default = "default_limit")]
    pub limit: usize,
}

impl PreviewMatchesRequest {
    /// Get the effective type filter (prefers definition_type over node_type)
    pub fn get_type_filter(&self) -> Option<&String> {
        self.definition_type.as_ref().or(self.node_type.as_ref())
    }
}

fn default_limit() -> usize {
    100
}

/// Result of preview matches
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PreviewMatchesResponse {
    /// Number of files/entities that match
    pub total_matches: usize,
    /// Sample of matching file paths
    pub sample_paths: Vec<String>,
    /// Sample of matching entities (qualified names)
    pub sample_entities: Vec<MatchedEntity>,
}

/// Matched entity with both legacy and V2 schema support
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatchedEntity {
    pub qualified_name: String,
    /// Legacy node type (V1) - kept for backward compatibility
    /// @deprecated Use definition_type
    pub node_type: String,
    /// V2 semantic type for code definitions
    pub definition_type: String,
    pub file_path: String,
}

/// AI rule suggestion request (P9-022)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SuggestRulesRequest {
    /// Optional: Focus on specific file patterns
    pub focus_patterns: Option<Vec<String>>,
    /// Optional: Maximum number of suggestions
    #[serde(default = "default_suggestion_limit")]
    pub max_suggestions: usize,
}

fn default_suggestion_limit() -> usize {
    5
}

/// AI-suggested enrichment rule (P9-022)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SuggestedRule {
    /// Suggested rule name
    pub rule_name: String,
    /// Suggested description
    pub description: String,
    /// Suggested rule type
    pub rule_type: RuleType,
    /// Suggested path pattern
    pub path_pattern: Option<String>,
    /// Suggested node type filter
    pub node_type: Option<String>,
    /// P9-040: Suggested node classifications filter
    #[serde(skip_serializing_if = "Option::is_none")]
    pub node_classifications: Option<Vec<String>>,
    /// Regex pattern for entity name (e.g., ".*Controller$") - case-sensitive
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name_pattern: Option<String>,
    /// Parent class the entity must extend
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extends_class: Option<String>,
    /// Interface the entity must implement
    #[serde(skip_serializing_if = "Option::is_none")]
    pub implements_interface: Option<String>,
    /// Suggested action
    pub action_type: ActionType,
    /// Reasoning for the suggestion
    pub reasoning: String,
    /// Estimated match count
    pub estimated_matches: usize,
    /// Sample matching files
    pub sample_files: Vec<String>,
}

/// Response for AI rule suggestions (P9-022)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SuggestRulesResponse {
    /// List of suggested rules
    pub suggestions: Vec<SuggestedRule>,
    /// Project analysis summary
    pub project_summary: ProjectRuleSummary,
}

/// Summary of project structure for rule suggestions
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectRuleSummary {
    /// Total files in project
    pub total_files: usize,
    /// Files by extension
    pub files_by_extension: std::collections::HashMap<String, usize>,
    /// Node types found
    pub node_types: Vec<String>,
    /// Common directory patterns
    pub common_directories: Vec<String>,
}

// ============================================================================
// TESTS
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rule_type_from_str() {
        assert_eq!("path".parse::<RuleType>().unwrap(), RuleType::Path);
        assert_eq!("node_type".parse::<RuleType>().unwrap(), RuleType::NodeType);
        assert_eq!("combined".parse::<RuleType>().unwrap(), RuleType::Combined);
        assert_eq!("PATH".parse::<RuleType>().unwrap(), RuleType::Path);
    }

    #[test]
    fn test_rule_type_display() {
        assert_eq!(format!("{}", RuleType::Path), "path");
        assert_eq!(format!("{}", RuleType::NodeType), "node_type");
        assert_eq!(format!("{}", RuleType::Combined), "combined");
    }

    #[test]
    fn test_action_type_from_str() {
        assert_eq!("use_template".parse::<ActionType>().unwrap(), ActionType::UseTemplate);
        assert_eq!("skip".parse::<ActionType>().unwrap(), ActionType::Skip);
        assert_eq!("USE_TEMPLATE".parse::<ActionType>().unwrap(), ActionType::UseTemplate);
    }

    #[test]
    fn test_action_type_display() {
        assert_eq!(format!("{}", ActionType::UseTemplate), "use_template");
        assert_eq!(format!("{}", ActionType::Skip), "skip");
    }

    #[test]
    fn test_create_request_defaults() {
        let json = r#"{
            "rule_name": "Skip tests",
            "path_pattern": "**/*.test.ts"
        }"#;

        let req: CreateEnrichmentRuleRequest = serde_json::from_str(json).unwrap();
        assert_eq!(req.rule_type, RuleType::Combined);
        assert_eq!(req.action_type, ActionType::UseTemplate);
        assert!(req.is_active);
        assert_eq!(req.priority, 0);
    }

    #[test]
    fn test_create_request_full() {
        let json = r#"{
            "rule_name": "Service enrichment",
            "description": "Use service template for service files",
            "rule_type": "combined",
            "path_pattern": "src/services/**/*.ts",
            "node_type": "Function",
            "action_type": "use_template",
            "template_id": "template-123",
            "priority": 10,
            "is_active": true
        }"#;

        let req: CreateEnrichmentRuleRequest = serde_json::from_str(json).unwrap();
        assert_eq!(req.rule_name, "Service enrichment");
        assert_eq!(req.rule_type, RuleType::Combined);
        assert_eq!(req.path_pattern, Some("src/services/**/*.ts".to_string()));
        assert_eq!(req.node_type, Some("Function".to_string()));
        assert_eq!(req.action_type, ActionType::UseTemplate);
        assert_eq!(req.priority, 10);
    }

    #[test]
    fn test_rule_match_result_default() {
        let result = RuleMatchResult::default();
        assert!(result.matched_rule.is_none());
        assert!(result.template_id.is_none());
        assert!(!result.should_skip);
    }

    #[test]
    fn test_preview_request_defaults() {
        let json = r#"{
            "path_pattern": "**/*.ts"
        }"#;

        let req: PreviewMatchesRequest = serde_json::from_str(json).unwrap();
        assert_eq!(req.limit, 100);
    }
}
