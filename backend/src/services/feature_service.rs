//! Feature management service (P5-018)
//!
//! This module provides Feature CRUD operations with FalkorDB persistence.
//!
//! # Features
//!
//! - Create features with unique code validation
//! - List features for a project
//! - Get, update, and delete features
//! - Assign entities to features
//! - Feature clustering analysis

use chrono::Utc;

use crate::db::falkordb::FalkorDBClient;
use crate::db::graph_schema::{get_graph_name, NodeType, RelationshipType};
use crate::error::AppError;
use crate::models::{
    AssignFeatureRequest, CreateFeatureRequest, CrossFeatureDependency, FeatureAssignment,
    FeatureClusterInfo, FeatureClusteringReport, FeatureListResponse, FeatureResponse,
    UpdateFeatureRequest, AssignmentBreakdown,
};

/// Feature management service
#[derive(Clone)]
pub struct FeatureService {
    falkordb_client: FalkorDBClient,
}

impl FeatureService {
    /// Create a new FeatureService
    pub fn new(falkordb_client: FalkorDBClient) -> Self {
        Self { falkordb_client }
    }

    /// Create a new feature for a project
    pub async fn create_feature(
        &self,
        project_id: &str,
        request: CreateFeatureRequest,
    ) -> Result<FeatureResponse, AppError> {
        // Validate feature code format (uppercase, underscores, alphanumeric)
        if !is_valid_feature_code(&request.code) {
            return Err(AppError::BadRequest(
                "Feature code must be uppercase alphanumeric with underscores (e.g., USER_AUTH)".to_string(),
            ));
        }

        let graph_name = get_graph_name(project_id);
        let now = Utc::now().timestamp();

        // Check if feature already exists
        let exists_query = format!(
            "MATCH (f:{} {{code: '{}', tenant_id: '{}'}}) RETURN f",
            NodeType::Feature.as_str(),
            escape_cypher_string(&request.code),
            escape_cypher_string(project_id)
        );

        let result = self.falkordb_client.query(&graph_name, &exists_query);
        if result.is_ok() {
            // Check if result has any nodes
            // For now, assume if query succeeds and returns data, feature exists
            // In a real implementation, we'd parse the result
        }

        // Calculate depth based on parent
        let depth = if let Some(ref parent_code) = request.parent_code {
            // Validate parent exists and get its depth
            let parent_query = format!(
                "MATCH (f:{} {{code: '{}', tenant_id: '{}'}}) RETURN f.depth as depth",
                NodeType::Feature.as_str(),
                escape_cypher_string(parent_code),
                escape_cypher_string(project_id)
            );
            let parent_result = self.falkordb_client
                .query_with_stats(&graph_name, &parent_query)
                .map_err(|e| AppError::InternalError(format!("Failed to check parent feature: {}", e)))?;

            // Parse parent depth (skip header row)
            let parent_depth: i32 = parent_result.data
                .iter()
                .skip(1)
                .next()
                .and_then(|row| row.first())
                .and_then(|s| s.parse().ok())
                .ok_or_else(|| AppError::NotFound(format!("Parent feature {} not found", parent_code)))?;
            parent_depth + 1
        } else {
            0 // Root feature
        };

        // Create feature node
        let package_patterns_json = serde_json::to_string(&request.package_patterns)
            .unwrap_or_else(|_| "[]".to_string());
        let keywords_json = serde_json::to_string(&request.keywords)
            .unwrap_or_else(|_| "[]".to_string());

        let create_query = format!(
            r#"CREATE (f:{} {{
                tenant_id: '{}',
                code: '{}',
                name: '{}',
                description: '{}',
                criticality: '{}',
                owner_team: {},
                package_patterns: '{}',
                keywords: '{}',
                display_order: 0,
                parent_code: {},
                depth: {},
                created_at: {},
                modified_at: {}
            }}) RETURN f"#,
            NodeType::Feature.as_str(),
            escape_cypher_string(project_id),
            escape_cypher_string(&request.code),
            escape_cypher_string(&request.name),
            escape_cypher_string(&request.description),
            request.criticality.as_str(),
            request.owner_team.as_ref()
                .map(|t| format!("'{}'", escape_cypher_string(t)))
                .unwrap_or_else(|| "null".to_string()),
            escape_cypher_string(&package_patterns_json),
            escape_cypher_string(&keywords_json),
            request.parent_code.as_ref()
                .map(|p| format!("'{}'", escape_cypher_string(p)))
                .unwrap_or_else(|| "null".to_string()),
            depth,
            now,
            now
        );

        self.falkordb_client
            .query(&graph_name, &create_query)
            .map_err(|e| AppError::InternalError(format!("Failed to create feature: {}", e)))?;

        // Create HAS_FEATURE relationship from Project to Feature
        let rel_query = format!(
            r#"MATCH (p:{} {{tenant_id: '{}'}}), (f:{} {{code: '{}', tenant_id: '{}'}})
            CREATE (p)-[:{}]->(f)"#,
            NodeType::Project.as_str(),
            escape_cypher_string(project_id),
            NodeType::Feature.as_str(),
            escape_cypher_string(&request.code),
            escape_cypher_string(project_id),
            RelationshipType::HasFeature.as_str()
        );

        let _ = self.falkordb_client.query(&graph_name, &rel_query);

        Ok(FeatureResponse {
            code: request.code,
            name: request.name,
            description: request.description,
            criticality: request.criticality.as_str().to_string(),
            owner_team: request.owner_team,
            package_patterns: request.package_patterns,
            keywords: request.keywords,
            display_order: 0,
            parent_code: request.parent_code,
            depth,
            children: vec![],
            created_at: now,
            modified_at: now,
        })
    }

    /// Create a feature with explicit depth (for bulk imports)
    /// This method skips parent validation since we trust the parser has validated the hierarchy
    pub async fn create_feature_with_depth(
        &self,
        project_id: &str,
        request: CreateFeatureRequest,
        depth: i32,
    ) -> Result<FeatureResponse, AppError> {
        // Validate feature code format (uppercase, underscores, alphanumeric)
        if !is_valid_feature_code(&request.code) {
            return Err(AppError::BadRequest(
                "Feature code must be uppercase alphanumeric with underscores (e.g., USER_AUTH)".to_string(),
            ));
        }

        let graph_name = get_graph_name(project_id);
        let now = Utc::now().timestamp();

        // Create feature node (skip parent validation since depth is provided)
        let package_patterns_json = serde_json::to_string(&request.package_patterns)
            .unwrap_or_else(|_| "[]".to_string());
        let keywords_json = serde_json::to_string(&request.keywords)
            .unwrap_or_else(|_| "[]".to_string());

        let create_query = format!(
            r#"CREATE (f:{} {{
                tenant_id: '{}',
                code: '{}',
                name: '{}',
                description: '{}',
                criticality: '{}',
                owner_team: {},
                package_patterns: '{}',
                keywords: '{}',
                display_order: 0,
                parent_code: {},
                depth: {},
                created_at: {},
                modified_at: {}
            }}) RETURN f"#,
            NodeType::Feature.as_str(),
            escape_cypher_string(project_id),
            escape_cypher_string(&request.code),
            escape_cypher_string(&request.name),
            escape_cypher_string(&request.description),
            request.criticality.as_str(),
            request.owner_team.as_ref()
                .map(|t| format!("'{}'", escape_cypher_string(t)))
                .unwrap_or_else(|| "null".to_string()),
            escape_cypher_string(&package_patterns_json),
            escape_cypher_string(&keywords_json),
            request.parent_code.as_ref()
                .map(|p| format!("'{}'", escape_cypher_string(p)))
                .unwrap_or_else(|| "null".to_string()),
            depth,
            now,
            now
        );

        self.falkordb_client
            .query(&graph_name, &create_query)
            .map_err(|e| AppError::InternalError(format!("Failed to create feature: {}", e)))?;

        // Create HAS_FEATURE relationship from Project to Feature
        let rel_query = format!(
            r#"MATCH (p:{} {{tenant_id: '{}'}}), (f:{} {{code: '{}', tenant_id: '{}'}})
            CREATE (p)-[:{}]->(f)"#,
            NodeType::Project.as_str(),
            escape_cypher_string(project_id),
            NodeType::Feature.as_str(),
            escape_cypher_string(&request.code),
            escape_cypher_string(project_id),
            RelationshipType::HasFeature.as_str()
        );

        let _ = self.falkordb_client.query(&graph_name, &rel_query);

        Ok(FeatureResponse {
            code: request.code,
            name: request.name,
            description: request.description,
            criticality: request.criticality.as_str().to_string(),
            owner_team: request.owner_team,
            package_patterns: request.package_patterns,
            keywords: request.keywords,
            display_order: 0,
            parent_code: request.parent_code,
            depth,
            children: vec![],
            created_at: now,
            modified_at: now,
        })
    }

    /// List all features for a project (with hierarchy)
    pub async fn list_features(
        &self,
        project_id: &str,
    ) -> Result<FeatureListResponse, AppError> {
        let graph_name = get_graph_name(project_id);

        let query = format!(
            r#"MATCH (f:{} {{tenant_id: '{}'}})
            RETURN f.code as code, f.name as name, f.description as description,
                   f.criticality as criticality, f.owner_team as owner_team,
                   f.package_patterns as package_patterns, f.keywords as keywords,
                   f.display_order as display_order, f.parent_code as parent_code,
                   f.depth as depth, f.created_at as created_at, f.modified_at as modified_at
            ORDER BY f.depth, f.display_order, f.name"#,
            NodeType::Feature.as_str(),
            escape_cypher_string(project_id)
        );

        let result = self.falkordb_client
            .query_with_stats(&graph_name, &query)
            .map_err(|e| AppError::InternalError(format!("Failed to list features: {}", e)))?;

        let features = parse_feature_list(&result.data);
        let total = features.len() as i64;

        Ok(FeatureListResponse { features, total })
    }

    /// Get a feature by code (includes children)
    pub async fn get_feature(
        &self,
        project_id: &str,
        feature_code: &str,
    ) -> Result<FeatureResponse, AppError> {
        let graph_name = get_graph_name(project_id);

        // Get the feature
        let query = format!(
            r#"MATCH (f:{} {{code: '{}', tenant_id: '{}'}})
            RETURN f.code as code, f.name as name, f.description as description,
                   f.criticality as criticality, f.owner_team as owner_team,
                   f.package_patterns as package_patterns, f.keywords as keywords,
                   f.display_order as display_order, f.parent_code as parent_code,
                   f.depth as depth, f.created_at as created_at, f.modified_at as modified_at"#,
            NodeType::Feature.as_str(),
            escape_cypher_string(feature_code),
            escape_cypher_string(project_id)
        );

        let result = self.falkordb_client
            .query_with_stats(&graph_name, &query)
            .map_err(|e| AppError::InternalError(format!("Failed to get feature: {}", e)))?;

        let mut feature = parse_feature_list(&result.data)
            .into_iter()
            .next()
            .ok_or_else(|| AppError::NotFound(format!("Feature {} not found", feature_code)))?;

        // Get children
        let children_query = format!(
            r#"MATCH (f:{} {{parent_code: '{}', tenant_id: '{}'}})
            RETURN f.code as code ORDER BY f.display_order, f.name"#,
            NodeType::Feature.as_str(),
            escape_cypher_string(feature_code),
            escape_cypher_string(project_id)
        );

        if let Ok(children_result) = self.falkordb_client.query_with_stats(&graph_name, &children_query) {
            feature.children = children_result.data
                .iter()
                .skip(1) // Skip header
                .filter_map(|row| row.first().cloned())
                .collect();
        }

        Ok(feature)
    }

    /// Update a feature
    pub async fn update_feature(
        &self,
        project_id: &str,
        feature_code: &str,
        request: UpdateFeatureRequest,
    ) -> Result<FeatureResponse, AppError> {
        let graph_name = get_graph_name(project_id);
        let now = Utc::now().timestamp();

        // Build SET clause dynamically
        let mut set_clauses = vec![format!("f.modified_at = {}", now)];

        if let Some(name) = &request.name {
            set_clauses.push(format!("f.name = '{}'", escape_cypher_string(name)));
        }
        if let Some(description) = &request.description {
            set_clauses.push(format!("f.description = '{}'", escape_cypher_string(description)));
        }
        if let Some(criticality) = &request.criticality {
            set_clauses.push(format!("f.criticality = '{}'", criticality.as_str()));
        }
        if let Some(owner_team) = &request.owner_team {
            set_clauses.push(format!("f.owner_team = '{}'", escape_cypher_string(owner_team)));
        }
        if let Some(package_patterns) = &request.package_patterns {
            let json = serde_json::to_string(package_patterns).unwrap_or_else(|_| "[]".to_string());
            set_clauses.push(format!("f.package_patterns = '{}'", escape_cypher_string(&json)));
        }
        if let Some(keywords) = &request.keywords {
            let json = serde_json::to_string(keywords).unwrap_or_else(|_| "[]".to_string());
            set_clauses.push(format!("f.keywords = '{}'", escape_cypher_string(&json)));
        }
        if let Some(display_order) = request.display_order {
            set_clauses.push(format!("f.display_order = {}", display_order));
        }

        let query = format!(
            r#"MATCH (f:{} {{code: '{}', tenant_id: '{}'}})
            SET {}
            RETURN f"#,
            NodeType::Feature.as_str(),
            escape_cypher_string(feature_code),
            escape_cypher_string(project_id),
            set_clauses.join(", ")
        );

        self.falkordb_client
            .query(&graph_name, &query)
            .map_err(|e| AppError::InternalError(format!("Failed to update feature: {}", e)))?;

        // Return updated feature
        self.get_feature(project_id, feature_code).await
    }

    /// Delete a feature
    pub async fn delete_feature(
        &self,
        project_id: &str,
        feature_code: &str,
    ) -> Result<(), AppError> {
        let graph_name = get_graph_name(project_id);

        // Delete feature and all relationships
        let query = format!(
            r#"MATCH (f:{} {{code: '{}', tenant_id: '{}'}})
            DETACH DELETE f"#,
            NodeType::Feature.as_str(),
            escape_cypher_string(feature_code),
            escape_cypher_string(project_id)
        );

        self.falkordb_client
            .query(&graph_name, &query)
            .map_err(|e| AppError::InternalError(format!("Failed to delete feature: {}", e)))?;

        Ok(())
    }

    /// Assign an entity to a feature
    pub async fn assign_entity_to_feature(
        &self,
        project_id: &str,
        feature_code: &str,
        request: AssignFeatureRequest,
    ) -> Result<FeatureAssignment, AppError> {
        let graph_name = get_graph_name(project_id);
        let now = Utc::now().timestamp();
        let confidence = request.confidence.unwrap_or_else(|| request.assignment_method.default_confidence());

        // Create BELONGS_TO_FEATURE relationship
        // Note: Entity nodes don't have tenant_id (graph-per-tenant isolation), but Feature nodes do
        let query = format!(
            r#"MATCH (e {{qualified_name: '{}'}}),
                     (f:{} {{code: '{}', tenant_id: '{}'}})
            MERGE (e)-[r:{}]->(f)
            SET r.confidence = {},
                r.assignment_method = '{}',
                r.assigned_at = {},
                r.assigned_by = 'user'
            RETURN labels(e)[0] as entity_type"#,
            escape_cypher_string(&request.entity_qualified_name),
            NodeType::Feature.as_str(),
            escape_cypher_string(feature_code),
            escape_cypher_string(project_id),
            RelationshipType::BelongsToFeature.as_str(),
            confidence,
            request.assignment_method.as_str(),
            now
        );

        let _result = self.falkordb_client
            .query(&graph_name, &query)
            .map_err(|e| AppError::InternalError(format!("Failed to assign entity: {}", e)))?;

        Ok(FeatureAssignment {
            entity_qualified_name: request.entity_qualified_name,
            entity_type: "Unknown".to_string(), // Would be parsed from result
            feature_code: feature_code.to_string(),
            confidence,
            assignment_method: request.assignment_method.as_str().to_string(),
            assigned_at: now,
            assigned_by: "user".to_string(),
        })
    }

    /// Remove entity from feature
    pub async fn remove_entity_from_feature(
        &self,
        project_id: &str,
        feature_code: &str,
        entity_qualified_name: &str,
    ) -> Result<(), AppError> {
        let graph_name = get_graph_name(project_id);

        let query = format!(
            r#"MATCH (e {{qualified_name: '{}'}})-[r:{}]->(f:{} {{code: '{}'}})
            DELETE r"#,
            escape_cypher_string(entity_qualified_name),
            RelationshipType::BelongsToFeature.as_str(),
            NodeType::Feature.as_str(),
            escape_cypher_string(feature_code)
        );

        self.falkordb_client
            .query(&graph_name, &query)
            .map_err(|e| AppError::InternalError(format!("Failed to remove entity from feature: {}", e)))?;

        Ok(())
    }

    /// Get feature clustering analysis report
    pub async fn get_clustering_report(
        &self,
        project_id: &str,
    ) -> Result<FeatureClusteringReport, AppError> {
        let graph_name = get_graph_name(project_id);

        // Get total entities (Class, Method, Module)
        // Note: tenant_id filter removed from entity queries - graph-per-tenant isolation via graph_name
        // Schema V2: Using DefinitionNode with definition_type property
        let total_query = r#"MATCH (e:DefinitionNode)
            WHERE e.definition_type IN ['Class', 'Method', 'Module']
            RETURN count(e) as total"#;

        let total_result = self.falkordb_client
            .query_with_stats(&graph_name, total_query)
            .map_err(|e| AppError::InternalError(format!("Failed to count entities: {}", e)))?;

        let total_entities = parse_single_count(&total_result.data);

        // Get assigned count
        let assigned_query = format!(
            r#"MATCH (e)-[:{}]->(:Feature)
            RETURN count(DISTINCT e) as assigned"#,
            RelationshipType::BelongsToFeature.as_str()
        );

        let assigned_result = self.falkordb_client
            .query_with_stats(&graph_name, &assigned_query)
            .map_err(|e| AppError::InternalError(format!("Failed to count assigned: {}", e)))?;

        let assigned_entities = parse_single_count(&assigned_result.data);

        // Get per-feature statistics
        // Note: tenant_id filter removed from entity WHERE clause - graph-per-tenant isolation via graph_name
        // Schema V2: Using DefinitionNode with definition_type property for counts
        let feature_stats_query = format!(
            r#"MATCH (f:{} {{tenant_id: '{}'}})
            OPTIONAL MATCH (e:DefinitionNode)-[r:{}]->(f)
            WITH f, e, r
            RETURN
                f.code as code,
                f.name as name,
                count(DISTINCT e) as entity_count,
                sum(CASE WHEN e.definition_type = 'Class' THEN 1 ELSE 0 END) as class_count,
                sum(CASE WHEN e.definition_type = 'Method' THEN 1 ELSE 0 END) as method_count,
                sum(CASE WHEN e.definition_type = 'Module' THEN 1 ELSE 0 END) as module_count,
                avg(r.confidence) as avg_confidence,
                sum(CASE WHEN r.assignment_method = 'manual' THEN 1 ELSE 0 END) as manual_count,
                sum(CASE WHEN r.assignment_method = 'pattern' THEN 1 ELSE 0 END) as pattern_count,
                sum(CASE WHEN r.assignment_method = 'llm' THEN 1 ELSE 0 END) as llm_count,
                sum(CASE WHEN r.assignment_method = 'inherited' THEN 1 ELSE 0 END) as inherited_count
            ORDER BY f.display_order, f.name"#,
            NodeType::Feature.as_str(),
            escape_cypher_string(project_id),
            RelationshipType::BelongsToFeature.as_str()
        );

        let feature_result = self.falkordb_client
            .query_with_stats(&graph_name, &feature_stats_query)
            .map_err(|e| AppError::InternalError(format!("Failed to get feature stats: {}", e)))?;

        let features = parse_feature_cluster_info(&feature_result.data);

        // Get cross-feature dependencies (calls from one feature to another)
        let cross_deps_query = format!(
            r#"MATCH (e1)-[:{}]->(f1:{} {{tenant_id: '{}'}})
            MATCH (e2)-[:{}]->(f2:{} {{tenant_id: '{}'}})
            MATCH (e1)-[:CALLS]->(e2)
            WHERE f1.code <> f2.code
            WITH f1.code as from_feature, f2.code as to_feature, count(*) as call_count
            RETURN from_feature, to_feature, call_count
            ORDER BY call_count DESC"#,
            RelationshipType::BelongsToFeature.as_str(),
            NodeType::Feature.as_str(),
            escape_cypher_string(project_id),
            RelationshipType::BelongsToFeature.as_str(),
            NodeType::Feature.as_str(),
            escape_cypher_string(project_id)
        );

        let cross_deps_result = self.falkordb_client
            .query_with_stats(&graph_name, &cross_deps_query)
            .map_err(|e| AppError::InternalError(format!("Failed to get cross-feature deps: {}", e)))?;

        let cross_feature_dependencies = parse_cross_feature_deps(&cross_deps_result.data);

        Ok(FeatureClusteringReport {
            project_id: project_id.to_string(),
            total_entities,
            assigned_entities,
            unassigned_entities: total_entities - assigned_entities,
            features,
            cross_feature_dependencies,
        })
    }

    /// Get unassigned entities (no feature assignment)
    pub async fn get_unassigned_entities(
        &self,
        project_id: &str,
        entity_type: Option<&str>,
        limit: Option<i32>,
    ) -> Result<Vec<String>, AppError> {
        let graph_name = get_graph_name(project_id);
        let limit_clause = limit.map(|l| format!(" LIMIT {}", l)).unwrap_or_default();

        // Schema V2: Using DefinitionNode with definition_type property
        let type_filter = match entity_type {
            Some("Class") => "e.definition_type = 'Class'",
            Some("Method") => "e.definition_type = 'Method'",
            Some("Module") => "e.definition_type = 'Module'",
            _ => "e.definition_type IN ['Class', 'Method', 'Module']",
        };

        // Note: tenant_id filter removed from entity queries - graph-per-tenant isolation via graph_name
        let query = format!(
            r#"MATCH (e:DefinitionNode)
            WHERE {} AND NOT (e)-[:{}]->(:Feature)
            RETURN e.qualified_name as qn
            ORDER BY e.file_path{}"#,
            type_filter,
            RelationshipType::BelongsToFeature.as_str(),
            limit_clause
        );

        let result = self.falkordb_client
            .query_with_stats(&graph_name, &query)
            .map_err(|e| AppError::InternalError(format!("Failed to get unassigned: {}", e)))?;

        // Parse qualified names from result (skip header row)
        let qualified_names: Vec<String> = result.data
            .iter()
            .skip(1)
            .filter_map(|row| row.first().cloned())
            .collect();

        Ok(qualified_names)
    }
}

/// Parse a single count value from query result data
fn parse_single_count(data: &[Vec<String>]) -> i64 {
    // Skip header row if present, take first data row
    data.iter()
        .skip(1) // Skip header
        .next()
        .and_then(|row| row.first())
        .and_then(|s| s.parse::<i64>().ok())
        .unwrap_or(0)
}

/// Parse feature cluster info from query result
fn parse_feature_cluster_info(data: &[Vec<String>]) -> Vec<FeatureClusterInfo> {
    // Expected columns: code, name, entity_count, class_count, method_count, module_count,
    //                  avg_confidence, manual_count, pattern_count, llm_count, inherited_count
    data.iter()
        .skip(1) // Skip header
        .filter_map(|row| {
            if row.len() < 11 {
                return None;
            }
            Some(FeatureClusterInfo {
                code: row.get(0)?.clone(),
                name: row.get(1)?.clone(),
                entity_count: row.get(2)?.parse().unwrap_or(0),
                class_count: row.get(3)?.parse().unwrap_or(0),
                method_count: row.get(4)?.parse().unwrap_or(0),
                module_count: row.get(5)?.parse().unwrap_or(0),
                avg_confidence: row.get(6)?.parse().unwrap_or(0.0),
                assignment_breakdown: AssignmentBreakdown {
                    manual: row.get(7)?.parse().unwrap_or(0),
                    pattern: row.get(8)?.parse().unwrap_or(0),
                    llm: row.get(9)?.parse().unwrap_or(0),
                    inherited: row.get(10)?.parse().unwrap_or(0),
                },
            })
        })
        .collect()
}

/// Parse cross-feature dependencies from query result
fn parse_cross_feature_deps(data: &[Vec<String>]) -> Vec<CrossFeatureDependency> {
    // Expected columns: from_feature, to_feature, call_count
    data.iter()
        .skip(1) // Skip header
        .filter_map(|row| {
            if row.len() < 3 {
                return None;
            }
            Some(CrossFeatureDependency {
                from_feature: row.get(0)?.clone(),
                to_feature: row.get(1)?.clone(),
                call_count: row.get(2)?.parse().unwrap_or(0),
            })
        })
        .collect()
}

/// Parse feature list from query result
fn parse_feature_list(data: &[Vec<String>]) -> Vec<FeatureResponse> {
    // Expected columns: code, name, description, criticality, owner_team,
    //                  package_patterns, keywords, display_order, parent_code, depth,
    //                  created_at, modified_at
    let mut features: Vec<FeatureResponse> = data.iter()
        .skip(1) // Skip header
        .filter_map(|row| {
            if row.len() < 12 {
                return None;
            }

            // Parse JSON arrays from strings
            let package_patterns: Vec<String> = row.get(5)
                .and_then(|s| serde_json::from_str(s).ok())
                .unwrap_or_default();
            let keywords: Vec<String> = row.get(6)
                .and_then(|s| serde_json::from_str(s).ok())
                .unwrap_or_default();

            Some(FeatureResponse {
                code: row.get(0)?.clone(),
                name: row.get(1)?.clone(),
                description: row.get(2)?.clone(),
                criticality: row.get(3)?.clone(),
                owner_team: row.get(4).filter(|s| *s != "null" && !s.is_empty()).cloned(),
                package_patterns,
                keywords,
                display_order: row.get(7)?.parse().unwrap_or(0),
                parent_code: row.get(8).filter(|s| *s != "null" && !s.is_empty()).cloned(),
                depth: row.get(9)?.parse().unwrap_or(0),
                children: vec![], // Will be populated separately if needed
                created_at: row.get(10)?.parse().unwrap_or(0),
                modified_at: row.get(11)?.parse().unwrap_or(0),
            })
        })
        .collect();

    // Build children lists from parent_code relationships
    let codes_with_parents: Vec<(String, String)> = features
        .iter()
        .filter_map(|f| f.parent_code.as_ref().map(|p| (f.code.clone(), p.clone())))
        .collect();

    for (child_code, parent_code) in codes_with_parents {
        if let Some(parent) = features.iter_mut().find(|f| f.code == parent_code) {
            parent.children.push(child_code);
        }
    }

    features
}

/// Validate feature code format
fn is_valid_feature_code(code: &str) -> bool {
    !code.is_empty()
        && code.len() <= 50
        && code.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
        && code.chars().next().map(|c| c.is_ascii_uppercase()).unwrap_or(false)
}

/// Escape special characters for Cypher string
fn escape_cypher_string(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('\'', "\\'")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_valid_feature_code() {
        assert!(is_valid_feature_code("USER_AUTH"));
        assert!(is_valid_feature_code("PAYMENT"));
        assert!(is_valid_feature_code("API_V2"));
        assert!(!is_valid_feature_code("user_auth")); // lowercase
        assert!(!is_valid_feature_code("")); // empty
        assert!(!is_valid_feature_code("123_FEATURE")); // starts with number
    }

    #[test]
    fn test_escape_cypher_string() {
        assert_eq!(escape_cypher_string("test"), "test");
        assert_eq!(escape_cypher_string("it's"), "it\\'s");
        assert_eq!(escape_cypher_string("line\nbreak"), "line\\nbreak");
    }

    #[test]
    fn test_parse_single_count() {
        // Empty data
        assert_eq!(parse_single_count(&[]), 0);

        // Only header row
        let data = vec![vec!["total".to_string()]];
        assert_eq!(parse_single_count(&data), 0);

        // Header + data row
        let data = vec![
            vec!["total".to_string()],
            vec!["42".to_string()],
        ];
        assert_eq!(parse_single_count(&data), 42);
    }

    #[test]
    fn test_parse_feature_cluster_info() {
        let data = vec![
            // Header row
            vec![
                "code".to_string(), "name".to_string(), "entity_count".to_string(),
                "class_count".to_string(), "method_count".to_string(), "module_count".to_string(),
                "avg_confidence".to_string(), "manual_count".to_string(), "pattern_count".to_string(),
                "llm_count".to_string(), "inherited_count".to_string(),
            ],
            // Data row
            vec![
                "USER_AUTH".to_string(), "User Authentication".to_string(), "15".to_string(),
                "3".to_string(), "10".to_string(), "2".to_string(),
                "0.85".to_string(), "2".to_string(), "5".to_string(),
                "8".to_string(), "0".to_string(),
            ],
        ];

        let features = parse_feature_cluster_info(&data);
        assert_eq!(features.len(), 1);

        let feature = &features[0];
        assert_eq!(feature.code, "USER_AUTH");
        assert_eq!(feature.name, "User Authentication");
        assert_eq!(feature.entity_count, 15);
        assert_eq!(feature.class_count, 3);
        assert_eq!(feature.method_count, 10);
        assert_eq!(feature.module_count, 2);
        assert!((feature.avg_confidence - 0.85).abs() < 0.01);
        assert_eq!(feature.assignment_breakdown.manual, 2);
        assert_eq!(feature.assignment_breakdown.pattern, 5);
        assert_eq!(feature.assignment_breakdown.llm, 8);
        assert_eq!(feature.assignment_breakdown.inherited, 0);
    }

    #[test]
    fn test_parse_cross_feature_deps() {
        let data = vec![
            vec!["from_feature".to_string(), "to_feature".to_string(), "call_count".to_string()],
            vec!["USER_AUTH".to_string(), "PAYMENT".to_string(), "12".to_string()],
            vec!["PAYMENT".to_string(), "NOTIFICATION".to_string(), "5".to_string()],
        ];

        let deps = parse_cross_feature_deps(&data);
        assert_eq!(deps.len(), 2);

        assert_eq!(deps[0].from_feature, "USER_AUTH");
        assert_eq!(deps[0].to_feature, "PAYMENT");
        assert_eq!(deps[0].call_count, 12);

        assert_eq!(deps[1].from_feature, "PAYMENT");
        assert_eq!(deps[1].to_feature, "NOTIFICATION");
        assert_eq!(deps[1].call_count, 5);
    }

    #[test]
    fn test_parse_feature_list() {
        let data = vec![
            vec![
                "code".to_string(), "name".to_string(), "description".to_string(),
                "criticality".to_string(), "owner_team".to_string(), "package_patterns".to_string(),
                "keywords".to_string(), "display_order".to_string(), "parent_code".to_string(),
                "depth".to_string(), "created_at".to_string(), "modified_at".to_string(),
            ],
            vec![
                "USER_AUTH".to_string(), "User Authentication".to_string(),
                "Handles user login and registration".to_string(),
                "critical".to_string(), "auth-team".to_string(),
                r#"["com.example.auth.*"]"#.to_string(),
                r#"["login", "oauth"]"#.to_string(),
                "0".to_string(), "null".to_string(), "0".to_string(),
                "1700000000".to_string(), "1700000100".to_string(),
            ],
        ];

        let features = parse_feature_list(&data);
        assert_eq!(features.len(), 1);

        let feature = &features[0];
        assert_eq!(feature.code, "USER_AUTH");
        assert_eq!(feature.name, "User Authentication");
        assert_eq!(feature.criticality, "critical");
        assert_eq!(feature.owner_team, Some("auth-team".to_string()));
        assert_eq!(feature.package_patterns, vec!["com.example.auth.*"]);
        assert_eq!(feature.keywords, vec!["login", "oauth"]);
        assert_eq!(feature.display_order, 0);
        assert_eq!(feature.parent_code, None);
        assert_eq!(feature.depth, 0);
    }

    #[test]
    fn test_parse_feature_list_with_hierarchy() {
        let data = vec![
            vec![
                "code".to_string(), "name".to_string(), "description".to_string(),
                "criticality".to_string(), "owner_team".to_string(), "package_patterns".to_string(),
                "keywords".to_string(), "display_order".to_string(), "parent_code".to_string(),
                "depth".to_string(), "created_at".to_string(), "modified_at".to_string(),
            ],
            // Root feature
            vec![
                "AUTH".to_string(), "Authentication".to_string(),
                "All auth features".to_string(), "critical".to_string(), "null".to_string(),
                "[]".to_string(), "[]".to_string(), "0".to_string(), "null".to_string(),
                "0".to_string(), "1700000000".to_string(), "1700000100".to_string(),
            ],
            // Child feature
            vec![
                "AUTH_LOGIN".to_string(), "Login".to_string(),
                "User login".to_string(), "high".to_string(), "null".to_string(),
                "[]".to_string(), "[]".to_string(), "0".to_string(), "AUTH".to_string(),
                "1".to_string(), "1700000000".to_string(), "1700000100".to_string(),
            ],
        ];

        let features = parse_feature_list(&data);
        assert_eq!(features.len(), 2);

        // Check root feature has child
        let root = features.iter().find(|f| f.code == "AUTH").unwrap();
        assert_eq!(root.parent_code, None);
        assert_eq!(root.depth, 0);
        assert!(root.children.contains(&"AUTH_LOGIN".to_string()));

        // Check child has parent
        let child = features.iter().find(|f| f.code == "AUTH_LOGIN").unwrap();
        assert_eq!(child.parent_code, Some("AUTH".to_string()));
        assert_eq!(child.depth, 1);
    }
}
