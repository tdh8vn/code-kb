//! Type inference engine for cross-language type resolution.
//!
//! This module implements the TypeInferenceEngine trait for inferring types
//! of variables, expressions, and method calls. It supports:
//!
//! - Generic type tracking (REQ-14): `List<User>`, `Map<K,V>`, etc.
//! - Variable type inference from declarations
//! - Method return type resolution based on generic parameters
//! - Cross-file type resolution via imports
//!
//! # Architecture
//!
//! ```text
//! ┌─────────────────────────────────────────────────────────────────┐
//! │                  TypeInferenceEngineImpl                         │
//! │  ┌─────────────────────────────────────────────────────────────┐│
//! │  │              GenericTypeTracker                              ││
//! │  │  ┌─────────────────┐  ┌─────────────────┐                   ││
//! │  │  │ var_types       │  │ method_returns   │                   ││
//! │  │  │ HashMap<String, │  │ HashMap<(base,   │                   ││
//! │  │  │   GenericType>  │  │   method), type> │                   ││
//! │  │  └─────────────────┘  └─────────────────┘                   ││
//! │  └─────────────────────────────────────────────────────────────┘│
//! │  ┌─────────────────────────────────────────────────────────────┐│
//! │  │              ScopeManager                                    ││
//! │  │  (tracks variable scopes per function)                       ││
//! │  └─────────────────────────────────────────────────────────────┘│
//! └─────────────────────────────────────────────────────────────────┘
//! ```
//!
//! # Example
//!
//! ```rust,ignore
//! let engine = TypeInferenceEngineImpl::new(import_registry, class_registry);
//!
//! // Track generic variable
//! engine.track_declaration("users", "List<User>", Language::Java);
//!
//! // Resolve method return type
//! let return_type = engine.resolve_method_return_type("users", "get");
//! // Returns Some("User")
//! ```

use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, RwLock};

use tree_sitter::Node;

use super::import_processor::SharedImportRegistry;
use super::language_config::Language;
use super::processor_traits::{TypeInfo, TypeInferenceEngine};

// ============================================================================
// Generic Type Representation
// ============================================================================

/// Represents a generic type with type parameters.
///
/// Examples:
/// - `List<User>` → GenericType { base_type: "List", type_params: ["User"] }
/// - `Map<String, List<User>>` → GenericType { base_type: "Map", type_params: ["String", "List<User>"] }
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GenericType {
    /// Base type name (e.g., "List", "Map", "Optional")
    pub base_type: String,
    /// Type parameters (possibly nested generics)
    pub type_params: Vec<String>,
    /// Whether this is a primitive/builtin type
    pub is_builtin: bool,
}

impl GenericType {
    /// Create a simple non-generic type.
    pub fn simple(name: &str) -> Self {
        Self {
            base_type: name.to_string(),
            type_params: Vec::new(),
            is_builtin: false,
        }
    }

    /// Create a generic type with one type parameter.
    pub fn with_one_param(base: &str, param: &str) -> Self {
        Self {
            base_type: base.to_string(),
            type_params: vec![param.to_string()],
            is_builtin: false,
        }
    }

    /// Create a generic type with multiple type parameters.
    pub fn with_params(base: &str, params: Vec<String>) -> Self {
        Self {
            base_type: base.to_string(),
            type_params: params,
            is_builtin: false,
        }
    }

    /// Create a builtin type.
    pub fn builtin(name: &str) -> Self {
        Self {
            base_type: name.to_string(),
            type_params: Vec::new(),
            is_builtin: true,
        }
    }

    /// Get the first type parameter (for collections like List<T>).
    pub fn first_param(&self) -> Option<&str> {
        self.type_params.first().map(|s| s.as_str())
    }

    /// Get the second type parameter (for maps like Map<K,V>).
    pub fn second_param(&self) -> Option<&str> {
        self.type_params.get(1).map(|s| s.as_str())
    }

    /// Check if this is a collection type (List, Set, etc.).
    pub fn is_collection(&self) -> bool {
        matches!(
            self.base_type.as_str(),
            "List" | "ArrayList" | "LinkedList" | "Set" | "HashSet" | "TreeSet"
            | "Collection" | "Iterable" | "Queue" | "Deque" | "Stack"
            | "Vector" | "Array" | "array"
        )
    }

    /// Check if this is a map type.
    pub fn is_map(&self) -> bool {
        matches!(
            self.base_type.as_str(),
            "Map" | "HashMap" | "TreeMap" | "LinkedHashMap" | "ConcurrentHashMap"
            | "Dict" | "dict" | "Dictionary"
        )
    }

    /// Check if this is an optional type.
    pub fn is_optional(&self) -> bool {
        matches!(
            self.base_type.as_str(),
            "Optional" | "Option" | "Maybe"
        )
    }

    /// Check if this is a stream type.
    pub fn is_stream(&self) -> bool {
        matches!(
            self.base_type.as_str(),
            "Stream" | "IntStream" | "LongStream" | "DoubleStream"
        )
    }

    /// Convert to display string.
    pub fn to_string(&self) -> String {
        if self.type_params.is_empty() {
            self.base_type.clone()
        } else {
            format!("{}<{}>", self.base_type, self.type_params.join(", "))
        }
    }
}

/// Parse a type string into a GenericType.
///
/// Examples:
/// - "String" → GenericType::simple("String")
/// - "List<User>" → GenericType::with_one_param("List", "User")
/// - "Map<String, Integer>" → GenericType::with_params("Map", ["String", "Integer"])
pub fn parse_type_string(type_str: &str) -> GenericType {
    let type_str = type_str.trim();

    // Find the start of generic parameters
    if let Some(angle_start) = type_str.find('<') {
        if type_str.ends_with('>') {
            let base = type_str[..angle_start].trim().to_string();
            let params_str = &type_str[angle_start + 1..type_str.len() - 1];

            // Parse parameters (handle nested generics)
            let params = parse_type_params(params_str);

            return GenericType {
                base_type: base,
                type_params: params,
                is_builtin: false,
            };
        }
    }

    // Handle array types
    if type_str.ends_with("[]") {
        let element_type = type_str[..type_str.len() - 2].trim().to_string();
        return GenericType::with_one_param("Array", &element_type);
    }

    // Simple type
    GenericType::simple(type_str)
}

/// Parse generic type parameters, handling nested generics.
fn parse_type_params(params_str: &str) -> Vec<String> {
    let mut params = Vec::new();
    let mut current = String::new();
    let mut depth = 0;

    for ch in params_str.chars() {
        match ch {
            '<' => {
                depth += 1;
                current.push(ch);
            }
            '>' => {
                depth -= 1;
                current.push(ch);
            }
            ',' if depth == 0 => {
                let param = current.trim().to_string();
                if !param.is_empty() {
                    params.push(param);
                }
                current.clear();
            }
            _ => {
                current.push(ch);
            }
        }
    }

    // Don't forget the last parameter
    let param = current.trim().to_string();
    if !param.is_empty() {
        params.push(param);
    }

    params
}

// ============================================================================
// Variable Type Information
// ============================================================================

/// Information about a variable's type in a specific scope.
#[derive(Debug, Clone)]
pub struct VariableTypeInfo {
    /// Variable name
    pub name: String,
    /// Inferred type
    pub var_type: GenericType,
    /// Confidence level (0.0 - 1.0)
    pub confidence: f32,
    /// Source of type information
    pub source: TypeSource,
    /// Scope where this variable is defined
    pub scope: String,
}

/// Source of type information.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TypeSource {
    /// Explicit type annotation
    Annotation,
    /// Inferred from constructor call
    Constructor,
    /// Inferred from method return type
    MethodReturn,
    /// Inferred from assignment
    Assignment,
    /// Inferred from parameter
    Parameter,
    /// Unknown/fallback
    Unknown,
}

// ============================================================================
// Generic Type Tracker
// ============================================================================

/// Tracks generic types for variables in scope.
///
/// Supports:
/// - Recording variable types from declarations
/// - Resolving method return types based on generic parameters
/// - Tracking type flow through method chains
#[derive(Debug)]
pub struct GenericTypeTracker {
    /// Variable name → Type information
    /// Key format: "scope.variable_name" for disambiguation
    var_types: HashMap<String, VariableTypeInfo>,

    /// Known method return type patterns
    /// Key: (base_type, method_name), Value: return type index or pattern
    method_return_patterns: HashMap<(String, String), MethodReturnPattern>,
}

/// Pattern for method return types.
#[derive(Debug, Clone)]
pub enum MethodReturnPattern {
    /// Return first type parameter (e.g., List<T>.get() → T)
    FirstTypeParam,
    /// Return second type parameter (e.g., Map<K,V>.get() → V)
    SecondTypeParam,
    /// Return wrapped in Optional (e.g., Stream<T>.findFirst() → Optional<T>)
    OptionalFirstParam,
    /// Return the same generic type (e.g., List<T>.subList() → List<T>)
    SameType,
    /// Return a Stream of the element type
    StreamOfFirstParam,
    /// Return a specific fixed type
    FixedType(String),
    /// Return the base type itself (e.g., builder pattern)
    SelfType,
}

impl GenericTypeTracker {
    /// Create a new tracker with common method patterns.
    pub fn new() -> Self {
        let mut tracker = Self {
            var_types: HashMap::new(),
            method_return_patterns: HashMap::new(),
        };

        // Initialize common Java/Kotlin collection patterns
        tracker.add_collection_patterns();
        tracker.add_map_patterns();
        tracker.add_optional_patterns();
        tracker.add_stream_patterns();

        tracker
    }

    /// Add common collection method patterns.
    fn add_collection_patterns(&mut self) {
        let collection_types = ["List", "ArrayList", "LinkedList", "Set", "HashSet", "TreeSet", "Collection"];

        for base in collection_types {
            // get(index) → T
            self.method_return_patterns.insert(
                (base.to_string(), "get".to_string()),
                MethodReturnPattern::FirstTypeParam,
            );
            // iterator().next() → T
            self.method_return_patterns.insert(
                (base.to_string(), "first".to_string()),
                MethodReturnPattern::FirstTypeParam,
            );
            self.method_return_patterns.insert(
                (base.to_string(), "last".to_string()),
                MethodReturnPattern::FirstTypeParam,
            );
            // subList() → List<T>
            self.method_return_patterns.insert(
                (base.to_string(), "subList".to_string()),
                MethodReturnPattern::SameType,
            );
            // stream() → Stream<T>
            self.method_return_patterns.insert(
                (base.to_string(), "stream".to_string()),
                MethodReturnPattern::StreamOfFirstParam,
            );
        }
    }

    /// Add common map method patterns.
    fn add_map_patterns(&mut self) {
        let map_types = ["Map", "HashMap", "TreeMap", "LinkedHashMap", "ConcurrentHashMap"];

        for base in map_types {
            // get(key) → V
            self.method_return_patterns.insert(
                (base.to_string(), "get".to_string()),
                MethodReturnPattern::SecondTypeParam,
            );
            // getOrDefault(key, default) → V
            self.method_return_patterns.insert(
                (base.to_string(), "getOrDefault".to_string()),
                MethodReturnPattern::SecondTypeParam,
            );
            // keySet() → Set<K>
            self.method_return_patterns.insert(
                (base.to_string(), "keySet".to_string()),
                MethodReturnPattern::FirstTypeParam,
            );
            // values() → Collection<V>
            self.method_return_patterns.insert(
                (base.to_string(), "values".to_string()),
                MethodReturnPattern::SecondTypeParam,
            );
        }
    }

    /// Add Optional method patterns.
    fn add_optional_patterns(&mut self) {
        let optional_types = ["Optional", "Option"];

        for base in optional_types {
            // get(), orElse(), orElseGet() → T
            for method in ["get", "orElse", "orElseGet", "orElseThrow"] {
                self.method_return_patterns.insert(
                    (base.to_string(), method.to_string()),
                    MethodReturnPattern::FirstTypeParam,
                );
            }
        }
    }

    /// Add Stream method patterns.
    fn add_stream_patterns(&mut self) {
        let stream_types = ["Stream"];

        for base in stream_types {
            // findFirst(), findAny() → Optional<T>
            for method in ["findFirst", "findAny"] {
                self.method_return_patterns.insert(
                    (base.to_string(), method.to_string()),
                    MethodReturnPattern::OptionalFirstParam,
                );
            }
            // filter(), map(), etc. → Stream<T> (or transformed type)
            for method in ["filter", "distinct", "sorted", "peek", "limit", "skip"] {
                self.method_return_patterns.insert(
                    (base.to_string(), method.to_string()),
                    MethodReturnPattern::SameType,
                );
            }
            // reduce() can return Optional<T>
            self.method_return_patterns.insert(
                (base.to_string(), "reduce".to_string()),
                MethodReturnPattern::OptionalFirstParam,
            );
        }
    }

    /// Track a variable declaration with type.
    pub fn track_declaration(
        &mut self,
        var_name: &str,
        type_str: &str,
        scope: &str,
        source: TypeSource,
    ) {
        let var_type = parse_type_string(type_str);
        let key = format!("{}.{}", scope, var_name);

        self.var_types.insert(
            key,
            VariableTypeInfo {
                name: var_name.to_string(),
                var_type,
                confidence: match source {
                    TypeSource::Annotation => 1.0,
                    TypeSource::Constructor => 0.95,
                    TypeSource::MethodReturn => 0.85,
                    TypeSource::Parameter => 0.9,
                    TypeSource::Assignment => 0.7,
                    TypeSource::Unknown => 0.5,
                },
                source,
                scope: scope.to_string(),
            },
        );
    }

    /// Get the type of a variable.
    pub fn get_variable_type(&self, var_name: &str, scope: &str) -> Option<&GenericType> {
        // Try exact scope first
        let key = format!("{}.{}", scope, var_name);
        if let Some(info) = self.var_types.get(&key) {
            return Some(&info.var_type);
        }

        // Try parent scopes
        let mut current_scope = scope.to_string();
        while let Some(dot_pos) = current_scope.rfind('.') {
            current_scope = current_scope[..dot_pos].to_string();
            let key = format!("{}.{}", current_scope, var_name);
            if let Some(info) = self.var_types.get(&key) {
                return Some(&info.var_type);
            }
        }

        None
    }

    /// Resolve the return type of a method call on a typed variable.
    ///
    /// Example:
    /// ```text
    /// List<User> users = ...;
    /// users.get(0)  → resolves to "User"
    /// ```
    pub fn resolve_method_return_type(
        &self,
        object_type: &GenericType,
        method_name: &str,
    ) -> Option<String> {
        // Look up the pattern for this (base_type, method) combination
        let key = (object_type.base_type.clone(), method_name.to_string());

        if let Some(pattern) = self.method_return_patterns.get(&key) {
            return match pattern {
                MethodReturnPattern::FirstTypeParam => {
                    object_type.first_param().map(|s| s.to_string())
                }
                MethodReturnPattern::SecondTypeParam => {
                    object_type.second_param().map(|s| s.to_string())
                }
                MethodReturnPattern::OptionalFirstParam => {
                    object_type.first_param().map(|p| format!("Optional<{}>", p))
                }
                MethodReturnPattern::SameType => {
                    Some(object_type.to_string())
                }
                MethodReturnPattern::StreamOfFirstParam => {
                    object_type.first_param().map(|p| format!("Stream<{}>", p))
                }
                MethodReturnPattern::FixedType(t) => Some(t.clone()),
                MethodReturnPattern::SelfType => Some(object_type.base_type.clone()),
            };
        }

        // Check for common patterns by type category
        if object_type.is_collection() {
            // Common collection accessors
            if method_name == "get" || method_name == "remove" || method_name == "poll" {
                return object_type.first_param().map(|s| s.to_string());
            }
        }

        if object_type.is_map() {
            if method_name == "get" || method_name == "remove" {
                return object_type.second_param().map(|s| s.to_string());
            }
        }

        None
    }

    /// Resolve type through a method chain.
    ///
    /// Example:
    /// ```text
    /// users.stream().filter(...).findFirst()
    /// → List<User> → Stream<User> → Stream<User> → Optional<User>
    /// ```
    pub fn resolve_chain(
        &self,
        initial_type: &GenericType,
        method_chain: &[&str],
    ) -> Option<GenericType> {
        let mut current_type = initial_type.clone();

        for method in method_chain {
            if let Some(return_type_str) = self.resolve_method_return_type(&current_type, method) {
                current_type = parse_type_string(&return_type_str);
            } else {
                // Cannot resolve this method, return None
                return None;
            }
        }

        Some(current_type)
    }

    /// Clear all tracked types (e.g., when entering new file).
    pub fn clear(&mut self) {
        self.var_types.clear();
    }

    /// Remove types for a specific scope (e.g., when leaving a function).
    pub fn clear_scope(&mut self, scope: &str) {
        let prefix = format!("{}.", scope);
        self.var_types.retain(|k, _| !k.starts_with(&prefix) && k != scope);
    }
}

impl Default for GenericTypeTracker {
    fn default() -> Self {
        Self::new()
    }
}

// ============================================================================
// Type Inference Engine Implementation
// ============================================================================

/// Implementation of the TypeInferenceEngine trait.
///
/// Provides type inference for call resolution and improved semantic analysis.
pub struct TypeInferenceEngineImpl {
    /// Generic type tracker
    type_tracker: RwLock<GenericTypeTracker>,

    /// Import registry for resolving type names
    import_registry: Option<SharedImportRegistry>,

    /// Class inheritance information
    /// Maps: child_qualified_name → [parent_qualified_names]
    class_inheritance: Arc<RwLock<HashMap<String, Vec<String>>>>,

    /// Type aliases (e.g., from TypeScript type declarations)
    type_aliases: RwLock<HashMap<String, String>>,
}

impl TypeInferenceEngineImpl {
    /// Create a new type inference engine.
    pub fn new(
        import_registry: Option<SharedImportRegistry>,
        class_inheritance: Arc<RwLock<HashMap<String, Vec<String>>>>,
    ) -> Self {
        Self {
            type_tracker: RwLock::new(GenericTypeTracker::new()),
            import_registry,
            class_inheritance,
            type_aliases: RwLock::new(HashMap::new()),
        }
    }

    /// Create with default (empty) dependencies.
    pub fn default_instance() -> Self {
        Self {
            type_tracker: RwLock::new(GenericTypeTracker::new()),
            import_registry: None,
            class_inheritance: Arc::new(RwLock::new(HashMap::new())),
            type_aliases: RwLock::new(HashMap::new()),
        }
    }

    /// Track a variable declaration.
    pub fn track_variable(&self, var_name: &str, type_str: &str, scope: &str, source: TypeSource) {
        if let Ok(mut tracker) = self.type_tracker.write() {
            tracker.track_declaration(var_name, type_str, scope, source);
        }
    }

    /// Get the type of a variable.
    pub fn get_variable_type(&self, var_name: &str, scope: &str) -> Option<GenericType> {
        if let Ok(tracker) = self.type_tracker.read() {
            tracker.get_variable_type(var_name, scope).cloned()
        } else {
            None
        }
    }

    /// Resolve method return type for a variable.
    pub fn resolve_method_call(&self, var_name: &str, method: &str, scope: &str) -> Option<String> {
        if let Ok(tracker) = self.type_tracker.read() {
            if let Some(var_type) = tracker.get_variable_type(var_name, scope) {
                return tracker.resolve_method_return_type(var_type, method);
            }
        }
        None
    }

    /// Clear all type information.
    pub fn clear(&self) {
        if let Ok(mut tracker) = self.type_tracker.write() {
            tracker.clear();
        }
    }

    /// Register a type alias.
    pub fn register_alias(&self, alias: &str, target: &str) {
        if let Ok(mut aliases) = self.type_aliases.write() {
            aliases.insert(alias.to_string(), target.to_string());
        }
    }

    /// Resolve a type alias.
    pub fn resolve_alias(&self, type_name: &str) -> Option<String> {
        if let Ok(aliases) = self.type_aliases.read() {
            aliases.get(type_name).cloned()
        } else {
            None
        }
    }

    /// Process an AST node to extract type information.
    ///
    /// This is called during definition/call processing to track types.
    pub fn process_node(
        &self,
        node: Node,
        source: &[u8],
        scope: &str,
        language: Language,
    ) {
        match language {
            Language::Java => self.process_java_node(node, source, scope),
            Language::TypeScript => self.process_typescript_node(node, source, scope),
            Language::Python => self.process_python_node(node, source, scope),
            _ => {} // Other languages: no special handling yet
        }
    }

    /// Process Java-specific type declarations.
    fn process_java_node(&self, node: Node, source: &[u8], scope: &str) {
        // Look for local variable declarations
        if node.kind() == "local_variable_declaration" {
            self.extract_java_variable_declaration(node, source, scope);
        }
    }

    /// Extract type from Java variable declaration.
    fn extract_java_variable_declaration(&self, node: Node, source: &[u8], scope: &str) {
        // Java: type_identifier declarator
        // Example: List<User> users = new ArrayList<>();

        if let Some(type_node) = node.child_by_field_name("type") {
            let type_str = node_text(&type_node, source).unwrap_or_default();

            // Find the variable name from the declarator
            let mut cursor = node.walk();
            for child in node.children(&mut cursor) {
                if child.kind() == "variable_declarator" {
                    if let Some(name_node) = child.child_by_field_name("name") {
                        let var_name = node_text(&name_node, source).unwrap_or_default();
                        if !var_name.is_empty() && !type_str.is_empty() {
                            self.track_variable(&var_name, &type_str, scope, TypeSource::Annotation);
                        }
                    }
                }
            }
        }
    }

    /// Process TypeScript-specific type declarations.
    fn process_typescript_node(&self, node: Node, source: &[u8], scope: &str) {
        // Look for variable declarations with type annotations
        if node.kind() == "variable_declaration" || node.kind() == "lexical_declaration" {
            self.extract_typescript_variable_declaration(node, source, scope);
        }
    }

    /// Extract type from TypeScript variable declaration.
    fn extract_typescript_variable_declaration(&self, node: Node, source: &[u8], scope: &str) {
        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            if child.kind() == "variable_declarator" {
                // Look for name and type annotation
                let name = child
                    .child_by_field_name("name")
                    .and_then(|n| node_text(&n, source));

                // Type annotation is usually a sibling
                let type_ann = child
                    .child_by_field_name("type")
                    .and_then(|n| node_text(&n, source));

                if let (Some(name), Some(type_str)) = (name, type_ann) {
                    // Remove the leading ': ' from type annotation
                    let type_str = type_str.trim_start_matches(':').trim();
                    self.track_variable(&name, type_str, scope, TypeSource::Annotation);
                }
            }
        }
    }

    /// Process Python-specific type annotations.
    fn process_python_node(&self, node: Node, source: &[u8], scope: &str) {
        // Look for annotated assignments: var: Type = value
        if node.kind() == "assignment" || node.kind() == "annotated_assignment" {
            self.extract_python_annotated_assignment(node, source, scope);
        }
    }

    /// Extract type from Python annotated assignment.
    fn extract_python_annotated_assignment(&self, node: Node, source: &[u8], scope: &str) {
        // Python: identifier : type = value
        if let Some(left) = node.child_by_field_name("left") {
            let var_name = node_text(&left, source).unwrap_or_default();

            // Look for type annotation
            if let Some(type_node) = node.child_by_field_name("type") {
                let type_str = node_text(&type_node, source).unwrap_or_default();
                if !var_name.is_empty() && !type_str.is_empty() {
                    self.track_variable(&var_name, &type_str, scope, TypeSource::Annotation);
                }
            }
        }
    }
}

/// Helper function to extract text from an AST node.
fn node_text(node: &Node, source: &[u8]) -> Option<String> {
    node.utf8_text(source).ok().map(|s| s.to_string())
}

impl TypeInferenceEngine for TypeInferenceEngineImpl {
    fn infer_type(
        &self,
        node: Node,
        source: &[u8],
        file_path: &Path,
        language: Language,
    ) -> Option<TypeInfo> {
        // Extract scope from file path
        let scope = file_path.to_string_lossy().to_string();

        // Process the node for type information
        self.process_node(node, source, &scope, language);

        // For identifiers, try to look up their type
        if node.kind() == "identifier" {
            let var_name = node_text(&node, source)?;
            if let Some(generic_type) = self.get_variable_type(&var_name, &scope) {
                return Some(TypeInfo {
                    qualified_name: generic_type.to_string(),
                    is_builtin: generic_type.is_builtin,
                    generic_params: generic_type
                        .type_params
                        .iter()
                        .map(|p| TypeInfo::certain(p.clone()))
                        .collect(),
                    confidence: 0.9,
                });
            }
        }

        // For type identifiers, resolve directly
        if node.kind() == "type_identifier" || node.kind() == "generic_type" {
            let type_str = node_text(&node, source)?;
            let generic_type = parse_type_string(&type_str);
            return Some(TypeInfo {
                qualified_name: generic_type.to_string(),
                is_builtin: generic_type.is_builtin,
                generic_params: generic_type
                    .type_params
                    .iter()
                    .map(|p| TypeInfo::certain(p.clone()))
                    .collect(),
                confidence: 1.0,
            });
        }

        None
    }

    fn resolve_type_qualified_name(&self, type_name: &str, file_path: &Path) -> Option<String> {
        // Check for alias first
        if let Some(resolved) = self.resolve_alias(type_name) {
            return Some(resolved);
        }

        // Check import registry
        if let Some(ref registry) = self.import_registry {
            if let Ok(guard) = registry.read() {
                // Try to resolve via imports by looking up by file path
                if let Some(mapping) = guard.get_by_file(file_path) {
                    // Search imports for matching local name
                    for import in mapping.get_imports() {
                        if import.local_name == type_name {
                            return Some(import.full_qualified_name.clone());
                        }
                    }
                }
            }
        }

        // Return as-is if not found
        Some(type_name.to_string())
    }
}

// ============================================================================
// Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_simple_type() {
        let t = parse_type_string("String");
        assert_eq!(t.base_type, "String");
        assert!(t.type_params.is_empty());
    }

    #[test]
    fn test_parse_generic_type() {
        let t = parse_type_string("List<User>");
        assert_eq!(t.base_type, "List");
        assert_eq!(t.type_params, vec!["User"]);
    }

    #[test]
    fn test_parse_map_type() {
        let t = parse_type_string("Map<String, Integer>");
        assert_eq!(t.base_type, "Map");
        assert_eq!(t.type_params, vec!["String", "Integer"]);
    }

    #[test]
    fn test_parse_nested_generic() {
        let t = parse_type_string("Map<String, List<User>>");
        assert_eq!(t.base_type, "Map");
        assert_eq!(t.type_params, vec!["String", "List<User>"]);
    }

    #[test]
    fn test_parse_array_type() {
        let t = parse_type_string("User[]");
        assert_eq!(t.base_type, "Array");
        assert_eq!(t.type_params, vec!["User"]);
    }

    #[test]
    fn test_generic_type_tracker_basic() {
        let mut tracker = GenericTypeTracker::new();

        tracker.track_declaration(
            "users",
            "List<User>",
            "com.example.Service.findUsers",
            TypeSource::Annotation,
        );

        let var_type = tracker.get_variable_type("users", "com.example.Service.findUsers");
        assert!(var_type.is_some());
        let t = var_type.unwrap();
        assert_eq!(t.base_type, "List");
        assert_eq!(t.first_param(), Some("User"));
    }

    #[test]
    fn test_resolve_list_get() {
        let tracker = GenericTypeTracker::new();
        let list_type = GenericType::with_one_param("List", "User");

        let result = tracker.resolve_method_return_type(&list_type, "get");
        assert_eq!(result, Some("User".to_string()));
    }

    #[test]
    fn test_resolve_map_get() {
        let tracker = GenericTypeTracker::new();
        let map_type = GenericType::with_params("Map", vec!["String".to_string(), "User".to_string()]);

        let result = tracker.resolve_method_return_type(&map_type, "get");
        assert_eq!(result, Some("User".to_string()));
    }

    #[test]
    fn test_resolve_optional_get() {
        let tracker = GenericTypeTracker::new();
        let opt_type = GenericType::with_one_param("Optional", "User");

        let result = tracker.resolve_method_return_type(&opt_type, "orElse");
        assert_eq!(result, Some("User".to_string()));
    }

    #[test]
    fn test_resolve_stream_find_first() {
        let tracker = GenericTypeTracker::new();
        let stream_type = GenericType::with_one_param("Stream", "User");

        let result = tracker.resolve_method_return_type(&stream_type, "findFirst");
        assert_eq!(result, Some("Optional<User>".to_string()));
    }

    #[test]
    fn test_resolve_chain() {
        let tracker = GenericTypeTracker::new();
        let list_type = GenericType::with_one_param("List", "User");

        // users.stream().findFirst()
        let result = tracker.resolve_chain(&list_type, &["stream", "findFirst"]);
        assert!(result.is_some());
        let final_type = result.unwrap();
        assert_eq!(final_type.base_type, "Optional");
        assert_eq!(final_type.first_param(), Some("User"));
    }

    #[test]
    fn test_type_inference_engine() {
        let engine = TypeInferenceEngineImpl::default_instance();

        engine.track_variable(
            "users",
            "List<User>",
            "Service.findAll",
            TypeSource::Annotation,
        );

        let result = engine.resolve_method_call("users", "get", "Service.findAll");
        assert_eq!(result, Some("User".to_string()));
    }

    #[test]
    fn test_scope_lookup() {
        let mut tracker = GenericTypeTracker::new();

        // Track at parent scope
        tracker.track_declaration("config", "Config", "com.example", TypeSource::Annotation);

        // Should find it from child scope
        let result = tracker.get_variable_type("config", "com.example.Service.method");
        assert!(result.is_some());
        assert_eq!(result.unwrap().base_type, "Config");
    }

    #[test]
    fn test_clear_scope() {
        let mut tracker = GenericTypeTracker::new();

        tracker.track_declaration("x", "Int", "func1", TypeSource::Annotation);
        tracker.track_declaration("y", "String", "func2", TypeSource::Annotation);

        tracker.clear_scope("func1");

        assert!(tracker.get_variable_type("x", "func1").is_none());
        assert!(tracker.get_variable_type("y", "func2").is_some());
    }

    #[test]
    fn test_generic_type_is_collection() {
        assert!(GenericType::simple("List").is_collection());
        assert!(GenericType::simple("ArrayList").is_collection());
        assert!(!GenericType::simple("String").is_collection());
    }

    #[test]
    fn test_generic_type_is_map() {
        assert!(GenericType::simple("Map").is_map());
        assert!(GenericType::simple("HashMap").is_map());
        assert!(!GenericType::simple("List").is_map());
    }

    #[test]
    fn test_generic_type_is_optional() {
        assert!(GenericType::simple("Optional").is_optional());
        assert!(GenericType::simple("Option").is_optional());
        assert!(!GenericType::simple("List").is_optional());
    }
}
