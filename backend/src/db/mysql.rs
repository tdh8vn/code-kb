use sqlx::mysql::{MySqlPool, MySqlPoolOptions};
use sqlx::Error as SqlxError;
use sqlx::Row;
use std::time::Duration;
use std::collections::HashSet;

/// Create a MySQL connection pool
pub async fn create_pool(database_url: &str) -> Result<MySqlPool, SqlxError> {
    log::info!("Creating MySQL connection pool...");
    let pool = MySqlPoolOptions::new()
        .max_connections(20)  // Support concurrent enrichment (5 workers * 3 potential connections + buffer)
        .min_connections(2)   // Keep 2 connections warm to avoid cold start delays
        .acquire_timeout(Duration::from_secs(30))  // Allow 30s for initial connection during startup
        .acquire_slow_threshold(Duration::from_secs(3))  // Warn if acquire takes >3s
        .idle_timeout(Duration::from_secs(600))  // Close idle connections after 10 minutes
        .max_lifetime(Duration::from_secs(1800))  // Recycle connections after 30 minutes
        .connect(database_url)
        .await?;

    log::info!("MySQL connection pool created successfully");
    Ok(pool)
}

/// Ensure the migrations tracking table exists
async fn ensure_migrations_table(pool: &MySqlPool) -> Result<(), SqlxError> {
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS _schema_migrations (
            version VARCHAR(255) PRIMARY KEY,
            executed_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
        )
        "#
    )
    .execute(pool)
    .await?;
    Ok(())
}

/// Get list of already executed migrations
async fn get_executed_migrations(pool: &MySqlPool) -> Result<HashSet<String>, SqlxError> {
    let rows = sqlx::query("SELECT version FROM _schema_migrations")
        .fetch_all(pool)
        .await?;

    let versions: HashSet<String> = rows
        .iter()
        .map(|row| row.get::<String, _>("version"))
        .collect();

    Ok(versions)
}

/// Mark a migration as executed
async fn mark_migration_executed(pool: &MySqlPool, version: &str) -> Result<(), SqlxError> {
    sqlx::query("INSERT INTO _schema_migrations (version) VALUES (?)")
        .bind(version)
        .execute(pool)
        .await?;
    Ok(())
}

/// Run database migrations (only executes migrations that haven't been run yet)
pub async fn run_migrations(pool: &MySqlPool) -> Result<(), SqlxError> {
    // Ensure migrations tracking table exists
    ensure_migrations_table(pool).await?;

    // Get already executed migrations
    let executed = get_executed_migrations(pool).await?;

    // Define migrations with their version identifiers
    let migrations: Vec<(&str, &str)> = vec![
        ("001_create_users_table", include_str!("../../migrations/001_create_users_table.sql")),
        ("002_create_projects_table", include_str!("../../migrations/002_create_projects_table.sql")),
        ("003_create_project_configs_table", include_str!("../../migrations/003_create_project_configs_table.sql")),
        ("004_create_indexing_jobs_table", include_str!("../../migrations/004_create_indexing_jobs_table.sql")),
        ("005_create_api_keys_table", include_str!("../../migrations/005_create_api_keys_table.sql")),
        ("006_create_refresh_tokens_table", include_str!("../../migrations/006_create_refresh_tokens_table.sql")),
        ("007_create_project_system_prompts_table", include_str!("../../migrations/007_create_project_system_prompts_table.sql")),
        ("008_create_enrichment_templates_table", include_str!("../../migrations/008_create_enrichment_templates_table.sql")),
        ("009_create_project_agent_configs_table", include_str!("../../migrations/009_create_project_agent_configs_table.sql")),
        ("010_create_enrichment_rules_table", include_str!("../../migrations/010_create_enrichment_rules_table.sql")),
        ("011_create_dynamic_node_types_table", include_str!("../../migrations/011_create_dynamic_node_types_table.sql")),
        ("012_create_user_llm_providers_table", include_str!("../../migrations/012_create_user_llm_providers_table.sql")),
        ("013_create_task_model_configs_table", include_str!("../../migrations/013_create_task_model_configs_table.sql")),
        ("014_create_global_llm_configs_table", include_str!("../../migrations/014_create_global_llm_configs_table.sql")),
        ("015_create_available_models_table", include_str!("../../migrations/015_create_available_models_table.sql")),
        ("016_create_llm_request_logs_table", include_str!("../../migrations/016_create_llm_request_logs_table.sql")),
        ("017_update_project_configs_schema", include_str!("../../migrations/017_update_project_configs_schema.sql")),
        ("018_add_edge_rules_to_enrichment_templates", include_str!("../../migrations/018_add_edge_rules_to_enrichment_templates.sql")),
        ("020_fix_enrichment_templates_schema", include_str!("../../migrations/020_fix_enrichment_templates_schema.sql")),
        ("021_multi_template_support", include_str!("../../migrations/021_multi_template_support.sql")),
        ("022_add_feature_edge_rules_to_default_templates", include_str!("../../migrations/022_add_feature_edge_rules_to_default_templates.sql")),
        ("023_add_node_classification_support", include_str!("../../migrations/023_add_node_classification_support.sql")),
        ("024_seed_classification_enrichment_templates", include_str!("../../migrations/024_seed_classification_enrichment_templates.sql")),
        ("025_add_edge_rules_to_classification_templates", include_str!("../../migrations/025_add_edge_rules_to_classification_templates.sql")),
        ("026_fix_missing_columns", include_str!("../../migrations/026_fix_missing_columns.sql")),
        ("033_add_missing_default_template_columns", include_str!("../../migrations/033_add_missing_default_template_columns.sql")),
        ("036_create_selective_enrichment_jobs", include_str!("../../migrations/036_create_selective_enrichment_jobs.sql")),
        ("037_add_file_enrichment_template", include_str!("../../migrations/037_add_file_enrichment_template.sql")),
        ("038_change_entity_type_to_varchar", include_str!("../../migrations/038_change_entity_type_to_varchar.sql")),
        ("039_ipa_enrichment_templates", include_str!("../../migrations/039_ipa_enrichment_templates.sql")),
        ("040_ipa_additional_enrichment_templates", include_str!("../../migrations/040_ipa_additional_enrichment_templates.sql")),
    ];

    let mut executed_count = 0;
    let mut skipped_count = 0;

    for (version, migration) in migrations.iter() {
        // Skip if already executed
        if executed.contains(*version) {
            skipped_count += 1;
            continue;
        }

        log::info!("Running migration: {}", version);

        // Skip migrations with DELIMITER (stored procedures) as they're not supported by SQLx
        if migration.contains("DELIMITER") {
            log::warn!("Skipping migration {} due to DELIMITER statement (stored procedures not supported)", version);
            mark_migration_executed(pool, version).await?;
            executed_count += 1;
            continue;
        }

        // Split migration into individual statements
        // Handle the fact that some migrations contain multiple statements
        let statements: Vec<&str> = migration
            .split(';')
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .collect();

        for statement in statements {
            // Skip pure comment statements (all lines start with --)
            // But keep statements that have SQL after comments
            let non_comment_lines: Vec<&str> = statement
                .lines()
                .filter(|line| {
                    let trimmed = line.trim();
                    !trimmed.is_empty() && !trimmed.starts_with("--")
                })
                .collect();

            if non_comment_lines.is_empty() {
                // Statement is only comments, skip it
                continue;
            }

            // Execute the full statement (including comments - MySQL handles them fine)
            if !statement.trim().is_empty() {
                if let Err(e) = sqlx::query(statement).execute(pool).await {
                    log::error!("Migration {} statement failed: {}", version, e);
                    log::error!("Failed SQL: {}", &statement[..statement.len().min(200)]);
                    return Err(e);
                }
            }
        }

        // Mark migration as executed
        mark_migration_executed(pool, version).await?;
        executed_count += 1;
    }

    if executed_count > 0 {
        log::info!("Executed {} new migration(s), skipped {} already applied", executed_count, skipped_count);
    } else {
        log::info!("Database schema is up to date ({} migrations already applied)", skipped_count);
    }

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
