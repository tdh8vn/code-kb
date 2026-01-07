//! Definition processor for extracting code entities from AST.
//!
//! This module implements the DefinitionProcessor trait to extract:
//! - Functions (top-level and nested)
//! - Classes and interfaces
//! - Methods and constructors
//! - Enums and type aliases
//!
//! It creates graph nodes and relationships for all extracted entities.
//!
//! # Extraction Strategy
//!
//! The processor uses YAML rules via `RuleBasedExtractor` for definition extraction.
//! This declarative approach replaces manual AST traversal with configurable rules.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, RwLock};

use tree_sitter::Node;

use super::error::{ParserError, ParserResult};
use super::factory::{SharedFunctionRegistry, SharedIngestor};
use super::import_processor::SharedImportRegistry;
use super::language_config::Language;
use super::processor_traits::{ClassDef, DefinitionProcessor, FunctionDef, Parameter, ProcessingResult};
use super::rules::RuleBasedExtractor;

/// Implementation of DefinitionProcessor with dependency injection.
///
/// This processor extracts code entity definitions from AST trees and creates
/// corresponding graph nodes and relationships.
///
/// # Architecture
///
/// The processor follows a multi-phase approach:
/// 1. Calculate module qualified name from file path
/// 2. Create Module node and link to parent
/// 3. Extract top-level functions and classes
/// 4. Extract methods from classes
/// 5. Create relationships (DEFINES, DEFINES_METHOD, INHERITS, IMPLEMENTS)
/// 6. Update shared registries for O(k) lookup
///
/// # Relationships Created
///
/// - **DEFINES**: Module → Function/Class/Interface/Enum
/// - **DEFINES_METHOD**: Class → Method/Constructor (with access, definition_order)
/// - **INHERITS**: Child Class → Parent Class (with inheritance_type)
/// - **IMPLEMENTS**: Class → Interface
///
/// # Example
///
/// ```rust,ignore
/// let processor = DefinitionProcessorImpl::new(
///     ingestor,
///     repo_path,
///     project_name,
///     function_registry,
///     simple_name_lookup,
///     module_qn_to_file_path,
/// );
///
/// let result = processor.process_file(&file_path, &tree, source, Language::Python)?;
/// println!("Extracted {} entities, created {} relationships", result.entities_count, result.relationships_count);
/// ```
/// Pending type relationship to be created after all definitions are extracted.
/// This allows proper type resolution using the fully populated SimpleNameLookup.
#[derive(Debug, Clone)]
struct PendingTypeRelationship {
    /// Source entity qualified name (function or class)
    from_qn: String,
    /// Relationship type (USES_TYPE, RETURNS_TYPE, or DEPENDS_ON)
    rel_type: &'static str,
    /// Simple type name (to be resolved to FQN)
    simple_type: String,
    /// Module qualified name (for import lookup)
    module_qn: String,
    /// Language of the source file
    language: Language,
}

pub struct DefinitionProcessorImpl {
    /// Graph ingestor for batched writes
    ingestor: SharedIngestor,

    /// Repository root path
    repo_path: PathBuf,

    /// Project name (used in qualified names)
    project_name: String,

    /// Function registry trie for O(k) qualified name lookups
    function_registry: SharedFunctionRegistry,

    /// Simple name to qualified names mapping
    /// Used for cross-file inheritance/interface resolution
    simple_name_lookup: Arc<RwLock<HashMap<String, Vec<String>>>>,

    /// Module qualified name to file path mapping
    module_qn_to_file_path: Arc<RwLock<HashMap<String, PathBuf>>>,

    /// Class inheritance tracking (for INHERITS relationships)
    /// Maps child class QN → parent class QNs (extends)
    class_inheritance: RwLock<HashMap<String, Vec<String>>>,

    /// Class interface implementation tracking (for IMPLEMENTS relationships)
    /// Maps class QN → implemented interface names
    class_interfaces: RwLock<HashMap<String, Vec<String>>>,

    /// Referenced external types (types used in USES_TYPE, DEPENDS_ON, INHERITS)
    /// These are collected during processing and resolved to ExternalPackage nodes
    /// at the end when we can determine which types are not in the codebase.
    referenced_types: RwLock<std::collections::HashSet<String>>,

    /// Shared import registry for type resolution.
    /// Used to resolve simple type names to fully qualified names using imports.
    import_registry: SharedImportRegistry,

    /// Pending type relationships to be created after all files are processed.
    /// This defers USES_TYPE and DEPENDS_ON relationship creation until
    /// SimpleNameLookup is fully populated, enabling proper type resolution.
    pending_type_relationships: RwLock<Vec<PendingTypeRelationship>>,

    /// Rule-based extractor for YAML-driven definition extraction.
    /// This replaces manual AST traversal with declarative rules.
    rule_extractor: RuleBasedExtractor,
}

/// Primitive types that should not generate USES_TYPE relationships.
const JAVA_PRIMITIVES: &[&str] = &[
    "void", "int", "long", "short", "byte", "float", "double", "boolean", "char",
    "Integer", "Long", "Short", "Byte", "Float", "Double", "Boolean", "Character",
    "String", "Object",
];

const PYTHON_PRIMITIVES: &[&str] = &[
    "None", "int", "float", "str", "bool", "bytes", "list", "dict", "set", "tuple",
    "List", "Dict", "Set", "Tuple", "Optional", "Any", "Union", "Callable",
];

const JS_TS_PRIMITIVES: &[&str] = &[
    "void", "undefined", "null", "number", "string", "boolean", "any", "unknown",
    "never", "object", "symbol", "bigint", "Array", "Object", "String", "Number",
    "Boolean", "Promise", "Map", "Set",
];

const CPP_PRIMITIVES: &[&str] = &[
    "void", "int", "long", "short", "char", "float", "double", "bool", "unsigned",
    "size_t", "auto", "string", "wstring", "vector", "map", "set", "list", "deque",
];

const RUST_PRIMITIVES: &[&str] = &[
    "i8", "i16", "i32", "i64", "i128", "isize",
    "u8", "u16", "u32", "u64", "u128", "usize",
    "f32", "f64", "bool", "char", "str", "String",
    "Vec", "HashMap", "HashSet", "Option", "Result", "Box", "Rc", "Arc",
];

const GO_PRIMITIVES: &[&str] = &[
    "int", "int8", "int16", "int32", "int64",
    "uint", "uint8", "uint16", "uint32", "uint64",
    "float32", "float64", "complex64", "complex128",
    "bool", "string", "byte", "rune", "error",
];

/// Check if a type name is a primitive type for the given language.
fn is_primitive_type(type_name: &str, language: Language) -> bool {
    // Extract the base type name (without generics, arrays, pointers)
    let base_type = extract_base_type_name(type_name);

    match language {
        Language::Java | Language::Kotlin => JAVA_PRIMITIVES.contains(&base_type),
        Language::Python => PYTHON_PRIMITIVES.contains(&base_type),
        Language::JavaScript | Language::TypeScript => JS_TS_PRIMITIVES.contains(&base_type),
        Language::Cpp | Language::C => CPP_PRIMITIVES.contains(&base_type),
        Language::Rust => RUST_PRIMITIVES.contains(&base_type),
        Language::Go => GO_PRIMITIVES.contains(&base_type),
        // For new languages, use a reasonable fallback
        Language::Ruby => PYTHON_PRIMITIVES.contains(&base_type), // Ruby is similar to Python
        Language::Php => JS_TS_PRIMITIVES.contains(&base_type),  // PHP is similar to JS/TS
        Language::CSharp => JAVA_PRIMITIVES.contains(&base_type), // C# is similar to Java
        Language::Swift => JAVA_PRIMITIVES.contains(&base_type),  // Swift has similar primitives
        Language::Scala => JAVA_PRIMITIVES.contains(&base_type),  // Scala runs on JVM
        Language::Bash => false, // Bash doesn't have strong typing
        Language::Html => false, // HTML doesn't have types
    }
}

/// Extract the base type name from a type annotation.
///
/// Examples:
/// - "List<Product>" → "List"
/// - "Product[]" → "Product"
/// - "Product" → "Product"
/// - "Map<String, Product>" → "Map"
fn extract_base_type_name(type_annotation: &str) -> &str {
    let trimmed = type_annotation.trim();

    // Handle arrays: "Product[]" → "Product"
    if let Some(idx) = trimmed.find('[') {
        return &trimmed[..idx];
    }

    // Handle generics: "List<Product>" → "List"
    if let Some(idx) = trimmed.find('<') {
        return &trimmed[..idx];
    }

    // Handle pointers/references: "*Product", "&Product"
    let base = trimmed.trim_start_matches('*').trim_start_matches('&');

    base
}

/// Extract all non-primitive class types from a type annotation.
///
/// This handles generics like "Map<String, Product>" → ["Product"]
/// or "List<Order>" → ["Order"]
fn extract_class_types_from_annotation(type_annotation: &str, language: Language) -> Vec<String> {
    let mut types = Vec::new();

    // First, check if the base type itself is a class
    let base = extract_base_type_name(type_annotation);
    if !is_primitive_type(base, language) && !base.is_empty() {
        types.push(base.to_string());
    }

    // Then extract types from generics
    if let Some(start) = type_annotation.find('<') {
        if let Some(end) = type_annotation.rfind('>') {
            let generic_content = &type_annotation[start + 1..end];

            // Split by comma and process each type
            for type_part in generic_content.split(',') {
                let trimmed = type_part.trim();
                // Recursively extract types (handles nested generics)
                let nested_types = extract_class_types_from_annotation(trimmed, language);
                for t in nested_types {
                    if !types.contains(&t) {
                        types.push(t);
                    }
                }
            }
        }
    }

    types
}

/// Infer the likely package for well-known external types.
///
/// This helps identify common library types and their packages.
fn infer_external_package(type_name: &str) -> Option<String> {
    // Hibernate/JPA types
    match type_name {
        "SessionFactory" | "Session" | "Transaction" | "Query" | "Criteria"
            => Some("org.hibernate".to_string()),
        "EntityManager" | "EntityManagerFactory" | "EntityTransaction"
            => Some("javax.persistence".to_string()),

        // Spring Framework types
        "ApplicationContext" | "BeanFactory" | "Environment"
            => Some("org.springframework.context".to_string()),
        "JdbcTemplate" | "NamedParameterJdbcTemplate"
            => Some("org.springframework.jdbc".to_string()),
        "RestTemplate" | "WebClient"
            => Some("org.springframework.web.client".to_string()),
        "MockMvc"
            => Some("org.springframework.test.web.servlet".to_string()),

        // Java Collections (java.util)
        "List" | "ArrayList" | "LinkedList" | "Vector"
        | "Set" | "HashSet" | "TreeSet" | "LinkedHashSet"
        | "Map" | "HashMap" | "TreeMap" | "LinkedHashMap" | "Hashtable"
        | "Queue" | "Deque" | "PriorityQueue" | "ArrayDeque"
        | "Collection" | "Iterator" | "Enumeration"
        | "Date" | "Calendar" | "TimeZone"
        | "Optional" | "Stream"
            => Some("java.util".to_string()),

        // Java I/O types
        "File" | "InputStream" | "OutputStream" | "Reader" | "Writer"
        | "BufferedReader" | "BufferedWriter" | "FileReader" | "FileWriter"
            => Some("java.io".to_string()),

        // Java NIO types
        "Path" | "Paths" | "Files" | "FileChannel"
            => Some("java.nio.file".to_string()),

        // Java SQL types
        "Connection" | "Statement" | "PreparedStatement" | "ResultSet"
        | "DataSource" | "DriverManager"
            => Some("java.sql".to_string()),

        // Java concurrent types
        "ExecutorService" | "Executor" | "Future" | "CompletableFuture"
        | "ThreadPoolExecutor" | "ScheduledExecutorService"
            => Some("java.util.concurrent".to_string()),

        // Logging types
        "Logger" => Some("org.slf4j".to_string()),
        "Log" => Some("org.apache.commons.logging".to_string()),

        // Jackson types
        "ObjectMapper" | "JsonNode" | "JsonParser" | "JsonGenerator"
            => Some("com.fasterxml.jackson".to_string()),

        // Apache Commons
        "StringUtils" | "CollectionUtils" | "FileUtils"
            => Some("org.apache.commons".to_string()),

        // Lombok (annotations processed as types sometimes)
        "Builder" | "Data" | "Getter" | "Setter" | "NoArgsConstructor"
            => Some("lombok".to_string()),

        _ => None,
    }
}

impl DefinitionProcessorImpl {
    /// Create a new definition processor.
    ///
    /// # Arguments
    ///
    /// * `ingestor` - Shared graph ingestor for batched writes
    /// * `repo_path` - Repository root directory
    /// * `project_name` - Project name (prefix for all qualified names)
    /// * `function_registry` - Shared function registry trie
    /// * `simple_name_lookup` - Shared simple name to QN mapping
    /// * `module_qn_to_file_path` - Shared module QN to file path mapping
    /// * `import_registry` - Shared import registry for type resolution
    pub fn new(
        ingestor: SharedIngestor,
        repo_path: PathBuf,
        project_name: String,
        function_registry: SharedFunctionRegistry,
        simple_name_lookup: Arc<RwLock<HashMap<String, Vec<String>>>>,
        module_qn_to_file_path: Arc<RwLock<HashMap<String, PathBuf>>>,
        import_registry: SharedImportRegistry,
    ) -> Self {
        Self {
            ingestor,
            repo_path,
            project_name,
            function_registry,
            simple_name_lookup,
            module_qn_to_file_path,
            class_inheritance: RwLock::new(HashMap::new()),
            class_interfaces: RwLock::new(HashMap::new()),
            referenced_types: RwLock::new(std::collections::HashSet::new()),
            import_registry,
            pending_type_relationships: RwLock::new(Vec::new()),
            rule_extractor: RuleBasedExtractor::new(),
        }
    }

    /// Resolve a simple type name to its fully qualified name using imports.
    ///
    /// # Resolution Order
    ///
    /// 1. Check if already FQN (contains ".")
    /// 2. Check explicit imports (local_name == simple_type)
    /// 3. Check same-package using package_context + SimpleNameLookup
    /// 4. Check wildcard imports + SimpleNameLookup
    /// 5. Check SimpleNameLookup globally (unique match only)
    /// 6. Fallback: return simple name (for external types)
    ///
    /// # Arguments
    ///
    /// * `simple_type` - The simple type name to resolve (e.g., "Cart", "cartDao")
    /// * `module_qn` - The qualified name of the current module (for import lookup)
    /// * `_language` - The programming language (for future language-specific rules)
    ///
    /// # Returns
    ///
    /// The fully qualified name if resolved, otherwise the simple name.
    ///
    /// # Examples
    ///
    /// ```text
    /// // With import: import com.app.models.Cart;
    /// resolve_type_to_fqn("Cart", "com.app.services.CartService") → "com.app.models.Cart"
    ///
    /// // Same package (no import needed):
    /// resolve_type_to_fqn("UserService", "com.app.services.AuthService") → "com.app.services.UserService"
    ///
    /// // External type (no match):
    /// resolve_type_to_fqn("SessionFactory", "com.app.dao.UserDao") → "SessionFactory"
    /// ```
    fn resolve_type_to_fqn(&self, simple_type: &str, module_qn: &str, _language: Language) -> String {
        // 1. Already FQN? (contains ".")
        if simple_type.contains('.') {
            return simple_type.to_string();
        }

        // 2. Check explicit imports
        {
            let registry = self.import_registry.read().unwrap();
            if let Some(mapping) = registry.get(module_qn) {
                for import in &mapping.imports {
                    if import.local_name == simple_type && !import.is_wildcard {
                        return import.full_qualified_name.clone();
                    }
                }

                // 3. Check same-package via SimpleNameLookup
                if let Some(ref pkg_context) = mapping.package_context {
                    let lookup = self.simple_name_lookup.read().unwrap();
                    if let Some(fqns) = lookup.get(simple_type) {
                        // Filter by package context - find types in same package
                        let same_pkg: Vec<_> = fqns
                            .iter()
                            .filter(|fqn| {
                                // Extract package from FQN (everything before last dot)
                                if let Some(last_dot) = fqn.rfind('.') {
                                    let fqn_pkg = &fqn[..last_dot];
                                    // Check if FQN's package matches current package context
                                    fqn_pkg.ends_with(pkg_context)
                                } else {
                                    false
                                }
                            })
                            .collect();
                        if same_pkg.len() == 1 {
                            return same_pkg[0].clone();
                        }
                    }
                }

                // 4. Check wildcard imports + SimpleNameLookup
                let lookup = self.simple_name_lookup.read().unwrap();
                if let Some(fqns) = lookup.get(simple_type) {
                    for import in &mapping.imports {
                        if import.is_wildcard {
                            // Wildcard import: e.g., "java.util.*" -> source_module = "java.util"
                            for fqn in fqns {
                                // Check if FQN starts with wildcard's source module
                                if let Some(last_dot) = fqn.rfind('.') {
                                    let fqn_pkg = &fqn[..last_dot];
                                    if fqn_pkg == import.source_module || fqn_pkg.ends_with(&format!(".{}", import.source_module)) {
                                        return fqn.clone();
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        // 5. Check SimpleNameLookup globally (unique match only)
        {
            let lookup = self.simple_name_lookup.read().unwrap();
            if let Some(fqns) = lookup.get(simple_type) {
                if fqns.len() == 1 {
                    return fqns[0].clone();
                }
                // Multiple matches - can't resolve unambiguously
                // Log warning in debug mode
                #[cfg(debug_assertions)]
                if fqns.len() > 1 {
                    log::debug!(
                        "Ambiguous type resolution for '{}': {:?}. Using simple name.",
                        simple_type,
                        fqns
                    );
                }
            }
        }

        // 6. Fallback: return simple name (for external types)
        simple_type.to_string()
    }

    /// Calculate module qualified name from file path.
    ///
    /// # Algorithm
    ///
    /// 1. Get relative path from repo root
    /// 2. Strip file extension
    /// 3. Handle special files (__init__.py, mod.rs, index.js) → use parent dir
    /// 4. Build QN as: project_name.path.parts.joined
    ///
    /// # Examples
    ///
    /// ```text
    /// repo/src/services/user.py → myproject.src.services.user
    /// repo/src/services/__init__.py → myproject.src.services
    /// repo/src/utils/mod.rs → myproject.src.utils
    /// repo/index.js → myproject
    /// repo/com/foo/User.java → myproject.com.foo (Java: module = package, not file)
    /// ```
    fn calculate_module_qn(&self, file_path: &Path) -> ParserResult<String> {
        // Get relative path from repo root
        let relative_path = file_path
            .strip_prefix(&self.repo_path)
            .map_err(|e| {
                ParserError::ast_extraction(format!(
                    "File {} not in repo path: {}",
                    file_path.display(),
                    e
                ))
            })?;

        // Extract file name for special handling
        let file_name = file_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("");

        // Check file extension to determine language-specific handling
        let extension = file_path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("");

        // Build path components
        let mut components: Vec<String> = relative_path
            .with_extension("") // Strip extension
            .components()
            .filter_map(|c| c.as_os_str().to_str())
            .map(|s| s.to_string())
            .collect();

        // Special handling for module files that represent their parent directory
        if matches!(file_name, "__init__.py" | "mod.rs" | "index.js" | "index.ts") {
            // Remove the module file name, use parent directory
            if !components.is_empty() {
                components.pop();
            }
        }

        // Java special handling: In Java, the "module" is the package, not the file.
        // Each .java file contains a class with the same name as the file.
        // So module QN should be the package path, not including the filename.
        // This prevents duplication like "com.foo.User.User" when we later add class name.
        if extension == "java" {
            if !components.is_empty() {
                components.pop(); // Remove filename from module QN
            }
        }

        // Build qualified name
        let mut qn_parts = vec![self.project_name.clone()];
        qn_parts.extend(components);

        Ok(qn_parts.join("."))
    }

    /// Extract simple name from module qualified name.
    ///
    /// # Example
    ///
    /// ```text
    /// myproject.src.services.user → user
    /// ```
    fn extract_module_simple_name(&self, module_qn: &str) -> String {
        module_qn
            .split('.')
            .last()
            .unwrap_or(&self.project_name)
            .to_string()
    }

    /// Create Module node in graph.
    fn create_module_node(
        &self,
        module_qn: &str,
        file_path: &Path,
        language: Language,
    ) -> ParserResult<()> {
        let simple_name = self.extract_module_simple_name(module_qn);

        let mut props = HashMap::new();
        props.insert("qualified_name".to_string(), module_qn.to_string());
        props.insert("name".to_string(), simple_name);
        props.insert(
            "file_path".to_string(),
            file_path.display().to_string(),
        );
        props.insert("language".to_string(), language.name().to_string());

        // Add timestamps (Unix timestamp in seconds)
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        props.insert("indexed_at".to_string(), now.to_string());
        props.insert("modified_at".to_string(), now.to_string());

        self.ingestor.add_node("Module", props);

        // Update module QN to file path mapping
        {
            let mut mapping = self.module_qn_to_file_path.write().unwrap();
            mapping.insert(module_qn.to_string(), file_path.to_path_buf());
        }

        // Create File -> Module relationship (BELONGS_TO_MODULE)
        // This allows traversal from File to its Module and supports
        // multi-file modules (Go packages, Rust modules, Python packages)
        let file_qn = self.calculate_file_qn(file_path);
        self.ingestor.add_relationship(&file_qn, "BELONGS_TO_MODULE", module_qn);

        // Link Module to parent container (Package, Folder, or Project)
        self.link_module_to_parent(module_qn, file_path)?;

        Ok(())
    }

    /// Calculate the qualified name for a File node.
    ///
    /// File QN format: project_name.folder1.folder2.filename.ext
    /// Example: myproject.src.utils.helper.py
    fn calculate_file_qn(&self, file_path: &Path) -> String {
        let relative_path = file_path
            .strip_prefix(&self.repo_path)
            .unwrap_or(file_path);

        let mut parts = vec![self.project_name.clone()];
        parts.extend(
            relative_path
                .components()
                .map(|c| c.as_os_str().to_string_lossy().to_string())
        );
        parts.join(".")
    }

    /// Link a Module to its parent container via CONTAINS_MODULE relationship.
    ///
    /// Determines the parent type (Package, Folder, or Project) based on the
    /// file's parent directory and creates the appropriate relationship.
    fn link_module_to_parent(&self, module_qn: &str, file_path: &Path) -> ParserResult<()> {
        // Get parent directory
        let parent_dir = match file_path.parent() {
            Some(p) => p,
            None => {
                // File at root - link to Project
                self.ingestor.add_relationship(
                    &self.project_name,
                    "CONTAINS_MODULE",
                    module_qn,
                );
                return Ok(());
            }
        };

        // Check if parent is the repo root
        if parent_dir == self.repo_path {
            // Link to Project
            self.ingestor.add_relationship(
                &self.project_name,
                "CONTAINS_MODULE",
                module_qn,
            );
            return Ok(());
        }

        // Check if parent directory is a package (has package indicators)
        if self.is_package_directory(parent_dir) {
            // Calculate parent package QN
            let parent_qn = self.calculate_parent_package_qn(parent_dir)?;
            self.ingestor.add_relationship(
                &parent_qn,
                "CONTAINS_MODULE",
                module_qn,
            );
        } else {
            // Parent is a regular folder - calculate folder QN from path
            let relative_path = parent_dir
                .strip_prefix(&self.repo_path)
                .unwrap_or(parent_dir);

            // Build folder qualified name: project.folder1.folder2
            let mut parts = vec![self.project_name.clone()];
            parts.extend(
                relative_path
                    .components()
                    .map(|c| c.as_os_str().to_string_lossy().to_string())
            );
            let folder_qn = parts.join(".");

            self.ingestor.add_relationship(
                &folder_qn,
                "CONTAINS_MODULE",
                module_qn,
            );
        }

        Ok(())
    }

    /// Check if a directory is a package (contains package indicators).
    fn is_package_directory(&self, dir: &Path) -> bool {
        const PACKAGE_INDICATORS: &[&str] = &[
            "__init__.py",     // Python
            "package.json",    // JavaScript/TypeScript
            "pom.xml",         // Java (Maven)
            "build.gradle",    // Java (Gradle)
            "build.gradle.kts",// Kotlin (Gradle)
            "Cargo.toml",      // Rust
            "go.mod",          // Go
            "CMakeLists.txt",  // C/C++
        ];

        for indicator in PACKAGE_INDICATORS {
            if dir.join(indicator).exists() {
                return true;
            }
        }
        false
    }

    /// Calculate the qualified name for a parent package directory.
    fn calculate_parent_package_qn(&self, dir: &Path) -> ParserResult<String> {
        let relative_path = dir
            .strip_prefix(&self.repo_path)
            .map_err(|e| ParserError::ast_extraction(format!("Dir not in repo: {}", e)))?;

        let mut qn_parts = vec![self.project_name.clone()];
        for component in relative_path.components() {
            if let std::path::Component::Normal(name) = component {
                if let Some(name_str) = name.to_str() {
                    qn_parts.push(name_str.to_string());
                }
            }
        }

        Ok(qn_parts.join("."))
    }

    /// Create DEFINES relationship: Module → Entity.
    ///
    /// This relationship links a module to the top-level entities it defines
    /// (functions, classes, interfaces, enums, types).
    fn create_defines_relationship(
        &self,
        module_qn: &str,
        _entity_type: &str,
        entity_qn: &str,
    ) -> ParserResult<()> {
        // Pass just qualified names - ingestor matches by qualified_name property
        self.ingestor.add_relationship(
            module_qn,
            "DEFINES",
            entity_qn,
        );
        Ok(())
    }

    /// Create DEFINES_METHOD relationship: Class → Method.
    ///
    /// This relationship links a class to its methods/constructors with metadata:
    /// - access: "public" | "private" | "protected"
    /// - definition_order: Integer (method position in class)
    #[allow(dead_code)]
    fn create_defines_method_relationship(
        &self,
        _class_type: &str,
        class_qn: &str,
        method_qn: &str,
        _access: Option<&str>,        // Will be used when GraphIngestor supports properties (P2-017)
        _definition_order: usize,     // Will be used when GraphIngestor supports properties (P2-017)
    ) -> ParserResult<()> {
        // Note: The current GraphIngestor trait doesn't support relationship properties
        // This will be enhanced when FalkorDBIngestor is implemented in P2-017
        // For now, we create the relationship without properties
        // Pass just qualified names - ingestor matches by qualified_name property
        self.ingestor.add_relationship(
            class_qn,
            "DEFINES_METHOD",
            method_qn,
        );

        // TODO: Add properties when GraphIngestor supports it
        // props.insert("access".to_string(), access.unwrap_or("public").to_string());
        // props.insert("definition_order".to_string(), definition_order.to_string());

        Ok(())
    }

    /// Build qualified name for a code entity.
    ///
    /// Traverses the AST upward from the given node to build a fully qualified name
    /// by collecting parent scope names (classes, nested functions).
    ///
    /// # Algorithm
    ///
    /// 1. Start from node's parent
    /// 2. Walk up the tree collecting scope names
    /// 3. Stop at module boundary
    /// 4. Build QN: module_qn.scope1.scope2.simple_name
    ///
    /// # Examples
    ///
    /// ```text
    /// Class method: myproject.module.ClassName.methodName
    /// Nested function: myproject.module.outer_func.inner_func
    /// Top-level function: myproject.module.function_name
    /// ```
    fn build_qualified_name(
        &self,
        node: Node,
        module_qn: &str,
        simple_name: &str,
        language: Language,
    ) -> String {
        let mut scope_path = Vec::new();
        let mut current = node.parent();

        // Traverse upward collecting scope names
        while let Some(parent) = current {
            // Stop at module boundary
            if self.is_module_boundary(&parent, language) {
                break;
            }

            // Collect scope names (classes, functions)
            if self.is_scope_node(&parent, language) {
                if let Some(scope_name) = self.extract_scope_name(&parent, language) {
                    scope_path.push(scope_name);
                }
            }

            current = parent.parent();
        }

        // Reverse to get correct order (outermost to innermost)
        scope_path.reverse();

        // Build qualified name
        let mut qn = module_qn.to_string();
        for scope in scope_path {
            qn.push('.');
            qn.push_str(&scope);
        }
        qn.push('.');
        qn.push_str(simple_name);

        qn
    }

    /// Check if a node represents a module boundary.
    fn is_module_boundary(&self, node: &Node, language: Language) -> bool {
        let kind = node.kind();
        match language {
            Language::Python => kind == "module",
            Language::JavaScript | Language::TypeScript => kind == "program",
            Language::Java | Language::Kotlin => kind == "program",
            Language::Cpp | Language::C => kind == "translation_unit",
            Language::Go => kind == "source_file",
            Language::Rust => kind == "source_file",
            Language::Ruby => kind == "program",
            Language::Php => kind == "program",
            Language::CSharp => kind == "compilation_unit",
            Language::Swift => kind == "source_file",
            Language::Scala => kind == "compilation_unit",
            Language::Bash => kind == "program",
            Language::Html => kind == "document",
        }
    }

    /// Check if a node represents a scope (class, function).
    fn is_scope_node(&self, node: &Node, language: Language) -> bool {
        let kind = node.kind();
        match language {
            Language::Python => matches!(
                kind,
                "class_definition" | "function_definition" | "decorated_definition"
            ),
            Language::JavaScript | Language::TypeScript => matches!(
                kind,
                "class_declaration"
                    | "function_declaration"
                    | "method_definition"
                    | "arrow_function"
            ),
            Language::Java | Language::Kotlin => matches!(
                kind,
                "class_declaration" | "interface_declaration" | "method_declaration" | "function_declaration"
            ),
            Language::Cpp => matches!(
                kind,
                "class_specifier" | "function_definition" | "namespace_definition"
            ),
            Language::Rust => matches!(kind, "struct_item" | "function_item" | "impl_item"),
            Language::Go => matches!(kind, "type_declaration" | "function_declaration"),
            Language::C => matches!(kind, "struct_specifier" | "function_definition"),
            Language::Ruby => matches!(kind, "class" | "module" | "method" | "singleton_method"),
            Language::Php => matches!(kind, "class_declaration" | "method_declaration" | "function_definition"),
            Language::CSharp => matches!(kind, "class_declaration" | "method_declaration" | "namespace_declaration"),
            Language::Swift => matches!(kind, "class_declaration" | "function_declaration" | "struct_declaration"),
            Language::Scala => matches!(kind, "class_definition" | "object_definition" | "function_definition"),
            Language::Bash => matches!(kind, "function_definition"),
            Language::Html => false, // HTML doesn't have scope nodes
        }
    }

    /// Extract scope name from a node.
    fn extract_scope_name(&self, node: &Node, _language: Language) -> Option<String> {
        // Try standard "name" field first
        if let Some(_name_node) = node.child_by_field_name("name") {
            // Note: source is not available here, so we'll need to handle this differently
            // For now, return None and we'll improve this in Phase 3
            return None;
        }

        // Try "identifier" child
        for child in node.children(&mut node.walk()) {
            if child.kind() == "identifier" {
                // Note: source is not available here either
                // This will be fixed in Phase 3 when we implement the full extraction logic
                return None;
            }
        }

        None
    }

    /// Register entity in shared registries.
    ///
    /// Updates:
    /// - FunctionRegistry: Maps qualified name → file path
    /// - SimpleNameLookup: Maps simple name → [qualified names]
    fn register_entity(&self, qualified_name: &str, simple_name: &str, file_path: &Path) {
        // Update function registry
        {
            let mut registry = self.function_registry.write().unwrap();
            registry.register(qualified_name.to_string(), file_path.to_path_buf());
        }

        // Update simple name lookup
        {
            let mut lookup = self.simple_name_lookup.write().unwrap();
            lookup
                .entry(simple_name.to_string())
                .or_insert_with(Vec::new)
                .push(qualified_name.to_string());
        }
    }
}

impl DefinitionProcessor for DefinitionProcessorImpl {
    fn process_file(
        &self,
        file_path: &Path,
        tree: &tree_sitter::Tree,
        source: &[u8],
        language: Language,
    ) -> ParserResult<ProcessingResult> {
        let mut result = ProcessingResult::new();

        // Calculate module qualified name
        let module_qn = self.calculate_module_qn(file_path)?;

        // Create Module node (also links to parent via CONTAINS_MODULE)
        self.create_module_node(&module_qn, file_path, language)?;
        result.entities_count += 1;
        result.relationships_count += 1; // CONTAINS_MODULE relationship

        // Extract top-level functions
        let root = tree.root_node();
        let functions = self.extract_functions(root, source, language, file_path);

        for func in functions {
            // Create Function node
            self.ingest_function(&func, &module_qn, language, &mut result)?;
        }

        // Extract classes
        let classes = self.extract_classes(root, source, language, file_path);

        for class in classes {
            // Create Class node
            self.ingest_class(&class, &module_qn, language, &mut result)?;
        }

        // Extract and ingest methods from classes
        let methods = self.extract_methods(root, source, language, file_path);
        for method in methods {
            self.ingest_method(&method, &module_qn, language, &mut result)?;
        }

        // Process inheritance relationships for classes in this file
        self.process_inheritance_relationships(&mut result)?;

        // TODO: Process interface implementation relationships (requires type resolution)

        Ok(result)
    }

    fn extract_functions(&self, _root: Node, source: &[u8], language: Language, file_path: &Path) -> Vec<FunctionDef> {
        let source_str = std::str::from_utf8(source).unwrap_or("");
        let file_path_str = file_path.to_string_lossy();

        // Use YAML rules via RuleBasedExtractor
        match self.rule_extractor.extract_functions(language, source_str, &file_path_str) {
            Ok(mut functions) => {
                // Ensure file_path is set correctly
                for func in &mut functions {
                    if func.file_path.as_os_str().is_empty() {
                        func.file_path = file_path.to_path_buf();
                    }
                }
                functions
            }
            Err(e) => {
                log::debug!(
                    "Rule-based function extraction failed for {:?} in {}: {}",
                    language,
                    file_path_str,
                    e
                );
                Vec::new()
            }
        }
    }

    fn extract_classes(&self, _root: Node, source: &[u8], language: Language, file_path: &Path) -> Vec<ClassDef> {
        let source_str = std::str::from_utf8(source).unwrap_or("");
        let file_path_str = file_path.to_string_lossy();

        // Use YAML rules via RuleBasedExtractor
        match self.rule_extractor.extract_classes(language, source_str, &file_path_str) {
            Ok(mut classes) => {
                // Ensure file_path is set correctly
                for class in &mut classes {
                    if class.file_path.as_os_str().is_empty() {
                        class.file_path = file_path.to_path_buf();
                    }
                }
                classes
            }
            Err(e) => {
                log::debug!(
                    "Rule-based class extraction failed for {:?} in {}: {}",
                    language,
                    file_path_str,
                    e
                );
                Vec::new()
            }
        }
    }

    fn resolve_external_packages(&self) -> usize {
        let referenced = self.referenced_types.read().unwrap();
        let known_types = self.simple_name_lookup.read().unwrap();

        let mut count = 0;

        for type_name in referenced.iter() {
            // Check if this type is defined in our codebase
            // simple_name_lookup has: simple_name -> Vec<FQN>
            //
            // Case 1: type_name is FQN (resolved successfully)
            //   → Check if it exists as a VALUE in the map
            // Case 2: type_name is simple name (resolution failed)
            //   → Check if it exists as a KEY in the map

            let is_internal = if type_name.contains('.') {
                // FQN - check in values
                known_types.values().any(|fqns| fqns.contains(type_name))
            } else {
                // Simple name - check in keys
                known_types.contains_key(type_name)
            };

            if !is_internal {
                // It's an external type - create an ExternalPackage node
                let mut props = HashMap::new();
                props.insert("name".to_string(), type_name.clone());
                props.insert("qualified_name".to_string(), type_name.clone());
                props.insert("is_external".to_string(), "true".to_string());

                // Try to infer the package for well-known types
                if let Some(package) = infer_external_package(type_name) {
                    props.insert("package".to_string(), package);
                }

                self.ingestor.add_node("ExternalPackage", props);
                count += 1;
            }
        }

        count
    }

    fn flush_type_relationships(&self) -> usize {
        // Take all pending relationships
        let pending = std::mem::take(&mut *self.pending_type_relationships.write().unwrap());
        let mut count = 0;
        let mut seen_relationships: std::collections::HashSet<(String, &'static str, String)> =
            std::collections::HashSet::new();

        for rel in pending {
            // Now resolve the type using the fully populated SimpleNameLookup
            let resolved_type = self.resolve_type_to_fqn(&rel.simple_type, &rel.module_qn, rel.language);

            // Deduplicate relationships
            let key = (rel.from_qn.clone(), rel.rel_type, resolved_type.clone());
            if seen_relationships.contains(&key) {
                continue;
            }
            seen_relationships.insert(key);

            // Create the relationship
            self.ingestor.add_relationship(
                &rel.from_qn,
                rel.rel_type,
                &resolved_type,
            );

            // Track for external package resolution
            self.track_referenced_type(&resolved_type);
            count += 1;
        }

        count
    }
}

impl DefinitionProcessorImpl {
    /// Extract methods from all classes.
    ///
    /// Uses YAML rules via RuleBasedExtractor to extract methods.
    /// Methods are functions defined inside classes, structs, impl blocks, etc.
    fn extract_methods(&self, _root: Node, source: &[u8], language: Language, file_path: &Path) -> Vec<FunctionDef> {
        let source_str = std::str::from_utf8(source).unwrap_or("");
        let file_path_str = file_path.to_string_lossy();

        // Use YAML rules via RuleBasedExtractor
        match self.rule_extractor.extract_methods(language, source_str, &file_path_str) {
            Ok(mut methods) => {
                // Ensure file_path is set correctly
                for method in &mut methods {
                    if method.file_path.as_os_str().is_empty() {
                        method.file_path = file_path.to_path_buf();
                    }
                }
                methods
            }
            Err(e) => {
                log::debug!(
                    "Rule-based method extraction failed for {:?} in {}: {}",
                    language,
                    file_path_str,
                    e
                );
                Vec::new()
            }
        }
    }


    /// Ingest a function definition to the graph.
    fn ingest_function(
        &self,
        func: &FunctionDef,
        module_qn: &str,
        language: Language,
        result: &mut ProcessingResult,
    ) -> ParserResult<()> {
        // Build qualified name:
        // - If extractor provided parent scope (nested function): module.parent_scope.simple_name
        // - Otherwise: module.simple_name
        let qualified_name = if func.qualified_name.is_empty() {
            format!("{}.{}", module_qn, func.simple_name)
        } else {
            // Extractor provided parent scope path
            format!("{}.{}.{}", module_qn, func.qualified_name, func.simple_name)
        };

        let mut props = HashMap::new();
        props.insert("qualified_name".to_string(), qualified_name.clone());
        props.insert("name".to_string(), func.simple_name.clone());
        props.insert(
            "file_path".to_string(),
            func.file_path.display().to_string(),
        );
        props.insert("start_line".to_string(), func.start_line.to_string());
        props.insert("end_line".to_string(), func.end_line.to_string());

        // Serialize parameters as JSON
        if !func.parameters.is_empty() {
            if let Ok(params_json) = serde_json::to_string(&func.parameters) {
                props.insert("parameters_json".to_string(), params_json);
            }
        }

        // Add return type if available
        if let Some(ref return_type) = func.return_type {
            props.insert("return_type".to_string(), return_type.clone());
        }

        // Add flags
        props.insert("is_async".to_string(), func.is_async.to_string());
        props.insert("is_generator".to_string(), func.is_generator.to_string());

        // Add docstring if available
        if let Some(ref docstring) = func.docstring {
            props.insert("docstring".to_string(), docstring.clone());
        }

        // Add language
        props.insert("language".to_string(), language.name().to_string());

        // Add timestamps
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        props.insert("indexed_at".to_string(), now.to_string());
        props.insert("modified_at".to_string(), now.to_string());

        // Create Function node
        self.ingestor.add_node("Function", props);

        // Register in shared registries
        self.register_entity(&qualified_name, &func.simple_name, &func.file_path);

        // Create DEFINES relationship
        self.create_defines_relationship(module_qn, "Function", &qualified_name)?;

        result.entities_count += 1;
        result.relationships_count += 1;

        // Create USES_TYPE relationships for parameter types
        let param_type_count = self.create_uses_type_relationships(
            &qualified_name,
            &func.parameters,
            func.return_type.as_deref(),
            language,
            module_qn,
        );
        result.relationships_count += param_type_count;

        Ok(())
    }

    /// Ingest a class definition to the graph.
    fn ingest_class(
        &self,
        class: &ClassDef,
        module_qn: &str,
        language: Language,
        result: &mut ProcessingResult,
    ) -> ParserResult<()> {
        // Build qualified name:
        // - If extractor provided parent scope (nested class): module.parent_scope.simple_name
        // - Otherwise: module.simple_name
        let qualified_name = if class.qualified_name.is_empty() {
            format!("{}.{}", module_qn, class.simple_name)
        } else {
            // Extractor provided parent scope path
            format!("{}.{}.{}", module_qn, class.qualified_name, class.simple_name)
        };

        let mut props = HashMap::new();
        props.insert("qualified_name".to_string(), qualified_name.clone());
        props.insert("name".to_string(), class.simple_name.clone());
        props.insert(
            "file_path".to_string(),
            class.file_path.display().to_string(),
        );
        props.insert("start_line".to_string(), class.start_line.to_string());
        props.insert("end_line".to_string(), class.end_line.to_string());

        // Add class-specific properties
        props.insert("is_abstract".to_string(), class.is_abstract.to_string());

        // Add docstring if available
        if let Some(ref docstring) = class.docstring {
            props.insert("docstring".to_string(), docstring.clone());
        }

        // Add language
        props.insert("language".to_string(), language.name().to_string());

        // Add timestamps
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        props.insert("indexed_at".to_string(), now.to_string());
        props.insert("modified_at".to_string(), now.to_string());

        // Create Class node
        self.ingestor.add_node("Class", props);

        // Register in shared registries
        self.register_entity(&qualified_name, &class.simple_name, &class.file_path);

        // Track inheritance for later INHERITS relationship creation
        if !class.base_classes.is_empty() {
            let mut inheritance = self.class_inheritance.write().unwrap();
            inheritance.insert(qualified_name.clone(), class.base_classes.clone());
        }

        // Track interfaces for later IMPLEMENTS relationship creation
        if !class.interfaces.is_empty() {
            let mut interfaces = self.class_interfaces.write().unwrap();
            interfaces.insert(qualified_name.clone(), class.interfaces.clone());
        }

        // Create DEFINES relationship
        self.create_defines_relationship(module_qn, "Class", &qualified_name)?;

        result.entities_count += 1;
        result.relationships_count += 1;

        // Create DEPENDS_ON relationships for field types
        let field_type_count = self.create_depends_on_for_fields(
            &qualified_name,
            &class.fields,
            language,
            module_qn,
        );
        result.relationships_count += field_type_count;

        Ok(())
    }

    /// Create DEPENDS_ON relationships for class field types.
    ///
    /// For each non-primitive field type, creates a DEPENDS_ON relationship
    /// from the class to the field's type. Type names are resolved to their
    /// fully qualified names using the import registry.
    ///
    /// Example:
    /// - `private SessionFactory sessionFactory;` creates DEPENDS_ON from Class to SessionFactory
    /// - `private List<Product> products;` creates DEPENDS_ON from Class to Product
    /// - `private cartDao cartDao;` with import → DEPENDS_ON from Class to com.app.dao.cartDao
    fn create_depends_on_for_fields(
        &self,
        class_qn: &str,
        fields: &[super::processor_traits::Field],
        language: Language,
        module_qn: &str,
    ) -> usize {
        let mut count = 0;
        let mut seen_types: Vec<String> = Vec::new();

        for field in fields {
            if let Some(ref type_annotation) = field.type_annotation {
                let class_types = extract_class_types_from_annotation(type_annotation, language);
                for type_name in class_types {
                    if !seen_types.contains(&type_name) {
                        // Store as pending relationship - will be resolved and created
                        // in flush_type_relationships() after all definitions are extracted
                        self.pending_type_relationships.write().unwrap().push(
                            PendingTypeRelationship {
                                from_qn: class_qn.to_string(),
                                rel_type: "DEPENDS_ON",
                                simple_type: type_name.clone(),
                                module_qn: module_qn.to_string(),
                                language,
                            }
                        );
                        seen_types.push(type_name);
                        count += 1;
                    }
                }
            }
        }

        count
    }

    /// Track a referenced type for later external package resolution.
    fn track_referenced_type(&self, type_name: &str) {
        self.referenced_types.write().unwrap().insert(type_name.to_string());
    }

    /// Ingest a method definition to the graph.
    ///
    /// Methods are functions that belong to classes. They have a parent class scope
    /// and are linked via DEFINES_METHOD relationships.
    fn ingest_method(
        &self,
        method: &FunctionDef,
        module_qn: &str,
        language: Language,
        result: &mut ProcessingResult,
    ) -> ParserResult<()> {
        // Build qualified name: module.class_scope.method_name
        let qualified_name = if method.qualified_name.is_empty() {
            // No parent scope - shouldn't happen for methods
            return Ok(());
        } else {
            // Method has parent class scope
            format!("{}.{}.{}", module_qn, method.qualified_name, method.simple_name)
        };

        // Extract class qualified name from method's parent scope
        let class_qn = format!("{}.{}", module_qn, method.qualified_name);

        let mut props = HashMap::new();
        props.insert("qualified_name".to_string(), qualified_name.clone());
        props.insert("name".to_string(), method.simple_name.clone());
        props.insert(
            "file_path".to_string(),
            method.file_path.display().to_string(),
        );
        props.insert("start_line".to_string(), method.start_line.to_string());
        props.insert("end_line".to_string(), method.end_line.to_string());

        // Serialize parameters as JSON
        if !method.parameters.is_empty() {
            if let Ok(params_json) = serde_json::to_string(&method.parameters) {
                props.insert("parameters_json".to_string(), params_json);
            }
        }

        // Add return type if available
        if let Some(ref return_type) = method.return_type {
            props.insert("return_type".to_string(), return_type.clone());
        }

        // Add flags
        props.insert("is_async".to_string(), method.is_async.to_string());
        props.insert("is_generator".to_string(), method.is_generator.to_string());

        // Add docstring if available
        if let Some(ref docstring) = method.docstring {
            props.insert("docstring".to_string(), docstring.clone());
        }

        // Add language
        props.insert("language".to_string(), language.name().to_string());

        // Add timestamps
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        props.insert("indexed_at".to_string(), now.to_string());
        props.insert("modified_at".to_string(), now.to_string());

        // Create Method node
        self.ingestor.add_node("Method", props);

        // Register in shared registries
        self.register_entity(&qualified_name, &method.simple_name, &method.file_path);

        // Create DEFINES_METHOD relationship: Class -> Method
        // Pass just qualified names - ingestor matches by qualified_name property
        self.ingestor.add_relationship(
            &class_qn,
            "DEFINES_METHOD",
            &qualified_name,
        );

        result.entities_count += 1;
        result.relationships_count += 1;

        // Create USES_TYPE relationships for parameter types and return type
        let param_type_count = self.create_uses_type_relationships(
            &qualified_name,
            &method.parameters,
            method.return_type.as_deref(),
            language,
            module_qn,
        );
        result.relationships_count += param_type_count;

        Ok(())
    }

    /// Create type relationships for parameter types and return type.
    ///
    /// For each non-primitive type in parameters, creates a USES_TYPE relationship.
    /// For each non-primitive type in return type, creates a RETURNS_TYPE relationship.
    ///
    /// Example:
    /// - `void updateProduct(Product product)` creates USES_TYPE: updateProduct -> Product
    /// - `List<Order> getOrders()` creates RETURNS_TYPE: getOrders -> Order
    fn create_uses_type_relationships(
        &self,
        function_qn: &str,
        parameters: &[Parameter],
        return_type: Option<&str>,
        language: Language,
        module_qn: &str,
    ) -> usize {
        let mut count = 0;
        let mut seen_types: Vec<String> = Vec::new();

        // Process parameter types
        for param in parameters {
            if let Some(ref type_annotation) = param.type_annotation {
                let class_types = extract_class_types_from_annotation(type_annotation, language);
                for type_name in class_types {
                    if !seen_types.contains(&type_name) {
                        // Store as pending relationship - will be resolved and created
                        // in flush_type_relationships() after all definitions are extracted
                        self.pending_type_relationships.write().unwrap().push(
                            PendingTypeRelationship {
                                from_qn: function_qn.to_string(),
                                rel_type: "USES_TYPE",
                                simple_type: type_name.clone(),
                                module_qn: module_qn.to_string(),
                                language,
                            }
                        );
                        seen_types.push(type_name);
                        count += 1;
                    }
                }
            }
        }

        // Process return type - create RETURNS_TYPE relationship (separate from parameter USES_TYPE)
        if let Some(return_type_str) = return_type {
            let class_types = extract_class_types_from_annotation(return_type_str, language);
            for type_name in class_types {
                if !seen_types.contains(&type_name) {
                    // Store as pending relationship - will be resolved and created
                    // in flush_type_relationships() after all definitions are extracted
                    self.pending_type_relationships.write().unwrap().push(
                        PendingTypeRelationship {
                            from_qn: function_qn.to_string(),
                            rel_type: "RETURNS_TYPE",
                            simple_type: type_name.clone(),
                            module_qn: module_qn.to_string(),
                            language,
                        }
                    );
                    seen_types.push(type_name);
                    count += 1;
                }
            }
        }

        count
    }

    /// Process inheritance and interface implementation relationships for all tracked classes.
    ///
    /// Creates:
    /// - INHERITS relationships from child classes to parent classes (extends)
    /// - IMPLEMENTS relationships from classes to implemented interfaces
    ///
    /// Note: This only creates relationships within the same file. Cross-file inheritance
    /// will be resolved later when all files are processed.
    fn process_inheritance_relationships(&self, result: &mut ProcessingResult) -> ParserResult<()> {
        // Process INHERITS relationships (class extends)
        {
            let inheritance = self.class_inheritance.read().unwrap();

            for (child_qn, base_classes) in inheritance.iter() {
                // Get module QN from child class QN (e.g., "com.app.models.User" → "com.app.models")
                let module_qn = child_qn
                    .rfind('.')
                    .map(|i| &child_qn[..i])
                    .unwrap_or(child_qn);

                for base_class in base_classes {
                    // Extract simple type name from generic type (e.g., "JpaRepository<User, Long>" → "JpaRepository")
                    let simple_name = extract_simple_type_name(base_class);

                    // Resolve to FQN using imports
                    let resolved_type = self.resolve_type_to_fqn(&simple_name, module_qn, Language::Java);

                    // Track for external package resolution
                    self.track_referenced_type(&resolved_type);

                    // Create INHERITS relationship (extends parent class)
                    self.ingestor.add_relationship(
                        child_qn,
                        "INHERITS",
                        &resolved_type,
                    );

                    result.relationships_count += 1;
                }
            }
        }

        // Process IMPLEMENTS relationships (class implements interface)
        {
            let interfaces = self.class_interfaces.read().unwrap();

            for (class_qn, interface_list) in interfaces.iter() {
                // Get module QN from class QN
                let module_qn = class_qn
                    .rfind('.')
                    .map(|i| &class_qn[..i])
                    .unwrap_or(class_qn);

                for interface_name in interface_list {
                    // Extract simple type name from generic type
                    let simple_name = extract_simple_type_name(interface_name);

                    // Resolve to FQN using imports
                    let resolved_type = self.resolve_type_to_fqn(&simple_name, module_qn, Language::Java);

                    // Track for external package resolution
                    self.track_referenced_type(&resolved_type);

                    // Create IMPLEMENTS relationship
                    self.ingestor.add_relationship(
                        class_qn,
                        "IMPLEMENTS",
                        &resolved_type,
                    );

                    result.relationships_count += 1;
                }
            }
        }

        Ok(())
    }
}

/// Extract simple type name from a generic type string.
/// Examples:
/// - "JpaRepository<User, Long>" → "JpaRepository"
/// - "Comparable<T>" → "Comparable"
/// - "HashMap" → "HashMap"
/// - "java.util.List<String>" → "java.util.List"
fn extract_simple_type_name(type_str: &str) -> String {
    // Find first '<' and take everything before it
    if let Some(idx) = type_str.find('<') {
        type_str[..idx].to_string()
    } else {
        type_str.to_string()
    }
}
