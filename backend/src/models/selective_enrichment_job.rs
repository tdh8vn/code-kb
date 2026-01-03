//! Selective Enrichment Job models
//!
//! Models for tracking selective enrichment jobs that run individual classification
//! templates or enrichment rules on subsets of entities after initial project enrichment.

use serde::{Deserialize, Serialize};
use sqlx::FromRow;

// ============================================================================
// JOB TYPE ENUM
// ============================================================================

/// Type of selective enrichment job
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SelectiveJobType {
    /// Run a specific classification template
    ClassificationTemplate,
    /// Run a specific enrichment rule
    EnrichmentRule,
    /// Re-run all enrichment (classification + enrichment)
    All,
}

impl std::fmt::Display for SelectiveJobType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SelectiveJobType::ClassificationTemplate => write!(f, "classification_template"),
            SelectiveJobType::EnrichmentRule => write!(f, "enrichment_rule"),
            SelectiveJobType::All => write!(f, "all"),
        }
    }
}

impl std::str::FromStr for SelectiveJobType {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "classification_template" => Ok(SelectiveJobType::ClassificationTemplate),
            "enrichment_rule" => Ok(SelectiveJobType::EnrichmentRule),
            "all" => Ok(SelectiveJobType::All),
            _ => Err(format!("Invalid job type: {}", s)),
        }
    }
}

// ============================================================================
// JOB STATUS ENUM
// ============================================================================

/// Status of a selective enrichment job
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SelectiveJobStatus {
    /// Job is queued, waiting to start
    Pending,
    /// Job is currently running
    Running,
    /// Job completed successfully
    Completed,
    /// Job failed with an error
    Failed,
    /// Job was cancelled by user
    Cancelled,
}

impl std::fmt::Display for SelectiveJobStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SelectiveJobStatus::Pending => write!(f, "pending"),
            SelectiveJobStatus::Running => write!(f, "running"),
            SelectiveJobStatus::Completed => write!(f, "completed"),
            SelectiveJobStatus::Failed => write!(f, "failed"),
            SelectiveJobStatus::Cancelled => write!(f, "cancelled"),
        }
    }
}

impl std::str::FromStr for SelectiveJobStatus {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "pending" => Ok(SelectiveJobStatus::Pending),
            "running" => Ok(SelectiveJobStatus::Running),
            "completed" => Ok(SelectiveJobStatus::Completed),
            "failed" => Ok(SelectiveJobStatus::Failed),
            "cancelled" => Ok(SelectiveJobStatus::Cancelled),
            _ => Err(format!("Invalid job status: {}", s)),
        }
    }
}

// ============================================================================
// DATABASE ROW MODEL
// ============================================================================

/// Database row for selective_enrichment_jobs table
#[derive(Debug, Clone, FromRow)]
pub struct SelectiveEnrichmentJobRow {
    pub id: String,
    pub project_id: String,
    pub job_type: String,
    pub template_id: Option<String>,
    pub rule_id: Option<String>,
    pub filter_node_types: Option<String>,       // JSON array
    pub filter_file_paths: Option<String>,       // JSON array
    pub filter_qualified_names: Option<String>,  // JSON array
    pub force_override: bool,
    pub dry_run: bool,
    pub status: String,
    pub total_entities: i32,
    pub processed_entities: i32,
    pub enriched_entities: i32,
    pub skipped_entities: i32,
    pub failed_entities: i32,
    pub estimated_cost: f64,
    pub actual_cost: f64,
    pub estimated_time_seconds: i32,
    pub result_summary: Option<String>,          // JSON object
    pub error_message: Option<String>,
    pub started_at: Option<i64>,
    pub completed_at: Option<i64>,
    pub created_at: i64,
    pub updated_at: i64,
}

// ============================================================================
// API RESPONSE MODELS
// ============================================================================

/// Selective enrichment job response (API format)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SelectiveEnrichmentJobResponse {
    pub id: String,
    pub project_id: String,
    pub job_type: SelectiveJobType,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rule_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rule_name: Option<String>,
    pub filter: EntityFilter,
    pub force_override: bool,
    pub dry_run: bool,
    pub status: SelectiveJobStatus,
    pub total_entities: i32,
    pub processed_entities: i32,
    pub enriched_entities: i32,
    pub skipped_entities: i32,
    pub failed_entities: i32,
    pub progress_percentage: f64,
    pub estimated_cost: f64,
    pub actual_cost: f64,
    pub estimated_time_seconds: i32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result_summary: Option<ResultSummary>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_message: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub started_at: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub completed_at: Option<i64>,
    pub created_at: i64,
}

impl TryFrom<SelectiveEnrichmentJobRow> for SelectiveEnrichmentJobResponse {
    type Error = String;

    fn try_from(row: SelectiveEnrichmentJobRow) -> Result<Self, Self::Error> {
        let job_type: SelectiveJobType = row.job_type.parse()?;
        let status: SelectiveJobStatus = row.status.parse()?;

        // Parse JSON filter fields
        let filter_node_types: Vec<String> = row.filter_node_types
            .as_ref()
            .and_then(|s| serde_json::from_str(s).ok())
            .unwrap_or_default();

        let filter_file_paths: Vec<String> = row.filter_file_paths
            .as_ref()
            .and_then(|s| serde_json::from_str(s).ok())
            .unwrap_or_default();

        let filter_qualified_names: Vec<String> = row.filter_qualified_names
            .as_ref()
            .and_then(|s| serde_json::from_str(s).ok())
            .unwrap_or_default();

        let result_summary: Option<ResultSummary> = row.result_summary
            .as_ref()
            .and_then(|s| serde_json::from_str(s).ok());

        // Calculate progress percentage
        let progress_percentage = if row.total_entities > 0 {
            (row.processed_entities as f64 / row.total_entities as f64) * 100.0
        } else {
            0.0
        };

        Ok(Self {
            id: row.id,
            project_id: row.project_id,
            job_type,
            template_id: row.template_id,
            template_name: None, // Populated from join
            rule_id: row.rule_id,
            rule_name: None, // Populated from join
            filter: EntityFilter {
                node_types: if filter_node_types.is_empty() { None } else { Some(filter_node_types) },
                file_paths: if filter_file_paths.is_empty() { None } else { Some(filter_file_paths) },
                qualified_names: if filter_qualified_names.is_empty() { None } else { Some(filter_qualified_names) },
            },
            force_override: row.force_override,
            dry_run: row.dry_run,
            status,
            total_entities: row.total_entities,
            processed_entities: row.processed_entities,
            enriched_entities: row.enriched_entities,
            skipped_entities: row.skipped_entities,
            failed_entities: row.failed_entities,
            progress_percentage,
            estimated_cost: row.estimated_cost,
            actual_cost: row.actual_cost,
            estimated_time_seconds: row.estimated_time_seconds,
            result_summary,
            error_message: row.error_message,
            started_at: row.started_at,
            completed_at: row.completed_at,
            created_at: row.created_at,
        })
    }
}

/// Simplified job info for listing
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SelectiveEnrichmentJobInfo {
    pub id: String,
    pub job_type: SelectiveJobType,
    pub template_name: Option<String>,
    pub rule_name: Option<String>,
    pub status: SelectiveJobStatus,
    pub total_entities: i32,
    pub processed_entities: i32,
    pub progress_percentage: f64,
    pub estimated_cost: f64,
    pub actual_cost: f64,
    pub created_at: i64,
}

// ============================================================================
// FILTER AND REQUEST MODELS
// ============================================================================

/// Filter criteria for selecting entities to process
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EntityFilter {
    /// Filter by node types (e.g., ["Class", "Method"])
    #[serde(skip_serializing_if = "Option::is_none")]
    pub node_types: Option<Vec<String>>,
    /// Filter by file path patterns (glob style, e.g., ["src/controllers/**"])
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_paths: Option<Vec<String>>,
    /// Filter by specific qualified names
    #[serde(skip_serializing_if = "Option::is_none")]
    pub qualified_names: Option<Vec<String>>,
}

impl EntityFilter {
    pub fn is_empty(&self) -> bool {
        self.node_types.as_ref().map_or(true, |v| v.is_empty())
            && self.file_paths.as_ref().map_or(true, |v| v.is_empty())
            && self.qualified_names.as_ref().map_or(true, |v| v.is_empty())
    }
}

/// Request to run a classification template
#[derive(Debug, Clone, Deserialize)]
pub struct RunClassificationTemplateRequest {
    /// Filter criteria for entities
    #[serde(default)]
    pub filter: EntityFilter,
    /// Re-classify already classified entities (default: false)
    #[serde(default)]
    pub force_override: bool,
    /// Preview mode - don't execute, just return affected entities (default: false)
    #[serde(default)]
    pub dry_run: bool,
}

/// Request to run an enrichment rule
#[derive(Debug, Clone, Deserialize)]
pub struct RunEnrichmentRuleRequest {
    /// Filter criteria for entities
    #[serde(default)]
    pub filter: EntityFilter,
    /// Re-enrich already enriched entities (default: false)
    #[serde(default)]
    pub force_override: bool,
    /// Preview mode - don't execute, just return affected entities (default: false)
    #[serde(default)]
    pub dry_run: bool,
}

/// Request to re-run all enrichment
#[derive(Debug, Clone, Deserialize)]
pub struct RunAllEnrichmentRequest {
    /// Filter criteria for entities
    #[serde(default)]
    pub filter: EntityFilter,
    /// Re-process already enriched entities (default: false)
    #[serde(default)]
    pub force_override: bool,
    /// Include Step 1: Classification (default: true)
    #[serde(default = "default_true")]
    pub include_classification: bool,
    /// Include Step 2: Enrichment (default: true)
    #[serde(default = "default_true")]
    pub include_enrichment: bool,
    /// Preview mode - don't execute, just return affected entities (default: false)
    #[serde(default)]
    pub dry_run: bool,
}

fn default_true() -> bool { true }

/// Request to preview affected entities
#[derive(Debug, Clone, Deserialize)]
pub struct PreviewEnrichmentRequest {
    /// Type of job to preview
    pub job_type: SelectiveJobType,
    /// Project ID (required for "all" type, otherwise derived from template/rule)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub project_id: Option<String>,
    /// Template ID (for classification_template type)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template_id: Option<String>,
    /// Rule ID (for enrichment_rule type)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rule_id: Option<String>,
    /// Filter criteria for entities
    #[serde(default)]
    pub filter: EntityFilter,
    /// Include already processed entities in count
    #[serde(default)]
    pub force_override: bool,
}

// ============================================================================
// PREVIEW RESPONSE MODELS
// ============================================================================

/// Entity preview information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PreviewEntity {
    pub qualified_name: String,
    pub entity_name: String,
    pub entity_type: String,
    pub file_path: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_classification: Option<String>,
    pub is_enriched: bool,
    pub will_be_processed: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub skip_reason: Option<String>,
    // Metadata for detection rule matching
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub decorators: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extends: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub implements: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line_count: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params_count: Option<usize>,
}

/// Preview summary statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PreviewSummary {
    pub total_matched: i32,
    pub will_be_processed: i32,
    pub will_be_skipped: i32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub skip_reasons: Option<std::collections::HashMap<String, i32>>,
}

/// Preview response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PreviewEnrichmentResponse {
    /// Sample of affected entities (first 100)
    pub affected_entities: Vec<PreviewEntity>,
    /// Summary statistics
    pub summary: PreviewSummary,
    /// Estimated cost in USD
    pub estimated_cost: f64,
    /// Estimated time in seconds
    pub estimated_time_seconds: i32,
}

// ============================================================================
// RESULT MODELS
// ============================================================================

/// Summary of job results
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResultSummary {
    /// Entities processed by type
    #[serde(skip_serializing_if = "Option::is_none")]
    pub by_entity_type: Option<std::collections::HashMap<String, EntityTypeStats>>,
    /// Entities processed by file
    #[serde(skip_serializing_if = "Option::is_none")]
    pub by_file: Option<std::collections::HashMap<String, i32>>,
    /// Errors encountered
    #[serde(skip_serializing_if = "Option::is_none")]
    pub errors: Option<Vec<JobError>>,
}

/// Statistics per entity type
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntityTypeStats {
    pub total: i32,
    pub enriched: i32,
    pub skipped: i32,
    pub failed: i32,
}

/// Job error information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JobError {
    pub entity_name: String,
    pub qualified_name: String,
    pub error_message: String,
}

// ============================================================================
// CREATE JOB REQUEST (INTERNAL)
// ============================================================================

/// Internal request to create a selective enrichment job
#[derive(Debug, Clone)]
pub struct CreateSelectiveJobRequest {
    pub project_id: String,
    pub job_type: SelectiveJobType,
    pub template_id: Option<String>,
    pub rule_id: Option<String>,
    pub filter: EntityFilter,
    pub force_override: bool,
    pub dry_run: bool,
    pub include_classification: bool,
    pub include_enrichment: bool,
}
