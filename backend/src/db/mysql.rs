use sqlx::mysql::{MySqlPool, MySqlPoolOptions};
use sqlx::Error as SqlxError;
use std::time::Duration;

/// Create a MySQL connection pool
pub async fn create_pool(database_url: &str) -> Result<MySqlPool, SqlxError> {
    MySqlPoolOptions::new()
        .max_connections(20)  // Increased from 5 to support concurrent enrichment (5 workers * 3 potential connections + buffer)
        .acquire_timeout(Duration::from_secs(10))  // Increased from 3s to handle temporary spikes
        .idle_timeout(Duration::from_secs(300))  // Close idle connections after 5 minutes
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
        include_str!("../../migrations/007_create_project_system_prompts_table.sql"),
        include_str!("../../migrations/008_create_enrichment_templates_table.sql"),
        include_str!("../../migrations/009_create_project_agent_configs_table.sql"),
        include_str!("../../migrations/010_create_enrichment_rules_table.sql"),
        include_str!("../../migrations/011_create_dynamic_node_types_table.sql"),
        include_str!("../../migrations/012_create_user_llm_providers_table.sql"),
        include_str!("../../migrations/013_create_task_model_configs_table.sql"),
        include_str!("../../migrations/014_create_global_llm_configs_table.sql"),
        include_str!("../../migrations/015_create_available_models_table.sql"),
        include_str!("../../migrations/016_create_llm_request_logs_table.sql"),
        include_str!("../../migrations/017_update_project_configs_schema.sql"),
        include_str!("../../migrations/018_add_edge_rules_to_enrichment_templates.sql"),
        include_str!("../../migrations/020_fix_enrichment_templates_schema.sql"),
        include_str!("../../migrations/021_multi_template_support.sql"),
        include_str!("../../migrations/022_add_feature_edge_rules_to_default_templates.sql"),
        include_str!("../../migrations/023_add_node_classification_support.sql"),
        include_str!("../../migrations/024_seed_classification_enrichment_templates.sql"),
        include_str!("../../migrations/025_add_edge_rules_to_classification_templates.sql"),
        include_str!("../../migrations/026_fix_missing_columns.sql"),
    ];

    for (index, migration) in migrations.iter().enumerate() {
        log::info!("Running migration {}: {}", index + 1,
            &migration.lines().next().unwrap_or("").trim_start_matches("-- ").split('\n').next().unwrap_or(""));

        // Skip migrations with DELIMITER (stored procedures) as they're not supported by SQLx
        if migration.contains("DELIMITER") {
            log::warn!("Skipping migration {} due to DELIMITER statement (stored procedures not supported)", index + 1);
            continue;
        }

        // Split migration into individual statements
        // Handle the fact that some migrations contain multiple statements
        let statements: Vec<&str> = migration
            .split(';')
            .map(|s| s.trim())
            .filter(|s| !s.is_empty() && !s.starts_with("--"))
            .collect();

        for statement in statements {
            if !statement.trim().is_empty() {
                sqlx::query(statement).execute(pool).await?;
            }
        }
    }

    log::info!("All {} database migrations completed successfully", migrations.len());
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
