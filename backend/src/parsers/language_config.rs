//! Language configuration and metadata for parser support.
//!
//! This module defines language-specific configurations including:
//! - File extensions and detection
//! - Node types for AST traversal
//! - FQN (Fully Qualified Name) resolution rules
//! - Language family groupings

use std::collections::HashSet;
use std::path::Path;

/// Supported programming languages.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Language {
    Python,
    JavaScript,
    TypeScript,
    Java,
    Cpp,
    C,
    Go,
    Rust,
    Ruby,
    Php,
    CSharp,
    Kotlin,
    Swift,
    Scala,
    Bash,
    Html,
}

impl Language {
    /// Get all supported languages.
    pub fn all() -> &'static [Language] {
        &[
            Language::Python,
            Language::JavaScript,
            Language::TypeScript,
            Language::Java,
            Language::Cpp,
            Language::C,
            Language::Go,
            Language::Rust,
            Language::Ruby,
            Language::Php,
            Language::CSharp,
            Language::Kotlin,
            Language::Swift,
            Language::Scala,
            Language::Bash,
            Language::Html,
        ]
    }

    /// Get language name as string.
    pub fn name(&self) -> &'static str {
        match self {
            Language::Python => "python",
            Language::JavaScript => "javascript",
            Language::TypeScript => "typescript",
            Language::Java => "java",
            Language::Cpp => "cpp",
            Language::C => "c",
            Language::Go => "go",
            Language::Rust => "rust",
            Language::Ruby => "ruby",
            Language::Php => "php",
            Language::CSharp => "csharp",
            Language::Kotlin => "kotlin",
            Language::Swift => "swift",
            Language::Scala => "scala",
            Language::Bash => "bash",
            Language::Html => "html",
        }
    }

    /// Get display name for UI.
    pub fn display_name(&self) -> &'static str {
        match self {
            Language::Python => "Python",
            Language::JavaScript => "JavaScript",
            Language::TypeScript => "TypeScript",
            Language::Java => "Java",
            Language::Cpp => "C++",
            Language::C => "C",
            Language::Go => "Go",
            Language::Rust => "Rust",
            Language::Ruby => "Ruby",
            Language::Php => "PHP",
            Language::CSharp => "C#",
            Language::Kotlin => "Kotlin",
            Language::Swift => "Swift",
            Language::Scala => "Scala",
            Language::Bash => "Bash/Shell",
            Language::Html => "HTML",
        }
    }

    /// Get file extensions associated with this language.
    pub fn extensions(&self) -> &'static [&'static str] {
        match self {
            Language::Python => &["py", "pyw", "pyi"],
            Language::JavaScript => &["js", "mjs", "cjs", "jsx"],
            Language::TypeScript => &["ts", "mts", "cts", "tsx"],
            Language::Java => &["java"],
            Language::Cpp => &["cpp", "cxx", "cc", "hpp", "hxx"],
            Language::C => &["c", "h"],
            Language::Go => &["go"],
            Language::Rust => &["rs"],
            Language::Ruby => &["rb", "rake", "gemspec", "ru"],
            Language::Php => &["php", "phtml", "php3", "php4", "php5", "phps"],
            Language::CSharp => &["cs", "csx"],
            Language::Kotlin => &["kt", "kts"],
            Language::Swift => &["swift"],
            Language::Scala => &["scala", "sc", "sbt"],
            Language::Bash => &["sh", "bash", "zsh", "ksh"],
            Language::Html => &["html", "htm", "xhtml"],
        }
    }

    /// Detect language from file path.
    pub fn from_path(path: &Path) -> Option<Language> {
        let ext = path.extension()?.to_str()?;
        Self::from_extension(ext)
    }

    /// Detect language from file extension.
    pub fn from_extension(ext: &str) -> Option<Language> {
        let ext_lower = ext.to_lowercase();
        for lang in Self::all() {
            if lang.extensions().contains(&ext_lower.as_str()) {
                return Some(*lang);
            }
        }
        None
    }

    /// Get the language family (for shared node types).
    pub fn family(&self) -> LanguageFamily {
        match self {
            Language::Python | Language::Ruby => LanguageFamily::Scripting,
            Language::JavaScript | Language::TypeScript => LanguageFamily::JsFamily,
            Language::Java | Language::Kotlin | Language::Scala => LanguageFamily::Jvm,
            Language::Cpp | Language::C | Language::Go | Language::Rust => LanguageFamily::Systems,
            Language::Php => LanguageFamily::Scripting,
            Language::CSharp => LanguageFamily::DotNet,
            Language::Swift => LanguageFamily::Apple,
            Language::Bash => LanguageFamily::Shell,
            Language::Html => LanguageFamily::Markup,
        }
    }
}

impl std::fmt::Display for Language {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.name())
    }
}

impl std::str::FromStr for Language {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "python" | "py" => Ok(Language::Python),
            "javascript" | "js" => Ok(Language::JavaScript),
            "typescript" | "ts" => Ok(Language::TypeScript),
            "java" => Ok(Language::Java),
            "cpp" | "c++" | "cxx" => Ok(Language::Cpp),
            "c" => Ok(Language::C),
            "go" | "golang" => Ok(Language::Go),
            "rust" | "rs" => Ok(Language::Rust),
            "ruby" | "rb" => Ok(Language::Ruby),
            "php" => Ok(Language::Php),
            "csharp" | "c#" | "cs" => Ok(Language::CSharp),
            "kotlin" | "kt" => Ok(Language::Kotlin),
            "swift" => Ok(Language::Swift),
            "scala" => Ok(Language::Scala),
            "bash" | "sh" | "shell" => Ok(Language::Bash),
            "html" | "htm" => Ok(Language::Html),
            _ => Err(format!("Unknown language: {}", s)),
        }
    }
}

/// Language family groupings for shared behavior.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LanguageFamily {
    /// Python, Ruby, PHP - dynamic typing, closures
    Scripting,
    /// JavaScript, TypeScript - ES6 modules, CommonJS
    JsFamily,
    /// Java, Kotlin, Scala - OOP with interfaces
    Jvm,
    /// C++, C, Rust, Go - systems programming
    Systems,
    /// C# - .NET ecosystem
    DotNet,
    /// Swift - Apple ecosystem
    Apple,
    /// Bash, shell scripts
    Shell,
    /// HTML, XML, etc. - markup languages
    Markup,
}

// =============================================================================
// AST Node Type Constants
// =============================================================================

/// Node types for function declarations.
pub mod function_types {
    pub const BASIC: &[&str] = &["function_declaration", "function_definition"];
    
    pub const LAMBDA: &[&str] = &[
        "lambda_expression",
        "arrow_function",
        "anonymous_function",
        "closure_expression",
    ];
    
    pub const METHOD: &[&str] = &[
        "method_declaration",
        "method_definition",
        "constructor_declaration",
        "destructor_declaration",
    ];
    
    pub const TEMPLATE: &[&str] = &[
        "template_declaration",
        "function_signature_item",
        "function_signature",
    ];
    
    pub const GENERATOR: &[&str] = &[
        "generator_function_declaration",
        "function_expression",
    ];
}

/// Node types for class/type declarations.
pub mod class_types {
    pub const BASIC: &[&str] = &["class_declaration", "class_definition"];
    
    pub const STRUCT: &[&str] = &[
        "struct_declaration",
        "struct_specifier",
        "struct_item",
    ];
    
    pub const INTERFACE: &[&str] = &[
        "interface_declaration",
        "trait_declaration",
        "trait_item",
    ];
    
    pub const ENUM: &[&str] = &[
        "enum_declaration",
        "enum_item",
        "enum_specifier",
    ];
    
    pub const TYPE_ALIAS: &[&str] = &[
        "type_alias_declaration",
        "type_item",
    ];
}

/// Node types for function/method calls.
pub mod call_types {
    pub const BASIC: &[&str] = &["call_expression", "function_call"];
    
    pub const METHOD: &[&str] = &[
        "method_invocation",
        "member_call_expression",
        "field_expression",
    ];
    
    pub const SPECIAL: &[&str] = &[
        "new_expression",
        "delete_expression",
        "macro_invocation",
    ];
}

/// Node types for imports.
pub mod import_types {
    pub const STANDARD: &[&str] = &["import_declaration", "import_statement"];
    
    pub const FROM: &[&str] = &["import_from_statement"];
    
    pub const MODULE: &[&str] = &["lexical_declaration", "export_statement"];
    
    pub const INCLUDE: &[&str] = &["preproc_include"];
}

// =============================================================================
// Language-Specific Configuration
// =============================================================================

/// Configuration for a specific language.
#[derive(Debug, Clone)]
pub struct LanguageConfig {
    /// The language this config is for.
    pub language: Language,
    
    /// Node types that define a scope (class, namespace, module).
    pub scope_node_types: HashSet<&'static str>,
    
    /// Node types that represent functions/methods.
    pub function_node_types: HashSet<&'static str>,
    
    /// Node types that represent classes/types.
    pub class_node_types: HashSet<&'static str>,
    
    /// Node types for call expressions.
    pub call_node_types: HashSet<&'static str>,
    
    /// Node types for imports.
    pub import_node_types: HashSet<&'static str>,
    
    /// Entry point file names (e.g., __init__.py, mod.rs).
    pub entry_point_files: Vec<&'static str>,
    
    /// Comment prefixes for doc comments.
    pub doc_comment_prefix: &'static str,
}

impl LanguageConfig {
    /// Get configuration for Python.
    pub fn python() -> Self {
        Self {
            language: Language::Python,
            scope_node_types: HashSet::from(["class_definition", "module"]),
            function_node_types: HashSet::from([
                "function_definition",
                "lambda",
            ]),
            class_node_types: HashSet::from(["class_definition"]),
            call_node_types: HashSet::from([
                "call",
                "attribute",
            ]),
            import_node_types: HashSet::from([
                "import_statement",
                "import_from_statement",
            ]),
            entry_point_files: vec!["__init__.py", "__main__.py"],
            doc_comment_prefix: "\"\"\"",
        }
    }

    /// Get configuration for JavaScript.
    pub fn javascript() -> Self {
        Self {
            language: Language::JavaScript,
            scope_node_types: HashSet::from([
                "class_declaration",
                "class",
                "program",
            ]),
            function_node_types: HashSet::from([
                "function_declaration",
                "function_expression",
                "arrow_function",
                "method_definition",
                "generator_function_declaration",
            ]),
            class_node_types: HashSet::from([
                "class_declaration",
                "class",
            ]),
            call_node_types: HashSet::from([
                "call_expression",
                "new_expression",
            ]),
            import_node_types: HashSet::from([
                "import_statement",
                "lexical_declaration",
                "export_statement",
            ]),
            entry_point_files: vec!["index.js", "main.js"],
            doc_comment_prefix: "/**",
        }
    }

    /// Get configuration for TypeScript.
    pub fn typescript() -> Self {
        Self {
            language: Language::TypeScript,
            scope_node_types: HashSet::from([
                "class_declaration",
                "interface_declaration",
                "namespace_definition",
                "program",
            ]),
            function_node_types: HashSet::from([
                "function_declaration",
                "function_expression",
                "arrow_function",
                "method_definition",
                "method_signature",
                "generator_function_declaration",
            ]),
            class_node_types: HashSet::from([
                "class_declaration",
                "interface_declaration",
                "type_alias_declaration",
                "enum_declaration",
            ]),
            call_node_types: HashSet::from([
                "call_expression",
                "new_expression",
            ]),
            import_node_types: HashSet::from([
                "import_statement",
                "lexical_declaration",
                "export_statement",
            ]),
            entry_point_files: vec!["index.ts", "main.ts"],
            doc_comment_prefix: "/**",
        }
    }

    /// Get configuration for Java.
    pub fn java() -> Self {
        Self {
            language: Language::Java,
            scope_node_types: HashSet::from([
                "class_declaration",
                "interface_declaration",
                "enum_declaration",
                "program",
            ]),
            function_node_types: HashSet::from([
                "method_declaration",
                "constructor_declaration",
                "lambda_expression",
            ]),
            class_node_types: HashSet::from([
                "class_declaration",
                "interface_declaration",
                "enum_declaration",
                "record_declaration",
            ]),
            call_node_types: HashSet::from([
                "method_invocation",
                "object_creation_expression",
            ]),
            import_node_types: HashSet::from([
                "import_declaration",
            ]),
            entry_point_files: vec!["Main.java", "Application.java"],
            doc_comment_prefix: "/**",
        }
    }

    /// Get configuration for C++.
    pub fn cpp() -> Self {
        Self {
            language: Language::Cpp,
            scope_node_types: HashSet::from([
                "class_specifier",
                "struct_specifier",
                "namespace_definition",
                "translation_unit",
            ]),
            function_node_types: HashSet::from([
                "function_definition",
                "function_declarator",
                "lambda_expression",
            ]),
            class_node_types: HashSet::from([
                "class_specifier",
                "struct_specifier",
                "enum_specifier",
            ]),
            call_node_types: HashSet::from([
                "call_expression",
                "new_expression",
            ]),
            import_node_types: HashSet::from([
                "preproc_include",
            ]),
            entry_point_files: vec!["main.cpp", "main.cc"],
            doc_comment_prefix: "///",
        }
    }

    /// Get configuration for C.
    pub fn c() -> Self {
        Self {
            language: Language::C,
            scope_node_types: HashSet::from([
                "struct_specifier",
                "translation_unit",
            ]),
            function_node_types: HashSet::from([
                "function_definition",
                "function_declarator",
            ]),
            class_node_types: HashSet::from([
                "struct_specifier",
                "enum_specifier",
                "union_specifier",
            ]),
            call_node_types: HashSet::from([
                "call_expression",
            ]),
            import_node_types: HashSet::from([
                "preproc_include",
            ]),
            entry_point_files: vec!["main.c"],
            doc_comment_prefix: "/**",
        }
    }

    /// Get configuration for Go.
    pub fn go() -> Self {
        Self {
            language: Language::Go,
            scope_node_types: HashSet::from([
                "type_declaration",
                "source_file",
            ]),
            function_node_types: HashSet::from([
                "function_declaration",
                "method_declaration",
                "func_literal",
            ]),
            class_node_types: HashSet::from([
                "type_declaration",
            ]),
            call_node_types: HashSet::from([
                "call_expression",
            ]),
            import_node_types: HashSet::from([
                "import_declaration",
            ]),
            entry_point_files: vec!["main.go"],
            doc_comment_prefix: "//",
        }
    }

    /// Get configuration for Rust.
    pub fn rust() -> Self {
        Self {
            language: Language::Rust,
            scope_node_types: HashSet::from([
                "struct_item",
                "enum_item",
                "impl_item",
                "trait_item",
                "mod_item",
                "source_file",
            ]),
            function_node_types: HashSet::from([
                "function_item",
                "closure_expression",
            ]),
            class_node_types: HashSet::from([
                "struct_item",
                "enum_item",
                "trait_item",
            ]),
            call_node_types: HashSet::from([
                "call_expression",
                "macro_invocation",
            ]),
            import_node_types: HashSet::from([
                "use_declaration",
            ]),
            entry_point_files: vec!["main.rs", "lib.rs", "mod.rs"],
            doc_comment_prefix: "///",
        }
    }

    /// Get configuration for Ruby.
    pub fn ruby() -> Self {
        Self {
            language: Language::Ruby,
            scope_node_types: HashSet::from([
                "class",
                "module",
                "program",
            ]),
            function_node_types: HashSet::from([
                "method",
                "singleton_method",
                "lambda",
                "block",
            ]),
            class_node_types: HashSet::from([
                "class",
                "module",
            ]),
            call_node_types: HashSet::from([
                "call",
                "method_call",
            ]),
            import_node_types: HashSet::from([
                "require",
                "require_relative",
            ]),
            entry_point_files: vec!["main.rb", "app.rb"],
            doc_comment_prefix: "#",
        }
    }

    /// Get configuration for PHP.
    pub fn php() -> Self {
        Self {
            language: Language::Php,
            scope_node_types: HashSet::from([
                "class_declaration",
                "interface_declaration",
                "trait_declaration",
                "namespace_definition",
                "program",
            ]),
            function_node_types: HashSet::from([
                "function_definition",
                "method_declaration",
                "anonymous_function_creation_expression",
                "arrow_function",
            ]),
            class_node_types: HashSet::from([
                "class_declaration",
                "interface_declaration",
                "trait_declaration",
                "enum_declaration",
            ]),
            call_node_types: HashSet::from([
                "function_call_expression",
                "member_call_expression",
                "object_creation_expression",
            ]),
            import_node_types: HashSet::from([
                "namespace_use_declaration",
                "require_expression",
                "require_once_expression",
                "include_expression",
            ]),
            entry_point_files: vec!["index.php", "app.php"],
            doc_comment_prefix: "/**",
        }
    }

    /// Get configuration for C#.
    pub fn csharp() -> Self {
        Self {
            language: Language::CSharp,
            scope_node_types: HashSet::from([
                "class_declaration",
                "interface_declaration",
                "struct_declaration",
                "namespace_declaration",
                "compilation_unit",
            ]),
            function_node_types: HashSet::from([
                "method_declaration",
                "constructor_declaration",
                "lambda_expression",
                "local_function_statement",
            ]),
            class_node_types: HashSet::from([
                "class_declaration",
                "interface_declaration",
                "struct_declaration",
                "enum_declaration",
                "record_declaration",
            ]),
            call_node_types: HashSet::from([
                "invocation_expression",
                "object_creation_expression",
            ]),
            import_node_types: HashSet::from([
                "using_directive",
            ]),
            entry_point_files: vec!["Program.cs", "Main.cs"],
            doc_comment_prefix: "///",
        }
    }

    /// Get configuration for Kotlin.
    pub fn kotlin() -> Self {
        Self {
            language: Language::Kotlin,
            scope_node_types: HashSet::from([
                "class_declaration",
                "object_declaration",
                "interface_declaration",
                "source_file",
            ]),
            function_node_types: HashSet::from([
                "function_declaration",
                "anonymous_function",
                "lambda_literal",
            ]),
            class_node_types: HashSet::from([
                "class_declaration",
                "object_declaration",
                "interface_declaration",
                "enum_class_body",
            ]),
            call_node_types: HashSet::from([
                "call_expression",
            ]),
            import_node_types: HashSet::from([
                "import_header",
            ]),
            entry_point_files: vec!["Main.kt", "Application.kt"],
            doc_comment_prefix: "/**",
        }
    }

    /// Get configuration for Swift.
    pub fn swift() -> Self {
        Self {
            language: Language::Swift,
            scope_node_types: HashSet::from([
                "class_declaration",
                "struct_declaration",
                "protocol_declaration",
                "extension_declaration",
                "source_file",
            ]),
            function_node_types: HashSet::from([
                "function_declaration",
                "initializer_declaration",
                "closure_expression",
            ]),
            class_node_types: HashSet::from([
                "class_declaration",
                "struct_declaration",
                "protocol_declaration",
                "enum_declaration",
            ]),
            call_node_types: HashSet::from([
                "call_expression",
            ]),
            import_node_types: HashSet::from([
                "import_declaration",
            ]),
            entry_point_files: vec!["main.swift", "App.swift"],
            doc_comment_prefix: "///",
        }
    }

    /// Get configuration for Scala.
    pub fn scala() -> Self {
        Self {
            language: Language::Scala,
            scope_node_types: HashSet::from([
                "class_definition",
                "object_definition",
                "trait_definition",
                "compilation_unit",
            ]),
            function_node_types: HashSet::from([
                "function_definition",
                "lambda_expression",
            ]),
            class_node_types: HashSet::from([
                "class_definition",
                "object_definition",
                "trait_definition",
                "enum_definition",
            ]),
            call_node_types: HashSet::from([
                "call_expression",
            ]),
            import_node_types: HashSet::from([
                "import_declaration",
            ]),
            entry_point_files: vec!["Main.scala", "App.scala"],
            doc_comment_prefix: "/**",
        }
    }

    /// Get configuration for Bash/Shell.
    pub fn bash() -> Self {
        Self {
            language: Language::Bash,
            scope_node_types: HashSet::from([
                "program",
            ]),
            function_node_types: HashSet::from([
                "function_definition",
            ]),
            class_node_types: HashSet::from([]),  // Bash has no classes
            call_node_types: HashSet::from([
                "command",
                "command_substitution",
            ]),
            import_node_types: HashSet::from([
                "command",  // source/. commands
            ]),
            entry_point_files: vec!["main.sh", "install.sh", "setup.sh"],
            doc_comment_prefix: "#",
        }
    }

    /// Get configuration for HTML.
    pub fn html() -> Self {
        Self {
            language: Language::Html,
            scope_node_types: HashSet::from([
                "document",
            ]),
            function_node_types: HashSet::from([]),  // HTML has no functions
            class_node_types: HashSet::from([]),     // HTML has no classes
            call_node_types: HashSet::from([]),      // HTML has no function calls
            import_node_types: HashSet::from([
                "script_element",  // <script src="...">
                "style_element",   // <style>
            ]),
            entry_point_files: vec!["index.html", "default.html", "home.html"],
            doc_comment_prefix: "<!--",
        }
    }

    /// Get configuration for a language.
    pub fn for_language(lang: Language) -> Self {
        match lang {
            Language::Python => Self::python(),
            Language::JavaScript => Self::javascript(),
            Language::TypeScript => Self::typescript(),
            Language::Java => Self::java(),
            Language::Cpp => Self::cpp(),
            Language::C => Self::c(),
            Language::Go => Self::go(),
            Language::Rust => Self::rust(),
            Language::Ruby => Self::ruby(),
            Language::Php => Self::php(),
            Language::CSharp => Self::csharp(),
            Language::Kotlin => Self::kotlin(),
            Language::Swift => Self::swift(),
            Language::Scala => Self::scala(),
            Language::Bash => Self::bash(),
            Language::Html => Self::html(),
        }
    }

    /// Check if a node type is a function.
    pub fn is_function_node(&self, node_type: &str) -> bool {
        self.function_node_types.contains(node_type)
    }

    /// Check if a node type is a class/type.
    pub fn is_class_node(&self, node_type: &str) -> bool {
        self.class_node_types.contains(node_type)
    }

    /// Check if a node type creates a scope.
    pub fn is_scope_node(&self, node_type: &str) -> bool {
        self.scope_node_types.contains(node_type)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_language_from_extension() {
        assert_eq!(Language::from_extension("py"), Some(Language::Python));
        assert_eq!(Language::from_extension("js"), Some(Language::JavaScript));
        assert_eq!(Language::from_extension("ts"), Some(Language::TypeScript));
        assert_eq!(Language::from_extension("java"), Some(Language::Java));
        assert_eq!(Language::from_extension("cpp"), Some(Language::Cpp));
        assert_eq!(Language::from_extension("rs"), Some(Language::Rust));
        assert_eq!(Language::from_extension("unknown"), None);
    }

    #[test]
    fn test_language_from_path() {
        assert_eq!(
            Language::from_path(Path::new("/src/main.py")),
            Some(Language::Python)
        );
        assert_eq!(
            Language::from_path(Path::new("app.tsx")),
            Some(Language::TypeScript)
        );
    }

    #[test]
    fn test_language_family() {
        assert_eq!(Language::Python.family(), LanguageFamily::Scripting);
        assert_eq!(Language::JavaScript.family(), LanguageFamily::JsFamily);
        assert_eq!(Language::TypeScript.family(), LanguageFamily::JsFamily);
        assert_eq!(Language::Java.family(), LanguageFamily::Jvm);
        assert_eq!(Language::Rust.family(), LanguageFamily::Systems);
    }

    #[test]
    fn test_language_config_python() {
        let config = LanguageConfig::python();
        assert!(config.is_function_node("function_definition"));
        assert!(config.is_class_node("class_definition"));
        assert!(config.is_scope_node("module"));
    }

    #[test]
    fn test_language_config_java() {
        let config = LanguageConfig::java();
        assert!(config.is_function_node("method_declaration"));
        assert!(config.is_function_node("constructor_declaration"));
        assert!(config.is_class_node("interface_declaration"));
    }

    #[test]
    fn test_language_display() {
        assert_eq!(format!("{}", Language::Python), "python");
        assert_eq!(Language::Cpp.display_name(), "C++");
    }

    #[test]
    fn test_language_parse() {
        assert_eq!("python".parse::<Language>(), Ok(Language::Python));
        assert_eq!("c++".parse::<Language>(), Ok(Language::Cpp));
        assert!("unknown".parse::<Language>().is_err());
    }
}
