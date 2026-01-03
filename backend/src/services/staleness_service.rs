//! Staleness Detection Service (P5-025)
//!
//! This module provides staleness detection for system prompts by tracking
//! codebase changes and determining when prompts need regeneration.

use serde::{Deserialize, Serialize};
use sqlx::MySqlPool;

use crate::db::falkordb::FalkorDBClient;
use crate::db::graph_schema::get_graph_name;
use crate::error::AppError;

// ============================================================================
// STALENESS TYPES
// ============================================================================

/// Codebase snapshot for staleness comparison
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CodebaseSnapshot {
    /// Total file count
    pub file_count: i64,
    /// Total class count
    pub class_count: i64,
    /// Total function count
    pub function_count: i64,
    /// Total package count
    pub package_count: i64,
    /// Timestamp of last indexing
    pub last_indexed_at: Option<String>,
    /// Hash of the snapshot
    pub hash: String,
}

impl CodebaseSnapshot {
    /// Calculate hash from counts
    pub fn calculate_hash(&self) -> String {
        use std::collections::hash_map::DefaultHasher;
        use std::hash::{Hash, Hasher};

        let mut hasher = DefaultHasher::new();
        self.file_count.hash(&mut hasher);
        self.class_count.hash(&mut hasher);
        self.function_count.hash(&mut hasher);
        self.package_count.hash(&mut hasher);
        if let Some(ref ts) = self.last_indexed_at {
            ts.hash(&mut hasher);
        }

        format!("{:x}", hasher.finish())
    }
}

/// Staleness check result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StalenessCheckResult {
    /// Is the prompt stale?
    pub is_stale: bool,
    /// Staleness level (None, Low, Medium, High)
    pub staleness_level: StalenessLevel,
    /// Reason for staleness
    pub reason: Option<String>,
    /// Detailed changes if stale
    pub changes: Option<CodebaseChanges>,
    /// Recommendation
    pub recommendation: Option<String>,
}

/// Level of staleness
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum StalenessLevel {
    /// Prompt is up to date
    None,
    /// Minor changes (< 5% change)
    Low,
    /// Moderate changes (5-20% change)
    Medium,
    /// Significant changes (> 20% change)
    High,
}

/// Detailed changes between snapshots
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CodebaseChanges {
    /// File count change (positive = added, negative = removed)
    pub file_delta: i64,
    /// Class count change
    pub class_delta: i64,
    /// Function count change
    pub function_delta: i64,
    /// Package count change
    pub package_delta: i64,
    /// Percentage of change
    pub change_percentage: f32,
}

// ============================================================================
// STALENESS SERVICE
// ============================================================================

/// Staleness detection service
#[derive(Clone)]
pub struct StalenessService {
    db_pool: MySqlPool,
    falkordb_client: FalkorDBClient,
}

impl StalenessService {
    /// Create a new StalenessService
    pub fn new(db_pool: MySqlPool, falkordb_client: FalkorDBClient) -> Self {
        Self {
            db_pool,
            falkordb_client,
        }
    }

    /// Get current codebase snapshot
    pub async fn get_current_snapshot(
        &self,
        project_id: &str,
    ) -> Result<CodebaseSnapshot, AppError> {
        let graph_name = get_graph_name(project_id);

        // Get file count
        let file_count = self.count_nodes(&graph_name, "File", project_id).await?;

        // Get class count
        let class_count = self.count_nodes(&graph_name, "Class", project_id).await?;

        // Get function count
        let function_count = self.count_functions(&graph_name, project_id).await?;

        // Get package count
        let package_count = self.count_nodes(&graph_name, "Package", project_id).await?;

        // Get last indexing timestamp
        let last_indexed_at = self.get_last_indexing_time(project_id).await?;

        let mut snapshot = CodebaseSnapshot {
            file_count,
            class_count,
            function_count,
            package_count,
            last_indexed_at,
            hash: String::new(),
        };

        snapshot.hash = snapshot.calculate_hash();

        Ok(snapshot)
    }

    /// Check if a prompt is stale
    pub async fn check_staleness(
        &self,
        project_id: &str,
        prompt_hash: Option<&str>,
        prompt_snapshot: Option<&CodebaseSnapshot>,
    ) -> Result<StalenessCheckResult, AppError> {
        // Get current snapshot
        let current = self.get_current_snapshot(project_id).await?;

        // If no previous hash, can't determine staleness
        let old_hash = match prompt_hash {
            Some(h) => h,
            None => {
                return Ok(StalenessCheckResult {
                    is_stale: false,
                    staleness_level: StalenessLevel::None,
                    reason: Some("No previous snapshot to compare".to_string()),
                    changes: None,
                    recommendation: None,
                });
            }
        };

        // Compare hashes
        if old_hash == current.hash {
            return Ok(StalenessCheckResult {
                is_stale: false,
                staleness_level: StalenessLevel::None,
                reason: None,
                changes: None,
                recommendation: None,
            });
        }

        // Calculate detailed changes if we have old snapshot
        let changes = if let Some(old) = prompt_snapshot {
            let file_delta = current.file_count - old.file_count;
            let class_delta = current.class_count - old.class_count;
            let function_delta = current.function_count - old.function_count;
            let package_delta = current.package_count - old.package_count;

            // Calculate total change percentage
            let old_total = (old.file_count + old.class_count + old.function_count) as f32;
            let total_delta = (file_delta.abs() + class_delta.abs() + function_delta.abs()) as f32;
            let change_percentage = if old_total > 0.0 {
                (total_delta / old_total) * 100.0
            } else {
                100.0
            };

            Some(CodebaseChanges {
                file_delta,
                class_delta,
                function_delta,
                package_delta,
                change_percentage,
            })
        } else {
            None
        };

        // Determine staleness level
        let (level, reason, recommendation) = if let Some(ref ch) = changes {
            if ch.change_percentage < 5.0 {
                (
                    StalenessLevel::Low,
                    format!(
                        "Minor changes detected: {:.1}% of codebase changed",
                        ch.change_percentage
                    ),
                    "Consider regenerating the prompt if changes affect core functionality".to_string(),
                )
            } else if ch.change_percentage < 20.0 {
                (
                    StalenessLevel::Medium,
                    format!(
                        "Moderate changes detected: {:.1}% of codebase changed",
                        ch.change_percentage
                    ),
                    "Recommended to regenerate the system prompt to reflect current codebase".to_string(),
                )
            } else {
                (
                    StalenessLevel::High,
                    format!(
                        "Significant changes detected: {:.1}% of codebase changed",
                        ch.change_percentage
                    ),
                    "Strongly recommended to regenerate the system prompt".to_string(),
                )
            }
        } else {
            (
                StalenessLevel::Medium,
                "Codebase has changed since prompt was created".to_string(),
                "Consider regenerating the system prompt".to_string(),
            )
        };

        Ok(StalenessCheckResult {
            is_stale: true,
            staleness_level: level,
            reason: Some(reason),
            changes,
            recommendation: Some(recommendation),
        })
    }

    /// Get detailed staleness report
    pub async fn get_staleness_report(
        &self,
        project_id: &str,
    ) -> Result<StalenessReport, AppError> {
        // Get current snapshot
        let current_snapshot = self.get_current_snapshot(project_id).await?;

        // Get prompt info
        let prompt_info = self.get_prompt_info(project_id).await?;

        // Check staleness
        let staleness = if let Some(ref info) = prompt_info {
            self.check_staleness(
                project_id,
                Some(&info.codebase_hash),
                info.snapshot.as_ref(),
            )
            .await?
        } else {
            StalenessCheckResult {
                is_stale: false,
                staleness_level: StalenessLevel::None,
                reason: Some("No system prompt found".to_string()),
                changes: None,
                recommendation: Some("Create a system prompt for this project".to_string()),
            }
        };

        Ok(StalenessReport {
            project_id: project_id.to_string(),
            current_snapshot,
            prompt_info,
            staleness,
        })
    }

    // =========================================================================
    // HELPER METHODS
    // =========================================================================

    /// Count nodes of a specific type
    async fn count_nodes(
        &self,
        graph_name: &str,
        node_type: &str,
        _project_id: &str,
    ) -> Result<i64, AppError> {
        // Note: tenant_id filter removed - graph-per-tenant isolation via graph_name
        // Schema V2: File and Package are structural nodes, Class is DefinitionNode
        let query = match node_type {
            // Structural nodes keep their original labels
            "File" | "Package" | "Folder" | "Project" => {
                format!("MATCH (n:{}) RETURN count(n) as count", node_type)
            }
            // Code entity nodes use DefinitionNode with definition_type property
            _ => {
                format!(
                    "MATCH (n:DefinitionNode {{definition_type: '{}'}}) RETURN count(n) as count",
                    node_type
                )
            }
        };

        let result = self
            .falkordb_client
            .query_with_stats(graph_name, &query)
            .map_err(|e| AppError::InternalError(format!("Failed to count {}: {}", node_type, e)))?;

        Ok(parse_count(&result.data))
    }

    /// Count functions (Function + Method)
    async fn count_functions(&self, graph_name: &str, _project_id: &str) -> Result<i64, AppError> {
        // Note: tenant_id filter removed - graph-per-tenant isolation via graph_name
        // Schema V2: Using DefinitionNode with definition_type property
        let query = "MATCH (n:DefinitionNode) WHERE n.definition_type IN ['Function', 'Method'] RETURN count(n) as count";

        let result = self
            .falkordb_client
            .query_with_stats(graph_name, query)
            .map_err(|e| AppError::InternalError(format!("Failed to count functions: {}", e)))?;

        Ok(parse_count(&result.data))
    }

    /// Get last indexing timestamp
    async fn get_last_indexing_time(&self, project_id: &str) -> Result<Option<String>, AppError> {
        let result: Option<(Option<chrono::DateTime<chrono::Utc>>,)> = sqlx::query_as(
            r#"
            SELECT completed_at
            FROM indexing_jobs
            WHERE project_id = ? AND status = 'completed'
            ORDER BY completed_at DESC
            LIMIT 1
            "#,
        )
        .bind(project_id)
        .fetch_optional(&self.db_pool)
        .await
        .map_err(|e| AppError::Database(format!("Failed to get indexing time: {}", e)))?;

        Ok(result.and_then(|r| r.0.map(|dt| dt.to_rfc3339())))
    }

    /// Get prompt info for staleness check
    async fn get_prompt_info(&self, project_id: &str) -> Result<Option<PromptInfo>, AppError> {
        let result: Option<(String, Option<String>)> = sqlx::query_as(
            r#"
            SELECT id, codebase_hash
            FROM project_system_prompts
            WHERE project_id = ? AND is_active = TRUE
            ORDER BY created_at DESC
            LIMIT 1
            "#,
        )
        .bind(project_id)
        .fetch_optional(&self.db_pool)
        .await
        .map_err(|e| AppError::Database(format!("Failed to get prompt info: {}", e)))?;

        Ok(result.map(|(id, hash)| PromptInfo {
            prompt_id: id,
            codebase_hash: hash.unwrap_or_default(),
            snapshot: None, // Would need to store this
        }))
    }
}

// ============================================================================
// STALENESS REPORT
// ============================================================================

/// Complete staleness report
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StalenessReport {
    /// Project ID
    pub project_id: String,
    /// Current codebase snapshot
    pub current_snapshot: CodebaseSnapshot,
    /// Prompt info (if exists)
    pub prompt_info: Option<PromptInfo>,
    /// Staleness check result
    pub staleness: StalenessCheckResult,
}

/// Prompt information for staleness
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PromptInfo {
    /// Prompt ID
    pub prompt_id: String,
    /// Hash when prompt was created/updated
    pub codebase_hash: String,
    /// Snapshot when prompt was created (optional)
    pub snapshot: Option<CodebaseSnapshot>,
}

// ============================================================================
// HELPER FUNCTIONS
// ============================================================================

/// Escape special characters for Cypher string
fn escape_cypher_string(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('\'', "\\'")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
}

/// Parse count from query result
fn parse_count(data: &[Vec<String>]) -> i64 {
    data.iter()
        .nth(1) // Skip header row
        .and_then(|row| row.first())
        .and_then(|s| s.parse::<i64>().ok())
        .unwrap_or(0)
}

// ============================================================================
// TESTS
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_codebase_snapshot_hash() {
        let snapshot1 = CodebaseSnapshot {
            file_count: 100,
            class_count: 50,
            function_count: 200,
            package_count: 10,
            last_indexed_at: Some("2024-01-01T00:00:00Z".to_string()),
            hash: String::new(),
        };

        let snapshot2 = CodebaseSnapshot {
            file_count: 100,
            class_count: 50,
            function_count: 200,
            package_count: 10,
            last_indexed_at: Some("2024-01-01T00:00:00Z".to_string()),
            hash: String::new(),
        };

        let snapshot3 = CodebaseSnapshot {
            file_count: 101, // Changed
            class_count: 50,
            function_count: 200,
            package_count: 10,
            last_indexed_at: Some("2024-01-01T00:00:00Z".to_string()),
            hash: String::new(),
        };

        assert_eq!(snapshot1.calculate_hash(), snapshot2.calculate_hash());
        assert_ne!(snapshot1.calculate_hash(), snapshot3.calculate_hash());
    }

    #[test]
    fn test_staleness_level() {
        let low = StalenessLevel::Low;
        let medium = StalenessLevel::Medium;
        let high = StalenessLevel::High;

        assert_ne!(low, medium);
        assert_ne!(medium, high);
    }
}
