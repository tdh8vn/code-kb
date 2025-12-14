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

    // Business Context Nodes
    Feature,

    // Dynamic Nodes (P9-025)
    // User-defined node types for non-indexed files (HTML, JSP, config, etc.)
    DynamicNode,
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
            NodeType::Feature => "Feature",
            NodeType::DynamicNode => "DynamicNode",
        }
    }

    /// Check if this is a dynamic node type (P9-025)
    pub fn is_dynamic(&self) -> bool {
        matches!(self, NodeType::DynamicNode)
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
    UsesType,      // Function/Method uses a type in parameters
    ReturnsType,   // Function/Method returns a type (return type -> Class)
    DependsOn,     // Class depends on a type (field types)

    // Business Context (Feature clustering)
    BelongsToFeature, // Class/Method/Module -> Feature
    HasFeature,       // Project -> Feature

    // Dynamic Node Relationships (P9-025)
    References,       // DynamicNode -> Class/Function (from edge rules)
    DefinedIn,        // DynamicNode -> File (source file)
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
            RelationshipType::ReturnsType => "RETURNS_TYPE",
            RelationshipType::DependsOn => "DEPENDS_ON",
            RelationshipType::BelongsToFeature => "BELONGS_TO_FEATURE",
            RelationshipType::HasFeature => "HAS_FEATURE",
            RelationshipType::References => "REFERENCES",
            RelationshipType::DefinedIn => "DEFINED_IN",
        }
    }

    /// Check if this relationship type is for dynamic nodes
    pub fn is_dynamic_node_relationship(&self) -> bool {
        matches!(self, RelationshipType::References | RelationshipType::DefinedIn)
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
// CUSTOM ENRICHMENT PROPERTIES (P5-034)
// ============================================================================

/// Custom enrichment data from templates
///
/// These properties store enrichment data generated from custom templates,
/// allowing flexible enrichment beyond the standard schema.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CustomEnrichmentProperties {
    /// JSON blob containing all custom field values
    /// Structure follows the active enrichment template for the entity type
    pub custom_enrichment_data: Option<String>,

    /// Flattened text representation for embedding generation (P5-035)
    /// Contains concatenated string values from custom fields,
    /// suitable for vector embedding input
    pub custom_enrichment_text: Option<String>,

    /// Template ID used for this enrichment
    pub enrichment_template_id: Option<String>,

    /// Template version at time of enrichment
    pub enrichment_template_version: Option<String>,

    /// Timestamp when custom enrichment was performed
    pub custom_enriched_at: Option<i64>,
}

impl CustomEnrichmentProperties {
    /// Create new empty custom enrichment properties
    pub fn new() -> Self {
        Self::default()
    }

    /// Create from JSON data and template info
    pub fn from_enrichment(
        data: serde_json::Value,
        template_id: &str,
        template_version: &str,
    ) -> Self {
        let text = Self::extract_text_from_json(&data);
        Self {
            custom_enrichment_data: Some(serde_json::to_string(&data).unwrap_or_default()),
            custom_enrichment_text: Some(text),
            enrichment_template_id: Some(template_id.to_string()),
            enrichment_template_version: Some(template_version.to_string()),
            custom_enriched_at: Some(chrono::Utc::now().timestamp()),
        }
    }

    /// Extract text from JSON for embedding (P5-035)
    /// Recursively extracts all string values from the JSON structure
    pub fn extract_text_from_json(value: &serde_json::Value) -> String {
        let mut texts = Vec::new();
        Self::extract_strings_recursive(value, &mut texts);
        texts.join(" | ")
    }

    /// Recursively extract strings from JSON
    fn extract_strings_recursive(value: &serde_json::Value, texts: &mut Vec<String>) {
        match value {
            serde_json::Value::String(s) => {
                if !s.trim().is_empty() {
                    texts.push(s.clone());
                }
            }
            serde_json::Value::Array(arr) => {
                for item in arr {
                    Self::extract_strings_recursive(item, texts);
                }
            }
            serde_json::Value::Object(obj) => {
                for (key, val) in obj {
                    // Add field name for context
                    if let serde_json::Value::String(s) = val {
                        if !s.trim().is_empty() {
                            texts.push(format!("{}: {}", key, s));
                        }
                    } else {
                        Self::extract_strings_recursive(val, texts);
                    }
                }
            }
            _ => {}
        }
    }
}

/// Feature criticality levels
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum FeatureCriticality {
    Critical,
    High,
    Medium,
    Low,
}

impl FeatureCriticality {
    pub fn as_str(&self) -> &str {
        match self {
            FeatureCriticality::Critical => "Critical",
            FeatureCriticality::High => "High",
            FeatureCriticality::Medium => "Medium",
            FeatureCriticality::Low => "Low",
        }
    }
}

impl Default for FeatureCriticality {
    fn default() -> Self {
        FeatureCriticality::Medium
    }
}

/// Feature-specific properties (Business Context Nodes)
///
/// Represents a business feature/module for clustering code entities.
/// Each project can define its own set of features to organize code by business functionality.
/// Supports hierarchical structure with parent_code and depth fields (P9-006).
/// Supports semantic embedding for tool-assisted feature discovery during enrichment.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeatureProperties {
    /// UUID of tenant (for multi-tenancy)
    pub tenant_id: String,
    /// Unique code within project (e.g., "USER_AUTH", "PAYMENT")
    pub code: String,
    /// Display name (e.g., "User Authentication")
    pub name: String,
    /// Detailed description of the feature
    pub description: String,
    /// Business criticality level
    pub criticality: FeatureCriticality,
    /// Team responsible for this feature (optional)
    pub owner_team: Option<String>,
    /// Package patterns for auto-assignment (e.g., ["com.example.auth.*"])
    pub package_patterns: Option<Vec<String>>,
    /// Keywords for LLM-based assignment
    pub keywords: Option<Vec<String>>,
    /// Display order in UI
    pub display_order: Option<i32>,
    /// Parent feature code for hierarchical structure (None for root features)
    pub parent_code: Option<String>,
    /// Depth in hierarchy (0 for root features, 1 for children, etc.)
    pub depth: i32,
    /// Unix timestamp when created
    pub created_at: i64,
    /// Last modification time
    pub modified_at: i64,

    // ========================================================================
    // Embedding fields for semantic search (Tool-Assisted Feature Discovery)
    // ========================================================================

    /// Semantic embedding vector (3072-dim for text-embedding-3-large)
    /// Used for semantic search during enrichment to find relevant features
    #[serde(skip_serializing_if = "Option::is_none")]
    pub embedding: Option<Vec<f32>>,

    /// Text used to generate the embedding
    /// Typically: "{name}: {description}. Keywords: {keywords}"
    #[serde(skip_serializing_if = "Option::is_none")]
    pub embedding_text: Option<String>,

    /// Unix timestamp when embedding was generated
    #[serde(skip_serializing_if = "Option::is_none")]
    pub embedded_at: Option<i64>,
}

impl FeatureProperties {
    /// Build the text representation for embedding generation
    ///
    /// Combines name, description, and keywords into a single text
    /// that captures the semantic meaning of the feature.
    pub fn build_embedding_text(&self) -> String {
        let mut parts = vec![
            format!("{}: {}", self.name, self.description),
        ];

        if let Some(keywords) = &self.keywords {
            if !keywords.is_empty() {
                parts.push(format!("Keywords: {}", keywords.join(", ")));
            }
        }

        if let Some(patterns) = &self.package_patterns {
            if !patterns.is_empty() {
                parts.push(format!("Packages: {}", patterns.join(", ")));
            }
        }

        parts.join(". ")
    }

    /// Check if the feature has a valid embedding
    pub fn has_embedding(&self) -> bool {
        self.embedding.is_some() && !self.embedding.as_ref().unwrap().is_empty()
    }
}

// ============================================================================
// DYNAMIC NODE PROPERTIES (P9-025)
// ============================================================================

/// Properties for dynamic nodes created from non-indexed files
/// (e.g., HTML, JSP, config files processed via LLM extraction)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DynamicNodeProperties {
    /// UUID of tenant (for multi-tenancy)
    pub tenant_id: String,
    /// Qualified name for the node (unique within tenant)
    pub qualified_name: String,
    /// Display name
    pub name: String,
    /// The dynamic node type (e.g., "View", "Template", "Page", "Config")
    pub dynamic_type: String,
    /// Source file path
    pub file_path: String,
    /// ID of the DynamicNodeType rule that created this node
    pub rule_id: String,
    /// LLM-extracted data stored as JSON blob
    pub extracted_data: String,
    /// Unix timestamp when created
    pub indexed_at: i64,
    /// Last modification time
    pub modified_at: i64,
}

impl DynamicNodeProperties {
    /// Create qualified name for a dynamic node based on file path
    pub fn create_qualified_name(file_path: &str, dynamic_type: &str) -> String {
        // Convert file path to qualified name:
        // "views/home.jsp" -> "views.home"
        let without_ext = file_path
            .rsplit_once('.')
            .map(|(name, _)| name)
            .unwrap_or(file_path);

        let normalized = without_ext
            .replace(['/', '\\'], ".")
            .trim_start_matches('.')
            .to_string();

        format!("{}:{}", dynamic_type, normalized)
    }

    /// Get a field value from extracted_data
    pub fn get_field(&self, field_name: &str) -> Option<serde_json::Value> {
        serde_json::from_str::<serde_json::Value>(&self.extracted_data)
            .ok()
            .and_then(|v| v.get(field_name).cloned())
    }

    /// Get a string array field from extracted_data
    pub fn get_string_array_field(&self, field_name: &str) -> Vec<String> {
        self.get_field(field_name)
            .and_then(|v| v.as_array().cloned())
            .map(|arr| {
                arr.into_iter()
                    .filter_map(|v| v.as_str().map(|s| s.to_string()))
                    .collect()
            })
            .unwrap_or_default()
    }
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

/// Assignment method for BELONGS_TO_FEATURE relationship
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum FeatureAssignmentMethod {
    Manual,    // Explicitly assigned by user (100% confidence)
    Pattern,   // Auto-assigned via package pattern matching (90% confidence)
    Llm,       // Assigned by LLM during enrichment (70-95% confidence)
    Inherited, // Inherited from parent class/module (85% confidence)
}

impl FeatureAssignmentMethod {
    pub fn as_str(&self) -> &str {
        match self {
            FeatureAssignmentMethod::Manual => "manual",
            FeatureAssignmentMethod::Pattern => "pattern",
            FeatureAssignmentMethod::Llm => "llm",
            FeatureAssignmentMethod::Inherited => "inherited",
        }
    }

    pub fn default_confidence(&self) -> f32 {
        match self {
            FeatureAssignmentMethod::Manual => 1.0,
            FeatureAssignmentMethod::Pattern => 0.90,
            FeatureAssignmentMethod::Llm => 0.85,
            FeatureAssignmentMethod::Inherited => 0.85,
        }
    }
}

/// BELONGS_TO_FEATURE relationship properties
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BelongsToFeatureProperties {
    /// Confidence score (0.0 - 1.0)
    pub confidence: f32,
    /// How was this assignment made
    pub assignment_method: FeatureAssignmentMethod,
    /// Unix timestamp when assigned
    pub assigned_at: i64,
    /// Who assigned ("user", "system", "enrichment")
    pub assigned_by: String,
}

/// HAS_FEATURE relationship properties
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HasFeatureProperties {
    /// Display order in UI
    pub display_order: Option<i32>,
}

/// REFERENCES relationship properties (P9-025)
/// Used for dynamic node edges created from edge rules
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReferencesProperties {
    /// Source field from extracted_data that created this reference
    pub source_field: String,
    /// ID of the edge rule that created this relationship
    pub edge_rule_index: Option<i32>,
    /// Match strategy used (qualified_name, simple_name, file_path, regex)
    pub match_strategy: String,
    /// Unix timestamp when created
    pub created_at: i64,
}

/// DEFINED_IN relationship properties (P9-025)
/// Links dynamic node to its source file
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DefinedInProperties {
    /// Unix timestamp when created
    pub created_at: i64,
}

// ============================================================================
// VIEW/TEMPLATE RELATIONSHIP TYPES (P5-071)
// ============================================================================

/// Relationship types for views/templates to code connections
/// Used by Node Discovery Tools for cross-file relationship discovery
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum ViewRelationshipType {
    /// View renders data from a controller method (JSP → Controller.listUsers)
    RendersFrom,
    /// View has a link/button to an endpoint (href="/user/edit")
    LinksTo,
    /// Form submits to an endpoint (form action="/user/save")
    SubmitsTo,
    /// View includes another view/fragment (jsp:include, ng-include)
    Includes,
    /// View uses a model/entity class (EL expression ${user.name})
    Uses,
    /// View binds to a form backing object (modelAttribute)
    BindsTo,
}

impl ViewRelationshipType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::RendersFrom => "RENDERS_FROM",
            Self::LinksTo => "LINKS_TO",
            Self::SubmitsTo => "SUBMITS_TO",
            Self::Includes => "INCLUDES",
            Self::Uses => "USES",
            Self::BindsTo => "BINDS_TO",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_uppercase().as_str() {
            "RENDERS_FROM" => Some(Self::RendersFrom),
            "LINKS_TO" => Some(Self::LinksTo),
            "SUBMITS_TO" => Some(Self::SubmitsTo),
            "INCLUDES" => Some(Self::Includes),
            "USES" => Some(Self::Uses),
            "BINDS_TO" => Some(Self::BindsTo),
            _ => None,
        }
    }

    /// Get all view relationship types
    pub fn all() -> Vec<Self> {
        vec![
            Self::RendersFrom,
            Self::LinksTo,
            Self::SubmitsTo,
            Self::Includes,
            Self::Uses,
            Self::BindsTo,
        ]
    }
}

/// Node types for non-parseable files processed via LLM extraction
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum ViewNodeType {
    /// JSP page (Java Server Pages)
    JspPage,
    /// JSP fragment/include
    JspFragment,
    /// HTML template (Angular, Thymeleaf, etc.)
    HtmlTemplate,
    /// Vue.js single-file component
    VueComponent,
    /// Angular component template
    AngularTemplate,
    /// Configuration file (application.yml, etc.)
    ConfigFile,
    /// SQL script file
    SqlScript,
    /// GraphQL schema file
    GraphqlSchema,
    /// Protocol Buffer definition
    ProtobufSchema,
}

impl ViewNodeType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::JspPage => "JspPage",
            Self::JspFragment => "JspFragment",
            Self::HtmlTemplate => "HtmlTemplate",
            Self::VueComponent => "VueComponent",
            Self::AngularTemplate => "AngularTemplate",
            Self::ConfigFile => "ConfigFile",
            Self::SqlScript => "SqlScript",
            Self::GraphqlSchema => "GraphqlSchema",
            Self::ProtobufSchema => "ProtobufSchema",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "JspPage" => Some(Self::JspPage),
            "JspFragment" => Some(Self::JspFragment),
            "HtmlTemplate" => Some(Self::HtmlTemplate),
            "VueComponent" => Some(Self::VueComponent),
            "AngularTemplate" => Some(Self::AngularTemplate),
            "ConfigFile" => Some(Self::ConfigFile),
            "SqlScript" => Some(Self::SqlScript),
            "GraphqlSchema" => Some(Self::GraphqlSchema),
            "ProtobufSchema" => Some(Self::ProtobufSchema),
            _ => None,
        }
    }

    /// Detect view node type from file extension
    pub fn from_extension(ext: &str) -> Option<Self> {
        match ext.to_lowercase().as_str() {
            "jsp" => Some(Self::JspPage),
            "jspf" => Some(Self::JspFragment),
            "vue" => Some(Self::VueComponent),
            "html" | "htm" => Some(Self::HtmlTemplate),
            "sql" => Some(Self::SqlScript),
            "graphql" | "gql" => Some(Self::GraphqlSchema),
            "proto" => Some(Self::ProtobufSchema),
            "yml" | "yaml" | "properties" | "xml" => Some(Self::ConfigFile),
            _ => None,
        }
    }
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

    #[test]
    fn test_custom_enrichment_extract_text() {
        use serde_json::json;

        // Test simple string extraction
        let data = json!({
            "business_purpose": "Handles user authentication",
            "summary": "Login service"
        });
        let text = CustomEnrichmentProperties::extract_text_from_json(&data);
        assert!(text.contains("business_purpose: Handles user authentication"));
        assert!(text.contains("summary: Login service"));
    }

    #[test]
    fn test_custom_enrichment_extract_text_nested() {
        use serde_json::json;

        // Test nested array extraction
        let data = json!({
            "design_patterns": ["Singleton", "Factory"],
            "layer": "Service"
        });
        let text = CustomEnrichmentProperties::extract_text_from_json(&data);
        assert!(text.contains("Singleton"));
        assert!(text.contains("Factory"));
        assert!(text.contains("layer: Service"));
    }

    #[test]
    fn test_custom_enrichment_from_enrichment() {
        use serde_json::json;

        let data = json!({
            "feature": "USER_AUTH",
            "purpose": "Authentication"
        });
        let props = CustomEnrichmentProperties::from_enrichment(
            data,
            "template_123",
            "1.0.0"
        );

        assert!(props.custom_enrichment_data.is_some());
        assert!(props.custom_enrichment_text.is_some());
        assert_eq!(props.enrichment_template_id, Some("template_123".to_string()));
        assert_eq!(props.enrichment_template_version, Some("1.0.0".to_string()));
        assert!(props.custom_enriched_at.is_some());
    }

    // P9-025: DynamicNode tests

    #[test]
    fn test_dynamic_node_type() {
        assert_eq!(NodeType::DynamicNode.as_str(), "DynamicNode");
        assert!(NodeType::DynamicNode.is_dynamic());
        assert!(!NodeType::Function.is_dynamic());
    }

    #[test]
    fn test_dynamic_node_qualified_name() {
        // Test simple path
        assert_eq!(
            DynamicNodeProperties::create_qualified_name("home.jsp", "View"),
            "View:home"
        );

        // Test path with directory
        assert_eq!(
            DynamicNodeProperties::create_qualified_name("views/home.jsp", "View"),
            "View:views.home"
        );

        // Test deeply nested path
        assert_eq!(
            DynamicNodeProperties::create_qualified_name("web/WEB-INF/views/admin/dashboard.jsp", "View"),
            "View:web.WEB-INF.views.admin.dashboard"
        );

        // Test Windows path
        assert_eq!(
            DynamicNodeProperties::create_qualified_name("views\\home.jsp", "View"),
            "View:views.home"
        );
    }

    #[test]
    fn test_dynamic_node_get_field() {
        let props = DynamicNodeProperties {
            tenant_id: "t1".to_string(),
            qualified_name: "View:home".to_string(),
            name: "home".to_string(),
            dynamic_type: "View".to_string(),
            file_path: "home.jsp".to_string(),
            rule_id: "rule-1".to_string(),
            extracted_data: r#"{"title": "Home Page", "imports": ["com.User", "com.Order"]}"#.to_string(),
            indexed_at: 1700000000,
            modified_at: 1700000000,
        };

        // Test get_field
        let title = props.get_field("title");
        assert!(title.is_some());
        assert_eq!(title.unwrap().as_str(), Some("Home Page"));

        // Test get_string_array_field
        let imports = props.get_string_array_field("imports");
        assert_eq!(imports.len(), 2);
        assert!(imports.contains(&"com.User".to_string()));
        assert!(imports.contains(&"com.Order".to_string()));

        // Test non-existent field
        assert!(props.get_field("nonexistent").is_none());
        assert!(props.get_string_array_field("nonexistent").is_empty());
    }

    #[test]
    fn test_references_relationship() {
        assert_eq!(RelationshipType::References.as_str(), "REFERENCES");
        assert_eq!(RelationshipType::DefinedIn.as_str(), "DEFINED_IN");
        assert!(RelationshipType::References.is_dynamic_node_relationship());
        assert!(RelationshipType::DefinedIn.is_dynamic_node_relationship());
        assert!(!RelationshipType::Calls.is_dynamic_node_relationship());
    }
}
