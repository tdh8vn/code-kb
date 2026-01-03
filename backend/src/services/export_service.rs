//! Export Analysis Service
//!
//! Provides analysis data extraction and Excel export generation for presales estimation.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::RwLock;

use chrono::Utc;
use rust_xlsxwriter::{Color, Format, Workbook, Worksheet};
use uuid::Uuid;

use crate::db::falkordb::FalkorDBClient;
use crate::db::graph_schema::get_graph_name;
use crate::error::AppError;
use crate::models::export::*;
use crate::services::ProjectService;

/// Export service for generating analysis reports
#[derive(Clone)]
pub struct ExportService {
    falkordb_client: FalkorDBClient,
    project_service: ProjectService,
    export_dir: PathBuf,
    jobs: Arc<RwLock<HashMap<String, ExportJobState>>>,
}

impl ExportService {
    /// Create a new ExportService
    pub fn new(
        falkordb_client: FalkorDBClient,
        project_service: ProjectService,
        export_dir: PathBuf,
    ) -> Self {
        // Ensure export directory exists
        if !export_dir.exists() {
            std::fs::create_dir_all(&export_dir).ok();
        }

        Self {
            falkordb_client,
            project_service,
            export_dir,
            jobs: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Start an analysis export job
    pub async fn start_analysis_export(
        &self,
        project_id: &str,
        request: ExportAnalysisRequest,
    ) -> Result<String, AppError> {
        let job_id = Uuid::new_v4().to_string();

        // Initialize job state
        {
            let mut jobs = self.jobs.write().await;
            jobs.insert(
                job_id.clone(),
                ExportJobState::new(job_id.clone(), project_id.to_string()),
            );
        }

        // Clone for async task
        let service = self.clone();
        let project_id = project_id.to_string();
        let job_id_clone = job_id.clone();

        // Spawn async task for export generation
        tokio::spawn(async move {
            service
                .generate_export(&project_id, &job_id_clone, request)
                .await;
        });

        Ok(job_id)
    }

    /// Get export job status
    pub async fn get_job_status(&self, job_id: &str) -> Result<ExportJobStatus, AppError> {
        let jobs = self.jobs.read().await;
        let job = jobs
            .get(job_id)
            .ok_or_else(|| AppError::NotFound(format!("Export job {} not found", job_id)))?;

        Ok(job.to_status_response(""))
    }

    /// Get export file path for download
    pub async fn get_export_file(&self, job_id: &str) -> Result<PathBuf, AppError> {
        let jobs = self.jobs.read().await;
        let job = jobs
            .get(job_id)
            .ok_or_else(|| AppError::NotFound(format!("Export job {} not found", job_id)))?;

        if job.status != ExportStatus::Completed {
            return Err(AppError::BadRequest(format!(
                "Export job {} is not completed yet",
                job_id
            )));
        }

        job.file_path
            .as_ref()
            .map(PathBuf::from)
            .ok_or_else(|| AppError::InternalError("Export file not found".to_string()))
    }

    // ========================================================================
    // INTERNAL METHODS
    // ========================================================================

    async fn update_job_status(
        &self,
        job_id: &str,
        status: ExportStatus,
        progress: u8,
        message: &str,
        error: Option<String>,
    ) {
        let mut jobs = self.jobs.write().await;
        if let Some(job) = jobs.get_mut(job_id) {
            job.status = status;
            job.progress = progress;
            job.message = Some(message.to_string());
            job.error = error;
        }
    }

    async fn generate_export(
        &self,
        project_id: &str,
        job_id: &str,
        request: ExportAnalysisRequest,
    ) {
        log::info!("Starting export generation for project {} job {}", project_id, job_id);

        self.update_job_status(job_id, ExportStatus::Processing, 5, "Initializing...", None)
            .await;

        let graph_name = get_graph_name(project_id);
        let mut data = AnalysisExportData::default();

        // Get project name
        let project_name = match self.project_service.get_project_internal(project_id).await {
            Ok(project) => project.name,
            Err(_) => project_id.to_string(),
        };
        data.summary.project_name = project_name;
        data.summary.generated_at = Utc::now().format("%Y-%m-%d %H:%M:%S UTC").to_string();

        // 1. Get basic statistics (10-15%)
        self.update_job_status(job_id, ExportStatus::Processing, 10, "Gathering statistics...", None)
            .await;
        if let Ok(stats) = self.get_basic_stats(&graph_name).await {
            data.summary.total_files = stats.0;
            data.summary.total_classes = stats.1;
            data.summary.total_methods = stats.2;
            data.summary.total_functions = stats.3;
        }

        // 2. Analyze features (15-25%)
        if request.include_features {
            self.update_job_status(job_id, ExportStatus::Processing, 15, "Analyzing features...", None)
                .await;
            match self.analyze_features(&graph_name).await {
                Ok(features) => {
                    data.summary.feature_count = features.len() as i64;
                    data.features = features;
                }
                Err(e) => log::warn!("Feature analysis failed: {}", e),
            }
        }

        // 3. Analyze screens (25-35%)
        if request.include_screens {
            self.update_job_status(job_id, ExportStatus::Processing, 25, "Analyzing screens...", None)
                .await;
            match self.analyze_screens(&graph_name).await {
                Ok(screens) => {
                    data.summary.screen_count = screens.len() as i64;
                    data.screens = screens;
                }
                Err(e) => log::warn!("Screen analysis failed: {}", e),
            }
        }

        // 4. Analyze batch jobs (35-45%)
        if request.include_batch_jobs {
            self.update_job_status(job_id, ExportStatus::Processing, 35, "Analyzing batch jobs...", None)
                .await;
            match self.analyze_batch_jobs(&graph_name).await {
                Ok(jobs) => {
                    data.summary.batch_job_count = jobs.len() as i64;
                    data.batch_jobs = jobs;
                }
                Err(e) => log::warn!("Batch job analysis failed: {}", e),
            }
        }

        // 5. Analyze API endpoints (45-55%)
        if request.include_api_endpoints {
            self.update_job_status(job_id, ExportStatus::Processing, 45, "Analyzing API endpoints...", None)
                .await;
            match self.analyze_api_endpoints(&graph_name).await {
                Ok(endpoints) => {
                    data.summary.api_endpoint_count = endpoints.len() as i64;
                    data.api_endpoints = endpoints;
                }
                Err(e) => log::warn!("API endpoint analysis failed: {}", e),
            }
        }

        // 6. Analyze database tables (55-65%)
        if request.include_database_tables {
            self.update_job_status(job_id, ExportStatus::Processing, 55, "Analyzing database tables...", None)
                .await;
            match self.analyze_database_tables(&graph_name).await {
                Ok(tables) => {
                    data.summary.database_table_count = tables.len() as i64;
                    data.database_tables = tables;
                }
                Err(e) => log::warn!("Database table analysis failed: {}", e),
            }
        }

        // 7. Analyze common functions (65-75%)
        if request.include_common_functions {
            self.update_job_status(job_id, ExportStatus::Processing, 65, "Analyzing common functions...", None)
                .await;
            match self.analyze_common_functions(&graph_name, request.min_usage_count).await {
                Ok(funcs) => {
                    data.summary.common_function_count = funcs.len() as i64;
                    data.common_functions = funcs;
                }
                Err(e) => log::warn!("Common function analysis failed: {}", e),
            }
        }

        // 8. Analyze common classes (75-85%)
        if request.include_common_classes {
            self.update_job_status(job_id, ExportStatus::Processing, 75, "Analyzing common classes...", None)
                .await;
            match self.analyze_common_classes(&graph_name, request.min_usage_count).await {
                Ok(classes) => {
                    data.summary.common_class_count = classes.len() as i64;
                    data.common_classes = classes;
                }
                Err(e) => log::warn!("Common class analysis failed: {}", e),
            }
        }

        // 9. Calculate difficulty distribution
        self.calculate_difficulty_distribution(&mut data);

        // 10. Generate Excel file (85-100%)
        self.update_job_status(job_id, ExportStatus::Processing, 85, "Generating Excel file...", None)
            .await;

        match self.generate_excel(&data, job_id).await {
            Ok(file_path) => {
                let mut jobs = self.jobs.write().await;
                if let Some(job) = jobs.get_mut(job_id) {
                    job.file_path = Some(file_path.to_string_lossy().to_string());
                    job.status = ExportStatus::Completed;
                    job.progress = 100;
                    job.message = Some("Export completed successfully".to_string());
                }
                log::info!("Export completed successfully for job {}", job_id);
            }
            Err(e) => {
                self.update_job_status(
                    job_id,
                    ExportStatus::Failed,
                    0,
                    "Export failed",
                    Some(e.to_string()),
                )
                .await;
                log::error!("Export failed for job {}: {}", job_id, e);
            }
        }
    }

    // ========================================================================
    // ANALYSIS METHODS
    // ========================================================================

    async fn get_basic_stats(&self, graph_name: &str) -> Result<(i64, i64, i64, i64), AppError> {
        // V2 Schema: Use FileNode and DefinitionNode with definition_type
        let query = r#"
            MATCH (f:FileNode) WITH count(f) as files
            MATCH (c:DefinitionNode {definition_type: 'Class'}) WITH files, count(c) as classes
            MATCH (m:DefinitionNode {definition_type: 'Method'}) WITH files, classes, count(m) as methods
            MATCH (fn:DefinitionNode {definition_type: 'Function'}) WITH files, classes, methods, count(fn) as functions
            RETURN files, classes, methods, functions
        "#;

        let result = self
            .falkordb_client
            .query_with_stats(graph_name, query)
            .map_err(|e| AppError::InternalError(format!("Failed to get stats: {}", e)))?;

        // Parse result (skip header row)
        if let Some(row) = result.data.iter().skip(1).next() {
            let files = row.get(0).and_then(|s| s.parse().ok()).unwrap_or(0);
            let classes = row.get(1).and_then(|s| s.parse().ok()).unwrap_or(0);
            let methods = row.get(2).and_then(|s| s.parse().ok()).unwrap_or(0);
            let functions = row.get(3).and_then(|s| s.parse().ok()).unwrap_or(0);
            return Ok((files, classes, methods, functions));
        }

        Ok((0, 0, 0, 0))
    }

    async fn analyze_features(&self, graph_name: &str) -> Result<Vec<FeatureAnalysisItem>, AppError> {
        // V2 Schema: Use DefinitionNode with definition_type for Class and Method
        let query = r#"
            MATCH (f:Feature)
            OPTIONAL MATCH (entity)-[:BELONGS_TO_FEATURE]->(f)
            WITH f, count(entity) as entity_count
            OPTIONAL MATCH (c:DefinitionNode {definition_type: 'Class'})-[:BELONGS_TO_FEATURE]->(f)
            WITH f, entity_count, count(c) as class_count
            OPTIONAL MATCH (m:DefinitionNode {definition_type: 'Method'})-[:BELONGS_TO_FEATURE]->(f)
            RETURN f.code as code, f.name as name, f.description as description,
                   entity_count, class_count, count(m) as method_count
            ORDER BY entity_count DESC
        "#;

        let result = self
            .falkordb_client
            .query_with_stats(graph_name, query)
            .map_err(|e| AppError::InternalError(format!("Failed to analyze features: {}", e)))?;

        let mut features = Vec::new();
        for row in result.data.iter().skip(1) {
            if row.len() >= 6 {
                features.push(FeatureAnalysisItem {
                    code: row[0].clone(),
                    name: row[1].clone(),
                    description: if row[2].is_empty() || row[2] == "null" {
                        None
                    } else {
                        Some(row[2].clone())
                    },
                    entity_count: row[3].parse().unwrap_or(0),
                    class_count: row[4].parse().unwrap_or(0),
                    method_count: row[5].parse().unwrap_or(0),
                });
            }
        }

        Ok(features)
    }

    async fn analyze_screens(&self, graph_name: &str) -> Result<Vec<ScreenAnalysisItem>, AppError> {
        // V2 Schema: DynamicNode is still valid, reference Class via DefinitionNode
        let query = r#"
            MATCH (n:DynamicNode)
            WHERE n.dynamic_type = 'View' OR n.definition_type = 'View'
            OPTIONAL MATCH (n)-[:REFERENCES]->(c:DefinitionNode {definition_type: 'Class'})
            RETURN n.fqn as qname, n.name as name, n.file_path as file_path,
                   n.dynamic_type as screen_type, n.extracted_data as extracted_data,
                   collect(DISTINCT c.name) as referenced_classes
        "#;

        let result = self
            .falkordb_client
            .query_with_stats(graph_name, query)
            .map_err(|e| AppError::InternalError(format!("Failed to analyze screens: {}", e)))?;

        let mut screens = Vec::new();
        for row in result.data.iter().skip(1) {
            if row.len() >= 6 {
                // Parse referenced classes from the collected array
                let referenced_classes: Vec<String> = parse_array_string(&row[5]);

                screens.push(ScreenAnalysisItem {
                    qualified_name: row[0].clone(),
                    name: row[1].clone(),
                    file_path: row[2].clone(),
                    screen_type: if row[3].is_empty() { "View".to_string() } else { row[3].clone() },
                    extracted_data: if row[4].is_empty() || row[4] == "null" {
                        None
                    } else {
                        Some(row[4].clone())
                    },
                    referenced_classes,
                });
            }
        }

        Ok(screens)
    }

    async fn analyze_batch_jobs(&self, graph_name: &str) -> Result<Vec<BatchJobItem>, AppError> {
        // V2 Schema: Use DefinitionNode with definition_type = 'Class' for classes
        // Note: FalkorDB doesn't support regex =~, use ENDS WITH and CONTAINS instead
        let query = r#"
            MATCH (c:DefinitionNode {definition_type: 'Class'})
            WHERE c.name ENDS WITH 'Job'
               OR c.name ENDS WITH 'Task'
               OR c.name ENDS WITH 'Scheduler'
               OR c.name ENDS WITH 'Batch'
               OR c.name ENDS WITH 'Worker'
               OR c.name ENDS WITH 'Cron'
               OR c.name ENDS WITH 'Consumer'
               OR c.name ENDS WITH 'Handler'
               OR c.architectural_role IN ['BatchProcessor', 'Scheduler', 'Job', 'Worker', 'Consumer']
            OPTIONAL MATCH (c)-[:DEFINES_METHOD]->(m:DefinitionNode {definition_type: 'Method'})
            RETURN c.fqn as qname, c.name as name, c.file_path as file_path,
                   c.lines_of_code as loc, c.complexity_level as complexity,
                   c.business_purpose as purpose, collect(DISTINCT m.name) as methods
            ORDER BY c.name
        "#;

        let result = self
            .falkordb_client
            .query_with_stats(graph_name, query)
            .map_err(|e| AppError::InternalError(format!("Failed to analyze batch jobs: {}", e)))?;

        let mut jobs = Vec::new();
        for row in result.data.iter().skip(1) {
            if row.len() >= 7 {
                let loc: i64 = row[3].parse().unwrap_or(0);
                let complexity = row[4].clone();
                let difficulty = DifficultyScore::calculate_simple(loc, &complexity);

                jobs.push(BatchJobItem {
                    qualified_name: row[0].clone(),
                    name: row[1].clone(),
                    file_path: row[2].clone(),
                    lines_of_code: loc,
                    complexity_level: if complexity.is_empty() { "Unknown".to_string() } else { complexity },
                    business_purpose: if row[5].is_empty() || row[5] == "null" {
                        None
                    } else {
                        Some(row[5].clone())
                    },
                    methods: parse_array_string(&row[6]),
                    difficulty_score: difficulty.score,
                    difficulty_level: difficulty.level,
                });
            }
        }

        Ok(jobs)
    }

    async fn analyze_api_endpoints(&self, graph_name: &str) -> Result<Vec<ApiEndpointItem>, AppError> {
        // V2 Schema: Use DefinitionNode with definition_type = 'Method'
        // Query methods that look like API endpoints based on naming patterns and enrichment data
        // Note: FalkorDB doesn't support regex =~, use CONTAINS instead
        let query = r#"
            MATCH (m:DefinitionNode {definition_type: 'Method'})
            WHERE m.method_type IN ['API_ENDPOINT', 'REST_ENDPOINT', 'SOAP_ENDPOINT']
               OR m.architectural_role IN ['Endpoint', 'Controller', 'Handler']
               OR toLower(m.name) CONTAINS 'get'
               OR toLower(m.name) CONTAINS 'post'
               OR toLower(m.name) CONTAINS 'put'
               OR toLower(m.name) CONTAINS 'delete'
               OR toLower(m.name) CONTAINS 'patch'
               OR toLower(m.name) CONTAINS 'handle'
            RETURN m.fqn as qname, m.name as name, m.file_path as file_path,
                   m.http_method as http_method, m.route_path as route_path,
                   m.lines_of_code as loc, m.business_purpose as purpose
            ORDER BY m.file_path, m.name
        "#;

        let result = self
            .falkordb_client
            .query_with_stats(graph_name, query)
            .map_err(|e| AppError::InternalError(format!("Failed to analyze API endpoints: {}", e)))?;

        let mut endpoints = Vec::new();
        for row in result.data.iter().skip(1) {
            if row.len() >= 7 {
                endpoints.push(ApiEndpointItem {
                    qualified_name: row[0].clone(),
                    method_name: row[1].clone(),
                    file_path: row[2].clone(),
                    http_method: if row[3].is_empty() || row[3] == "null" {
                        None
                    } else {
                        Some(row[3].clone())
                    },
                    route_path: if row[4].is_empty() || row[4] == "null" {
                        None
                    } else {
                        Some(row[4].clone())
                    },
                    lines_of_code: row[5].parse().unwrap_or(0),
                    business_purpose: if row[6].is_empty() || row[6] == "null" {
                        None
                    } else {
                        Some(row[6].clone())
                    },
                });
            }
        }

        Ok(endpoints)
    }

    async fn analyze_database_tables(&self, graph_name: &str) -> Result<Vec<DatabaseTableItem>, AppError> {
        // V2 Schema: Use DefinitionNode with definition_type = 'Method'
        // Query methods with database_operations and extract table names
        let query = r#"
            MATCH (m:DefinitionNode {definition_type: 'Method'})
            WHERE m.database_operations IS NOT NULL AND m.database_operations <> ''
            RETURN m.fqn as method_name, m.database_operations as db_ops
        "#;

        let result = self
            .falkordb_client
            .query_with_stats(graph_name, query)
            .map_err(|e| AppError::InternalError(format!("Failed to analyze database tables: {}", e)))?;

        // Aggregate tables from all methods
        let mut table_map: HashMap<String, (Vec<String>, Vec<String>)> = HashMap::new();

        for row in result.data.iter().skip(1) {
            if row.len() >= 2 {
                let method_name = row[0].clone();
                let db_ops = &row[1];

                // Try to parse database_operations as JSON
                if let Ok(ops) = serde_json::from_str::<Vec<serde_json::Value>>(db_ops) {
                    for op in ops {
                        if let Some(table) = op.get("table").and_then(|t| t.as_str()) {
                            let operation = op.get("operation")
                                .and_then(|o| o.as_str())
                                .unwrap_or("UNKNOWN")
                                .to_string();

                            let entry = table_map.entry(table.to_string()).or_insert((Vec::new(), Vec::new()));
                            if !entry.0.contains(&operation) {
                                entry.0.push(operation);
                            }
                            if !entry.1.contains(&method_name) {
                                entry.1.push(method_name.clone());
                            }
                        }
                    }
                }
            }
        }

        let mut tables: Vec<DatabaseTableItem> = table_map
            .into_iter()
            .map(|(table_name, (operations, methods))| DatabaseTableItem {
                table_name,
                operations,
                method_count: methods.len() as i64,
                used_by_methods: methods,
            })
            .collect();

        tables.sort_by(|a, b| b.method_count.cmp(&a.method_count));
        Ok(tables)
    }

    async fn analyze_common_functions(
        &self,
        graph_name: &str,
        min_usage: i32,
    ) -> Result<Vec<CommonFunctionItem>, AppError> {
        // V2 Schema: Use DefinitionNode with definition_type = 'Function'
        let query = format!(
            r#"
            MATCH (caller)-[:CALLS]->(f:DefinitionNode {{definition_type: 'Function'}})
            WITH f, count(DISTINCT caller) as usage_count,
                 collect(DISTINCT caller.fqn)[0..5] as sample_callers
            WHERE usage_count >= {}
            RETURN f.fqn as qname, f.name as name, f.file_path as file_path,
                   f.lines_of_code as loc, f.complexity as complexity,
                   usage_count, sample_callers, f.business_purpose as purpose
            ORDER BY usage_count DESC
            LIMIT 500
            "#,
            min_usage
        );

        let result = self
            .falkordb_client
            .query_with_stats(graph_name, &query)
            .map_err(|e| AppError::InternalError(format!("Failed to analyze common functions: {}", e)))?;

        let mut functions = Vec::new();
        for row in result.data.iter().skip(1) {
            if row.len() >= 8 {
                let loc: i64 = row[3].parse().unwrap_or(0);
                let complexity: Option<i64> = row[4].parse().ok();
                let complexity_str = complexity.map(|c| {
                    if c <= 5 { "Low" } else if c <= 10 { "Medium" } else if c <= 20 { "High" } else { "VeryHigh" }
                }).unwrap_or("Unknown");
                let difficulty = DifficultyScore::calculate_simple(loc, complexity_str);

                functions.push(CommonFunctionItem {
                    qualified_name: row[0].clone(),
                    name: row[1].clone(),
                    file_path: row[2].clone(),
                    lines_of_code: loc,
                    complexity,
                    usage_count: row[5].parse().unwrap_or(0),
                    sample_callers: parse_array_string(&row[6]),
                    business_purpose: if row[7].is_empty() || row[7] == "null" {
                        None
                    } else {
                        Some(row[7].clone())
                    },
                    difficulty_score: difficulty.score,
                    difficulty_level: difficulty.level,
                });
            }
        }

        Ok(functions)
    }

    async fn analyze_common_classes(
        &self,
        graph_name: &str,
        min_usage: i32,
    ) -> Result<Vec<CommonClassItem>, AppError> {
        // V2 Schema: Use DefinitionNode with definition_type = 'Class'
        // Query base classes (inherited by multiple subclasses)
        let base_query = format!(
            r#"
            MATCH (child:DefinitionNode {{definition_type: 'Class'}})-[:INHERITS]->(parent:DefinitionNode {{definition_type: 'Class'}})
            WITH parent, count(child) as child_count,
                 collect(child.name)[0..5] as sample_children
            WHERE child_count >= {}
            RETURN parent.fqn as qname, parent.name as name,
                   parent.file_path as file_path, parent.lines_of_code as loc,
                   'BaseClass' as category, child_count as usage_count,
                   sample_children, parent.complexity_level as complexity,
                   parent.business_purpose as purpose
            "#,
            min_usage
        );

        let mut classes = Vec::new();

        // Get base classes
        if let Ok(result) = self.falkordb_client.query_with_stats(graph_name, &base_query) {
            for row in result.data.iter().skip(1) {
                if row.len() >= 9 {
                    let loc: i64 = row[3].parse().unwrap_or(0);
                    let complexity = if row[7].is_empty() { "Unknown".to_string() } else { row[7].clone() };
                    let difficulty = DifficultyScore::calculate_simple(loc, &complexity);

                    classes.push(CommonClassItem {
                        qualified_name: row[0].clone(),
                        name: row[1].clone(),
                        file_path: row[2].clone(),
                        lines_of_code: loc,
                        category: row[4].clone(),
                        usage_count: row[5].parse().unwrap_or(0),
                        sample_subclasses: parse_array_string(&row[6]),
                        complexity_level: complexity,
                        business_purpose: if row[8].is_empty() || row[8] == "null" {
                            None
                        } else {
                            Some(row[8].clone())
                        },
                        difficulty_score: difficulty.score,
                        difficulty_level: difficulty.level,
                    });
                }
            }
        }

        // V2 Schema: Use DefinitionNode with definition_type = 'Interface'
        let interface_query = format!(
            r#"
            MATCH (impl:DefinitionNode {{definition_type: 'Class'}})-[:IMPLEMENTS]->(iface:DefinitionNode {{definition_type: 'Interface'}})
            WITH iface, count(impl) as impl_count,
                 collect(impl.name)[0..5] as sample_impls
            WHERE impl_count >= {}
            RETURN iface.fqn as qname, iface.name as name,
                   iface.file_path as file_path, 0 as loc,
                   'Interface' as category, impl_count as usage_count,
                   sample_impls, '' as complexity, '' as purpose
            "#,
            min_usage
        );

        if let Ok(result) = self.falkordb_client.query_with_stats(graph_name, &interface_query) {
            for row in result.data.iter().skip(1) {
                if row.len() >= 9 {
                    classes.push(CommonClassItem {
                        qualified_name: row[0].clone(),
                        name: row[1].clone(),
                        file_path: row[2].clone(),
                        lines_of_code: row[3].parse().unwrap_or(0),
                        category: row[4].clone(),
                        usage_count: row[5].parse().unwrap_or(0),
                        sample_subclasses: parse_array_string(&row[6]),
                        complexity_level: "N/A".to_string(),
                        business_purpose: None,
                        difficulty_score: 0,
                        difficulty_level: "N/A".to_string(),
                    });
                }
            }
        }

        // Sort by usage count
        classes.sort_by(|a, b| b.usage_count.cmp(&a.usage_count));
        Ok(classes)
    }

    fn calculate_difficulty_distribution(&self, data: &mut AnalysisExportData) {
        let mut easy = 0i64;
        let mut medium = 0i64;
        let mut hard = 0i64;
        let mut very_hard = 0i64;

        // Count from batch jobs
        for job in &data.batch_jobs {
            match job.difficulty_level.as_str() {
                "Easy" => easy += 1,
                "Medium" => medium += 1,
                "Hard" => hard += 1,
                "Very Hard" => very_hard += 1,
                _ => {}
            }
        }

        // Count from common functions
        for func in &data.common_functions {
            match func.difficulty_level.as_str() {
                "Easy" => easy += 1,
                "Medium" => medium += 1,
                "Hard" => hard += 1,
                "Very Hard" => very_hard += 1,
                _ => {}
            }
        }

        // Count from common classes
        for class in &data.common_classes {
            match class.difficulty_level.as_str() {
                "Easy" => easy += 1,
                "Medium" => medium += 1,
                "Hard" => hard += 1,
                "Very Hard" => very_hard += 1,
                _ => {}
            }
        }

        data.summary.difficulty_easy = easy;
        data.summary.difficulty_medium = medium;
        data.summary.difficulty_hard = hard;
        data.summary.difficulty_very_hard = very_hard;
    }

    // ========================================================================
    // EXCEL GENERATION
    // ========================================================================

    async fn generate_excel(&self, data: &AnalysisExportData, job_id: &str) -> Result<PathBuf, AppError> {
        let file_path = self.export_dir.join(format!("{}.xlsx", job_id));

        let mut workbook = Workbook::new();

        // Create formats
        let header_format = Format::new()
            .set_bold()
            .set_background_color(Color::RGB(0x4472C4))
            .set_font_color(Color::White);

        let title_format = Format::new().set_bold().set_font_size(14);

        let section_format = Format::new().set_bold().set_font_size(12);

        // 1. Summary sheet
        let summary_sheet = workbook.add_worksheet();
        summary_sheet.set_name("Summary").map_err(|e| AppError::InternalError(e.to_string()))?;
        self.write_summary_sheet(summary_sheet, &data.summary, &title_format, &section_format)?;

        // 2. Features sheet
        if !data.features.is_empty() {
            let features_sheet = workbook.add_worksheet();
            features_sheet.set_name("Features").map_err(|e| AppError::InternalError(e.to_string()))?;
            self.write_features_sheet(features_sheet, &data.features, &header_format)?;
        }

        // 3. Screens sheet
        if !data.screens.is_empty() {
            let screens_sheet = workbook.add_worksheet();
            screens_sheet.set_name("Screens").map_err(|e| AppError::InternalError(e.to_string()))?;
            self.write_screens_sheet(screens_sheet, &data.screens, &header_format)?;
        }

        // 4. Batch Jobs sheet
        if !data.batch_jobs.is_empty() {
            let jobs_sheet = workbook.add_worksheet();
            jobs_sheet.set_name("Batch Jobs").map_err(|e| AppError::InternalError(e.to_string()))?;
            self.write_batch_jobs_sheet(jobs_sheet, &data.batch_jobs, &header_format)?;
        }

        // 5. API Endpoints sheet
        if !data.api_endpoints.is_empty() {
            let endpoints_sheet = workbook.add_worksheet();
            endpoints_sheet.set_name("API Endpoints").map_err(|e| AppError::InternalError(e.to_string()))?;
            self.write_api_endpoints_sheet(endpoints_sheet, &data.api_endpoints, &header_format)?;
        }

        // 6. Database Tables sheet
        if !data.database_tables.is_empty() {
            let tables_sheet = workbook.add_worksheet();
            tables_sheet.set_name("Database Tables").map_err(|e| AppError::InternalError(e.to_string()))?;
            self.write_database_tables_sheet(tables_sheet, &data.database_tables, &header_format)?;
        }

        // 7. Common Functions sheet
        if !data.common_functions.is_empty() {
            let funcs_sheet = workbook.add_worksheet();
            funcs_sheet.set_name("Common Functions").map_err(|e| AppError::InternalError(e.to_string()))?;
            self.write_common_functions_sheet(funcs_sheet, &data.common_functions, &header_format)?;
        }

        // 8. Common Classes sheet
        if !data.common_classes.is_empty() {
            let classes_sheet = workbook.add_worksheet();
            classes_sheet.set_name("Common Classes").map_err(|e| AppError::InternalError(e.to_string()))?;
            self.write_common_classes_sheet(classes_sheet, &data.common_classes, &header_format)?;
        }

        workbook
            .save(&file_path)
            .map_err(|e| AppError::InternalError(format!("Failed to save Excel file: {}", e)))?;

        Ok(file_path)
    }

    fn write_summary_sheet(
        &self,
        sheet: &mut Worksheet,
        summary: &AnalysisSummary,
        title_format: &Format,
        section_format: &Format,
    ) -> Result<(), AppError> {
        let mut row = 0;

        // Title
        sheet.write_string_with_format(row, 0, "Project Analysis Report", title_format)
            .map_err(|e| AppError::InternalError(e.to_string()))?;
        row += 1;

        // Project info
        sheet.write_string(row, 0, "Project Name:").map_err(|e| AppError::InternalError(e.to_string()))?;
        sheet.write_string(row, 1, &summary.project_name).map_err(|e| AppError::InternalError(e.to_string()))?;
        row += 1;

        sheet.write_string(row, 0, "Generated:").map_err(|e| AppError::InternalError(e.to_string()))?;
        sheet.write_string(row, 1, &summary.generated_at).map_err(|e| AppError::InternalError(e.to_string()))?;
        row += 2;

        // Code Statistics
        sheet.write_string_with_format(row, 0, "Code Statistics", section_format)
            .map_err(|e| AppError::InternalError(e.to_string()))?;
        row += 1;

        let stats = [
            ("Total Files", summary.total_files),
            ("Total Classes", summary.total_classes),
            ("Total Methods", summary.total_methods),
            ("Total Functions", summary.total_functions),
        ];

        for (label, value) in stats {
            sheet.write_string(row, 0, label).map_err(|e| AppError::InternalError(e.to_string()))?;
            sheet.write_number(row, 1, value as f64).map_err(|e| AppError::InternalError(e.to_string()))?;
            row += 1;
        }
        row += 1;

        // Analysis Results
        sheet.write_string_with_format(row, 0, "Analysis Results", section_format)
            .map_err(|e| AppError::InternalError(e.to_string()))?;
        row += 1;

        let results = [
            ("Features", summary.feature_count),
            ("Screens/Views", summary.screen_count),
            ("Batch Jobs", summary.batch_job_count),
            ("API Endpoints", summary.api_endpoint_count),
            ("Database Tables", summary.database_table_count),
            ("Common Functions", summary.common_function_count),
            ("Common Classes", summary.common_class_count),
        ];

        for (label, value) in results {
            sheet.write_string(row, 0, label).map_err(|e| AppError::InternalError(e.to_string()))?;
            sheet.write_number(row, 1, value as f64).map_err(|e| AppError::InternalError(e.to_string()))?;
            row += 1;
        }
        row += 1;

        // Difficulty Distribution
        sheet.write_string_with_format(row, 0, "Difficulty Distribution", section_format)
            .map_err(|e| AppError::InternalError(e.to_string()))?;
        row += 1;

        let difficulty = [
            ("Easy (0-25)", summary.difficulty_easy),
            ("Medium (26-50)", summary.difficulty_medium),
            ("Hard (51-75)", summary.difficulty_hard),
            ("Very Hard (76-100)", summary.difficulty_very_hard),
        ];

        for (label, value) in difficulty {
            sheet.write_string(row, 0, label).map_err(|e| AppError::InternalError(e.to_string()))?;
            sheet.write_number(row, 1, value as f64).map_err(|e| AppError::InternalError(e.to_string()))?;
            row += 1;
        }

        // Set column widths
        sheet.set_column_width(0, 25).map_err(|e| AppError::InternalError(e.to_string()))?;
        sheet.set_column_width(1, 15).map_err(|e| AppError::InternalError(e.to_string()))?;

        Ok(())
    }

    fn write_features_sheet(
        &self,
        sheet: &mut Worksheet,
        features: &[FeatureAnalysisItem],
        header_format: &Format,
    ) -> Result<(), AppError> {
        // Headers
        let headers = ["Feature Code", "Name", "Description", "Entity Count", "Classes", "Methods"];
        for (col, header) in headers.iter().enumerate() {
            sheet.write_string_with_format(0, col as u16, *header, header_format)
                .map_err(|e| AppError::InternalError(e.to_string()))?;
        }

        // Data
        for (row, feature) in features.iter().enumerate() {
            let row = (row + 1) as u32;
            sheet.write_string(row, 0, &feature.code).map_err(|e| AppError::InternalError(e.to_string()))?;
            sheet.write_string(row, 1, &feature.name).map_err(|e| AppError::InternalError(e.to_string()))?;
            sheet.write_string(row, 2, feature.description.as_deref().unwrap_or("")).map_err(|e| AppError::InternalError(e.to_string()))?;
            sheet.write_number(row, 3, feature.entity_count as f64).map_err(|e| AppError::InternalError(e.to_string()))?;
            sheet.write_number(row, 4, feature.class_count as f64).map_err(|e| AppError::InternalError(e.to_string()))?;
            sheet.write_number(row, 5, feature.method_count as f64).map_err(|e| AppError::InternalError(e.to_string()))?;
        }

        // Set column widths
        sheet.set_column_width(0, 20).map_err(|e| AppError::InternalError(e.to_string()))?;
        sheet.set_column_width(1, 30).map_err(|e| AppError::InternalError(e.to_string()))?;
        sheet.set_column_width(2, 50).map_err(|e| AppError::InternalError(e.to_string()))?;

        Ok(())
    }

    fn write_screens_sheet(
        &self,
        sheet: &mut Worksheet,
        screens: &[ScreenAnalysisItem],
        header_format: &Format,
    ) -> Result<(), AppError> {
        let headers = ["Name", "File Path", "Screen Type", "Referenced Classes"];
        for (col, header) in headers.iter().enumerate() {
            sheet.write_string_with_format(0, col as u16, *header, header_format)
                .map_err(|e| AppError::InternalError(e.to_string()))?;
        }

        for (row, screen) in screens.iter().enumerate() {
            let row = (row + 1) as u32;
            sheet.write_string(row, 0, &screen.name).map_err(|e| AppError::InternalError(e.to_string()))?;
            sheet.write_string(row, 1, &screen.file_path).map_err(|e| AppError::InternalError(e.to_string()))?;
            sheet.write_string(row, 2, &screen.screen_type).map_err(|e| AppError::InternalError(e.to_string()))?;
            sheet.write_string(row, 3, &screen.referenced_classes.join(", ")).map_err(|e| AppError::InternalError(e.to_string()))?;
        }

        sheet.set_column_width(0, 30).map_err(|e| AppError::InternalError(e.to_string()))?;
        sheet.set_column_width(1, 50).map_err(|e| AppError::InternalError(e.to_string()))?;
        sheet.set_column_width(2, 15).map_err(|e| AppError::InternalError(e.to_string()))?;
        sheet.set_column_width(3, 50).map_err(|e| AppError::InternalError(e.to_string()))?;

        Ok(())
    }

    fn write_batch_jobs_sheet(
        &self,
        sheet: &mut Worksheet,
        jobs: &[BatchJobItem],
        header_format: &Format,
    ) -> Result<(), AppError> {
        let headers = ["Name", "Qualified Name", "File Path", "LOC", "Complexity", "Difficulty", "Methods", "Purpose"];
        for (col, header) in headers.iter().enumerate() {
            sheet.write_string_with_format(0, col as u16, *header, header_format)
                .map_err(|e| AppError::InternalError(e.to_string()))?;
        }

        for (row, job) in jobs.iter().enumerate() {
            let row = (row + 1) as u32;
            sheet.write_string(row, 0, &job.name).map_err(|e| AppError::InternalError(e.to_string()))?;
            sheet.write_string(row, 1, &job.qualified_name).map_err(|e| AppError::InternalError(e.to_string()))?;
            sheet.write_string(row, 2, &job.file_path).map_err(|e| AppError::InternalError(e.to_string()))?;
            sheet.write_number(row, 3, job.lines_of_code as f64).map_err(|e| AppError::InternalError(e.to_string()))?;
            sheet.write_string(row, 4, &job.complexity_level).map_err(|e| AppError::InternalError(e.to_string()))?;
            sheet.write_string(row, 5, &job.difficulty_level).map_err(|e| AppError::InternalError(e.to_string()))?;
            sheet.write_string(row, 6, &job.methods.join(", ")).map_err(|e| AppError::InternalError(e.to_string()))?;
            sheet.write_string(row, 7, job.business_purpose.as_deref().unwrap_or("")).map_err(|e| AppError::InternalError(e.to_string()))?;
        }

        sheet.set_column_width(0, 25).map_err(|e| AppError::InternalError(e.to_string()))?;
        sheet.set_column_width(1, 40).map_err(|e| AppError::InternalError(e.to_string()))?;
        sheet.set_column_width(2, 50).map_err(|e| AppError::InternalError(e.to_string()))?;
        sheet.set_column_width(6, 40).map_err(|e| AppError::InternalError(e.to_string()))?;
        sheet.set_column_width(7, 50).map_err(|e| AppError::InternalError(e.to_string()))?;

        Ok(())
    }

    fn write_api_endpoints_sheet(
        &self,
        sheet: &mut Worksheet,
        endpoints: &[ApiEndpointItem],
        header_format: &Format,
    ) -> Result<(), AppError> {
        let headers = ["Method Name", "HTTP Method", "Route Path", "File Path", "LOC", "Purpose"];
        for (col, header) in headers.iter().enumerate() {
            sheet.write_string_with_format(0, col as u16, *header, header_format)
                .map_err(|e| AppError::InternalError(e.to_string()))?;
        }

        for (row, endpoint) in endpoints.iter().enumerate() {
            let row = (row + 1) as u32;
            sheet.write_string(row, 0, &endpoint.method_name).map_err(|e| AppError::InternalError(e.to_string()))?;
            sheet.write_string(row, 1, endpoint.http_method.as_deref().unwrap_or("")).map_err(|e| AppError::InternalError(e.to_string()))?;
            sheet.write_string(row, 2, endpoint.route_path.as_deref().unwrap_or("")).map_err(|e| AppError::InternalError(e.to_string()))?;
            sheet.write_string(row, 3, &endpoint.file_path).map_err(|e| AppError::InternalError(e.to_string()))?;
            sheet.write_number(row, 4, endpoint.lines_of_code as f64).map_err(|e| AppError::InternalError(e.to_string()))?;
            sheet.write_string(row, 5, endpoint.business_purpose.as_deref().unwrap_or("")).map_err(|e| AppError::InternalError(e.to_string()))?;
        }

        sheet.set_column_width(0, 30).map_err(|e| AppError::InternalError(e.to_string()))?;
        sheet.set_column_width(2, 40).map_err(|e| AppError::InternalError(e.to_string()))?;
        sheet.set_column_width(3, 50).map_err(|e| AppError::InternalError(e.to_string()))?;
        sheet.set_column_width(5, 50).map_err(|e| AppError::InternalError(e.to_string()))?;

        Ok(())
    }

    fn write_database_tables_sheet(
        &self,
        sheet: &mut Worksheet,
        tables: &[DatabaseTableItem],
        header_format: &Format,
    ) -> Result<(), AppError> {
        let headers = ["Table Name", "Operations", "Method Count", "Used By Methods"];
        for (col, header) in headers.iter().enumerate() {
            sheet.write_string_with_format(0, col as u16, *header, header_format)
                .map_err(|e| AppError::InternalError(e.to_string()))?;
        }

        for (row, table) in tables.iter().enumerate() {
            let row = (row + 1) as u32;
            sheet.write_string(row, 0, &table.table_name).map_err(|e| AppError::InternalError(e.to_string()))?;
            sheet.write_string(row, 1, &table.operations.join(", ")).map_err(|e| AppError::InternalError(e.to_string()))?;
            sheet.write_number(row, 2, table.method_count as f64).map_err(|e| AppError::InternalError(e.to_string()))?;
            sheet.write_string(row, 3, &table.used_by_methods.join(", ")).map_err(|e| AppError::InternalError(e.to_string()))?;
        }

        sheet.set_column_width(0, 30).map_err(|e| AppError::InternalError(e.to_string()))?;
        sheet.set_column_width(1, 25).map_err(|e| AppError::InternalError(e.to_string()))?;
        sheet.set_column_width(3, 60).map_err(|e| AppError::InternalError(e.to_string()))?;

        Ok(())
    }

    fn write_common_functions_sheet(
        &self,
        sheet: &mut Worksheet,
        functions: &[CommonFunctionItem],
        header_format: &Format,
    ) -> Result<(), AppError> {
        let headers = ["Name", "Qualified Name", "File Path", "LOC", "Usage Count", "Difficulty", "Sample Callers"];
        for (col, header) in headers.iter().enumerate() {
            sheet.write_string_with_format(0, col as u16, *header, header_format)
                .map_err(|e| AppError::InternalError(e.to_string()))?;
        }

        for (row, func) in functions.iter().enumerate() {
            let row = (row + 1) as u32;
            sheet.write_string(row, 0, &func.name).map_err(|e| AppError::InternalError(e.to_string()))?;
            sheet.write_string(row, 1, &func.qualified_name).map_err(|e| AppError::InternalError(e.to_string()))?;
            sheet.write_string(row, 2, &func.file_path).map_err(|e| AppError::InternalError(e.to_string()))?;
            sheet.write_number(row, 3, func.lines_of_code as f64).map_err(|e| AppError::InternalError(e.to_string()))?;
            sheet.write_number(row, 4, func.usage_count as f64).map_err(|e| AppError::InternalError(e.to_string()))?;
            sheet.write_string(row, 5, &func.difficulty_level).map_err(|e| AppError::InternalError(e.to_string()))?;
            sheet.write_string(row, 6, &func.sample_callers.join(", ")).map_err(|e| AppError::InternalError(e.to_string()))?;
        }

        sheet.set_column_width(0, 25).map_err(|e| AppError::InternalError(e.to_string()))?;
        sheet.set_column_width(1, 50).map_err(|e| AppError::InternalError(e.to_string()))?;
        sheet.set_column_width(2, 50).map_err(|e| AppError::InternalError(e.to_string()))?;
        sheet.set_column_width(6, 60).map_err(|e| AppError::InternalError(e.to_string()))?;

        Ok(())
    }

    fn write_common_classes_sheet(
        &self,
        sheet: &mut Worksheet,
        classes: &[CommonClassItem],
        header_format: &Format,
    ) -> Result<(), AppError> {
        let headers = ["Name", "Qualified Name", "File Path", "Category", "LOC", "Usage Count", "Difficulty", "Sample Subclasses"];
        for (col, header) in headers.iter().enumerate() {
            sheet.write_string_with_format(0, col as u16, *header, header_format)
                .map_err(|e| AppError::InternalError(e.to_string()))?;
        }

        for (row, class) in classes.iter().enumerate() {
            let row = (row + 1) as u32;
            sheet.write_string(row, 0, &class.name).map_err(|e| AppError::InternalError(e.to_string()))?;
            sheet.write_string(row, 1, &class.qualified_name).map_err(|e| AppError::InternalError(e.to_string()))?;
            sheet.write_string(row, 2, &class.file_path).map_err(|e| AppError::InternalError(e.to_string()))?;
            sheet.write_string(row, 3, &class.category).map_err(|e| AppError::InternalError(e.to_string()))?;
            sheet.write_number(row, 4, class.lines_of_code as f64).map_err(|e| AppError::InternalError(e.to_string()))?;
            sheet.write_number(row, 5, class.usage_count as f64).map_err(|e| AppError::InternalError(e.to_string()))?;
            sheet.write_string(row, 6, &class.difficulty_level).map_err(|e| AppError::InternalError(e.to_string()))?;
            sheet.write_string(row, 7, &class.sample_subclasses.join(", ")).map_err(|e| AppError::InternalError(e.to_string()))?;
        }

        sheet.set_column_width(0, 25).map_err(|e| AppError::InternalError(e.to_string()))?;
        sheet.set_column_width(1, 50).map_err(|e| AppError::InternalError(e.to_string()))?;
        sheet.set_column_width(2, 50).map_err(|e| AppError::InternalError(e.to_string()))?;
        sheet.set_column_width(7, 60).map_err(|e| AppError::InternalError(e.to_string()))?;

        Ok(())
    }
}

// ============================================================================
// HELPER FUNCTIONS
// ============================================================================

/// Parse array string from Cypher result (e.g., "[a, b, c]" -> vec!["a", "b", "c"])
fn parse_array_string(s: &str) -> Vec<String> {
    if s.is_empty() || s == "[]" || s == "null" {
        return Vec::new();
    }

    // Remove brackets and split
    let trimmed = s.trim_start_matches('[').trim_end_matches(']');
    if trimmed.is_empty() {
        return Vec::new();
    }

    trimmed
        .split(',')
        .map(|s| s.trim().trim_matches('"').trim_matches('\'').to_string())
        .filter(|s| !s.is_empty())
        .collect()
}
