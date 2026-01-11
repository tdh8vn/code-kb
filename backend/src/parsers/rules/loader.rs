//! Rule loading and management for the YAML Rules system.
//!
//! This module provides functionality for loading ast-grep rules from YAML files,
//! validating them, and merging rules from different sources (builtin, user, project).

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use log::{debug, warn};

use crate::parsers::Language;
use crate::models::ProjectRuleRow;
use super::errors::{RuleError, RuleResult, RuleValidationError, ValidationErrors};

/// Configuration for rule loading behavior.
#[derive(Debug, Clone)]
pub struct RuleLoaderConfig {
    /// Path to built-in rules directory.
    pub builtin_rules_dir: PathBuf,
    /// Path to user's global rules directory (e.g., ~/.code-kb/rules/).
    pub user_rules_dir: Option<PathBuf>,
    /// Whether to validate rules after loading.
    pub validate_on_load: bool,
    /// Whether user rules can override built-in rules with the same ID.
    pub allow_override: bool,
}

impl Default for RuleLoaderConfig {
    fn default() -> Self {
        Self {
            builtin_rules_dir: PathBuf::from("rules"),
            user_rules_dir: None,
            validate_on_load: true,
            allow_override: true,
        }
    }
}

/// A loaded rule with its metadata.
#[derive(Debug, Clone)]
pub struct LoadedRule {
    /// Unique identifier for this rule.
    pub id: String,
    /// Target language for this rule.
    pub language: String,
    /// Original YAML content of the rule.
    pub yaml_content: String,
    /// Source of the rule (builtin, user, project).
    pub source: RuleSource,
    /// Whether this rule is enabled.
    pub enabled: bool,
}

/// Source of a rule.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RuleSource {
    /// Built-in rule shipped with the application.
    Builtin,
    /// User-defined global rule.
    User,
    /// Project-specific rule.
    Project(String),
}

impl LoadedRule {
    /// Create a new loaded rule.
    pub fn new(id: String, language: String, yaml_content: String, source: RuleSource) -> Self {
        Self {
            id,
            language,
            yaml_content,
            source,
            enabled: true,
        }
    }

    /// Check if this is a builtin rule.
    pub fn is_builtin(&self) -> bool {
        matches!(self.source, RuleSource::Builtin)
    }

    /// Check if this is a user rule.
    pub fn is_user(&self) -> bool {
        matches!(self.source, RuleSource::User)
    }

    /// Check if this is a project rule.
    pub fn is_project(&self) -> bool {
        matches!(self.source, RuleSource::Project(_))
    }
}

/// Loader for YAML rules from various sources.
pub struct RuleLoader {
    config: RuleLoaderConfig,
    /// Cache of loaded rules by language.
    cache: HashMap<Language, Vec<LoadedRule>>,
}

impl RuleLoader {
    /// Create a new rule loader with default configuration.
    pub fn new() -> Self {
        Self::with_config(RuleLoaderConfig::default())
    }

    /// Create a rule loader with custom configuration.
    pub fn with_config(config: RuleLoaderConfig) -> Self {
        Self {
            config,
            cache: HashMap::new(),
        }
    }

    /// Create a rule loader with a specific rules directory.
    pub fn with_rules_dir(rules_dir: impl Into<PathBuf>) -> Self {
        let mut config = RuleLoaderConfig::default();
        config.builtin_rules_dir = rules_dir.into();
        Self::with_config(config)
    }

    /// Load built-in rules for a specific language.
    pub fn load_builtin_rules(&mut self, language: Language) -> RuleResult<Vec<LoadedRule>> {
        let lang_name = language_to_string(language);
        let rules_dir = self.config.builtin_rules_dir.join(&lang_name);

        if !rules_dir.exists() {
            debug!("No builtin rules directory for {}: {:?}", lang_name, rules_dir);
            return Ok(Vec::new());
        }

        self.load_rules_from_directory(&rules_dir, language, RuleSource::Builtin)
    }

    /// Load rules from a YAML string.
    pub fn load_from_yaml(
        &self,
        yaml: &str,
        language: Language,
        source: RuleSource,
    ) -> RuleResult<Vec<LoadedRule>> {
        let lang_name = language_to_string(language);

        // Split YAML by document separator
        let documents: Vec<&str> = yaml.split("\n---").collect();
        let mut rules = Vec::new();

        for (idx, doc) in documents.iter().enumerate() {
            let doc = doc.trim();
            if doc.is_empty() || doc.starts_with('#') {
                continue;
            }

            // Parse the YAML to extract rule ID and language
            match self.parse_rule_metadata(doc) {
                Ok((id, rule_lang)) => {
                    // Filter by requested language
                    if rule_lang.eq_ignore_ascii_case(&lang_name) {
                        rules.push(LoadedRule::new(
                            id,
                            rule_lang,
                            doc.to_string(),
                            source.clone(),
                        ));
                    }
                }
                Err(e) => {
                    warn!("Failed to parse rule document {}: {}", idx, e);
                    if !doc.contains("id:") {
                        // Skip documents without ID (might be comments or metadata)
                        continue;
                    }
                    return Err(e);
                }
            }
        }

        if self.config.validate_on_load && !rules.is_empty() {
            self.validate_rules(&rules)?;
        }

        Ok(rules)
    }

    /// Load rules from a file.
    pub fn load_from_file(
        &self,
        path: &Path,
        language: Language,
        source: RuleSource,
    ) -> RuleResult<Vec<LoadedRule>> {
        if !path.exists() {
            return Err(RuleError::file_not_found(path));
        }

        let content = std::fs::read_to_string(path)?;
        self.load_from_yaml(&content, language, source)
    }

    /// Load rules from a directory (all .yaml files).
    pub fn load_rules_from_directory(
        &self,
        dir: &Path,
        language: Language,
        source: RuleSource,
    ) -> RuleResult<Vec<LoadedRule>> {
        if !dir.exists() {
            return Ok(Vec::new());
        }

        let mut all_rules = Vec::new();

        for entry in std::fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();

            if path.extension().map_or(false, |ext| ext == "yaml" || ext == "yml") {
                match self.load_from_file(&path, language, source.clone()) {
                    Ok(rules) => all_rules.extend(rules),
                    Err(e) => {
                        warn!("Failed to load rules from {:?}: {}", path, e);
                    }
                }
            }
        }

        Ok(all_rules)
    }

    /// Load user rules for a language.
    pub fn load_user_rules(&self, language: Language) -> RuleResult<Vec<LoadedRule>> {
        let Some(ref user_dir) = self.config.user_rules_dir else {
            return Ok(Vec::new());
        };

        let lang_name = language_to_string(language);
        let rules_dir = user_dir.join(&lang_name);

        self.load_rules_from_directory(&rules_dir, language, RuleSource::User)
    }

    /// Load project-specific rules.
    pub fn load_project_rules(
        &self,
        project_id: &str,
        project_rules_dir: &Path,
        language: Language,
    ) -> RuleResult<Vec<LoadedRule>> {
        let source = RuleSource::Project(project_id.to_string());
        self.load_rules_from_directory(project_rules_dir, language, source)
    }

    /// Load project rules from database records.
    ///
    /// This method converts ProjectRuleRow records (from the database) into LoadedRule
    /// objects that can be merged with builtin and user rules.
    pub fn load_project_rules_from_db(
        &self,
        project_id: &str,
        rules: Vec<ProjectRuleRow>,
        language: Language,
    ) -> RuleResult<Vec<LoadedRule>> {
        let lang_name = language_to_string(language);
        let source = RuleSource::Project(project_id.to_string());

        let loaded_rules: Vec<LoadedRule> = rules
            .into_iter()
            .filter(|r| r.is_enabled && r.language.eq_ignore_ascii_case(&lang_name))
            .map(|r| LoadedRule {
                id: r.rule_id,
                language: r.language,
                yaml_content: r.yaml_content,
                source: source.clone(),
                enabled: r.is_enabled,
            })
            .collect();

        if self.config.validate_on_load && !loaded_rules.is_empty() {
            self.validate_rules(&loaded_rules)?;
        }

        Ok(loaded_rules)
    }

    /// Merge rules with priority: Project > User > Builtin.
    ///
    /// Rules with the same ID are overridden by rules from higher priority sources.
    /// If a project rule has `overrides_builtin` set, it will replace the builtin rule.
    pub fn merge_with_project_rules(
        &self,
        builtin: Vec<LoadedRule>,
        user: Vec<LoadedRule>,
        project: Vec<LoadedRule>,
    ) -> Vec<LoadedRule> {
        self.merge_rules(vec![builtin, user, project])
    }

    /// Clear cache for a specific project.
    pub fn clear_project_cache(&mut self, _project_id: &str) {
        // Currently we clear all caches when project rules change
        // Future optimization: track project-specific cache entries
        self.cache.clear();
    }

    /// Merge rules from multiple sources, with later sources overriding earlier ones.
    pub fn merge_rules(&self, rule_sets: Vec<Vec<LoadedRule>>) -> Vec<LoadedRule> {
        let mut merged: HashMap<String, LoadedRule> = HashMap::new();

        for rules in rule_sets {
            for rule in rules {
                if self.config.allow_override || !merged.contains_key(&rule.id) {
                    merged.insert(rule.id.clone(), rule);
                }
            }
        }

        merged.into_values().collect()
    }

    /// Validate a set of rules.
    pub fn validate_rules(&self, rules: &[LoadedRule]) -> RuleResult<()> {
        let mut errors = ValidationErrors::new();

        for rule in rules {
            // Check for required fields
            if rule.id.is_empty() {
                errors.add(RuleValidationError::new(
                    &rule.id,
                    "id",
                    "Rule ID cannot be empty",
                ));
            }

            if rule.language.is_empty() {
                errors.add(RuleValidationError::new(
                    &rule.id,
                    "language",
                    "Rule language cannot be empty",
                ));
            }

            // Check YAML structure
            if !rule.yaml_content.contains("rule:") {
                errors.add(RuleValidationError::new(
                    &rule.id,
                    "rule",
                    "Missing 'rule:' section in YAML",
                ));
            }

            // Validate language is supported
            if string_to_language(&rule.language).is_none() {
                errors.add(RuleValidationError::new(
                    &rule.id,
                    "language",
                    format!("Unsupported language: {}", rule.language),
                ));
            }
        }

        // Check for duplicate IDs
        let mut seen_ids: HashMap<&str, usize> = HashMap::new();
        for (idx, rule) in rules.iter().enumerate() {
            if let Some(prev_idx) = seen_ids.get(rule.id.as_str()) {
                errors.add(RuleValidationError::new(
                    &rule.id,
                    "id",
                    format!(
                        "Duplicate rule ID '{}' (first at index {}, duplicate at {})",
                        rule.id, prev_idx, idx
                    ),
                ));
            } else {
                seen_ids.insert(&rule.id, idx);
            }
        }

        errors.into_result()
    }

    /// Get all rules for a language (from cache or load fresh).
    pub fn get_rules_for_language(&mut self, language: Language) -> RuleResult<&[LoadedRule]> {
        if !self.cache.contains_key(&language) {
            let builtin = self.load_builtin_rules(language)?;
            let user = self.load_user_rules(language)?;
            let merged = self.merge_rules(vec![builtin, user]);
            self.cache.insert(language, merged);
        }

        Ok(self.cache.get(&language).unwrap())
    }

    /// Clear the rules cache.
    pub fn clear_cache(&mut self) {
        self.cache.clear();
    }

    /// Clear cache for a specific language.
    pub fn clear_language_cache(&mut self, language: Language) {
        self.cache.remove(&language);
    }

    /// Parse rule metadata (id and language) from YAML content.
    fn parse_rule_metadata(&self, yaml: &str) -> RuleResult<(String, String)> {
        let mut id = None;
        let mut language = None;

        for line in yaml.lines() {
            let line = line.trim();

            if line.starts_with("id:") {
                id = Some(line.trim_start_matches("id:").trim().trim_matches('"').trim_matches('\'').to_string());
            } else if line.starts_with("language:") {
                language = Some(line.trim_start_matches("language:").trim().trim_matches('"').trim_matches('\'').to_string());
            }

            if id.is_some() && language.is_some() {
                break;
            }
        }

        match (id, language) {
            (Some(id), Some(lang)) => Ok((id, lang)),
            (None, _) => Err(RuleError::invalid_structure("Missing 'id' field in rule")),
            (_, None) => Err(RuleError::invalid_structure("Missing 'language' field in rule")),
        }
    }
}

impl Default for RuleLoader {
    fn default() -> Self {
        Self::new()
    }
}

/// Convert Language enum to string for directory lookup.
fn language_to_string(language: Language) -> String {
    match language {
        Language::Python => "python".to_string(),
        Language::JavaScript => "javascript".to_string(),
        Language::TypeScript => "typescript".to_string(),
        Language::Java => "java".to_string(),
        Language::Kotlin => "kotlin".to_string(),
        Language::Rust => "rust".to_string(),
        Language::Go => "go".to_string(),
        Language::Cpp => "cpp".to_string(),
        Language::C => "c".to_string(),
        Language::CSharp => "csharp".to_string(),
        Language::Ruby => "ruby".to_string(),
        Language::Php => "php".to_string(),
        Language::Swift => "swift".to_string(),
        Language::Scala => "scala".to_string(),
        Language::Bash => "bash".to_string(),
        Language::Html => "html".to_string(),
    }
}

/// Convert string to Language enum.
fn string_to_language(s: &str) -> Option<Language> {
    match s.to_lowercase().as_str() {
        "python" => Some(Language::Python),
        "javascript" | "js" => Some(Language::JavaScript),
        "typescript" | "ts" => Some(Language::TypeScript),
        "java" => Some(Language::Java),
        "kotlin" => Some(Language::Kotlin),
        "rust" => Some(Language::Rust),
        "go" | "golang" => Some(Language::Go),
        "cpp" | "c++" => Some(Language::Cpp),
        "c" => Some(Language::C),
        "csharp" | "c#" => Some(Language::CSharp),
        "ruby" => Some(Language::Ruby),
        "php" => Some(Language::Php),
        "swift" => Some(Language::Swift),
        "scala" => Some(Language::Scala),
        "bash" | "shell" | "sh" => Some(Language::Bash),
        "html" => Some(Language::Html),
        _ => None,
    }
}

/// Shared rule loader wrapped in Arc for thread-safe access.
pub type SharedRuleLoader = Arc<std::sync::RwLock<RuleLoader>>;

/// Create a new shared rule loader.
pub fn new_shared_loader() -> SharedRuleLoader {
    Arc::new(std::sync::RwLock::new(RuleLoader::new()))
}

/// Create a shared rule loader with config.
pub fn new_shared_loader_with_config(config: RuleLoaderConfig) -> SharedRuleLoader {
    Arc::new(std::sync::RwLock::new(RuleLoader::with_config(config)))
}

#[cfg(test)]
mod tests {
    use super::*;

    const VALID_PYTHON_RULE: &str = r#"
id: test-python-rule
language: python
rule:
  kind: class_definition
  has:
    field: name
    pattern: $CLASS_NAME
"#;

    const INVALID_YAML_MISSING_ID: &str = r#"
language: python
rule:
  kind: class_definition
"#;

    const MULTI_RULE_YAML: &str = r#"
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

    #[test]
    fn test_load_from_valid_yaml() {
        let loader = RuleLoader::new();
        let result = loader.load_from_yaml(VALID_PYTHON_RULE, Language::Python, RuleSource::Builtin);

        assert!(result.is_ok());
        let rules = result.unwrap();
        assert_eq!(rules.len(), 1);
        assert_eq!(rules[0].id, "test-python-rule");
        assert_eq!(rules[0].language, "python");
        assert!(rules[0].is_builtin());
    }

    #[test]
    fn test_load_from_yaml_missing_id() {
        let loader = RuleLoader::new();
        let result = loader.load_from_yaml(INVALID_YAML_MISSING_ID, Language::Python, RuleSource::Builtin);

        // Should skip documents without ID or return error
        assert!(result.is_ok()); // Empty because no valid rules
        assert!(result.unwrap().is_empty());
    }

    #[test]
    fn test_load_multiple_rules() {
        let loader = RuleLoader::new();
        let result = loader.load_from_yaml(MULTI_RULE_YAML, Language::Python, RuleSource::Builtin);

        assert!(result.is_ok());
        let rules = result.unwrap();
        assert_eq!(rules.len(), 2);
        assert!(rules.iter().any(|r| r.id == "rule-1"));
        assert!(rules.iter().any(|r| r.id == "rule-2"));
    }

    #[test]
    fn test_load_wrong_language_filtered() {
        let loader = RuleLoader::new();
        // Load Python rule but request JavaScript
        let result = loader.load_from_yaml(VALID_PYTHON_RULE, Language::JavaScript, RuleSource::Builtin);

        assert!(result.is_ok());
        let rules = result.unwrap();
        // Should be empty because language doesn't match
        assert!(rules.is_empty());
    }

    #[test]
    fn test_merge_rules_override() {
        let loader = RuleLoader::new();

        let builtin = vec![LoadedRule::new(
            "shared-rule".to_string(),
            "python".to_string(),
            "builtin content".to_string(),
            RuleSource::Builtin,
        )];

        let user = vec![LoadedRule::new(
            "shared-rule".to_string(),
            "python".to_string(),
            "user content".to_string(),
            RuleSource::User,
        )];

        let merged = loader.merge_rules(vec![builtin, user]);

        // User rule should override builtin
        assert_eq!(merged.len(), 1);
        assert_eq!(merged[0].yaml_content, "user content");
        assert!(merged[0].is_user());
    }

    #[test]
    fn test_validate_rules_duplicate_id() {
        let loader = RuleLoader::new();

        let rules = vec![
            LoadedRule::new("dup-id".to_string(), "python".to_string(), "rule: {}".to_string(), RuleSource::Builtin),
            LoadedRule::new("dup-id".to_string(), "python".to_string(), "rule: {}".to_string(), RuleSource::User),
        ];

        let result = loader.validate_rules(&rules);
        assert!(result.is_err());
    }

    #[test]
    fn test_validate_rules_empty_id() {
        let loader = RuleLoader::new();

        let rules = vec![LoadedRule::new(
            "".to_string(),
            "python".to_string(),
            "rule: {}".to_string(),
            RuleSource::Builtin,
        )];

        let result = loader.validate_rules(&rules);
        assert!(result.is_err());
    }

    #[test]
    fn test_rule_source_checks() {
        let builtin = LoadedRule::new("r1".to_string(), "python".to_string(), "".to_string(), RuleSource::Builtin);
        let user = LoadedRule::new("r2".to_string(), "python".to_string(), "".to_string(), RuleSource::User);
        let project = LoadedRule::new("r3".to_string(), "python".to_string(), "".to_string(), RuleSource::Project("proj-1".to_string()));

        assert!(builtin.is_builtin());
        assert!(!builtin.is_user());
        assert!(!builtin.is_project());

        assert!(!user.is_builtin());
        assert!(user.is_user());
        assert!(!user.is_project());

        assert!(!project.is_builtin());
        assert!(!project.is_user());
        assert!(project.is_project());
    }

    #[test]
    fn test_language_conversion() {
        assert_eq!(language_to_string(Language::Python), "python");
        assert_eq!(language_to_string(Language::JavaScript), "javascript");
        assert_eq!(language_to_string(Language::Rust), "rust");

        assert_eq!(string_to_language("python"), Some(Language::Python));
        assert_eq!(string_to_language("js"), Some(Language::JavaScript));
        assert_eq!(string_to_language("unknown"), None);
    }

    #[test]
    fn test_parse_rule_metadata() {
        let loader = RuleLoader::new();

        let (id, lang) = loader.parse_rule_metadata(VALID_PYTHON_RULE).unwrap();
        assert_eq!(id, "test-python-rule");
        assert_eq!(lang, "python");
    }
}
