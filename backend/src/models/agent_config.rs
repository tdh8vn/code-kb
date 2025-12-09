//! Agent configuration model (P9-010)
//!
//! Stores project-level agent configuration including:
//! - Agent.md content (system prompt for AI agent)
//! - Features raw text (for bulk import)
//! - Parsed features JSON

use serde::{Deserialize, Serialize};

/// Agent configuration for a project
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentConfig {
    /// Project ID
    pub project_id: String,
    /// Agent.md content (markdown format)
    pub agent_md_content: Option<String>,
    /// Features raw text (indented format for bulk import)
    pub features_raw: Option<String>,
    /// Creation timestamp
    pub created_at: i64,
    /// Last update timestamp
    pub updated_at: i64,
}

/// Request to create or update agent configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateAgentConfigRequest {
    /// Agent.md content (markdown format)
    pub agent_md_content: Option<String>,
    /// Features raw text (indented format)
    pub features_raw: Option<String>,
}

/// Response for agent configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentConfigResponse {
    /// Project ID
    pub project_id: String,
    /// Agent.md content (markdown format)
    pub agent_md_content: Option<String>,
    /// Features raw text (indented format)
    pub features_raw: Option<String>,
    /// Creation timestamp
    pub created_at: i64,
    /// Last update timestamp
    pub updated_at: i64,
}

impl From<AgentConfig> for AgentConfigResponse {
    fn from(config: AgentConfig) -> Self {
        AgentConfigResponse {
            project_id: config.project_id,
            agent_md_content: config.agent_md_content,
            features_raw: config.features_raw,
            created_at: config.created_at,
            updated_at: config.updated_at,
        }
    }
}

/// Default agent.md template
pub const DEFAULT_AGENT_MD: &str = r#"# Project Agent Configuration

## Overview
Describe your project's purpose, architecture, and key components here.

## Tech Stack
- Language:
- Framework:
- Database:

## Business Domains
List the main business domains/features:
1.
2.
3.

## Coding Conventions
-
-

## Important Notes
-
"#;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_agent_config_response_from() {
        let config = AgentConfig {
            project_id: "test-project".to_string(),
            agent_md_content: Some("# Test".to_string()),
            features_raw: Some("AUTH - Auth".to_string()),
            created_at: 1700000000,
            updated_at: 1700000100,
        };

        let response: AgentConfigResponse = config.into();
        assert_eq!(response.project_id, "test-project");
        assert_eq!(response.agent_md_content, Some("# Test".to_string()));
        assert_eq!(response.features_raw, Some("AUTH - Auth".to_string()));
    }

    #[test]
    fn test_default_agent_md() {
        assert!(DEFAULT_AGENT_MD.contains("# Project Agent Configuration"));
        assert!(DEFAULT_AGENT_MD.contains("## Overview"));
        assert!(DEFAULT_AGENT_MD.contains("## Tech Stack"));
    }
}
