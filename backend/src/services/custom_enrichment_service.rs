//! Custom Enrichment Service (P5-034, P5-035, P9-018, P9-032)
//!
//! This module provides custom template-based enrichment that stores
//! enrichment data directly to FalkorDB nodes.
//!
//! Key Features:
//! - Uses custom templates from EnrichmentTemplateService
//! - Stores custom_enrichment_data (JSON) on nodes
//! - Generates custom_enrichment_text for embedding (P5-035)
//! - Validates LLM output against template schema
//! - Rule-based template selection (P9-018)
//! - Edge creation from output_fields using edge_rules (P9-032)
//!
//! ## P9-032: Edge Resolution from Enrichment
//!
//! Templates can now define `output_fields` and `edge_rules` to create
//! relationships between enriched entities and other nodes in the graph.
//!
//! Example use case: Java Controller → JSP View relationship
//! 1. Template defines output_field: "view_references" (string_array)
//! 2. Template defines edge_rule: view_references → View (RENDERS edge)
//! 3. During enrichment, LLM extracts view names from controller code
//! 4. Service creates RENDERS edges to matching View nodes

use std::sync::Arc;
use std::time::Duration;
use chrono::Utc;
use futures_util::stream::{self, StreamExt};
use handlebars::Handlebars;
use log::{debug, info, warn};
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::MySqlPool;
use tokio::time::sleep;

/// Maximum number of retries for transient errors
const MAX_RETRIES: u32 = 5;
/// Base delay for exponential backoff (in milliseconds)
const BASE_DELAY_MS: u64 = 500;
/// Maximum delay between retries (in milliseconds)
const MAX_DELAY_MS: u64 = 10000;

use super::project_logger::{log_info, log_debug, log_warn, log_error, log_step_start, log_step_end, log_data};
use super::{SystemPromptService, FeatureService};

use crate::config::TaskModelsConfig;
use crate::db::falkordb::FalkorDBClient;
use crate::db::graph_schema::{get_graph_name, EnrichmentProperties, NodeType};
use crate::error::AppError;
use crate::models::{EnrichmentEntityType, EnrichmentTemplateResponse, EdgeRule, MatchStrategy};
use crate::models::node_classification::ClassificationResult;
use crate::models::classification_template::ClassificationInput as ClassInput;
use crate::models::classification_template::ClassificationMetadata;
use crate::services::{EnrichmentTemplateService, LLMOutputValidator, EnrichmentRuleService, ClassificationService};
use crate::ai::{LLMProvider, LLMConfig, generate_json, SummaryChunkService, extract_summary_sections_from_json, ContextProviderRegistry, ContextProviderInput};

// ============================================================================
// CUSTOM ENRICHMENT TYPES
// ============================================================================

/// Input for custom enrichment
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CustomEnrichmentInput {
    /// Entity qualified name
    #[serde(default)]
    pub qualified_name: String,
    /// Entity type (Class, Method, Module, Function)
    #[serde(default)]
    pub entity_type: EnrichmentEntityType,
    /// Entity name (short name)
    #[serde(default)]
    pub name: String,
    /// File path
    #[serde(default)]
    pub file_path: String,
    /// Programming language
    #[serde(default)]
    pub language: String,
    /// Source code
    #[serde(default)]
    pub source_code: String,
    /// Additional context (docstring, signature, etc.)
    pub context: Option<String>,
    /// P9-040: Markers on the entity (e.g., @Entity in Java, @dataclass in Python) for classification
    #[serde(default)]
    pub markers: Vec<String>,
    /// P9-040: Parent class/interface (for classification)
    pub extends: Option<String>,
    /// P9-040: Implemented interfaces (for classification)
    #[serde(default)]
    pub implements: Vec<String>,
    /// Start line number in file (1-indexed, for extracting method code)
    pub start_line: Option<i32>,
    /// End line number in file (1-indexed, inclusive)
    pub end_line: Option<i32>,
    /// Override node_type for rule matching (used for DynamicNodes like View, Config)
    /// If set, this will be used instead of entity_type.to_string() for rule matching
    pub node_type_override: Option<String>,
}

/// Edge created during enrichment (P9-032)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreatedEdge {
    /// Type of edge created (e.g., "RENDERS", "REFERENCES")
    pub edge_type: String,
    /// Target node qualified name
    pub target_qualified_name: String,
    /// Target node type (e.g., "View", "Class")
    pub target_node_type: String,
    /// Source field from which the edge was created
    pub source_field: String,
}

/// Result of custom enrichment
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomEnrichmentResult {
    /// Entity qualified name
    pub qualified_name: String,
    /// Entity type
    pub entity_type: String,
    /// P9-040: All node classifications from Step 1 (e.g., ["Entity", "Auditable"])
    #[serde(default)]
    pub node_classifications: Vec<String>,
    /// P9-040: Classification confidence (0.0 - 1.0)
    pub classification_confidence: Option<f32>,
    /// P9-040: How classification was determined ("rule" or "llm")
    pub classification_method: Option<String>,
    /// Template ID used
    pub template_id: String,
    /// Template version
    pub template_version: String,
    /// Enrichment data (JSON)
    pub enrichment_data: Value,
    /// Flattened text for embedding (P5-035)
    pub enrichment_text: String,
    /// Validation passed
    pub validation_passed: bool,
    /// Validation errors (if any)
    pub validation_errors: Vec<String>,
    /// Edges created from edge_rules (P9-032)
    pub edges_created: Vec<CreatedEdge>,
    /// Processing time in ms
    pub processing_time_ms: u64,
}

/// Batch custom enrichment result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatchCustomEnrichmentResult {
    /// Individual results
    pub results: Vec<CustomEnrichmentResult>,
    /// Successfully enriched count
    pub success_count: usize,
    /// Failed count
    pub failed_count: usize,
    /// Total processing time
    pub total_processing_time_ms: u64,
}

// ============================================================================
// CUSTOM ENRICHMENT SERVICE
// ============================================================================

/// Custom Enrichment Service
///
/// Handles template-based enrichment with custom fields
/// and stores results in FalkorDB.
///
/// P9-040: Now implements Two-Step Enrichment:
/// - Step 1: Classification (uses ClassificationService with small model)
/// - Step 2: Deep enrichment (uses template based on {node_type, classification})
#[derive(Clone)]
pub struct CustomEnrichmentService {
    #[allow(dead_code)]
    db_pool: MySqlPool,
    falkordb_client: FalkorDBClient,
    llm_provider: Arc<dyn LLMProvider>,
    template_service: EnrichmentTemplateService,
    rule_service: EnrichmentRuleService,
    /// P9-040: Classification service for Step 1
    classification_service: ClassificationService,
    output_validator: LLMOutputValidator,
    /// Per-task model configuration from .env
    task_models: Option<TaskModelsConfig>,
    /// P9-040: Whether to run Step 1 classification before enrichment
    enable_classification: bool,
    /// System prompt service for loading project context
    system_prompt_service: SystemPromptService,
    /// Feature service for loading project features
    feature_service: FeatureService,
    /// Handlebars template engine
    handlebars: Handlebars<'static>,
    /// SummaryChunkService for creating SummaryChunk nodes from enrichment data
    summary_chunk_service: SummaryChunkService,
}

impl CustomEnrichmentService {
    /// Create a new CustomEnrichmentService
    pub fn new(
        db_pool: MySqlPool,
        falkordb_client: FalkorDBClient,
        llm_provider: Arc<dyn LLMProvider>,
    ) -> Self {
        let template_service = EnrichmentTemplateService::new(db_pool.clone());
        let rule_service = EnrichmentRuleService::new(db_pool.clone());
        // Use ClassificationService with LLM for proper classification support
        let classification_service = ClassificationService::with_llm(db_pool.clone(), llm_provider.clone());
        let output_validator = LLMOutputValidator::new();
        let system_prompt_service = SystemPromptService::new(db_pool.clone());
        let feature_service = FeatureService::new(falkordb_client.clone());
        let summary_chunk_service = SummaryChunkService::new(falkordb_client.clone());

        // Create Handlebars with HTML escaping disabled
        // (source code should not be HTML-escaped in prompts)
        let mut handlebars = Handlebars::new();
        handlebars.register_escape_fn(handlebars::no_escape);

        Self {
            db_pool,
            falkordb_client,
            llm_provider,
            template_service,
            rule_service,
            classification_service,
            output_validator,
            task_models: None,
            enable_classification: true, // P9-040: Enabled by default
            system_prompt_service,
            feature_service,
            handlebars,
            summary_chunk_service,
        }
    }

    /// Create with task model configuration from .env
    pub fn with_task_models(
        db_pool: MySqlPool,
        falkordb_client: FalkorDBClient,
        llm_provider: Arc<dyn LLMProvider>,
        task_models: TaskModelsConfig,
    ) -> Self {
        let template_service = EnrichmentTemplateService::new(db_pool.clone());
        let rule_service = EnrichmentRuleService::new(db_pool.clone());
        // Use ClassificationService with LLM for proper classification support
        let classification_service = ClassificationService::with_llm(db_pool.clone(), llm_provider.clone());
        let output_validator = LLMOutputValidator::new();
        let system_prompt_service = SystemPromptService::new(db_pool.clone());
        let feature_service = FeatureService::new(falkordb_client.clone());
        let summary_chunk_service = SummaryChunkService::new(falkordb_client.clone());

        // Create Handlebars with HTML escaping disabled
        // (source code should not be HTML-escaped in prompts)
        let mut handlebars = Handlebars::new();
        handlebars.register_escape_fn(handlebars::no_escape);

        Self {
            db_pool,
            falkordb_client,
            llm_provider,
            template_service,
            rule_service,
            classification_service,
            output_validator,
            task_models: Some(task_models),
            enable_classification: true, // P9-040: Enabled by default
            system_prompt_service,
            feature_service,
            handlebars,
            summary_chunk_service,
        }
    }

    /// P9-040: Enable or disable Two-Step classification
    pub fn with_classification(mut self, enabled: bool) -> Self {
        self.enable_classification = enabled;
        self
    }

    /// Get model name for entity type from task_models config
    fn get_model_for_entity_type(&self, entity_type: &EnrichmentEntityType) -> String {
        if let Some(ref config) = self.task_models {
            match entity_type {
                EnrichmentEntityType::Class => config.enrichment_class.model.clone(),
                EnrichmentEntityType::Method => config.enrichment_method.model.clone(),
                EnrichmentEntityType::Module => config.enrichment_module.model.clone(),
                // File uses same model as Method (similar complexity)
                EnrichmentEntityType::File => config.enrichment_method.model.clone(),
            }
        } else {
            // Fallback to empty string (provider will use its default)
            String::new()
        }
    }

    /// P9-040: Two-Step Enrichment
    ///
    /// Step 1: Classification (if enabled)
    /// - Classify the node using ClassificationService (small model)
    /// - Store classification on the node
    ///
    /// Step 2: Deep Enrichment
    /// - Match enrichment rules using file path, node type, AND classification
    /// - Select template based on {entity_type, node_classification}
    /// - Run deep enrichment using large model
    pub async fn enrich_entity(
        &self,
        project_id: &str,
        input: CustomEnrichmentInput,
    ) -> Result<CustomEnrichmentResult, AppError> {
        let start = std::time::Instant::now();
        // Use node_type_override if provided (for DynamicNodes like View, Config)
        // Otherwise fall back to entity_type.to_string()
        let node_type_str = input.node_type_override.clone()
            .unwrap_or_else(|| input.entity_type.to_string());

        // =====================================================================
        // PRE-STEP: Load source code from file if not already available
        // This ensures both Classification and Enrichment have access to source code
        // =====================================================================
        let source_code = self.load_source_code(
            &input.file_path,
            &input.source_code,
            input.start_line,
            input.end_line,
        );

        // =====================================================================
        // STEP 1: Classification (P9-040)
        // =====================================================================
        let classification_result = if self.enable_classification {
            // Build classification input from enrichment input
            let class_input = ClassInput {
                node_type: node_type_str.clone(),
                qualified_name: input.qualified_name.clone(),
                name: input.name.clone(),
                file_path: input.file_path.clone(),
                source_code: source_code.clone(),
                metadata: ClassificationMetadata {
                    markers: input.markers.clone(),
                    modifiers: vec![],
                    extends: input.extends.clone(),
                    implements: input.implements.clone(),
                    package: None,
                    parameter_count: None,
                    return_type: None,
                    line_count: None,
                },
            };

            // Run classification
            match self.classification_service.classify_node(project_id, &class_input).await {
                Ok(result) => {
                    log::info!(
                        "Classified {} as {:?} (confidence: {:.2}, method: {})",
                        input.qualified_name,
                        result.node_classifications,
                        result.confidence,
                        result.detection_method
                    );
                    // Store classification on the node
                    if let Err(e) = self.store_node_classification(
                        project_id,
                        &input.qualified_name,
                        &input.entity_type,
                        &result,
                    ).await {
                        log::warn!("Failed to store classification for {}: {}", input.qualified_name, e);
                    }
                    Some(result)
                }
                Err(e) => {
                    log::warn!(
                        "Classification failed for {}, proceeding without: {}",
                        input.qualified_name, e
                    );
                    None
                }
            }
        } else {
            None
        };

        // Get classifications array from result
        let node_classifications: Vec<String> = classification_result
            .as_ref()
            .map(|r| r.node_classifications.clone())
            .unwrap_or_default();

        // =====================================================================
        // STEP 2: Rule Matching with Classification (P9-040) - Match ALL rules
        // =====================================================================
        let all_rule_results = self.rule_service
            .match_all_rules_with_classifications(
                project_id,
                &input.file_path,
                &node_type_str,
                &node_classifications,
            )
            .await?;

        // Get first classification for backward compatibility
        let first_classification = node_classifications.first().cloned();

        // Check if any rule says to skip
        for rule_result in &all_rule_results {
            if rule_result.should_skip {
                if let Some(ref matched_rule) = rule_result.matched_rule {
                    log_info(project_id, "SKIP", &format!(
                        "Skipping enrichment for {} due to rule '{}'",
                        input.qualified_name,
                        matched_rule.rule_name
                    ));
                    return Ok(CustomEnrichmentResult {
                        qualified_name: input.qualified_name,
                        entity_type: input.entity_type.to_string(),
                        node_classifications: node_classifications.clone(),
                        classification_confidence: classification_result.as_ref().map(|r| r.confidence),
                        classification_method: classification_result.as_ref().map(|r| r.detection_method.to_string()),
                        template_id: String::new(),
                        template_version: String::new(),
                        enrichment_data: Value::Null,
                        enrichment_text: String::new(),
                        validation_passed: true,
                        validation_errors: vec![format!("Skipped by rule: {}", matched_rule.rule_name)],
                        edges_created: Vec::new(),
                        processing_time_ms: start.elapsed().as_millis() as u64,
                    });
                }
            }
        }

        // Filter to only non-skip rules with templates
        let rules_to_apply: Vec<_> = all_rule_results
            .into_iter()
            .filter(|r| !r.should_skip && r.template_id.is_some())
            .collect();

        // If no rules matched, skip enrichment
        if rules_to_apply.is_empty() {
            log_info(project_id, "SKIP_NO_RULE", &format!(
                "Skipping enrichment for {} - no matching rule (path={}, type={}, class={:?})",
                input.qualified_name,
                input.file_path,
                node_type_str,
                node_classifications
            ));
            return Ok(CustomEnrichmentResult {
                qualified_name: input.qualified_name,
                entity_type: input.entity_type.to_string(),
                node_classifications: node_classifications.clone(),
                classification_confidence: classification_result.as_ref().map(|r| r.confidence),
                classification_method: classification_result.as_ref().map(|r| r.detection_method.to_string()),
                template_id: String::new(),
                template_version: String::new(),
                enrichment_data: Value::Null,
                enrichment_text: String::new(),
                validation_passed: true,
                validation_errors: vec!["Skipped: no matching enrichment rule".to_string()],
                edges_created: Vec::new(),
                processing_time_ms: start.elapsed().as_millis() as u64,
            });
        }

        // Log all matched rules
        log_info(project_id, "RULES_MATCHED", &format!(
            "Matched {} rules for {} (will run in order by priority DESC): {:?}",
            rules_to_apply.len(),
            input.qualified_name,
            rules_to_apply.iter()
                .filter_map(|r| r.matched_rule.as_ref().map(|m| format!("{}(p={})", m.rule_name, m.priority)))
                .collect::<Vec<_>>()
        ));

        // Prepare shared context (will be reused across all templates)
        let system_prompt_content = self.load_system_prompt(project_id).await;
        let features = self.load_features(project_id).await;

        // Query inheritance info from graph relationships (INHERITS/IMPLEMENTS)
        // This fetches extends (parent class) and implements (interfaces) from actual graph relationships
        // rather than relying on node properties which may be NULL
        let (extends_from_graph, implements_from_graph) = self.query_inheritance_info(
            project_id,
            &input.qualified_name
        ).await;

        // Note: source_code is already loaded at the beginning of this function (PRE-STEP)
        // to ensure both Classification and Enrichment have access to it
        let clean_qualified_name = self.strip_project_id_prefix(&input.qualified_name, project_id);
        let clean_file_path = self.convert_to_relative_path(&input.file_path, project_id);
        let (class_name, method_name, module_name) = self.get_entity_name_mappings(
            &input.name,
            &input.entity_type,
            &clean_qualified_name,
        );

        // Accumulate results across all templates
        let mut merged_response: Value = json!({});
        let mut all_edges_created: Vec<CreatedEdge> = Vec::new();
        let mut all_validation_errors: Vec<String> = Vec::new();
        let mut last_template_id = String::new();
        let mut last_template_version = String::new();

        // Run each matched rule/template in order (priority DESC - higher priority first)
        for rule_result in rules_to_apply {
            let matched_rule = rule_result.matched_rule.as_ref().unwrap();
            let template_id = rule_result.template_id.as_ref().unwrap();

            log_info(project_id, "RULE_APPLY", &format!(
                "Applying rule '{}' (priority={}) with template_id='{}' for {}",
                matched_rule.rule_name, matched_rule.priority, template_id, input.qualified_name
            ));

            // Get template for this rule
            let template = self.template_service
                .get_template_by_id(project_id, template_id)
                .await?;

            log_info(project_id, "TEMPLATE_SELECT", &format!(
                "Using template '{}' (id={}, version={}) from rule '{}'",
                template.template_name, template.id, template.template_version, matched_rule.rule_name
            ));

            // Build entity context using extensible ContextProvider system
            // This allows Module entities to get children_classes, children_summaries via graph queries
            let context_registry = ContextProviderRegistry::new();

            // Create provider input from enrichment input
            let provider_input = ContextProviderInput {
                project_id: project_id.to_string(),
                entity_type: input.entity_type.to_string(),
                name: input.name.clone(),
                qualified_name: clean_qualified_name.clone(),
                file_path: clean_file_path.clone(),
                language: input.language.clone(),
                source_code: Some(source_code.clone()),
                docstring: input.context.clone(),
                node_classifications: node_classifications.clone(),
            };

            // Base context with project-level and relationship data
            // These are NOT entity-specific and queried separately
            let base_context = json!({
                "system_prompt": &system_prompt_content,
                "features": &features,
                // extends/implements are queried from INHERITS/IMPLEMENTS relationships in graph
                // This is more accurate than using input.extends/input.implements which may be NULL
                "extends": &extends_from_graph,
                "implements": &implements_from_graph,
            });

            // Build complete context by running all applicable providers
            // Providers will add: entity_name, entity_type, source_code, children_classes, etc.
            let entity_context = context_registry.build_context(
                &provider_input,
                &self.falkordb_client,
                base_context,
            ).await?;

            // Build LLM request
            let schema = self.template_service.generate_output_schema(&template);
            let model = self.get_model_for_entity_type(&input.entity_type);
            let llm_config = LLMConfig {
                model: model.clone(),
                temperature: Some(0.1),
                max_tokens: Some(2048),
                ..Default::default()
            };

            // Build and log prompt
            log_step_start(project_id, "LLM_CALL", &format!(
                "Enrichment for {} with template '{}'", input.qualified_name, template.template_name
            ));
            let full_prompt = self.build_enrichment_prompt(&template, &entity_context, &schema)?;
            log_data(project_id, "LLM_PROMPT", "prompt", &full_prompt);

            // Call LLM
            let response: Value = generate_json(
                self.llm_provider.as_ref(),
                &full_prompt,
                None,
                Some(llm_config),
            ).await?;

            log_data(project_id, "LLM_RESPONSE", "response", &serde_json::to_string_pretty(&response).unwrap_or_default());
            log_step_end(project_id, "LLM_CALL", &format!(
                "Enrichment for {} with template '{}'", input.qualified_name, template.template_name
            ), true);

            // Validate output
            let validation_result = self.output_validator.validate_output(&response, &template);
            for error in &validation_result.errors {
                all_validation_errors.push(format!("[{}] {}", template.template_name, error.message));
            }
            for field in &validation_result.missing_fields {
                all_validation_errors.push(format!("[{}] Missing required field: {}", template.template_name, field));
            }

            // Merge response into accumulated result
            // New fields are added, existing fields are preserved (not overwritten)
            if let Value::Object(ref response_map) = response {
                if let Value::Object(ref mut merged_map) = merged_response {
                    for (key, value) in response_map {
                        // Only insert if key doesn't exist (preserve fields from earlier templates)
                        if !merged_map.contains_key(key) {
                            merged_map.insert(key.clone(), value.clone());
                        }
                    }
                }
            }

            // Create edges from this template's edge_rules using MERGED response
            // This allows edge rules to access fields from ALL templates
            if let Some(ref edge_rules) = template.edge_rules {
                let edges = self.create_edges_from_rules(
                    project_id,
                    &input.qualified_name,
                    &merged_response,
                    edge_rules,
                )?;
                all_edges_created.extend(edges);
            }

            // Track last template for metadata
            last_template_id = template.id.clone();
            last_template_version = template.template_version.clone();
        }

        // After all templates have run, store the merged result
        let enrichment_text = EnrichmentProperties::extract_text_from_json(&merged_response);

        // Store merged result in FalkorDB with all output_fields extracted
        // Collect all output_fields from all templates that were applied
        // Pass node_type_override for DynamicNodes (View, Config, etc.) to use correct label
        self.store_merged_enrichment(
            project_id,
            &input.qualified_name,
            &input.entity_type,
            &merged_response,
            &enrichment_text,
            &last_template_id,
            &last_template_version,
            input.node_type_override.as_deref(),
        ).await?;

        // Create SummaryChunk nodes from enrichment data for embedding
        // Extract embeddable fields (summary, overview, logic_steps, etc.) and create chunks
        let sections = extract_summary_sections_from_json(&merged_response);
        if !sections.is_empty() {
            match self.summary_chunk_service.store_summary_chunks(
                project_id,
                &input.qualified_name,
                &sections,
                None, // embedding_model will be set during embedding phase
            ).await {
                Ok(chunk_count) => {
                    log_info(project_id, "SUMMARY_CHUNKS", &format!(
                        "Created {} SummaryChunk nodes for {}",
                        chunk_count, input.qualified_name
                    ));
                }
                Err(e) => {
                    log_warn(project_id, "SUMMARY_CHUNKS", &format!(
                        "Failed to create SummaryChunk nodes for {}: {}",
                        input.qualified_name, e
                    ));
                    // Don't fail enrichment if chunk creation fails
                }
            }
        }

        Ok(CustomEnrichmentResult {
            qualified_name: input.qualified_name,
            entity_type: input.entity_type.to_string(),
            node_classifications,
            classification_confidence: classification_result.as_ref().map(|r| r.confidence),
            classification_method: classification_result.as_ref().map(|r| r.detection_method.to_string()),
            template_id: last_template_id,
            template_version: last_template_version,
            enrichment_data: merged_response,
            enrichment_text,
            validation_passed: all_validation_errors.is_empty(),
            validation_errors: all_validation_errors,
            edges_created: all_edges_created,
            processing_time_ms: start.elapsed().as_millis() as u64,
        })
    }

    /// P9-040: Store node classification in FalkorDB
    async fn store_node_classification(
        &self,
        project_id: &str,
        qualified_name: &str,
        entity_type: &EnrichmentEntityType,
        classification: &ClassificationResult,
    ) -> Result<(), AppError> {
        let graph_name = get_graph_name(project_id);
        let now = Utc::now().timestamp();

        let node_type = match entity_type {
            EnrichmentEntityType::Class => NodeType::Class,
            EnrichmentEntityType::Method => NodeType::Method,
            EnrichmentEntityType::Module => NodeType::Module,
            EnrichmentEntityType::File => NodeType::File,
        };

        let escaped_qn = escape_cypher_string(qualified_name);

        // Store classifications as JSON array
        let classifications_json = serde_json::to_string(&classification.node_classifications)
            .unwrap_or_else(|_| "[]".to_string());
        let escaped_classifications = escape_cypher_string(&classifications_json);

        // Note: tenant_id not needed - graph-per-tenant isolation via graph_name
        // V2 Schema: Use DefinitionNode label with definition_type filter (not separate Class/Method labels)
        // Store only node_classifications (array) - primary can be derived as first element
        let query = format!(
            r#"MATCH (n:DefinitionNode {{qualified_name: '{}', definition_type: '{}'}})
            SET n.node_classifications = '{}',
                n.classification_confidence = {},
                n.classification_method = '{}',
                n.classified_at = {}
            RETURN n"#,
            escaped_qn,
            node_type.as_str(),
            escaped_classifications,
            classification.confidence,
            classification.detection_method,
            now
        );

        self.falkordb_client
            .query(&graph_name, &query)
            .map_err(|e| AppError::InternalError(format!(
                "Failed to store classification for {}: {}",
                qualified_name, e
            )))?;

        Ok(())
    }

    /// Build enrichment prompt from template using Handlebars engine
    ///
    /// Supports full Handlebars syntax including:
    /// - Simple placeholders: {{variable_name}}
    /// - Loops: {{#each array}}...{{/each}}
    /// - Conditionals: {{#if condition}}...{{/if}}
    fn build_enrichment_prompt(
        &self,
        template: &EnrichmentTemplateResponse,
        entity_context: &Value,
        schema: &Value,
    ) -> Result<String, AppError> {
        let system_prompt = template.system_prompt.clone()
            .unwrap_or_else(|| "You are a code analysis assistant.".to_string());

        // Use Handlebars to render the template with full syntax support
        let rendered_prompt = self.handlebars
            .render_template(&template.prompt_template, entity_context)
            .map_err(|e| AppError::InternalError(format!(
                "Failed to render template: {}. Context: {:?}",
                e, entity_context
            )))?;

        Ok(format!(
            "{}\n\n## ENTITY TO ANALYZE\n{}\n\n## REQUIRED OUTPUT (JSON Schema)\n{}\n\nReturn ONLY valid JSON, no markdown code blocks.",
            system_prompt,
            rendered_prompt,
            serde_json::to_string_pretty(schema).unwrap_or_default()
        ))
    }

    /// Helper: Strip project_id prefix from qualified_name
    /// Input: "f054f18a-e1dd-4676-928f-0ad1d4200aa2.JtProject.src.main.java..."
    /// Output: "JtProject.src.main.java..."
    fn strip_project_id_prefix(&self, qualified_name: &str, project_id: &str) -> String {
        let prefix = format!("{}.", project_id);
        if qualified_name.starts_with(&prefix) {
            qualified_name[prefix.len()..].to_string()
        } else {
            qualified_name.to_string()
        }
    }

    /// Helper: Convert storage path to relative path
    /// Input: "./storage/f054f18a-e1dd-4676-928f-0ad1d4200aa2/source/JtProject/src/main/java/..."
    /// Output: "JtProject/src/main/java/..."
    fn convert_to_relative_path(&self, file_path: &str, project_id: &str) -> String {
        // Patterns to strip: ./storage/{project_id}/source/ or storage\{project_id}\source\
        let patterns = [
            format!("./storage/{}/source/", project_id),
            format!("./storage\\{}\\source\\", project_id),
            format!("storage/{}/source/", project_id),
            format!("storage\\{}\\source\\", project_id),
        ];

        let mut result = file_path.to_string();
        for pattern in &patterns {
            if result.starts_with(pattern) {
                result = result[pattern.len()..].to_string();
                break;
            }
        }

        // Normalize path separators to forward slashes
        result.replace('\\', "/")
    }

    /// Helper: Map entity_name to specific template variable based on entity_type
    /// Returns (class_name, method_name, module_name) tuple
    ///
    /// For Method entities, extracts class_name from qualified_name
    /// Example: "pkg.ClassName.methodName" -> class_name="ClassName", method_name="methodName"
    fn get_entity_name_mappings(
        &self,
        entity_name: &str,
        entity_type: &EnrichmentEntityType,
        qualified_name: &str,
    ) -> (String, String, String) {
        match entity_type {
            EnrichmentEntityType::Class => (entity_name.to_string(), String::new(), String::new()),
            EnrichmentEntityType::Method => {
                // For methods, extract parent class name from qualified_name
                // Format: "path.to.ClassName.methodName" -> ClassName
                let parts: Vec<&str> = qualified_name.split('.').collect();
                let class_name = if parts.len() >= 2 {
                    parts[parts.len() - 2].to_string()
                } else {
                    String::new()
                };
                (class_name, entity_name.to_string(), String::new())
            }
            EnrichmentEntityType::Module => (String::new(), String::new(), entity_name.to_string()),
            // For File, use file name in the module_name slot (reuse for file context)
            EnrichmentEntityType::File => (String::new(), String::new(), entity_name.to_string()),
        }
    }

    /// Helper: Load project system prompt
    async fn load_system_prompt(&self, project_id: &str) -> String {
        match self.system_prompt_service.get_active_prompt(project_id).await {
            Ok(Some(prompt)) => prompt.content,
            Ok(None) => {
                log::debug!("No active system prompt for project {}", project_id);
                "This is a software project.".to_string()
            }
            Err(e) => {
                log::warn!("Failed to load system prompt for project {}: {}", project_id, e);
                "This is a software project.".to_string()
            }
        }
    }

    /// Helper: Load project features as JSON array
    async fn load_features(&self, project_id: &str) -> Vec<Value> {
        match self.feature_service.list_features(project_id).await {
            Ok(response) => {
                response.features.iter().map(|f| {
                    json!({
                        "code": f.code,
                        "name": f.name,
                        "description": f.description.clone()
                    })
                }).collect()
            }
            Err(e) => {
                log::warn!("Failed to load features for project {}: {}", project_id, e);
                vec![]
            }
        }
    }

    /// Helper: Read source code from file system
    ///
    /// If source_code is empty, attempts to read from the file_path.
    /// If start_line/end_line are provided, extracts only those lines (for Method entities).
    /// The file_path should be the storage path (e.g., ./storage/{project_id}/source/...)
    fn load_source_code(
        &self,
        file_path: &str,
        existing_source: &str,
        start_line: Option<i32>,
        end_line: Option<i32>,
    ) -> String {
        // Return existing source if available
        if !existing_source.is_empty() {
            return existing_source.to_string();
        }

        // Normalize path: convert backslashes to forward slashes for cross-platform compatibility
        let normalized_path = file_path.replace('\\', "/");

        // Try to read from file
        match std::fs::read_to_string(&normalized_path) {
            Ok(content) => {
                // If line range is specified, extract only those lines
                if let (Some(start), Some(end)) = (start_line, end_line) {
                    let lines: Vec<&str> = content.lines().collect();
                    let start_idx = (start - 1).max(0) as usize; // Convert 1-indexed to 0-indexed
                    let end_idx = end.min(lines.len() as i32) as usize;

                    if start_idx < lines.len() {
                        let extracted: String = lines[start_idx..end_idx.min(lines.len())]
                            .join("\n");
                        log::debug!(
                            "Extracted lines {}-{} ({} bytes) from file: {}",
                            start, end, extracted.len(), file_path
                        );
                        return extracted;
                    }
                }

                // No line range - return entire file
                log::debug!("Loaded {} bytes from file: {}", content.len(), file_path);
                content
            }
            Err(e) => {
                log::warn!("Failed to read source file {}: {}", file_path, e);
                String::new()
            }
        }
    }

    /// Helper: Query inheritance information (extends/implements) from graph relationships
    ///
    /// Returns (extends: Option<String>, implements: Vec<String>)
    /// - extends: Name of parent class from INHERITS relationship
    /// - implements: Names of interfaces from IMPLEMENTS relationship
    async fn query_inheritance_info(&self, project_id: &str, qualified_name: &str) -> (Option<String>, Vec<String>) {
        let graph_name = get_graph_name(project_id);
        let escaped_qn = escape_cypher_string(qualified_name);

        // Query INHERITS relationships (extends)
        let inherits_query = format!(
            r#"MATCH (n {{qualified_name: '{}'}})-[:INHERITS]->(parent)
               RETURN parent.name as parent_name LIMIT 1"#,
            escaped_qn
        );

        let extends = match self.falkordb_client.query_with_stats(&graph_name, &inherits_query) {
            Ok(result) => {
                if result.data.len() > 1 {
                    // Skip header row (index 0)
                    result.data.get(1)
                        .and_then(|row| row.first())
                        .cloned()
                        .filter(|s| !s.is_empty() && s != "NULL")
                } else {
                    None
                }
            }
            Err(e) => {
                log::debug!("Failed to query INHERITS for {}: {}", qualified_name, e);
                None
            }
        };

        // Query IMPLEMENTS relationships (interfaces)
        let implements_query = format!(
            r#"MATCH (n {{qualified_name: '{}'}})-[:IMPLEMENTS]->(iface)
               RETURN iface.name as interface_name"#,
            escaped_qn
        );

        let implements = match self.falkordb_client.query_with_stats(&graph_name, &implements_query) {
            Ok(result) => {
                result.data.iter()
                    .skip(1) // Skip header row
                    .filter_map(|row| row.first().cloned())
                    .filter(|s| !s.is_empty() && s != "NULL")
                    .collect()
            }
            Err(e) => {
                log::debug!("Failed to query IMPLEMENTS for {}: {}", qualified_name, e);
                Vec::new()
            }
        };

        (extends, implements)
    }

    /// Enrich multiple entities in batch with parallel processing
    ///
    /// Uses concurrent processing with configurable parallelism to speed up
    /// enrichment. Default concurrency is 5 parallel LLM calls.
    pub async fn enrich_entities_batch(
        &self,
        project_id: &str,
        inputs: Vec<CustomEnrichmentInput>,
    ) -> Result<BatchCustomEnrichmentResult, AppError> {
        self.enrich_entities_batch_with_concurrency(project_id, inputs, 5).await
    }

    /// Check if an error is retryable (transient errors like pool timeout, connection errors)
    fn is_retryable_error(error: &AppError) -> bool {
        let error_str = error.to_string().to_lowercase();
        // Database connection pool errors
        error_str.contains("pool timed out")
            || error_str.contains("connection refused")
            || error_str.contains("connection reset")
            || error_str.contains("broken pipe")
            || error_str.contains("too many connections")
            // Network/API errors
            || error_str.contains("timeout")
            || error_str.contains("rate_limit")
            || error_str.contains("overloaded")
            || error_str.contains("temporarily unavailable")
            || error_str.contains("503")
            || error_str.contains("502")
            || error_str.contains("429")
    }

    /// Calculate delay for exponential backoff with jitter
    fn calculate_backoff_delay(attempt: u32) -> Duration {
        let delay_ms = BASE_DELAY_MS * 2u64.pow(attempt);
        let delay_ms = delay_ms.min(MAX_DELAY_MS);
        // Add some jitter (0-200ms) using simple time-based randomness
        let jitter = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos() as u64 % 200;
        Duration::from_millis(delay_ms + jitter)
    }

    /// Enrich a single entity with retry logic for transient errors
    async fn enrich_entity_with_retry(
        &self,
        project_id: &str,
        input: CustomEnrichmentInput,
    ) -> Result<CustomEnrichmentResult, AppError> {
        let qn = input.qualified_name.clone();
        let mut last_error: Option<AppError> = None;

        for attempt in 0..=MAX_RETRIES {
            if attempt > 0 {
                let delay = Self::calculate_backoff_delay(attempt - 1);
                log_warn(project_id, "RETRY", &format!(
                    "Retrying enrichment for {} (attempt {}/{}) after {:?}",
                    qn, attempt + 1, MAX_RETRIES + 1, delay
                ));
                sleep(delay).await;
            }

            match self.enrich_entity(project_id, input.clone()).await {
                Ok(result) => return Ok(result),
                Err(e) => {
                    if Self::is_retryable_error(&e) && attempt < MAX_RETRIES {
                        log_warn(project_id, "RETRYABLE_ERROR", &format!(
                            "Retryable error for {} (attempt {}/{}): {}",
                            qn, attempt + 1, MAX_RETRIES + 1, e
                        ));
                        last_error = Some(e);
                        continue;
                    }
                    // Non-retryable error or max retries reached
                    return Err(e);
                }
            }
        }

        // All retries exhausted
        Err(last_error.unwrap_or_else(|| AppError::InternalError(
            format!("Enrichment failed for {} after {} retries", qn, MAX_RETRIES)
        )))
    }

    /// Enrich multiple entities in batch with configurable concurrency
    ///
    /// # Arguments
    /// * `project_id` - The project ID
    /// * `inputs` - Vector of entities to enrich
    /// * `concurrency` - Maximum number of parallel LLM calls
    ///
    /// # Performance
    /// With concurrency=5 and 100 entities:
    /// - Sequential: ~100 * 2s = 200s
    /// - Parallel: ~100 / 5 * 2s = 40s (5x faster)
    pub async fn enrich_entities_batch_with_concurrency(
        &self,
        project_id: &str,
        inputs: Vec<CustomEnrichmentInput>,
        concurrency: usize,
    ) -> Result<BatchCustomEnrichmentResult, AppError> {
        let start = std::time::Instant::now();
        let total_count = inputs.len();

        info!(
            "Starting parallel enrichment: {} entities with concurrency {}, max_retries={}",
            total_count, concurrency, MAX_RETRIES
        );

        // Process entities in parallel using buffer_unordered with retry
        let results: Vec<CustomEnrichmentResult> = stream::iter(inputs)
            .map(|input| {
                let project_id = project_id.to_string();
                async move {
                    let qn = input.qualified_name.clone();
                    let entity_type = input.entity_type.to_string();

                    // Use retry wrapper instead of direct call
                    match self.enrich_entity_with_retry(&project_id, input).await {
                        Ok(result) => result,
                        Err(e) => {
                            warn!("Failed to enrich {} after all retries: {}", qn, e);
                            // Create a failed result
                            CustomEnrichmentResult {
                                qualified_name: qn,
                                entity_type,
                                node_classifications: Vec::new(),
                                classification_confidence: None,
                                classification_method: None,
                                template_id: String::new(),
                                template_version: String::new(),
                                enrichment_data: Value::Null,
                                enrichment_text: String::new(),
                                validation_passed: false,
                                validation_errors: vec![e.to_string()],
                                edges_created: Vec::new(),
                                processing_time_ms: 0,
                            }
                        }
                    }
                }
            })
            .buffer_unordered(concurrency)
            .collect()
            .await;

        // Count successes and failures
        let success_count = results.iter().filter(|r| r.validation_passed).count();
        let failed_count = results.len() - success_count;

        let elapsed = start.elapsed();
        info!(
            "Parallel enrichment completed: {} success, {} failed in {:.2}s ({:.1} entities/sec)",
            success_count,
            failed_count,
            elapsed.as_secs_f64(),
            total_count as f64 / elapsed.as_secs_f64()
        );

        Ok(BatchCustomEnrichmentResult {
            results,
            success_count,
            failed_count,
            total_processing_time_ms: elapsed.as_millis() as u64,
        })
    }

    /// Store custom enrichment data in FalkorDB (P5-034)
    /// Also extracts individual fields from output_fields to node properties
    async fn store_custom_enrichment(
        &self,
        project_id: &str,
        qualified_name: &str,
        entity_type: &EnrichmentEntityType,
        data: &Value,
        text: &str,
        template_id: &str,
        template_version: &str,
        output_fields: &Option<Vec<crate::models::dynamic_node_type::OutputFieldDef>>,
    ) -> Result<(), AppError> {
        let graph_name = get_graph_name(project_id);
        let now = Utc::now().timestamp();

        // Determine node label and definition_type for V2 schema
        // For V2: Class, Method, Module use DefinitionNode label with definition_type filter
        // File uses FileNode label (separate structural node)
        let (node_label, definition_type_filter) = match entity_type {
            EnrichmentEntityType::Class => ("DefinitionNode", Some("Class")),
            EnrichmentEntityType::Method => ("DefinitionNode", Some("Method")),
            EnrichmentEntityType::Module => ("DefinitionNode", Some("Module")),
            EnrichmentEntityType::File => ("FileNode", None),
        };

        // Escape strings for Cypher
        let data_json = serde_json::to_string(data).unwrap_or_default();
        let escaped_data = escape_cypher_string(&data_json);
        let escaped_text = escape_cypher_string(text);
        let escaped_template_id = escape_cypher_string(template_id);
        let escaped_template_version = escape_cypher_string(template_version);
        let escaped_qn = escape_cypher_string(qualified_name);

        // Note: tenant_id not needed - graph-per-tenant isolation via graph_name

        // Build additional SET statements for individual fields from output_fields
        let mut additional_sets = String::new();
        if let Some(fields) = output_fields {
            for field in fields {
                if let Some(value) = data.get(&field.name) {
                    let field_value = match value {
                        Value::String(s) => format!("'{}'", escape_cypher_string(s)),
                        Value::Number(n) => n.to_string(),
                        Value::Bool(b) => b.to_string(),
                        Value::Array(arr) => {
                            // Convert array to Cypher list format
                            let items: Vec<String> = arr.iter()
                                .filter_map(|v| match v {
                                    Value::String(s) => Some(format!("'{}'", escape_cypher_string(s))),
                                    Value::Number(n) => Some(n.to_string()),
                                    Value::Bool(b) => Some(b.to_string()),
                                    _ => None,
                                })
                                .collect();
                            format!("[{}]", items.join(", "))
                        },
                        _ => continue, // Skip complex objects for now
                    };
                    additional_sets.push_str(&format!(",\n                n.{} = {}", field.name, field_value));
                }
            }
        }

        // V2 Schema: Use node_label with optional definition_type filter
        let definition_type_clause = definition_type_filter
            .map(|dt| format!(", definition_type: '{}'", dt))
            .unwrap_or_default();

        let query = format!(
            r#"MATCH (n:{} {{qualified_name: '{}'{}}})
            SET n.custom_enrichment_data = '{}',
                n.custom_enrichment_text = '{}',
                n.enrichment_template_id = '{}',
                n.enrichment_template_version = '{}',
                n.enriched_at = {},
                n.custom_enriched = true{}
            RETURN n"#,
            node_label,
            escaped_qn,
            definition_type_clause,
            escaped_data,
            escaped_text,
            escaped_template_id,
            escaped_template_version,
            now,
            additional_sets
        );

        self.falkordb_client
            .query(&graph_name, &query)
            .map_err(|e| AppError::InternalError(format!(
                "Failed to store custom enrichment for {}: {}",
                qualified_name, e
            )))?;

        log::debug!(
            "Stored custom enrichment for {} (template: {}, version: {})",
            qualified_name,
            template_id,
            template_version
        );

        Ok(())
    }

    /// Store merged enrichment data from multiple templates in FalkorDB
    ///
    /// This function stores the merged JSON from all matching templates and extracts
    /// ALL keys from the merged JSON as individual node properties.
    ///
    /// Unlike `store_custom_enrichment()` which uses template-specific output_fields,
    /// this function extracts all keys from the merged response automatically.
    ///
    /// For DynamicNodes (like View, Config), pass node_type_override to use "DynamicNode" label.
    async fn store_merged_enrichment(
        &self,
        project_id: &str,
        qualified_name: &str,
        entity_type: &EnrichmentEntityType,
        data: &Value,
        text: &str,
        template_id: &str,
        template_version: &str,
        node_type_override: Option<&str>,
    ) -> Result<(), AppError> {
        let graph_name = get_graph_name(project_id);
        let now = Utc::now().timestamp();

        // Determine node label for MATCH query (V2 Schema)
        // For DynamicNodes (node_type_override is set), use "DynamicNode" as the label
        // For Class/Method/Module, use "DefinitionNode" with definition_type filter
        // For File, use "FileNode"
        let (node_label, definition_type_filter) = if node_type_override.is_some() {
            ("DynamicNode".to_string(), None)
        } else {
            match entity_type {
                EnrichmentEntityType::Class => ("DefinitionNode".to_string(), Some("Class")),
                EnrichmentEntityType::Method => ("DefinitionNode".to_string(), Some("Method")),
                EnrichmentEntityType::Module => ("DefinitionNode".to_string(), Some("Module")),
                EnrichmentEntityType::File => ("FileNode".to_string(), None),
            }
        };

        // Escape strings for Cypher
        let data_json = serde_json::to_string(data).unwrap_or_default();
        let escaped_data = escape_cypher_string(&data_json);
        let escaped_text = escape_cypher_string(text);
        let escaped_template_id = escape_cypher_string(template_id);
        let escaped_template_version = escape_cypher_string(template_version);
        let escaped_qn = escape_cypher_string(qualified_name);

        // Build additional SET statements for ALL fields from the merged JSON
        let mut additional_sets = String::new();
        if let Value::Object(ref map) = data {
            for (key, value) in map {
                let field_value = match value {
                    Value::String(s) => format!("'{}'", escape_cypher_string(s)),
                    Value::Number(n) => n.to_string(),
                    Value::Bool(b) => b.to_string(),
                    Value::Array(arr) => {
                        // Convert array to Cypher list format
                        let items: Vec<String> = arr.iter()
                            .filter_map(|v| match v {
                                Value::String(s) => Some(format!("'{}'", escape_cypher_string(s))),
                                Value::Number(n) => Some(n.to_string()),
                                Value::Bool(b) => Some(b.to_string()),
                                _ => None,
                            })
                            .collect();
                        format!("[{}]", items.join(", "))
                    },
                    Value::Null => continue, // Skip null values
                    Value::Object(_) => {
                        // Store nested objects as JSON strings
                        let nested_json = serde_json::to_string(value).unwrap_or_default();
                        format!("'{}'", escape_cypher_string(&nested_json))
                    },
                };
                additional_sets.push_str(&format!(",\n                n.{} = {}", key, field_value));
            }
        }

        // V2 Schema: Add definition_type filter if present
        let definition_type_clause = definition_type_filter
            .map(|dt| format!(", definition_type: '{}'", dt))
            .unwrap_or_default();

        let query = format!(
            r#"MATCH (n:{} {{qualified_name: '{}'{}}})
            SET n.custom_enrichment_data = '{}',
                n.custom_enrichment_text = '{}',
                n.enrichment_template_id = '{}',
                n.enrichment_template_version = '{}',
                n.enriched_at = {},
                n.custom_enriched = true{}
            RETURN n"#,
            node_label,
            escaped_qn,
            definition_type_clause,
            escaped_data,
            escaped_text,
            escaped_template_id,
            escaped_template_version,
            now,
            additional_sets
        );

        log::debug!(
            "Storing merged enrichment for {} with label={}{}, data_len={}",
            qualified_name, node_label, definition_type_clause, escaped_data.len()
        );

        self.falkordb_client
            .query(&graph_name, &query)
            .map_err(|e| AppError::InternalError(format!(
                "Failed to store merged enrichment for {} (label={}): {}",
                qualified_name, node_label, e
            )))?;

        log::debug!(
            "Stored merged enrichment for {} (last template: {}, fields extracted: {})",
            qualified_name,
            template_id,
            if let Value::Object(ref map) = data { map.len() } else { 0 }
        );

        Ok(())
    }

    /// Get custom enrichment data from a node
    ///
    /// Reads all important enrichment fields from the graph, including:
    /// - Core: summary, business_purpose, feature_code, layer
    /// - Classification: node_classifications
    /// - Quality: complexity_level, code_smells, security_concerns
    /// - Metadata: enriched_at, template info
    pub async fn get_custom_enrichment(
        &self,
        project_id: &str,
        qualified_name: &str,
    ) -> Result<Option<EnrichmentProperties>, AppError> {
        let graph_name = get_graph_name(project_id);
        let escaped_qn = escape_cypher_string(qualified_name);

        // Note: tenant_id not needed - graph-per-tenant isolation via graph_name
        // Read all important enrichment fields from the graph
        let query = format!(
            r#"MATCH (n {{qualified_name: '{}'}})
            RETURN n.custom_enrichment_data as data,
                   n.custom_enrichment_text as text,
                   n.enrichment_template_id as template_id,
                   n.enrichment_template_version as template_version,
                   n.enriched_at as enriched_at,
                   n.summary as summary,
                   n.business_purpose as business_purpose,
                   n.feature_code as feature_code,
                   n.layer as layer,
                   n.node_classifications as node_classifications,
                   n.architectural_role as architectural_role,
                   n.complexity_level as complexity_level,
                   n.classification_confidence as classification_confidence,
                   n.classification_method as classification_method,
                   n.business_domain as business_domain,
                   n.design_patterns as design_patterns,
                   n.code_smells as code_smells,
                   n.security_concerns as security_concerns"#,
            escaped_qn
        );

        let result = self.falkordb_client
            .query_with_stats(&graph_name, &query)
            .map_err(|e| AppError::InternalError(format!(
                "Failed to get custom enrichment: {}",
                e
            )))?;

        // Helper to filter empty/null strings
        let filter_empty = |s: Option<String>| -> Option<String> {
            s.filter(|v| !v.is_empty() && v != "null" && v != "NULL")
        };

        // Helper to parse JSON array string to Vec<String>
        let parse_string_array = |s: Option<String>| -> Option<Vec<String>> {
            s.and_then(|v| {
                if v.is_empty() || v == "null" || v == "NULL" {
                    return None;
                }
                // Try to parse as JSON array
                serde_json::from_str::<Vec<String>>(&v).ok()
            })
        };

        // Parse result
        if result.data.len() > 1 {
            let row = &result.data[1]; // Skip header
            if row.len() >= 5 {
                let data = row.get(0).cloned();
                let text = row.get(1).cloned();
                let template_id = row.get(2).cloned();
                let template_version = row.get(3).cloned();
                let enriched_at = row.get(4).and_then(|s| s.parse::<i64>().ok());

                // Read additional fields (indices 5-17)
                let summary = row.get(5).cloned();
                let business_purpose = row.get(6).cloned();
                let feature_code = row.get(7).cloned();
                let layer = row.get(8).cloned();
                let node_classifications = row.get(9).cloned();
                let architectural_role = row.get(10).cloned();
                let complexity_level = row.get(11).cloned();
                let classification_confidence = row.get(12).and_then(|s| s.parse::<f64>().ok());
                let classification_method = row.get(13).cloned();
                let business_domain = row.get(14).cloned();
                let design_patterns = row.get(15).cloned();
                let code_smells = row.get(16).cloned();
                let security_concerns = row.get(17).cloned();

                if data.is_some() || text.is_some() || summary.is_some() {
                    return Ok(Some(EnrichmentProperties {
                        custom_enrichment_data: filter_empty(data),
                        custom_enrichment_text: filter_empty(text),
                        enrichment_template_id: filter_empty(template_id),
                        enrichment_template_version: filter_empty(template_version),
                        enriched_at,
                        summary: filter_empty(summary),
                        business_purpose: filter_empty(business_purpose),
                        feature_code: filter_empty(feature_code),
                        layer: filter_empty(layer),
                        node_classifications: parse_string_array(node_classifications),
                        architectural_role: filter_empty(architectural_role),
                        complexity_level: filter_empty(complexity_level),
                        classification_confidence,
                        classification_method: filter_empty(classification_method),
                        business_domain: filter_empty(business_domain),
                        design_patterns: parse_string_array(design_patterns),
                        code_smells: parse_string_array(code_smells),
                        security_concerns: parse_string_array(security_concerns),
                        ..Default::default()
                    }));
                }
            }
        }

        Ok(None)
    }

    /// Clear custom enrichment data from a node
    ///
    /// Removes all enrichment fields including:
    /// - Core: summary, business_purpose, feature_code, layer
    /// - Classification: node_classifications
    /// - Quality: complexity_level, code_smells, security_concerns
    /// - Metadata: enriched_at, template info
    pub async fn clear_custom_enrichment(
        &self,
        project_id: &str,
        qualified_name: &str,
    ) -> Result<(), AppError> {
        let graph_name = get_graph_name(project_id);
        let escaped_qn = escape_cypher_string(qualified_name);

        // Note: tenant_id not needed - graph-per-tenant isolation via graph_name
        // Remove all enrichment fields to ensure clean state
        let query = format!(
            r#"MATCH (n {{qualified_name: '{}'}})
            REMOVE n.custom_enrichment_data,
                   n.custom_enrichment_text,
                   n.enrichment_template_id,
                   n.enrichment_template_version,
                   n.enriched_at,
                   n.custom_enriched,
                   n.summary,
                   n.business_purpose,
                   n.feature_code,
                   n.layer,
                   n.node_classifications,
                   n.architectural_role,
                   n.complexity_level,
                   n.classification_confidence,
                   n.classification_method,
                   n.business_domain,
                   n.design_patterns,
                   n.code_smells,
                   n.security_concerns
            RETURN n"#,
            escaped_qn
        );

        self.falkordb_client
            .query(&graph_name, &query)
            .map_err(|e| AppError::InternalError(format!(
                "Failed to clear custom enrichment: {}",
                e
            )))?;

        Ok(())
    }

    // =========================================================================
    // P9-032: Edge Resolution from Enrichment Output
    // =========================================================================

    /// Create edges based on edge rules from enrichment output (P9-032)
    ///
    /// This method processes the LLM enrichment response and creates edges
    /// to other nodes based on the template's edge_rules configuration.
    ///
    /// # Example
    /// If the enrichment response contains:
    /// ```json
    /// { "view_references": ["home", "dashboard"] }
    /// ```
    /// And the edge_rule defines:
    /// - field: "view_references"
    /// - edge_type: "RENDERS"
    /// - target_node_type: "View"
    /// - match_strategy: "simple_name"
    ///
    /// This will create RENDERS edges from the source entity to View nodes
    /// named "home" and "dashboard".
    fn create_edges_from_rules(
        &self,
        project_id: &str,
        source_qualified_name: &str,
        enrichment_data: &Value,
        edge_rules: &[EdgeRule],
    ) -> Result<Vec<CreatedEdge>, AppError> {
        let mut created_edges = Vec::new();
        let graph_name = get_graph_name(project_id);

        log_step_start(project_id, "EDGE_RULES", &format!(
            "Processing {} edge rules for {}",
            edge_rules.len(), source_qualified_name
        ));
        log_data(project_id, "EDGE_RULES", "enrichment_data", &serde_json::to_string_pretty(enrichment_data).unwrap_or_default());

        for (rule_idx, rule) in edge_rules.iter().enumerate() {
            log_debug(project_id, "EDGE_RULES", &format!(
                "Rule[{}]: field='{}', edge_type='{}', target_type='{}', strategy={:?}",
                rule_idx, rule.field, rule.edge_type, rule.target_node_type, rule.match_strategy
            ));

            // Get values from the specified field in enrichment data
            let values = self.get_field_values(enrichment_data, &rule.field);

            if values.is_empty() {
                log_warn(project_id, "EDGE_RULES", &format!(
                    "Rule[{}]: No values found for field '{}' in enrichment_data",
                    rule_idx, rule.field
                ));
                continue;
            }

            log_info(project_id, "EDGE_RULES", &format!(
                "Rule[{}]: Found {} values for field '{}': {:?}",
                rule_idx, values.len(), rule.field, values
            ));

            // For each value, try to find matching target node and create edge
            for (val_idx, value) in values.iter().enumerate() {
                log_debug(project_id, "EDGE_RULES", &format!(
                    "Rule[{}] Value[{}]: Searching for target '{}' (type={}, strategy={:?})",
                    rule_idx, val_idx, value, rule.target_node_type, rule.match_strategy
                ));

                let target_qn = self.find_target_node(
                    project_id,
                    value,
                    &rule.target_node_type,
                    &rule.match_strategy,
                    rule.regex_pattern.as_deref(),
                    rule.target_property.as_deref(),
                )?;

                if let Some(target_qualified_name) = target_qn {
                    log_info(project_id, "EDGE_RULES", &format!(
                        "Rule[{}] Value[{}]: Found target node: {}",
                        rule_idx, val_idx, target_qualified_name
                    ));

                    // Create edge
                    match self.create_edge(
                        &graph_name,
                        source_qualified_name,
                        &target_qualified_name,
                        &rule.edge_type,
                        &rule.target_node_type,
                    ) {
                        Ok(_) => {
                            log_info(project_id, "EDGE_RULES", &format!(
                                "EDGE CREATED: {} -[{}]-> {}",
                                source_qualified_name, rule.edge_type, target_qualified_name
                            ));

                            created_edges.push(CreatedEdge {
                                edge_type: rule.edge_type.clone(),
                                target_qualified_name: target_qualified_name.clone(),
                                target_node_type: rule.target_node_type.clone(),
                                source_field: rule.field.clone(),
                            });
                        }
                        Err(e) => {
                            log_error(project_id, "EDGE_RULES", &format!(
                                "Failed to create edge {} -[{}]-> {}: {}",
                                source_qualified_name, rule.edge_type, target_qualified_name, e
                            ));
                        }
                    }
                } else {
                    log_warn(project_id, "EDGE_RULES", &format!(
                        "Rule[{}] Value[{}]: NO TARGET FOUND for '{}' (type={}, strategy={:?})",
                        rule_idx, val_idx, value, rule.target_node_type, rule.match_strategy
                    ));
                }
            }
        }

        log_step_end(project_id, "EDGE_RULES", &format!(
            "Edge rules for {}", source_qualified_name
        ), true);
        log_info(project_id, "EDGE_RULES", &format!(
            "Total edges created: {} for {}",
            created_edges.len(), source_qualified_name
        ));

        Ok(created_edges)
    }

    /// Get values from enrichment data for a given field
    ///
    /// Supports both single string values and string arrays
    fn get_field_values(&self, data: &Value, field_name: &str) -> Vec<String> {
        data.get(field_name)
            .map(|v| {
                if let Some(arr) = v.as_array() {
                    // Field is an array of values
                    arr.iter()
                        .filter_map(|item| item.as_str().map(String::from))
                        .collect()
                } else if let Some(s) = v.as_str() {
                    // Field is a single string
                    vec![s.to_string()]
                } else {
                    vec![]
                }
            })
            .unwrap_or_default()
    }

    /// Find a target node based on match strategy
    ///
    /// # Match Strategies
    /// - `QualifiedName`: Match by qualified_name property (exact match)
    /// - `SimpleName`: Match by name property (entity name only)
    /// - `FilePath`: Match by file_path property
    /// - `Regex`: Apply regex pattern to extract matching part, then match
    fn find_target_node(
        &self,
        project_id: &str,
        value: &str,
        target_node_type: &str,
        match_strategy: &MatchStrategy,
        regex_pattern: Option<&str>,
        target_property: Option<&str>,
    ) -> Result<Option<String>, AppError> {
        let graph_name = get_graph_name(project_id);

        log_debug(project_id, "FIND_TARGET", &format!(
            "Searching for target: value='{}', type='{}', strategy={:?}, regex={:?}, property={:?}",
            value, target_node_type, match_strategy, regex_pattern, target_property
        ));

        // Determine which property to match against
        let property = match (match_strategy, target_property) {
            (_, Some(prop)) => prop.to_string(),
            (MatchStrategy::QualifiedName, None) => "qualified_name".to_string(),
            (MatchStrategy::SimpleName, None) => "name".to_string(),
            (MatchStrategy::FilePath, None) => "file_path".to_string(),
            (MatchStrategy::Regex, None) => "qualified_name".to_string(),
        };

        // Transform value based on strategy
        let match_value = match match_strategy {
            MatchStrategy::Regex => {
                if let Some(pattern) = regex_pattern {
                    // Apply regex to extract matching part
                    match Regex::new(pattern) {
                        Ok(re) => {
                            let transformed = re
                                .captures(value)
                                .and_then(|caps| caps.get(1).or(caps.get(0)))
                                .map(|m| m.as_str().to_string())
                                .unwrap_or_else(|| value.to_string());
                            log_debug(project_id, "FIND_TARGET", &format!(
                                "Regex transformed: '{}' -> '{}'", value, transformed
                            ));
                            transformed
                        }
                        Err(e) => {
                            log_warn(project_id, "FIND_TARGET", &format!(
                                "Invalid regex pattern '{}': {}", pattern, e
                            ));
                            value.to_string()
                        }
                    }
                } else {
                    value.to_string()
                }
            }
            _ => value.to_string(),
        };

        // Build and execute query
        // Note: tenant_id not needed - graph-per-tenant isolation via graph_name
        //
        // For Feature nodes, return the 'code' property as the identifier
        // (Feature nodes use 'code' instead of 'qualified_name')
        let return_property = if target_node_type == "Feature" {
            "code"
        } else {
            "qualified_name"
        };

        let query = format!(
            r#"MATCH (n:{})
            WHERE n.{} = '{}'
            RETURN n.{} as qn
            LIMIT 1"#,
            target_node_type,
            property,
            escape_cypher_string(&match_value),
            return_property
        );

        log_debug(project_id, "FIND_TARGET", &format!("Query: {}", query.replace('\n', " ")));

        let result = self.falkordb_client
            .query_with_stats(&graph_name, &query)
            .map_err(|e| {
                log_error(project_id, "FIND_TARGET", &format!("Query failed: {}", e));
                AppError::DatabaseError(format!("Failed to find target node: {}", e))
            })?;

        log_debug(project_id, "FIND_TARGET", &format!(
            "Query result: {} rows, data={:?}",
            result.data.len(), result.data
        ));

        // Extract qualified_name from result
        // Skip header row if present (data[0] is typically headers)
        if result.data.len() > 1 && !result.data[1].is_empty() {
            let qn = result.data[1][0].clone();
            if !qn.is_empty() && qn != "null" {
                log_info(project_id, "FIND_TARGET", &format!(
                    "Found target: {} (matched {}='{}' on {})",
                    qn, property, match_value, target_node_type
                ));
                return Ok(Some(qn));
            }
        }

        log_warn(project_id, "FIND_TARGET", &format!(
            "No target found for {}='{}' on type '{}' in graph '{}'",
            property, match_value, target_node_type, graph_name
        ));
        Ok(None)
    }

    /// Create an edge between two nodes
    ///
    /// For Feature target nodes, uses 'code' property for matching.
    /// For all other nodes, uses 'qualified_name' property.
    fn create_edge(
        &self,
        graph_name: &str,
        source_qn: &str,
        target_qn: &str,
        edge_type: &str,
        target_node_type: &str,
    ) -> Result<(), AppError> {
        // Note: tenant_id not needed - graph-per-tenant isolation via graph_name
        //
        // Feature nodes use 'code' as their identifier, all others use 'qualified_name'
        let target_match = if target_node_type == "Feature" {
            format!("(target:Feature {{code: '{}'}})", escape_cypher_string(target_qn))
        } else {
            format!("(target {{qualified_name: '{}'}})", escape_cypher_string(target_qn))
        };

        let query = format!(
            r#"MATCH (source {{qualified_name: '{}'}})
            MATCH {}
            MERGE (source)-[r:{}]->(target)
            RETURN count(r) as cnt"#,
            escape_cypher_string(source_qn),
            target_match,
            edge_type
        );

        self.falkordb_client
            .query(graph_name, &query)
            .map_err(|e| AppError::DatabaseError(format!("Failed to create edge: {}", e)))?;

        Ok(())
    }

    /// Find target nodes using CONTAINS/LIKE matching (for partial matches)
    ///
    /// Useful when the extracted value is a partial name and you need
    /// fuzzy matching against target nodes.
    #[allow(dead_code)]
    fn find_target_node_contains(
        &self,
        project_id: &str,
        value: &str,
        target_node_type: &str,
        property: &str,
    ) -> Result<Vec<String>, AppError> {
        let graph_name = get_graph_name(project_id);

        // Note: tenant_id not needed - graph-per-tenant isolation via graph_name
        let query = format!(
            r#"MATCH (n:{})
            WHERE n.{} CONTAINS '{}'
            RETURN n.qualified_name as qn
            LIMIT 10"#,
            target_node_type,
            property,
            escape_cypher_string(value)
        );

        let result = self.falkordb_client
            .query_with_stats(&graph_name, &query)
            .map_err(|e| AppError::DatabaseError(format!("Failed to find target nodes: {}", e)))?;

        let mut qualified_names = Vec::new();
        for row in result.data.iter().skip(1) {
            if !row.is_empty() {
                let qn = row[0].clone();
                if !qn.is_empty() && qn != "null" {
                    qualified_names.push(qn);
                }
            }
        }

        Ok(qualified_names)
    }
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
    use crate::models::dynamic_node_type::OutputFieldType;

    // =========================================================================
    // Basic Utility Tests
    // =========================================================================

    #[test]
    fn test_escape_cypher_string() {
        assert_eq!(escape_cypher_string("test"), "test");
        assert_eq!(escape_cypher_string("it's"), "it\\'s");
        assert_eq!(escape_cypher_string("line\nbreak"), "line\\nbreak");
        assert_eq!(escape_cypher_string("path\\to\\file"), "path\\\\to\\\\file");
    }

    #[test]
    fn test_custom_enrichment_input() {
        let input = CustomEnrichmentInput {
            qualified_name: "com.example.UserService".to_string(),
            entity_type: EnrichmentEntityType::Class,
            name: "UserService".to_string(),
            file_path: "src/main/java/com/example/UserService.java".to_string(),
            language: "java".to_string(),
            source_code: "public class UserService { }".to_string(),
            context: Some("Service for user management".to_string()),
            markers: vec!["@Service".to_string()],
            extends: None,
            implements: vec!["UserServiceInterface".to_string()],
            start_line: Some(1),
            end_line: Some(10),
            node_type_override: None,
        };

        assert_eq!(input.name, "UserService");
        assert_eq!(input.entity_type, EnrichmentEntityType::Class);
        assert_eq!(input.markers.len(), 1);
        assert_eq!(input.start_line, Some(1));
        assert_eq!(input.end_line, Some(10));
    }

    #[test]
    fn test_custom_enrichment_result_serialization() {
        let result = CustomEnrichmentResult {
            qualified_name: "test.Class".to_string(),
            entity_type: "Class".to_string(),
            node_classifications: vec!["Service".to_string()],
            classification_confidence: Some(0.95),
            classification_method: Some("rule".to_string()),
            template_id: "template_1".to_string(),
            template_version: "1.0.0".to_string(),
            enrichment_data: serde_json::json!({
                "business_purpose": "Test purpose",
                "layer": "Service"
            }),
            enrichment_text: "business_purpose: Test purpose | layer: Service".to_string(),
            validation_passed: true,
            validation_errors: vec![],
            edges_created: vec![],
            processing_time_ms: 100,
        };

        let json = serde_json::to_string(&result).unwrap();
        assert!(json.contains("business_purpose"));
        assert!(json.contains("Test purpose"));
        assert!(json.contains("node_classifications"));
        assert!(json.contains("Service"));
    }

    // =========================================================================
    // P9-032: CreatedEdge Tests
    // =========================================================================

    #[test]
    fn test_created_edge_serialization() {
        let edge = CreatedEdge {
            edge_type: "RENDERS".to_string(),
            target_qualified_name: "views/home.jsp::View".to_string(),
            target_node_type: "View".to_string(),
            source_field: "view_references".to_string(),
        };

        let json = serde_json::to_string(&edge).unwrap();
        assert!(json.contains("RENDERS"));
        assert!(json.contains("View"));
        assert!(json.contains("view_references"));
    }

    #[test]
    fn test_enrichment_result_with_edges() {
        let result = CustomEnrichmentResult {
            qualified_name: "com.example.HomeController".to_string(),
            entity_type: "Class".to_string(),
            node_classifications: vec!["Controller".to_string()],
            classification_confidence: Some(0.90),
            classification_method: Some("rule".to_string()),
            template_id: "controller_template".to_string(),
            template_version: "1.0".to_string(),
            enrichment_data: serde_json::json!({
                "description": "Home page controller",
                "view_references": ["home", "dashboard"]
            }),
            enrichment_text: "Home page controller".to_string(),
            validation_passed: true,
            validation_errors: vec![],
            edges_created: vec![
                CreatedEdge {
                    edge_type: "RENDERS".to_string(),
                    target_qualified_name: "views/home.jsp::View".to_string(),
                    target_node_type: "View".to_string(),
                    source_field: "view_references".to_string(),
                },
                CreatedEdge {
                    edge_type: "RENDERS".to_string(),
                    target_qualified_name: "views/dashboard.jsp::View".to_string(),
                    target_node_type: "View".to_string(),
                    source_field: "view_references".to_string(),
                },
            ],
            processing_time_ms: 150,
        };

        assert_eq!(result.edges_created.len(), 2);
        assert_eq!(result.edges_created[0].edge_type, "RENDERS");
        assert_eq!(result.edges_created[1].target_qualified_name, "views/dashboard.jsp::View");
        assert_eq!(result.node_classifications, vec!["Controller".to_string()]);
    }

    // =========================================================================
    // P9-032: get_field_values Tests
    // =========================================================================

    #[test]
    fn test_get_field_values_string_array() {
        // Simulate getting field values from enrichment data
        let data = serde_json::json!({
            "view_references": ["home", "dashboard", "settings"]
        });

        let values = get_field_values_test(&data, "view_references");
        assert_eq!(values.len(), 3);
        assert_eq!(values[0], "home");
        assert_eq!(values[1], "dashboard");
        assert_eq!(values[2], "settings");
    }

    #[test]
    fn test_get_field_values_single_string() {
        let data = serde_json::json!({
            "view_reference": "single_view"
        });

        let values = get_field_values_test(&data, "view_reference");
        assert_eq!(values.len(), 1);
        assert_eq!(values[0], "single_view");
    }

    #[test]
    fn test_get_field_values_missing_field() {
        let data = serde_json::json!({
            "other_field": "value"
        });

        let values = get_field_values_test(&data, "view_references");
        assert!(values.is_empty());
    }

    #[test]
    fn test_get_field_values_empty_array() {
        let data = serde_json::json!({
            "view_references": []
        });

        let values = get_field_values_test(&data, "view_references");
        assert!(values.is_empty());
    }

    #[test]
    fn test_get_field_values_mixed_types_in_array() {
        // Only string values should be extracted
        let data = serde_json::json!({
            "mixed": ["string_value", 123, true, "another_string"]
        });

        let values = get_field_values_test(&data, "mixed");
        assert_eq!(values.len(), 2);
        assert_eq!(values[0], "string_value");
        assert_eq!(values[1], "another_string");
    }

    // Helper function to test get_field_values logic
    fn get_field_values_test(data: &Value, field_name: &str) -> Vec<String> {
        data.get(field_name)
            .map(|v| {
                if let Some(arr) = v.as_array() {
                    arr.iter()
                        .filter_map(|item| item.as_str().map(String::from))
                        .collect()
                } else if let Some(s) = v.as_str() {
                    vec![s.to_string()]
                } else {
                    vec![]
                }
            })
            .unwrap_or_default()
    }

    // =========================================================================
    // P9-032: EdgeRule Tests
    // =========================================================================

    #[test]
    fn test_edge_rule_creation() {
        let rule = EdgeRule {
            field: "view_references".to_string(),
            edge_type: "RENDERS".to_string(),
            target_node_type: "View".to_string(),
            match_strategy: MatchStrategy::SimpleName,
            regex_pattern: None,
            target_property: None,
        };

        assert_eq!(rule.field, "view_references");
        assert_eq!(rule.edge_type, "RENDERS");
        assert_eq!(rule.match_strategy, MatchStrategy::SimpleName);
    }

    #[test]
    fn test_edge_rule_with_regex() {
        let rule = EdgeRule {
            field: "java_imports".to_string(),
            edge_type: "IMPORTS".to_string(),
            target_node_type: "Class".to_string(),
            match_strategy: MatchStrategy::Regex,
            regex_pattern: Some(r"import\s+(.+);".to_string()),
            target_property: Some("qualified_name".to_string()),
        };

        assert_eq!(rule.match_strategy, MatchStrategy::Regex);
        assert!(rule.regex_pattern.is_some());
    }

    #[test]
    fn test_edge_rule_serialization() {
        let rule = EdgeRule {
            field: "dependencies".to_string(),
            edge_type: "DEPENDS_ON".to_string(),
            target_node_type: "Class".to_string(),
            match_strategy: MatchStrategy::QualifiedName,
            regex_pattern: None,
            target_property: None,
        };

        let json = serde_json::to_string(&rule).unwrap();
        assert!(json.contains("dependencies"));
        assert!(json.contains("DEPENDS_ON"));
        assert!(json.contains("qualified_name"));
    }

    #[test]
    fn test_edge_rule_deserialization() {
        let json = r#"{
            "field": "view_references",
            "edge_type": "RENDERS",
            "target_node_type": "View",
            "match_strategy": "simple_name"
        }"#;

        let rule: EdgeRule = serde_json::from_str(json).unwrap();
        assert_eq!(rule.field, "view_references");
        assert_eq!(rule.edge_type, "RENDERS");
        assert_eq!(rule.match_strategy, MatchStrategy::SimpleName);
    }

    // =========================================================================
    // P9-032: MatchStrategy Tests
    // =========================================================================

    #[test]
    fn test_match_strategy_qualified_name() {
        let strategy = MatchStrategy::QualifiedName;
        assert_eq!(format!("{}", strategy), "qualified_name");
    }

    #[test]
    fn test_match_strategy_simple_name() {
        let strategy = MatchStrategy::SimpleName;
        assert_eq!(format!("{}", strategy), "simple_name");
    }

    #[test]
    fn test_match_strategy_file_path() {
        let strategy = MatchStrategy::FilePath;
        assert_eq!(format!("{}", strategy), "file_path");
    }

    #[test]
    fn test_match_strategy_regex() {
        let strategy = MatchStrategy::Regex;
        assert_eq!(format!("{}", strategy), "regex");
    }

    #[test]
    fn test_match_strategy_serialization() {
        let strategies = vec![
            MatchStrategy::QualifiedName,
            MatchStrategy::SimpleName,
            MatchStrategy::FilePath,
            MatchStrategy::Regex,
        ];

        for strategy in strategies {
            let json = serde_json::to_string(&strategy).unwrap();
            let deserialized: MatchStrategy = serde_json::from_str(&json).unwrap();
            assert_eq!(strategy, deserialized);
        }
    }

    // =========================================================================
    // P9-032: Regex Matching Tests
    // =========================================================================

    #[test]
    fn test_regex_extract_java_import() {
        let pattern = r"import\s+(.+);";
        let value = "import com.example.UserService;";

        let re = Regex::new(pattern).unwrap();
        let captured = re
            .captures(value)
            .and_then(|caps| caps.get(1))
            .map(|m| m.as_str().to_string())
            .unwrap();

        assert_eq!(captured, "com.example.UserService");
    }

    #[test]
    fn test_regex_extract_view_name_from_return() {
        // Extract view name from Spring MVC return statement
        let pattern = r#"return\s+"([^"]+)""#;
        let value = r#"return "home""#;

        let re = Regex::new(pattern).unwrap();
        let captured = re
            .captures(value)
            .and_then(|caps| caps.get(1))
            .map(|m| m.as_str().to_string())
            .unwrap();

        assert_eq!(captured, "home");
    }

    #[test]
    fn test_regex_no_match_returns_original() {
        let pattern = r"import\s+(.+);";
        let value = "not an import statement";

        let re = Regex::new(pattern).unwrap();
        let result = re
            .captures(value)
            .and_then(|caps| caps.get(1).or(caps.get(0)))
            .map(|m| m.as_str().to_string())
            .unwrap_or_else(|| value.to_string());

        assert_eq!(result, value);
    }

    // =========================================================================
    // P9-032: Controller → View Relationship Use Case Tests
    // =========================================================================

    #[test]
    fn test_controller_view_enrichment_scenario() {
        // Simulates the enrichment data extracted from a Java Controller
        let enrichment_data = serde_json::json!({
            "description": "Handles user authentication",
            "business_purpose": "Login and authentication management",
            "layer": "Presentation",
            "view_references": ["login", "register", "forgot-password"],
            "api_calls": []
        });

        // Edge rules for Controller template
        let edge_rules = vec![
            EdgeRule {
                field: "view_references".to_string(),
                edge_type: "RENDERS".to_string(),
                target_node_type: "View".to_string(),
                match_strategy: MatchStrategy::SimpleName,
                regex_pattern: None,
                target_property: None,
            },
        ];

        // Extract view references
        let views = get_field_values_test(&enrichment_data, "view_references");
        assert_eq!(views.len(), 3);
        assert!(views.contains(&"login".to_string()));
        assert!(views.contains(&"register".to_string()));
        assert!(views.contains(&"forgot-password".to_string()));

        // Verify edge rule configuration
        assert_eq!(edge_rules[0].edge_type, "RENDERS");
        assert_eq!(edge_rules[0].target_node_type, "View");
    }

    #[test]
    fn test_service_class_enrichment_scenario() {
        // Simulates the enrichment data extracted from a Service class
        let enrichment_data = serde_json::json!({
            "description": "User management service",
            "business_purpose": "CRUD operations for users",
            "layer": "Business",
            "dependencies": [
                "com.example.UserRepository",
                "com.example.EmailService"
            ],
            "api_endpoints": []
        });

        // Edge rules for Service template
        let edge_rules = vec![
            EdgeRule {
                field: "dependencies".to_string(),
                edge_type: "DEPENDS_ON".to_string(),
                target_node_type: "Class".to_string(),
                match_strategy: MatchStrategy::QualifiedName,
                regex_pattern: None,
                target_property: None,
            },
        ];

        // Extract dependencies
        let deps = get_field_values_test(&enrichment_data, "dependencies");
        assert_eq!(deps.len(), 2);
        assert_eq!(deps[0], "com.example.UserRepository");
        assert_eq!(deps[1], "com.example.EmailService");

        // Verify edge rule configuration
        assert_eq!(edge_rules[0].edge_type, "DEPENDS_ON");
        assert_eq!(edge_rules[0].match_strategy, MatchStrategy::QualifiedName);
    }

    #[test]
    fn test_repository_enrichment_with_entity_reference() {
        // Simulates the enrichment data for a Repository class
        let enrichment_data = serde_json::json!({
            "description": "Data access for User entity",
            "business_purpose": "Persistence operations",
            "layer": "DataAccess",
            "entity_class": "com.example.entity.User",
            "custom_queries": [
                "findByEmail",
                "findByActiveStatus"
            ]
        });

        // Edge rules for Repository template
        let edge_rules = vec![
            EdgeRule {
                field: "entity_class".to_string(),
                edge_type: "MANAGES".to_string(),
                target_node_type: "Class".to_string(),
                match_strategy: MatchStrategy::QualifiedName,
                regex_pattern: None,
                target_property: None,
            },
        ];

        // Single entity reference
        let entity = get_field_values_test(&enrichment_data, "entity_class");
        assert_eq!(entity.len(), 1);
        assert_eq!(entity[0], "com.example.entity.User");

        // Verify edge rule
        assert_eq!(edge_rules[0].edge_type, "MANAGES");
    }

    // =========================================================================
    // P9-032: Multiple Edge Rules Tests
    // =========================================================================

    #[test]
    fn test_multiple_edge_rules_scenario() {
        // A controller might have multiple types of relationships
        let enrichment_data = serde_json::json!({
            "description": "API Controller",
            "view_references": ["users/list", "users/detail"],
            "service_dependencies": ["UserService", "AuditService"],
            "api_endpoints": ["/api/users", "/api/users/{id}"]
        });

        let edge_rules = vec![
            EdgeRule {
                field: "view_references".to_string(),
                edge_type: "RENDERS".to_string(),
                target_node_type: "View".to_string(),
                match_strategy: MatchStrategy::SimpleName,
                regex_pattern: None,
                target_property: None,
            },
            EdgeRule {
                field: "service_dependencies".to_string(),
                edge_type: "USES".to_string(),
                target_node_type: "Class".to_string(),
                match_strategy: MatchStrategy::SimpleName,
                regex_pattern: None,
                target_property: None,
            },
        ];

        assert_eq!(edge_rules.len(), 2);

        // First rule for views
        let views = get_field_values_test(&enrichment_data, "view_references");
        assert_eq!(views.len(), 2);

        // Second rule for services
        let services = get_field_values_test(&enrichment_data, "service_dependencies");
        assert_eq!(services.len(), 2);
    }

    // =========================================================================
    // P9-032: OutputFieldDef Tests for Edge Creation
    // =========================================================================

    #[test]
    fn test_output_field_for_edge_creation() {
        use crate::models::dynamic_node_type::OutputFieldDef;

        let output_field = OutputFieldDef::string_array(
            "view_references",
            Some("JSP view names returned by controller methods"),
            false,
        );

        assert_eq!(output_field.name, "view_references");
        assert_eq!(output_field.field_type, OutputFieldType::StringArray);
        assert!(!output_field.required);
    }

    #[test]
    fn test_complete_template_for_controller() {
        // Simulate a complete controller enrichment template configuration
        use crate::models::dynamic_node_type::OutputFieldDef;

        let output_fields = vec![
            OutputFieldDef::string_array("view_references", Some("View names"), false),
            OutputFieldDef::string_array("service_dependencies", Some("Service class names"), false),
        ];

        let edge_rules = vec![
            EdgeRule {
                field: "view_references".to_string(),
                edge_type: "RENDERS".to_string(),
                target_node_type: "View".to_string(),
                match_strategy: MatchStrategy::SimpleName,
                regex_pattern: None,
                target_property: None,
            },
            EdgeRule {
                field: "service_dependencies".to_string(),
                edge_type: "USES".to_string(),
                target_node_type: "Class".to_string(),
                match_strategy: MatchStrategy::SimpleName,
                regex_pattern: None,
                target_property: None,
            },
        ];

        // Verify output fields match edge rules
        assert_eq!(output_fields.len(), edge_rules.len());
        assert_eq!(output_fields[0].name, edge_rules[0].field);
        assert_eq!(output_fields[1].name, edge_rules[1].field);
    }

    // =========================================================================
    // P9-032: Edge Deduplication Tests
    // =========================================================================

    #[test]
    fn test_duplicate_values_in_enrichment() {
        let enrichment_data = serde_json::json!({
            "view_references": ["home", "home", "dashboard", "home"]
        });

        let views = get_field_values_test(&enrichment_data, "view_references");
        // Note: Current implementation doesn't deduplicate - this tests current behavior
        // In production, edges are created with MERGE so duplicates are handled at DB level
        assert_eq!(views.len(), 4);
    }

    // =========================================================================
    // P9-032: File Path Match Strategy Tests
    // =========================================================================

    #[test]
    fn test_file_path_match_strategy() {
        let rule = EdgeRule {
            field: "template_files".to_string(),
            edge_type: "USES_TEMPLATE".to_string(),
            target_node_type: "File".to_string(),
            match_strategy: MatchStrategy::FilePath,
            regex_pattern: None,
            target_property: None,
        };

        assert_eq!(rule.match_strategy, MatchStrategy::FilePath);

        // Simulate enrichment data with file paths
        let enrichment_data = serde_json::json!({
            "template_files": [
                "src/main/resources/templates/header.html",
                "src/main/resources/templates/footer.html"
            ]
        });

        let files = get_field_values_test(&enrichment_data, "template_files");
        assert_eq!(files.len(), 2);
        assert!(files[0].contains("header.html"));
    }

    // =========================================================================
    // P9-032: Custom Target Property Tests
    // =========================================================================

    #[test]
    fn test_custom_target_property() {
        let rule = EdgeRule {
            field: "feature_codes".to_string(),
            edge_type: "IMPLEMENTS".to_string(),
            target_node_type: "Feature".to_string(),
            match_strategy: MatchStrategy::QualifiedName,
            regex_pattern: None,
            target_property: Some("code".to_string()), // Match by 'code' property instead of qualified_name
        };

        assert_eq!(rule.target_property, Some("code".to_string()));
    }
}
