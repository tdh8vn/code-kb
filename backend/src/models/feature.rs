//! Feature model for business context clustering (P5-017, P5-018)
//!
//! Features are project-level business modules used to cluster code entities.
//! Each project can define its own set of features to organize code by functionality.

use serde::{Deserialize, Serialize};
use crate::db::graph_schema::{FeatureCriticality, FeatureAssignmentMethod};

/// Request to create a new feature
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateFeatureRequest {
    /// Unique code within project (e.g., "USER_AUTH", "PAYMENT")
    pub code: String,
    /// Display name (e.g., "User Authentication")
    pub name: String,
    /// Detailed description of the feature
    pub description: String,
    /// Business criticality level
    #[serde(default)]
    pub criticality: FeatureCriticality,
    /// Team responsible for this feature (optional)
    pub owner_team: Option<String>,
    /// Package patterns for auto-assignment (e.g., ["com.example.auth.*"])
    #[serde(default)]
    pub package_patterns: Vec<String>,
    /// Keywords for LLM-based assignment
    #[serde(default)]
    pub keywords: Vec<String>,
    /// Parent feature code for hierarchical structure (None for root features)
    pub parent_code: Option<String>,
}

/// Request to update a feature
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateFeatureRequest {
    /// Display name
    pub name: Option<String>,
    /// Detailed description
    pub description: Option<String>,
    /// Business criticality level
    pub criticality: Option<FeatureCriticality>,
    /// Team responsible
    pub owner_team: Option<String>,
    /// Package patterns for auto-assignment
    pub package_patterns: Option<Vec<String>>,
    /// Keywords for LLM-based assignment
    pub keywords: Option<Vec<String>>,
    /// Display order
    pub display_order: Option<i32>,
    /// Parent feature code (None to make root, Some to set parent)
    pub parent_code: Option<String>,
}

/// Feature response (API response format)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeatureResponse {
    /// Unique code within project
    pub code: String,
    /// Display name
    pub name: String,
    /// Detailed description
    pub description: String,
    /// Business criticality level
    pub criticality: String,
    /// Team responsible
    pub owner_team: Option<String>,
    /// Package patterns
    pub package_patterns: Vec<String>,
    /// Keywords
    pub keywords: Vec<String>,
    /// Display order
    pub display_order: i32,
    /// Parent feature code (None for root features)
    pub parent_code: Option<String>,
    /// Depth in hierarchy (0 for root features)
    pub depth: i32,
    /// Child feature codes
    #[serde(default)]
    pub children: Vec<String>,
    /// Creation timestamp
    pub created_at: i64,
    /// Last modification timestamp
    pub modified_at: i64,
}

/// Request to assign an entity to a feature
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssignFeatureRequest {
    /// Qualified name of the entity (class, method, module)
    pub entity_qualified_name: String,
    /// Assignment method
    #[serde(default = "default_manual_assignment")]
    pub assignment_method: FeatureAssignmentMethod,
    /// Confidence score (0.0 - 1.0)
    pub confidence: Option<f32>,
}

fn default_manual_assignment() -> FeatureAssignmentMethod {
    FeatureAssignmentMethod::Manual
}

/// Feature assignment details
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeatureAssignment {
    /// Entity qualified name
    pub entity_qualified_name: String,
    /// Entity type (Class, Method, Module)
    pub entity_type: String,
    /// Feature code
    pub feature_code: String,
    /// Confidence score
    pub confidence: f32,
    /// Assignment method
    pub assignment_method: String,
    /// When assigned
    pub assigned_at: i64,
    /// Who/what assigned
    pub assigned_by: String,
}

/// Feature clustering analysis result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeatureClusteringReport {
    /// Project ID
    pub project_id: String,
    /// Total entities in project
    pub total_entities: i64,
    /// Entities assigned to a feature
    pub assigned_entities: i64,
    /// Entities without feature assignment
    pub unassigned_entities: i64,
    /// Per-feature breakdown
    pub features: Vec<FeatureClusterInfo>,
    /// Cross-feature dependencies
    pub cross_feature_dependencies: Vec<CrossFeatureDependency>,
}

/// Information about a single feature cluster
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeatureClusterInfo {
    /// Feature code
    pub code: String,
    /// Feature name
    pub name: String,
    /// Total entities in this feature
    pub entity_count: i64,
    /// Classes in this feature
    pub class_count: i64,
    /// Methods in this feature
    pub method_count: i64,
    /// Modules in this feature
    pub module_count: i64,
    /// Average confidence of assignments
    pub avg_confidence: f32,
    /// Breakdown by assignment method
    pub assignment_breakdown: AssignmentBreakdown,
}

/// Breakdown of assignments by method
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssignmentBreakdown {
    pub manual: i64,
    pub pattern: i64,
    pub llm: i64,
    pub inherited: i64,
}

/// Cross-feature dependency
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CrossFeatureDependency {
    /// Source feature
    pub from_feature: String,
    /// Target feature
    pub to_feature: String,
    /// Number of calls from source to target
    pub call_count: i64,
}

/// Paginated list of features
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeatureListResponse {
    /// List of features
    pub features: Vec<FeatureResponse>,
    /// Total count
    pub total: i64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_feature_request_defaults() {
        let json = r#"{
            "code": "USER_AUTH",
            "name": "User Authentication",
            "description": "Handles user login"
        }"#;

        let request: CreateFeatureRequest = serde_json::from_str(json).unwrap();
        assert_eq!(request.code, "USER_AUTH");
        assert_eq!(request.criticality, FeatureCriticality::Medium);
        assert!(request.package_patterns.is_empty());
    }

    #[test]
    fn test_feature_criticality_serialization() {
        let criticality = FeatureCriticality::Critical;
        let json = serde_json::to_string(&criticality).unwrap();
        assert_eq!(json, "\"critical\"");
    }
}
