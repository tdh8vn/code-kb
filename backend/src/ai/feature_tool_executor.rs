//! Feature Tool Executor (P5-023)
//!
//! Executes feature discovery tools called by the LLM during enrichment.
//! Connects tool calls to the FeatureService and FeatureEmbeddingService.

use std::sync::Arc;
use log::{debug, warn};
use serde_json::json;

use crate::error::AppError;
use crate::models::FeatureResponse;
use crate::services::{FeatureEmbeddingService, FeatureService};
use super::{
    feature_tools::{
        FeatureDetails, FeatureSummary, GetFeatureDetailsArgs, ListFeaturesArgs,
        SearchFeaturesArgs,
    },
    ToolCall, ToolResult,
};

/// Executor for feature discovery tools
///
/// Handles execution of:
/// - search_features: Semantic search via embeddings
/// - list_features: List features in hierarchy
/// - get_feature_details: Get full feature information
pub struct FeatureToolExecutor {
    feature_service: Arc<FeatureService>,
    embedding_service: Arc<FeatureEmbeddingService>,
}

impl FeatureToolExecutor {
    /// Create a new FeatureToolExecutor
    pub fn new(
        feature_service: Arc<FeatureService>,
        embedding_service: Arc<FeatureEmbeddingService>,
    ) -> Self {
        Self {
            feature_service,
            embedding_service,
        }
    }

    /// Execute a tool call and return the result
    ///
    /// # Arguments
    ///
    /// * `project_id` - Project ID (tenant) for feature queries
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
            "Executing tool '{}' with args: {}",
            tool_call.name,
            serde_json::to_string(&tool_call.arguments).unwrap_or_default()
        );

        let result = match tool_call.name.as_str() {
            "search_features" => self.execute_search_features(project_id, tool_call).await,
            "list_features" => self.execute_list_features(project_id, tool_call).await,
            "get_feature_details" => self.execute_get_feature_details(project_id, tool_call).await,
            unknown => {
                warn!("Unknown tool called: {}", unknown);
                Err(AppError::InternalError(format!(
                    "Unknown tool: {}",
                    unknown
                )))
            }
        };

        match result {
            Ok(content) => Ok(ToolResult::success(&tool_call.id, content)),
            Err(e) => {
                warn!("Tool execution failed: {:?}", e);
                Ok(ToolResult::error(&tool_call.id, format!("Error: {}", e)))
            }
        }
    }

    /// Execute search_features tool
    async fn execute_search_features(
        &self,
        project_id: &str,
        tool_call: &ToolCall,
    ) -> Result<String, AppError> {
        let args: SearchFeaturesArgs = tool_call.parse_arguments().map_err(|e| {
            AppError::InternalError(format!("Invalid search_features arguments: {}", e))
        })?;

        debug!(
            "search_features: query='{}', limit={}",
            args.query, args.limit
        );

        // Use embedding service for semantic search
        let results = self
            .embedding_service
            .search_features(project_id, &args.query, args.limit)
            .await?;

        // Convert to FeatureSummary
        let summaries: Vec<FeatureSummary> = results
            .into_iter()
            .map(|r| FeatureSummary {
                code: r.code,
                name: r.name,
                description: r.description,
                similarity: Some(r.similarity),
            })
            .collect();

        if summaries.is_empty() {
            Ok(json!({
                "message": "No features found matching the query",
                "query": args.query,
                "results": []
            })
            .to_string())
        } else {
            Ok(serde_json::to_string(&summaries)
                .unwrap_or_else(|_| "[]".to_string()))
        }
    }

    /// Execute list_features tool
    async fn execute_list_features(
        &self,
        project_id: &str,
        tool_call: &ToolCall,
    ) -> Result<String, AppError> {
        let args: ListFeaturesArgs = tool_call.parse_arguments().map_err(|e| {
            AppError::InternalError(format!("Invalid list_features arguments: {}", e))
        })?;

        debug!(
            "list_features: parent_code={:?}, limit={}",
            args.parent_code, args.limit
        );

        // Get all features from service
        let response = self
            .feature_service
            .list_features(project_id)
            .await?;

        // Filter by parent_code
        let filtered: Vec<&FeatureResponse> = response.features
            .iter()
            .filter(|f| f.parent_code == args.parent_code)
            .collect();

        // Convert to summaries with limit
        let summaries: Vec<FeatureSummary> = filtered
            .into_iter()
            .take(args.limit)
            .map(|f| FeatureSummary {
                code: f.code.clone(),
                name: f.name.clone(),
                description: f.description.clone(),
                similarity: None,
            })
            .collect();

        if summaries.is_empty() {
            let message = if args.parent_code.is_some() {
                "No child features found for the specified parent"
            } else {
                "No root-level features defined in this project"
            };
            Ok(json!({
                "message": message,
                "results": []
            })
            .to_string())
        } else {
            Ok(serde_json::to_string(&summaries)
                .unwrap_or_else(|_| "[]".to_string()))
        }
    }

    /// Execute get_feature_details tool
    async fn execute_get_feature_details(
        &self,
        project_id: &str,
        tool_call: &ToolCall,
    ) -> Result<String, AppError> {
        let args: GetFeatureDetailsArgs = tool_call.parse_arguments().map_err(|e| {
            AppError::InternalError(format!("Invalid get_feature_details arguments: {}", e))
        })?;

        debug!("get_feature_details: code='{}'", args.code);

        // Get feature from service
        let feature = self
            .feature_service
            .get_feature(project_id, &args.code)
            .await?;

        // Child count is available from feature.children
        let child_count = feature.children.len();

        let details = FeatureDetails {
            code: feature.code,
            name: feature.name,
            description: feature.description,
            keywords: feature.keywords,
            package_patterns: feature.package_patterns,
            parent_code: feature.parent_code,
            child_count,
        };

        Ok(serde_json::to_string(&details)
            .unwrap_or_else(|_| "{}".to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tool_result_success() {
        let result = ToolResult::success("call_123", r#"{"code": "FEAT-001"}"#);
        assert_eq!(result.tool_call_id, "call_123");
        assert!(result.success);
        assert!(result.content.contains("FEAT-001"));
    }

    #[test]
    fn test_tool_result_error() {
        let result = ToolResult::error("call_456", "Feature not found");
        assert_eq!(result.tool_call_id, "call_456");
        assert!(!result.success);
        assert!(result.content.contains("not found"));
    }
}
