use sqlx::mysql::{MySqlPool, MySqlPoolOptions};
use sqlx::Error as SqlxError;
use std::time::Duration;

/// Create a MySQL connection pool
pub async fn create_pool(database_url: &str) -> Result<MySqlPool, SqlxError> {
    MySqlPoolOptions::new()
        .max_connections(5)
        .acquire_timeout(Duration::from_secs(3))
        .connect(database_url)
        .await
}

/// Run database migrations
pub async fn run_migrations(pool: &MySqlPool) -> Result<(), SqlxError> {
    // Read and execute migration files in order
    let migrations = vec![
        include_str!("../../migrations/001_create_users_table.sql"),
        include_str!("../../migrations/002_create_projects_table.sql"),
        include_str!("../../migrations/003_create_project_configs_table.sql"),
        include_str!("../../migrations/004_create_indexing_jobs_table.sql"),
        include_str!("../../migrations/005_create_api_keys_table.sql"),
        include_str!("../../migrations/006_create_refresh_tokens_table.sql"),
    ];

    for migration in migrations {
        sqlx::query(migration).execute(pool).await?;
    }

    log::info!("Database migrations completed successfully");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    #[ignore] // Run only when MySQL is available
    async fn test_create_pool() {
        let database_url = "mysql://root:password@localhost:3306/graphcode_test";
        let result = create_pool(database_url).await;
        assert!(result.is_ok());
    }
}
