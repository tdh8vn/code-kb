//! Node Discovery Tool Executor (P5-065)
//!
//! Executes node discovery tools called by the LLM during enrichment.
//! Connects tool calls to the NodeDiscoveryService.

use std::sync::Arc;
use log::{debug, warn};
use serde_json::json;

use crate::error::AppError;
use crate::services::NodeDiscoveryService;
use super::{
    node_discovery_models::{
        FindByImportArgs, GetNodeByFQNArgs, GetNodeByPathArgs, GetRelatedNodesArgs,
        ListMethodsArgs, RelationshipDirection, SearchByAnnotationArgs, SearchNodesArgs,
    },
    node_discovery_tools::is_node_discovery_tool,
    ToolCall, ToolResult,
};

/// Executor for node discovery tools
///
/// Handles execution of:
/// - search_nodes: Keyword search across all nodes
/// - get_node_by_fqn: Get node details by fully qualified name
/// - list_methods: List methods in a class or file
/// - get_node_by_path: Get all nodes defined in a file
/// - find_by_import: Find nodes matching import patterns
/// - get_related_nodes: Graph traversal for related nodes
/// - search_by_annotation: Find nodes by Java annotation
pub struct NodeDiscoveryToolExecutor {
    discovery_service: Arc<NodeDiscoveryService>,
}

impl NodeDiscoveryToolExecutor {
    /// Create a new NodeDiscoveryToolExecutor
    pub fn new(discovery_service: Arc<NodeDiscoveryService>) -> Self {
        Self { discovery_service }
    }

    /// Check if this executor handles the given tool
    pub fn handles_tool(tool_name: &str) -> bool {
        is_node_discovery_tool(tool_name)
    }

    /// Execute a tool call and return the result
    ///
    /// # Arguments
    ///
    /// * `project_id` - Project ID (tenant) for node queries
    /// * `tool_call` - The tool call from the LLM
    ///
    /// # Returns
    ///
    /// ToolResult with JSON content or error message
    pub async fn execute(
        &self,
        project_id: &str,
        tool_call: &ToolCall,
    ) -> Result<ToolResult, AppError> {
        debug!(
            "Executing node discovery tool '{}' with args: {}",
            tool_call.name,
            serde_json::to_string(&tool_call.arguments).unwrap_or_default()
        );

        let result = match tool_call.name.as_str() {
            "search_nodes" => self.execute_search_nodes(project_id, tool_call).await,
            "get_node_by_fqn" => self.execute_get_node_by_fqn(project_id, tool_call).await,
            "list_methods" => self.execute_list_methods(project_id, tool_call).await,
            "get_node_by_path" => self.execute_get_node_by_path(project_id, tool_call).await,
            "find_by_import" => self.execute_find_by_import(project_id, tool_call).await,
            "get_related_nodes" => self.execute_get_related_nodes(project_id, tool_call).await,
            "search_by_annotation" => {
                self.execute_search_by_annotation(project_id, tool_call).await
            }
            unknown => {
                warn!("Unknown node discovery tool: {}", unknown);
                Err(AppError::InternalError(format!(
                    "Unknown tool: {}",
                    unknown
                )))
            }
        };

        match result {
            Ok(content) => Ok(ToolResult::success(&tool_call.id, content)),
            Err(e) => {
                warn!("Node discovery tool execution failed: {:?}", e);
                Ok(ToolResult::error(&tool_call.id, format!("Error: {}", e)))
            }
        }
    }

    /// Execute search_nodes tool
    async fn execute_search_nodes(
        &self,
        project_id: &str,
        tool_call: &ToolCall,
    ) -> Result<String, AppError> {
        let args: SearchNodesArgs = tool_call.parse_arguments().map_err(|e| {
            AppError::InternalError(format!("Invalid search_nodes arguments: {}", e))
        })?;

        debug!(
            "search_nodes: query='{}', types={:?}, limit={}",
            args.query, args.node_types, args.limit
        );

        let nodes = self
            .discovery_service
            .search_nodes(
                project_id,
                &args.query,
                args.node_types,
                args.languages,
                args.limit.min(50),
            )
            .await?;

        if nodes.is_empty() {
            Ok(json!({
                "message": "No nodes found matching the query",
                "query": args.query,
                "nodes": [],
                "total_count": 0
            })
            .to_string())
        } else {
            Ok(json!({
                "nodes": nodes,
                "total_count": nodes.len()
            })
            .to_string())
        }
    }

    /// Execute get_node_by_fqn tool
    async fn execute_get_node_by_fqn(
        &self,
        project_id: &str,
        tool_call: &ToolCall,
    ) -> Result<String, AppError> {
        let args: GetNodeByFQNArgs = tool_call.parse_arguments().map_err(|e| {
            AppError::InternalError(format!("Invalid get_node_by_fqn arguments: {}", e))
        })?;

        debug!(
            "get_node_by_fqn: qualified_name='{}', include_relationships={}",
            args.qualified_name, args.include_relationships
        );

        let node = self
            .discovery_service
            .get_node_by_fqn(project_id, &args.qualified_name, args.include_relationships)
            .await?;

        match node {
            Some(details) => Ok(json!({ "node": details }).to_string()),
            None => Ok(json!({
                "message": format!("Node not found: {}", args.qualified_name),
                "node": null
            })
            .to_string()),
        }
    }

    /// Execute list_methods tool
    async fn execute_list_methods(
        &self,
        project_id: &str,
        tool_call: &ToolCall,
    ) -> Result<String, AppError> {
        let args: ListMethodsArgs = tool_call.parse_arguments().map_err(|e| {
            AppError::InternalError(format!("Invalid list_methods arguments: {}", e))
        })?;

        debug!(
            "list_methods: class_name={:?}, file_path={:?}, limit={}",
            args.class_name, args.file_path, args.limit
        );

        let methods = self
            .discovery_service
            .list_methods(
                project_id,
                args.class_name.as_deref(),
                args.file_path.as_deref(),
                args.visibility,
                args.limit.min(100),
            )
            .await?;

        if methods.is_empty() {
            let context = if let Some(cn) = &args.class_name {
                format!("class '{}'", cn)
            } else if let Some(fp) = &args.file_path {
                format!("file '{}'", fp)
            } else {
                "project".to_string()
            };
            Ok(json!({
                "message": format!("No methods found in {}", context),
                "methods": [],
                "total_count": 0
            })
            .to_string())
        } else {
            Ok(json!({
                "methods": methods,
                "total_count": methods.len()
            })
            .to_string())
        }
    }

    /// Execute get_node_by_path tool
    async fn execute_get_node_by_path(
        &self,
        project_id: &str,
        tool_call: &ToolCall,
    ) -> Result<String, AppError> {
        let args: GetNodeByPathArgs = tool_call.parse_arguments().map_err(|e| {
            AppError::InternalError(format!("Invalid get_node_by_path arguments: {}", e))
        })?;

        debug!(
            "get_node_by_path: file_path='{}', node_types={:?}",
            args.file_path, args.node_types
        );

        let nodes = self
            .discovery_service
            .get_nodes_by_path(project_id, &args.file_path, args.node_types)
            .await?;

        if nodes.is_empty() {
            Ok(json!({
                "message": format!("No nodes found in file '{}'", args.file_path),
                "file_path": args.file_path,
                "nodes": [],
                "total_count": 0
            })
            .to_string())
        } else {
            Ok(json!({
                "file_path": args.file_path,
                "nodes": nodes,
                "total_count": nodes.len()
            })
            .to_string())
        }
    }

    /// Execute find_by_import tool
    async fn execute_find_by_import(
        &self,
        project_id: &str,
        tool_call: &ToolCall,
    ) -> Result<String, AppError> {
        let args: FindByImportArgs = tool_call.parse_arguments().map_err(|e| {
            AppError::InternalError(format!("Invalid find_by_import arguments: {}", e))
        })?;

        debug!(
            "find_by_import: pattern='{}', exact_match={}",
            args.import_pattern, args.exact_match
        );

        let nodes = self
            .discovery_service
            .find_by_import(project_id, &args.import_pattern, args.exact_match)
            .await?;

        if nodes.is_empty() {
            Ok(json!({
                "message": format!("No nodes found matching import pattern '{}'", args.import_pattern),
                "import_pattern": args.import_pattern,
                "nodes": []
            })
            .to_string())
        } else {
            Ok(json!({
                "import_pattern": args.import_pattern,
                "nodes": nodes,
                "total_count": nodes.len()
            })
            .to_string())
        }
    }

    /// Execute get_related_nodes tool
    async fn execute_get_related_nodes(
        &self,
        project_id: &str,
        tool_call: &ToolCall,
    ) -> Result<String, AppError> {
        let args: GetRelatedNodesArgs = tool_call.parse_arguments().map_err(|e| {
            AppError::InternalError(format!("Invalid get_related_nodes arguments: {}", e))
        })?;

        let direction = RelationshipDirection::from_str(&args.direction);

        debug!(
            "get_related_nodes: qualified_name='{}', direction={:?}, depth={}",
            args.qualified_name, direction, args.depth
        );

        let relationships = self
            .discovery_service
            .get_related_nodes(
                project_id,
                &args.qualified_name,
                args.relationship_types,
                direction,
                args.depth.min(3),
            )
            .await?;

        if relationships.is_empty() {
            Ok(json!({
                "message": format!("No related nodes found for '{}'", args.qualified_name),
                "source_node": args.qualified_name,
                "relationships": []
            })
            .to_string())
        } else {
            Ok(json!({
                "source_node": args.qualified_name,
                "relationships": relationships,
                "total_count": relationships.len()
            })
            .to_string())
        }
    }

    /// Execute search_by_annotation tool
    async fn execute_search_by_annotation(
        &self,
        project_id: &str,
        tool_call: &ToolCall,
    ) -> Result<String, AppError> {
        let args: SearchByAnnotationArgs = tool_call.parse_arguments().map_err(|e| {
            AppError::InternalError(format!("Invalid search_by_annotation arguments: {}", e))
        })?;

        // Normalize annotation (ensure @ prefix for display)
        let normalized = if args.annotation.starts_with('@') {
            args.annotation.clone()
        } else {
            format!("@{}", args.annotation)
        };

        debug!(
            "search_by_annotation: annotation='{}', node_types={:?}",
            normalized, args.node_types
        );

        let nodes = self
            .discovery_service
            .search_by_annotation(project_id, &args.annotation, args.node_types)
            .await?;

        if nodes.is_empty() {
            Ok(json!({
                "message": format!("No nodes found with annotation '{}'", normalized),
                "annotation": normalized,
                "nodes": []
            })
            .to_string())
        } else {
            Ok(json!({
                "annotation": normalized,
                "nodes": nodes,
                "total_count": nodes.len()
            })
            .to_string())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_handles_tool() {
        assert!(NodeDiscoveryToolExecutor::handles_tool("search_nodes"));
        assert!(NodeDiscoveryToolExecutor::handles_tool("get_node_by_fqn"));
        assert!(NodeDiscoveryToolExecutor::handles_tool("list_methods"));
        assert!(NodeDiscoveryToolExecutor::handles_tool("get_node_by_path"));
        assert!(NodeDiscoveryToolExecutor::handles_tool("find_by_import"));
        assert!(NodeDiscoveryToolExecutor::handles_tool("get_related_nodes"));
        assert!(NodeDiscoveryToolExecutor::handles_tool("search_by_annotation"));

        // Feature tools should not be handled
        assert!(!NodeDiscoveryToolExecutor::handles_tool("search_features"));
        assert!(!NodeDiscoveryToolExecutor::handles_tool("list_features"));
        assert!(!NodeDiscoveryToolExecutor::handles_tool("unknown_tool"));
    }
}
