//! Enrichment Plan Service
//!
//! Generates enrichment plans showing:
//! - Template assignment to entity types
//! - Rule matching and conflicts
//! - Cost estimation
//! - File tree with entity enrichment info

use std::collections::HashMap;
use chrono::Utc;
use sqlx::MySqlPool;

use crate::error::AppError;
use crate::db::falkordb::FalkorDBClient;
use crate::db::graph_schema::get_graph_name;
use crate::models::{
    enrichment_plan::*,
    enrichment_template::{EnrichmentTemplateResponse, ListTemplatesQuery, MatchCondition},
    enrichment_rule::{RuleType, ListRulesQuery},
};
use crate::services::{EnrichmentTemplateService, EnrichmentRuleService, DynamicNodeTypeService};

// Local escape function for Cypher queries
fn escape_cypher_string(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('\'', "\\'")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
        .replace('\t', "\\t")
}

/// Enrichment Plan Service
#[derive(Clone)]
pub struct EnrichmentPlanService {
    db_pool: MySqlPool,
    template_service: EnrichmentTemplateService,
    rule_service: EnrichmentRuleService,
    dynamic_node_type_service: DynamicNodeTypeService,
    falkordb_client: FalkorDBClient,
}

impl EnrichmentPlanService {
    /// Create a new EnrichmentPlanService
    pub fn new(db_pool: MySqlPool) -> Self {
        let template_service = EnrichmentTemplateService::new(db_pool.clone());
        let rule_service = EnrichmentRuleService::new(db_pool.clone());
        let dynamic_node_type_service = DynamicNodeTypeService::new(db_pool.clone());

        // Initialize FalkorDB client - will need to get URL from config
        let falkordb_url = std::env::var("FALKORDB_URL")
            .unwrap_or_else(|_| "redis://localhost:6379".to_string());
        let falkordb_client = FalkorDBClient::new(&falkordb_url)
            .expect("Failed to connect to FalkorDB");

        Self {
            db_pool,
            template_service,
            rule_service,
            dynamic_node_type_service,
            falkordb_client,
        }
    }

    /// Generate enrichment plan for a project
    pub async fn generate_enrichment_plan(&self, project_id: &str) -> Result<EnrichmentPlan, AppError> {
        // Fetch project info from database
        let project: Option<ProjectInfo> = sqlx::query_as(
            "SELECT id, name, status FROM projects WHERE id = ?"
        )
        .bind(project_id)
        .fetch_optional(&self.db_pool)
        .await
        .map_err(|e| AppError::InternalError(format!("Database error: {}", e)))?;

        let project = project.ok_or_else(|| AppError::NotFound(format!("Project not found: {}", project_id)))?;

        // Only allow enrichment plans for indexed projects
        if project.status != "indexed" {
            return Err(AppError::BadRequest(format!(
                "Project must be indexed before enrichment planning. Current status: {}",
                project.status
            )));
        }

        // Get all templates for this project (including system templates)
        let templates = self.template_service
            .list_templates(project_id, ListTemplatesQuery {
                entity_type: None,
                is_active: None,
                include_system: true,
            })
            .await
            .map_err(|e| AppError::InternalError(format!("Failed to fetch templates: {}", e)))?;

        // Group templates by entity type
        let mut templates_by_type: HashMap<String, Vec<EnrichmentTemplateResponse>> = HashMap::new();
        for template in templates {
            // Create template response from EnrichmentTemplateInfo
            // P9-031: Now includes priority, match_condition (derived from has_conditions), description
            // P9-040: Now includes node_classifications
            let template_response = EnrichmentTemplateResponse {
                id: template.id.clone(),
                project_id: project_id.to_string(),
                entity_type: template.entity_type.clone(),
                entity_types: None, // Will be fetched if needed
                template_name: template.template_name.clone(),
                template_version: template.template_version.clone(),
                system_prompt: None,
                prompt_template: "".to_string(),
                required_fields: vec![],
                system_required_fields: None, // Will be fetched if needed
                custom_fields: None,
                validation_rules: None,
                output_fields: None,
                edge_rules: None,
                is_active: template.is_active,
                is_system: template.is_system,
                priority: template.priority, // P9-031
                match_condition: None, // Will be fetched if needed for detailed matching
                description: template.description.clone(), // P9-031
                node_classifications: template.node_classifications.clone(), // P9-040
                override_existing: template.override_existing, // Whether to override already enriched nodes
                created_at: template.created_at.clone(),
                updated_at: template.created_at.clone(),
            };
            templates_by_type
                .entry(template.entity_type.clone())
                .or_insert_with(Vec::new)
                .push(template_response);
        }

        // Get all rules
        let rules = self.rule_service
            .list_rules(project_id, ListRulesQuery::default())
            .await
            .map_err(|e| AppError::InternalError(format!("Failed to fetch rules: {}", e)))?;

        // Get entity counts from FalkorDB
        let entity_counts = self.get_entity_counts(project_id).await?;

        // Build entity type configs
        let mut entity_types = Vec::new();
        let mut total_entities = 0;
        let mut total_cost = 0.0;
        let mut total_tokens = 0;

        // Get dynamic node types
        let dynamic_types = self.dynamic_node_type_service
            .get_active(project_id)
            .await
            .map_err(|e| AppError::InternalError(format!("Failed to fetch dynamic node types: {}", e)))?;

        // Collect all entity types
        let mut all_types = vec![
            "Class".to_string(),
            "Method".to_string(),
            "Module".to_string()
        ];

        // Add dynamic node types
        for dt in &dynamic_types {
            if !all_types.contains(&dt.rule_name) {
                all_types.push(dt.rule_name.clone());
            }
        }

        for entity_type in &all_types {
            let templates: Vec<EnrichmentTemplateResponse> = templates_by_type.remove(entity_type).unwrap_or_default();
            let entity_count = entity_counts.get(entity_type).copied().unwrap_or(0);
            total_entities += entity_count;

            // P9-031: Get all active templates ordered by priority
            let mut active_templates: Vec<TemplateInfo> = templates
                .iter()
                .filter(|t| t.is_active)
                .map(|t| self.template_to_info(t))
                .collect();

            // Sort by priority (higher number = higher priority, consistent with rules)
            active_templates.sort_by(|a, b| b.priority.cmp(&a.priority));

            // Keep first active template for backward compatibility
            let active_template = active_templates.first().cloned();

            // Find rules that match this entity type
            let matched_rules: Vec<RuleMatch> = rules
                .iter()
                .filter(|rule| {
                    match rule.rule_type {
                        RuleType::NodeType => rule.node_type.as_ref().map_or(false, |nt| nt == entity_type),
                        RuleType::Combined => rule.node_type.as_ref().map_or(false, |nt| nt == entity_type),
                        RuleType::Path => false,
                    }
                })
                .map(|rule| RuleMatch {
                    id: rule.id.clone(),
                    priority: rule.priority,
                    path_pattern: rule.path_pattern.clone(),
                    node_type: rule.node_type.clone(),
                    template_id: rule.template_id.clone(),
                    template_name: None, // Will be filled in
                    is_active: rule.is_active,
                    matches: true, // For node type rules, they always match
                    is_selected: false, // Will be determined
                })
                .collect();

            // Determine which rule is selected (highest priority active rule)
            let mut selected_rule: Option<&RuleMatch> = None;
            for rule in &matched_rules {
                if rule.is_active {
                    if selected_rule.is_none() || rule.priority < selected_rule.unwrap().priority {
                        selected_rule = Some(rule);
                    }
                }
            }

            // Count conflicts (multiple active rules)
            let rule_conflicts = matched_rules
                .iter()
                .filter(|r| r.is_active && r.id != selected_rule.map_or("".to_string(), |r| r.id.clone()))
                .count() as u32;

            // Calculate entities with template (simplified: all have template if one is active)
            let entities_with_template = if active_template.is_some() || selected_rule.is_some() {
                entity_count
            } else {
                0
            };

            // Estimate costs (simplified calculation)
            let estimated_cost = (entities_with_template as f64) * 0.02; // $0.02 per entity
            let estimated_tokens = entities_with_template * 500; // 500 tokens per entity
            let _estimated_time = (entities_with_template as f64 * 0.1) as u32; // 6 seconds per entity

            total_cost += estimated_cost;
            total_tokens += estimated_tokens;

            // Custom templates (non-system templates)
            let custom_templates: Vec<TemplateInfo> = templates
                .iter()
                .filter(|t| !t.is_system)
                .map(|t| self.template_to_info(t))
                .collect();

            entity_types.push(EntityTypeConfig {
                entity_type: entity_type.to_string(),
                entities_count: entity_count,
                entities_with_template,
                entities_skipped: entity_count - entities_with_template,
                estimated_cost,
                estimated_tokens: estimated_tokens as u64,
                active_template,
                active_templates, // P9-031: All active templates ordered by priority
                matched_rules,
                rule_conflicts,
                custom_templates,
            });
        }

        // Build file tree
        let file_tree = self.build_file_tree(project_id).await?;

        Ok(EnrichmentPlan {
            project_id: project_id.to_string(),
            project_name: project.name,
            entity_types,
            file_tree,
            total_entities,
            total_cost,
            estimated_time_minutes: (total_cost * 0.1) as u32, // Simplified
            estimated_tokens: total_tokens as u64,
            enrichment_enabled: true,
            created_at: Utc::now(),
        })
    }

    /// Get entity counts from FalkorDB
    async fn get_entity_counts(&self, project_id: &str) -> Result<HashMap<String, u32>, AppError> {
        let graph_name = get_graph_name(project_id);
        let mut counts = HashMap::new();
        // Note: tenant_id filter removed - graph-per-tenant isolation via graph_name
        // Schema V2: Using DefinitionNode with definition_type property

        // Query Classes
        let class_query = "MATCH (c:DefinitionNode {definition_type: 'Class'}) RETURN count(c) as count";
        if let Ok(result) = self.falkordb_client.query_with_stats(&graph_name, class_query) {
            if let Some(count_str) = result.data.get(1).and_then(|row| row.first()) {
                if let Ok(count) = count_str.parse::<u32>() {
                    counts.insert("Class".to_string(), count);
                }
            }
        }

        // Query Methods
        let method_query = "MATCH (m:DefinitionNode {definition_type: 'Method'}) RETURN count(m) as count";
        if let Ok(result) = self.falkordb_client.query_with_stats(&graph_name, method_query) {
            if let Some(count_str) = result.data.get(1).and_then(|row| row.first()) {
                if let Ok(count) = count_str.parse::<u32>() {
                    counts.insert("Method".to_string(), count);
                }
            }
        }

        // Query Modules
        let module_query = "MATCH (m:DefinitionNode {definition_type: 'Module'}) RETURN count(m) as count";
        if let Ok(result) = self.falkordb_client.query_with_stats(&graph_name, module_query) {
            if let Some(count_str) = result.data.get(1).and_then(|row| row.first()) {
                if let Ok(count) = count_str.parse::<u32>() {
                    counts.insert("Module".to_string(), count);
                }
            }
        }

        Ok(counts)
    }

    /// Build file tree with entity information
    async fn build_file_tree(&self, project_id: &str) -> Result<FileTreeNode, AppError> {
        let graph_name = get_graph_name(project_id);

        // Get project storage path
        let storage_path = std::env::var("STORAGE_PATH")
            .unwrap_or_else(|_| "/var/graphcode/storage".to_string());
        let project_path = std::path::Path::new(&storage_path).join(project_id);

        // Build file tree from storage
        let root_node = self.scan_directory(&project_path, "")
            .map_err(|e| AppError::InternalError(format!("Failed to scan project directory: {}", e)))?;

        // Query entities for each file and attach them
        self.attach_entities_to_tree(&graph_name, root_node, project_id)
    }

    /// Scan directory and build file tree structure
    fn scan_directory(&self, dir_path: &std::path::Path, relative_path: &str) -> Result<FileTreeNode, std::io::Error> {
        let name = if relative_path.is_empty() {
            dir_path.file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("root")
                .to_string()
        } else {
            std::path::Path::new(relative_path)
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or(relative_path)
                .to_string()
        };

        let path = if relative_path.is_empty() {
            "/".to_string()
        } else {
            format!("/{}", relative_path)
        };

        let metadata = std::fs::metadata(dir_path);
        let is_dir = metadata.as_ref().map(|m| m.is_dir()).unwrap_or(false);

        if is_dir {
            let mut children = Vec::new();
            if let Ok(entries) = std::fs::read_dir(dir_path) {
                for entry in entries.flatten() {
                    let child_path = entry.path();
                    let child_relative = if relative_path.is_empty() {
                        child_path.file_name()
                            .and_then(|n| n.to_str())
                            .unwrap_or("")
                            .to_string()
                    } else {
                        format!("{}/{}", relative_path,
                            child_path.file_name()
                                .and_then(|n| n.to_str())
                                .unwrap_or(""))
                    };

                    // Skip hidden files and directories
                    if let Some(name) = child_path.file_name() {
                        if name.to_str().map_or(false, |s| s.starts_with('.')) {
                            continue;
                        }
                    }

                    match self.scan_directory(&child_path, &child_relative) {
                        Ok(node) => children.push(node),
                        Err(_) => {
                            // Skip files/directories that can't be accessed
                            continue;
                        }
                    }
                }
            }

            // Sort children: folders first, then files
            children.sort_by(|a, b| {
                match (a.node_type.as_str(), b.node_type.as_str()) {
                    ("folder", "folder") => a.name.cmp(&b.name),
                    ("folder", "file") => std::cmp::Ordering::Less,
                    ("file", "folder") => std::cmp::Ordering::Greater,
                    ("file", "file") => a.name.cmp(&b.name),
                    _ => a.name.cmp(&b.name),
                }
            });

            Ok(FileTreeNode {
                name,
                path,
                node_type: "folder".to_string(),
                language: None,
                size_bytes: None,
                entities: None,
                children: Some(children),
            })
        } else {
            // File node
            let language = self.detect_language(dir_path);
            let size_bytes = metadata.ok().map(|m| m.len());

            Ok(FileTreeNode {
                name,
                path,
                node_type: "file".to_string(),
                language,
                size_bytes,
                entities: None, // Will be filled by attach_entities_to_tree
                children: None,
            })
        }
    }

    /// Convert EnrichmentTemplateResponse to TemplateInfo
    fn template_to_info(&self, t: &EnrichmentTemplateResponse) -> TemplateInfo {
        let has_conditions = t.match_condition.is_some();
        let condition_summary = t.match_condition.as_ref().map(|c| self.condition_to_summary(c));

        TemplateInfo {
            id: t.id.clone(),
            template_name: t.template_name.clone(),
            template_version: t.template_version.clone(),
            is_active: t.is_active,
            is_system: t.is_system,
            field_count: t.required_fields.len() as u32,
            custom_field_count: t.custom_fields.as_ref().map_or(0, |f| f.len() as u32),
            custom_fields: t.custom_fields.as_ref().map(|f|
                f.iter().map(|fd| fd.field_name.clone()).collect()
            ),
            description: t.description.clone(),
            priority: t.priority,
            has_conditions,
            condition_summary,
        }
    }

    /// Generate human-readable summary of match conditions
    fn condition_to_summary(&self, condition: &MatchCondition) -> String {
        let mut parts = Vec::new();

        if let Some(ref pattern) = condition.name_pattern {
            parts.push(format!("name: {}", pattern));
        }
        if let Some(ref pattern) = condition.path_pattern {
            parts.push(format!("path: {}", pattern));
        }
        if let Some(ref classifications) = condition.node_classifications {
            parts.push(format!("classifications: {}", classifications.join(", ")));
        }
        if let Some(ref class) = condition.extends_class {
            parts.push(format!("extends {}", class));
        }
        if let Some(ref interface) = condition.implements_interface {
            parts.push(format!("implements {}", interface));
        }

        if parts.is_empty() {
            "matches all".to_string()
        } else {
            parts.join(", ")
        }
    }

    /// Detect programming language from file extension
    fn detect_language(&self, file_path: &std::path::Path) -> Option<String> {
        file_path.extension()
            .and_then(|ext| ext.to_str())
            .map(|ext| match ext.to_lowercase().as_str() {
                "py" => "python",
                "js" => "javascript",
                "ts" => "typescript",
                "java" => "java",
                "rs" => "rust",
                "go" => "go",
                "cpp" | "cc" | "cxx" => "cpp",
                "c" => "c",
                "cs" => "csharp",
                "rb" => "ruby",
                "php" => "php",
                "swift" => "swift",
                "kt" => "kotlin",
                _ => "",
            })
            .filter(|s| !s.is_empty())
            .map(|s| s.to_string())
    }

    /// Attach entities from FalkorDB to file tree
    fn attach_entities_to_tree(&self, graph_name: &str, mut node: FileTreeNode, project_id: &str) -> Result<FileTreeNode, AppError> {
        if node.node_type == "file" {
            // Query entities for this file
            // Note: tenant_id filter removed - graph-per-tenant isolation via graph_name
            // Schema V2: Using DefinitionNode with definition_type property
            let file_path = node.path.trim_start_matches('/');
            let entities_query = format!(
                r#"
                MATCH (e:DefinitionNode)
                WHERE e.file_path = '{}'
                RETURN e.name as name, e.definition_type as type, e.qualified_name as qn,
                       e.line_number as line, e.custom_enriched as enriched
                ORDER BY e.line_number
                "#,
                escape_cypher_string(file_path)
            );

            let mut entities = Vec::new();
            if let Ok(result) = self.falkordb_client.query_with_stats(graph_name, &entities_query) {
                for row in result.data.iter().skip(1) { // Skip header
                    if row.len() >= 5 {
                        // Query columns: name (0), type (1), qualified_name (2), line_number (3), custom_enriched (4)
                        let has_template = row.get(4)
                            .map(|s| !s.is_empty() && s != "null" && s != "false" && s != "0")
                            .unwrap_or(false);

                        entities.push(EntityInfo {
                            name: row.get(0).cloned().unwrap_or_default(),
                            entity_type: row.get(1).cloned().unwrap_or_default(),
                            qualified_name: row.get(2).cloned().unwrap_or_default(),
                            has_template,
                            template_name: None, // Will need to query template info
                            template_id: None,
                            matched_templates: None, // P9-031: Will be populated during enrichment execution
                            estimated_cost: None,
                            line_number: row.get(3).and_then(|s| s.parse().ok()),
                            // P9-031: Entity metadata for template matching
                            markers: None, // TODO: Query from graph if available
                            extends_class: None,
                            implements_interfaces: None,
                        });
                    }
                }
            }

            node.entities = Some(entities);
        }

        // Process children recursively
        if let Some(children) = &mut node.children {
            for child in children.iter_mut() {
                *child = self.attach_entities_to_tree(graph_name, child.clone(), project_id)?;
            }
        }

        Ok(node)
    }
}

/// Project info for enrichment plan
#[derive(Debug, Clone)]
struct ProjectInfo {
    #[allow(dead_code)] // Used by sqlx FromRow
    pub id: String,
    pub name: String,
    pub status: String,
}

// Implement FromRow for sqlx
impl sqlx::FromRow<'_, sqlx::mysql::MySqlRow> for ProjectInfo {
    fn from_row(row: &sqlx::mysql::MySqlRow) -> sqlx::Result<Self> {
        use sqlx::Row;
        Ok(ProjectInfo {
            id: row.try_get("id")?,
            name: row.try_get("name")?,
            status: row.try_get("status")?,
        })
    }
}

/// Generate human-readable summary of match conditions (standalone version for testing)
pub fn condition_to_summary_impl(condition: &MatchCondition) -> String {
    let mut parts = Vec::new();

    if let Some(ref pattern) = condition.name_pattern {
        parts.push(format!("name: {}", pattern));
    }
    if let Some(ref pattern) = condition.path_pattern {
        parts.push(format!("path: {}", pattern));
    }
    if let Some(ref classifications) = condition.node_classifications {
        parts.push(format!("classifications: {}", classifications.join(", ")));
    }
    if let Some(ref class) = condition.extends_class {
        parts.push(format!("extends {}", class));
    }
    if let Some(ref interface) = condition.implements_interface {
        parts.push(format!("implements {}", interface));
    }

    if parts.is_empty() {
        "matches all".to_string()
    } else {
        parts.join(", ")
    }
}

/// Detect programming language from file extension (standalone version for testing)
pub fn detect_language_impl(extension: &str) -> Option<String> {
    match extension.to_lowercase().as_str() {
        "py" => Some("python".to_string()),
        "js" => Some("javascript".to_string()),
        "ts" => Some("typescript".to_string()),
        "java" => Some("java".to_string()),
        "rs" => Some("rust".to_string()),
        "go" => Some("go".to_string()),
        "cpp" | "cc" | "cxx" => Some("cpp".to_string()),
        "c" => Some("c".to_string()),
        "cs" => Some("csharp".to_string()),
        "rb" => Some("ruby".to_string()),
        "php" => Some("php".to_string()),
        "swift" => Some("swift".to_string()),
        "kt" => Some("kotlin".to_string()),
        _ => None,
    }
}

/// Sort templates by priority (higher number = higher priority)
pub fn sort_templates_by_priority<T: Clone>(templates: &mut Vec<T>, get_priority: impl Fn(&T) -> i32) {
    templates.sort_by(|a, b| get_priority(b).cmp(&get_priority(a)));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_escape_cypher_string_basic() {
        assert_eq!(escape_cypher_string("hello"), "hello");
        assert_eq!(escape_cypher_string("hello world"), "hello world");
    }

    #[test]
    fn test_escape_cypher_string_quotes() {
        assert_eq!(escape_cypher_string("it's"), "it\\'s");
        assert_eq!(escape_cypher_string("say \"hello\""), "say \\\"hello\\\"");
    }

    #[test]
    fn test_escape_cypher_string_special_chars() {
        assert_eq!(escape_cypher_string("line1\nline2"), "line1\\nline2");
        assert_eq!(escape_cypher_string("col1\tcol2"), "col1\\tcol2");
        assert_eq!(escape_cypher_string("line1\r\nline2"), "line1\\r\\nline2");
    }

    #[test]
    fn test_escape_cypher_string_backslash() {
        assert_eq!(escape_cypher_string("path\\to\\file"), "path\\\\to\\\\file");
    }

    #[test]
    fn test_escape_cypher_string_complex() {
        assert_eq!(
            escape_cypher_string("it's a \"test\"\nwith\\path"),
            "it\\'s a \\\"test\\\"\\nwith\\\\path"
        );
    }

    #[test]
    fn test_condition_to_summary_name_pattern() {
        let condition = MatchCondition {
            name_pattern: Some(".*Controller$".to_string()),
            path_pattern: None,
            node_classifications: None,
            extends_class: None,
            implements_interface: None,
            node_properties: None,
        };
        assert_eq!(condition_to_summary_impl(&condition), "name: .*Controller$");
    }

    #[test]
    fn test_condition_to_summary_path_pattern() {
        let condition = MatchCondition {
            name_pattern: None,
            path_pattern: Some("**/controller/**".to_string()),
            node_classifications: None,
            extends_class: None,
            implements_interface: None,
            node_properties: None,
        };
        assert_eq!(condition_to_summary_impl(&condition), "path: **/controller/**");
    }

    #[test]
    fn test_condition_to_summary_classifications() {
        let condition = MatchCondition {
            name_pattern: None,
            path_pattern: None,
            node_classifications: Some(vec!["Controller".to_string(), "APIHandler".to_string()]),
            extends_class: None,
            implements_interface: None,
            node_properties: None,
        };
        assert_eq!(condition_to_summary_impl(&condition), "classifications: Controller, APIHandler");
    }

    #[test]
    fn test_condition_to_summary_extends() {
        let condition = MatchCondition {
            name_pattern: None,
            path_pattern: None,
            node_classifications: None,
            extends_class: Some("BaseController".to_string()),
            implements_interface: None,
            node_properties: None,
        };
        assert_eq!(condition_to_summary_impl(&condition), "extends BaseController");
    }

    #[test]
    fn test_condition_to_summary_implements() {
        let condition = MatchCondition {
            name_pattern: None,
            path_pattern: None,
            node_classifications: None,
            extends_class: None,
            implements_interface: Some("UserService".to_string()),
            node_properties: None,
        };
        assert_eq!(condition_to_summary_impl(&condition), "implements UserService");
    }

    #[test]
    fn test_condition_to_summary_multiple() {
        let condition = MatchCondition {
            name_pattern: Some(".*Controller$".to_string()),
            path_pattern: Some("**/api/**".to_string()),
            node_classifications: Some(vec!["Controller".to_string()]),
            extends_class: Some("BaseController".to_string()),
            implements_interface: None,
            node_properties: None,
        };
        assert_eq!(
            condition_to_summary_impl(&condition),
            "name: .*Controller$, path: **/api/**, classifications: Controller, extends BaseController"
        );
    }

    #[test]
    fn test_condition_to_summary_empty() {
        let condition = MatchCondition {
            name_pattern: None,
            path_pattern: None,
            node_classifications: None,
            extends_class: None,
            implements_interface: None,
            node_properties: None,
        };
        assert_eq!(condition_to_summary_impl(&condition), "matches all");
    }

    #[test]
    fn test_detect_language_python() {
        assert_eq!(detect_language_impl("py"), Some("python".to_string()));
        assert_eq!(detect_language_impl("PY"), Some("python".to_string()));
    }

    #[test]
    fn test_detect_language_javascript() {
        assert_eq!(detect_language_impl("js"), Some("javascript".to_string()));
        assert_eq!(detect_language_impl("JS"), Some("javascript".to_string()));
    }

    #[test]
    fn test_detect_language_typescript() {
        assert_eq!(detect_language_impl("ts"), Some("typescript".to_string()));
        assert_eq!(detect_language_impl("TS"), Some("typescript".to_string()));
    }

    #[test]
    fn test_detect_language_java() {
        assert_eq!(detect_language_impl("java"), Some("java".to_string()));
        assert_eq!(detect_language_impl("JAVA"), Some("java".to_string()));
    }

    #[test]
    fn test_detect_language_rust() {
        assert_eq!(detect_language_impl("rs"), Some("rust".to_string()));
    }

    #[test]
    fn test_detect_language_go() {
        assert_eq!(detect_language_impl("go"), Some("go".to_string()));
    }

    #[test]
    fn test_detect_language_cpp() {
        assert_eq!(detect_language_impl("cpp"), Some("cpp".to_string()));
        assert_eq!(detect_language_impl("cc"), Some("cpp".to_string()));
        assert_eq!(detect_language_impl("cxx"), Some("cpp".to_string()));
    }

    #[test]
    fn test_detect_language_c() {
        assert_eq!(detect_language_impl("c"), Some("c".to_string()));
    }

    #[test]
    fn test_detect_language_csharp() {
        assert_eq!(detect_language_impl("cs"), Some("csharp".to_string()));
    }

    #[test]
    fn test_detect_language_ruby() {
        assert_eq!(detect_language_impl("rb"), Some("ruby".to_string()));
    }

    #[test]
    fn test_detect_language_php() {
        assert_eq!(detect_language_impl("php"), Some("php".to_string()));
    }

    #[test]
    fn test_detect_language_swift() {
        assert_eq!(detect_language_impl("swift"), Some("swift".to_string()));
    }

    #[test]
    fn test_detect_language_kotlin() {
        assert_eq!(detect_language_impl("kt"), Some("kotlin".to_string()));
    }

    #[test]
    fn test_detect_language_unknown() {
        assert_eq!(detect_language_impl("xyz"), None);
        assert_eq!(detect_language_impl("txt"), None);
        assert_eq!(detect_language_impl("md"), None);
    }

    #[test]
    fn test_sort_templates_by_priority() {
        #[derive(Clone, Debug, PartialEq)]
        struct TestTemplate {
            name: String,
            priority: i32,
        }

        let mut templates = vec![
            TestTemplate { name: "low".to_string(), priority: 10 },
            TestTemplate { name: "high".to_string(), priority: 100 },
            TestTemplate { name: "medium".to_string(), priority: 50 },
        ];

        sort_templates_by_priority(&mut templates, |t| t.priority);

        // Higher priority should come first
        assert_eq!(templates[0].name, "high");
        assert_eq!(templates[0].priority, 100);
        assert_eq!(templates[1].name, "medium");
        assert_eq!(templates[1].priority, 50);
        assert_eq!(templates[2].name, "low");
        assert_eq!(templates[2].priority, 10);
    }

    #[test]
    fn test_sort_templates_by_priority_same_priority() {
        #[derive(Clone, Debug)]
        struct TestTemplate {
            name: String,
            priority: i32,
        }

        let mut templates = vec![
            TestTemplate { name: "a".to_string(), priority: 50 },
            TestTemplate { name: "b".to_string(), priority: 50 },
            TestTemplate { name: "c".to_string(), priority: 50 },
        ];

        sort_templates_by_priority(&mut templates, |t| t.priority);

        // All have same priority, order should be stable
        assert_eq!(templates[0].priority, 50);
        assert_eq!(templates[1].priority, 50);
        assert_eq!(templates[2].priority, 50);
    }

    #[test]
    fn test_sort_templates_by_priority_empty() {
        #[derive(Clone, Debug)]
        struct TestTemplate {
            priority: i32,
        }

        let mut templates: Vec<TestTemplate> = vec![];
        sort_templates_by_priority(&mut templates, |t| t.priority);
        assert!(templates.is_empty());
    }

    #[test]
    fn test_sort_templates_by_priority_single() {
        #[derive(Clone, Debug, PartialEq)]
        struct TestTemplate {
            name: String,
            priority: i32,
        }

        let mut templates = vec![
            TestTemplate { name: "only".to_string(), priority: 50 },
        ];

        sort_templates_by_priority(&mut templates, |t| t.priority);

        assert_eq!(templates.len(), 1);
        assert_eq!(templates[0].name, "only");
    }
}