//! Enrichment Plan Models
//!
//! Models for generating and displaying enrichment plans that show
//! how entities will be enriched based on templates and rules.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Enrichment plan for a project
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnrichmentPlan {
    /// Project ID
    pub project_id: String,
    /// Project name
    pub project_name: String,
    /// Entity types configuration
    pub entity_types: Vec<EntityTypeConfig>,
    /// File tree with entity information
    pub file_tree: FileTreeNode,
    /// Total number of entities that can be enriched
    pub total_entities: u32,
    /// Total estimated cost in USD
    pub total_cost: f64,
    /// Estimated time in minutes
    pub estimated_time_minutes: u32,
    /// Estimated total tokens
    pub estimated_tokens: u64,
    /// Whether enrichment is enabled
    pub enrichment_enabled: bool,
    /// When the plan was generated
    pub created_at: chrono::DateTime<chrono::Utc>,
}

/// Configuration for an entity type (Class, Method, Module)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntityTypeConfig {
    /// Entity type name
    #[serde(rename = "type")]
    pub entity_type: String,
    /// Total entities of this type
    pub entities_count: u32,
    /// Entities that have a template assigned
    pub entities_with_template: u32,
    /// Entities that will be skipped (no template)
    pub entities_skipped: u32,
    /// Estimated cost for this entity type
    pub estimated_cost: f64,
    /// Estimated tokens for this entity type
    pub estimated_tokens: u64,
    /// Active template for this entity type (kept for backward compatibility - first template)
    pub active_template: Option<TemplateInfo>,
    /// P9-031: All active templates for this entity type, ordered by priority
    pub active_templates: Vec<TemplateInfo>,
    /// Rules that match this entity type
    pub matched_rules: Vec<RuleMatch>,
    /// Number of rule conflicts
    pub rule_conflicts: u32,
    /// Custom templates for this entity type (both active and inactive)
    pub custom_templates: Vec<TemplateInfo>,
}

/// Information about a template
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TemplateInfo {
    /// Template ID
    pub id: String,
    /// Template name
    pub template_name: String,
    /// Template version
    pub template_version: String,
    /// Whether it's active
    pub is_active: bool,
    /// Whether it's a system template
    pub is_system: bool,
    /// Number of fields
    pub field_count: u32,
    /// Number of custom fields
    pub custom_field_count: u32,
    /// List of custom field names
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_fields: Option<Vec<String>>,
    /// Template description
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// P9-031: Priority for template ordering (higher number = higher priority)
    pub priority: i32,
    /// P9-031: Whether this template has match conditions
    pub has_conditions: bool,
    /// P9-031: Summary of match conditions
    #[serde(skip_serializing_if = "Option::is_none")]
    pub condition_summary: Option<String>,
}

/// Information about a rule match
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuleMatch {
    /// Rule ID
    pub id: String,
    /// Rule priority
    pub priority: i32,
    /// Path pattern (if any)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path_pattern: Option<String>,
    /// Node type (if any)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub node_type: Option<String>,
    /// Template ID (if any)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template_id: Option<String>,
    /// Template name (if any)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template_name: Option<String>,
    /// Whether the rule is active
    pub is_active: bool,
    /// Whether the rule matches
    pub matches: bool,
    /// Whether this rule is selected (highest priority match)
    pub is_selected: bool,
}

/// A node in the file tree for enrichment plan
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileTreeNode {
    /// Node name
    pub name: String,
    /// Full path
    pub path: String,
    /// Node type: "folder" or "file"
    #[serde(rename = "type")]
    pub node_type: String,
    /// Programming language (for files)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    /// File size in bytes (for files)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size_bytes: Option<u64>,
    /// Entities in this file
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entities: Option<Vec<EntityInfo>>,
    /// Child nodes (for folders)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub children: Option<Vec<FileTreeNode>>,
}

/// Information about an entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntityInfo {
    /// Entity name (short)
    pub name: String,
    /// Entity type
    pub entity_type: String,
    /// Fully qualified name
    pub qualified_name: String,
    /// Whether this entity has any matching templates
    pub has_template: bool,
    /// Template name (if any) - kept for backward compatibility
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template_name: Option<String>,
    /// Template ID (if any) - kept for backward compatibility
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template_id: Option<String>,
    /// P9-031: All templates that match this entity, ordered by priority
    #[serde(skip_serializing_if = "Option::is_none")]
    pub matched_templates: Option<Vec<MatchedTemplateInfo>>,
    /// Estimated cost for this entity (sum of all matched templates)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub estimated_cost: Option<f64>,
    /// Line number in file
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line_number: Option<u32>,
    /// P9-031: Entity annotations (for template matching)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub annotations: Option<Vec<String>>,
    /// P9-031: Parent class (for template matching)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extends_class: Option<String>,
    /// P9-031: Implemented interfaces (for template matching)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub implements_interfaces: Option<Vec<String>>,
}

/// P9-031: Information about a template that matched an entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatchedTemplateInfo {
    /// Template ID
    pub id: String,
    /// Template name
    pub template_name: String,
    /// Template priority (higher number = higher priority)
    pub priority: i32,
    /// Why this template matched
    pub match_reason: String,
    /// Estimated cost for this template
    pub estimated_cost: f64,
    /// Whether this is a conditional match or default match
    pub is_conditional: bool,
}

/// Response for enrichment plan endpoint
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnrichmentPlanResponse {
    /// Success flag
    pub success: bool,
    /// Enrichment plan data
    pub data: EnrichmentPlan,
}

/// Statistics for enrichment cost estimation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnrichmentCostEstimate {
    /// Total entities
    pub total_entities: u32,
    /// Total cost in USD
    pub total_cost: f64,
    /// Estimated time in minutes
    pub estimated_time_minutes: u32,
    /// Estimated total tokens
    pub estimated_tokens: u64,
    /// Cost breakdown
    pub breakdown: CostBreakdown,
}

/// Cost breakdown by different dimensions
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CostBreakdown {
    /// Breakdown by entity type
    pub by_type: HashMap<String, EntityCostInfo>,
    /// Breakdown by template
    pub by_template: HashMap<String, EntityCostInfo>,
}

/// Cost information for a group of entities
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntityCostInfo {
    /// Number of entities
    pub count: u32,
    /// Total cost
    pub cost: f64,
    /// Total tokens
    pub tokens: u64,
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;

    #[test]
    fn test_template_info_serialization() {
        let template = TemplateInfo {
            id: "template-1".to_string(),
            template_name: "Controller Template".to_string(),
            template_version: "1.0".to_string(),
            is_active: true,
            is_system: false,
            field_count: 5,
            custom_field_count: 2,
            custom_fields: Some(vec!["field1".to_string(), "field2".to_string()]),
            description: Some("Template for Controller classes".to_string()),
            priority: 100,
            has_conditions: true,
            condition_summary: Some("name: .*Controller$".to_string()),
        };

        let json = serde_json::to_string(&template).unwrap();
        let deserialized: TemplateInfo = serde_json::from_str(&json).unwrap();

        assert_eq!(deserialized.id, "template-1");
        assert_eq!(deserialized.template_name, "Controller Template");
        assert_eq!(deserialized.priority, 100);
        assert!(deserialized.has_conditions);
        assert_eq!(deserialized.condition_summary, Some("name: .*Controller$".to_string()));
    }

    #[test]
    fn test_template_info_skip_serializing_none() {
        let template = TemplateInfo {
            id: "template-1".to_string(),
            template_name: "Basic Template".to_string(),
            template_version: "1.0".to_string(),
            is_active: true,
            is_system: true,
            field_count: 3,
            custom_field_count: 0,
            custom_fields: None,
            description: None,
            priority: 10,
            has_conditions: false,
            condition_summary: None,
        };

        let json = serde_json::to_string(&template).unwrap();

        // Should not contain custom_fields, description, or condition_summary keys
        assert!(!json.contains("custom_fields"));
        assert!(!json.contains("description"));
        assert!(!json.contains("condition_summary"));
    }

    #[test]
    fn test_matched_template_info_serialization() {
        let matched = MatchedTemplateInfo {
            id: "template-123".to_string(),
            template_name: "Service Template".to_string(),
            priority: 75,
            match_reason: "name matches .*Service$".to_string(),
            estimated_cost: 0.02,
            is_conditional: true,
        };

        let json = serde_json::to_string(&matched).unwrap();
        let deserialized: MatchedTemplateInfo = serde_json::from_str(&json).unwrap();

        assert_eq!(deserialized.priority, 75);
        assert_eq!(deserialized.match_reason, "name matches .*Service$");
        assert!(deserialized.is_conditional);
        assert!((deserialized.estimated_cost - 0.02).abs() < f64::EPSILON);
    }

    #[test]
    fn test_entity_type_config_with_multiple_templates() {
        let config = EntityTypeConfig {
            entity_type: "Class".to_string(),
            entities_count: 100,
            entities_with_template: 80,
            entities_skipped: 20,
            estimated_cost: 1.6,
            estimated_tokens: 40000,
            active_template: Some(TemplateInfo {
                id: "high-priority".to_string(),
                template_name: "Controller Template".to_string(),
                template_version: "1.0".to_string(),
                is_active: true,
                is_system: false,
                field_count: 5,
                custom_field_count: 0,
                custom_fields: None,
                description: None,
                priority: 100,
                has_conditions: true,
                condition_summary: Some("@Controller".to_string()),
            }),
            active_templates: vec![
                TemplateInfo {
                    id: "high-priority".to_string(),
                    template_name: "Controller Template".to_string(),
                    template_version: "1.0".to_string(),
                    is_active: true,
                    is_system: false,
                    field_count: 5,
                    custom_field_count: 0,
                    custom_fields: None,
                    description: None,
                    priority: 100,
                    has_conditions: true,
                    condition_summary: Some("@Controller".to_string()),
                },
                TemplateInfo {
                    id: "low-priority".to_string(),
                    template_name: "Default Class Template".to_string(),
                    template_version: "1.0".to_string(),
                    is_active: true,
                    is_system: true,
                    field_count: 3,
                    custom_field_count: 0,
                    custom_fields: None,
                    description: None,
                    priority: 10,
                    has_conditions: false,
                    condition_summary: None,
                },
            ],
            matched_rules: vec![],
            rule_conflicts: 0,
            custom_templates: vec![],
        };

        // Test that active_templates are ordered by priority (high to low)
        assert_eq!(config.active_templates.len(), 2);
        assert_eq!(config.active_templates[0].priority, 100);
        assert_eq!(config.active_templates[1].priority, 10);

        // active_template should be the first (highest priority) template
        assert_eq!(config.active_template.as_ref().unwrap().id, "high-priority");
    }

    #[test]
    fn test_entity_info_with_matched_templates() {
        let entity = EntityInfo {
            name: "UserController".to_string(),
            entity_type: "Class".to_string(),
            qualified_name: "com.example.controller.UserController".to_string(),
            has_template: true,
            template_name: Some("Controller Template".to_string()),
            template_id: Some("controller-tpl".to_string()),
            matched_templates: Some(vec![
                MatchedTemplateInfo {
                    id: "controller-tpl".to_string(),
                    template_name: "Controller Template".to_string(),
                    priority: 100,
                    match_reason: "@RestController annotation".to_string(),
                    estimated_cost: 0.03,
                    is_conditional: true,
                },
                MatchedTemplateInfo {
                    id: "default-class".to_string(),
                    template_name: "Default Class".to_string(),
                    priority: 10,
                    match_reason: "default fallback".to_string(),
                    estimated_cost: 0.02,
                    is_conditional: false,
                },
            ]),
            estimated_cost: Some(0.05),
            line_number: Some(15),
            annotations: Some(vec!["@RestController".to_string(), "@RequestMapping".to_string()]),
            extends_class: Some("BaseController".to_string()),
            implements_interfaces: Some(vec!["UserApi".to_string()]),
        };

        let json = serde_json::to_string(&entity).unwrap();
        let deserialized: EntityInfo = serde_json::from_str(&json).unwrap();

        assert_eq!(deserialized.matched_templates.as_ref().unwrap().len(), 2);
        assert_eq!(deserialized.annotations.as_ref().unwrap().len(), 2);
        assert_eq!(deserialized.extends_class, Some("BaseController".to_string()));
    }

    #[test]
    fn test_rule_match_serialization() {
        let rule = RuleMatch {
            id: "rule-1".to_string(),
            priority: 50,
            path_pattern: Some("**/controller/**".to_string()),
            node_type: Some("Class".to_string()),
            template_id: Some("controller-tpl".to_string()),
            template_name: Some("Controller Template".to_string()),
            is_active: true,
            matches: true,
            is_selected: true,
        };

        let json = serde_json::to_string(&rule).unwrap();
        let deserialized: RuleMatch = serde_json::from_str(&json).unwrap();

        assert_eq!(deserialized.priority, 50);
        assert!(deserialized.is_selected);
        assert_eq!(deserialized.path_pattern, Some("**/controller/**".to_string()));
    }

    #[test]
    fn test_file_tree_node_folder() {
        let folder = FileTreeNode {
            name: "src".to_string(),
            path: "/src".to_string(),
            node_type: "folder".to_string(),
            language: None,
            size_bytes: None,
            entities: None,
            children: Some(vec![
                FileTreeNode {
                    name: "main.rs".to_string(),
                    path: "/src/main.rs".to_string(),
                    node_type: "file".to_string(),
                    language: Some("rust".to_string()),
                    size_bytes: Some(1024),
                    entities: Some(vec![]),
                    children: None,
                },
            ]),
        };

        let json = serde_json::to_string(&folder).unwrap();
        assert!(json.contains("\"type\":\"folder\""));

        let deserialized: FileTreeNode = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.children.as_ref().unwrap().len(), 1);
    }

    #[test]
    fn test_enrichment_plan_response() {
        let plan = EnrichmentPlan {
            project_id: "proj-1".to_string(),
            project_name: "Test Project".to_string(),
            entity_types: vec![],
            file_tree: FileTreeNode {
                name: "root".to_string(),
                path: "/".to_string(),
                node_type: "folder".to_string(),
                language: None,
                size_bytes: None,
                entities: None,
                children: None,
            },
            total_entities: 100,
            total_cost: 2.0,
            estimated_time_minutes: 5,
            estimated_tokens: 50000,
            enrichment_enabled: true,
            created_at: Utc::now(),
        };

        let response = EnrichmentPlanResponse {
            success: true,
            data: plan,
        };

        let json = serde_json::to_string(&response).unwrap();
        assert!(json.contains("\"success\":true"));
        assert!(json.contains("\"project_name\":\"Test Project\""));
    }

    #[test]
    fn test_cost_breakdown() {
        let mut by_type = HashMap::new();
        by_type.insert("Class".to_string(), EntityCostInfo {
            count: 50,
            cost: 1.0,
            tokens: 25000,
        });
        by_type.insert("Method".to_string(), EntityCostInfo {
            count: 200,
            cost: 4.0,
            tokens: 100000,
        });

        let mut by_template = HashMap::new();
        by_template.insert("Controller Template".to_string(), EntityCostInfo {
            count: 20,
            cost: 0.6,
            tokens: 10000,
        });

        let breakdown = CostBreakdown {
            by_type,
            by_template,
        };

        let json = serde_json::to_string(&breakdown).unwrap();
        let deserialized: CostBreakdown = serde_json::from_str(&json).unwrap();

        assert_eq!(deserialized.by_type.get("Class").unwrap().count, 50);
        assert_eq!(deserialized.by_template.get("Controller Template").unwrap().count, 20);
    }
}