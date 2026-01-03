//! Related Nodes Service
//!
//! Provides graph traversal to find related nodes (calls, dependencies, usages).

use log::debug;

use crate::db::falkordb::FalkorDBClient;
use crate::db::graph_schema::get_graph_name;
use crate::error::AppError;

use super::schemas::{
    GetRelatedNodesRequest, GetRelatedNodesResponse, NodeSummary,
    RelatedNode, RelationshipGroups, to_relative_path,
};

/// Related Nodes Service
///
/// Traverses the code graph to find nodes related to a given entity
/// through various relationships (calls, uses_type, imports, etc.)
#[derive(Clone)]
pub struct RelatedNodesService {
    falkordb_client: FalkorDBClient,
}

impl RelatedNodesService {
    pub fn new(falkordb_client: FalkorDBClient) -> Self {
        Self { falkordb_client }
    }

    /// Get related nodes for a given qualified name
    pub fn get_related_nodes(
        &self,
        project_id: &str,
        request: GetRelatedNodesRequest,
    ) -> Result<GetRelatedNodesResponse, AppError> {
        let graph_name = get_graph_name(project_id);

        // First, get the source node
        let source_node = self.get_node_by_qname(&graph_name, &request.qualified_name)?;

        // Determine which relationships to fetch
        let relationship_types = if request.relationship_types.is_empty() {
            vec![
                "calls".to_string(),
                "called_by".to_string(),
                "uses_type".to_string(),
                "used_by_type".to_string(),
                "imports".to_string(),
                "imported_by".to_string(),
            ]
        } else {
            request.relationship_types.clone()
        };

        // Fetch related nodes for each relationship type
        let mut relationships = RelationshipGroups::default();

        for rel_type in relationship_types {
            let related = match rel_type.as_str() {
                "calls" => self.get_calls(&graph_name, &request.qualified_name, request.depth, request.limit)?,
                "called_by" => self.get_called_by(&graph_name, &request.qualified_name, request.depth, request.limit)?,
                "uses_type" => self.get_uses_type(&graph_name, &request.qualified_name, request.limit)?,
                "used_by_type" => self.get_used_by_type(&graph_name, &request.qualified_name, request.limit)?,
                "imports" => self.get_imports(&graph_name, &request.qualified_name, request.limit)?,
                "imported_by" => self.get_imported_by(&graph_name, &request.qualified_name, request.limit)?,
                _ => Vec::new(),
            };

            match rel_type.as_str() {
                "calls" => relationships.calls = related,
                "called_by" => relationships.called_by = related,
                "uses_type" => relationships.uses_type = related,
                "used_by_type" => relationships.used_by_type = related,
                "imports" => relationships.imports = related,
                "imported_by" => relationships.imported_by = related,
                _ => {}
            }
        }

        Ok(GetRelatedNodesResponse {
            node: source_node,
            relationships,
        })
    }

    /// Get a node by its qualified name
    fn get_node_by_qname(&self, graph_name: &str, qualified_name: &str) -> Result<NodeSummary, AppError> {
        let escaped_qname = escape_cypher_string(qualified_name);

        let query = format!(
            r#"MATCH (n:DefinitionNode {{qualified_name: '{}'}})
               RETURN n.qualified_name, n.name, n.definition_type, n.file_path,
                      COALESCE(n.description, n.summary, '') as description"#,
            escaped_qname
        );

        let result = self.falkordb_client
            .query_with_stats(graph_name, &query)
            .map_err(|e| AppError::DatabaseError(format!("FalkorDB query failed: {}", e)))?;

        // Parse first result
        let row = result.data.get(1)
            .ok_or_else(|| AppError::NotFound(format!("Node not found: {}", qualified_name)))?;

        if row.len() < 5 {
            return Err(AppError::NotFound(format!("Node not found: {}", qualified_name)));
        }

        let file_path = row.get(3).cloned().unwrap_or_default();
        Ok(NodeSummary {
            qualified_name: row.get(0).cloned().unwrap_or_default(),
            name: row.get(1).cloned().unwrap_or_default(),
            node_type: row.get(2).cloned().unwrap_or_default(),
            file_path: to_relative_path(&file_path),
            description: row.get(4).and_then(|s| {
                if s.is_empty() { None } else { Some(s.clone()) }
            }),
        })
    }

    /// Get nodes that this node calls (outgoing CALLS relationships)
    fn get_calls(
        &self,
        graph_name: &str,
        qualified_name: &str,
        depth: usize,
        limit: usize,
    ) -> Result<Vec<RelatedNode>, AppError> {
        let escaped_qname = escape_cypher_string(qualified_name);
        let max_depth = depth.min(3);

        let query = format!(
            r#"MATCH (source:DefinitionNode {{qualified_name: '{}'}})
                     -[:CALLS*1..{}]->(target:DefinitionNode)
               WITH DISTINCT target,
                    length(shortestPath((source)-[:CALLS*]->(target))) as depth
               WHERE source <> target
               RETURN target.qualified_name, target.name, target.definition_type,
                      target.file_path, COALESCE(target.description, target.summary, ''),
                      depth
               ORDER BY depth, target.name
               LIMIT {}"#,
            escaped_qname, max_depth, limit
        );

        self.execute_related_query(graph_name, &query)
    }

    /// Get nodes that call this node (incoming CALLS relationships)
    fn get_called_by(
        &self,
        graph_name: &str,
        qualified_name: &str,
        depth: usize,
        limit: usize,
    ) -> Result<Vec<RelatedNode>, AppError> {
        let escaped_qname = escape_cypher_string(qualified_name);
        let max_depth = depth.min(3);

        let query = format!(
            r#"MATCH (caller:DefinitionNode)-[:CALLS*1..{}]->
                     (target:DefinitionNode {{qualified_name: '{}'}})
               WITH DISTINCT caller,
                    length(shortestPath((caller)-[:CALLS*]->(target))) as depth
               WHERE caller <> target
               RETURN caller.qualified_name, caller.name, caller.definition_type,
                      caller.file_path, COALESCE(caller.description, caller.summary, ''),
                      depth
               ORDER BY depth, caller.name
               LIMIT {}"#,
            max_depth, escaped_qname, limit
        );

        self.execute_related_query(graph_name, &query)
    }

    /// Get types that this node uses
    fn get_uses_type(
        &self,
        graph_name: &str,
        qualified_name: &str,
        limit: usize,
    ) -> Result<Vec<RelatedNode>, AppError> {
        let escaped_qname = escape_cypher_string(qualified_name);

        let query = format!(
            r#"MATCH (source:DefinitionNode {{qualified_name: '{}'}})
                     -[:USES_TYPE]->(used_type:DefinitionNode)
               RETURN used_type.qualified_name, used_type.name, used_type.definition_type,
                      used_type.file_path, COALESCE(used_type.description, used_type.summary, ''),
                      1 as depth
               LIMIT {}"#,
            escaped_qname, limit
        );

        self.execute_related_query(graph_name, &query)
    }

    /// Get nodes that use this type
    fn get_used_by_type(
        &self,
        graph_name: &str,
        qualified_name: &str,
        limit: usize,
    ) -> Result<Vec<RelatedNode>, AppError> {
        let escaped_qname = escape_cypher_string(qualified_name);

        let query = format!(
            r#"MATCH (user:DefinitionNode)-[:USES_TYPE]->
                     (target:DefinitionNode {{qualified_name: '{}'}})
               RETURN user.qualified_name, user.name, user.definition_type,
                      user.file_path, COALESCE(user.description, user.summary, ''),
                      1 as depth
               LIMIT {}"#,
            escaped_qname, limit
        );

        self.execute_related_query(graph_name, &query)
    }

    /// Get modules/packages that this node imports
    fn get_imports(
        &self,
        graph_name: &str,
        qualified_name: &str,
        limit: usize,
    ) -> Result<Vec<RelatedNode>, AppError> {
        let escaped_qname = escape_cypher_string(qualified_name);

        let query = format!(
            r#"MATCH (source:DefinitionNode {{qualified_name: '{}'}})
                     -[:IMPORTS]->(imported:DefinitionNode)
               RETURN imported.qualified_name, imported.name, imported.definition_type,
                      imported.file_path, COALESCE(imported.description, imported.summary, ''),
                      1 as depth
               LIMIT {}"#,
            escaped_qname, limit
        );

        self.execute_related_query(graph_name, &query)
    }

    /// Get nodes that import this module/package
    fn get_imported_by(
        &self,
        graph_name: &str,
        qualified_name: &str,
        limit: usize,
    ) -> Result<Vec<RelatedNode>, AppError> {
        let escaped_qname = escape_cypher_string(qualified_name);

        let query = format!(
            r#"MATCH (importer:DefinitionNode)-[:IMPORTS]->
                     (target:DefinitionNode {{qualified_name: '{}'}})
               RETURN importer.qualified_name, importer.name, importer.definition_type,
                      importer.file_path, COALESCE(importer.description, importer.summary, ''),
                      1 as depth
               LIMIT {}"#,
            escaped_qname, limit
        );

        self.execute_related_query(graph_name, &query)
    }

    /// Execute a related nodes query and parse results
    fn execute_related_query(
        &self,
        graph_name: &str,
        query: &str,
    ) -> Result<Vec<RelatedNode>, AppError> {
        debug!("Executing related nodes query");

        let result = self.falkordb_client
            .query_with_stats(graph_name, query)
            .map_err(|e| AppError::DatabaseError(format!("FalkorDB query failed: {}", e)))?;

        let mut related = Vec::new();

        // Parse results (skip header row)
        for row in result.data.iter().skip(1) {
            if row.len() >= 6 {
                let file_path = row.get(3).cloned().unwrap_or_default();
                related.push(RelatedNode {
                    qualified_name: row.get(0).cloned().unwrap_or_default(),
                    name: row.get(1).cloned().unwrap_or_default(),
                    node_type: row.get(2).cloned().unwrap_or_default(),
                    file_path: to_relative_path(&file_path),
                    description: row.get(4).and_then(|s| {
                        if s.is_empty() { None } else { Some(s.clone()) }
                    }),
                    depth: row.get(5)
                        .and_then(|s| s.parse().ok())
                        .unwrap_or(1),
                });
            }
        }

        Ok(related)
    }
}

/// Escape string for Cypher query
fn escape_cypher_string(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('\'', "\\'")
        .replace('"', "\\\"")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_escape_cypher_string() {
        assert_eq!(escape_cypher_string("test"), "test");
        assert_eq!(escape_cypher_string("it's"), "it\\'s");
        assert_eq!(escape_cypher_string("path\\to\\file"), "path\\\\to\\\\file");
    }
}
