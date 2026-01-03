//! Query helper functions for Schema V2 migration
//!
//! These helpers generate Cypher query fragments using the definition_type property pattern
//! instead of individual node labels. This consolidates 18+ node types into a unified
//! DefinitionNode label with definition_type discrimination.
//!
//! ## Migration Pattern
//!
//! **Before (Schema V1):**
//! ```cypher
//! MATCH (n:Class) WHERE n.name = 'Foo' RETURN n
//! ```
//!
//! **After (Schema V2):**
//! ```cypher
//! MATCH (n:DefinitionNode {definition_type: 'Class'}) WHERE n.name = 'Foo' RETURN n
//! ```

/// All definition types that represent callable entities
pub const CALLABLE_TYPES: &[&str] = &[
    "Method",
    "Function",
    "AsyncMethod",
    "AsyncFunction",
    "Constructor",
    "Lambda",
];

/// All definition types that represent class-like entities
pub const CLASS_LIKE_TYPES: &[&str] = &[
    "Class",
    "Interface",
    "Trait",
    "Struct",
    "Enum",
    "AbstractClass",
];

/// All definition types that represent type definitions
pub const TYPE_DEFINITION_TYPES: &[&str] = &[
    "Class",
    "Interface",
    "Trait",
    "Struct",
    "Enum",
    "AbstractClass",
    "TypeAlias",
];

/// Match a definition node by type
///
/// # Example
/// ```
/// use crate::db::query_helpers::match_definition;
/// let query = match_definition("Class");
/// // Returns: "MATCH (n:DefinitionNode {definition_type: 'Class'})"
/// ```
pub fn match_definition(def_type: &str) -> String {
    format!(
        "MATCH (n:DefinitionNode {{definition_type: '{}'}})",
        def_type
    )
}

/// Match a definition node with a custom alias
///
/// # Example
/// ```
/// use crate::db::query_helpers::match_definition_alias;
/// let query = match_definition_alias("c", "Class");
/// // Returns: "MATCH (c:DefinitionNode {definition_type: 'Class'})"
/// ```
pub fn match_definition_alias(alias: &str, def_type: &str) -> String {
    format!(
        "MATCH ({}:DefinitionNode {{definition_type: '{}'}})",
        alias, def_type
    )
}

/// Generate a WHERE clause condition for definition type
///
/// # Example
/// ```
/// use crate::db::query_helpers::where_definition_type;
/// let condition = where_definition_type("n", "Method");
/// // Returns: "n.definition_type = 'Method'"
/// ```
pub fn where_definition_type(alias: &str, def_type: &str) -> String {
    format!("{}.definition_type = '{}'", alias, def_type)
}

/// Match a definition node and filter by multiple types
///
/// # Example
/// ```
/// use crate::db::query_helpers::match_definition_types;
/// let query = match_definition_types("n", &["Function", "Method"]);
/// // Returns: "MATCH (n:DefinitionNode) WHERE n.definition_type IN ['Function', 'Method']"
/// ```
pub fn match_definition_types(alias: &str, def_types: &[&str]) -> String {
    let types = def_types
        .iter()
        .map(|t| format!("'{}'", t))
        .collect::<Vec<_>>()
        .join(", ");
    format!(
        "MATCH ({}:DefinitionNode) WHERE {}.definition_type IN [{}]",
        alias, alias, types
    )
}

/// Generate an IN condition for multiple definition types
///
/// # Example
/// ```
/// use crate::db::query_helpers::in_definition_types;
/// let condition = in_definition_types("m", &["Method", "Function"]);
/// // Returns: "m.definition_type IN ['Method', 'Function']"
/// ```
pub fn in_definition_types(alias: &str, def_types: &[&str]) -> String {
    let types = def_types
        .iter()
        .map(|t| format!("'{}'", t))
        .collect::<Vec<_>>()
        .join(", ");
    format!("{}.definition_type IN [{}]", alias, types)
}

/// Check if a node is a callable type (Method, Function, AsyncMethod, AsyncFunction, Constructor, Lambda)
///
/// # Example
/// ```
/// use crate::db::query_helpers::is_callable_condition;
/// let condition = is_callable_condition("n");
/// // Returns: "n.definition_type IN ['Method', 'Function', 'AsyncMethod', 'AsyncFunction', 'Constructor', 'Lambda']"
/// ```
pub fn is_callable_condition(alias: &str) -> String {
    in_definition_types(alias, CALLABLE_TYPES)
}

/// Check if a node is a class-like type (Class, Interface, Trait, Struct, Enum, AbstractClass)
///
/// # Example
/// ```
/// use crate::db::query_helpers::is_class_like_condition;
/// let condition = is_class_like_condition("c");
/// // Returns: "c.definition_type IN ['Class', 'Interface', 'Trait', 'Struct', 'Enum', 'AbstractClass']"
/// ```
pub fn is_class_like_condition(alias: &str) -> String {
    in_definition_types(alias, CLASS_LIKE_TYPES)
}

/// Match callable definition nodes
///
/// # Example
/// ```
/// use crate::db::query_helpers::match_callable;
/// let query = match_callable("m");
/// // Returns: "MATCH (m:DefinitionNode) WHERE m.definition_type IN ['Method', 'Function', ...]"
/// ```
pub fn match_callable(alias: &str) -> String {
    match_definition_types(alias, CALLABLE_TYPES)
}

/// Match class-like definition nodes
///
/// # Example
/// ```
/// use crate::db::query_helpers::match_class_like;
/// let query = match_class_like("c");
/// // Returns: "MATCH (c:DefinitionNode) WHERE c.definition_type IN ['Class', 'Interface', ...]"
/// ```
pub fn match_class_like(alias: &str) -> String {
    match_definition_types(alias, CLASS_LIKE_TYPES)
}

/// Generate a node pattern for use in relationships
///
/// # Example
/// ```
/// use crate::db::query_helpers::node_pattern;
/// let pattern = node_pattern("m", "Method");
/// // Returns: "(m:DefinitionNode {definition_type: 'Method'})"
/// ```
pub fn node_pattern(alias: &str, def_type: &str) -> String {
    format!("({}:DefinitionNode {{definition_type: '{}'}})", alias, def_type)
}

/// Generate a node pattern for callable types
///
/// # Example
/// ```
/// use crate::db::query_helpers::callable_node_pattern;
/// let pattern = callable_node_pattern("m");
/// // Returns: "(m:DefinitionNode)"
/// // Note: Use with is_callable_condition in WHERE clause
/// ```
pub fn callable_node_pattern(alias: &str) -> String {
    format!("({}:DefinitionNode)", alias)
}

/// Build a relationship pattern between two definition nodes
///
/// # Example
/// ```
/// use crate::db::query_helpers::relationship_pattern;
/// let pattern = relationship_pattern("c", "Class", "DEFINES_METHOD", "m", "Method");
/// // Returns: "(c:DefinitionNode {definition_type: 'Class'})-[:DEFINES_METHOD]->(m:DefinitionNode {definition_type: 'Method'})"
/// ```
pub fn relationship_pattern(
    from_alias: &str,
    from_type: &str,
    rel_type: &str,
    to_alias: &str,
    to_type: &str,
) -> String {
    format!(
        "{}-[:{}]->{}",
        node_pattern(from_alias, from_type),
        rel_type,
        node_pattern(to_alias, to_type)
    )
}

/// Match a relationship between two definition nodes
///
/// # Example
/// ```
/// use crate::db::query_helpers::match_relationship;
/// let query = match_relationship("c", "Class", "DEFINES_METHOD", "m", "Method");
/// // Returns: "MATCH (c:DefinitionNode {definition_type: 'Class'})-[:DEFINES_METHOD]->(m:DefinitionNode {definition_type: 'Method'})"
/// ```
pub fn match_relationship(
    from_alias: &str,
    from_type: &str,
    rel_type: &str,
    to_alias: &str,
    to_type: &str,
) -> String {
    format!(
        "MATCH {}",
        relationship_pattern(from_alias, from_type, rel_type, to_alias, to_type)
    )
}

/// Match any DefinitionNode without type restriction
///
/// # Example
/// ```
/// use crate::db::query_helpers::match_any_definition;
/// let query = match_any_definition("n");
/// // Returns: "MATCH (n:DefinitionNode)"
/// ```
pub fn match_any_definition(alias: &str) -> String {
    format!("MATCH ({}:DefinitionNode)", alias)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_match_definition() {
        assert_eq!(
            match_definition("Class"),
            "MATCH (n:DefinitionNode {definition_type: 'Class'})"
        );
    }

    #[test]
    fn test_match_definition_alias() {
        assert_eq!(
            match_definition_alias("c", "Class"),
            "MATCH (c:DefinitionNode {definition_type: 'Class'})"
        );
    }

    #[test]
    fn test_where_definition_type() {
        assert_eq!(
            where_definition_type("n", "Method"),
            "n.definition_type = 'Method'"
        );
    }

    #[test]
    fn test_match_definition_types() {
        let result = match_definition_types("n", &["Function", "Method"]);
        assert_eq!(
            result,
            "MATCH (n:DefinitionNode) WHERE n.definition_type IN ['Function', 'Method']"
        );
    }

    #[test]
    fn test_in_definition_types() {
        let result = in_definition_types("m", &["Method", "Function"]);
        assert_eq!(result, "m.definition_type IN ['Method', 'Function']");
    }

    #[test]
    fn test_is_callable_condition() {
        let result = is_callable_condition("n");
        assert!(result.contains("'Method'"));
        assert!(result.contains("'Function'"));
        assert!(result.contains("'Lambda'"));
    }

    #[test]
    fn test_node_pattern() {
        assert_eq!(
            node_pattern("m", "Method"),
            "(m:DefinitionNode {definition_type: 'Method'})"
        );
    }

    #[test]
    fn test_relationship_pattern() {
        let result = relationship_pattern("c", "Class", "DEFINES_METHOD", "m", "Method");
        assert_eq!(
            result,
            "(c:DefinitionNode {definition_type: 'Class'})-[:DEFINES_METHOD]->(m:DefinitionNode {definition_type: 'Method'})"
        );
    }

    #[test]
    fn test_match_relationship() {
        let result = match_relationship("c", "Class", "DEFINES_METHOD", "m", "Method");
        assert_eq!(
            result,
            "MATCH (c:DefinitionNode {definition_type: 'Class'})-[:DEFINES_METHOD]->(m:DefinitionNode {definition_type: 'Method'})"
        );
    }

    #[test]
    fn test_match_any_definition() {
        assert_eq!(match_any_definition("n"), "MATCH (n:DefinitionNode)");
    }
}
