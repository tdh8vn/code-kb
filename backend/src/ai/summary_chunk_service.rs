//! Summary Chunk Service (Phase 3 - Structured Summary Storage)
//!
//! This service handles:
//! - Creating SummaryChunk nodes from structured summaries
//! - Managing HAS_SUMMARY_CHUNK relationships
//! - Updating enrichment properties on parent nodes
//! - Recursive chunking for long sections (>512 tokens) using ChunkSplitter

use chrono::Utc;
use log::debug;

use crate::db::falkordb::FalkorDBClient;
use crate::db::graph_schema::{get_graph_name, NodeType, RelationshipType};
use crate::error::AppError;
use super::{
    SummarySection,
    FunctionEnrichmentOutputV2, ClassEnrichmentOutputV2,
    ModuleEnrichmentOutputV2, DynamicNodeEnrichmentOutputV2,
    ChunkSplitter,
};

/// Service for managing SummaryChunk nodes in the graph
#[derive(Clone)]
pub struct SummaryChunkService {
    falkordb_client: FalkorDBClient,
}

impl SummaryChunkService {
    /// Create a new SummaryChunkService
    pub fn new(falkordb_client: FalkorDBClient) -> Self {
        Self { falkordb_client }
    }

    /// Store a Function/Method enrichment result with summary chunks
    pub async fn store_function_enrichment(
        &self,
        project_id: &str,
        qualified_name: &str,
        output: &FunctionEnrichmentOutputV2,
        embedding_model: Option<&str>,
    ) -> Result<usize, AppError> {
        let graph_name = get_graph_name(project_id);

        // 1. Update the parent node with enrichment properties
        self.update_parent_node_enrichment(
            &graph_name,
            qualified_name,
            &output.summary.to_full_text(),
            &output.keywords,
            &output.business_domain,
            embedding_model,
        ).await?;

        // 2. Delete existing summary chunks for this entity
        self.delete_existing_chunks(&graph_name, qualified_name).await?;

        // 3. Create SummaryChunk nodes for each section
        let sections = output.summary.to_sections();
        let chunk_count = sections.len();

        for section in sections {
            self.create_summary_chunk(
                &graph_name,
                qualified_name,
                &section,
                embedding_model,
            ).await?;
        }

        debug!(
            "Stored {} summary chunks for function {}",
            chunk_count, qualified_name
        );

        Ok(chunk_count)
    }

    /// Store a Class enrichment result with summary chunks
    pub async fn store_class_enrichment(
        &self,
        project_id: &str,
        qualified_name: &str,
        output: &ClassEnrichmentOutputV2,
        embedding_model: Option<&str>,
    ) -> Result<usize, AppError> {
        let graph_name = get_graph_name(project_id);

        // 1. Update the parent node
        self.update_parent_node_enrichment(
            &graph_name,
            qualified_name,
            &output.summary.to_full_text(),
            &output.keywords,
            &output.business_domain,
            embedding_model,
        ).await?;

        // Also update class-specific properties
        self.update_class_specific_properties(
            &graph_name,
            qualified_name,
            &output.architectural_layer,
            &output.class_stereotype,
        ).await?;

        // 2. Delete existing summary chunks
        self.delete_existing_chunks(&graph_name, qualified_name).await?;

        // 3. Create SummaryChunk nodes
        let sections = output.summary.to_sections();
        let chunk_count = sections.len();

        for section in sections {
            self.create_summary_chunk(
                &graph_name,
                qualified_name,
                &section,
                embedding_model,
            ).await?;
        }

        debug!(
            "Stored {} summary chunks for class {}",
            chunk_count, qualified_name
        );

        Ok(chunk_count)
    }

    /// Store a Module enrichment result with summary chunks
    pub async fn store_module_enrichment(
        &self,
        project_id: &str,
        qualified_name: &str,
        output: &ModuleEnrichmentOutputV2,
        embedding_model: Option<&str>,
    ) -> Result<usize, AppError> {
        let graph_name = get_graph_name(project_id);

        // 1. Update the parent node
        self.update_parent_node_enrichment(
            &graph_name,
            qualified_name,
            &output.summary.to_full_text(),
            &output.keywords,
            &output.business_domain,
            embedding_model,
        ).await?;

        // Also update module-specific properties
        self.update_module_specific_properties(
            &graph_name,
            qualified_name,
            &output.module_type,
            output.cohesion_level.as_deref(),
        ).await?;

        // 2. Delete existing summary chunks
        self.delete_existing_chunks(&graph_name, qualified_name).await?;

        // 3. Create SummaryChunk nodes
        let sections = output.summary.to_sections();
        let chunk_count = sections.len();

        for section in sections {
            self.create_summary_chunk(
                &graph_name,
                qualified_name,
                &section,
                embedding_model,
            ).await?;
        }

        debug!(
            "Stored {} summary chunks for module {}",
            chunk_count, qualified_name
        );

        Ok(chunk_count)
    }

    /// Store a DynamicNode enrichment result with summary chunks
    pub async fn store_dynamic_node_enrichment(
        &self,
        project_id: &str,
        qualified_name: &str,
        output: &DynamicNodeEnrichmentOutputV2,
        embedding_model: Option<&str>,
    ) -> Result<usize, AppError> {
        let graph_name = get_graph_name(project_id);

        // 1. Update the parent node
        self.update_parent_node_enrichment(
            &graph_name,
            qualified_name,
            &output.summary.to_full_text(),
            &output.keywords,
            &output.node_category, // Use node_category as business_domain
            embedding_model,
        ).await?;

        // 2. Delete existing summary chunks
        self.delete_existing_chunks(&graph_name, qualified_name).await?;

        // 3. Create SummaryChunk nodes
        let sections = output.summary.to_sections();
        let chunk_count = sections.len();

        for section in sections {
            self.create_summary_chunk(
                &graph_name,
                qualified_name,
                &section,
                embedding_model,
            ).await?;
        }

        debug!(
            "Stored {} summary chunks for dynamic node {}",
            chunk_count, qualified_name
        );

        Ok(chunk_count)
    }

    /// Store summary chunks from a generic structured summary
    pub async fn store_summary_chunks(
        &self,
        project_id: &str,
        qualified_name: &str,
        sections: &[SummarySection],
        embedding_model: Option<&str>,
    ) -> Result<usize, AppError> {
        let graph_name = get_graph_name(project_id);

        // Delete existing chunks first
        self.delete_existing_chunks(&graph_name, qualified_name).await?;

        // Create new chunks
        for section in sections {
            self.create_summary_chunk(
                &graph_name,
                qualified_name,
                section,
                embedding_model,
            ).await?;
        }

        Ok(sections.len())
    }

    /// Update enrichment properties on parent node (Function, Class, Module, etc.)
    async fn update_parent_node_enrichment(
        &self,
        graph_name: &str,
        qualified_name: &str,
        full_summary: &str,
        keywords: &[String],
        business_domain: &str,
        embedding_model: Option<&str>,
    ) -> Result<(), AppError> {
        let now = Utc::now().timestamp();
        let keywords_json = serde_json::to_string(keywords).unwrap_or_else(|_| "[]".to_string());

        let model_clause = embedding_model
            .map(|m| format!(", n.embedding_model = '{}'", escape_cypher_string(m)))
            .unwrap_or_default();

        let query = format!(
            r#"MATCH (n {{qualified_name: '{}'}})
            SET n.enriched = true,
                n.summary = '{}',
                n.keywords = '{}',
                n.business_domain = '{}',
                n.enrichment_status = 'enriched',
                n.enriched_at = {}{}
            RETURN n"#,
            escape_cypher_string(qualified_name),
            escape_cypher_string(full_summary),
            escape_cypher_string(&keywords_json),
            escape_cypher_string(business_domain),
            now,
            model_clause
        );

        self.falkordb_client
            .query(graph_name, &query)
            .map_err(|e| AppError::InternalError(format!(
                "Failed to update parent node enrichment: {}", e
            )))?;

        Ok(())
    }

    /// Update class-specific properties
    async fn update_class_specific_properties(
        &self,
        graph_name: &str,
        qualified_name: &str,
        architectural_layer: &str,
        class_stereotype: &str,
    ) -> Result<(), AppError> {
        // V2 Schema: Use DefinitionNode label with definition_type filter
        let query = format!(
            r#"MATCH (c:DefinitionNode {{qualified_name: '{}', definition_type: '{}'}})
            SET c.architectural_layer = '{}',
                c.class_stereotype = '{}'
            RETURN c"#,
            escape_cypher_string(qualified_name),
            NodeType::Class.as_str(),
            escape_cypher_string(architectural_layer),
            escape_cypher_string(class_stereotype)
        );

        self.falkordb_client
            .query(graph_name, &query)
            .map_err(|e| AppError::InternalError(format!(
                "Failed to update class properties: {}", e
            )))?;

        Ok(())
    }

    /// Update module-specific properties
    async fn update_module_specific_properties(
        &self,
        graph_name: &str,
        qualified_name: &str,
        module_type: &str,
        cohesion_level: Option<&str>,
    ) -> Result<(), AppError> {
        let cohesion_clause = cohesion_level
            .map(|c| format!(", m.cohesion_level = '{}'", escape_cypher_string(c)))
            .unwrap_or_default();

        // V2 Schema: Use DefinitionNode label with definition_type filter
        let query = format!(
            r#"MATCH (m:DefinitionNode {{qualified_name: '{}', definition_type: '{}'}})
            SET m.module_type = '{}'{}
            RETURN m"#,
            escape_cypher_string(qualified_name),
            NodeType::Module.as_str(),
            escape_cypher_string(module_type),
            cohesion_clause
        );

        self.falkordb_client
            .query(graph_name, &query)
            .map_err(|e| AppError::InternalError(format!(
                "Failed to update module properties: {}", e
            )))?;

        Ok(())
    }

    /// Delete existing SummaryChunk nodes for an entity
    async fn delete_existing_chunks(
        &self,
        graph_name: &str,
        parent_qualified_name: &str,
    ) -> Result<(), AppError> {
        let query = format!(
            r#"MATCH (n {{qualified_name: '{}'}})-[:{}]->(chunk:{})
            DETACH DELETE chunk"#,
            escape_cypher_string(parent_qualified_name),
            RelationshipType::HasSummaryChunk.as_str(),
            NodeType::SummaryChunk.as_str()
        );

        // Ignore errors if no chunks exist
        let _ = self.falkordb_client.query(graph_name, &query);

        Ok(())
    }

    /// Create SummaryChunk node(s) and connect to the parent
    /// Uses recursive chunking for long sections (>512 tokens)
    async fn create_summary_chunk(
        &self,
        graph_name: &str,
        parent_qualified_name: &str,
        section: &SummarySection,
        embedding_model: Option<&str>,
    ) -> Result<usize, AppError> {
        let now = Utc::now().timestamp();
        let splitter = ChunkSplitter::new();

        // Split content if too long (>512 tokens)
        let chunk_results = splitter.split_if_needed(&section.content);
        let chunks_created = chunk_results.len();

        for chunk_result in chunk_results {
            // Generate qualified name with sub_index if it's a sub-chunk
            let chunk_qualified_name = if chunk_result.is_sub_chunk {
                format!(
                    "{}#chunk_{}_{}_sub_{}",
                    parent_qualified_name,
                    section.section_type.as_str(),
                    section.chunk_index,
                    chunk_result.sub_index
                )
            } else {
                format!(
                    "{}#chunk_{}_{}",
                    parent_qualified_name,
                    section.section_type.as_str(),
                    section.chunk_index
                )
            };

            let model_clause = embedding_model
                .map(|m| format!(", embedding_model: '{}'", escape_cypher_string(m)))
                .unwrap_or_default();

            // Create chunk node with recursive chunking fields
            let query = format!(
                r#"MATCH (parent {{qualified_name: '{}'}})
                CREATE (chunk:{} {{
                    qualified_name: '{}',
                    parent_qualified_name: '{}',
                    chunk_index: {},
                    chunk_type: '{}',
                    content: '{}',
                    sub_index: {},
                    is_sub_chunk: {},
                    total_sub_chunks: {},
                    has_overlap: {},
                    indexed_at: {}{}
                }})
                CREATE (parent)-[:{}]->(chunk)
                RETURN chunk"#,
                escape_cypher_string(parent_qualified_name),
                NodeType::SummaryChunk.as_str(),
                escape_cypher_string(&chunk_qualified_name),
                escape_cypher_string(parent_qualified_name),
                section.chunk_index,
                section.section_type.as_str(),
                escape_cypher_string(&chunk_result.content),
                chunk_result.sub_index,
                chunk_result.is_sub_chunk,
                chunk_result.total_sub_chunks,
                chunk_result.has_overlap,
                now,
                model_clause,
                RelationshipType::HasSummaryChunk.as_str()
            );

            self.falkordb_client
                .query(graph_name, &query)
                .map_err(|e| AppError::InternalError(format!(
                    "Failed to create summary chunk: {}", e
                )))?;
        }

        Ok(chunks_created)
    }

    /// Get all SummaryChunk nodes for an entity
    pub async fn get_summary_chunks(
        &self,
        project_id: &str,
        qualified_name: &str,
    ) -> Result<Vec<SummaryChunkInfo>, AppError> {
        let graph_name = get_graph_name(project_id);

        let query = format!(
            r#"MATCH (n {{qualified_name: '{}'}})-[:{}]->(chunk:{})
            RETURN chunk.qualified_name, chunk.chunk_index, chunk.chunk_type, chunk.content
            ORDER BY chunk.chunk_index"#,
            escape_cypher_string(qualified_name),
            RelationshipType::HasSummaryChunk.as_str(),
            NodeType::SummaryChunk.as_str()
        );

        let result = self.falkordb_client
            .query_with_stats(&graph_name, &query)
            .map_err(|e| AppError::InternalError(format!(
                "Failed to get summary chunks: {}", e
            )))?;

        let mut chunks = Vec::new();
        for row in result.data.iter().skip(1) { // Skip header
            if row.len() >= 4 {
                chunks.push(SummaryChunkInfo {
                    qualified_name: row[0].clone(),
                    chunk_index: row[1].parse().unwrap_or(0),
                    chunk_type: row[2].clone(),
                    content: row[3].clone(),
                });
            }
        }

        Ok(chunks)
    }

    /// Count summary chunks for an entity
    pub async fn count_summary_chunks(
        &self,
        project_id: &str,
        qualified_name: &str,
    ) -> Result<usize, AppError> {
        let graph_name = get_graph_name(project_id);

        let query = format!(
            r#"MATCH (n {{qualified_name: '{}'}})-[:{}]->(chunk:{})
            RETURN count(chunk)"#,
            escape_cypher_string(qualified_name),
            RelationshipType::HasSummaryChunk.as_str(),
            NodeType::SummaryChunk.as_str()
        );

        let result = self.falkordb_client
            .query_with_stats(&graph_name, &query)
            .map_err(|e| AppError::InternalError(format!(
                "Failed to count summary chunks: {}", e
            )))?;

        if let Some(row) = result.data.get(1) { // Skip header
            if let Some(count_str) = row.first() {
                return Ok(count_str.parse().unwrap_or(0));
            }
        }

        Ok(0)
    }
}

/// Information about a SummaryChunk node
#[derive(Debug, Clone)]
pub struct SummaryChunkInfo {
    pub qualified_name: String,
    pub chunk_index: i32,
    pub chunk_type: String,
    pub content: String,
}

/// Escape special characters for Cypher string
fn escape_cypher_string(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('\'', "\\'")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_escape_cypher_string() {
        assert_eq!(escape_cypher_string("test"), "test");
        assert_eq!(escape_cypher_string("it's"), "it\\'s");
        assert_eq!(escape_cypher_string("line\nbreak"), "line\\nbreak");
        assert_eq!(escape_cypher_string("quote\"test"), "quote\\\"test");
    }

    #[test]
    fn test_chunk_qualified_name_format() {
        let parent = "com.example.MyClass";
        let section_type = "overview";
        let chunk_index = 0;
        let expected = "com.example.MyClass#chunk_overview_0";

        let result = format!("{}#chunk_{}_{}", parent, section_type, chunk_index);
        assert_eq!(result, expected);
    }
}
