//! Project management service (P3-001)
//!
//! This module provides project CRUD operations with database persistence.
//!
//! # Features
//!
//! - Create projects with automatic UUID generation
//! - List projects for a user with pagination
//! - Get, update, and delete projects
//! - Status state machine validation
//!
//! # Example
//!
//! ```rust,ignore
//! use code_graph_rag::services::ProjectService;
//!
//! let service = ProjectService::new(db_pool);
//!
//! // Create a new project
//! let project = service.create_project(
//!     &user_id,
//!     CreateProjectRequest {
//!         name: "My Project".to_string(),
//!         description: Some("Description".to_string()),
//!     },
//! ).await?;
//!
//! // List user's projects
//! let projects = service.list_projects(&user_id, None, None).await?;
//! ```

use sqlx::MySqlPool;
use uuid::Uuid;

use crate::error::AppError;
use crate::models::{
    CreateProjectRequest, Project, ProjectResponse, ProjectRow, ProjectStatus, UpdateProjectRequest,
    ProjectConfigRow, ProjectConfigResponse, UpdateProjectConfigRequest,
};

/// Query parameters for listing projects.
#[derive(Debug, Clone, Default)]
pub struct ListProjectsQuery {
    /// Filter by status.
    pub status: Option<ProjectStatus>,
    /// Limit number of results (default: 50, max: 100).
    pub limit: Option<i32>,
    /// Offset for pagination.
    pub offset: Option<i32>,
    /// Order by field (created_at, updated_at, name).
    pub order_by: Option<String>,
    /// Order direction (asc, desc).
    pub order_dir: Option<String>,
}

/// Paginated response for project listing.
#[derive(Debug, Clone)]
pub struct ProjectListResponse {
    /// List of projects.
    pub projects: Vec<ProjectResponse>,
    /// Total count of projects matching the query.
    pub total: i64,
    /// Current page limit.
    pub limit: i32,
    /// Current offset.
    pub offset: i32,
}

/// Project management service.
///
/// Provides CRUD operations for projects with database persistence.
#[derive(Clone)]
pub struct ProjectService {
    db_pool: MySqlPool,
}

impl ProjectService {
    /// Create a new ProjectService.
    pub fn new(db_pool: MySqlPool) -> Self {
        Self { db_pool }
    }

    /// Create a new project for a user.
    ///
    /// # Arguments
    ///
    /// * `user_id` - The ID of the user creating the project
    /// * `request` - Project creation request with name and optional description
    ///
    /// # Returns
    ///
    /// The created project response.
    pub async fn create_project(
        &self,
        user_id: &str,
        request: CreateProjectRequest,
    ) -> Result<ProjectResponse, AppError> {
        // Validate project name
        if request.name.trim().is_empty() {
            return Err(AppError::BadRequest(
                "Project name cannot be empty".to_string(),
            ));
        }

        if request.name.len() > 255 {
            return Err(AppError::BadRequest(
                "Project name cannot exceed 255 characters".to_string(),
            ));
        }

        // Check if project with same name already exists for this user
        let existing = sqlx::query_as::<_, ProjectRow>(
            "SELECT * FROM projects WHERE user_id = ? AND name = ? AND status != 'deleted'",
        )
        .bind(user_id)
        .bind(&request.name)
        .fetch_optional(&self.db_pool)
        .await
        .map_err(|e| AppError::Database(format!("Failed to check existing project: {}", e)))?;

        if existing.is_some() {
            return Err(AppError::Conflict(format!(
                "Project with name '{}' already exists",
                request.name
            )));
        }

        // Generate project ID
        let project_id = Uuid::new_v4().to_string();

        // Insert project
        sqlx::query(
            r#"
            INSERT INTO projects (id, user_id, name, description, status)
            VALUES (?, ?, ?, ?, 'created')
            "#,
        )
        .bind(&project_id)
        .bind(user_id)
        .bind(&request.name)
        .bind(&request.description)
        .execute(&self.db_pool)
        .await
        .map_err(|e| AppError::Database(format!("Failed to create project: {}", e)))?;

        // Fetch and return created project
        self.get_project(user_id, &project_id).await
    }

    /// Get a project by ID.
    ///
    /// # Arguments
    ///
    /// * `user_id` - The ID of the user (for ownership check)
    /// * `project_id` - The ID of the project
    ///
    /// # Returns
    ///
    /// The project response if found and owned by the user.
    pub async fn get_project(
        &self,
        user_id: &str,
        project_id: &str,
    ) -> Result<ProjectResponse, AppError> {
        let project = sqlx::query_as::<_, ProjectRow>(
            "SELECT * FROM projects WHERE id = ? AND user_id = ? AND status != 'deleted'",
        )
        .bind(project_id)
        .bind(user_id)
        .fetch_optional(&self.db_pool)
        .await
        .map_err(|e| AppError::Database(format!("Failed to fetch project: {}", e)))?;

        match project {
            Some(row) => Ok(ProjectResponse::from(Project::from(row))),
            None => Err(AppError::NotFound(format!(
                "Project {} not found",
                project_id
            ))),
        }
    }

    /// Get a project by ID without user check (internal use).
    ///
    /// Use with caution - this bypasses ownership verification.
    pub async fn get_project_internal(&self, project_id: &str) -> Result<Project, AppError> {
        let project = sqlx::query_as::<_, ProjectRow>(
            "SELECT * FROM projects WHERE id = ? AND status != 'deleted'",
        )
        .bind(project_id)
        .fetch_optional(&self.db_pool)
        .await
        .map_err(|e| AppError::Database(format!("Failed to fetch project: {}", e)))?;

        match project {
            Some(row) => Ok(Project::from(row)),
            None => Err(AppError::NotFound(format!(
                "Project {} not found",
                project_id
            ))),
        }
    }

    /// List projects for a user with pagination.
    ///
    /// # Arguments
    ///
    /// * `user_id` - The ID of the user
    /// * `query` - Optional query parameters for filtering and pagination
    ///
    /// # Returns
    ///
    /// Paginated list of projects.
    pub async fn list_projects(
        &self,
        user_id: &str,
        query: Option<ListProjectsQuery>,
    ) -> Result<ProjectListResponse, AppError> {
        let query = query.unwrap_or_default();
        let limit = query.limit.unwrap_or(50).min(100).max(1);
        let offset = query.offset.unwrap_or(0).max(0);

        // Build the WHERE clause
        let mut where_clauses = vec!["user_id = ?", "status != 'deleted'"];
        let status_filter = query.status.as_ref().map(|s| format!("{:?}", s).to_lowercase());
        if status_filter.is_some() {
            where_clauses.push("status = ?");
        }

        let where_clause = where_clauses.join(" AND ");

        // Validate and build ORDER BY
        let order_by = match query.order_by.as_deref() {
            Some("name") => "name",
            Some("updated_at") => "updated_at",
            _ => "created_at",
        };
        let order_dir = match query.order_dir.as_deref() {
            Some("asc") => "ASC",
            _ => "DESC",
        };

        // Get total count
        let count_query = format!(
            "SELECT COUNT(*) as count FROM projects WHERE {}",
            where_clause
        );

        let total: (i64,) = if let Some(ref status) = status_filter {
            sqlx::query_as(&count_query)
                .bind(user_id)
                .bind(status)
                .fetch_one(&self.db_pool)
                .await
                .map_err(|e| AppError::Database(format!("Failed to count projects: {}", e)))?
        } else {
            sqlx::query_as(&count_query)
                .bind(user_id)
                .fetch_one(&self.db_pool)
                .await
                .map_err(|e| AppError::Database(format!("Failed to count projects: {}", e)))?
        };

        // Get projects
        let select_query = format!(
            "SELECT * FROM projects WHERE {} ORDER BY {} {} LIMIT ? OFFSET ?",
            where_clause, order_by, order_dir
        );

        let project_rows: Vec<ProjectRow> = if let Some(ref status) = status_filter {
            sqlx::query_as(&select_query)
                .bind(user_id)
                .bind(status)
                .bind(limit)
                .bind(offset)
                .fetch_all(&self.db_pool)
                .await
                .map_err(|e| AppError::Database(format!("Failed to list projects: {}", e)))?
        } else {
            sqlx::query_as(&select_query)
                .bind(user_id)
                .bind(limit)
                .bind(offset)
                .fetch_all(&self.db_pool)
                .await
                .map_err(|e| AppError::Database(format!("Failed to list projects: {}", e)))?
        };

        Ok(ProjectListResponse {
            projects: project_rows.into_iter().map(|row| ProjectResponse::from(Project::from(row))).collect(),
            total: total.0,
            limit,
            offset,
        })
    }

    /// Update a project.
    ///
    /// # Arguments
    ///
    /// * `user_id` - The ID of the user (for ownership check)
    /// * `project_id` - The ID of the project to update
    /// * `request` - Update request with optional fields
    ///
    /// # Returns
    ///
    /// The updated project response.
    pub async fn update_project(
        &self,
        user_id: &str,
        project_id: &str,
        request: UpdateProjectRequest,
    ) -> Result<ProjectResponse, AppError> {
        // Check project exists and user owns it
        let existing = self.get_project(user_id, project_id).await?;

        // Validate name if provided
        if let Some(ref name) = request.name {
            if name.trim().is_empty() {
                return Err(AppError::BadRequest(
                    "Project name cannot be empty".to_string(),
                ));
            }
            if name.len() > 255 {
                return Err(AppError::BadRequest(
                    "Project name cannot exceed 255 characters".to_string(),
                ));
            }

            // Check for duplicate name
            if name != &existing.name {
                let duplicate = sqlx::query_as::<_, ProjectRow>(
                    "SELECT * FROM projects WHERE user_id = ? AND name = ? AND id != ? AND status != 'deleted'",
                )
                .bind(user_id)
                .bind(name)
                .bind(project_id)
                .fetch_optional(&self.db_pool)
                .await
                .map_err(|e| AppError::Database(format!("Failed to check duplicate: {}", e)))?;

                if duplicate.is_some() {
                    return Err(AppError::Conflict(format!(
                        "Project with name '{}' already exists",
                        name
                    )));
                }
            }
        }

        // Validate status transition if status is being updated
        if let Some(ref new_status) = request.status {
            validate_status_transition(&existing.status, new_status)?;
        }

        // Build dynamic UPDATE query
        let mut updates = vec!["updated_at = NOW()"];
        let mut params: Vec<String> = Vec::new();

        if let Some(ref name) = request.name {
            updates.push("name = ?");
            params.push(name.clone());
        }
        if let Some(ref desc) = request.description {
            updates.push("description = ?");
            params.push(desc.clone());
        }
        if let Some(ref status) = request.status {
            updates.push("status = ?");
            params.push(format!("{:?}", status).to_lowercase());
        }

        let query = format!(
            "UPDATE projects SET {} WHERE id = ? AND user_id = ?",
            updates.join(", ")
        );

        // Execute update with dynamic bindings
        let mut query_builder = sqlx::query(&query);
        for param in &params {
            query_builder = query_builder.bind(param);
        }
        query_builder = query_builder.bind(project_id).bind(user_id);

        query_builder
            .execute(&self.db_pool)
            .await
            .map_err(|e| AppError::Database(format!("Failed to update project: {}", e)))?;

        // Return updated project
        self.get_project(user_id, project_id).await
    }

    /// Update project status (internal use, bypasses ownership check).
    ///
    /// Used by indexing jobs and other internal processes.
    pub async fn update_status(
        &self,
        project_id: &str,
        status: ProjectStatus,
    ) -> Result<(), AppError> {
        let status_str = format!("{:?}", status).to_lowercase();

        sqlx::query("UPDATE projects SET status = ?, updated_at = NOW() WHERE id = ?")
            .bind(&status_str)
            .bind(project_id)
            .execute(&self.db_pool)
            .await
            .map_err(|e| AppError::Database(format!("Failed to update status: {}", e)))?;

        Ok(())
    }

    /// Update project repo path (internal use).
    pub async fn update_repo_path(
        &self,
        project_id: &str,
        repo_path: &str,
    ) -> Result<(), AppError> {
        sqlx::query("UPDATE projects SET repo_path = ?, updated_at = NOW() WHERE id = ?")
            .bind(repo_path)
            .bind(project_id)
            .execute(&self.db_pool)
            .await
            .map_err(|e| AppError::Database(format!("Failed to update repo path: {}", e)))?;

        Ok(())
    }

    /// Soft delete a project.
    ///
    /// Sets the status to 'deleted' rather than removing the row.
    ///
    /// # Arguments
    ///
    /// * `user_id` - The ID of the user (for ownership check)
    /// * `project_id` - The ID of the project to delete
    pub async fn delete_project(&self, user_id: &str, project_id: &str) -> Result<(), AppError> {
        // Check project exists and user owns it
        let _ = self.get_project(user_id, project_id).await?;

        // Soft delete
        sqlx::query(
            "UPDATE projects SET status = 'deleted', updated_at = NOW() WHERE id = ? AND user_id = ?",
        )
        .bind(project_id)
        .bind(user_id)
        .execute(&self.db_pool)
        .await
        .map_err(|e| AppError::Database(format!("Failed to delete project: {}", e)))?;

        Ok(())
    }

    /// Hard delete a project (removes the row).
    ///
    /// Use with caution - this permanently removes the project.
    pub async fn hard_delete_project(
        &self,
        user_id: &str,
        project_id: &str,
    ) -> Result<(), AppError> {
        // Check project exists and user owns it
        let _ = self.get_project(user_id, project_id).await?;

        sqlx::query("DELETE FROM projects WHERE id = ? AND user_id = ?")
            .bind(project_id)
            .bind(user_id)
            .execute(&self.db_pool)
            .await
            .map_err(|e| AppError::Database(format!("Failed to hard delete project: {}", e)))?;

        Ok(())
    }

    /// Get project count for a user.
    pub async fn count_user_projects(&self, user_id: &str) -> Result<i64, AppError> {
        let result: (i64,) = sqlx::query_as(
            "SELECT COUNT(*) FROM projects WHERE user_id = ? AND status != 'deleted'",
        )
        .bind(user_id)
        .fetch_one(&self.db_pool)
        .await
        .map_err(|e| AppError::Database(format!("Failed to count projects: {}", e)))?;

        Ok(result.0)
    }

    // ==================== Project Config Methods ====================

    /// Get project configuration.
    ///
    /// # Arguments
    ///
    /// * `user_id` - The ID of the user (for ownership check)
    /// * `project_id` - The ID of the project
    ///
    /// # Returns
    ///
    /// The project config response if found.
    pub async fn get_config(
        &self,
        user_id: &str,
        project_id: &str,
    ) -> Result<ProjectConfigResponse, AppError> {
        // First check project exists and user owns it
        let _ = self.get_project(user_id, project_id).await?;

        // Try to get existing config
        let config = sqlx::query_as::<_, ProjectConfigRow>(
            "SELECT project_id, system_overview, tech_stack, domains, feature_mapping, critical_components, created_at, updated_at FROM project_configs WHERE project_id = ?",
        )
        .bind(project_id)
        .fetch_optional(&self.db_pool)
        .await
        .map_err(|e| AppError::Database(format!("Failed to fetch config: {}", e)))?;

        match config {
            Some(row) => Ok(ProjectConfigResponse::from(row)),
            None => Err(AppError::NotFound(format!(
                "Config for project {} not found",
                project_id
            ))),
        }
    }

    /// Update or create project configuration.
    ///
    /// # Arguments
    ///
    /// * `user_id` - The ID of the user (for ownership check)
    /// * `project_id` - The ID of the project
    /// * `request` - The config update request
    ///
    /// # Returns
    ///
    /// The updated project config response.
    pub async fn update_config(
        &self,
        user_id: &str,
        project_id: &str,
        request: UpdateProjectConfigRequest,
    ) -> Result<ProjectConfigResponse, AppError> {
        // First check project exists and user owns it
        let _ = self.get_project(user_id, project_id).await?;

        // Convert request fields to JSON values
        let system_overview_json = request.system_overview.map(|s| serde_json::json!(s));
        let tech_stack_json = request.tech_stack.map(|v| serde_json::json!(v));
        let domains_json = request.business_domains.map(|v| serde_json::json!(v));
        let critical_components_json = request.critical_components.map(|v| serde_json::json!(v));

        // Use INSERT ... ON DUPLICATE KEY UPDATE for upsert
        sqlx::query(
            r#"
            INSERT INTO project_configs (project_id, system_overview, tech_stack, domains, critical_components, feature_mapping)
            VALUES (?, ?, ?, ?, ?, ?)
            ON DUPLICATE KEY UPDATE
                system_overview = COALESCE(VALUES(system_overview), system_overview),
                tech_stack = COALESCE(VALUES(tech_stack), tech_stack),
                domains = COALESCE(VALUES(domains), domains),
                critical_components = COALESCE(VALUES(critical_components), critical_components),
                feature_mapping = COALESCE(VALUES(feature_mapping), feature_mapping),
                updated_at = NOW()
            "#,
        )
        .bind(project_id)
        .bind(&system_overview_json)
        .bind(&tech_stack_json)
        .bind(&domains_json)
        .bind(&critical_components_json)
        .bind(&request.feature_mapping)
        .execute(&self.db_pool)
        .await
        .map_err(|e| AppError::Database(format!("Failed to update config: {}", e)))?;

        // Return updated config
        self.get_config(user_id, project_id).await
    }
}

/// Validate status transition (pure function for testing).
///
/// Implements the project status state machine:
/// - Created -> Uploading, Deleted
/// - Uploading -> Uploaded, Error, Deleted
/// - Uploaded -> Indexing, Deleted
/// - Indexing -> Indexed, Error, Deleted
/// - Indexed -> Indexing (re-index), Deleted
/// - Error -> Indexing (retry), Deleted
/// - Deleted -> (terminal state)
pub fn validate_status_transition(
    current: &ProjectStatus,
    new: &ProjectStatus,
) -> Result<(), AppError> {
    // P9-038: Updated state transitions for new workflow
    let valid = match current {
        ProjectStatus::Created => matches!(
            new,
            ProjectStatus::Uploading | ProjectStatus::Deleted
        ),
        ProjectStatus::Uploading => matches!(
            new,
            ProjectStatus::Uploaded | ProjectStatus::Error | ProjectStatus::Deleted
        ),
        ProjectStatus::Uploaded => matches!(
            new,
            ProjectStatus::Indexing | ProjectStatus::Deleted
        ),
        ProjectStatus::Indexing => matches!(
            new,
            ProjectStatus::Indexed | ProjectStatus::Error | ProjectStatus::Deleted
        ),
        ProjectStatus::Indexed => matches!(
            new,
            ProjectStatus::Configured | ProjectStatus::Enriching | ProjectStatus::Indexing | ProjectStatus::Deleted
        ),
        ProjectStatus::Configured => matches!(
            new,
            ProjectStatus::Enriching | ProjectStatus::Indexed | ProjectStatus::Deleted
        ),
        ProjectStatus::Enriching => matches!(
            new,
            ProjectStatus::Enriched | ProjectStatus::Error | ProjectStatus::Deleted
        ),
        ProjectStatus::Enriched => matches!(
            new,
            ProjectStatus::Enriching | ProjectStatus::Indexing | ProjectStatus::Deleted
        ),
        ProjectStatus::Error => matches!(
            new,
            ProjectStatus::Indexing | ProjectStatus::Deleted
        ),
        ProjectStatus::Deleted => false, // Terminal state
    };

    if valid {
        Ok(())
    } else {
        Err(AppError::BadRequest(format!(
            "Invalid status transition from {:?} to {:?}",
            current, new
        )))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_list_projects_query_defaults() {
        let query = ListProjectsQuery::default();

        assert!(query.status.is_none());
        assert!(query.limit.is_none());
        assert!(query.offset.is_none());
        assert!(query.order_by.is_none());
        assert!(query.order_dir.is_none());
    }

    #[test]
    fn test_validate_status_transition_created_to_uploading() {
        let result = validate_status_transition(
            &ProjectStatus::Created,
            &ProjectStatus::Uploading,
        );
        assert!(result.is_ok());
    }

    #[test]
    fn test_validate_status_transition_created_to_indexed_invalid() {
        let result = validate_status_transition(
            &ProjectStatus::Created,
            &ProjectStatus::Indexed,
        );
        assert!(result.is_err());
    }

    #[test]
    fn test_validate_status_transition_indexing_to_indexed() {
        let result = validate_status_transition(
            &ProjectStatus::Indexing,
            &ProjectStatus::Indexed,
        );
        assert!(result.is_ok());
    }

    #[test]
    fn test_validate_status_transition_indexed_to_reindex() {
        // Re-indexing is allowed from Indexed state
        let result = validate_status_transition(
            &ProjectStatus::Indexed,
            &ProjectStatus::Indexing,
        );
        assert!(result.is_ok());
    }

    #[test]
    fn test_validate_status_transition_error_to_retry() {
        // Retry is allowed from Error state
        let result = validate_status_transition(
            &ProjectStatus::Error,
            &ProjectStatus::Indexing,
        );
        assert!(result.is_ok());
    }

    #[test]
    fn test_validate_status_transition_deleted_is_terminal() {
        // Cannot transition from Deleted
        let result = validate_status_transition(
            &ProjectStatus::Deleted,
            &ProjectStatus::Created,
        );
        assert!(result.is_err());
    }

    #[test]
    fn test_validate_status_transition_any_to_deleted() {
        // All states can transition to Deleted
        for status in [
            ProjectStatus::Created,
            ProjectStatus::Uploading,
            ProjectStatus::Uploaded,
            ProjectStatus::Indexing,
            ProjectStatus::Indexed,
            ProjectStatus::Error,
        ] {
            let result = validate_status_transition(&status, &ProjectStatus::Deleted);
            assert!(result.is_ok(), "Failed for {:?}", status);
        }
    }
}
