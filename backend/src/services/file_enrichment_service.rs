//! File Enrichment Service (Two-Phase File Enrichment)
//!
//! This module provides file-level enrichment with two phases:
//! - Phase 1: Analysis - Extract file metadata (file_type, main_functions, key_concepts, dependencies, summary, keywords)
//! - Phase 2: Relationships - Discover relationships between files within the same project
//!
//! Creates 4 relationship types between files:
//! - FILE_DIRECT_MATCH: Direct functional match
//! - FILE_PARTIAL_MATCH: Partial functional match
//! - FILE_REFERENCES: Reference relationship
//! - FILE_UTILITY: Utility relationship

use std::sync::Arc;
use std::time::Instant;

use log::{debug, info, warn};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sqlx::MySqlPool;

use crate::ai::{
    FileEnrichmentInput, FileEnrichmentOutput, FileRelationship, FileRelationshipInput,
    FileRelationshipOutput, FileRelationshipType, ProjectFileInfo,
    LLMConfig, LLMProvider, generate_json,
};
use crate::config::TaskModelsConfig;
use crate::db::falkordb::FalkorDBClient;
use crate::db::graph_schema::get_graph_name;
use crate::error::AppError;
use crate::services::{SystemPromptService, FeatureService};

use super::project_logger::{log_info, log_debug, log_warn, log_error};

// ============================================================================
// FILE ENRICHMENT TYPES
// ============================================================================

/// Input for file enrichment request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileEnrichmentRequest {
    /// File qualified name
    pub qualified_name: String,
    /// File path (relative to project)
    pub file_path: String,
    /// File extension
    pub extension: String,
    /// Programming language (optional)
    pub language: Option<String>,
    /// File content (source code or text)
    pub content: String,
    /// File size in bytes
    pub size_bytes: i64,
}

/// Result of file enrichment (Phase 1 + Phase 2)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileEnrichmentResult {
    /// File qualified name
    pub qualified_name: String,
    /// Phase 1: Analysis result
    pub analysis: FileEnrichmentOutput,
    /// Phase 2: Discovered relationships
    pub relationships: Vec<FileRelationship>,
    /// Edges created from relationships
    pub edges_created: Vec<FileEdgeCreated>,
    /// Processing time in ms
    pub processing_time_ms: u64,
    /// Whether Phase 1 succeeded
    pub phase1_success: bool,
    /// Whether Phase 2 succeeded
    pub phase2_success: bool,
    /// Errors encountered
    pub errors: Vec<String>,
}

/// Single file edge created
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileEdgeCreated {
    /// Source file qualified name
    pub source_qualified_name: String,
    /// Target file qualified name
    pub target_qualified_name: String,
    /// Edge type (FILE_DIRECT_MATCH, etc.)
    pub edge_type: String,
    /// Confidence score (0.0 - 1.0)
    pub confidence_score: f32,
}

/// Batch file enrichment result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatchFileEnrichmentResult {
    /// Individual results
    pub results: Vec<FileEnrichmentResult>,
    /// Success count
    pub success_count: usize,
    /// Failed count
    pub failed_count: usize,
    /// Total processing time ms
    pub total_processing_time_ms: u64,
}

// ============================================================================
// FILE ENRICHMENT SERVICE
// ============================================================================

/// File Enrichment Service
///
/// Handles two-phase file enrichment:
/// - Phase 1: LLM-based analysis to extract metadata
/// - Phase 2: LLM-based relationship discovery between files
#[derive(Clone)]
pub struct FileEnrichmentService {
    #[allow(dead_code)]
    db_pool: MySqlPool,
    falkordb_client: FalkorDBClient,
    llm_provider: Arc<dyn LLMProvider>,
    /// System prompt service for loading project context
    system_prompt_service: SystemPromptService,
    /// Per-task model configuration from .env
    task_models: Option<TaskModelsConfig>,
}

impl FileEnrichmentService {
    /// Create a new FileEnrichmentService
    pub fn new(
        db_pool: MySqlPool,
        falkordb_client: FalkorDBClient,
        llm_provider: Arc<dyn LLMProvider>,
    ) -> Self {
        let system_prompt_service = SystemPromptService::new(db_pool.clone());

        Self {
            db_pool,
            falkordb_client,
            llm_provider,
            system_prompt_service,
            task_models: None,
        }
    }

    /// Create with task model configuration
    pub fn with_task_models(
        db_pool: MySqlPool,
        falkordb_client: FalkorDBClient,
        llm_provider: Arc<dyn LLMProvider>,
        task_models: TaskModelsConfig,
    ) -> Self {
        let system_prompt_service = SystemPromptService::new(db_pool.clone());

        Self {
            db_pool,
            falkordb_client,
            llm_provider,
            system_prompt_service,
            task_models: Some(task_models),
        }
    }

    // =========================================================================
    // PUBLIC API
    // =========================================================================

    /// Enrich a single file (Phase 1 + Phase 2)
    pub async fn enrich_file(
        &self,
        project_id: &str,
        request: FileEnrichmentRequest,
    ) -> Result<FileEnrichmentResult, AppError> {
        let start = Instant::now();
        let qualified_name = request.qualified_name.clone();
        let mut errors = Vec::new();

        log_info(project_id, "FILE_ENRICH_START", &format!(
            "Starting file enrichment for: {}",
            qualified_name
        ));

        // =====================================================================
        // PHASE 1: Analysis
        // =====================================================================
        let (analysis, phase1_success) = match self.enrich_file_analysis(project_id, &request).await {
            Ok(output) => {
                log_info(project_id, "PHASE1_SUCCESS", &format!(
                    "Phase 1 complete for {}: file_type={}, main_functions={}",
                    qualified_name,
                    output.file_type,
                    output.main_functions.len()
                ));

                // Store analysis on node
                if let Err(e) = self.store_file_analysis(project_id, &qualified_name, &output).await {
                    log_warn(project_id, "STORE_ANALYSIS_FAILED", &format!(
                        "Failed to store analysis for {}: {}",
                        qualified_name, e
                    ));
                    errors.push(format!("Store analysis: {}", e));
                }

                (output, true)
            }
            Err(e) => {
                log_error(project_id, "PHASE1_FAILED", &format!(
                    "Phase 1 failed for {}: {}",
                    qualified_name, e
                ));
                errors.push(format!("Phase 1: {}", e));
                (FileEnrichmentOutput::default(), false)
            }
        };

        // =====================================================================
        // PHASE 2: Relationship Discovery (only if Phase 1 succeeded)
        // =====================================================================
        let (relationships, edges_created, phase2_success) = if phase1_success {
            match self.enrich_file_relationships(project_id, &request, &analysis).await {
                Ok(rel_output) => {
                    log_info(project_id, "PHASE2_SUCCESS", &format!(
                        "Phase 2 complete for {}: discovered {} relationships",
                        qualified_name,
                        rel_output.relationships.len()
                    ));

                    // Create edges for discovered relationships
                    let edges = self.create_file_relationship_edges(
                        project_id,
                        &qualified_name,
                        &rel_output.relationships,
                    ).await;

                    (rel_output.relationships, edges, true)
                }
                Err(e) => {
                    log_error(project_id, "PHASE2_FAILED", &format!(
                        "Phase 2 failed for {}: {}",
                        qualified_name, e
                    ));
                    errors.push(format!("Phase 2: {}", e));
                    (Vec::new(), Vec::new(), false)
                }
            }
        } else {
            (Vec::new(), Vec::new(), false)
        };

        let processing_time_ms = start.elapsed().as_millis() as u64;

        log_info(project_id, "FILE_ENRICH_COMPLETE", &format!(
            "File enrichment complete for {} in {}ms: phase1={}, phase2={}, edges={}",
            qualified_name,
            processing_time_ms,
            phase1_success,
            phase2_success,
            edges_created.len()
        ));

        Ok(FileEnrichmentResult {
            qualified_name,
            analysis,
            relationships,
            edges_created,
            processing_time_ms,
            phase1_success,
            phase2_success,
            errors,
        })
    }

    /// Enrich multiple files in batch
    pub async fn enrich_files_batch(
        &self,
        project_id: &str,
        requests: Vec<FileEnrichmentRequest>,
    ) -> Result<BatchFileEnrichmentResult, AppError> {
        let start = Instant::now();
        let mut results = Vec::new();
        let mut success_count = 0;
        let mut failed_count = 0;

        log_info(project_id, "BATCH_FILE_ENRICH_START", &format!(
            "Starting batch file enrichment for {} files",
            requests.len()
        ));

        for request in requests {
            match self.enrich_file(project_id, request).await {
                Ok(result) => {
                    if result.phase1_success {
                        success_count += 1;
                    } else {
                        failed_count += 1;
                    }
                    results.push(result);
                }
                Err(e) => {
                    failed_count += 1;
                    warn!("Failed to enrich file: {}", e);
                }
            }
        }

        let total_processing_time_ms = start.elapsed().as_millis() as u64;

        log_info(project_id, "BATCH_FILE_ENRICH_COMPLETE", &format!(
            "Batch file enrichment complete in {}ms: success={}, failed={}",
            total_processing_time_ms,
            success_count,
            failed_count
        ));

        Ok(BatchFileEnrichmentResult {
            results,
            success_count,
            failed_count,
            total_processing_time_ms,
        })
    }

    /// Get all File nodes that need enrichment
    pub async fn get_files_for_enrichment(
        &self,
        project_id: &str,
    ) -> Result<Vec<FileEnrichmentRequest>, AppError> {
        let graph_name = get_graph_name(project_id);

        // V2 Schema: Use FileNode instead of File
        let query = r#"MATCH (f:FileNode)
            WHERE f.file_enriched IS NULL OR f.file_enriched = false
            RETURN f.fqn, f.path, f.extension, f.language, f.size
            ORDER BY f.fqn
            LIMIT 100"#;

        let result = self.falkordb_client
            .query_with_stats(&graph_name, query)
            .map_err(|e| AppError::DatabaseError(format!("Failed to query files: {}", e)))?;

        let mut files = Vec::new();

        // Skip header row
        for row in result.data.iter().skip(1) {
            if row.len() >= 3 {
                let qualified_name = row.get(0).cloned().unwrap_or_default();
                if qualified_name.is_empty() || qualified_name == "null" {
                    continue;
                }

                let file_path = row.get(1).cloned().unwrap_or_default();
                let extension = row.get(2).cloned().unwrap_or_default();
                let language = row.get(3).cloned().filter(|s| !s.is_empty() && s != "null");
                let size_str = row.get(4).cloned().unwrap_or_else(|| "0".to_string());
                let size_bytes = size_str.parse::<i64>().unwrap_or(0);

                // Load file content
                let content = self.load_file_content(&file_path);

                files.push(FileEnrichmentRequest {
                    qualified_name,
                    file_path,
                    extension,
                    language,
                    content,
                    size_bytes,
                });
            }
        }

        debug!("Found {} files for enrichment in project {}", files.len(), project_id);
        Ok(files)
    }

    /// Get all project files for relationship matching
    pub async fn get_project_files_for_relationship(
        &self,
        project_id: &str,
        exclude_qualified_name: &str,
    ) -> Result<Vec<ProjectFileInfo>, AppError> {
        let graph_name = get_graph_name(project_id);

        // V2 Schema: Use FileNode instead of File
        // Get files with their Phase 1 enrichment data (if available)
        let query = format!(
            r#"MATCH (f:FileNode)
            WHERE f.fqn <> '{}'
            RETURN f.fqn, f.path, f.file_summary, f.file_type, f.file_key_concepts
            ORDER BY f.fqn"#,
            escape_cypher_string(exclude_qualified_name)
        );

        let result = self.falkordb_client
            .query_with_stats(&graph_name, &query)
            .map_err(|e| AppError::DatabaseError(format!("Failed to query project files: {}", e)))?;

        let mut files = Vec::new();

        // Skip header row
        for row in result.data.iter().skip(1) {
            if row.len() >= 2 {
                let qualified_name = row.get(0).cloned().unwrap_or_default();
                if qualified_name.is_empty() || qualified_name == "null" {
                    continue;
                }

                let file_path = row.get(1).cloned().unwrap_or_default();
                let summary = row.get(2).cloned().filter(|s| !s.is_empty() && s != "null");
                let file_type = row.get(3).cloned().filter(|s| !s.is_empty() && s != "null");
                let key_concepts_str = row.get(4).cloned().filter(|s| !s.is_empty() && s != "null");

                // Parse key_concepts from JSON string
                let key_concepts = key_concepts_str.and_then(|s| {
                    serde_json::from_str::<Vec<String>>(&s).ok()
                });

                files.push(ProjectFileInfo {
                    qualified_name,
                    file_path,
                    summary,
                    file_type,
                    key_concepts,
                });
            }
        }

        debug!("Found {} project files for relationship matching", files.len());
        Ok(files)
    }

    // =========================================================================
    // PHASE 1: Analysis
    // =========================================================================

    /// Phase 1: Analyze file content to extract metadata
    async fn enrich_file_analysis(
        &self,
        project_id: &str,
        request: &FileEnrichmentRequest,
    ) -> Result<FileEnrichmentOutput, AppError> {
        // Load system prompt
        let system_prompt = self.load_system_prompt(project_id).await;

        // Build analysis input
        let input = FileEnrichmentInput {
            system_prompt: system_prompt.clone(),
            qualified_name: request.qualified_name.clone(),
            file_name: extract_file_name(&request.file_path),
            file_path: request.file_path.clone(),
            extension: request.extension.clone(),
            language: request.language.clone(),
            content: request.content.clone(),
            size_bytes: request.size_bytes,
        };

        // Build prompt
        let prompt = self.build_file_analysis_prompt(&input);

        // Get model config
        let llm_config = self.get_llm_config();

        // Call LLM
        let response: FileEnrichmentOutput = generate_json(
            self.llm_provider.as_ref(),
            &prompt,
            Some(&system_prompt),
            Some(llm_config),
        ).await?;

        Ok(response)
    }

    /// Store Phase 1 analysis results on File node
    async fn store_file_analysis(
        &self,
        project_id: &str,
        qualified_name: &str,
        analysis: &FileEnrichmentOutput,
    ) -> Result<(), AppError> {
        let graph_name = get_graph_name(project_id);

        // Serialize arrays to JSON
        let main_functions_json = serde_json::to_string(&analysis.main_functions).unwrap_or_else(|_| "[]".to_string());
        let key_concepts_json = serde_json::to_string(&analysis.key_concepts).unwrap_or_else(|_| "[]".to_string());
        let dependencies_json = serde_json::to_string(&analysis.dependencies).unwrap_or_else(|_| "[]".to_string());
        let keywords_json = serde_json::to_string(&analysis.keywords).unwrap_or_else(|_| "[]".to_string());

        let query = format!(
            r#"MATCH (f:File {{qualified_name: '{}'}})
            SET f.file_type = '{}',
                f.file_main_functions = '{}',
                f.file_key_concepts = '{}',
                f.file_dependencies = '{}',
                f.file_summary = '{}',
                f.file_keywords = '{}',
                f.file_enriched = true,
                f.file_enriched_at = datetime()
            RETURN f.qualified_name"#,
            escape_cypher_string(qualified_name),
            escape_cypher_string(&analysis.file_type),
            escape_cypher_string(&main_functions_json),
            escape_cypher_string(&key_concepts_json),
            escape_cypher_string(&dependencies_json),
            escape_cypher_string(&analysis.summary),
            escape_cypher_string(&keywords_json),
        );

        self.falkordb_client
            .query(&graph_name, &query)
            .map_err(|e| AppError::DatabaseError(format!("Failed to store file analysis: {}", e)))?;

        Ok(())
    }

    /// Build Phase 1 analysis prompt
    fn build_file_analysis_prompt(&self, input: &FileEnrichmentInput) -> String {
        format!(r#"Analyze the following source code file and extract metadata.

## Project Context
{}

## File Information
- File: {}
- Path: {}
- Extension: {}
- Language: {}
- Size: {} bytes

## Source Code
```{}
{}
```

## Task
Analyze this file and provide the following information in JSON format:

1. **file_type**: A short description of what type of file this is (e.g., "React component", "REST API controller", "Database model", "Configuration file")

2. **main_functions**: List of main functions, classes, or components defined in this file (max 10)

3. **key_concepts**: Important concepts, algorithms, patterns, or domain-specific logic found in this file (max 5)

4. **dependencies**: External libraries or imports used (max 10)

5. **summary**: A 2-3 sentence summary of what this file does and its purpose in the project

6. **keywords**: Keywords for search, including non-English terms for domain concepts (max 10)

## Response Format (JSON)
{{
    "file_type": "description of file type",
    "main_functions": ["function1", "function2"],
    "key_concepts": ["concept1", "concept2"],
    "dependencies": ["library1", "library2"],
    "summary": "2-3 sentence summary",
    "keywords": ["keyword1", "keyword2"]
}}

Respond ONLY with the JSON object, no additional text."#,
            input.system_prompt,
            input.file_name,
            input.file_path,
            input.extension,
            input.language.as_deref().unwrap_or("unknown"),
            input.size_bytes,
            input.language.as_deref().unwrap_or(""),
            input.content
        )
    }

    // =========================================================================
    // PHASE 2: Relationship Discovery
    // =========================================================================

    /// Phase 2: Discover relationships between files
    async fn enrich_file_relationships(
        &self,
        project_id: &str,
        request: &FileEnrichmentRequest,
        analysis: &FileEnrichmentOutput,
    ) -> Result<FileRelationshipOutput, AppError> {
        // Get project files for matching
        let project_files = self.get_project_files_for_relationship(project_id, &request.qualified_name).await?;

        if project_files.is_empty() {
            debug!("No project files available for relationship matching");
            return Ok(FileRelationshipOutput { relationships: Vec::new() });
        }

        // Load system prompt
        let system_prompt = self.load_system_prompt(project_id).await;

        // Build relationship input
        let input = FileRelationshipInput {
            system_prompt: system_prompt.clone(),
            source_qualified_name: request.qualified_name.clone(),
            source_file_path: request.file_path.clone(),
            source_analysis: analysis.clone(),
            project_files,
        };

        // Build prompt
        let prompt = self.build_file_relationship_prompt(&input);

        // Get model config
        let llm_config = self.get_llm_config();

        // Call LLM
        let response: FileRelationshipOutput = generate_json(
            self.llm_provider.as_ref(),
            &prompt,
            Some(&system_prompt),
            Some(llm_config),
        ).await?;

        Ok(response)
    }

    /// Create edges from discovered file relationships
    async fn create_file_relationship_edges(
        &self,
        project_id: &str,
        source_qualified_name: &str,
        relationships: &[FileRelationship],
    ) -> Vec<FileEdgeCreated> {
        let graph_name = get_graph_name(project_id);
        let mut edges_created = Vec::new();

        for rel in relationships {
            // Parse relationship type
            let rel_type = match FileRelationshipType::from_str(&rel.relationship_type) {
                Some(t) => t,
                None => {
                    warn!("Unknown relationship type: {}", rel.relationship_type);
                    continue;
                }
            };

            // Find target file by path
            let target_qualified_name = match self.find_file_by_path(project_id, &rel.target_file_path).await {
                Ok(Some(qn)) => qn,
                Ok(None) => {
                    debug!("Target file not found: {}", rel.target_file_path);
                    continue;
                }
                Err(e) => {
                    warn!("Error finding target file {}: {}", rel.target_file_path, e);
                    continue;
                }
            };

            // Create edge with properties
            let edge_type = rel_type.as_str();
            let helpful_aspects_json = serde_json::to_string(&rel.helpful_aspects).unwrap_or_else(|_| "[]".to_string());
            let contributions_json = serde_json::to_string(&rel.potential_contributions).unwrap_or_else(|_| "[]".to_string());

            let query = format!(
                r#"MATCH (source:File {{qualified_name: '{}'}})
                MATCH (target:File {{qualified_name: '{}'}})
                MERGE (source)-[r:{}]->(target)
                SET r.confidence_score = {},
                    r.helpful_aspects = '{}',
                    r.potential_contributions = '{}',
                    r.usage_suggestions = '{}',
                    r.created_at = datetime()
                RETURN count(r)"#,
                escape_cypher_string(source_qualified_name),
                escape_cypher_string(&target_qualified_name),
                edge_type,
                rel.confidence_score,
                escape_cypher_string(&helpful_aspects_json),
                escape_cypher_string(&contributions_json),
                escape_cypher_string(&rel.usage_suggestions),
            );

            match self.falkordb_client.query(&graph_name, &query) {
                Ok(_) => {
                    log_info(project_id, "EDGE_CREATED", &format!(
                        "Created {} edge: {} -> {} (confidence: {:.2})",
                        edge_type,
                        source_qualified_name,
                        target_qualified_name,
                        rel.confidence_score
                    ));

                    edges_created.push(FileEdgeCreated {
                        source_qualified_name: source_qualified_name.to_string(),
                        target_qualified_name,
                        edge_type: edge_type.to_string(),
                        confidence_score: rel.confidence_score,
                    });
                }
                Err(e) => {
                    warn!("Failed to create edge: {}", e);
                }
            }
        }

        edges_created
    }

    /// Find File node by path
    async fn find_file_by_path(
        &self,
        project_id: &str,
        file_path: &str,
    ) -> Result<Option<String>, AppError> {
        let graph_name = get_graph_name(project_id);

        // Try exact match first
        let query = format!(
            r#"MATCH (f:File {{path: '{}'}})
            RETURN f.qualified_name
            LIMIT 1"#,
            escape_cypher_string(file_path)
        );

        let result = self.falkordb_client
            .query_with_stats(&graph_name, &query)
            .map_err(|e| AppError::DatabaseError(format!("Failed to find file: {}", e)))?;

        // Check if found
        if result.data.len() > 1 && !result.data[1].is_empty() {
            let qn = result.data[1][0].clone();
            if !qn.is_empty() && qn != "null" {
                return Ok(Some(qn));
            }
        }

        // V2 Schema: Use FileNode instead of File
        // Try CONTAINS match (for partial paths)
        let query = format!(
            r#"MATCH (f:FileNode)
            WHERE f.path CONTAINS '{}'
            RETURN f.fqn
            LIMIT 1"#,
            escape_cypher_string(file_path)
        );

        let result = self.falkordb_client
            .query_with_stats(&graph_name, &query)
            .map_err(|e| AppError::DatabaseError(format!("Failed to find file: {}", e)))?;

        if result.data.len() > 1 && !result.data[1].is_empty() {
            let qn = result.data[1][0].clone();
            if !qn.is_empty() && qn != "null" {
                return Ok(Some(qn));
            }
        }

        Ok(None)
    }

    /// Build Phase 2 relationship prompt
    fn build_file_relationship_prompt(&self, input: &FileRelationshipInput) -> String {
        // Build project files list
        let project_files_list: String = input.project_files
            .iter()
            .map(|f| {
                let summary = f.summary.as_deref().unwrap_or("(not yet analyzed)");
                let file_type = f.file_type.as_deref().unwrap_or("unknown");
                format!("- {} [{}]: {}", f.file_path, file_type, summary)
            })
            .collect::<Vec<_>>()
            .join("\n");

        format!(r#"Analyze the relationships between a source file and other files in the project.

## Project Context
{}

## Source File
- Path: {}
- Type: {}
- Summary: {}
- Key Concepts: {:?}
- Dependencies: {:?}

## Project Files
{}

## Task
For each file that has a meaningful relationship with the source file, provide:

1. **relationship_type**: One of:
   - `direct_match`: Files that directly implement or extend the same functionality
   - `partial_match`: Files that share some functionality or patterns
   - `reference`: Files that are referenced by or reference the source file
   - `utility`: Utility files that could help with the source file's functionality

2. **confidence_score**: How confident you are in this relationship (0.0 - 1.0)

3. **helpful_aspects**: Specific aspects of the target file that could help (max 3)

4. **potential_contributions**: How the target file contributes to the source file's functionality (max 3)

5. **usage_suggestions**: A detailed suggestion on how to use the target file with the source

## Response Format (JSON)
{{
    "relationships": [
        {{
            "target_file_path": "path/to/file.ts",
            "relationship_type": "direct_match",
            "confidence_score": 0.85,
            "helpful_aspects": ["aspect1", "aspect2"],
            "potential_contributions": ["contribution1", "contribution2"],
            "usage_suggestions": "Detailed suggestion on how to use..."
        }}
    ]
}}

Rules:
- Only include files with meaningful relationships (confidence > 0.5)
- Maximum 10 relationships per file
- Focus on functional relationships, not just import/export

Respond ONLY with the JSON object, no additional text."#,
            input.system_prompt,
            input.source_file_path,
            input.source_analysis.file_type,
            input.source_analysis.summary,
            input.source_analysis.key_concepts,
            input.source_analysis.dependencies,
            project_files_list
        )
    }

    // =========================================================================
    // HELPERS
    // =========================================================================

    /// Load project system prompt
    async fn load_system_prompt(&self, project_id: &str) -> String {
        match self.system_prompt_service.get_active_prompt(project_id).await {
            Ok(Some(prompt)) => prompt.content,
            Ok(None) => "This is a software project.".to_string(),
            Err(e) => {
                warn!("Failed to load system prompt: {}", e);
                "This is a software project.".to_string()
            }
        }
    }

    /// Load file content from storage
    fn load_file_content(&self, file_path: &str) -> String {
        // Normalize path: convert backslashes to forward slashes for cross-platform compatibility
        let normalized_path = file_path.replace('\\', "/");
        match std::fs::read_to_string(&normalized_path) {
            Ok(content) => {
                // Limit content size to avoid LLM token limits
                if content.len() > 50000 {
                    content[..50000].to_string() + "\n... (truncated)"
                } else {
                    content
                }
            }
            Err(e) => {
                warn!("Failed to read file {}: {}", file_path, e);
                String::new()
            }
        }
    }

    /// Get LLM configuration
    fn get_llm_config(&self) -> LLMConfig {
        if let Some(ref config) = self.task_models {
            // Use method model for file enrichment (similar complexity)
            LLMConfig {
                model: config.enrichment_method.model.clone(),
                temperature: Some(0.1),
                max_tokens: Some(4096),
                ..Default::default()
            }
        } else {
            LLMConfig {
                temperature: Some(0.1),
                max_tokens: Some(4096),
                ..Default::default()
            }
        }
    }
}

// ============================================================================
// HELPERS
// ============================================================================

/// Extract file name from path
fn extract_file_name(path: &str) -> String {
    path.split(['/', '\\']).last().unwrap_or(path).to_string()
}

/// Escape special characters for Cypher string
fn escape_cypher_string(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('\'', "\\'")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
}

// ============================================================================
// TESTS
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_file_name() {
        assert_eq!(extract_file_name("src/main/java/App.java"), "App.java");
        assert_eq!(extract_file_name("src\\main\\java\\App.java"), "App.java");
        assert_eq!(extract_file_name("App.java"), "App.java");
    }

    #[test]
    fn test_escape_cypher_string() {
        assert_eq!(escape_cypher_string("test"), "test");
        assert_eq!(escape_cypher_string("it's"), "it\\'s");
        assert_eq!(escape_cypher_string("line\nbreak"), "line\\nbreak");
        assert_eq!(escape_cypher_string("path\\to\\file"), "path\\\\to\\\\file");
    }

    #[test]
    fn test_file_enrichment_request() {
        let request = FileEnrichmentRequest {
            qualified_name: "project.src.App.java".to_string(),
            file_path: "src/App.java".to_string(),
            extension: "java".to_string(),
            language: Some("java".to_string()),
            content: "public class App {}".to_string(),
            size_bytes: 100,
        };

        assert_eq!(request.qualified_name, "project.src.App.java");
        assert_eq!(request.extension, "java");
    }

    #[test]
    fn test_file_enrichment_result() {
        let result = FileEnrichmentResult {
            qualified_name: "project.src.App.java".to_string(),
            analysis: FileEnrichmentOutput {
                file_type: "Java Application".to_string(),
                main_functions: vec!["main".to_string()],
                key_concepts: vec!["entry point".to_string()],
                dependencies: vec!["java.lang".to_string()],
                summary: "Main application entry point".to_string(),
                keywords: vec!["main".to_string(), "app".to_string()],
            },
            relationships: vec![],
            edges_created: vec![],
            processing_time_ms: 100,
            phase1_success: true,
            phase2_success: true,
            errors: vec![],
        };

        assert_eq!(result.phase1_success, true);
        assert_eq!(result.analysis.file_type, "Java Application");
    }

    #[test]
    fn test_file_edge_created_serialization() {
        let edge = FileEdgeCreated {
            source_qualified_name: "project.src.App.java".to_string(),
            target_qualified_name: "project.src.Utils.java".to_string(),
            edge_type: "FILE_REFERENCES".to_string(),
            confidence_score: 0.85,
        };

        let json = serde_json::to_string(&edge).unwrap();
        assert!(json.contains("FILE_REFERENCES"));
        assert!(json.contains("0.85"));
    }
}
