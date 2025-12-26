//! Thread-safe parser pool for Tree-sitter parsers.
//!
//! Tree-sitter parsers are NOT thread-safe, so we maintain a pool of
//! parser instances per language, with thread-local access.

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::Arc;

use tree_sitter::Parser;

use super::error::{ParserError, ParserResult};
use super::language_config::Language;

// Thread-local parser storage for per-thread parser instances.
thread_local! {
    static PARSERS: RefCell<HashMap<Language, Parser>> = RefCell::new(HashMap::new());
}

/// Thread-safe parser pool.
///
/// This struct provides access to Tree-sitter parsers in a thread-safe manner.
/// Each thread gets its own parser instance for each language.
#[derive(Debug, Clone, Default)]
pub struct ParserPool {
    /// Shared state (for future extensions like metrics).
    _inner: Arc<ParserPoolInner>,
}

#[derive(Debug, Default)]
struct ParserPoolInner {
    // Future: metrics, configuration, etc.
}

impl ParserPool {
    /// Create a new parser pool.
    pub fn new() -> Self {
        Self {
            _inner: Arc::new(ParserPoolInner::default()),
        }
    }

    /// Get or create a parser for the given language.
    fn get_or_create_parser(language: Language) -> ParserResult<()> {
        PARSERS.with(|parsers| {
            let mut parsers = parsers.borrow_mut();
            if !parsers.contains_key(&language) {
                let mut parser = Parser::new();
                let ts_lang = match language {
                    Language::Python => tree_sitter_python::LANGUAGE.into(),
                    Language::JavaScript => tree_sitter_javascript::LANGUAGE.into(),
                    Language::TypeScript => tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into(),
                    Language::Java => tree_sitter_java::LANGUAGE.into(),
                    Language::Cpp => tree_sitter_cpp::LANGUAGE.into(),
                    Language::C => tree_sitter_c::LANGUAGE.into(),
                    Language::Go => tree_sitter_go::LANGUAGE.into(),
                    Language::Rust => tree_sitter_rust::LANGUAGE.into(),
                    Language::Ruby => tree_sitter_ruby::LANGUAGE.into(),
                    Language::Php => tree_sitter_php::LANGUAGE_PHP.into(),
                    Language::CSharp => tree_sitter_c_sharp::LANGUAGE.into(),
                    Language::Kotlin => tree_sitter_kotlin_ng::LANGUAGE.into(),
                    Language::Swift => tree_sitter_swift::LANGUAGE.into(),
                    Language::Scala => tree_sitter_scala::LANGUAGE.into(),
                    Language::Bash => tree_sitter_bash::LANGUAGE.into(),
                    Language::Html => tree_sitter_html::LANGUAGE.into(),
                };
                parser
                    .set_language(&ts_lang)
                    .map_err(|e| ParserError::parse_failed(language.name(), e.to_string()))?;
                parsers.insert(language, parser);
            }
            Ok(())
        })
    }

    /// Parse source code with the appropriate parser for the language.
    ///
    /// This method is thread-safe - each thread gets its own parser instance.
    pub fn parse(&self, language: Language, source: &[u8]) -> ParserResult<tree_sitter::Tree> {
        Self::get_or_create_parser(language)?;

        PARSERS.with(|parsers| {
            let mut parsers = parsers.borrow_mut();
            let parser = parsers.get_mut(&language).unwrap();
            parser
                .parse(source, None)
                .ok_or_else(|| ParserError::parse_failed(language.name(), "Parser returned None"))
        })
    }

    /// Parse source code with an optional old tree for incremental parsing.
    ///
    /// When `old_tree` is provided and has been updated with `tree.edit()`,
    /// Tree-sitter can reuse unchanged subtrees for faster parsing.
    ///
    /// # Arguments
    ///
    /// * `language` - The programming language to parse
    /// * `source` - The source code bytes
    /// * `old_tree` - Optional previous tree (should have been edited with InputEdit)
    ///
    /// # Returns
    ///
    /// The parsed syntax tree, potentially reusing parts of the old tree.
    pub fn parse_with_old_tree(
        &self,
        language: Language,
        source: &[u8],
        old_tree: Option<&tree_sitter::Tree>,
    ) -> ParserResult<tree_sitter::Tree> {
        Self::get_or_create_parser(language)?;

        PARSERS.with(|parsers| {
            let mut parsers = parsers.borrow_mut();
            let parser = parsers.get_mut(&language).unwrap();
            parser
                .parse(source, old_tree)
                .ok_or_else(|| ParserError::parse_failed(language.name(), "Parser returned None"))
        })
    }

    /// Parse TypeScript with TSX support (for .tsx files).
    pub fn parse_tsx(&self, source: &[u8]) -> ParserResult<tree_sitter::Tree> {
        thread_local! {
            static TSX_PARSER: RefCell<Option<Parser>> = const { RefCell::new(None) };
        }

        TSX_PARSER.with(|parser| {
            let mut parser = parser.borrow_mut();
            let parser = parser.get_or_insert_with(|| {
                let mut p = Parser::new();
                let ts_lang: tree_sitter::Language = tree_sitter_typescript::LANGUAGE_TSX.into();
                p.set_language(&ts_lang).expect("Failed to set TSX language");
                p
            });

            parser
                .parse(source, None)
                .ok_or_else(|| ParserError::parse_failed("tsx", "Parser returned None"))
        })
    }

    /// Check if a language is supported.
    pub fn is_supported(&self, language: Language) -> bool {
        // All defined languages are supported
        Language::all().contains(&language)
    }

    /// Get supported languages.
    pub fn supported_languages(&self) -> &'static [Language] {
        Language::all()
    }

    /// Parse source code, detecting language from file path.
    pub fn parse_file(
        &self,
        path: &std::path::Path,
        source: &[u8],
    ) -> ParserResult<(tree_sitter::Tree, Language)> {
        let language = Language::from_path(path)
            .ok_or_else(|| ParserError::UnsupportedLanguage(
                path.extension()
                    .and_then(|e| e.to_str())
                    .unwrap_or("unknown")
                    .to_string(),
            ))?;

        // Handle .tsx files specially
        if path.extension().and_then(|e| e.to_str()) == Some("tsx") {
            let tree = self.parse_tsx(source)?;
            return Ok((tree, Language::TypeScript));
        }

        let tree = self.parse(language, source)?;
        Ok((tree, language))
    }
}

/// Parse result containing the tree and detected language.
#[derive(Debug)]
pub struct ParseResult {
    pub tree: tree_sitter::Tree,
    pub language: Language,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parser_pool_creation() {
        let pool = ParserPool::new();
        assert!(pool.is_supported(Language::Python));
        assert!(pool.is_supported(Language::Rust));
    }

    #[test]
    fn test_parse_python() {
        let pool = ParserPool::new();
        let source = b"def hello(): pass";
        let tree = pool.parse(Language::Python, source).unwrap();
        assert!(!tree.root_node().has_error());
        assert_eq!(tree.root_node().kind(), "module");
    }

    #[test]
    fn test_parse_javascript() {
        let pool = ParserPool::new();
        let source = b"function hello() { return 42; }";
        let tree = pool.parse(Language::JavaScript, source).unwrap();
        assert!(!tree.root_node().has_error());
        assert_eq!(tree.root_node().kind(), "program");
    }

    #[test]
    fn test_parse_java() {
        let pool = ParserPool::new();
        let source = b"public class Hello { public void greet() {} }";
        let tree = pool.parse(Language::Java, source).unwrap();
        assert!(!tree.root_node().has_error());
        assert_eq!(tree.root_node().kind(), "program");
    }

    #[test]
    fn test_parse_rust() {
        let pool = ParserPool::new();
        let source = b"fn main() { println!(\"Hello\"); }";
        let tree = pool.parse(Language::Rust, source).unwrap();
        assert!(!tree.root_node().has_error());
        assert_eq!(tree.root_node().kind(), "source_file");
    }

    #[test]
    fn test_parse_file_with_detection() {
        let pool = ParserPool::new();
        let path = std::path::Path::new("/src/main.py");
        let source = b"x = 42";
        let (tree, lang) = pool.parse_file(path, source).unwrap();
        assert_eq!(lang, Language::Python);
        assert!(!tree.root_node().has_error());
    }

    #[test]
    fn test_unsupported_extension() {
        let pool = ParserPool::new();
        let path = std::path::Path::new("/file.xyz");
        let result = pool.parse_file(path, b"code");
        assert!(result.is_err());
    }

    #[test]
    fn test_thread_safety() {
        use std::thread;

        let pool = ParserPool::new();
        let pool_clone = pool.clone();

        let handle = thread::spawn(move || {
            let source = b"def test(): pass";
            pool_clone.parse(Language::Python, source).unwrap()
        });

        let source = b"fn test() {}";
        let tree1 = pool.parse(Language::Rust, source).unwrap();
        let tree2 = handle.join().unwrap();

        assert!(!tree1.root_node().has_error());
        assert!(!tree2.root_node().has_error());
    }

    #[test]
    fn test_parser_reuse() {
        let pool = ParserPool::new();

        // Parse multiple times - parser should be reused
        for _ in 0..10 {
            let tree = pool.parse(Language::Python, b"x = 1").unwrap();
            assert!(!tree.root_node().has_error());
        }
    }
}
