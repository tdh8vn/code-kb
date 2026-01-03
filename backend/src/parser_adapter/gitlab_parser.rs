//! GitLab Parser Adapter
//!
//! This module provides the main adapter for integrating gitlab-code-parser
//! into the code-kb system.
//!
//! ## Current Status
//!
//! This is a **STUB** implementation. The actual gitlab-code-parser integration
//! will be added once the dependency is properly configured.
//!
//! ## TODO
//!
//! 1. Add gitlab-code-parser as a cargo dependency
//! 2. Implement actual parsing for each supported language
//! 3. Add proper error handling
//! 4. Add caching for rule managers
//! 5. Add metrics and tracing
//!
//! ## Supported Languages
//!
//! | Language    | Status        | Notes                          |
//! |-------------|---------------|--------------------------------|
//! | Python      | Stub          | Full support planned           |
//! | Java        | Stub          | Full support planned           |
//! | Kotlin      | Stub          | Full support planned           |
//! | TypeScript  | Stub          | Full support planned           |
//! | JavaScript  | Stub          | Via TypeScript parser          |
//! | Ruby        | Stub          | Full support planned           |
//! | C#          | Stub          | Full support planned           |
//! | Rust        | Stub          | Full support planned           |

use std::path::Path;

use crate::parser_adapter::{
    fqn_converter,
    type_mapping::{self, DefinitionType},
    unified_result::{
        ParameterInfo, ReferenceType, UnifiedDefinition, UnifiedImport, UnifiedParseResult,
        UnifiedReference,
    },
};

/// Supported languages for parsing
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SupportedLanguage {
    Python,
    Java,
    Kotlin,
    TypeScript,
    JavaScript,
    Ruby,
    CSharp,
    Rust,
}

impl SupportedLanguage {
    /// Get language name as string
    pub fn as_str(&self) -> &'static str {
        match self {
            SupportedLanguage::Python => "python",
            SupportedLanguage::Java => "java",
            SupportedLanguage::Kotlin => "kotlin",
            SupportedLanguage::TypeScript => "typescript",
            SupportedLanguage::JavaScript => "javascript",
            SupportedLanguage::Ruby => "ruby",
            SupportedLanguage::CSharp => "csharp",
            SupportedLanguage::Rust => "rust",
        }
    }

    /// Parse from string
    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "python" | "py" => Some(SupportedLanguage::Python),
            "java" => Some(SupportedLanguage::Java),
            "kotlin" | "kt" => Some(SupportedLanguage::Kotlin),
            "typescript" | "ts" => Some(SupportedLanguage::TypeScript),
            "javascript" | "js" => Some(SupportedLanguage::JavaScript),
            "ruby" | "rb" => Some(SupportedLanguage::Ruby),
            "csharp" | "c#" | "cs" => Some(SupportedLanguage::CSharp),
            "rust" | "rs" => Some(SupportedLanguage::Rust),
            _ => None,
        }
    }

    /// Detect language from file extension
    pub fn from_extension(ext: &str) -> Option<Self> {
        match ext.to_lowercase().as_str() {
            "py" => Some(SupportedLanguage::Python),
            "java" => Some(SupportedLanguage::Java),
            "kt" | "kts" => Some(SupportedLanguage::Kotlin),
            "ts" | "tsx" => Some(SupportedLanguage::TypeScript),
            "js" | "jsx" | "mjs" | "cjs" => Some(SupportedLanguage::JavaScript),
            "rb" => Some(SupportedLanguage::Ruby),
            "cs" => Some(SupportedLanguage::CSharp),
            "rs" => Some(SupportedLanguage::Rust),
            _ => None,
        }
    }

    /// Detect language from file path
    pub fn from_path(path: &Path) -> Option<Self> {
        path.extension()
            .and_then(|ext| ext.to_str())
            .and_then(Self::from_extension)
    }

    /// Get file extensions for this language
    pub fn extensions(&self) -> &[&str] {
        match self {
            SupportedLanguage::Python => &["py"],
            SupportedLanguage::Java => &["java"],
            SupportedLanguage::Kotlin => &["kt", "kts"],
            SupportedLanguage::TypeScript => &["ts", "tsx"],
            SupportedLanguage::JavaScript => &["js", "jsx", "mjs", "cjs"],
            SupportedLanguage::Ruby => &["rb"],
            SupportedLanguage::CSharp => &["cs"],
            SupportedLanguage::Rust => &["rs"],
        }
    }
}

/// Error type for parser adapter operations
#[derive(Debug)]
pub enum ParserError {
    /// Language not supported
    UnsupportedLanguage(String),
    /// Parse error
    ParseError(String),
    /// Invalid UTF-8 in source
    InvalidUtf8(String),
    /// IO error
    IoError(String),
    /// Configuration error
    ConfigError(String),
}

impl std::fmt::Display for ParserError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ParserError::UnsupportedLanguage(lang) => {
                write!(f, "Unsupported language: {}", lang)
            }
            ParserError::ParseError(msg) => write!(f, "Parse error: {}", msg),
            ParserError::InvalidUtf8(msg) => write!(f, "Invalid UTF-8: {}", msg),
            ParserError::IoError(msg) => write!(f, "IO error: {}", msg),
            ParserError::ConfigError(msg) => write!(f, "Configuration error: {}", msg),
        }
    }
}

impl std::error::Error for ParserError {}

/// Result type for parser operations
pub type ParserResult<T> = Result<T, ParserError>;

/// GitLab Parser Adapter
///
/// Main entry point for parsing source files using gitlab-code-parser.
///
/// ## Usage
///
/// ```rust,ignore
/// let adapter = GitLabParserAdapter::new();
///
/// // Parse a single file
/// let result = adapter.parse_file(
///     Path::new("example.py"),
///     b"def hello(): pass",
///     "python"
/// )?;
///
/// // Parse with auto-detected language
/// let result = adapter.parse_file_auto(
///     Path::new("example.py"),
///     b"def hello(): pass"
/// )?;
/// ```
pub struct GitLabParserAdapter {
    // TODO: Add rule managers cache when gitlab-parser is integrated
    // rule_managers: HashMap<SupportedLanguage, RuleManager>,
    _initialized: bool,
}

impl GitLabParserAdapter {
    /// Create a new GitLab parser adapter
    ///
    /// # Panics
    ///
    /// Currently does not panic, but may in the future if initialization fails.
    pub fn new() -> Self {
        // TODO: Initialize rule managers for each language
        // let mut rule_managers = HashMap::new();
        // for lang in SupportedLanguage::all() {
        //     if let Ok(manager) = RuleManager::new(lang) {
        //         rule_managers.insert(lang, manager);
        //     }
        // }

        Self {
            // rule_managers,
            _initialized: true,
        }
    }

    /// Check if a language is supported
    pub fn supports_language(&self, language: &str) -> bool {
        SupportedLanguage::from_str(language).is_some()
    }

    /// Get list of supported languages
    pub fn supported_languages(&self) -> Vec<&'static str> {
        vec![
            "python", "java", "kotlin", "typescript", "javascript", "ruby", "csharp", "rust",
        ]
    }

    /// Parse a file with explicitly specified language
    ///
    /// # Arguments
    ///
    /// * `file_path` - Path to the source file (used for FQN generation)
    /// * `source` - Source code as bytes
    /// * `language` - Programming language name
    ///
    /// # Returns
    ///
    /// Returns a `UnifiedParseResult` containing all definitions, imports, and references.
    ///
    /// # Errors
    ///
    /// Returns an error if:
    /// - The language is not supported
    /// - The source is not valid UTF-8
    /// - Parsing fails
    pub fn parse_file(
        &self,
        file_path: &Path,
        source: &[u8],
        language: &str,
    ) -> ParserResult<UnifiedParseResult> {
        let source_str = std::str::from_utf8(source)
            .map_err(|e| ParserError::InvalidUtf8(e.to_string()))?;

        let lang = SupportedLanguage::from_str(language)
            .ok_or_else(|| ParserError::UnsupportedLanguage(language.to_string()))?;

        self.parse_internal(file_path, source_str, lang)
    }

    /// Parse a file with auto-detected language
    ///
    /// Language is detected from file extension.
    pub fn parse_file_auto(
        &self,
        file_path: &Path,
        source: &[u8],
    ) -> ParserResult<UnifiedParseResult> {
        let source_str = std::str::from_utf8(source)
            .map_err(|e| ParserError::InvalidUtf8(e.to_string()))?;

        let lang = SupportedLanguage::from_path(file_path)
            .ok_or_else(|| {
                ParserError::UnsupportedLanguage(format!(
                    "Cannot detect language from path: {:?}",
                    file_path
                ))
            })?;

        self.parse_internal(file_path, source_str, lang)
    }

    /// Internal parse implementation
    ///
    /// # STUB IMPLEMENTATION
    ///
    /// This is currently a stub that returns empty results.
    /// The actual implementation will be added when gitlab-code-parser is integrated.
    fn parse_internal(
        &self,
        file_path: &Path,
        _source: &str,
        lang: SupportedLanguage,
    ) -> ParserResult<UnifiedParseResult> {
        let file_path_str = file_path.to_string_lossy().to_string();

        // TODO: Actual implementation when gitlab-parser is integrated
        //
        // The implementation will follow this pattern:
        //
        // 1. Get or create parser for language
        //    let parser = GenericParser::default_for_language(lang);
        //
        // 2. Parse the source
        //    let parse_result = parser.parse(source, file_path.to_str())?;
        //
        // 3. Get rule manager and run rules
        //    let rule_manager = self.rule_managers.get(&lang)?;
        //    let matches = run_rules(&parse_result.ast, file_path.to_str(), rule_manager);
        //
        // 4. Run language-specific analyzer
        //    let analyzer = match lang {
        //        SupportedLanguage::Python => PythonAnalyzer::new(),
        //        SupportedLanguage::Java => JavaAnalyzer::new(),
        //        // ...
        //    };
        //    let analysis = analyzer.analyze(&matches, &parse_result)?;
        //
        // 5. Convert to unified result
        //    convert_analysis_result(file_path, lang, analysis)

        // For now, return empty result
        Ok(UnifiedParseResult::new(file_path_str, lang.as_str().to_string()))
    }

    // =========================================================================
    // Language-specific parsing (STUBS)
    // =========================================================================

    /// Parse Python source code
    ///
    /// # STUB
    ///
    /// TODO: Implement using PythonAnalyzer from gitlab-code-parser
    #[allow(dead_code)]
    fn parse_python(
        &self,
        file_path: &Path,
        _source: &str,
    ) -> ParserResult<UnifiedParseResult> {
        // TODO: Implement
        //
        // let parser = GenericParser::default_for_language(SupportedLanguage::Python);
        // let parse_result = parser.parse(source, file_path.to_str())?;
        //
        // let rule_manager = self.rule_managers.get(&SupportedLanguage::Python)?;
        // let matches = run_rules(&parse_result.ast, file_path.to_str(), rule_manager);
        //
        // let analyzer = PythonAnalyzer::new();
        // let analysis = analyzer.analyze(&matches, &parse_result)?;
        //
        // let definitions = analysis.definitions.iter().map(|def| {
        //     let fqn_str = python_fqn_to_string(&def.fqn);
        //     let mapped = map_python_definition_type(&def.definition_type);
        //     UnifiedDefinition {
        //         fqn: fqn_str,
        //         name: def.name.clone(),
        //         definition_type: mapped.definition_type.as_str().to_string(),
        //         ...
        //     }
        // }).collect();

        Ok(UnifiedParseResult::new(
            file_path.to_string_lossy().to_string(),
            "python".to_string(),
        ))
    }

    /// Parse Java source code
    ///
    /// # STUB
    #[allow(dead_code)]
    fn parse_java(
        &self,
        file_path: &Path,
        _source: &str,
    ) -> ParserResult<UnifiedParseResult> {
        Ok(UnifiedParseResult::new(
            file_path.to_string_lossy().to_string(),
            "java".to_string(),
        ))
    }

    /// Parse Kotlin source code
    ///
    /// # STUB
    #[allow(dead_code)]
    fn parse_kotlin(
        &self,
        file_path: &Path,
        _source: &str,
    ) -> ParserResult<UnifiedParseResult> {
        Ok(UnifiedParseResult::new(
            file_path.to_string_lossy().to_string(),
            "kotlin".to_string(),
        ))
    }

    /// Parse TypeScript/JavaScript source code
    ///
    /// # STUB
    #[allow(dead_code)]
    fn parse_typescript(
        &self,
        file_path: &Path,
        _source: &str,
    ) -> ParserResult<UnifiedParseResult> {
        let lang = if file_path.extension().map(|e| e.to_str()) == Some(Some("js"))
            || file_path.extension().map(|e| e.to_str()) == Some(Some("jsx"))
        {
            "javascript"
        } else {
            "typescript"
        };

        Ok(UnifiedParseResult::new(
            file_path.to_string_lossy().to_string(),
            lang.to_string(),
        ))
    }

    /// Parse Ruby source code
    ///
    /// # STUB
    #[allow(dead_code)]
    fn parse_ruby(
        &self,
        file_path: &Path,
        _source: &str,
    ) -> ParserResult<UnifiedParseResult> {
        Ok(UnifiedParseResult::new(
            file_path.to_string_lossy().to_string(),
            "ruby".to_string(),
        ))
    }

    /// Parse C# source code
    ///
    /// # STUB
    #[allow(dead_code)]
    fn parse_csharp(
        &self,
        file_path: &Path,
        _source: &str,
    ) -> ParserResult<UnifiedParseResult> {
        Ok(UnifiedParseResult::new(
            file_path.to_string_lossy().to_string(),
            "csharp".to_string(),
        ))
    }

    /// Parse Rust source code
    ///
    /// # STUB
    #[allow(dead_code)]
    fn parse_rust(
        &self,
        file_path: &Path,
        _source: &str,
    ) -> ParserResult<UnifiedParseResult> {
        Ok(UnifiedParseResult::new(
            file_path.to_string_lossy().to_string(),
            "rust".to_string(),
        ))
    }
}

impl Default for GitLabParserAdapter {
    fn default() -> Self {
        Self::new()
    }
}

// =============================================================================
// Conversion Utilities (for future use)
// =============================================================================

/// Convert gitlab-parser analysis result to unified result
///
/// This function will be used when the actual integration is implemented.
#[allow(dead_code)]
fn convert_definition(
    file_path: &str,
    language: &str,
    name: String,
    definition_type: &str,
    fqn_parts: &[String],
    start_line: u32,
    end_line: u32,
    start_byte: u32,
    end_byte: u32,
) -> Option<UnifiedDefinition> {
    let mapped = type_mapping::map_definition_type(language, definition_type);
    if mapped.skip {
        return None;
    }

    let fqn = if fqn_parts.is_empty() {
        fqn_converter::build_full_fqn(file_path, &name, language)
    } else {
        fqn_converter::parts_to_fqn_owned(fqn_parts)
    };

    let parent_fqn = fqn_converter::get_parent_fqn(&fqn);

    Some(UnifiedDefinition {
        fqn,
        name,
        definition_type: mapped.definition_type.as_str().to_string(),
        start_line,
        end_line,
        start_byte,
        end_byte,
        parent_fqn,
        modifiers: Vec::new(),
        docstring: None,
        return_type: None,
        parameters: Vec::new(),
        super_types: Vec::new(),
        decorators: Vec::new(),
        is_async: mapped.is_async,
        is_static: false,
        is_abstract: false,
    })
}

/// Convert gitlab-parser import to unified import
#[allow(dead_code)]
fn convert_import(
    language: &str,
    import_type: &str,
    import_path: String,
    name: Option<String>,
    alias: Option<String>,
    start_line: u32,
    end_line: u32,
    start_byte: u32,
    end_byte: u32,
) -> UnifiedImport {
    let normalized_type = type_mapping::map_import_type(language, import_type);
    let is_relative = import_path.starts_with('.');
    let is_wildcard = normalized_type.contains("wildcard");

    UnifiedImport {
        import_type: normalized_type,
        import_path,
        name,
        alias,
        start_line,
        end_line,
        start_byte,
        end_byte,
        is_relative,
        is_wildcard,
    }
}

/// Convert gitlab-parser reference to unified reference
#[allow(dead_code)]
fn convert_reference(
    from_fqn: String,
    target_name: String,
    reference_type: &str,
    line: u32,
    column: u32,
    scope_fqn: Option<String>,
) -> UnifiedReference {
    let ref_type = match reference_type {
        "call" | "Call" => ReferenceType::Call,
        "attribute" | "Attribute" => ReferenceType::Attribute,
        "type" | "Type" => ReferenceType::Type,
        "inheritance" | "Inheritance" => ReferenceType::Inheritance,
        "constructor" | "Constructor" => ReferenceType::Constructor,
        _ => ReferenceType::Call,
    };

    // Parse target_name for chained calls
    let target_chain: Vec<String> = if target_name.contains('.') {
        target_name.split('.').map(|s| s.to_string()).collect()
    } else {
        vec![target_name.clone()]
    };

    UnifiedReference {
        from_fqn,
        target_name,
        target_chain,
        reference_type: ref_type,
        line,
        column,
        scope_fqn,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_supported_language_from_str() {
        assert_eq!(
            SupportedLanguage::from_str("python"),
            Some(SupportedLanguage::Python)
        );
        assert_eq!(
            SupportedLanguage::from_str("PYTHON"),
            Some(SupportedLanguage::Python)
        );
        assert_eq!(
            SupportedLanguage::from_str("py"),
            Some(SupportedLanguage::Python)
        );
        assert_eq!(SupportedLanguage::from_str("unknown"), None);
    }

    #[test]
    fn test_supported_language_from_extension() {
        assert_eq!(
            SupportedLanguage::from_extension("py"),
            Some(SupportedLanguage::Python)
        );
        assert_eq!(
            SupportedLanguage::from_extension("java"),
            Some(SupportedLanguage::Java)
        );
        assert_eq!(
            SupportedLanguage::from_extension("ts"),
            Some(SupportedLanguage::TypeScript)
        );
        assert_eq!(SupportedLanguage::from_extension("txt"), None);
    }

    #[test]
    fn test_supported_language_from_path() {
        assert_eq!(
            SupportedLanguage::from_path(Path::new("test.py")),
            Some(SupportedLanguage::Python)
        );
        assert_eq!(
            SupportedLanguage::from_path(Path::new("src/Main.java")),
            Some(SupportedLanguage::Java)
        );
        assert_eq!(SupportedLanguage::from_path(Path::new("README.md")), None);
    }

    #[test]
    fn test_adapter_creation() {
        let adapter = GitLabParserAdapter::new();
        assert!(adapter.supports_language("python"));
        assert!(adapter.supports_language("java"));
        assert!(!adapter.supports_language("cobol"));
    }

    #[test]
    fn test_adapter_parse_file() {
        let adapter = GitLabParserAdapter::new();

        let result = adapter.parse_file(
            Path::new("test.py"),
            b"def hello(): pass",
            "python",
        );
        assert!(result.is_ok());

        let parse_result = result.unwrap();
        assert_eq!(parse_result.language, "python");
        assert!(parse_result.file_path.contains("test.py"));
    }

    #[test]
    fn test_adapter_parse_file_auto() {
        let adapter = GitLabParserAdapter::new();

        let result = adapter.parse_file_auto(
            Path::new("test.py"),
            b"class MyClass: pass",
        );
        assert!(result.is_ok());
        assert_eq!(result.unwrap().language, "python");

        let result = adapter.parse_file_auto(
            Path::new("Main.java"),
            b"public class Main {}",
        );
        assert!(result.is_ok());
        assert_eq!(result.unwrap().language, "java");
    }

    #[test]
    fn test_adapter_unsupported_language() {
        let adapter = GitLabParserAdapter::new();

        let result = adapter.parse_file(
            Path::new("test.cob"),
            b"IDENTIFICATION DIVISION.",
            "cobol",
        );
        assert!(result.is_err());
        match result {
            Err(ParserError::UnsupportedLanguage(lang)) => {
                assert_eq!(lang, "cobol");
            }
            _ => panic!("Expected UnsupportedLanguage error"),
        }
    }

    #[test]
    fn test_convert_definition() {
        let def = convert_definition(
            "src/utils/helpers.py",
            "python",
            "my_func".to_string(),
            "Function",
            &["src".to_string(), "utils".to_string(), "helpers".to_string(), "my_func".to_string()],
            10,
            20,
            100,
            300,
        );

        assert!(def.is_some());
        let def = def.unwrap();
        assert_eq!(def.name, "my_func");
        assert_eq!(def.definition_type, "Function");
        assert_eq!(def.fqn, "src.utils.helpers.my_func");
        assert_eq!(def.parent_fqn, Some("src.utils.helpers".to_string()));
    }

    #[test]
    fn test_convert_definition_skip() {
        let def = convert_definition(
            "test.py",
            "python",
            "local_var".to_string(),
            "LocalVariable",
            &[],
            1,
            1,
            0,
            10,
        );

        // LocalVariable should be skipped
        assert!(def.is_none());
    }

    #[test]
    fn test_convert_import() {
        let import = convert_import(
            "python",
            "FromImport",
            "os.path".to_string(),
            Some("join".to_string()),
            None,
            1,
            1,
            0,
            20,
        );

        assert_eq!(import.import_type, "from_import");
        assert_eq!(import.import_path, "os.path");
        assert_eq!(import.name, Some("join".to_string()));
        assert!(!import.is_relative);
        assert!(!import.is_wildcard);
    }

    #[test]
    fn test_convert_reference() {
        let reference = convert_reference(
            "module.caller".to_string(),
            "helper.do_something".to_string(),
            "call",
            10,
            5,
            Some("module.caller".to_string()),
        );

        assert_eq!(reference.reference_type, ReferenceType::Call);
        assert_eq!(reference.target_chain, vec!["helper", "do_something"]);
    }
}
