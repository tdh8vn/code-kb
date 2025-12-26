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

    // Embedding Chunk Nodes (Phase 2 - Enrichment Chunking)
    // Child nodes for storing chunked embeddings
    SummaryChunk,  // Stores summary text chunks with embeddings
    CodeChunk,     // Stores code chunks with embeddings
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
            NodeType::SummaryChunk => "SummaryChunk",
            NodeType::CodeChunk => "CodeChunk",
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

    /// Check if this is an embedding chunk node type (Phase 2)
    pub fn is_chunk(&self) -> bool {
        matches!(self, NodeType::SummaryChunk | NodeType::CodeChunk)
    }

    /// Check if this node type supports enrichment with chunking
    pub fn is_enrichable(&self) -> bool {
        matches!(
            self,
            NodeType::Function
                | NodeType::Method
                | NodeType::Class
                | NodeType::Module
                | NodeType::DynamicNode
                | NodeType::File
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

    // File-Module Relationships
    // Supports multi-file modules (Go packages, Rust modules, Python packages)
    // Multiple Files can belong to the same Module (N:1 relationship)
    BelongsToModule,  // File -> Module (source file belongs to module)

    // Embedding Chunk Relationships (Phase 2 - Enrichment Chunking)
    HasSummaryChunk,  // Function/Class/Module -> SummaryChunk
    HasCodeChunk,     // Function/Method -> CodeChunk

    // File-to-File Relationships (File Enrichment Feature)
    // Discovered by LLM analysis of file content and relationships
    FileDirectMatch,   // File -> File (direct match - closely related files)
    FilePartialMatch,  // File -> File (partial match - shared concepts)
    FileReferences,    // File -> File (references - imports/includes)
    FileUtility,       // File -> File (utility - helper/utility relationship)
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
            RelationshipType::BelongsToModule => "BELONGS_TO_MODULE",
            RelationshipType::HasSummaryChunk => "HAS_SUMMARY_CHUNK",
            RelationshipType::HasCodeChunk => "HAS_CODE_CHUNK",
            RelationshipType::FileDirectMatch => "FILE_DIRECT_MATCH",
            RelationshipType::FilePartialMatch => "FILE_PARTIAL_MATCH",
            RelationshipType::FileReferences => "FILE_REFERENCES",
            RelationshipType::FileUtility => "FILE_UTILITY",
        }
    }

    /// Check if this relationship type is for dynamic nodes
    pub fn is_dynamic_node_relationship(&self) -> bool {
        matches!(self, RelationshipType::References | RelationshipType::DefinedIn)
    }

    /// Check if this relationship type is for embedding chunks (Phase 2)
    pub fn is_chunk_relationship(&self) -> bool {
        matches!(self, RelationshipType::HasSummaryChunk | RelationshipType::HasCodeChunk)
    }
}

// ============================================================================
// NODE PROPERTIES
// ============================================================================

/// Core properties that all nodes must have
///
/// NOTE: `tenant_id` is optional because multi-tenancy is handled via
/// graph-per-tenant isolation (each project has its own graph: graph_{project_id}).
/// Only Feature nodes require tenant_id for backward compatibility.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CoreNodeProperties {
    /// Optional tenant ID. Only required for Feature nodes.
    /// Most nodes don't need this as isolation is via separate graphs.
    pub tenant_id: Option<String>,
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
// ENRICHMENT PROPERTIES (Unified)
// ============================================================================

/// Unified enrichment properties for all enrichable nodes
/// (Function, Method, Class, Module, DynamicNode)
///
/// This struct combines:
/// - Standard enrichment fields (summary, keywords, business_domain)
/// - Custom template output fields (custom_enrichment_data as JSON blob)
/// - Classification fields (feature_code, layer, node_classification)
/// - Metadata fields (enrichment_status, timestamps)
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct EnrichmentProperties {
    // === CORE SUMMARY FIELDS ===

    /// Comprehensive summary (2-3 sentences or detailed with pseudo-code)
    pub summary: Option<String>,

    /// Business purpose - what the entity does in business terms
    pub business_purpose: Option<String>,

    /// Extracted keywords for fast keyword search
    pub keywords: Option<Vec<String>>,

    /// Business domain classification (e.g., "authentication", "payment")
    pub business_domain: Option<String>,

    // === CLASSIFICATION & ORGANIZATION ===

    /// Feature code this entity belongs to (e.g., "AUTH", "PAYMENT")
    pub feature_code: Option<String>,

    /// Primary node classification (e.g., "Controller", "Service", "Repository")
    pub node_classification: Option<String>,

    /// All classifications assigned to this node
    pub node_classifications: Option<Vec<String>>,

    /// Architectural layer (e.g., "Presentation", "Service", "Repository", "Domain")
    pub layer: Option<String>,

    /// Primary architectural role (e.g., "Controller", "Service", "Entity", "DTO")
    pub architectural_role: Option<String>,

    /// Design patterns used (e.g., ["Singleton", "Factory", "Repository"])
    pub design_patterns: Option<Vec<String>>,

    // === QUALITY METRICS ===

    /// Complexity level: "low", "medium", "high"
    pub complexity_level: Option<String>,

    /// Code smells detected (e.g., ["God Class", "Long Method"])
    pub code_smells: Option<Vec<String>>,

    /// Security concerns (e.g., ["SQL Injection Risk", "No Input Validation"])
    pub security_concerns: Option<Vec<String>>,

    // === CUSTOM TEMPLATE OUTPUT (Dynamic Fields) ===

    /// JSON blob containing all custom field values from templates
    /// Use this for any fields not defined above
    pub custom_enrichment_data: Option<String>,

    /// Flattened text representation for embedding generation
    pub custom_enrichment_text: Option<String>,

    /// Template ID used for this enrichment
    pub enrichment_template_id: Option<String>,

    /// Template version at time of enrichment
    pub enrichment_template_version: Option<String>,

    // === METADATA ===

    /// Enrichment status: "pending" | "enriched" | "failed"
    pub enrichment_status: Option<String>,

    /// Unix timestamp when enrichment was completed
    pub enriched_at: Option<i64>,

    /// Embedding model used (e.g., "voyage-3.5")
    pub embedding_model: Option<String>,

    // === PARENT EMBEDDING (voyage-3.5) ===

    /// Summary embedding vector for parent node (1024-dim for voyage-3.5)
    /// Contains embedding of full summary text for broad context search
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary_embedding: Option<Vec<f32>>,

    /// Unix timestamp when summary embedding was generated
    #[serde(skip_serializing_if = "Option::is_none")]
    pub embedded_at: Option<i64>,

    /// Number of summary chunks created
    pub summary_chunk_count: Option<i32>,

    /// Number of code chunks created (for Function/Method only)
    pub code_chunk_count: Option<i32>,

    /// Confidence score of classification (0.0 - 1.0)
    pub classification_confidence: Option<f64>,

    /// Method used for classification (e.g., "llm", "rule-based", "marker")
    pub classification_method: Option<String>,
}

impl EnrichmentProperties {
    /// Create new empty enrichment properties
    pub fn new() -> Self {
        Self::default()
    }

    /// Create with pending status
    pub fn pending() -> Self {
        Self {
            enrichment_status: Some("pending".to_string()),
            ..Default::default()
        }
    }

    /// Mark as enriched with timestamp
    pub fn mark_enriched(&mut self) {
        self.enrichment_status = Some("enriched".to_string());
        self.enriched_at = Some(chrono::Utc::now().timestamp());
    }

    /// Mark as failed
    pub fn mark_failed(&mut self) {
        self.enrichment_status = Some("failed".to_string());
    }

    /// Check if already enriched
    pub fn is_enriched(&self) -> bool {
        self.enrichment_status.as_deref() == Some("enriched")
    }

    /// Set summary embedding with model info and timestamp
    pub fn set_summary_embedding(&mut self, embedding: Vec<f32>, model: &str) {
        self.summary_embedding = Some(embedding);
        self.embedding_model = Some(model.to_string());
        self.embedded_at = Some(chrono::Utc::now().timestamp());
    }

    /// Check if this entity has a summary embedding
    pub fn has_summary_embedding(&self) -> bool {
        self.summary_embedding.is_some() && !self.summary_embedding.as_ref().unwrap().is_empty()
    }

    /// Parse keywords from comma-separated string
    pub fn set_keywords_from_string(&mut self, keywords_str: &str) {
        self.keywords = Some(
            keywords_str
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect()
        );
    }

    /// Create from JSON data and template info (for custom template enrichment)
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
            enriched_at: Some(chrono::Utc::now().timestamp()),
            enrichment_status: Some("enriched".to_string()),
            ..Default::default()
        }
    }

    /// Extract text from JSON for embedding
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

/// Summary chunk types for categorized embedding
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SummaryChunkType {
    /// High-level business purpose description
    Overview,
    /// Detailed pseudo-code steps
    LogicSteps,
    /// Input/Output parameter descriptions
    IoDescription,
    /// Error cases and exceptions
    ErrorHandling,
    /// External dependencies and side effects
    Dependencies,
    /// Usage examples
    UsageExample,
}

impl SummaryChunkType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Overview => "overview",
            Self::LogicSteps => "logic_steps",
            Self::IoDescription => "io_description",
            Self::ErrorHandling => "error_handling",
            Self::Dependencies => "dependencies",
            Self::UsageExample => "usage_example",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "overview" => Some(Self::Overview),
            "logic_steps" => Some(Self::LogicSteps),
            "io_description" => Some(Self::IoDescription),
            "error_handling" => Some(Self::ErrorHandling),
            "dependencies" => Some(Self::Dependencies),
            "usage_example" => Some(Self::UsageExample),
            _ => None,
        }
    }

    /// Get all chunk types
    pub fn all() -> Vec<Self> {
        vec![
            Self::Overview,
            Self::LogicSteps,
            Self::IoDescription,
            Self::ErrorHandling,
            Self::Dependencies,
            Self::UsageExample,
        ]
    }
}

/// Properties for SummaryChunk nodes
///
/// SummaryChunk nodes store chunked summary text with embeddings.
/// Connected to parent entity via HAS_SUMMARY_CHUNK relationship.
///
/// Supports recursive chunking for long sections (>512 tokens):
/// - `sub_index`: Sub-chunk index within section (0 if not split)
/// - `is_sub_chunk`: true if result of recursive splitting
/// - `total_sub_chunks`: Total sub-chunks for this section type
/// - `has_overlap`: true if chunk has overlap with neighbors
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SummaryChunkProperties {
    /// Qualified name of parent entity (Function, Class, Module, etc.)
    pub parent_qualified_name: String,

    /// Chunk index within parent (0-based, for ordering by section type)
    pub chunk_index: i32,

    /// Type of chunk content (overview, logic_steps, etc.)
    pub chunk_type: String,

    /// Actual chunk text content (includes overlap text if applicable)
    pub content: String,

    // === RECURSIVE CHUNKING FIELDS ===

    /// Sub-chunk index within section (0 if not split, otherwise 0, 1, 2...)
    pub sub_index: i32,

    /// Whether this is a result of recursive splitting (true if section was too long)
    pub is_sub_chunk: bool,

    /// Total number of sub-chunks for this section type (1 if not split)
    pub total_sub_chunks: i32,

    /// Whether this chunk has overlap with neighbors (for context continuity)
    pub has_overlap: bool,

    // === EMBEDDING FIELDS ===

    /// Embedding vector (1024-dim for voyage-3.5)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub embedding: Option<Vec<f32>>,

    /// Unix timestamp when indexed
    pub indexed_at: i64,

    /// Unix timestamp when embedding was generated
    #[serde(skip_serializing_if = "Option::is_none")]
    pub embedded_at: Option<i64>,

    /// Embedding model used (e.g., "voyage-3.5")
    pub embedding_model: Option<String>,
}

impl SummaryChunkProperties {
    /// Create new summary chunk (single chunk, not sub-chunked)
    pub fn new(
        parent_qualified_name: String,
        chunk_index: i32,
        chunk_type: SummaryChunkType,
        content: String,
    ) -> Self {
        Self {
            parent_qualified_name,
            chunk_index,
            chunk_type: chunk_type.as_str().to_string(),
            content,
            // Recursive chunking fields - defaults for single chunk
            sub_index: 0,
            is_sub_chunk: false,
            total_sub_chunks: 1,
            has_overlap: false,
            // Embedding fields
            embedding: None,
            indexed_at: chrono::Utc::now().timestamp(),
            embedded_at: None,
            embedding_model: None,
        }
    }

    /// Create a sub-chunk from recursive splitting
    pub fn new_sub_chunk(
        parent_qualified_name: String,
        chunk_index: i32,
        chunk_type: SummaryChunkType,
        content: String,
        sub_index: i32,
        total_sub_chunks: i32,
        has_overlap: bool,
    ) -> Self {
        Self {
            parent_qualified_name,
            chunk_index,
            chunk_type: chunk_type.as_str().to_string(),
            content,
            // Recursive chunking fields
            sub_index,
            is_sub_chunk: true,
            total_sub_chunks,
            has_overlap,
            // Embedding fields
            embedding: None,
            indexed_at: chrono::Utc::now().timestamp(),
            embedded_at: None,
            embedding_model: None,
        }
    }

    /// Generate qualified name for this chunk
    /// Format: {parent}::summary_chunk_{chunk_index} for single chunks
    /// Format: {parent}::summary_chunk_{chunk_index}_sub_{sub_index} for sub-chunks
    pub fn qualified_name(&self) -> String {
        if self.is_sub_chunk {
            format!(
                "{}::summary_chunk_{}_sub_{}",
                self.parent_qualified_name,
                self.chunk_index,
                self.sub_index
            )
        } else {
            format!("{}::summary_chunk_{}", self.parent_qualified_name, self.chunk_index)
        }
    }

    /// Set embedding with model info and timestamp
    pub fn set_embedding(&mut self, embedding: Vec<f32>, model: &str) {
        self.embedding = Some(embedding);
        self.embedding_model = Some(model.to_string());
        self.embedded_at = Some(chrono::Utc::now().timestamp());
    }

    /// Check if this chunk has an embedding
    pub fn has_embedding(&self) -> bool {
        self.embedding.is_some() && !self.embedding.as_ref().unwrap().is_empty()
    }
}

/// Properties for CodeChunk nodes
///
/// CodeChunk nodes store chunked source code with embeddings.
/// Connected to parent entity (Function/Method) via HAS_CODE_CHUNK relationship.
/// Used for semantic code search within long functions.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CodeChunkProperties {
    /// Qualified name of parent entity (Function, Method)
    pub parent_qualified_name: String,

    /// Chunk index within parent (0-based, for ordering)
    pub chunk_index: i32,

    /// Start line number in source file
    pub start_line: i32,

    /// End line number in source file
    pub end_line: i32,

    /// Actual code content
    pub content: String,

    /// Embedding vector for code semantic search
    #[serde(skip_serializing_if = "Option::is_none")]
    pub embedding: Option<Vec<f32>>,

    /// Lines overlapping with previous chunk (for context continuity)
    pub overlap_prev: i32,

    /// Lines overlapping with next chunk (for context continuity)
    pub overlap_next: i32,

    /// Unix timestamp when indexed
    pub indexed_at: i64,

    /// Embedding model used
    pub embedding_model: Option<String>,
}

impl CodeChunkProperties {
    /// Create new code chunk
    pub fn new(
        parent_qualified_name: String,
        chunk_index: i32,
        start_line: i32,
        end_line: i32,
        content: String,
    ) -> Self {
        Self {
            parent_qualified_name,
            chunk_index,
            start_line,
            end_line,
            content,
            embedding: None,
            overlap_prev: 0,
            overlap_next: 0,
            indexed_at: chrono::Utc::now().timestamp(),
            embedding_model: None,
        }
    }

    /// Create with overlap information
    pub fn with_overlap(
        parent_qualified_name: String,
        chunk_index: i32,
        start_line: i32,
        end_line: i32,
        content: String,
        overlap_prev: i32,
        overlap_next: i32,
    ) -> Self {
        Self {
            parent_qualified_name,
            chunk_index,
            start_line,
            end_line,
            content,
            embedding: None,
            overlap_prev,
            overlap_next,
            indexed_at: chrono::Utc::now().timestamp(),
            embedding_model: None,
        }
    }

    /// Generate qualified name for this chunk
    pub fn qualified_name(&self) -> String {
        format!("{}::code_chunk_{}", self.parent_qualified_name, self.chunk_index)
    }

    /// Set embedding with model info
    pub fn set_embedding(&mut self, embedding: Vec<f32>, model: &str) {
        self.embedding = Some(embedding);
        self.embedding_model = Some(model.to_string());
    }

    /// Get the number of lines in this chunk
    pub fn line_count(&self) -> i32 {
        self.end_line - self.start_line + 1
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
    // === CORE IDENTITY ===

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

    // === ENRICHMENT FIELDS ===

    /// Comprehensive summary of the dynamic node (2-3 sentences)
    pub summary: Option<String>,

    /// Business purpose - what this node does in business terms
    pub business_purpose: Option<String>,

    /// Primary purpose/role of this node (e.g., "Login Page", "Config File")
    pub purpose: Option<String>,

    /// Feature code this node belongs to (e.g., "AUTH", "PAYMENT")
    pub feature_code: Option<String>,

    /// Architectural layer (e.g., "Presentation", "Configuration")
    pub layer: Option<String>,

    /// Node classification (e.g., "View", "Config", "Template")
    pub node_classification: Option<String>,

    /// All classifications assigned to this node
    pub node_classifications: Option<Vec<String>>,

    /// Whether entity has been enriched
    pub custom_enriched: Option<bool>,

    /// Timestamp when enriched
    pub enriched_at: Option<i64>,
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

/// Create vector index for SummaryChunk nodes (Phase 2)
pub fn create_summary_chunk_index_query(
    index_name: &str,
    dimension: usize,
) -> String {
    format!(
        "CALL db.idx.vector.createNodeIndex('{}', 'SummaryChunk', 'embedding', {}, 'cosine')",
        index_name,
        dimension
    )
}

/// Create vector index for CodeChunk nodes (Phase 2)
pub fn create_code_chunk_index_query(
    index_name: &str,
    dimension: usize,
) -> String {
    format!(
        "CALL db.idx.vector.createNodeIndex('{}', 'CodeChunk', 'embedding', {}, 'cosine')",
        index_name,
        dimension
    )
}

/// Default embedding dimension for OpenAI text-embedding-3-large
pub const DEFAULT_EMBEDDING_DIMENSION: usize = 3072;

/// Smaller embedding dimension for code embeddings (UniXcoder/CodeBERT)
pub const CODE_EMBEDDING_DIMENSION: usize = 768;

/// Embedding dimension for voyage-3.5 (multilingual text embedding)
/// Used for summary embeddings and SummaryChunk embeddings
pub const VOYAGE_EMBEDDING_DIMENSION: usize = 1024;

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
        let text = EnrichmentProperties::extract_text_from_json(&data);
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
        let text = EnrichmentProperties::extract_text_from_json(&data);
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
        let props = EnrichmentProperties::from_enrichment(
            data,
            "template_123",
            "1.0.0"
        );

        assert!(props.custom_enrichment_data.is_some());
        assert!(props.custom_enrichment_text.is_some());
        assert_eq!(props.enrichment_template_id, Some("template_123".to_string()));
        assert_eq!(props.enrichment_template_version, Some("1.0.0".to_string()));
        assert!(props.enriched_at.is_some());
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
            // Enrichment fields
            summary: None,
            business_purpose: None,
            purpose: None,
            feature_code: None,
            layer: None,
            node_classification: None,
            node_classifications: None,
            custom_enriched: None,
            enriched_at: None,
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

    // =========================================================================
    // Phase 2: Enrichment Chunking Tests
    // =========================================================================

    #[test]
    fn test_chunk_node_types() {
        assert_eq!(NodeType::SummaryChunk.as_str(), "SummaryChunk");
        assert_eq!(NodeType::CodeChunk.as_str(), "CodeChunk");
        assert!(NodeType::SummaryChunk.is_chunk());
        assert!(NodeType::CodeChunk.is_chunk());
        assert!(!NodeType::Function.is_chunk());
    }

    #[test]
    fn test_enrichable_node_types() {
        assert!(NodeType::Function.is_enrichable());
        assert!(NodeType::Method.is_enrichable());
        assert!(NodeType::Class.is_enrichable());
        assert!(NodeType::Module.is_enrichable());
        assert!(NodeType::DynamicNode.is_enrichable());
        assert!(!NodeType::Package.is_enrichable());
        assert!(!NodeType::File.is_enrichable());
        assert!(!NodeType::SummaryChunk.is_enrichable());
    }

    #[test]
    fn test_chunk_relationships() {
        assert_eq!(RelationshipType::HasSummaryChunk.as_str(), "HAS_SUMMARY_CHUNK");
        assert_eq!(RelationshipType::HasCodeChunk.as_str(), "HAS_CODE_CHUNK");
        assert!(RelationshipType::HasSummaryChunk.is_chunk_relationship());
        assert!(RelationshipType::HasCodeChunk.is_chunk_relationship());
        assert!(!RelationshipType::Calls.is_chunk_relationship());
    }

    #[test]
    fn test_enrichment_properties() {
        let mut props = EnrichmentProperties::new();
        assert!(!props.is_enriched());

        props.mark_enriched();
        assert!(props.is_enriched());
        assert!(props.enriched_at.is_some());
    }

    #[test]
    fn test_enrichment_properties_pending() {
        let props = EnrichmentProperties::pending();
        assert_eq!(props.enrichment_status, Some("pending".to_string()));
        assert!(!props.is_enriched());
    }

    #[test]
    fn test_enrichment_properties_keywords() {
        let mut props = EnrichmentProperties::new();
        props.set_keywords_from_string("auth, login, user, 認証, ログイン");

        let keywords = props.keywords.unwrap();
        assert_eq!(keywords.len(), 5);
        assert!(keywords.contains(&"auth".to_string()));
        assert!(keywords.contains(&"認証".to_string()));
    }

    #[test]
    fn test_summary_chunk_type() {
        assert_eq!(SummaryChunkType::Overview.as_str(), "overview");
        assert_eq!(SummaryChunkType::LogicSteps.as_str(), "logic_steps");
        assert_eq!(SummaryChunkType::from_str("overview"), Some(SummaryChunkType::Overview));
        assert_eq!(SummaryChunkType::from_str("invalid"), None);
        assert_eq!(SummaryChunkType::all().len(), 6);
    }

    #[test]
    fn test_summary_chunk_properties() {
        let chunk = SummaryChunkProperties::new(
            "com.example.UserService.login".to_string(),
            0,
            SummaryChunkType::Overview,
            "Handles user authentication via username/password".to_string(),
        );

        assert_eq!(chunk.parent_qualified_name, "com.example.UserService.login");
        assert_eq!(chunk.chunk_index, 0);
        assert_eq!(chunk.chunk_type, "overview");
        assert_eq!(
            chunk.qualified_name(),
            "com.example.UserService.login::summary_chunk_0"
        );
        assert!(chunk.embedding.is_none());
    }

    #[test]
    fn test_summary_chunk_set_embedding() {
        let mut chunk = SummaryChunkProperties::new(
            "test".to_string(),
            0,
            SummaryChunkType::Overview,
            "test content".to_string(),
        );

        let embedding = vec![0.1, 0.2, 0.3];
        chunk.set_embedding(embedding.clone(), "text-embedding-3-large");

        assert_eq!(chunk.embedding, Some(embedding));
        assert_eq!(chunk.embedding_model, Some("text-embedding-3-large".to_string()));
    }

    #[test]
    fn test_code_chunk_properties() {
        let chunk = CodeChunkProperties::new(
            "com.example.UserService.login".to_string(),
            0,
            10,
            30,
            "public void login(String username, String password) { ... }".to_string(),
        );

        assert_eq!(chunk.parent_qualified_name, "com.example.UserService.login");
        assert_eq!(chunk.chunk_index, 0);
        assert_eq!(chunk.start_line, 10);
        assert_eq!(chunk.end_line, 30);
        assert_eq!(chunk.line_count(), 21);
        assert_eq!(
            chunk.qualified_name(),
            "com.example.UserService.login::code_chunk_0"
        );
        assert_eq!(chunk.overlap_prev, 0);
        assert_eq!(chunk.overlap_next, 0);
    }

    #[test]
    fn test_code_chunk_with_overlap() {
        let chunk = CodeChunkProperties::with_overlap(
            "test".to_string(),
            1,
            25,
            50,
            "// chunk 2 code".to_string(),
            5,  // overlap with previous
            3,  // overlap with next
        );

        assert_eq!(chunk.overlap_prev, 5);
        assert_eq!(chunk.overlap_next, 3);
    }

    #[test]
    fn test_create_summary_chunk_index_query() {
        let query = create_summary_chunk_index_query("summary_embeddings", 3072);
        assert!(query.contains("summary_embeddings"));
        assert!(query.contains("SummaryChunk"));
        assert!(query.contains("3072"));
        assert!(query.contains("cosine"));
    }

    #[test]
    fn test_create_code_chunk_index_query() {
        let query = create_code_chunk_index_query("code_embeddings", 768);
        assert!(query.contains("code_embeddings"));
        assert!(query.contains("CodeChunk"));
        assert!(query.contains("768"));
        assert!(query.contains("cosine"));
    }

    #[test]
    fn test_embedding_dimension_constants() {
        assert_eq!(DEFAULT_EMBEDDING_DIMENSION, 3072);
        assert_eq!(CODE_EMBEDDING_DIMENSION, 768);
        assert_eq!(VOYAGE_EMBEDDING_DIMENSION, 1024);
    }

    // =========================================================================
    // voyage-3.5 Embedding Tests (Summary Embedding)
    // =========================================================================

    #[test]
    fn test_summary_chunk_sub_chunk() {
        let chunk = SummaryChunkProperties::new_sub_chunk(
            "com.example.UserService.login".to_string(),
            1,
            SummaryChunkType::LogicSteps,
            "Step 3: Validate credentials...".to_string(),
            0,  // first sub-chunk
            3,  // total 3 sub-chunks
            true,  // has overlap
        );

        assert_eq!(chunk.parent_qualified_name, "com.example.UserService.login");
        assert_eq!(chunk.chunk_index, 1);
        assert_eq!(chunk.chunk_type, "logic_steps");
        assert_eq!(chunk.sub_index, 0);
        assert!(chunk.is_sub_chunk);
        assert_eq!(chunk.total_sub_chunks, 3);
        assert!(chunk.has_overlap);
        assert_eq!(
            chunk.qualified_name(),
            "com.example.UserService.login::summary_chunk_1_sub_0"
        );
    }

    #[test]
    fn test_summary_chunk_qualified_name_single_vs_sub() {
        // Single chunk (not split)
        let single = SummaryChunkProperties::new(
            "test.Func".to_string(),
            0,
            SummaryChunkType::Overview,
            "content".to_string(),
        );
        assert_eq!(single.qualified_name(), "test.Func::summary_chunk_0");
        assert!(!single.is_sub_chunk);

        // Sub-chunk (from recursive split)
        let sub = SummaryChunkProperties::new_sub_chunk(
            "test.Func".to_string(),
            1,
            SummaryChunkType::LogicSteps,
            "sub content".to_string(),
            2,
            5,
            true,
        );
        assert_eq!(sub.qualified_name(), "test.Func::summary_chunk_1_sub_2");
        assert!(sub.is_sub_chunk);
    }

    #[test]
    fn test_summary_chunk_set_embedding_with_timestamp() {
        let mut chunk = SummaryChunkProperties::new(
            "test".to_string(),
            0,
            SummaryChunkType::Overview,
            "test content".to_string(),
        );

        assert!(!chunk.has_embedding());
        assert!(chunk.embedded_at.is_none());

        let embedding = vec![0.1, 0.2, 0.3];
        chunk.set_embedding(embedding.clone(), "voyage-3.5");

        assert!(chunk.has_embedding());
        assert_eq!(chunk.embedding, Some(embedding));
        assert_eq!(chunk.embedding_model, Some("voyage-3.5".to_string()));
        assert!(chunk.embedded_at.is_some());
    }

    #[test]
    fn test_enrichment_properties_summary_embedding() {
        let mut props = EnrichmentProperties::new();

        assert!(!props.has_summary_embedding());
        assert!(props.summary_embedding.is_none());
        assert!(props.embedded_at.is_none());

        let embedding = vec![0.1; 1024];  // 1024-dim voyage-3.5 embedding
        props.set_summary_embedding(embedding.clone(), "voyage-3.5");

        assert!(props.has_summary_embedding());
        assert_eq!(props.summary_embedding, Some(embedding));
        assert_eq!(props.embedding_model, Some("voyage-3.5".to_string()));
        assert!(props.embedded_at.is_some());
    }
}
