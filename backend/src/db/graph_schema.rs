/// FalkorDB Graph Schema Definitions
///
/// This module defines the node types, relationships, and properties
/// for the code graph database schema.
use serde::{Deserialize, Serialize};

// ============================================================================
// NODE TYPES (Labels)
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum NodeType {
    // Structural Nodes
    Project,
    Package,
    Folder,
    File,
    Module,

    // Code Entity Nodes
    Class,
    Interface,
    Enum,
    Type,
    Function,
    Method,
    Constructor,

    // Special Nodes
    ModuleInterface,
    ModuleImplementation,
    ExternalPackage,
}

impl NodeType {
    pub fn as_str(&self) -> &str {
        match self {
            NodeType::Project => "Project",
            NodeType::Package => "Package",
            NodeType::Folder => "Folder",
            NodeType::File => "File",
            NodeType::Module => "Module",
            NodeType::Class => "Class",
            NodeType::Interface => "Interface",
            NodeType::Enum => "Enum",
            NodeType::Type => "Type",
            NodeType::Function => "Function",
            NodeType::Method => "Method",
            NodeType::Constructor => "Constructor",
            NodeType::ModuleInterface => "ModuleInterface",
            NodeType::ModuleImplementation => "ModuleImplementation",
            NodeType::ExternalPackage => "ExternalPackage",
        }
    }

    pub fn is_code_entity(&self) -> bool {
        matches!(
            self,
            NodeType::Class
                | NodeType::Interface
                | NodeType::Enum
                | NodeType::Type
                | NodeType::Function
                | NodeType::Method
                | NodeType::Constructor
        )
    }

    pub fn is_callable(&self) -> bool {
        matches!(
            self,
            NodeType::Function | NodeType::Method | NodeType::Constructor
        )
    }
}

// ============================================================================
// RELATIONSHIP TYPES
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum RelationshipType {
    // Structural
    ContainsPackage,
    ContainsFolder,
    ContainsFile,
    ContainsModule,

    // Definition
    Defines,
    DefinesMethod,

    // Inheritance
    Inherits,
    Implements,

    // Override
    Overrides,

    // Call
    Calls,

    // Import
    Imports,

    // Export
    Exports,

    // Dependency
    DependsOnExternal,

    // Type Dependencies
    UsesType,      // Function/Method uses a type in parameters or return type
    DependsOn,     // Class depends on a type (field types)
}

impl RelationshipType {
    pub fn as_str(&self) -> &str {
        match self {
            RelationshipType::ContainsPackage => "CONTAINS_PACKAGE",
            RelationshipType::ContainsFolder => "CONTAINS_FOLDER",
            RelationshipType::ContainsFile => "CONTAINS_FILE",
            RelationshipType::ContainsModule => "CONTAINS_MODULE",
            RelationshipType::Defines => "DEFINES",
            RelationshipType::DefinesMethod => "DEFINES_METHOD",
            RelationshipType::Inherits => "INHERITS",
            RelationshipType::Implements => "IMPLEMENTS",
            RelationshipType::Overrides => "OVERRIDES",
            RelationshipType::Calls => "CALLS",
            RelationshipType::Imports => "IMPORTS",
            RelationshipType::Exports => "EXPORTS",
            RelationshipType::DependsOnExternal => "DEPENDS_ON_EXTERNAL",
            RelationshipType::UsesType => "USES_TYPE",
            RelationshipType::DependsOn => "DEPENDS_ON",
        }
    }
}

// ============================================================================
// NODE PROPERTIES
// ============================================================================

/// Core properties that all nodes must have
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CoreNodeProperties {
    pub tenant_id: String,
    pub qualified_name: String,
    pub name: String,
    pub indexed_at: i64,
    pub modified_at: i64,
    pub metadata: Option<String>, // JSON blob
}

/// Location properties for code entities
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LocationProperties {
    pub file_path: String,
    pub start_line: i32,
    pub end_line: i32,
    pub start_byte: i32,
    pub end_byte: i32,
    pub language: String,
}

/// Signature properties for functions/methods
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SignatureProperties {
    pub signature: Option<String>,
    pub parameters_json: Option<String>, // JSON array
    pub return_type: Option<String>,
    pub modifiers: Option<Vec<String>>,
    pub decorators: Option<Vec<String>>,
    pub docstring: Option<String>,
    pub lines_of_code: Option<i32>,
    pub complexity: Option<i32>,
}

/// Class-specific properties
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClassProperties {
    pub is_abstract: Option<bool>,
    pub is_interface: Option<bool>,
    pub is_enum: Option<bool>,
    pub parent_classes: Option<Vec<String>>,
    pub implemented_interfaces: Option<Vec<String>>,
}

/// Module-specific properties
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModuleProperties {
    pub module_type: Option<String>,
    pub exports: Option<Vec<String>>,
    pub is_entry_point: Option<bool>,
}

// ============================================================================
// RELATIONSHIP PROPERTIES
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DefinesMethodProperties {
    pub access: Option<String>, // "public"|"private"|"protected"
    pub definition_order: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InheritsProperties {
    pub inheritance_type: Option<String>, // "class"|"interface"|"trait"|"protocol"
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CallsProperties {
    pub confidence: Option<f32>,        // 0.0 - 1.0
    pub resolution_method: Option<String>, // "import"|"type_inference"|"heuristic"
    pub line_number: Option<i32>,
    pub call_count: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportsProperties {
    pub import_type: Option<String>, // "named"|"default"|"wildcard"|"qualified"
    pub alias: Option<String>,
    pub imported_names: Option<Vec<String>>,
}

// ============================================================================
// GRAPH UTILITIES
// ============================================================================

/// Generate graph name for a project (multi-tenant isolation)
pub fn get_graph_name(project_id: &str) -> String {
    format!("project_{}", project_id)
}

/// Create index for a specific node type
pub fn create_node_index_query(node_type: &NodeType, property: &str) -> String {
    format!(
        "CREATE INDEX FOR (n:{}) ON (n.{})",
        node_type.as_str(),
        property
    )
}

/// Create vector index for embeddings
pub fn create_vector_index_query(
    index_name: &str,
    node_type: &NodeType,
    dimension: usize,
    similarity_function: &str,
) -> String {
    format!(
        "CALL db.idx.vector.createNodeIndex('{}', '{}', 'embedding', {}, '{}')",
        index_name,
        node_type.as_str(),
        dimension,
        similarity_function
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_node_type_as_str() {
        assert_eq!(NodeType::Function.as_str(), "Function");
        assert_eq!(NodeType::Class.as_str(), "Class");
    }

    #[test]
    fn test_is_code_entity() {
        assert!(NodeType::Function.is_code_entity());
        assert!(NodeType::Class.is_code_entity());
        assert!(!NodeType::Package.is_code_entity());
    }

    #[test]
    fn test_is_callable() {
        assert!(NodeType::Function.is_callable());
        assert!(NodeType::Method.is_callable());
        assert!(!NodeType::Class.is_callable());
    }

    #[test]
    fn test_relationship_type_as_str() {
        assert_eq!(RelationshipType::Calls.as_str(), "CALLS");
        assert_eq!(RelationshipType::Defines.as_str(), "DEFINES");
    }

    #[test]
    fn test_graph_name() {
        let project_id = "123e4567-e89b-12d3-a456-426614174000";
        assert_eq!(
            get_graph_name(project_id),
            "project_123e4567-e89b-12d3-a456-426614174000"
        );
    }

    #[test]
    fn test_create_vector_index_query() {
        let query = create_vector_index_query("func_embeddings", &NodeType::Function, 768, "cosine");
        assert!(query.contains("func_embeddings"));
        assert!(query.contains("Function"));
        assert!(query.contains("768"));
    }
}
