//! Graph Schema V2 - Simplified 8 Node Type Architecture
//!
//! This module defines the new graph schema with 8 node types:
//! - STRUCTURAL (3): DirectoryNode, FileNode, ExternalPackage
//! - CODE DEFINITION (2): DefinitionNode, ImportedSymbolNode
//! - EMBEDDING (3): Feature, SummaryChunk, CodeChunk
//!
//! Key changes from V1:
//! - Project node removed (FalkorDB multi-tenancy via graph-per-project)
//! - Package/Folder merged into DirectoryNode with is_package flag
//! - Class/Method/Function/etc. merged into DefinitionNode with definition_type field
//! - DynamicNode merged into DefinitionNode with is_dynamic flag
//!
//! Compatibility:
//! - DefinitionNode.definition_type preserves semantic info for enrichment/classification
//! - Frontend filters by definition_type field
//! - Call graph uses DefinitionType::is_callable()

pub mod node_types;
pub mod relationship_types;

pub use node_types::*;
pub use relationship_types::*;
