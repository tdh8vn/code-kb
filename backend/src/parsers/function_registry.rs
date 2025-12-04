//! FunctionRegistryTrie - Optimized data structure for qualified name lookups.
//!
//! This module provides a trie-based data structure for efficient O(k) lookups
//! where k is the number of qualified name parts (e.g., "project.module.Class.method" = 4).
//!
//! # Architecture
//!
//! The registry uses three parallel data structures for different access patterns:
//! 1. **entries** (HashMap): O(1) exact lookups by qualified name
//! 2. **root** (Trie): O(k) prefix traversal for finding all entities under a path
//! 3. **simple_name_index** (HashMap): O(1) suffix lookups by simple name
//!
//! # Example
//!
//! ```rust,ignore
//! use code_graph_rag::parsers::FunctionRegistryTrie;
//!
//! let mut registry = FunctionRegistryTrie::new();
//!
//! // Insert entries
//! registry.insert("project.utils.format_data".to_string(), RegistryEntry::function(...));
//! registry.insert("project.utils.validate".to_string(), RegistryEntry::function(...));
//!
//! // Exact lookup - O(1)
//! if let Some(entry) = registry.get("project.utils.format_data") {
//!     println!("Found: {:?}", entry);
//! }
//!
//! // Suffix lookup - O(1) for index + O(n) for filtering
//! let matches = registry.find_by_suffix("format_data");
//! // Returns: ["project.utils.format_data"]
//!
//! // Prefix lookup - O(k) for traversal + O(n) for collection
//! let under_utils = registry.find_by_prefix("project.utils");
//! // Returns all entities under project.utils.*
//! ```

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

/// Entity type stored in the registry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EntityType {
    /// Top-level function
    Function,
    /// Class method
    Method,
    /// Class or interface
    Class,
    /// Constructor
    Constructor,
    /// Module
    Module,
    /// Enum type
    Enum,
    /// Interface (Java/TypeScript)
    Interface,
}

impl EntityType {
    /// Convert to string representation.
    pub fn as_str(&self) -> &'static str {
        match self {
            EntityType::Function => "Function",
            EntityType::Method => "Method",
            EntityType::Class => "Class",
            EntityType::Constructor => "Constructor",
            EntityType::Module => "Module",
            EntityType::Enum => "Enum",
            EntityType::Interface => "Interface",
        }
    }
}

/// Entry stored in the function registry.
#[derive(Debug, Clone)]
pub struct RegistryEntry {
    /// Fully qualified name (e.g., "project.module.Class.method")
    pub qualified_name: String,

    /// Type of entity
    pub entity_type: EntityType,

    /// File path where the entity is defined
    pub file_path: PathBuf,

    /// Line number of definition
    pub line_number: u32,

    /// Optional metadata (parameters, return type, etc.)
    pub metadata: Option<RegistryMetadata>,
}

/// Optional metadata for registry entries.
#[derive(Debug, Clone, Default)]
pub struct RegistryMetadata {
    /// Parameter names and types
    pub parameters: Vec<String>,

    /// Return type annotation
    pub return_type: Option<String>,

    /// Whether this is an async function
    pub is_async: bool,

    /// Whether this is a static method
    pub is_static: bool,

    /// Visibility modifier (public, private, etc.)
    pub visibility: Option<String>,
}

impl RegistryEntry {
    /// Create a new function entry.
    pub fn function(qualified_name: String, file_path: PathBuf, line_number: u32) -> Self {
        Self {
            qualified_name,
            entity_type: EntityType::Function,
            file_path,
            line_number,
            metadata: None,
        }
    }

    /// Create a new method entry.
    pub fn method(qualified_name: String, file_path: PathBuf, line_number: u32) -> Self {
        Self {
            qualified_name,
            entity_type: EntityType::Method,
            file_path,
            line_number,
            metadata: None,
        }
    }

    /// Create a new class entry.
    pub fn class(qualified_name: String, file_path: PathBuf, line_number: u32) -> Self {
        Self {
            qualified_name,
            entity_type: EntityType::Class,
            file_path,
            line_number,
            metadata: None,
        }
    }

    /// Create a new constructor entry.
    pub fn constructor(qualified_name: String, file_path: PathBuf, line_number: u32) -> Self {
        Self {
            qualified_name,
            entity_type: EntityType::Constructor,
            file_path,
            line_number,
            metadata: None,
        }
    }

    /// Create a new module entry.
    pub fn module(qualified_name: String, file_path: PathBuf, line_number: u32) -> Self {
        Self {
            qualified_name,
            entity_type: EntityType::Module,
            file_path,
            line_number,
            metadata: None,
        }
    }

    /// Add metadata to this entry.
    pub fn with_metadata(mut self, metadata: RegistryMetadata) -> Self {
        self.metadata = Some(metadata);
        self
    }

    /// Get the simple name (last part of qualified name).
    pub fn simple_name(&self) -> &str {
        self.qualified_name
            .rsplit('.')
            .next()
            .unwrap_or(&self.qualified_name)
    }
}

/// Trie node for hierarchical qualified name storage.
#[derive(Debug, Default)]
struct TrieNode {
    /// Child nodes keyed by path segment
    children: HashMap<String, TrieNode>,

    /// If this is a terminal node (represents a complete qualified name)
    is_terminal: bool,

    /// The complete qualified name (if terminal)
    qualified_name: Option<String>,

    /// Entity type (if terminal)
    entity_type: Option<EntityType>,
}

impl TrieNode {
    fn new() -> Self {
        Self::default()
    }
}

/// Trie-based function registry for efficient qualified name lookups.
///
/// This is the core data structure for the parser system, providing:
/// - O(1) exact lookups via HashMap
/// - O(k) prefix searches via Trie traversal
/// - O(1) suffix searches via simple name index
pub struct FunctionRegistryTrie {
    /// Flat map for O(1) exact lookups: qualified_name → entry
    entries: HashMap<String, RegistryEntry>,

    /// Trie root for prefix-based traversal
    root: TrieNode,

    /// Suffix index: simple_name → set of qualified_names
    /// Example: "format_data" → {"project.utils.format_data", "other.format_data"}
    simple_name_index: HashMap<String, HashSet<String>>,
}

impl FunctionRegistryTrie {
    /// Create a new empty registry.
    pub fn new() -> Self {
        Self {
            entries: HashMap::new(),
            root: TrieNode::new(),
            simple_name_index: HashMap::new(),
        }
    }

    /// Create a registry with pre-allocated capacity.
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            entries: HashMap::with_capacity(capacity),
            root: TrieNode::new(),
            simple_name_index: HashMap::with_capacity(capacity / 10), // Estimate fewer unique simple names
        }
    }

    /// Insert an entry into the registry.
    ///
    /// This updates all three data structures:
    /// 1. entries HashMap for exact lookup
    /// 2. Trie for prefix traversal
    /// 3. simple_name_index for suffix lookup
    pub fn insert(&mut self, qualified_name: String, entry: RegistryEntry) {
        let entity_type = entry.entity_type;

        // 1. Insert into entries map
        let simple_name = entry.simple_name().to_string();
        self.entries.insert(qualified_name.clone(), entry);

        // 2. Insert into trie
        let parts: Vec<&str> = qualified_name.split('.').collect();
        let mut current = &mut self.root;

        for part in &parts {
            current = current
                .children
                .entry((*part).to_string())
                .or_insert_with(TrieNode::new);
        }

        current.is_terminal = true;
        current.qualified_name = Some(qualified_name.clone());
        current.entity_type = Some(entity_type);

        // 3. Insert into simple name index
        self.simple_name_index
            .entry(simple_name)
            .or_default()
            .insert(qualified_name);
    }

    /// Get an entry by exact qualified name. O(1)
    pub fn get(&self, qualified_name: &str) -> Option<&RegistryEntry> {
        self.entries.get(qualified_name)
    }

    /// Get a mutable entry by exact qualified name. O(1)
    pub fn get_mut(&mut self, qualified_name: &str) -> Option<&mut RegistryEntry> {
        self.entries.get_mut(qualified_name)
    }

    /// Check if a qualified name exists in the registry. O(1)
    pub fn contains(&self, qualified_name: &str) -> bool {
        self.entries.contains_key(qualified_name)
    }

    /// Remove an entry from the registry.
    ///
    /// Cleans up all three data structures to prevent memory leaks.
    pub fn remove(&mut self, qualified_name: &str) -> Option<RegistryEntry> {
        // 1. Remove from entries
        let entry = self.entries.remove(qualified_name)?;

        // 2. Remove from simple name index
        let simple_name = entry.simple_name();
        if let Some(qn_set) = self.simple_name_index.get_mut(simple_name) {
            qn_set.remove(qualified_name);
            if qn_set.is_empty() {
                self.simple_name_index.remove(simple_name);
            }
        }

        // 3. Clean up trie structure
        let parts: Vec<&str> = qualified_name.split('.').collect();
        Self::cleanup_trie_path_static(&parts, &mut self.root);

        Some(entry)
    }

    /// Remove all entries with a given prefix.
    ///
    /// Useful when a file is deleted or modified - removes all entities from that module.
    pub fn remove_by_prefix(&mut self, prefix: &str) -> Vec<RegistryEntry> {
        // First, find all qualified names with this prefix
        let qns_to_remove: Vec<String> = self
            .entries
            .keys()
            .filter(|qn| qn.starts_with(prefix) && (qn.len() == prefix.len() || qn.as_bytes().get(prefix.len()) == Some(&b'.')))
            .cloned()
            .collect();

        // Remove each one
        qns_to_remove
            .into_iter()
            .filter_map(|qn| self.remove(&qn))
            .collect()
    }

    /// Find all qualified names ending with a given simple name. O(1) + O(n)
    ///
    /// # Example
    /// ```rust,ignore
    /// let matches = registry.find_by_suffix("format_data");
    /// // Returns: ["project.utils.format_data", "other.format_data"]
    /// ```
    pub fn find_by_suffix(&self, simple_name: &str) -> Vec<String> {
        self.simple_name_index
            .get(simple_name)
            .map(|set| set.iter().cloned().collect())
            .unwrap_or_default()
    }

    /// Find all entries with qualified names starting with a given prefix. O(k + n)
    ///
    /// # Example
    /// ```rust,ignore
    /// let entries = registry.find_by_prefix("project.utils");
    /// // Returns all entries under project.utils.*
    /// ```
    pub fn find_by_prefix(&self, prefix: &str) -> Vec<(String, EntityType)> {
        let parts: Vec<&str> = prefix.split('.').collect();

        // Navigate to prefix node in trie
        let mut current = &self.root;
        for part in &parts {
            match current.children.get(*part) {
                Some(child) => current = child,
                None => return Vec::new(), // Prefix not found
            }
        }

        // DFS to collect all entries under this prefix
        let mut results = Vec::new();
        self.collect_entries(current, &mut results);
        results
    }

    /// Find entries with both prefix and suffix match. O(k + n)
    ///
    /// # Example
    /// ```rust,ignore
    /// let matches = registry.find_with_prefix_and_suffix("project.utils", "validate");
    /// // Returns qualified names like "project.utils.validators.validate"
    /// ```
    pub fn find_with_prefix_and_suffix(&self, prefix: &str, suffix: &str) -> Vec<String> {
        let parts: Vec<&str> = prefix.split('.').collect();

        // Navigate to prefix node
        let mut current = &self.root;
        for part in &parts {
            match current.children.get(*part) {
                Some(child) => current = child,
                None => return Vec::new(),
            }
        }

        // DFS to find matching entries
        let mut results = Vec::new();
        self.collect_entries_with_suffix(current, suffix, &mut results);
        results
    }

    /// Get all qualified names in the registry.
    pub fn all_names(&self) -> Vec<String> {
        self.entries.keys().cloned().collect()
    }

    /// Get all entries in the registry.
    pub fn all_entries(&self) -> impl Iterator<Item = (&String, &RegistryEntry)> {
        self.entries.iter()
    }

    /// Get the number of entries in the registry.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Check if the registry is empty.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Get the number of unique simple names.
    pub fn simple_name_count(&self) -> usize {
        self.simple_name_index.len()
    }

    /// Estimate memory usage in bytes.
    pub fn memory_usage_estimate(&self) -> usize {
        // Rough estimate: each entry uses ~200 bytes on average
        // (qualified name + file path + trie nodes + index entries)
        self.entries.len() * 200
            + self.simple_name_index.len() * 64
    }

    /// Clear all entries from the registry.
    pub fn clear(&mut self) {
        self.entries.clear();
        self.root = TrieNode::new();
        self.simple_name_index.clear();
    }

    // ========================================================================
    // Private helper methods
    // ========================================================================

    /// Recursively clean up empty trie nodes after removal.
    ///
    /// This is a static method to avoid borrow checker issues with self.
    fn cleanup_trie_path_static(parts: &[&str], node: &mut TrieNode) -> bool {
        if parts.is_empty() {
            // At the target node - clear terminal markers
            node.is_terminal = false;
            node.qualified_name = None;
            node.entity_type = None;
            // Node is empty if it has no children
            return node.children.is_empty();
        }

        let part = parts[0];
        if let Some(child) = node.children.get_mut(part) {
            let child_empty = Self::cleanup_trie_path_static(&parts[1..], child);
            if child_empty {
                node.children.remove(part);
            }
        }

        // Node can be removed if it's not terminal and has no children
        !node.is_terminal && node.children.is_empty()
    }

    /// DFS to collect all entries under a node.
    fn collect_entries(&self, node: &TrieNode, results: &mut Vec<(String, EntityType)>) {
        if node.is_terminal {
            if let (Some(qn), Some(et)) = (&node.qualified_name, &node.entity_type) {
                results.push((qn.clone(), *et));
            }
        }

        for child in node.children.values() {
            self.collect_entries(child, results);
        }
    }

    /// DFS to collect entries matching a suffix.
    fn collect_entries_with_suffix(&self, node: &TrieNode, suffix: &str, results: &mut Vec<String>) {
        if node.is_terminal {
            if let Some(qn) = &node.qualified_name {
                if qn.ends_with(&format!(".{}", suffix)) || qn == suffix {
                    results.push(qn.clone());
                }
            }
        }

        for child in node.children.values() {
            self.collect_entries_with_suffix(child, suffix, results);
        }
    }
}

impl Default for FunctionRegistryTrie {
    fn default() -> Self {
        Self::new()
    }
}

// ============================================================================
// Compatibility layer with existing FunctionRegistry
// ============================================================================

impl FunctionRegistryTrie {
    /// Register a function (compatibility with old FunctionRegistry API).
    pub fn register(&mut self, qualified_name: String, file_path: PathBuf) {
        let entry = RegistryEntry::function(qualified_name.clone(), file_path, 0);
        self.insert(qualified_name, entry);
    }

    /// Lookup by qualified name (compatibility with old FunctionRegistry API).
    pub fn lookup(&self, qualified_name: &str) -> Option<&PathBuf> {
        self.entries.get(qualified_name).map(|e| &e.file_path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_insert_and_get() {
        let mut registry = FunctionRegistryTrie::new();

        let entry = RegistryEntry::function(
            "project.utils.format_data".to_string(),
            PathBuf::from("/src/utils.py"),
            10,
        );

        registry.insert("project.utils.format_data".to_string(), entry);

        assert!(registry.contains("project.utils.format_data"));
        assert!(!registry.contains("project.utils.other"));

        let retrieved = registry.get("project.utils.format_data").unwrap();
        assert_eq!(retrieved.entity_type, EntityType::Function);
        assert_eq!(retrieved.line_number, 10);
    }

    #[test]
    fn test_find_by_suffix() {
        let mut registry = FunctionRegistryTrie::new();

        registry.insert(
            "project.utils.format_data".to_string(),
            RegistryEntry::function("project.utils.format_data".to_string(), PathBuf::from("/a.py"), 1),
        );
        registry.insert(
            "other.helpers.format_data".to_string(),
            RegistryEntry::function("other.helpers.format_data".to_string(), PathBuf::from("/b.py"), 1),
        );
        registry.insert(
            "project.utils.validate".to_string(),
            RegistryEntry::function("project.utils.validate".to_string(), PathBuf::from("/c.py"), 1),
        );

        let matches = registry.find_by_suffix("format_data");
        assert_eq!(matches.len(), 2);
        assert!(matches.contains(&"project.utils.format_data".to_string()));
        assert!(matches.contains(&"other.helpers.format_data".to_string()));

        let validate_matches = registry.find_by_suffix("validate");
        assert_eq!(validate_matches.len(), 1);
    }

    #[test]
    fn test_find_by_prefix() {
        let mut registry = FunctionRegistryTrie::new();

        registry.insert(
            "project.utils.format_data".to_string(),
            RegistryEntry::function("project.utils.format_data".to_string(), PathBuf::from("/a.py"), 1),
        );
        registry.insert(
            "project.utils.validate".to_string(),
            RegistryEntry::function("project.utils.validate".to_string(), PathBuf::from("/b.py"), 1),
        );
        registry.insert(
            "project.services.api".to_string(),
            RegistryEntry::function("project.services.api".to_string(), PathBuf::from("/c.py"), 1),
        );

        let utils_entries = registry.find_by_prefix("project.utils");
        assert_eq!(utils_entries.len(), 2);

        let project_entries = registry.find_by_prefix("project");
        assert_eq!(project_entries.len(), 3);

        let nonexistent = registry.find_by_prefix("other");
        assert!(nonexistent.is_empty());
    }

    #[test]
    fn test_remove() {
        let mut registry = FunctionRegistryTrie::new();

        registry.insert(
            "project.utils.format_data".to_string(),
            RegistryEntry::function("project.utils.format_data".to_string(), PathBuf::from("/a.py"), 1),
        );
        registry.insert(
            "project.utils.validate".to_string(),
            RegistryEntry::function("project.utils.validate".to_string(), PathBuf::from("/b.py"), 1),
        );

        assert_eq!(registry.len(), 2);

        let removed = registry.remove("project.utils.format_data");
        assert!(removed.is_some());
        assert_eq!(registry.len(), 1);
        assert!(!registry.contains("project.utils.format_data"));
        assert!(registry.contains("project.utils.validate"));

        // Suffix index should be updated
        let format_matches = registry.find_by_suffix("format_data");
        assert!(format_matches.is_empty());
    }

    #[test]
    fn test_remove_by_prefix() {
        let mut registry = FunctionRegistryTrie::new();

        registry.insert(
            "project.utils.format_data".to_string(),
            RegistryEntry::function("project.utils.format_data".to_string(), PathBuf::from("/a.py"), 1),
        );
        registry.insert(
            "project.utils.validate".to_string(),
            RegistryEntry::function("project.utils.validate".to_string(), PathBuf::from("/b.py"), 1),
        );
        registry.insert(
            "project.services.api".to_string(),
            RegistryEntry::function("project.services.api".to_string(), PathBuf::from("/c.py"), 1),
        );

        let removed = registry.remove_by_prefix("project.utils");
        assert_eq!(removed.len(), 2);
        assert_eq!(registry.len(), 1);
        assert!(registry.contains("project.services.api"));
        assert!(!registry.contains("project.utils.format_data"));
    }

    #[test]
    fn test_find_with_prefix_and_suffix() {
        let mut registry = FunctionRegistryTrie::new();

        registry.insert(
            "project.utils.validators.validate_email".to_string(),
            RegistryEntry::function("project.utils.validators.validate_email".to_string(), PathBuf::from("/a.py"), 1),
        );
        registry.insert(
            "project.utils.validators.validate_phone".to_string(),
            RegistryEntry::function("project.utils.validators.validate_phone".to_string(), PathBuf::from("/b.py"), 1),
        );
        registry.insert(
            "project.services.validate_email".to_string(),
            RegistryEntry::function("project.services.validate_email".to_string(), PathBuf::from("/c.py"), 1),
        );

        let matches = registry.find_with_prefix_and_suffix("project.utils", "validate_email");
        assert_eq!(matches.len(), 1);
        assert_eq!(matches[0], "project.utils.validators.validate_email");
    }

    #[test]
    fn test_trie_cleanup_on_remove() {
        let mut registry = FunctionRegistryTrie::new();

        // Add a deep entry
        registry.insert(
            "a.b.c.d.e".to_string(),
            RegistryEntry::function("a.b.c.d.e".to_string(), PathBuf::from("/a.py"), 1),
        );

        // Remove it
        registry.remove("a.b.c.d.e");

        // Trie should be cleaned up - adding a sibling path should work
        registry.insert(
            "a.b.f".to_string(),
            RegistryEntry::function("a.b.f".to_string(), PathBuf::from("/b.py"), 1),
        );

        assert!(registry.contains("a.b.f"));
        assert!(!registry.contains("a.b.c.d.e"));
    }

    #[test]
    fn test_compatibility_api() {
        let mut registry = FunctionRegistryTrie::new();

        // Old API
        registry.register("project.func".to_string(), PathBuf::from("/a.py"));

        let path = registry.lookup("project.func");
        assert!(path.is_some());
        assert_eq!(path.unwrap(), &PathBuf::from("/a.py"));
    }

    #[test]
    fn test_memory_usage_estimate() {
        let mut registry = FunctionRegistryTrie::new();

        for i in 0..100 {
            registry.insert(
                format!("project.module{}.func{}", i / 10, i),
                RegistryEntry::function(
                    format!("project.module{}.func{}", i / 10, i),
                    PathBuf::from(format!("/file{}.py", i)),
                    i as u32,
                ),
            );
        }

        let estimate = registry.memory_usage_estimate();
        assert!(estimate > 0);
        // Should be roughly 100 * 200 = 20000 bytes + index overhead
        assert!(estimate > 15000);
    }

    #[test]
    fn test_entity_types() {
        let mut registry = FunctionRegistryTrie::new();

        registry.insert(
            "project.MyClass".to_string(),
            RegistryEntry::class("project.MyClass".to_string(), PathBuf::from("/a.py"), 1),
        );
        registry.insert(
            "project.MyClass.method".to_string(),
            RegistryEntry::method("project.MyClass.method".to_string(), PathBuf::from("/a.py"), 5),
        );
        registry.insert(
            "project.MyClass.__init__".to_string(),
            RegistryEntry::constructor("project.MyClass.__init__".to_string(), PathBuf::from("/a.py"), 2),
        );

        let class_entry = registry.get("project.MyClass").unwrap();
        assert_eq!(class_entry.entity_type, EntityType::Class);

        let method_entry = registry.get("project.MyClass.method").unwrap();
        assert_eq!(method_entry.entity_type, EntityType::Method);

        let constructor_entry = registry.get("project.MyClass.__init__").unwrap();
        assert_eq!(constructor_entry.entity_type, EntityType::Constructor);
    }
}
