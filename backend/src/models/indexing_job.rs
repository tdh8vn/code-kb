use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct IndexingJob {
    pub id: String,
    pub project_id: String,
    pub status: IndexingJobStatus,
    pub progress: i32,
    pub total_files: Option<i32>,
    pub processed_files: Option<i32>,
    pub error_message: Option<String>,
    pub started_at: Option<DateTime<Utc>>,
    pub completed_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "VARCHAR", rename_all = "lowercase")]
pub enum IndexingJobStatus {
    Pending,
    Running,
    Parsing,
    Enriching,
    Embedding,
    Completed,
    Failed,
    Cancelled,
}

#[derive(Debug, Deserialize)]
pub struct CreateIndexingJobRequest {
    pub project_id: String,
}

#[derive(Debug, Deserialize)]
pub struct UpdateIndexingJobRequest {
    pub status: Option<IndexingJobStatus>,
    pub progress: Option<i32>,
    pub total_files: Option<i32>,
    pub processed_files: Option<i32>,
    pub error_message: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct IndexingJobResponse {
    pub id: String,
    pub project_id: String,
    pub status: IndexingJobStatus,
    pub progress: i32,
    pub total_files: Option<i32>,
    pub processed_files: Option<i32>,
    pub error_message: Option<String>,
    pub started_at: Option<DateTime<Utc>>,
    pub completed_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

impl From<IndexingJob> for IndexingJobResponse {
    fn from(job: IndexingJob) -> Self {
        IndexingJobResponse {
            id: job.id,
            project_id: job.project_id,
            status: job.status,
            progress: job.progress,
            total_files: job.total_files,
            processed_files: job.processed_files,
            error_message: job.error_message,
            started_at: job.started_at,
            completed_at: job.completed_at,
            created_at: job.created_at,
        }
    }
}
