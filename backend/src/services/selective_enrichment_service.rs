//! Selective Enrichment Service
//!
//! This module provides services for running selective enrichment jobs:
//! - Run individual classification templates on entity subsets
//! - Run individual enrichment rules on entity subsets
//! - Re-run all enrichment with optional filters
//!
//! Key features:
//! - Filter by node types, file paths, and qualified names
//! - Preview affected entities before execution
//! - Progress tracking for long-running jobs
//! - Force override option for re-processing enriched entities

use std::collections::HashMap;
use std::sync::Arc;
use std::path::Path;
use chrono::Utc;
use log::{debug, info, warn, error};
use sqlx::MySqlPool;
use uuid::Uuid;

use crate::ai::LLMProvider;
use crate::config::TaskModelsConfig;
use crate::db::falkordb::FalkorDBClient;
use crate::db::graph_schema::get_graph_name;
use crate::error::AppError;
use crate::models::{
    SelectiveJobType, SelectiveJobStatus,
    SelectiveEnrichmentJobRow, SelectiveEnrichmentJobResponse, SelectiveEnrichmentJobInfo,
    EntityFilter, CreateSelectiveJobRequest,
    PreviewEnrichmentRequest, PreviewEnrichmentResponse, PreviewEntity, PreviewSummary,
    ResultSummary, EntityTypeStats, JobError,
    RunClassificationTemplateRequest, RunEnrichmentRuleRequest, RunAllEnrichmentRequest,
};
use crate::models::classification_template::{ClassificationInput, ClassificationMetadata};
use crate::services::{
    ClassificationService, CustomEnrichmentService,
    EnrichmentRuleService, EnrichmentTemplateService,
    DescriptionSynthesisService, DescriptionSynthesisInput,
};

use super::project_logger::{log_info, log_debug, log_error};

// ============================================================================
// CONSTANTS
// ============================================================================

/// Cost per entity for classification (estimated USD)
const CLASSIFICATION_COST_PER_ENTITY: f64 = 0.001;
/// Cost per entity for enrichment (estimated USD)
const ENRICHMENT_COST_PER_ENTITY: f64 = 0.01;
/// Cost per entity for description synthesis (estimated USD)
const DESCRIPTION_SYNTHESIS_COST_PER_ENTITY: f64 = 0.002;
/// Time per entity for classification (seconds)
const CLASSIFICATION_TIME_PER_ENTITY: f64 = 0.5;
/// Time per entity for enrichment (seconds)
const ENRICHMENT_TIME_PER_ENTITY: f64 = 2.0;

// ============================================================================
// SERVICE IMPLEMENTATION
// ============================================================================

/// Selective Enrichment Service
///
/// Handles creation, execution, and management of selective enrichment jobs.
#[derive(Clone)]
pub struct SelectiveEnrichmentService {
    db_pool: MySqlPool,
    falkordb_client: FalkorDBClient,
    classification_service: ClassificationService,
    custom_enrichment_service: Option<CustomEnrichmentService>,
    description_synthesis_service: Option<DescriptionSynthesisService>,
    rule_service: EnrichmentRuleService,
    template_service: EnrichmentTemplateService,
}

impl SelectiveEnrichmentService {
    /// Create a new SelectiveEnrichmentService
    pub fn new(
        db_pool: MySqlPool,
        falkordb_client: FalkorDBClient,
    ) -> Self {
        let classification_service = ClassificationService::new(db_pool.clone());
        let rule_service = EnrichmentRuleService::new(db_pool.clone());
        let template_service = EnrichmentTemplateService::new(db_pool.clone());

        Self {
            db_pool,
            falkordb_client,
            classification_service,
            custom_enrichment_service: None,
            description_synthesis_service: None,
            rule_service,
            template_service,
        }
    }

    /// Create with LLM provider for full enrichment capabilities
    pub fn with_llm(
        db_pool: MySqlPool,
        falkordb_client: FalkorDBClient,
        llm_provider: Arc<dyn LLMProvider>,
        task_models: Option<TaskModelsConfig>,
    ) -> Self {
        let classification_service = ClassificationService::with_llm(
            db_pool.clone(),
            llm_provider.clone(),
        );
        let rule_service = EnrichmentRuleService::new(db_pool.clone());
        let template_service = EnrichmentTemplateService::new(db_pool.clone());

        let (custom_enrichment_service, description_synthesis_service) = if let Some(ref config) = task_models {
            (
                Some(CustomEnrichmentService::with_task_models(
                    db_pool.clone(),
                    falkordb_client.clone(),
                    llm_provider.clone(),
                    config.clone(),
                )),
                Some(DescriptionSynthesisService::with_task_models(
                    db_pool.clone(),
                    falkordb_client.clone(),
                    llm_provider.clone(),
                    config.clone(),
                )),
            )
        } else {
            (
                Some(CustomEnrichmentService::new(
                    db_pool.clone(),
                    falkordb_client.clone(),
                    llm_provider.clone(),
                )),
                Some(DescriptionSynthesisService::new(
                    db_pool.clone(),
                    falkordb_client.clone(),
                    llm_provider.clone(),
                )),
            )
        };

        Self {
            db_pool,
            falkordb_client,
            classification_service,
            custom_enrichment_service,
            description_synthesis_service,
            rule_service,
            template_service,
        }
    }

    // ========================================================================
    // JOB CRUD OPERATIONS
    // ========================================================================

    /// Create a new selective enrichment job
    pub async fn create_job(
        &self,
        request: CreateSelectiveJobRequest,
    ) -> Result<SelectiveEnrichmentJobResponse, AppError> {
        // Check for active jobs on this project
        if self.has_active_job(&request.project_id).await? {
            return Err(AppError::BadRequest(
                "A selective enrichment job is already running for this project".to_string()
            ));
        }

        let id = Uuid::new_v4().to_string();
        let now = Utc::now().timestamp();

        // Serialize filter arrays to JSON
        let filter_node_types = request.filter.node_types
            .as_ref()
            .map(|v| serde_json::to_string(v).ok())
            .flatten();
        let filter_file_paths = request.filter.file_paths
            .as_ref()
            .map(|v| serde_json::to_string(v).ok())
            .flatten();
        let filter_qualified_names = request.filter.qualified_names
            .as_ref()
            .map(|v| serde_json::to_string(v).ok())
            .flatten();

        // Get estimates
        let preview = self.preview_affected_entities(&PreviewEnrichmentRequest {
            job_type: request.job_type,
            project_id: Some(request.project_id.clone()),
            template_id: request.template_id.clone(),
            rule_id: request.rule_id.clone(),
            filter: request.filter.clone(),
            force_override: request.force_override,
        }).await?;

        sqlx::query(
            r#"INSERT INTO selective_enrichment_jobs
               (id, project_id, job_type, template_id, rule_id,
                filter_node_types, filter_file_paths, filter_qualified_names,
                force_override, dry_run, status,
                total_entities, estimated_cost, estimated_time_seconds,
                created_at, updated_at)
               VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"#
        )
        .bind(&id)
        .bind(&request.project_id)
        .bind(request.job_type.to_string())
        .bind(&request.template_id)
        .bind(&request.rule_id)
        .bind(&filter_node_types)
        .bind(&filter_file_paths)
        .bind(&filter_qualified_names)
        .bind(request.force_override)
        .bind(request.dry_run)
        .bind(SelectiveJobStatus::Pending.to_string())
        .bind(preview.summary.will_be_processed)
        .bind(preview.estimated_cost)
        .bind(preview.estimated_time_seconds)
        .bind(now)
        .bind(now)
        .execute(&self.db_pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        log_info(&request.project_id, "SELECTIVE_JOB_CREATED", &format!(
            "Created selective job {} ({:?}) with {} entities",
            id, request.job_type, preview.summary.will_be_processed
        ));

        self.get_job(&id).await
    }

    /// Get a selective enrichment job by ID
    pub async fn get_job(&self, job_id: &str) -> Result<SelectiveEnrichmentJobResponse, AppError> {
        let row = sqlx::query_as::<_, SelectiveEnrichmentJobRow>(
            r#"SELECT
                 id, project_id, job_type, template_id, rule_id,
                 CAST(filter_node_types AS CHAR) as filter_node_types,
                 CAST(filter_file_paths AS CHAR) as filter_file_paths,
                 CAST(filter_qualified_names AS CHAR) as filter_qualified_names,
                 force_override, dry_run, status,
                 total_entities, processed_entities, enriched_entities,
                 skipped_entities, failed_entities,
                 estimated_cost, actual_cost, estimated_time_seconds,
                 CAST(result_summary AS CHAR) as result_summary, error_message,
                 UNIX_TIMESTAMP(started_at) as started_at,
                 UNIX_TIMESTAMP(completed_at) as completed_at,
                 UNIX_TIMESTAMP(created_at) as created_at,
                 UNIX_TIMESTAMP(updated_at) as updated_at
               FROM selective_enrichment_jobs
               WHERE id = ?"#
        )
        .bind(job_id)
        .fetch_optional(&self.db_pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?
        .ok_or_else(|| AppError::NotFound(format!("Selective job not found: {}", job_id)))?;

        let mut response: SelectiveEnrichmentJobResponse = row.try_into()
            .map_err(|e: String| AppError::InternalError(e))?;

        // Populate template/rule names
        if let Some(ref template_id) = response.template_id {
            if let Ok(template) = self.classification_service.get_template(template_id).await {
                response.template_name = Some(template.template_name);
            }
        }

        if let Some(ref rule_id) = response.rule_id {
            if let Ok(rule) = self.rule_service.get_rule(rule_id).await {
                response.rule_name = Some(rule.rule_name);
            }
        }

        Ok(response)
    }

    /// List all selective jobs for a project
    pub async fn list_jobs(&self, project_id: &str) -> Result<Vec<SelectiveEnrichmentJobInfo>, AppError> {
        let rows = sqlx::query_as::<_, SelectiveEnrichmentJobRow>(
            r#"SELECT
                 id, project_id, job_type, template_id, rule_id,
                 CAST(filter_node_types AS CHAR) as filter_node_types,
                 CAST(filter_file_paths AS CHAR) as filter_file_paths,
                 CAST(filter_qualified_names AS CHAR) as filter_qualified_names,
                 force_override, dry_run, status,
                 total_entities, processed_entities, enriched_entities,
                 skipped_entities, failed_entities,
                 estimated_cost, actual_cost, estimated_time_seconds,
                 CAST(result_summary AS CHAR) as result_summary, error_message,
                 UNIX_TIMESTAMP(started_at) as started_at,
                 UNIX_TIMESTAMP(completed_at) as completed_at,
                 UNIX_TIMESTAMP(created_at) as created_at,
                 UNIX_TIMESTAMP(updated_at) as updated_at
               FROM selective_enrichment_jobs
               WHERE project_id = ?
               ORDER BY created_at DESC
               LIMIT 50"#
        )
        .bind(project_id)
        .fetch_all(&self.db_pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        let mut jobs = Vec::new();
        for row in rows {
            let job_type: SelectiveJobType = row.job_type.parse()
                .map_err(|e: String| AppError::InternalError(e))?;
            let status: SelectiveJobStatus = row.status.parse()
                .map_err(|e: String| AppError::InternalError(e))?;

            let progress_percentage = if row.total_entities > 0 {
                (row.processed_entities as f64 / row.total_entities as f64) * 100.0
            } else {
                0.0
            };

            // Get template/rule names
            let mut template_name = None;
            let mut rule_name = None;

            if let Some(ref template_id) = row.template_id {
                if let Ok(template) = self.classification_service.get_template(template_id).await {
                    template_name = Some(template.template_name);
                }
            }

            if let Some(ref rule_id) = row.rule_id {
                if let Ok(rule) = self.rule_service.get_rule(rule_id).await {
                    rule_name = Some(rule.rule_name);
                }
            }

            jobs.push(SelectiveEnrichmentJobInfo {
                id: row.id,
                job_type,
                template_name,
                rule_name,
                status,
                total_entities: row.total_entities,
                processed_entities: row.processed_entities,
                progress_percentage,
                estimated_cost: row.estimated_cost,
                actual_cost: row.actual_cost,
                created_at: row.created_at,
            });
        }

        Ok(jobs)
    }

    /// Check if project has an active selective job
    pub async fn has_active_job(&self, project_id: &str) -> Result<bool, AppError> {
        let count: (i64,) = sqlx::query_as(
            r#"SELECT COUNT(*) FROM selective_enrichment_jobs
               WHERE project_id = ? AND status IN ('pending', 'running')"#
        )
        .bind(project_id)
        .fetch_one(&self.db_pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(count.0 > 0)
    }

    /// Cancel a selective enrichment job
    pub async fn cancel_job(&self, job_id: &str) -> Result<(), AppError> {
        let job = self.get_job(job_id).await?;

        if job.status != SelectiveJobStatus::Pending && job.status != SelectiveJobStatus::Running {
            return Err(AppError::BadRequest(format!(
                "Cannot cancel job in {} status", job.status
            )));
        }

        let now = Utc::now().timestamp();
        sqlx::query(
            r#"UPDATE selective_enrichment_jobs
               SET status = ?, completed_at = ?, updated_at = ?
               WHERE id = ?"#
        )
        .bind(SelectiveJobStatus::Cancelled.to_string())
        .bind(now)
        .bind(now)
        .bind(job_id)
        .execute(&self.db_pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        log_info(&job.project_id, "SELECTIVE_JOB_CANCELLED", &format!(
            "Cancelled selective job {}", job_id
        ));

        Ok(())
    }

    // ========================================================================
    // PREVIEW FUNCTIONALITY
    // ========================================================================

    /// Preview affected entities without executing
    pub async fn preview_affected_entities(
        &self,
        request: &PreviewEnrichmentRequest,
    ) -> Result<PreviewEnrichmentResponse, AppError> {
        // Get project_id from template or rule
        let project_id = self.get_project_id_for_preview(request).await?;
        let graph_name = get_graph_name(&project_id);

        // Build query based on job type and filters
        let entities = self.query_matching_entities(
            &graph_name,
            &request.job_type,
            &request.template_id,
            &request.rule_id,
            &request.filter,
            request.force_override,
            100, // Limit for preview
        ).await?;

        // Count totals
        let total_entities = self.count_matching_entities(
            &graph_name,
            &request.job_type,
            &request.template_id,
            &request.rule_id,
            &request.filter,
            request.force_override,
        ).await?;

        // Calculate estimates
        let will_be_processed = total_entities.will_be_processed;
        let estimated_cost = match request.job_type {
            SelectiveJobType::ClassificationTemplate => {
                will_be_processed as f64 * CLASSIFICATION_COST_PER_ENTITY
            }
            SelectiveJobType::EnrichmentRule => {
                will_be_processed as f64 * ENRICHMENT_COST_PER_ENTITY
            }
            SelectiveJobType::All => {
                will_be_processed as f64 * (CLASSIFICATION_COST_PER_ENTITY + ENRICHMENT_COST_PER_ENTITY)
            }
        };

        let estimated_time = match request.job_type {
            SelectiveJobType::ClassificationTemplate => {
                will_be_processed as f64 * CLASSIFICATION_TIME_PER_ENTITY
            }
            SelectiveJobType::EnrichmentRule => {
                will_be_processed as f64 * ENRICHMENT_TIME_PER_ENTITY
            }
            SelectiveJobType::All => {
                will_be_processed as f64 * (CLASSIFICATION_TIME_PER_ENTITY + ENRICHMENT_TIME_PER_ENTITY)
            }
        };

        Ok(PreviewEnrichmentResponse {
            affected_entities: entities,
            summary: PreviewSummary {
                total_matched: total_entities.total_matched,
                will_be_processed: total_entities.will_be_processed,
                will_be_skipped: total_entities.will_be_skipped,
                skip_reasons: total_entities.skip_reasons,
            },
            estimated_cost,
            estimated_time_seconds: estimated_time as i32,
        })
    }

    // ========================================================================
    // JOB EXECUTION
    // ========================================================================

    /// Execute a selective enrichment job
    pub async fn execute_job(&self, job_id: &str) -> Result<(), AppError> {
        let job = self.get_job(job_id).await?;

        if job.status != SelectiveJobStatus::Pending {
            return Err(AppError::BadRequest(format!(
                "Cannot execute job in {} status", job.status
            )));
        }

        // Update status to running
        self.update_job_status(job_id, SelectiveJobStatus::Running, None).await?;

        log_info(&job.project_id, "SELECTIVE_JOB_STARTED", &format!(
            "Starting selective job {} ({:?})", job_id, job.job_type
        ));

        // Execute based on job type
        let result = match job.job_type {
            SelectiveJobType::ClassificationTemplate => {
                self.execute_classification_job(&job).await
            }
            SelectiveJobType::EnrichmentRule => {
                self.execute_enrichment_rule_job(&job).await
            }
            SelectiveJobType::All => {
                self.execute_all_enrichment_job(&job).await
            }
        };

        // Update final status
        match result {
            Ok(summary) => {
                self.complete_job(job_id, summary).await?;
                log_info(&job.project_id, "SELECTIVE_JOB_COMPLETED", &format!(
                    "Completed selective job {}", job_id
                ));
            }
            Err(e) => {
                self.fail_job(job_id, &e.to_string()).await?;
                log_error(&job.project_id, "SELECTIVE_JOB_FAILED", &format!(
                    "Failed selective job {}: {}", job_id, e
                ));
            }
        }

        Ok(())
    }

    /// Execute classification template job
    async fn execute_classification_job(
        &self,
        job: &SelectiveEnrichmentJobResponse,
    ) -> Result<ResultSummary, AppError> {
        let _template_id = job.template_id.as_ref()
            .ok_or_else(|| AppError::BadRequest("Template ID required for classification job".to_string()))?;

        let graph_name = get_graph_name(&job.project_id);

        // Get all matching entities
        let entities = self.query_all_matching_entities(
            &graph_name,
            &job.job_type,
            &job.template_id,
            &job.rule_id,
            &job.filter,
            job.force_override,
        ).await?;

        let mut stats_by_type: HashMap<String, EntityTypeStats> = HashMap::new();
        let mut errors: Vec<JobError> = Vec::new();
        let mut enriched_count = 0;
        let skipped_count = 0;
        let mut failed_count = 0;
        let mut actual_cost = 0.0;

        // Process each entity
        for (idx, entity) in entities.iter().enumerate() {
            // Check if job was cancelled
            if self.is_job_cancelled(&job.id).await? {
                break;
            }

            // Update progress every 10 entities (skip idx=0 to avoid starting at 0%)
            if idx > 0 && idx % 10 == 0 {
                self.update_job_progress(
                    &job.id,
                    (idx + 1) as i32,
                    enriched_count,
                    skipped_count as i32,
                    failed_count,
                    actual_cost,
                ).await?;
            }

            // Build classification input with cleaned paths and loaded source code
            let relative_file_path = self.get_relative_file_path(&entity.file_path, &job.project_id);
            let clean_qualified_name = self.get_clean_qualified_name(&entity.qualified_name, &job.project_id);
            let source_code = self.load_source_code(&entity.file_path, None, None);

            // Build metadata from entity for detection rule matching
            let metadata = ClassificationMetadata {
                markers: entity.decorators.clone(),
                modifiers: vec![],
                extends: entity.extends.clone(),
                implements: entity.implements.clone(),
                package: None,
                parameter_count: entity.params_count,
                return_type: None,
                line_count: entity.line_count,
            };

            let input = ClassificationInput {
                node_type: entity.entity_type.clone(),
                qualified_name: clean_qualified_name,
                name: entity.entity_name.clone(),
                file_path: relative_file_path,
                source_code,
                metadata,
            };

            // Run classification
            match self.classification_service.classify_node(&job.project_id, &input).await {
                Ok(result) => {
                    // Store classification on node
                    if let Err(e) = self.store_classification_on_node(
                        &graph_name,
                        &entity.qualified_name,
                        &result.node_classifications,
                        result.confidence,
                    ).await {
                        warn!("Failed to store classification for {}: {}", entity.qualified_name, e);
                        failed_count += 1;
                        errors.push(JobError {
                            entity_name: entity.entity_name.clone(),
                            qualified_name: entity.qualified_name.clone(),
                            error_message: e.to_string(),
                        });
                    } else {
                        enriched_count += 1;
                        actual_cost += CLASSIFICATION_COST_PER_ENTITY;

                        // Update stats by type
                        let stats = stats_by_type.entry(entity.entity_type.clone())
                            .or_insert(EntityTypeStats { total: 0, enriched: 0, skipped: 0, failed: 0 });
                        stats.total += 1;
                        stats.enriched += 1;
                    }
                }
                Err(e) => {
                    failed_count += 1;
                    errors.push(JobError {
                        entity_name: entity.entity_name.clone(),
                        qualified_name: entity.qualified_name.clone(),
                        error_message: e.to_string(),
                    });

                    let stats = stats_by_type.entry(entity.entity_type.clone())
                        .or_insert(EntityTypeStats { total: 0, enriched: 0, skipped: 0, failed: 0 });
                    stats.total += 1;
                    stats.failed += 1;
                }
            }
        }

        // Final progress update
        self.update_job_progress(
            &job.id,
            entities.len() as i32,
            enriched_count,
            skipped_count as i32,
            failed_count,
            actual_cost,
        ).await?;

        Ok(ResultSummary {
            by_entity_type: Some(stats_by_type),
            by_file: None,
            errors: if errors.is_empty() { None } else { Some(errors) },
        })
    }

    /// Execute enrichment rule job
    async fn execute_enrichment_rule_job(
        &self,
        job: &SelectiveEnrichmentJobResponse,
    ) -> Result<ResultSummary, AppError> {
        let custom_service = self.custom_enrichment_service.as_ref()
            .ok_or_else(|| AppError::InternalError("LLM provider not configured".to_string()))?;

        let _rule_id = job.rule_id.as_ref()
            .ok_or_else(|| AppError::BadRequest("Rule ID required for enrichment rule job".to_string()))?;

        let graph_name = get_graph_name(&job.project_id);

        // Get all matching entities
        let entities = self.query_all_matching_entities(
            &graph_name,
            &job.job_type,
            &job.template_id,
            &job.rule_id,
            &job.filter,
            job.force_override,
        ).await?;

        let mut stats_by_type: HashMap<String, EntityTypeStats> = HashMap::new();
        let mut errors: Vec<JobError> = Vec::new();
        let mut enriched_count = 0;
        let mut skipped_count = 0;
        let mut failed_count = 0;
        let mut actual_cost = 0.0;

        // Process each entity
        for (idx, entity) in entities.iter().enumerate() {
            // Check if job was cancelled
            if self.is_job_cancelled(&job.id).await? {
                break;
            }

            // Update progress every 5 entities (skip idx=0 to avoid starting at 0%)
            if idx > 0 && idx % 5 == 0 {
                self.update_job_progress(
                    &job.id,
                    (idx + 1) as i32,
                    enriched_count,
                    skipped_count,
                    failed_count,
                    actual_cost,
                ).await?;
            }

            // Build enrichment input
            let entity_type = match entity.entity_type.as_str() {
                "Class" => crate::models::EnrichmentEntityType::Class,
                "Method" => crate::models::EnrichmentEntityType::Method,
                "Module" => crate::models::EnrichmentEntityType::Module,
                _ => {
                    skipped_count += 1;
                    continue;
                }
            };

            let input = crate::services::CustomEnrichmentInput {
                qualified_name: entity.qualified_name.clone(),
                entity_type,
                name: entity.entity_name.clone(),
                file_path: entity.file_path.clone(),
                language: String::new(),
                source_code: String::new(),
                context: None,
                markers: vec![],
                extends: None,
                implements: vec![],
                start_line: None,
                end_line: None,
                node_type_override: None,
            };

            // Run enrichment
            match custom_service.enrich_entity(&job.project_id, input).await {
                Ok(result) => {
                    if result.validation_passed {
                        enriched_count += 1;
                        actual_cost += ENRICHMENT_COST_PER_ENTITY;

                        let stats = stats_by_type.entry(entity.entity_type.clone())
                            .or_insert(EntityTypeStats { total: 0, enriched: 0, skipped: 0, failed: 0 });
                        stats.total += 1;
                        stats.enriched += 1;
                    } else {
                        skipped_count += 1;

                        let stats = stats_by_type.entry(entity.entity_type.clone())
                            .or_insert(EntityTypeStats { total: 0, enriched: 0, skipped: 0, failed: 0 });
                        stats.total += 1;
                        stats.skipped += 1;
                    }
                }
                Err(e) => {
                    failed_count += 1;
                    errors.push(JobError {
                        entity_name: entity.entity_name.clone(),
                        qualified_name: entity.qualified_name.clone(),
                        error_message: e.to_string(),
                    });

                    let stats = stats_by_type.entry(entity.entity_type.clone())
                        .or_insert(EntityTypeStats { total: 0, enriched: 0, skipped: 0, failed: 0 });
                    stats.total += 1;
                    stats.failed += 1;
                }
            }
        }

        // Final progress update for enrichment phase
        self.update_job_progress(
            &job.id,
            entities.len() as i32,
            enriched_count,
            skipped_count,
            failed_count,
            actual_cost,
        ).await?;

        // Step 3: Description Synthesis (automatic after enrichment)
        if enriched_count > 0 {
            if let Some(ref synthesis_service) = self.description_synthesis_service {
                log_info(&job.project_id, "DESCRIPTION_SYNTHESIS_START", &format!(
                    "Starting description synthesis for {} enriched entities", enriched_count
                ));

                // Synthesize descriptions for all successfully enriched entities
                for entity in entities.iter() {
                    // Skip if job was cancelled
                    if self.is_job_cancelled(&job.id).await? {
                        break;
                    }

                    // Only synthesize for entities that were successfully enriched
                    if let Some(ref custom_service) = self.custom_enrichment_service {
                        // Build synthesis input from entity
                        let synthesis_input = DescriptionSynthesisInput {
                            qualified_name: entity.qualified_name.clone(),
                            node_type: entity.entity_type.clone(),
                            name: entity.entity_name.clone(),
                            file_path: entity.file_path.clone(),
                            enrichment_data: serde_json::Value::Null, // Will be loaded from graph
                            classifications: entity.current_classification
                                .as_ref()
                                .map(|c| vec![c.clone()])
                                .unwrap_or_default(),
                        };

                        // Synthesize description (fetches enrichment_data from graph)
                        match synthesis_service.synthesize_for_node(&job.project_id, &entity.qualified_name).await {
                            Ok(_) => {
                                actual_cost += DESCRIPTION_SYNTHESIS_COST_PER_ENTITY;
                            }
                            Err(e) => {
                                warn!("Description synthesis failed for {}: {}", entity.qualified_name, e);
                                // Don't fail the whole job, just log the error
                            }
                        }
                    }
                }

                log_info(&job.project_id, "DESCRIPTION_SYNTHESIS_COMPLETE", &format!(
                    "Description synthesis completed"
                ));
            }
        }

        Ok(ResultSummary {
            by_entity_type: Some(stats_by_type),
            by_file: None,
            errors: if errors.is_empty() { None } else { Some(errors) },
        })
    }

    /// Execute all enrichment job (classification + enrichment)
    async fn execute_all_enrichment_job(
        &self,
        job: &SelectiveEnrichmentJobResponse,
    ) -> Result<ResultSummary, AppError> {
        // This combines both classification and enrichment
        // For simplicity, we run classification first, then enrichment

        let graph_name = get_graph_name(&job.project_id);

        // Get all matching entities
        let entities = self.query_all_matching_entities(
            &graph_name,
            &job.job_type,
            &job.template_id,
            &job.rule_id,
            &job.filter,
            job.force_override,
        ).await?;

        let mut stats_by_type: HashMap<String, EntityTypeStats> = HashMap::new();
        let mut errors: Vec<JobError> = Vec::new();
        let mut enriched_count = 0;
        let mut skipped_count = 0;
        let mut failed_count = 0;
        let mut actual_cost = 0.0;

        // Process each entity
        for (idx, entity) in entities.iter().enumerate() {
            // Check if job was cancelled
            if self.is_job_cancelled(&job.id).await? {
                break;
            }

            // Update progress every 5 entities (skip idx=0 to avoid starting at 0%)
            if idx > 0 && idx % 5 == 0 {
                self.update_job_progress(
                    &job.id,
                    (idx + 1) as i32,
                    enriched_count,
                    skipped_count,
                    failed_count,
                    actual_cost,
                ).await?;
            }

            // If custom_enrichment_service is available, use it for both classification and enrichment
            // (it handles classification internally and stores the result)
            if let Some(ref custom_service) = self.custom_enrichment_service {
                let entity_type = match entity.entity_type.as_str() {
                    "Class" => crate::models::EnrichmentEntityType::Class,
                    "Method" => crate::models::EnrichmentEntityType::Method,
                    "Module" => crate::models::EnrichmentEntityType::Module,
                    _ => {
                        skipped_count += 1;
                        continue;
                    }
                };

                let enrichment_input = crate::services::CustomEnrichmentInput {
                    qualified_name: entity.qualified_name.clone(),
                    entity_type,
                    name: entity.entity_name.clone(),
                    file_path: entity.file_path.clone(),
                    language: String::new(),
                    source_code: String::new(),
                    context: None,
                    markers: vec![],
                    extends: None,
                    implements: vec![],
                    start_line: None,
                    end_line: None,
                    node_type_override: None,
                };

                match custom_service.enrich_entity(&job.project_id, enrichment_input).await {
                    Ok(result) => {
                        if result.validation_passed {
                            enriched_count += 1;
                            actual_cost += CLASSIFICATION_COST_PER_ENTITY + ENRICHMENT_COST_PER_ENTITY;

                            let stats = stats_by_type.entry(entity.entity_type.clone())
                                .or_insert(EntityTypeStats { total: 0, enriched: 0, skipped: 0, failed: 0 });
                            stats.total += 1;
                            stats.enriched += 1;
                        } else {
                            skipped_count += 1;

                            let stats = stats_by_type.entry(entity.entity_type.clone())
                                .or_insert(EntityTypeStats { total: 0, enriched: 0, skipped: 0, failed: 0 });
                            stats.total += 1;
                            stats.skipped += 1;
                        }
                    }
                    Err(e) => {
                        failed_count += 1;
                        errors.push(JobError {
                            entity_name: entity.entity_name.clone(),
                            qualified_name: entity.qualified_name.clone(),
                            error_message: e.to_string(),
                        });

                        let stats = stats_by_type.entry(entity.entity_type.clone())
                            .or_insert(EntityTypeStats { total: 0, enriched: 0, skipped: 0, failed: 0 });
                        stats.total += 1;
                        stats.failed += 1;
                    }
                }
            } else {
                // No custom_enrichment_service - only do classification
                let relative_file_path = self.get_relative_file_path(&entity.file_path, &job.project_id);
                let clean_qualified_name = self.get_clean_qualified_name(&entity.qualified_name, &job.project_id);
                let source_code = self.load_source_code(&entity.file_path, None, None);

                // Build metadata from entity for detection rule matching
                let metadata = ClassificationMetadata {
                    markers: entity.decorators.clone(),
                    modifiers: vec![],
                    extends: entity.extends.clone(),
                    implements: entity.implements.clone(),
                    package: None,
                    parameter_count: entity.params_count,
                    return_type: None,
                    line_count: entity.line_count,
                };

                let input = ClassificationInput {
                    node_type: entity.entity_type.clone(),
                    qualified_name: clean_qualified_name,
                    name: entity.entity_name.clone(),
                    file_path: relative_file_path,
                    source_code,
                    metadata,
                };

                match self.classification_service.classify_node(&job.project_id, &input).await {
                    Ok(result) => {
                        // Store the classification result to FalkorDB
                        if let Err(e) = self.store_classification_on_node(
                            &graph_name,
                            &entity.qualified_name,
                            &result.node_classifications,
                            result.confidence,
                        ).await {
                            warn!("Failed to store classification for {}: {}", entity.qualified_name, e);
                            failed_count += 1;
                            errors.push(JobError {
                                entity_name: entity.entity_name.clone(),
                                qualified_name: entity.qualified_name.clone(),
                                error_message: e.to_string(),
                            });
                        } else {
                            enriched_count += 1;
                            actual_cost += CLASSIFICATION_COST_PER_ENTITY;

                            let stats = stats_by_type.entry(entity.entity_type.clone())
                                .or_insert(EntityTypeStats { total: 0, enriched: 0, skipped: 0, failed: 0 });
                            stats.total += 1;
                            stats.enriched += 1;
                        }
                    }
                    Err(e) => {
                        warn!("Classification failed for {}: {}", entity.qualified_name, e);
                        failed_count += 1;
                        errors.push(JobError {
                            entity_name: entity.entity_name.clone(),
                            qualified_name: entity.qualified_name.clone(),
                            error_message: e.to_string(),
                        });

                        let stats = stats_by_type.entry(entity.entity_type.clone())
                            .or_insert(EntityTypeStats { total: 0, enriched: 0, skipped: 0, failed: 0 });
                        stats.total += 1;
                        stats.failed += 1;
                    }
                }
            }
        }

        // Final progress update for enrichment phase
        self.update_job_progress(
            &job.id,
            entities.len() as i32,
            enriched_count,
            skipped_count,
            failed_count,
            actual_cost,
        ).await?;

        // Step 3: Description Synthesis (automatic after enrichment)
        if enriched_count > 0 {
            if let Some(ref synthesis_service) = self.description_synthesis_service {
                log_info(&job.project_id, "DESCRIPTION_SYNTHESIS_START", &format!(
                    "Starting description synthesis for {} enriched entities", enriched_count
                ));

                // Synthesize descriptions for all successfully enriched entities
                for entity in entities.iter() {
                    // Skip if job was cancelled
                    if self.is_job_cancelled(&job.id).await? {
                        break;
                    }

                    // Synthesize description (fetches enrichment_data from graph)
                    match synthesis_service.synthesize_for_node(&job.project_id, &entity.qualified_name).await {
                        Ok(_) => {
                            actual_cost += DESCRIPTION_SYNTHESIS_COST_PER_ENTITY;
                        }
                        Err(e) => {
                            warn!("Description synthesis failed for {}: {}", entity.qualified_name, e);
                            // Don't fail the whole job, just log the error
                        }
                    }
                }

                log_info(&job.project_id, "DESCRIPTION_SYNTHESIS_COMPLETE", &format!(
                    "Description synthesis completed"
                ));
            }
        }

        Ok(ResultSummary {
            by_entity_type: Some(stats_by_type),
            by_file: None,
            errors: if errors.is_empty() { None } else { Some(errors) },
        })
    }

    // ========================================================================
    // HELPER METHODS
    // ========================================================================

    /// Get project ID from template or rule for preview
    async fn get_project_id_for_preview(
        &self,
        request: &PreviewEnrichmentRequest,
    ) -> Result<String, AppError> {
        // For "all" type or when project_id is directly provided
        if let Some(ref project_id) = request.project_id {
            return Ok(project_id.clone());
        }

        if let Some(ref template_id) = request.template_id {
            let template = self.classification_service.get_template(template_id).await?;
            return Ok(template.project_id);
        }

        if let Some(ref rule_id) = request.rule_id {
            let rule = self.rule_service.get_rule(rule_id).await?;
            return Ok(rule.project_id);
        }

        Err(AppError::BadRequest("Project ID, Template ID or Rule ID required".to_string()))
    }

    /// Query matching entities from FalkorDB
    async fn query_matching_entities(
        &self,
        graph_name: &str,
        job_type: &SelectiveJobType,
        template_id: &Option<String>,
        _rule_id: &Option<String>,
        filter: &EntityFilter,
        force_override: bool,
        limit: usize,
    ) -> Result<Vec<PreviewEntity>, AppError> {
        let where_clause = self.build_where_clause(job_type, template_id, filter, force_override).await?;

        // Schema V2: Using DefinitionNode with definition_type property
        // Return additional metadata for detection rule matching (decorators, extends, implements)
        let query = format!(
            r#"MATCH (n:DefinitionNode)
               WHERE n.definition_type IN ['Class', 'Method', 'Module', 'Function']
               {}
               RETURN n.qualified_name as qualified_name,
                      n.name as name,
                      n.definition_type as entity_type,
                      n.file_path as file_path,
                      n.node_classifications as classifications,
                      n.custom_enriched as is_enriched,
                      n.decorators as decorators,
                      n.extends as extends,
                      n.implements as implements,
                      n.start_line as start_line,
                      n.end_line as end_line,
                      n.params_count as params_count
               LIMIT {}"#,
            where_clause,
            limit
        );

        let result = self.falkordb_client.query_with_stats(graph_name, &query)
            .map_err(|e| AppError::DatabaseError(format!("FalkorDB query failed: {}", e)))?;

        let mut entities = Vec::new();

        // Skip header row (index 0)
        for row in result.data.iter().skip(1) {
            if row.len() >= 6 {
                let is_enriched = row.get(5)
                    .map(|s| s == "true" || s == "1")
                    .unwrap_or(false);

                let will_be_processed = force_override || !is_enriched;
                let skip_reason = if !will_be_processed {
                    Some("Already enriched".to_string())
                } else {
                    None
                };

                // Parse decorators from JSON array string (e.g., "[\"@Entity\", \"@Table\"]")
                let decorators: Vec<String> = row.get(6)
                    .and_then(|s| if s.is_empty() || s == "null" { None } else { serde_json::from_str(s).ok() })
                    .unwrap_or_default();

                // Parse extends (single string)
                let extends = row.get(7)
                    .filter(|s| !s.is_empty() && *s != "null")
                    .cloned();

                // Parse implements from JSON array string
                let implements: Vec<String> = row.get(8)
                    .and_then(|s| if s.is_empty() || s == "null" { None } else { serde_json::from_str(s).ok() })
                    .unwrap_or_default();

                // Calculate line_count from start_line and end_line
                let start_line: Option<usize> = row.get(9)
                    .and_then(|s| s.parse().ok());
                let end_line: Option<usize> = row.get(10)
                    .and_then(|s| s.parse().ok());
                let line_count = match (start_line, end_line) {
                    (Some(start), Some(end)) if end >= start => Some(end - start + 1),
                    _ => None,
                };

                // Parse params_count
                let params_count: Option<usize> = row.get(11)
                    .and_then(|s| s.parse().ok());

                // Parse node_classifications from JSON array string and take first element
                let current_classification: Option<String> = row.get(4)
                    .filter(|s| !s.is_empty() && *s != "null")
                    .and_then(|s| serde_json::from_str::<Vec<String>>(s).ok())
                    .and_then(|arr| arr.first().cloned())
                    .filter(|s| !s.is_empty() && s != "Unknown");

                entities.push(PreviewEntity {
                    qualified_name: row.get(0).cloned().unwrap_or_default(),
                    entity_name: row.get(1).cloned().unwrap_or_default(),
                    entity_type: row.get(2).cloned().unwrap_or_default(),
                    file_path: row.get(3).cloned().unwrap_or_default(),
                    current_classification,
                    is_enriched,
                    will_be_processed,
                    skip_reason,
                    decorators,
                    extends,
                    implements,
                    line_count,
                    params_count,
                });
            }
        }

        Ok(entities)
    }

    /// Query all matching entities (no limit)
    async fn query_all_matching_entities(
        &self,
        graph_name: &str,
        job_type: &SelectiveJobType,
        template_id: &Option<String>,
        rule_id: &Option<String>,
        filter: &EntityFilter,
        force_override: bool,
    ) -> Result<Vec<PreviewEntity>, AppError> {
        self.query_matching_entities(graph_name, job_type, template_id, rule_id, filter, force_override, 10000).await
    }

    /// Count matching entities
    async fn count_matching_entities(
        &self,
        graph_name: &str,
        job_type: &SelectiveJobType,
        template_id: &Option<String>,
        _rule_id: &Option<String>,
        filter: &EntityFilter,
        force_override: bool,
    ) -> Result<CountResult, AppError> {
        // First, get a count of ALL entities of the target type (for debugging)
        let template_node_type = if let Some(ref tid) = template_id {
            self.classification_service.get_template(tid).await
                .ok()
                .map(|t| t.node_type.clone())
        } else {
            None
        };

        // Debug: Count total entities without filters
        // Schema V2: Using DefinitionNode with definition_type property
        if let Some(ref node_type) = template_node_type {
            let debug_query = format!(
                "MATCH (n:DefinitionNode {{definition_type: '{}'}}) RETURN count(n) as count",
                node_type
            );
            if let Ok(debug_result) = self.falkordb_client.query_with_stats(graph_name, &debug_query) {
                let total_of_type = debug_result.data.get(1)
                    .and_then(|row| row.first())
                    .and_then(|s| s.parse::<i32>().ok())
                    .unwrap_or(0);

                // Count how many have valid classification (not null, not empty, not containing only 'Unknown')
                let valid_classified_query = format!(
                    "MATCH (n:DefinitionNode {{definition_type: '{}'}}) WHERE n.node_classifications IS NOT NULL AND size(n.node_classifications) > 0 AND n.node_classifications[0] <> 'Unknown' RETURN count(n) as count",
                    node_type
                );
                let valid_classified_count = if let Ok(result) = self.falkordb_client.query_with_stats(graph_name, &valid_classified_query) {
                    result.data.get(1)
                        .and_then(|row| row.first())
                        .and_then(|s| s.parse::<i32>().ok())
                        .unwrap_or(0)
                } else {
                    0
                };

                // Count how many have 'Unknown' as first classification
                let unknown_query = format!(
                    "MATCH (n:DefinitionNode {{definition_type: '{}'}}) WHERE n.node_classifications IS NOT NULL AND size(n.node_classifications) > 0 AND n.node_classifications[0] = 'Unknown' RETURN count(n) as count",
                    node_type
                );
                let unknown_count = if let Ok(result) = self.falkordb_client.query_with_stats(graph_name, &unknown_query) {
                    result.data.get(1)
                        .and_then(|row| row.first())
                        .and_then(|s| s.parse::<i32>().ok())
                        .unwrap_or(0)
                } else {
                    0
                };

                // Calculate unclassified (null or empty)
                let unclassified_count = total_of_type - valid_classified_count - unknown_count;

                info!(
                    "[SELECTIVE_DEBUG] Graph={}, NodeType={}: Total={}, ValidClassified={}, Unknown={}, Unclassified={}, force_override={}",
                    graph_name, node_type, total_of_type, valid_classified_count, unknown_count, unclassified_count, force_override
                );
            }
        }

        let where_clause = self.build_where_clause(job_type, template_id, filter, force_override).await?;

        // Count total matched
        // Schema V2: Using DefinitionNode with definition_type property
        let total_query = format!(
            r#"MATCH (n:DefinitionNode)
               WHERE n.definition_type IN ['Class', 'Method', 'Module', 'Function']
               {}
               RETURN count(n) as count"#,
            where_clause
        );

        debug!("Count query: {}", total_query);

        let total_result = self.falkordb_client.query_with_stats(graph_name, &total_query)
            .map_err(|e| AppError::DatabaseError(format!("FalkorDB query failed: {}", e)))?;

        let total_matched = total_result.data.get(1)
            .and_then(|row| row.first())
            .and_then(|s| s.parse::<i32>().ok())
            .unwrap_or(0);

        // Count already enriched (will be skipped if !force_override)
        // Schema V2: Using DefinitionNode with definition_type property
        let enriched_query = format!(
            r#"MATCH (n:DefinitionNode)
               WHERE n.definition_type IN ['Class', 'Method', 'Module', 'Function']
               {}
               AND n.custom_enriched = true
               RETURN count(n) as count"#,
            where_clause
        );

        let enriched_result = self.falkordb_client.query_with_stats(graph_name, &enriched_query)
            .map_err(|e| AppError::DatabaseError(format!("FalkorDB query failed: {}", e)))?;

        let already_enriched = enriched_result.data.get(1)
            .and_then(|row| row.first())
            .and_then(|s| s.parse::<i32>().ok())
            .unwrap_or(0);

        let will_be_skipped = if force_override { 0 } else { already_enriched };
        let will_be_processed = total_matched - will_be_skipped;

        let mut skip_reasons = HashMap::new();
        if will_be_skipped > 0 {
            skip_reasons.insert("already_enriched".to_string(), will_be_skipped);
        }

        info!(
            "[SELECTIVE_COUNT] total_matched={}, will_be_processed={}, will_be_skipped={}, force_override={}",
            total_matched, will_be_processed, will_be_skipped, force_override
        );

        Ok(CountResult {
            total_matched,
            will_be_processed,
            will_be_skipped,
            skip_reasons: if skip_reasons.is_empty() { None } else { Some(skip_reasons) },
        })
    }

    /// Build WHERE clause for FalkorDB query
    async fn build_where_clause(
        &self,
        job_type: &SelectiveJobType,
        template_id: &Option<String>,
        filter: &EntityFilter,
        force_override: bool,
    ) -> Result<String, AppError> {
        let mut conditions = Vec::new();

        // Filter by node types
        // Schema V2: Using definition_type property instead of labels
        if let Some(ref node_types) = filter.node_types {
            if !node_types.is_empty() {
                let types: Vec<String> = node_types.iter()
                    .map(|t| format!("'{}'", t))
                    .collect();
                conditions.push(format!("n.definition_type IN [{}]", types.join(", ")));
            }
        }

        // Filter by file paths (use CONTAINS for simple matching)
        if let Some(ref file_paths) = filter.file_paths {
            if !file_paths.is_empty() {
                let path_conditions: Vec<String> = file_paths.iter()
                    .map(|p| {
                        // Convert glob to simple contains
                        let pattern = p.replace("**", "").replace("*", "").replace("/", "");
                        format!("n.file_path CONTAINS '{}'", pattern)
                    })
                    .collect();
                conditions.push(format!("({})", path_conditions.join(" OR ")));
            }
        }

        // Filter by qualified names
        if let Some(ref qualified_names) = filter.qualified_names {
            if !qualified_names.is_empty() {
                let names: Vec<String> = qualified_names.iter()
                    .map(|n| format!("'{}'", n))
                    .collect();
                conditions.push(format!("n.qualified_name IN [{}]", names.join(", ")));
            }
        }

        // Filter by template node type
        // Schema V2: Using definition_type property instead of labels
        let mut template_node_type: Option<String> = None;
        if let Some(ref tid) = template_id {
            if let Ok(template) = self.classification_service.get_template(tid).await {
                template_node_type = Some(template.node_type.clone());
                conditions.push(format!("n.definition_type = '{}'", template.node_type));
            }
        }

        // Filter out already processed if not force_override
        // For ClassificationTemplate, we check if the specific template's classification has been applied
        // by checking if the node_classifications array is empty or contains only 'Unknown'
        if !force_override {
            match job_type {
                SelectiveJobType::ClassificationTemplate => {
                    // Only filter by unclassified if we want to skip already-classified entities
                    // Check if node_classifications is null, empty, or first element is 'Unknown'
                    // "Unknown" is treated as unclassified since it means no valid classification was assigned
                    conditions.push("(n.node_classifications IS NULL OR size(n.node_classifications) = 0 OR n.node_classifications[0] = 'Unknown')".to_string());
                }
                SelectiveJobType::EnrichmentRule | SelectiveJobType::All => {
                    conditions.push("(n.custom_enriched IS NULL OR n.custom_enriched = false)".to_string());
                }
            }
        }

        // Log the built conditions for debugging
        let where_clause = if conditions.is_empty() {
            String::new()
        } else {
            format!("AND {}", conditions.join(" AND "))
        };

        debug!(
            "Built WHERE clause for job_type={:?}, template_id={:?}, template_node_type={:?}, force_override={}: {}",
            job_type, template_id, template_node_type, force_override, where_clause
        );

        Ok(where_clause)
    }

    /// Store classification on node in FalkorDB
    async fn store_classification_on_node(
        &self,
        graph_name: &str,
        qualified_name: &str,
        classifications: &[String],
        confidence: f32,
    ) -> Result<(), AppError> {
        // Store as JSON array string - only node_classifications, no singular field
        let classifications_json = serde_json::to_string(classifications)
            .unwrap_or_else(|_| "[]".to_string());

        let query = format!(
            r#"MATCH (n {{qualified_name: '{}'}})
               SET n.node_classifications = '{}',
                   n.classification_confidence = {}"#,
            qualified_name.replace("'", "\\'"),
            classifications_json.replace("'", "\\'"),
            confidence
        );

        self.falkordb_client.query(graph_name, &query)
            .map_err(|e| AppError::DatabaseError(format!("Failed to update node: {}", e)))?;

        Ok(())
    }

    /// Update job status
    async fn update_job_status(
        &self,
        job_id: &str,
        status: SelectiveJobStatus,
        error_message: Option<&str>,
    ) -> Result<(), AppError> {
        let now = Utc::now().timestamp();

        let started_at = if status == SelectiveJobStatus::Running {
            Some(now)
        } else {
            None
        };

        sqlx::query(
            r#"UPDATE selective_enrichment_jobs
               SET status = ?,
                   started_at = COALESCE(started_at, ?),
                   error_message = COALESCE(?, error_message),
                   updated_at = ?
               WHERE id = ?"#
        )
        .bind(status.to_string())
        .bind(started_at)
        .bind(error_message)
        .bind(now)
        .bind(job_id)
        .execute(&self.db_pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(())
    }

    /// Update job progress
    async fn update_job_progress(
        &self,
        job_id: &str,
        processed: i32,
        enriched: i32,
        skipped: i32,
        failed: i32,
        actual_cost: f64,
    ) -> Result<(), AppError> {
        let now = Utc::now().timestamp();

        sqlx::query(
            r#"UPDATE selective_enrichment_jobs
               SET processed_entities = ?,
                   enriched_entities = ?,
                   skipped_entities = ?,
                   failed_entities = ?,
                   actual_cost = ?,
                   updated_at = ?
               WHERE id = ?"#
        )
        .bind(processed)
        .bind(enriched)
        .bind(skipped)
        .bind(failed)
        .bind(actual_cost)
        .bind(now)
        .bind(job_id)
        .execute(&self.db_pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(())
    }

    /// Complete job with summary
    async fn complete_job(
        &self,
        job_id: &str,
        summary: ResultSummary,
    ) -> Result<(), AppError> {
        let now = Utc::now().timestamp();
        let summary_json = serde_json::to_string(&summary)
            .map_err(|e| AppError::InternalError(format!("Failed to serialize summary: {}", e)))?;

        sqlx::query(
            r#"UPDATE selective_enrichment_jobs
               SET status = ?,
                   result_summary = ?,
                   completed_at = ?,
                   updated_at = ?
               WHERE id = ?"#
        )
        .bind(SelectiveJobStatus::Completed.to_string())
        .bind(&summary_json)
        .bind(now)
        .bind(now)
        .bind(job_id)
        .execute(&self.db_pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(())
    }

    /// Fail job with error message
    async fn fail_job(
        &self,
        job_id: &str,
        error_message: &str,
    ) -> Result<(), AppError> {
        let now = Utc::now().timestamp();

        sqlx::query(
            r#"UPDATE selective_enrichment_jobs
               SET status = ?,
                   error_message = ?,
                   completed_at = ?,
                   updated_at = ?
               WHERE id = ?"#
        )
        .bind(SelectiveJobStatus::Failed.to_string())
        .bind(error_message)
        .bind(now)
        .bind(now)
        .bind(job_id)
        .execute(&self.db_pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(())
    }

    /// Check if job was cancelled
    async fn is_job_cancelled(&self, job_id: &str) -> Result<bool, AppError> {
        let status: (String,) = sqlx::query_as(
            "SELECT status FROM selective_enrichment_jobs WHERE id = ?"
        )
        .bind(job_id)
        .fetch_one(&self.db_pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(status.0 == "cancelled")
    }

    // ========================================================================
    // PATH AND SOURCE CODE HELPERS
    // ========================================================================

    /// Convert absolute file path to relative path for display.
    /// Example: "./storage\<project_id>\source\JtProject\src\..." -> "JtProject/src/..."
    fn get_relative_file_path(&self, file_path: &str, project_id: &str) -> String {
        // Normalize slashes
        let normalized = file_path.replace('\\', "/");

        // Pattern to remove: ./storage/<project_id>/source/
        let storage_prefix = format!("./storage/{}/source/", project_id);
        let alt_storage_prefix = format!("storage/{}/source/", project_id);

        let relative = if normalized.contains(&storage_prefix) {
            normalized.split(&storage_prefix).last().unwrap_or(&normalized).to_string()
        } else if normalized.contains(&alt_storage_prefix) {
            normalized.split(&alt_storage_prefix).last().unwrap_or(&normalized).to_string()
        } else if let Some(pos) = normalized.find("/source/") {
            // Fallback: find /source/ and take everything after it
            normalized[pos + 8..].to_string()
        } else {
            normalized
        };

        relative
    }

    /// Remove project ID prefix from qualified name.
    /// Example: "<project_id>.JtProject.src.main.java.com.pkg.Class" -> "com.pkg.Class"
    fn get_clean_qualified_name(&self, qualified_name: &str, project_id: &str) -> String {
        // Remove project_id prefix if present
        let without_project_id = if qualified_name.starts_with(project_id) {
            qualified_name[project_id.len()..].trim_start_matches('.')
        } else {
            qualified_name
        };

        // For Java projects, find the actual package name (starts with com., org., etc.)
        // Common patterns: JtProject.src.main.java.com.xxx or src.main.java.com.xxx
        let common_prefixes = [
            ".src.main.java.",
            ".src.main.kotlin.",
            ".src.main.scala.",
            ".main.java.",
            ".main.kotlin.",
            "src.main.java.",
            "src.main.kotlin.",
        ];

        for prefix in common_prefixes {
            if let Some(pos) = without_project_id.find(prefix) {
                return without_project_id[pos + prefix.len()..].to_string();
            }
        }

        // For Python/JS/etc., try to find common package indicators
        // Remove leading path-like components (e.g., "ProjectName.src.module" -> "module")
        // If contains "src.", take everything after the last "src."
        if let Some(pos) = without_project_id.rfind(".src.") {
            return without_project_id[pos + 5..].to_string();
        }

        // Return as-is if no pattern matched
        without_project_id.to_string()
    }

    /// Load source code for a node from the file system.
    /// Uses start_line and end_line if available, otherwise reads the whole file.
    fn load_source_code(&self, file_path: &str, start_line: Option<i32>, end_line: Option<i32>) -> String {
        // Normalize path
        let normalized_path = file_path.replace('\\', "/");
        let path = Path::new(&normalized_path);

        // Try to read the file
        match std::fs::read_to_string(path) {
            Ok(content) => {
                // If we have line numbers, extract just those lines
                if let (Some(start), Some(end)) = (start_line, end_line) {
                    let lines: Vec<&str> = content.lines().collect();
                    let start_idx = (start.max(1) - 1) as usize;
                    let end_idx = (end as usize).min(lines.len());

                    if start_idx < lines.len() {
                        return lines[start_idx..end_idx].join("\n");
                    }
                }

                // Return full content (but limit size for LLM context)
                let max_chars = 8000; // ~2000 tokens
                if content.len() > max_chars {
                    format!("{}...\n[truncated - {} more chars]",
                        &content[..max_chars],
                        content.len() - max_chars)
                } else {
                    content
                }
            }
            Err(e) => {
                debug!("Failed to read source file {}: {}", file_path, e);
                String::new()
            }
        }
    }
}

// ============================================================================
// HELPER STRUCTS
// ============================================================================

/// Result of counting entities
struct CountResult {
    total_matched: i32,
    will_be_processed: i32,
    will_be_skipped: i32,
    skip_reasons: Option<HashMap<String, i32>>,
}
