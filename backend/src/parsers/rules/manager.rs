//! Rule execution manager for the YAML Rules system.
//!
//! This module provides the `RuleManager` which is responsible for:
//! - Loading and caching compiled rules
//! - Managing rule execution against source code
//! - Collecting and structuring match results
//!
//! The implementation uses ast-grep for pattern matching against AST nodes.

use std::collections::HashMap;
use std::sync::Arc;

use ast_grep_config::{from_yaml_string, GlobalRules, RuleConfig};
use ast_grep_core::{NodeMatch, StrDoc, language::Language as AstGrepLanguage};
use ast_grep_language::SupportLang;
use log::{debug, warn};

use crate::parsers::Language;
use super::errors::{RuleError, RuleResult};
use super::loader::{LoadedRule, RuleLoader, RuleSource};
use super::types::{CaptureType, MatchInfo, MatchRange, MetaVarNode};

/// Configuration for the RuleManager.
#[derive(Debug, Clone)]
pub struct RuleManagerConfig {
    /// Maximum number of matches to return per rule.
    pub max_matches_per_rule: usize,
    /// Whether to include the full matched text in results.
    pub include_matched_text: bool,
    /// Whether to collect metavariable captures.
    pub collect_captures: bool,
}

impl Default for RuleManagerConfig {
    fn default() -> Self {
        Self {
            max_matches_per_rule: 10000,
            include_matched_text: true,
            collect_captures: true,
        }
    }
}

/// Compiled rule ready for execution.
#[derive(Clone)]
pub struct CompiledRule {
    /// Original rule ID.
    pub id: String,
    /// Target language.
    pub language: Language,
    /// Original YAML content (for re-compilation if needed).
    pub yaml_content: String,
    /// Source of the rule.
    pub source: RuleSource,
}

impl std::fmt::Debug for CompiledRule {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CompiledRule")
            .field("id", &self.id)
            .field("language", &self.language)
            .field("source", &self.source)
            .finish()
    }
}

/// Manager for executing YAML rules against source code.
pub struct RuleManager {
    config: RuleManagerConfig,
    loader: RuleLoader,
    /// Cache of compiled rules by language.
    compiled_cache: HashMap<Language, Vec<CompiledRule>>,
}

impl RuleManager {
    /// Create a new RuleManager with default configuration.
    pub fn new() -> Self {
        Self::with_config(RuleManagerConfig::default())
    }

    /// Create a RuleManager with custom configuration.
    pub fn with_config(config: RuleManagerConfig) -> Self {
        Self {
            config,
            loader: RuleLoader::new(),
            compiled_cache: HashMap::new(),
        }
    }

    /// Create a RuleManager with a specific loader.
    pub fn with_loader(loader: RuleLoader) -> Self {
        Self {
            config: RuleManagerConfig::default(),
            loader,
            compiled_cache: HashMap::new(),
        }
    }

    /// Get the configuration.
    pub fn config(&self) -> &RuleManagerConfig {
        &self.config
    }

    /// Get the rule loader reference.
    pub fn loader(&self) -> &RuleLoader {
        &self.loader
    }

    /// Get a mutable reference to the rule loader.
    pub fn loader_mut(&mut self) -> &mut RuleLoader {
        &mut self.loader
    }

    /// Compile a single rule from a LoadedRule.
    pub fn compile_rule(&self, rule: &LoadedRule) -> RuleResult<CompiledRule> {
        // Validate the rule structure
        if rule.id.is_empty() {
            return Err(RuleError::compilation_error("Rule ID cannot be empty"));
        }
        if rule.language.is_empty() {
            return Err(RuleError::compilation_error("Rule language cannot be empty"));
        }
        if !rule.yaml_content.contains("rule:") {
            return Err(RuleError::compilation_error("Rule must contain 'rule:' section"));
        }

        Ok(CompiledRule {
            id: rule.id.clone(),
            language: string_to_language(&rule.language).unwrap_or(Language::Python),
            yaml_content: rule.yaml_content.clone(),
            source: rule.source.clone(),
        })
    }

    /// Compile all loaded rules for a language.
    pub fn compile_rules_for_language(&mut self, language: Language) -> RuleResult<Vec<CompiledRule>> {
        // Check cache first
        if let Some(cached) = self.compiled_cache.get(&language) {
            return Ok(cached.clone());
        }

        // Clone the loaded rules to avoid borrow conflict
        let loaded_rules: Vec<LoadedRule> = self.loader
            .get_rules_for_language(language)?
            .to_vec();

        let mut compiled = Vec::new();

        for rule in &loaded_rules {
            match self.compile_rule(rule) {
                Ok(compiled_rule) => {
                    compiled.push(compiled_rule);
                }
                Err(e) => {
                    warn!("Failed to compile rule '{}': {}", rule.id, e);
                }
            }
        }

        self.compiled_cache.insert(language, compiled.clone());
        Ok(compiled)
    }

    /// Get compiled rules for a language (from cache or compile fresh).
    pub fn get_compiled_rules(&mut self, language: Language) -> RuleResult<&[CompiledRule]> {
        if !self.compiled_cache.contains_key(&language) {
            self.compile_rules_for_language(language)?;
        }
        Ok(self.compiled_cache.get(&language).unwrap())
    }

    /// Execute all rules for a language against source code.
    ///
    /// This method parses the source code using ast-grep and executes all compiled
    /// rules for the specified language, collecting all matches.
    pub fn scan_source(
        &mut self,
        language: Language,
        source: &str,
        file_path: Option<&str>,
    ) -> RuleResult<Vec<MatchInfo>> {
        let compiled_rules = self.compile_rules_for_language(language)?;

        if compiled_rules.is_empty() {
            debug!("No compiled rules for language {:?}", language);
            return Ok(Vec::new());
        }

        // Convert our Language to ast-grep's SupportLang
        let sg_lang = language_to_support_lang(language)
            .ok_or_else(|| RuleError::execution_error(format!(
                "Language {:?} is not supported by ast-grep", language
            )))?;

        // Parse source code using ast-grep
        let grep = sg_lang.ast_grep(source);

        let mut all_matches = Vec::new();
        let global_rules = GlobalRules::default();

        // Execute each compiled rule
        for compiled in &compiled_rules {
            match self.execute_rule_on_grep(&compiled, &grep, &global_rules, file_path, language) {
                Ok(matches) => {
                    all_matches.extend(matches);
                    if all_matches.len() >= self.config.max_matches_per_rule {
                        debug!("Reached max matches limit ({})", self.config.max_matches_per_rule);
                        break;
                    }
                }
                Err(e) => {
                    warn!("Failed to execute rule '{}': {}", compiled.id, e);
                }
            }
        }

        Ok(all_matches)
    }

    /// Execute rules from a YAML string directly (without loading from files).
    ///
    /// This is useful for testing or dynamically created rules.
    pub fn scan_with_yaml(
        &self,
        yaml_rule: &str,
        language: Language,
        source: &str,
        file_path: Option<&str>,
    ) -> RuleResult<Vec<MatchInfo>> {
        let loaded = self.loader.load_from_yaml(yaml_rule, language, RuleSource::User)?;

        if loaded.is_empty() {
            return Ok(Vec::new());
        }

        // Convert our Language to ast-grep's SupportLang
        let sg_lang = language_to_support_lang(language)
            .ok_or_else(|| RuleError::execution_error(format!(
                "Language {:?} is not supported by ast-grep", language
            )))?;

        // Parse source code using ast-grep
        let grep = sg_lang.ast_grep(source);

        let mut all_matches = Vec::new();
        let global_rules = GlobalRules::default();

        // Execute each loaded rule
        for rule in &loaded {
            let compiled = self.compile_rule(rule)?;
            match self.execute_rule_on_grep(&compiled, &grep, &global_rules, file_path, language) {
                Ok(matches) => {
                    all_matches.extend(matches);
                    if all_matches.len() >= self.config.max_matches_per_rule {
                        debug!("Reached max matches limit ({})", self.config.max_matches_per_rule);
                        break;
                    }
                }
                Err(e) => {
                    warn!("Failed to execute rule '{}': {}", rule.id, e);
                }
            }
        }

        Ok(all_matches)
    }

    /// Execute a single compiled rule against a parsed AST.
    fn execute_rule_on_grep<'a>(
        &self,
        compiled: &CompiledRule,
        grep: &'a ast_grep_core::AstGrep<StrDoc<SupportLang>>,
        global_rules: &GlobalRules<SupportLang>,
        file_path: Option<&str>,
        language: Language,
    ) -> RuleResult<Vec<MatchInfo>> {
        // Parse the YAML rule using ast-grep-config
        let rule_configs: Vec<RuleConfig<SupportLang>> = from_yaml_string(&compiled.yaml_content, global_rules)
            .map_err(|e| RuleError::compilation_error(format!(
                "Failed to parse rule '{}': {:?}", compiled.id, e
            )))?;

        if rule_configs.is_empty() {
            return Ok(Vec::new());
        }

        let mut matches = Vec::new();
        let lang_str = language_to_string(language);

        for config in &rule_configs {
            // Get the matcher from the rule config - use the matcher field directly
            let matcher = &config.matcher;

            // Find all matches in the AST
            for node_match in grep.root().find_all(matcher) {
                // Convert ast-grep match to our MatchInfo
                let match_info = self.convert_node_match_to_match_info(
                    &node_match,
                    &compiled.id,
                    file_path,
                    &lang_str,
                );
                matches.push(match_info);

                if matches.len() >= self.config.max_matches_per_rule {
                    break;
                }
            }
        }

        Ok(matches)
    }

    /// Convert an ast-grep NodeMatch to our MatchInfo type.
    fn convert_node_match_to_match_info<'a>(
        &self,
        node_match: &NodeMatch<'a, StrDoc<SupportLang>>,
        rule_id: &str,
        file_path: Option<&str>,
        language: &str,
    ) -> MatchInfo {
        let node = node_match.get_node();
        let start_pos = node.start_pos();
        let end_pos = node.end_pos();
        let start_byte = node.range().start;
        let end_byte = node.range().end;

        let range = MatchRange::new(
            start_pos.line(),      // line (0-indexed)
            start_pos.column(&node), // column (0-indexed)
            end_pos.line(),
            end_pos.column(&node),
            start_byte,
            end_byte,
        );

        let matched = if self.config.include_matched_text {
            node.text().to_string()
        } else {
            String::new()
        };

        let mut match_info = MatchInfo::new(
            rule_id,
            range,
            matched,
            file_path,
            Some(language),
        );

        // Collect metavariable captures if configured
        // We use a predefined list of common variable names to check
        if self.config.collect_captures {
            let env = node_match.get_env();

            // Common metavariable names used in our YAML rules
            let var_names = [
                // General patterns
                "NAME", "CLASS_NAME", "FUNCTION_NAME", "METHOD_NAME",
                "STRUCT_NAME", "ENUM_NAME", "TRAIT_NAME", "INTERFACE_NAME",
                // Type-specific patterns
                "TYPE", "TYPE_NAME", "PARAM_NAME", "FIELD_NAME",
                "CONST_NAME", "VAR_NAME", "MODULE_NAME",
                // More patterns from our rules
                "ABSTRACT_CLASS_NAME", "INNER_CLASS_NAME", "CONSTRUCTOR_NAME",
                "ASYNC_FUNCTION_NAME", "GENERATOR_FUNCTION_NAME",
                "STATIC_METHOD_NAME", "ARROW_FUNC_NAME", "GETTER_NAME", "SETTER_NAME",
                "EXPORTED_FUNCTION_NAME", "EXPORTED_CLASS_NAME",
                "DECORATED_CLASS_NAME", "DECORATED_METHOD_NAME",
                "GENERIC_CLASS_NAME", "GENERIC_FUNCTION_NAME",
                "TEMPLATE_CLASS_NAME", "TEMPLATE_FUNCTION_NAME",
                "VARIANT_NAME", "MACRO_NAME", "IMPL_TYPE", "IMPL_TRAIT",
                // Call patterns
                "CALL_NAME", "METHOD_CALL_NAME", "FUNCTION_CALL", "CONSTRUCTOR_CALL",
                "STATIC_CALL", "CALLEE", "RECEIVER", "OBJECT", "TARGET",
                "SUPER_CALL", "CHAINED_CALL", "CHAINED_CALL_BASE", "DECORATOR_CALL",
                // Import patterns
                "IMPORT_PATH", "MODULE_PATH", "FROM_MODULE", "PACKAGE_PATH",
                "USE_PATH", "INCLUDE_PATH", "IMPORTED_NAME", "SYMBOL_NAME",
                "IMPORT_SYMBOL", "IMPORT_ALIAS", "ALIAS", "WILDCARD",
                "STATIC_MODIFIER", "TYPE_ONLY",
                // Export patterns
                "EXPORT_NAME", "DEFAULT_EXPORT", "LOCAL_NAME", "REEXPORT_SOURCE",
                "EXPORTED_TYPE_NAME",
            ];

            for var_name in &var_names {
                // Try to get single match
                if let Some(matched_node) = env.get_match(var_name) {
                    let pos_start = matched_node.start_pos();
                    let pos_end = matched_node.end_pos();
                    let byte_start = matched_node.range().start;
                    let byte_end = matched_node.range().end;

                    let meta_var_node = MetaVarNode::new(
                        matched_node.text().to_string(),
                        (pos_start.line(), pos_start.column(&matched_node), pos_end.line(), pos_end.column(&matched_node)),
                        (byte_start, byte_end),
                        CaptureType::Single,
                    );

                    match_info.add_capture(var_name.to_string(), meta_var_node);
                } else {
                    // Try to get multiple matches
                    let matched_nodes = env.get_multiple_matches(var_name);
                    if !matched_nodes.is_empty() {
                        if let Some(first_node) = matched_nodes.first() {
                            let pos_start = first_node.start_pos();
                            let pos_end = first_node.end_pos();
                            let byte_start = first_node.range().start;
                            let byte_end = first_node.range().end;

                            let meta_var_node = MetaVarNode::new(
                                first_node.text().to_string(),
                                (pos_start.line(), pos_start.column(first_node), pos_end.line(), pos_end.column(first_node)),
                                (byte_start, byte_end),
                                CaptureType::Multi,
                            );

                            match_info.add_capture(var_name.to_string(), meta_var_node);
                        }
                    }
                }
            }
        }

        match_info
    }

    /// Clear the compiled rules cache.
    pub fn clear_cache(&mut self) {
        self.compiled_cache.clear();
        self.loader.clear_cache();
    }

    /// Clear cache for a specific language.
    pub fn clear_language_cache(&mut self, language: Language) {
        self.compiled_cache.remove(&language);
        self.loader.clear_language_cache(language);
    }

    /// Get statistics about loaded and compiled rules.
    pub fn get_stats(&self) -> RuleManagerStats {
        let mut total_compiled = 0;
        let mut by_language = HashMap::new();

        for (lang, rules) in &self.compiled_cache {
            let count = rules.len();
            total_compiled += count;
            by_language.insert(*lang, count);
        }

        RuleManagerStats {
            total_compiled_rules: total_compiled,
            rules_by_language: by_language,
        }
    }

    /// Check if a language is supported for rule execution.
    pub fn is_language_supported(&self, language: Language) -> bool {
        language_to_support_lang(language).is_some()
    }
}

impl Default for RuleManager {
    fn default() -> Self {
        Self::new()
    }
}

/// Statistics about the rule manager state.
#[derive(Debug, Clone)]
pub struct RuleManagerStats {
    /// Total number of compiled rules across all languages.
    pub total_compiled_rules: usize,
    /// Number of compiled rules per language.
    pub rules_by_language: HashMap<Language, usize>,
}

/// Shared rule manager wrapped in Arc for thread-safe access.
pub type SharedRuleManager = Arc<std::sync::RwLock<RuleManager>>;

/// Create a new shared rule manager.
pub fn new_shared_manager() -> SharedRuleManager {
    Arc::new(std::sync::RwLock::new(RuleManager::new()))
}

/// Create a shared rule manager with config.
pub fn new_shared_manager_with_config(config: RuleManagerConfig) -> SharedRuleManager {
    Arc::new(std::sync::RwLock::new(RuleManager::with_config(config)))
}

// ============================================================================
// LANGUAGE CONVERSION UTILITIES
// ============================================================================

/// Convert our Language enum to ast-grep's SupportLang.
///
/// This mapping allows us to use our internal Language enum while delegating
/// actual AST parsing to ast-grep's language implementations.
fn language_to_support_lang(language: Language) -> Option<SupportLang> {
    match language {
        Language::Python => Some(SupportLang::Python),
        Language::JavaScript => Some(SupportLang::JavaScript),
        Language::TypeScript => Some(SupportLang::TypeScript),
        Language::Java => Some(SupportLang::Java),
        Language::Kotlin => Some(SupportLang::Kotlin),
        Language::Rust => Some(SupportLang::Rust),
        Language::Go => Some(SupportLang::Go),
        Language::Cpp => Some(SupportLang::Cpp),
        Language::C => Some(SupportLang::C),
        Language::CSharp => Some(SupportLang::CSharp),
        Language::Ruby => Some(SupportLang::Ruby),
        Language::Php => Some(SupportLang::Php),
        Language::Swift => Some(SupportLang::Swift),
        Language::Scala => Some(SupportLang::Scala),
        Language::Bash => Some(SupportLang::Bash),
        Language::Html => Some(SupportLang::Html),
    }
}

/// Convert string to our Language enum.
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

/// Convert our Language enum to string.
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

#[cfg(test)]
mod tests {
    use super::*;

    const PYTHON_CLASS_RULE: &str = r#"
id: find-python-classes
language: python
rule:
  kind: class_definition
  has:
    field: name
    pattern: $CLASS_NAME
"#;

    const PYTHON_SOURCE: &str = r#"
class MyClass:
    def __init__(self):
        pass

class AnotherClass:
    pass
"#;

    #[test]
    fn test_manager_creation() {
        let manager = RuleManager::new();
        assert_eq!(manager.config().max_matches_per_rule, 10000);
        assert!(manager.config().include_matched_text);
        assert!(manager.config().collect_captures);
    }

    #[test]
    fn test_manager_with_config() {
        let config = RuleManagerConfig {
            max_matches_per_rule: 100,
            include_matched_text: false,
            collect_captures: false,
        };
        let manager = RuleManager::with_config(config);
        assert_eq!(manager.config().max_matches_per_rule, 100);
        assert!(!manager.config().include_matched_text);
    }

    #[test]
    fn test_manager_stats() {
        let manager = RuleManager::new();
        let stats = manager.get_stats();

        assert_eq!(stats.total_compiled_rules, 0);
        assert!(stats.rules_by_language.is_empty());
    }

    #[test]
    fn test_language_conversions() {
        assert_eq!(string_to_language("python"), Some(Language::Python));
        assert_eq!(string_to_language("rust"), Some(Language::Rust));
        assert_eq!(string_to_language("js"), Some(Language::JavaScript));
        assert_eq!(string_to_language("c++"), Some(Language::Cpp));
        assert_eq!(string_to_language("unknown"), None);

        assert_eq!(language_to_string(Language::Python), "python");
        assert_eq!(language_to_string(Language::Rust), "rust");
    }

    #[test]
    fn test_compile_rule_from_yaml() {
        let manager = RuleManager::new();
        let loaded = manager.loader().load_from_yaml(
            PYTHON_CLASS_RULE,
            Language::Python,
            RuleSource::User,
        ).unwrap();

        assert_eq!(loaded.len(), 1);

        let compiled = manager.compile_rule(&loaded[0]).unwrap();
        assert_eq!(compiled.id, "find-python-classes");
        assert_eq!(compiled.language, Language::Python);
    }

    #[test]
    fn test_compile_rule_empty_id_fails() {
        let manager = RuleManager::new();

        let bad_rule = LoadedRule::new(
            "".to_string(),
            "python".to_string(),
            "rule: {}".to_string(),
            RuleSource::User,
        );

        let result = manager.compile_rule(&bad_rule);
        assert!(result.is_err());
    }

    #[test]
    fn test_compile_rule_missing_rule_section_fails() {
        let manager = RuleManager::new();

        let bad_rule = LoadedRule::new(
            "test-rule".to_string(),
            "python".to_string(),
            "id: test\nlanguage: python".to_string(),
            RuleSource::User,
        );

        let result = manager.compile_rule(&bad_rule);
        assert!(result.is_err());
    }

    #[test]
    fn test_scan_with_yaml_finds_classes() {
        // Test that real ast-grep scanning finds Python classes
        let manager = RuleManager::new();
        let matches = manager.scan_with_yaml(
            PYTHON_CLASS_RULE,
            Language::Python,
            PYTHON_SOURCE,
            Some("test.py"),
        ).unwrap();

        // Should find 2 classes: MyClass and AnotherClass
        assert_eq!(matches.len(), 2, "Expected 2 classes, got {}", matches.len());

        // Verify rule ID
        assert!(matches.iter().all(|m| m.rule_id.as_ref() == "find-python-classes"));

        // Verify file path
        assert!(matches.iter().all(|m| m.file.as_deref() == Some("test.py")));

        // Verify language
        assert!(matches.iter().all(|m| m.language.as_deref() == Some("python")));

        // Verify captured CLASS_NAME variable
        let class_names: Vec<&str> = matches
            .iter()
            .filter_map(|m| m.get_capture_text("CLASS_NAME"))
            .collect();
        assert!(class_names.contains(&"MyClass"), "Should find MyClass");
        assert!(class_names.contains(&"AnotherClass"), "Should find AnotherClass");
    }

    #[test]
    fn test_scan_with_yaml_rust_functions() {
        const RUST_FUNCTION_RULE: &str = r#"
id: find-rust-functions
language: rust
rule:
  kind: function_item
  has:
    field: name
    kind: identifier
    pattern: $FUNCTION_NAME
"#;

        const RUST_SOURCE: &str = r#"
fn hello_world() {
    println!("Hello!");
}

fn add(a: i32, b: i32) -> i32 {
    a + b
}
"#;

        let manager = RuleManager::new();
        let matches = manager.scan_with_yaml(
            RUST_FUNCTION_RULE,
            Language::Rust,
            RUST_SOURCE,
            Some("test.rs"),
        ).unwrap();

        // Should find 2 functions
        assert_eq!(matches.len(), 2, "Expected 2 functions, got {}", matches.len());

        let func_names: Vec<&str> = matches
            .iter()
            .filter_map(|m| m.get_capture_text("FUNCTION_NAME"))
            .collect();
        assert!(func_names.contains(&"hello_world"));
        assert!(func_names.contains(&"add"));
    }

    #[test]
    fn test_scan_with_yaml_typescript_classes() {
        const TS_CLASS_RULE: &str = r#"
id: find-ts-classes
language: typescript
rule:
  kind: class_declaration
  has:
    field: name
    kind: type_identifier
    pattern: $CLASS_NAME
"#;

        const TS_SOURCE: &str = r#"
class Animal {
    constructor(public name: string) {}
}

class Dog extends Animal {
    bark() {
        console.log("Woof!");
    }
}
"#;

        let manager = RuleManager::new();
        let matches = manager.scan_with_yaml(
            TS_CLASS_RULE,
            Language::TypeScript,
            TS_SOURCE,
            Some("test.ts"),
        ).unwrap();

        assert_eq!(matches.len(), 2, "Expected 2 classes, got {}", matches.len());

        let class_names: Vec<&str> = matches
            .iter()
            .filter_map(|m| m.get_capture_text("CLASS_NAME"))
            .collect();
        assert!(class_names.contains(&"Animal"));
        assert!(class_names.contains(&"Dog"));
    }

    #[test]
    fn test_scan_with_yaml_match_range() {
        let manager = RuleManager::new();
        let matches = manager.scan_with_yaml(
            PYTHON_CLASS_RULE,
            Language::Python,
            PYTHON_SOURCE,
            Some("test.py"),
        ).unwrap();

        // All matches should have valid ranges
        for m in &matches {
            assert!(m.range.end_line >= m.range.start_line, "End line should be >= start line");
            assert!(m.range.end_byte > m.range.start_byte, "End byte should be > start byte");
            assert!(!m.matched.is_empty(), "Matched text should not be empty");
        }
    }

    #[test]
    fn test_scan_with_yaml_empty_source() {
        let manager = RuleManager::new();
        let matches = manager.scan_with_yaml(
            PYTHON_CLASS_RULE,
            Language::Python,
            "",  // empty source
            Some("test.py"),
        ).unwrap();

        assert!(matches.is_empty(), "Empty source should have no matches");
    }

    #[test]
    fn test_scan_with_yaml_no_matches() {
        const NO_MATCH_SOURCE: &str = r#"
# This is just a comment
x = 42
print(x)
"#;

        let manager = RuleManager::new();
        let matches = manager.scan_with_yaml(
            PYTHON_CLASS_RULE,
            Language::Python,
            NO_MATCH_SOURCE,
            Some("test.py"),
        ).unwrap();

        assert!(matches.is_empty(), "Source with no classes should have no matches");
    }

    #[test]
    fn test_is_language_supported() {
        let manager = RuleManager::new();
        // All languages should be supported via ast-grep's SupportLang
        assert!(manager.is_language_supported(Language::Python));
        assert!(manager.is_language_supported(Language::JavaScript));
        assert!(manager.is_language_supported(Language::TypeScript));
        assert!(manager.is_language_supported(Language::Java));
        assert!(manager.is_language_supported(Language::Kotlin));
        assert!(manager.is_language_supported(Language::Rust));
        assert!(manager.is_language_supported(Language::Go));
        assert!(manager.is_language_supported(Language::Cpp));
        assert!(manager.is_language_supported(Language::C));
        assert!(manager.is_language_supported(Language::CSharp));
        assert!(manager.is_language_supported(Language::Ruby));
        assert!(manager.is_language_supported(Language::Php));
        assert!(manager.is_language_supported(Language::Swift));
        assert!(manager.is_language_supported(Language::Scala));
        assert!(manager.is_language_supported(Language::Bash));
        assert!(manager.is_language_supported(Language::Html));
    }

    #[test]
    fn test_cache_operations() {
        let mut manager = RuleManager::new();

        // Initially empty
        let stats = manager.get_stats();
        assert_eq!(stats.total_compiled_rules, 0);

        // Compile rules for Python (will be empty as no builtin rules loaded)
        let _ = manager.compile_rules_for_language(Language::Python);

        // Clear cache
        manager.clear_cache();
        let stats = manager.get_stats();
        assert_eq!(stats.total_compiled_rules, 0);
    }

    #[test]
    fn test_shared_manager() {
        let shared = new_shared_manager();
        {
            let manager = shared.read().unwrap();
            assert_eq!(manager.get_stats().total_compiled_rules, 0);
        }
    }

    // ========================================================================
    // Integration tests with MatchInfoConverter
    // ========================================================================

    #[test]
    fn test_scan_and_convert_rust_definitions() {
        use crate::parsers::rules::converter::{MatchInfoConverter, ConversionResult};

        // Define a rule to match Rust functions
        const RUST_DEF_RULE: &str = r#"
id: rust-function-defs
language: rust
rule:
  kind: function_item
  has:
    field: name
    kind: identifier
    pattern: $FUNCTION_NAME
"#;

        const RUST_SOURCE: &str = r#"
pub fn process_data(input: Vec<u8>) -> Result<String, Error> {
    // Process the data
    Ok(String::from_utf8_lossy(&input).to_string())
}

fn helper_function() {
    println!("Helper");
}
"#;

        // Step 1: Scan source code using RuleManager
        let manager = RuleManager::new();
        let matches = manager.scan_with_yaml(
            RUST_DEF_RULE,
            Language::Rust,
            RUST_SOURCE,
            Some("src/lib.rs"),
        ).unwrap();

        assert_eq!(matches.len(), 2, "Expected 2 function matches");

        // Step 2: Convert matches to FunctionDef using MatchInfoConverter
        let converter = MatchInfoConverter::for_language(Language::Rust);
        let functions = converter.extract_functions(&matches);

        assert_eq!(functions.len(), 2, "Expected 2 function definitions");

        // Verify function names
        let func_names: Vec<&str> = functions.iter().map(|f| f.simple_name.as_str()).collect();
        assert!(func_names.contains(&"process_data"), "Should find process_data");
        assert!(func_names.contains(&"helper_function"), "Should find helper_function");

        // Verify qualified names contain the file stem
        for func in &functions {
            assert!(
                func.qualified_name.contains("lib"),
                "Qualified name should contain file stem"
            );
        }
    }

    #[test]
    fn test_scan_and_convert_python_classes() {
        use crate::parsers::rules::converter::convert_matches_for_language;

        // Step 1: Scan Python classes
        let manager = RuleManager::new();
        let matches = manager.scan_with_yaml(
            PYTHON_CLASS_RULE,
            Language::Python,
            PYTHON_SOURCE,
            Some("handlers.py"),
        ).unwrap();

        // Step 2: Convert to definitions
        let (functions, classes) = convert_matches_for_language(&matches, Language::Python);

        // We matched classes, not functions
        assert_eq!(functions.len(), 0, "Classes shouldn't convert to functions");
        assert_eq!(classes.len(), 2, "Expected 2 class definitions");

        // Verify class names
        let class_names: Vec<&str> = classes.iter().map(|c| c.simple_name.as_str()).collect();
        assert!(class_names.contains(&"MyClass"), "Should find MyClass");
        assert!(class_names.contains(&"AnotherClass"), "Should find AnotherClass");
    }

    #[test]
    fn test_scan_and_convert_mixed_definitions() {
        use crate::parsers::rules::converter::MatchInfoConverter;

        // Rule that matches both classes and functions in TypeScript
        const TS_MIXED_RULE: &str = r#"
id: ts-class-def
language: typescript
rule:
  kind: class_declaration
  has:
    field: name
    kind: type_identifier
    pattern: $CLASS_NAME
"#;

        const TS_SOURCE: &str = r#"
class ServiceHandler {
    async handle(request: Request): Promise<Response> {
        return new Response();
    }
}
"#;

        let manager = RuleManager::new();
        let matches = manager.scan_with_yaml(
            TS_MIXED_RULE,
            Language::TypeScript,
            TS_SOURCE,
            Some("service.ts"),
        ).unwrap();

        assert_eq!(matches.len(), 1);

        let converter = MatchInfoConverter::for_language(Language::TypeScript);
        let classes = converter.extract_classes(&matches);

        assert_eq!(classes.len(), 1);
        assert_eq!(classes[0].simple_name, "ServiceHandler");
    }
}
