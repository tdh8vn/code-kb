# Week 2: Parser Adapter (Python First)

## Mục tiêu
- Implement GitLabParserAdapter wrapper
- Create Python language adapter
- Implement DefinitionIndex (thay thế FunctionRegistryTrie)
- Write unit tests

---

## Task 2.1: Implement UnifiedParseResult

**File:** `backend/src/parser_adapter/unified_result.rs`

```rust
use crate::graph_schema_v2::{DefinitionNodeProps, ImportedSymbolNodeProps};

/// Unified result from parsing a single file
#[derive(Debug, Clone)]
pub struct UnifiedParseResult {
    pub file_path: String,
    pub language: String,
    pub definitions: Vec<DefinitionNodeProps>,
    pub imports: Vec<ImportedSymbolNodeProps>,
    pub references: Vec<UnresolvedReference>,
}

/// Reference that needs to be resolved in Phase 2
#[derive(Debug, Clone)]
pub struct UnresolvedReference {
    /// FQN of the caller (where the reference is made)
    pub from_fqn: String,
    /// Name being referenced (may be simple or qualified)
    pub target_name: String,
    /// For method chains: ["obj", "method1", "method2"]
    pub target_chain: Vec<String>,
    /// Type of reference
    pub reference_type: ReferenceType,
    /// Location
    pub line: i32,
    pub column: i32,
    /// Scope FQN (enclosing function/method)
    pub scope_fqn: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ReferenceType {
    Call,           // Function/method call
    Attribute,      // Property access
    Import,         // Import reference
    Type,           // Type annotation
    Inheritance,    // Class inheritance
}

/// Resolution result from Phase 2
#[derive(Debug, Clone)]
pub enum ResolvedReference {
    /// Single target found
    Resolved {
        from_fqn: String,
        to_fqn: String,
        reference_type: ReferenceType,
        confidence: f32,
    },
    /// Multiple candidates found
    Ambiguous {
        from_fqn: String,
        candidates: Vec<String>,
        reference_type: ReferenceType,
    },
    /// No target found
    Unresolved {
        from_fqn: String,
        target_name: String,
        reference_type: ReferenceType,
    },
}
```

---

## Task 2.2: Implement FQN Converter

**File:** `backend/src/parser_adapter/fqn_converter.rs`

```rust
use parser_core::python::fqn::python_fqn_to_string;
use parser_core::python::types::PythonFqn;
use parser_core::java::ast::java_fqn_to_string;
use parser_core::java::types::JavaFqn;
use parser_core::ruby::fqn::ruby_fqn_to_string;
use parser_core::ruby::types::RubyFqn;
use parser_core::kotlin::ast::kotlin_fqn_to_string;
use parser_core::kotlin::types::KotlinFqn;
use parser_core::typescript::ast::typescript_fqn_to_string;
use parser_core::typescript::types::TypeScriptFqn;
use parser_core::rust::fqn::rust_fqn_to_string;
use parser_core::rust::types::RustFqn;

use std::path::Path;

/// Convert file path to module name
/// e.g., "src/utils/helpers.py" -> "src.utils.helpers"
pub fn file_path_to_module(file_path: &str) -> String {
    let path = Path::new(file_path);

    // Remove extension
    let stem = path.with_extension("");

    // Convert path separators to dots
    stem.to_string_lossy()
        .replace(['/', '\\'], ".")
        .trim_start_matches('.')
        .to_string()
}

/// Convert Python FQN to string
pub fn convert_python_fqn(fqn: &PythonFqn) -> String {
    python_fqn_to_string(fqn)
}

/// Convert Java FQN to string
pub fn convert_java_fqn(fqn: &JavaFqn) -> String {
    java_fqn_to_string(fqn)
}

/// Convert Ruby FQN to string
pub fn convert_ruby_fqn(fqn: &RubyFqn) -> String {
    ruby_fqn_to_string(fqn)
}

/// Convert Kotlin FQN to string
pub fn convert_kotlin_fqn(fqn: &KotlinFqn) -> String {
    kotlin_fqn_to_string(fqn)
}

/// Convert TypeScript FQN to string
pub fn convert_typescript_fqn(fqn: &TypeScriptFqn) -> String {
    typescript_fqn_to_string(fqn)
}

/// Convert Rust FQN to string
pub fn convert_rust_fqn(fqn: &RustFqn) -> String {
    rust_fqn_to_string(fqn)
}

/// Build full FQN with file context
/// Format: file_module.definition_fqn
pub fn build_full_fqn(file_path: &str, def_fqn: &str, language: &str) -> String {
    let file_module = file_path_to_module(file_path);

    // Some languages already include file module in FQN
    if def_fqn.starts_with(&file_module) {
        def_fqn.to_string()
    } else {
        format!("{}.{}", file_module, def_fqn)
    }
}

/// Extract parent FQN from a given FQN
/// e.g., "module.Class.method" -> Some("module.Class")
pub fn get_parent_fqn(fqn: &str) -> Option<String> {
    let parts: Vec<&str> = fqn.split('.').collect();
    if parts.len() <= 1 {
        None
    } else {
        Some(parts[..parts.len() - 1].join("."))
    }
}

/// Extract simple name from FQN
/// e.g., "module.Class.method" -> "method"
pub fn get_simple_name(fqn: &str) -> String {
    fqn.split('.').last().unwrap_or(fqn).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_file_path_to_module() {
        assert_eq!(file_path_to_module("src/utils/helpers.py"), "src.utils.helpers");
        assert_eq!(file_path_to_module("main.py"), "main");
        assert_eq!(file_path_to_module("src\\utils\\helpers.py"), "src.utils.helpers");
    }

    #[test]
    fn test_get_parent_fqn() {
        assert_eq!(get_parent_fqn("module.Class.method"), Some("module.Class".to_string()));
        assert_eq!(get_parent_fqn("module.Class"), Some("module".to_string()));
        assert_eq!(get_parent_fqn("module"), None);
    }

    #[test]
    fn test_get_simple_name() {
        assert_eq!(get_simple_name("module.Class.method"), "method");
        assert_eq!(get_simple_name("Class"), "Class");
    }
}
```

---

## Task 2.3: Implement Type Mapping

**File:** `backend/src/parser_adapter/type_mapping.rs`

```rust
use crate::graph_schema_v2::DefinitionType;
use parser_core::python::types::PythonDefinitionType;
use parser_core::java::types::JavaDefinitionType;
use parser_core::ruby::types::RubyDefinitionType;
use parser_core::kotlin::types::KotlinDefinitionType;
use parser_core::typescript::types::TypeScriptDefinitionType;
use parser_core::rust::types::RustDefinitionType;
use parser_core::csharp::types::CSharpDefinitionType;

/// Map Python definition type to our DefinitionType
pub fn map_python_definition_type(py_type: &PythonDefinitionType) -> DefinitionType {
    use PythonDefinitionType::*;
    match py_type {
        Class | DecoratedClass => DefinitionType::Class,
        Function | DecoratedFunction => DefinitionType::Function,
        AsyncFunction | DecoratedAsyncFunction => DefinitionType::AsyncFunction,
        Method | DecoratedMethod => DefinitionType::Method,
        AsyncMethod | DecoratedAsyncMethod => DefinitionType::AsyncMethod,
        Lambda => DefinitionType::Lambda,
    }
}

/// Map Java definition type to our DefinitionType
pub fn map_java_definition_type(java_type: &JavaDefinitionType) -> DefinitionType {
    use JavaDefinitionType::*;
    match java_type {
        Class => DefinitionType::Class,
        Interface => DefinitionType::Interface,
        Enum => DefinitionType::Enum,
        EnumConstant => DefinitionType::EnumConstant,
        Record => DefinitionType::Class, // Record as Class
        Method => DefinitionType::Method,
        Constructor => DefinitionType::Constructor,
        Lambda => DefinitionType::Lambda,
        Annotation | AnnotationDeclaration => DefinitionType::Annotation,
        Field => DefinitionType::Field,
        Parameter => DefinitionType::Field, // Parameter as Field
        LocalVariable => DefinitionType::Field,
        Package => DefinitionType::Package,
    }
}

/// Map Ruby definition type to our DefinitionType
pub fn map_ruby_definition_type(ruby_type: &RubyDefinitionType) -> DefinitionType {
    use RubyDefinitionType::*;
    match ruby_type {
        Module => DefinitionType::Module,
        Class | SingletonClass => DefinitionType::Class,
        Method | InstanceMethod | ClassMethod | SingletonMethod => DefinitionType::Method,
        Lambda | Proc | Block => DefinitionType::Lambda,
    }
}

/// Map Kotlin definition type to our DefinitionType
pub fn map_kotlin_definition_type(kotlin_type: &KotlinDefinitionType) -> DefinitionType {
    use KotlinDefinitionType::*;
    match kotlin_type {
        Class | DataClass | EnumClass | ObjectDeclaration | CompanionObject => DefinitionType::Class,
        Interface => DefinitionType::Interface,
        Function => DefinitionType::Function,
        Property => DefinitionType::Field,
        Constructor => DefinitionType::Constructor,
        Lambda => DefinitionType::Lambda,
        EnumEntry => DefinitionType::EnumConstant,
        Package => DefinitionType::Package,
    }
}

/// Map TypeScript definition type to our DefinitionType
pub fn map_typescript_definition_type(ts_type: &TypeScriptDefinitionType) -> DefinitionType {
    use TypeScriptDefinitionType::*;
    match ts_type {
        Class | NamedClassExpression => DefinitionType::Class,
        Interface => DefinitionType::Interface,
        Function | NamedFunctionExpression | NamedArrowFunction |
        NamedGeneratorFunctionExpression | NamedGeneratorFunctionDeclaration => DefinitionType::Function,
        Method => DefinitionType::Method,
        Enum => DefinitionType::Enum,
        Type => DefinitionType::Type,
        Namespace => DefinitionType::Namespace,
        NamedCallExpression => DefinitionType::Function,
    }
}

/// Map Rust definition type to our DefinitionType
pub fn map_rust_definition_type(rust_type: &RustDefinitionType) -> DefinitionType {
    use RustDefinitionType::*;
    match rust_type {
        Module => DefinitionType::Module,
        Struct => DefinitionType::Struct,
        Enum => DefinitionType::Enum,
        Trait => DefinitionType::Trait,
        Function => DefinitionType::Function,
        Method => DefinitionType::Method,
        Impl => DefinitionType::Impl,
        Type => DefinitionType::Type,
        Const => DefinitionType::Const,
        Static => DefinitionType::Static,
    }
}

/// Map C# definition type to our DefinitionType
pub fn map_csharp_definition_type(csharp_type: &CSharpDefinitionType) -> DefinitionType {
    use CSharpDefinitionType::*;
    match csharp_type {
        Class | Record => DefinitionType::Class,
        Interface => DefinitionType::Interface,
        Struct => DefinitionType::Struct,
        Enum => DefinitionType::Enum,
        Method => DefinitionType::Method,
        Constructor => DefinitionType::Constructor,
        Property => DefinitionType::Field,
        Field => DefinitionType::Field,
        Namespace => DefinitionType::Namespace,
        Lambda => DefinitionType::Lambda,
    }
}

/// Map import type to string
pub fn map_python_import_type(import_type: &parser_core::python::types::PythonImportType) -> String {
    use parser_core::python::types::PythonImportType::*;
    match import_type {
        Import => "import",
        AliasedImport => "aliased_import",
        FromImport => "from_import",
        AliasedFromImport => "aliased_from_import",
        WildcardImport => "wildcard_import",
        RelativeWildcardImport => "relative_wildcard_import",
        RelativeImport => "relative_import",
        AliasedRelativeImport => "aliased_relative_import",
        FutureImport => "future_import",
        AliasedFutureImport => "aliased_future_import",
    }.to_string()
}
```

---

## Task 2.4: Implement GitLabParserAdapter

**File:** `backend/src/parser_adapter/gitlab_parser.rs`

```rust
use std::collections::HashMap;
use std::path::Path;

use parser_core::{
    parser::{detect_language_from_path, GenericParser, SupportedLanguage},
    rules::{RuleManager, run_rules},
};
use parser_core::python::{analyzer::PythonAnalyzer, types::PythonAnalysisResult};
use parser_core::java::analyzer::JavaAnalyzer;
use parser_core::ruby::analyzer::RubyAnalyzer;
use parser_core::kotlin::analyzer::KotlinAnalyzer;
use parser_core::typescript::analyzer::TypeScriptAnalyzer;
use parser_core::rust::analyzer::RustAnalyzer;
use parser_core::csharp::analyzer::CSharpAnalyzer;

use crate::graph_schema_v2::{DefinitionNodeProps, ImportedSymbolNodeProps, DefinitionType};
use crate::parser_adapter::fqn_converter::*;
use crate::parser_adapter::type_mapping::*;
use crate::parser_adapter::unified_result::*;

/// Adapter for gitlab-code-parser
pub struct GitLabParserAdapter {
    rule_managers: HashMap<SupportedLanguage, RuleManager>,
}

impl GitLabParserAdapter {
    pub fn new() -> Self {
        let mut rule_managers = HashMap::new();

        // Initialize rule managers for each supported language
        for lang in [
            SupportedLanguage::Python,
            SupportedLanguage::Java,
            SupportedLanguage::Ruby,
            SupportedLanguage::Kotlin,
            SupportedLanguage::TypeScript,
            SupportedLanguage::CSharp,
        ] {
            if let Ok(manager) = RuleManager::new(lang) {
                rule_managers.insert(lang, manager);
            }
        }

        Self { rule_managers }
    }

    /// Parse a single file and return unified result
    pub fn parse_file(&self, file_path: &Path, source: &[u8]) -> Result<UnifiedParseResult, String> {
        let source_str = std::str::from_utf8(source)
            .map_err(|e| format!("Invalid UTF-8: {}", e))?;

        let language = detect_language_from_path(file_path)
            .ok_or_else(|| format!("Unsupported file type: {:?}", file_path))?;

        match language {
            SupportedLanguage::Python => self.parse_python(file_path, source_str),
            SupportedLanguage::Java => self.parse_java(file_path, source_str),
            SupportedLanguage::Ruby => self.parse_ruby(file_path, source_str),
            SupportedLanguage::Kotlin => self.parse_kotlin(file_path, source_str),
            SupportedLanguage::TypeScript | SupportedLanguage::JavaScript => {
                self.parse_typescript(file_path, source_str)
            }
            SupportedLanguage::CSharp => self.parse_csharp(file_path, source_str),
            SupportedLanguage::Rust => self.parse_rust(file_path, source_str),
        }
    }

    fn parse_python(&self, file_path: &Path, source: &str) -> Result<UnifiedParseResult, String> {
        let parser = GenericParser::default_for_language(SupportedLanguage::Python);
        let parse_result = parser.parse(source, file_path.to_str())
            .map_err(|e| format!("Parse error: {:?}", e))?;

        let rule_manager = self.rule_managers.get(&SupportedLanguage::Python)
            .ok_or("No rule manager for Python")?;

        let matches = run_rules(&parse_result.ast, file_path.to_str(), rule_manager);

        let analyzer = PythonAnalyzer::new();
        let analysis = analyzer.analyze(&matches, &parse_result)
            .map_err(|e| format!("Analysis error: {:?}", e))?;

        let file_path_str = file_path.to_string_lossy().to_string();

        // Convert definitions
        let definitions: Vec<DefinitionNodeProps> = analysis.definitions.iter()
            .map(|def| {
                let fqn_str = convert_python_fqn(&def.fqn);
                let def_type = map_python_definition_type(&def.definition_type);
                let parent_fqn = get_parent_fqn(&fqn_str);

                DefinitionNodeProps {
                    fqn: fqn_str.clone(),
                    name: def.name.clone(),
                    definition_type: def_type.as_str().to_string(),
                    language: "python".to_string(),
                    file_path: file_path_str.clone(),
                    start_line: def.range.start.line as i32,
                    end_line: def.range.end.line as i32,
                    start_byte: def.range.byte_offset.0 as i64,
                    end_byte: def.range.byte_offset.1 as i64,
                    parent_fqn,
                    return_type: None,
                    parameters_json: None,
                    super_types: None,
                    modifiers: None,
                    decorators: None,
                    docstring: None,
                    signature: None,
                    project_id: String::new(), // Set later
                    indexed_at: 0,
                    summary: None,
                    business_purpose: None,
                    keywords: None,
                    feature_code: None,
                    node_classification: None,
                    enrichment_status: None,
                    enriched_at: None,
                    embedding: None,
                }
            })
            .collect();

        // Convert imports
        let imports: Vec<ImportedSymbolNodeProps> = analysis.imports.iter()
            .map(|imp| {
                ImportedSymbolNodeProps {
                    import_type: map_python_import_type(&imp.import_type),
                    import_path: imp.import_path.clone(),
                    name: imp.identifier.as_ref()
                        .map(|id| id.name.clone())
                        .unwrap_or_default(),
                    alias: imp.identifier.as_ref()
                        .and_then(|id| id.alias.clone()),
                    file_path: file_path_str.clone(),
                    start_line: imp.range.start.line as i32,
                    end_line: imp.range.end.line as i32,
                    start_byte: imp.range.byte_offset.0 as i64,
                    end_byte: imp.range.byte_offset.1 as i64,
                    resolved_fqn: None,
                    is_resolved: false,
                    is_external: false,
                    project_id: String::new(),
                    indexed_at: 0,
                }
            })
            .collect();

        // Convert references
        let references: Vec<UnresolvedReference> = analysis.references.iter()
            .map(|ref_| {
                UnresolvedReference {
                    from_fqn: ref_.scope.as_ref()
                        .map(|s| convert_python_fqn(s))
                        .unwrap_or_default(),
                    target_name: ref_.name.clone(),
                    target_chain: vec![], // Parse from name if needed
                    reference_type: ReferenceType::Call, // Simplification
                    line: ref_.range.start.line as i32,
                    column: ref_.range.start.column as i32,
                    scope_fqn: ref_.scope.as_ref().map(|s| convert_python_fqn(s)),
                }
            })
            .collect();

        Ok(UnifiedParseResult {
            file_path: file_path_str,
            language: "python".to_string(),
            definitions,
            imports,
            references,
        })
    }

    // Similar implementations for other languages...
    fn parse_java(&self, file_path: &Path, source: &str) -> Result<UnifiedParseResult, String> {
        // Similar pattern to parse_python
        todo!("Implement in Week 3")
    }

    fn parse_ruby(&self, file_path: &Path, source: &str) -> Result<UnifiedParseResult, String> {
        todo!("Implement in Week 3")
    }

    fn parse_kotlin(&self, file_path: &Path, source: &str) -> Result<UnifiedParseResult, String> {
        todo!("Implement in Week 3")
    }

    fn parse_typescript(&self, file_path: &Path, source: &str) -> Result<UnifiedParseResult, String> {
        todo!("Implement in Week 3")
    }

    fn parse_csharp(&self, file_path: &Path, source: &str) -> Result<UnifiedParseResult, String> {
        todo!("Implement in Week 3")
    }

    fn parse_rust(&self, file_path: &Path, source: &str) -> Result<UnifiedParseResult, String> {
        todo!("Implement in Week 3")
    }
}

impl Default for GitLabParserAdapter {
    fn default() -> Self {
        Self::new()
    }
}
```

---

## Task 2.5: Implement DefinitionIndex

**File:** `backend/src/analysis/definition_index.rs`

```rust
use std::collections::{HashMap, HashSet};
use parking_lot::RwLock;
use rustc_hash::FxHashMap;

use crate::graph_schema_v2::DefinitionNodeProps;

/// Indexed definition for fast lookup
#[derive(Debug, Clone)]
pub struct IndexedDefinition {
    pub fqn: String,
    pub simple_name: String,
    pub definition_type: String,
    pub file_path: String,
    pub start_line: i32,
    pub end_line: i32,
    pub parent_fqn: Option<String>,
    pub super_types: Vec<String>,
    pub return_type: Option<String>,
    pub is_callable: bool,
}

impl From<&DefinitionNodeProps> for IndexedDefinition {
    fn from(props: &DefinitionNodeProps) -> Self {
        let is_callable = matches!(
            props.definition_type.as_str(),
            "Function" | "Method" | "Constructor" | "AsyncFunction" | "AsyncMethod" | "Lambda"
        );

        Self {
            fqn: props.fqn.clone(),
            simple_name: props.name.clone(),
            definition_type: props.definition_type.clone(),
            file_path: props.file_path.clone(),
            start_line: props.start_line,
            end_line: props.end_line,
            parent_fqn: props.parent_fqn.clone(),
            super_types: props.super_types.clone().unwrap_or_default(),
            return_type: props.return_type.clone(),
            is_callable,
        }
    }
}

/// Thread-safe index for definitions
/// Replaces FunctionRegistryTrie with more flexible structure
pub struct DefinitionIndex {
    /// Primary index: FQN -> Definition
    by_fqn: RwLock<FxHashMap<String, IndexedDefinition>>,

    /// Secondary: simple_name -> Set of FQNs
    by_simple_name: RwLock<FxHashMap<String, HashSet<String>>>,

    /// File index: file_path -> Set of FQNs
    by_file: RwLock<FxHashMap<String, HashSet<String>>>,

    /// Type index: definition_type -> Set of FQNs
    by_type: RwLock<FxHashMap<String, HashSet<String>>>,

    /// Containment: parent_fqn -> Set of child FQNs
    children: RwLock<FxHashMap<String, HashSet<String>>>,

    /// Callable definitions only (for call graph)
    callables: RwLock<HashSet<String>>,
}

impl DefinitionIndex {
    pub fn new() -> Self {
        Self {
            by_fqn: RwLock::new(FxHashMap::default()),
            by_simple_name: RwLock::new(FxHashMap::default()),
            by_file: RwLock::new(FxHashMap::default()),
            by_type: RwLock::new(FxHashMap::default()),
            children: RwLock::new(FxHashMap::default()),
            callables: RwLock::new(HashSet::new()),
        }
    }

    /// Insert a definition into all indexes
    pub fn insert(&self, def: IndexedDefinition) {
        let fqn = def.fqn.clone();
        let simple_name = def.simple_name.clone();
        let file_path = def.file_path.clone();
        let def_type = def.definition_type.clone();
        let parent_fqn = def.parent_fqn.clone();
        let is_callable = def.is_callable;

        // Primary index
        self.by_fqn.write().insert(fqn.clone(), def);

        // Simple name index
        self.by_simple_name.write()
            .entry(simple_name)
            .or_default()
            .insert(fqn.clone());

        // File index
        self.by_file.write()
            .entry(file_path)
            .or_default()
            .insert(fqn.clone());

        // Type index
        self.by_type.write()
            .entry(def_type)
            .or_default()
            .insert(fqn.clone());

        // Children index
        if let Some(parent) = parent_fqn {
            self.children.write()
                .entry(parent)
                .or_default()
                .insert(fqn.clone());
        }

        // Callable index
        if is_callable {
            self.callables.write().insert(fqn);
        }
    }

    /// Lookup by exact FQN
    pub fn get_by_fqn(&self, fqn: &str) -> Option<IndexedDefinition> {
        self.by_fqn.read().get(fqn).cloned()
    }

    /// Find by simple name (may return multiple)
    pub fn find_by_simple_name(&self, name: &str) -> Vec<String> {
        self.by_simple_name.read()
            .get(name)
            .map(|set| set.iter().cloned().collect())
            .unwrap_or_default()
    }

    /// Find callable by simple name
    pub fn find_callable_by_name(&self, name: &str) -> Vec<String> {
        let candidates = self.find_by_simple_name(name);
        let callables = self.callables.read();

        candidates.into_iter()
            .filter(|fqn| callables.contains(fqn))
            .collect()
    }

    /// Get all definitions in a file
    pub fn get_by_file(&self, file_path: &str) -> Vec<IndexedDefinition> {
        let fqns: Vec<String> = self.by_file.read()
            .get(file_path)
            .map(|set| set.iter().cloned().collect())
            .unwrap_or_default();

        let by_fqn = self.by_fqn.read();
        fqns.iter()
            .filter_map(|fqn| by_fqn.get(fqn).cloned())
            .collect()
    }

    /// Get all definitions of a type
    pub fn get_by_type(&self, def_type: &str) -> Vec<IndexedDefinition> {
        let fqns: Vec<String> = self.by_type.read()
            .get(def_type)
            .map(|set| set.iter().cloned().collect())
            .unwrap_or_default();

        let by_fqn = self.by_fqn.read();
        fqns.iter()
            .filter_map(|fqn| by_fqn.get(fqn).cloned())
            .collect()
    }

    /// Get children of a definition
    pub fn get_children(&self, parent_fqn: &str) -> Vec<IndexedDefinition> {
        let child_fqns: Vec<String> = self.children.read()
            .get(parent_fqn)
            .map(|set| set.iter().cloned().collect())
            .unwrap_or_default();

        let by_fqn = self.by_fqn.read();
        child_fqns.iter()
            .filter_map(|fqn| by_fqn.get(fqn).cloned())
            .collect()
    }

    /// Remove all definitions from a file (for incremental update)
    pub fn remove_file(&self, file_path: &str) -> Vec<String> {
        let fqns: Vec<String> = self.by_file.write()
            .remove(file_path)
            .unwrap_or_default()
            .into_iter()
            .collect();

        for fqn in &fqns {
            if let Some(def) = self.by_fqn.write().remove(fqn) {
                // Clean up secondary indexes
                if let Some(set) = self.by_simple_name.write().get_mut(&def.simple_name) {
                    set.remove(fqn);
                }
                if let Some(set) = self.by_type.write().get_mut(&def.definition_type) {
                    set.remove(fqn);
                }
                if let Some(parent) = &def.parent_fqn {
                    if let Some(set) = self.children.write().get_mut(parent) {
                        set.remove(fqn);
                    }
                }
                self.callables.write().remove(fqn);
            }
        }

        fqns
    }

    /// Total count
    pub fn len(&self) -> usize {
        self.by_fqn.read().len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Clear all indexes
    pub fn clear(&self) {
        self.by_fqn.write().clear();
        self.by_simple_name.write().clear();
        self.by_file.write().clear();
        self.by_type.write().clear();
        self.children.write().clear();
        self.callables.write().clear();
    }
}

impl Default for DefinitionIndex {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_definition(fqn: &str, name: &str, def_type: &str) -> IndexedDefinition {
        IndexedDefinition {
            fqn: fqn.to_string(),
            simple_name: name.to_string(),
            definition_type: def_type.to_string(),
            file_path: "test.py".to_string(),
            start_line: 1,
            end_line: 10,
            parent_fqn: None,
            super_types: vec![],
            return_type: None,
            is_callable: def_type == "Function" || def_type == "Method",
        }
    }

    #[test]
    fn test_insert_and_lookup() {
        let index = DefinitionIndex::new();

        let def = create_test_definition("module.MyClass", "MyClass", "Class");
        index.insert(def);

        let result = index.get_by_fqn("module.MyClass");
        assert!(result.is_some());
        assert_eq!(result.unwrap().simple_name, "MyClass");
    }

    #[test]
    fn test_find_by_simple_name() {
        let index = DefinitionIndex::new();

        index.insert(create_test_definition("a.MyClass", "MyClass", "Class"));
        index.insert(create_test_definition("b.MyClass", "MyClass", "Class"));

        let results = index.find_by_simple_name("MyClass");
        assert_eq!(results.len(), 2);
    }

    #[test]
    fn test_callable_filter() {
        let index = DefinitionIndex::new();

        index.insert(create_test_definition("module.MyClass", "MyClass", "Class"));
        index.insert(create_test_definition("module.my_func", "my_func", "Function"));

        let callables = index.find_callable_by_name("my_func");
        assert_eq!(callables.len(), 1);

        let non_callables = index.find_callable_by_name("MyClass");
        assert_eq!(non_callables.len(), 0);
    }

    #[test]
    fn test_remove_file() {
        let index = DefinitionIndex::new();

        let mut def = create_test_definition("module.MyClass", "MyClass", "Class");
        def.file_path = "test.py".to_string();
        index.insert(def);

        assert_eq!(index.len(), 1);

        index.remove_file("test.py");
        assert_eq!(index.len(), 0);
    }
}
```

---

## Task 2.6: Write Unit Tests

**File:** `backend/tests/unit/parser_adapter/mod.rs`
**File:** `backend/tests/unit/parser_adapter/test_python_adapter.rs`

```rust
use backend::parser_adapter::{GitLabParserAdapter, UnifiedParseResult};
use std::path::Path;

#[test]
fn test_parse_python_class() {
    let adapter = GitLabParserAdapter::new();

    let source = b"
class MyClass:
    def __init__(self):
        pass

    def method(self, arg):
        return arg
";

    let result = adapter.parse_file(Path::new("test.py"), source).unwrap();

    assert_eq!(result.language, "python");
    assert_eq!(result.definitions.len(), 3); // class + __init__ + method

    let class_def = result.definitions.iter()
        .find(|d| d.name == "MyClass")
        .unwrap();
    assert_eq!(class_def.definition_type, "Class");

    let method_def = result.definitions.iter()
        .find(|d| d.name == "method")
        .unwrap();
    assert_eq!(method_def.definition_type, "Method");
}

#[test]
fn test_parse_python_imports() {
    let adapter = GitLabParserAdapter::new();

    let source = b"
from os.path import join, exists
import json
from . import sibling
";

    let result = adapter.parse_file(Path::new("test.py"), source).unwrap();

    assert_eq!(result.imports.len(), 4); // join, exists, json, sibling

    let json_import = result.imports.iter()
        .find(|i| i.name == "json")
        .unwrap();
    assert_eq!(json_import.import_type, "import");
}

#[test]
fn test_parse_python_function_calls() {
    let adapter = GitLabParserAdapter::new();

    let source = b"
def caller():
    callee()
    obj.method()

def callee():
    pass
";

    let result = adapter.parse_file(Path::new("test.py"), source).unwrap();

    // Should have references
    assert!(!result.references.is_empty());
}
```

---

## Verification Checklist

- [ ] UnifiedParseResult defined with all fields
- [ ] FQN converter handles Python, Java, Ruby, etc.
- [ ] Type mapping covers all gitlab-parser types
- [ ] GitLabParserAdapter parses Python correctly
- [ ] DefinitionIndex has O(1) FQN lookup
- [ ] DefinitionIndex has simple_name lookup for resolution
- [ ] DefinitionIndex has callable filtering for call graph
- [ ] Unit tests passing
- [ ] No regression in existing tests

---

## Compatibility Notes

### Enrichment System ✅
- DefinitionNodeProps.definition_type = "Class" | "Method" | etc.
- Enrichment service can query by definition_type
- Classification still works

### Call Graph ✅
- IndexedDefinition.is_callable flag
- find_callable_by_name() for call resolution
- CALLS relationships between callable definitions

### Dynamic Node ✅
- DynamicNode is valid definition_type
- Edge rules reference definition_type
