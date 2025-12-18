//! Export Analysis Models
//!
//! Data structures for the Project Analysis Export feature.
//! Used by presales team to estimate conversion effort.

use serde::{Deserialize, Serialize};

// ============================================================================
// REQUEST/RESPONSE MODELS
// ============================================================================

/// Request to generate analysis export
#[derive(Debug, Clone, Deserialize)]
pub struct ExportAnalysisRequest {
    /// Include features analysis
    #[serde(default = "default_true")]
    pub include_features: bool,

    /// Include screens/views analysis
    #[serde(default = "default_true")]
    pub include_screens: bool,

    /// Include batch jobs analysis
    #[serde(default = "default_true")]
    pub include_batch_jobs: bool,

    /// Include API endpoints analysis
    #[serde(default = "default_true")]
    pub include_api_endpoints: bool,

    /// Include database tables analysis
    #[serde(default = "default_true")]
    pub include_database_tables: bool,

    /// Include common functions analysis
    #[serde(default = "default_true")]
    pub include_common_functions: bool,

    /// Include common classes analysis
    #[serde(default = "default_true")]
    pub include_common_classes: bool,

    /// Minimum usage count for "common" items
    #[serde(default = "default_min_usage")]
    pub min_usage_count: i32,
}

fn default_true() -> bool {
    true
}

fn default_min_usage() -> i32 {
    3
}

impl Default for ExportAnalysisRequest {
    fn default() -> Self {
        Self {
            include_features: true,
            include_screens: true,
            include_batch_jobs: true,
            include_api_endpoints: true,
            include_database_tables: true,
            include_common_functions: true,
            include_common_classes: true,
            min_usage_count: 3,
        }
    }
}

/// Response when starting an export job
#[derive(Debug, Clone, Serialize)]
pub struct ExportJobResponse {
    pub job_id: String,
    pub status: String,
    pub message: String,
}

/// Export job status response
#[derive(Debug, Clone, Serialize)]
pub struct ExportJobStatus {
    pub job_id: String,
    pub status: ExportStatus,
    pub progress: u8,
    pub message: Option<String>,
    pub error: Option<String>,
    pub download_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum ExportStatus {
    Pending,
    Processing,
    Completed,
    Failed,
}

impl std::fmt::Display for ExportStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ExportStatus::Pending => write!(f, "pending"),
            ExportStatus::Processing => write!(f, "processing"),
            ExportStatus::Completed => write!(f, "completed"),
            ExportStatus::Failed => write!(f, "failed"),
        }
    }
}

// ============================================================================
// ANALYSIS DATA MODELS
// ============================================================================

/// Complete analysis export data
#[derive(Debug, Clone, Default)]
pub struct AnalysisExportData {
    pub summary: AnalysisSummary,
    pub features: Vec<FeatureAnalysisItem>,
    pub screens: Vec<ScreenAnalysisItem>,
    pub batch_jobs: Vec<BatchJobItem>,
    pub api_endpoints: Vec<ApiEndpointItem>,
    pub database_tables: Vec<DatabaseTableItem>,
    pub common_functions: Vec<CommonFunctionItem>,
    pub common_classes: Vec<CommonClassItem>,
}

/// Summary statistics for the project
#[derive(Debug, Clone, Default, Serialize)]
pub struct AnalysisSummary {
    pub project_name: String,
    pub generated_at: String,

    // Code statistics
    pub total_files: i64,
    pub total_classes: i64,
    pub total_methods: i64,
    pub total_functions: i64,
    pub total_loc: i64,

    // Analysis counts
    pub feature_count: i64,
    pub screen_count: i64,
    pub batch_job_count: i64,
    pub api_endpoint_count: i64,
    pub database_table_count: i64,
    pub common_function_count: i64,
    pub common_class_count: i64,

    // Difficulty distribution
    pub difficulty_easy: i64,
    pub difficulty_medium: i64,
    pub difficulty_hard: i64,
    pub difficulty_very_hard: i64,
}

/// Feature analysis item
#[derive(Debug, Clone, Default, Serialize)]
pub struct FeatureAnalysisItem {
    pub code: String,
    pub name: String,
    pub description: Option<String>,
    pub entity_count: i64,
    pub class_count: i64,
    pub method_count: i64,
}

/// Screen/View analysis item (from DynamicNode with dynamic_type='View')
#[derive(Debug, Clone, Default, Serialize)]
pub struct ScreenAnalysisItem {
    pub name: String,
    pub qualified_name: String,
    pub file_path: String,
    pub screen_type: String,
    pub referenced_classes: Vec<String>,
    pub extracted_data: Option<String>,
}

/// Batch job analysis item
#[derive(Debug, Clone, Default, Serialize)]
pub struct BatchJobItem {
    pub name: String,
    pub qualified_name: String,
    pub file_path: String,
    pub lines_of_code: i64,
    pub complexity_level: String,
    pub methods: Vec<String>,
    pub business_purpose: Option<String>,
    pub difficulty_score: u8,
    pub difficulty_level: String,
}

/// API endpoint analysis item
#[derive(Debug, Clone, Default, Serialize)]
pub struct ApiEndpointItem {
    pub method_name: String,
    pub qualified_name: String,
    pub file_path: String,
    pub http_method: Option<String>,
    pub route_path: Option<String>,
    pub lines_of_code: i64,
    pub business_purpose: Option<String>,
}

/// Database table analysis item
#[derive(Debug, Clone, Default, Serialize)]
pub struct DatabaseTableItem {
    pub table_name: String,
    pub operations: Vec<String>,
    pub used_by_methods: Vec<String>,
    pub method_count: i64,
}

/// Common function analysis item
#[derive(Debug, Clone, Default, Serialize)]
pub struct CommonFunctionItem {
    pub name: String,
    pub qualified_name: String,
    pub file_path: String,
    pub lines_of_code: i64,
    pub complexity: Option<i64>,
    pub usage_count: i64,
    pub sample_callers: Vec<String>,
    pub business_purpose: Option<String>,
    pub difficulty_score: u8,
    pub difficulty_level: String,
}

/// Common class analysis item
#[derive(Debug, Clone, Default, Serialize)]
pub struct CommonClassItem {
    pub name: String,
    pub qualified_name: String,
    pub file_path: String,
    pub category: String, // BaseClass, Interface, Utility
    pub lines_of_code: i64,
    pub usage_count: i64,
    pub complexity_level: String,
    pub sample_subclasses: Vec<String>,
    pub business_purpose: Option<String>,
    pub difficulty_score: u8,
    pub difficulty_level: String,
}

// ============================================================================
// DIFFICULTY CALCULATION
// ============================================================================

/// Difficulty score result
#[derive(Debug, Clone, Default)]
pub struct DifficultyScore {
    pub score: u8,        // 0-100
    pub level: String,    // Easy, Medium, Hard, Very Hard
    pub factors: Vec<String>,
}

impl DifficultyScore {
    /// Calculate difficulty score based on various factors
    pub fn calculate(
        loc: i64,
        complexity_level: &str,
        call_chain_depth: Option<i32>,
        external_deps: Option<i32>,
        design_patterns: Option<&[String]>,
        code_smells: Option<&[String]>,
    ) -> Self {
        let mut score: u8 = 0;
        let mut factors = Vec::new();

        // LOC contribution (0-25 points)
        let loc_score = match loc {
            0..=50 => 5,
            51..=200 => 10,
            201..=500 => 15,
            501..=1000 => 20,
            _ => 25,
        };
        score = score.saturating_add(loc_score);
        if loc > 500 {
            factors.push(format!("Large LOC: {}", loc));
        }

        // Complexity level (0-25 points)
        let complexity_score = match complexity_level.to_lowercase().as_str() {
            "low" => 5,
            "medium" => 15,
            "high" => 20,
            "veryhigh" | "very_high" | "critical" => 25,
            _ => 10, // Unknown defaults to medium
        };
        score = score.saturating_add(complexity_score);
        if complexity_score >= 20 {
            factors.push(format!("High complexity: {}", complexity_level));
        }

        // Call chain depth (0-20 points)
        if let Some(depth) = call_chain_depth {
            let depth_score = (depth.min(10) * 2) as u8;
            score = score.saturating_add(depth_score);
            if depth >= 5 {
                factors.push(format!("Deep call chain: {} levels", depth));
            }
        }

        // External dependencies (0-15 points)
        if let Some(deps) = external_deps {
            let dep_score = deps.min(15) as u8;
            score = score.saturating_add(dep_score);
            if deps >= 5 {
                factors.push(format!("Many external deps: {}", deps));
            }
        }

        // Design patterns complexity (0-10 points)
        if let Some(patterns) = design_patterns {
            let complex_patterns = ["Singleton", "Factory", "Observer", "Strategy", "Decorator"];
            let has_complex = patterns.iter().any(|p| {
                complex_patterns.iter().any(|cp| p.to_lowercase().contains(&cp.to_lowercase()))
            });
            if has_complex {
                score = score.saturating_add(10);
                factors.push("Complex design patterns".to_string());
            }
        }

        // Code smells (0-5 points)
        if let Some(smells) = code_smells {
            let smell_score = smells.len().min(5) as u8;
            score = score.saturating_add(smell_score);
            if !smells.is_empty() {
                factors.push(format!("{} code smells", smells.len()));
            }
        }

        // Determine level
        let level = match score {
            0..=25 => "Easy".to_string(),
            26..=50 => "Medium".to_string(),
            51..=75 => "Hard".to_string(),
            _ => "Very Hard".to_string(),
        };

        Self { score, level, factors }
    }

    /// Simple calculation with just LOC and complexity
    pub fn calculate_simple(loc: i64, complexity_level: &str) -> Self {
        Self::calculate(loc, complexity_level, None, None, None, None)
    }
}

// ============================================================================
// INTERNAL STATE
// ============================================================================

/// Internal state for tracking export job
#[derive(Debug, Clone)]
pub struct ExportJobState {
    pub job_id: String,
    pub project_id: String,
    pub status: ExportStatus,
    pub progress: u8,
    pub message: Option<String>,
    pub error: Option<String>,
    pub file_path: Option<String>,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

impl ExportJobState {
    pub fn new(job_id: String, project_id: String) -> Self {
        Self {
            job_id,
            project_id,
            status: ExportStatus::Pending,
            progress: 0,
            message: Some("Export job created".to_string()),
            error: None,
            file_path: None,
            created_at: chrono::Utc::now(),
        }
    }

    pub fn to_status_response(&self, base_url: &str) -> ExportJobStatus {
        ExportJobStatus {
            job_id: self.job_id.clone(),
            status: self.status.clone(),
            progress: self.progress,
            message: self.message.clone(),
            error: self.error.clone(),
            download_url: if self.status == ExportStatus::Completed {
                Some(format!("{}/download/{}", base_url, self.job_id))
            } else {
                None
            },
        }
    }
}
