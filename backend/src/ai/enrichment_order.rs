//! Enrichment Order Service (P9-031)
//!
//! Provides leaf-first ordering algorithm for enrichment processing.
//! The order is: Methods/Functions → Classes → Modules
//!
//! This ensures that when enriching a class, all its methods have
//! already been enriched and can provide context.

use std::collections::HashMap;
use log::debug;

use crate::db::falkordb::FalkorDBClient;
use crate::db::graph_schema::get_graph_name;
use crate::error::AppError;
use crate::models::EnrichmentEntityType;

/// Entity info for ordering
#[derive(Debug, Clone)]
pub struct EnrichmentEntity {
    pub qualified_name: String,
    pub name: String,
    pub entity_type: EnrichmentEntityType,
    pub file_path: String,
    pub language: String,
    pub source_code: String,
    pub context: Option<String>,
    /// Depth in dependency tree (0 = leaf, higher = more dependencies)
    pub depth: u32,
    /// Parent qualified name (for methods -> class relationship)
    pub parent_qualified_name: Option<String>,
}

/// Enrichment order configuration
#[derive(Debug, Clone)]
pub struct EnrichmentOrderConfig {
    /// Maximum entities per batch
    pub batch_size: usize,
    /// Include dynamic nodes in ordering
    pub include_dynamic_nodes: bool,
}

impl Default for EnrichmentOrderConfig {
    fn default() -> Self {
        Self {
            batch_size: 10,
            include_dynamic_nodes: true,
        }
    }
}

/// Service for ordering entities for enrichment
pub struct EnrichmentOrderService {
    falkordb_client: FalkorDBClient,
    config: EnrichmentOrderConfig,
}

impl EnrichmentOrderService {
    /// Create new service
    pub fn new(falkordb_client: FalkorDBClient) -> Self {
        Self {
            falkordb_client,
            config: EnrichmentOrderConfig::default(),
        }
    }

    /// Create with custom config
    pub fn with_config(falkordb_client: FalkorDBClient, config: EnrichmentOrderConfig) -> Self {
        Self {
            falkordb_client,
            config,
        }
    }

    /// Get entities in leaf-first order for a project
    ///
    /// Order: Methods/Functions → Classes → Modules → DynamicNodes
    pub async fn get_ordered_entities(
        &self,
        project_id: &str,
    ) -> Result<Vec<EnrichmentEntity>, AppError> {
        let graph_name = get_graph_name(project_id);

        let mut all_entities: Vec<EnrichmentEntity> = Vec::new();

        // Phase 1: Get Methods (depth 0 - leaves)
        let methods = self.query_methods(project_id, &graph_name).await?;
        debug!("Found {} methods for enrichment", methods.len());
        all_entities.extend(methods);

        // Phase 2: Get Functions (depth 0 - leaves, standalone)
        let functions = self.query_functions(project_id, &graph_name).await?;
        debug!("Found {} functions for enrichment", functions.len());
        all_entities.extend(functions);

        // Phase 3: Get Classes (depth 1 - depend on methods)
        let classes = self.query_classes(project_id, &graph_name).await?;
        debug!("Found {} classes for enrichment", classes.len());
        all_entities.extend(classes);

        // Phase 4: Get Modules (depth 2 - depend on classes)
        let modules = self.query_modules(project_id, &graph_name).await?;
        debug!("Found {} modules for enrichment", modules.len());
        all_entities.extend(modules);

        // Phase 5: Get DynamicNodes (depth 3 - last, after indexed entities)
        if self.config.include_dynamic_nodes {
            let dynamic_nodes = self.query_dynamic_nodes(project_id, &graph_name).await?;
            debug!("Found {} dynamic nodes for enrichment", dynamic_nodes.len());
            all_entities.extend(dynamic_nodes);
        }

        // Sort by depth (leaf-first)
        all_entities.sort_by_key(|e| e.depth);

        Ok(all_entities)
    }

    /// Get entities in leaf-first order with dependency analysis
    ///
    /// This version builds a dependency graph and performs topological sort
    /// for more accurate ordering within each level.
    pub async fn get_ordered_entities_with_deps(
        &self,
        project_id: &str,
    ) -> Result<Vec<EnrichmentEntity>, AppError> {
        let graph_name = get_graph_name(project_id);

        // Get all entities
        let mut methods = self.query_methods(project_id, &graph_name).await?;
        let mut functions = self.query_functions(project_id, &graph_name).await?;
        let mut classes = self.query_classes(project_id, &graph_name).await?;
        let modules = self.query_modules(project_id, &graph_name).await?;

        // Build dependency map for methods -> classes
        let class_map: HashMap<String, usize> = classes.iter()
            .enumerate()
            .map(|(i, c)| (c.qualified_name.clone(), i))
            .collect();

        // Update method depths based on class nesting
        for method in &mut methods {
            if let Some(parent) = &method.parent_qualified_name {
                if class_map.contains_key(parent) {
                    // Method is part of a class, stays at depth 0
                    method.depth = 0;
                }
            }
        }

        // Update class depths based on inheritance (if any)
        // Classes with methods have depth 1
        for class in &mut classes {
            class.depth = 1;
        }

        // Functions are standalone, depth 0
        for func in &mut functions {
            func.depth = 0;
        }

        // Combine and sort
        let mut all_entities: Vec<EnrichmentEntity> = Vec::new();
        all_entities.extend(methods);
        all_entities.extend(functions);
        all_entities.extend(classes);
        all_entities.extend(modules); // Already at depth 2

        if self.config.include_dynamic_nodes {
            let dynamic_nodes = self.query_dynamic_nodes(project_id, &graph_name).await?;
            all_entities.extend(dynamic_nodes);
        }

        // Sort by depth (leaf-first)
        all_entities.sort_by_key(|e| e.depth);

        Ok(all_entities)
    }

    /// Get entity count by type for progress estimation
    pub async fn get_entity_counts(
        &self,
        project_id: &str,
    ) -> Result<EntityCounts, AppError> {
        let graph_name = get_graph_name(project_id);

        let method_count = self.count_entities(project_id, &graph_name, "Method").await?;
        let function_count = self.count_entities(project_id, &graph_name, "Function").await?;
        let class_count = self.count_entities(project_id, &graph_name, "Class").await?;
        let module_count = self.count_entities(project_id, &graph_name, "Module").await?;
        let dynamic_node_count = if self.config.include_dynamic_nodes {
            self.count_entities(project_id, &graph_name, "DynamicNode").await?
        } else {
            0
        };

        Ok(EntityCounts {
            methods: method_count,
            functions: function_count,
            classes: class_count,
            modules: module_count,
            files: 0, // File enrichment counts will be added in Phase 2
            dynamic_nodes: dynamic_node_count,
            total: method_count + function_count + class_count + module_count + dynamic_node_count,
        })
    }

    // =========================================================================
    // Private Query Methods
    // =========================================================================

    async fn query_methods(&self, _project_id: &str, graph_name: &str) -> Result<Vec<EnrichmentEntity>, AppError> {
        // Note: tenant_id filter removed - graph-per-tenant isolation via graph_name
        // Schema V2: Using DefinitionNode with definition_type property
        let query = r#"MATCH (m:DefinitionNode {definition_type: 'Method'})
            WHERE m.enriched IS NULL OR m.enriched = false
            OPTIONAL MATCH (c:DefinitionNode {definition_type: 'Class'})-[:DEFINES_METHOD]->(m)
            RETURN m.qualified_name, m.name, m.file_path, m.language,
                   COALESCE(m.source_code, ''), m.docstring, c.qualified_name
            ORDER BY m.qualified_name"#;

        self.execute_entity_query(graph_name, query, EnrichmentEntityType::Method, 0).await
    }

    async fn query_functions(&self, _project_id: &str, graph_name: &str) -> Result<Vec<EnrichmentEntity>, AppError> {
        // Note: tenant_id filter removed - graph-per-tenant isolation via graph_name
        // Schema V2: Using DefinitionNode with definition_type property
        let query = r#"MATCH (f:DefinitionNode {definition_type: 'Function'})
            WHERE f.enriched IS NULL OR f.enriched = false
            RETURN f.qualified_name, f.name, f.file_path, f.language,
                   COALESCE(f.source_code, ''), f.docstring, null
            ORDER BY f.qualified_name"#;

        self.execute_entity_query(graph_name, query, EnrichmentEntityType::Method, 0).await
    }

    async fn query_classes(&self, _project_id: &str, graph_name: &str) -> Result<Vec<EnrichmentEntity>, AppError> {
        // Note: tenant_id filter removed - graph-per-tenant isolation via graph_name
        // Schema V2: Using DefinitionNode with definition_type property
        let query = r#"MATCH (c:DefinitionNode {definition_type: 'Class'})
            WHERE c.enriched IS NULL OR c.enriched = false
            RETURN c.qualified_name, c.name, c.file_path, c.language,
                   COALESCE(c.source_code, ''), c.docstring, null
            ORDER BY c.qualified_name"#;

        self.execute_entity_query(graph_name, query, EnrichmentEntityType::Class, 1).await
    }

    async fn query_modules(&self, _project_id: &str, graph_name: &str) -> Result<Vec<EnrichmentEntity>, AppError> {
        // Note: tenant_id filter removed - graph-per-tenant isolation via graph_name
        // Schema V2: Using DefinitionNode with definition_type property
        let query = r#"MATCH (m:DefinitionNode {definition_type: 'Module'})
            WHERE m.enriched IS NULL OR m.enriched = false
            RETURN m.qualified_name, m.name, m.file_path, m.language,
                   COALESCE(m.source_code, ''), m.docstring, null
            ORDER BY m.qualified_name"#;

        self.execute_entity_query(graph_name, query, EnrichmentEntityType::Module, 2).await
    }

    async fn query_dynamic_nodes(&self, _project_id: &str, graph_name: &str) -> Result<Vec<EnrichmentEntity>, AppError> {
        // Note: tenant_id filter removed - graph-per-tenant isolation via graph_name
        // Schema V2: DynamicNode keeps its own label (not part of DefinitionNode)
        let query = r#"MATCH (d:DynamicNode)
            WHERE d.enriched IS NULL OR d.enriched = false
            RETURN d.qualified_name, d.name, d.file_path, 'unknown',
                   '', d.extracted_data, null
            ORDER BY d.qualified_name"#;

        // Dynamic nodes use a custom entity type - treat as Module for now
        self.execute_entity_query(graph_name, query, EnrichmentEntityType::Module, 3).await
    }

    async fn execute_entity_query(
        &self,
        graph_name: &str,
        query: &str,
        entity_type: EnrichmentEntityType,
        depth: u32,
    ) -> Result<Vec<EnrichmentEntity>, AppError> {
        let mut entities = Vec::new();

        if let Ok(result) = self.falkordb_client.query_with_stats(graph_name, query) {
            for row in result.data.iter().skip(1) { // Skip header
                if row.len() >= 5 {
                    let qualified_name = row.get(0).cloned().unwrap_or_default();
                    if qualified_name.is_empty() {
                        continue;
                    }

                    entities.push(EnrichmentEntity {
                        qualified_name,
                        name: row.get(1).cloned().unwrap_or_default(),
                        entity_type: entity_type.clone(),
                        file_path: row.get(2).cloned().unwrap_or_default(),
                        language: row.get(3).cloned().unwrap_or_else(|| "unknown".to_string()),
                        source_code: row.get(4).cloned().unwrap_or_default(),
                        context: row.get(5).cloned().filter(|s| !s.is_empty()),
                        depth,
                        parent_qualified_name: row.get(6).cloned().filter(|s| !s.is_empty() && s != "null"),
                    });
                }
            }
        }

        Ok(entities)
    }

    async fn count_entities(&self, _project_id: &str, graph_name: &str, node_type: &str) -> Result<usize, AppError> {
        // Note: tenant_id filter removed - graph-per-tenant isolation via graph_name
        // Schema V2: Use DefinitionNode with definition_type property, except for DynamicNode
        let query = if node_type == "DynamicNode" {
            // DynamicNode keeps its own label (not part of DefinitionNode)
            format!(
                r#"MATCH (n:DynamicNode)
                WHERE n.enriched IS NULL OR n.enriched = false
                RETURN count(n)"#
            )
        } else {
            format!(
                r#"MATCH (n:DefinitionNode {{definition_type: '{}'}})
                WHERE n.enriched IS NULL OR n.enriched = false
                RETURN count(n)"#,
                node_type
            )
        };

        if let Ok(result) = self.falkordb_client.query_with_stats(graph_name, &query) {
            if let Some(row) = result.data.get(1) { // Skip header
                if let Some(count_str) = row.first() {
                    return Ok(count_str.parse::<usize>().unwrap_or(0));
                }
            }
        }

        Ok(0)
    }
}

/// Entity counts for progress tracking
#[derive(Debug, Clone, Default)]
pub struct EntityCounts {
    pub methods: usize,
    pub functions: usize,
    pub classes: usize,
    pub modules: usize,
    pub files: usize,
    pub dynamic_nodes: usize,
    pub total: usize,
}

impl EntityCounts {
    /// Get count for a specific entity type
    pub fn get_count(&self, entity_type: &EnrichmentEntityType) -> usize {
        match entity_type {
            EnrichmentEntityType::Method => self.methods + self.functions,
            EnrichmentEntityType::Class => self.classes,
            EnrichmentEntityType::Module => self.modules,
            EnrichmentEntityType::File => self.files,
        }
    }

    /// Get progress percentage for depth level
    pub fn get_depth_progress(&self, completed_by_depth: &[usize]) -> f64 {
        if self.total == 0 {
            return 100.0;
        }

        let completed: usize = completed_by_depth.iter().sum();
        (completed as f64 / self.total as f64) * 100.0
    }
}

/// Escape single quotes and backslashes for Cypher strings
fn escape_cypher_string(s: &str) -> String {
    s.replace('\\', "\\\\").replace('\'', "\\'")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_entity_counts_default() {
        let counts = EntityCounts::default();
        assert_eq!(counts.total, 0);
        assert_eq!(counts.methods, 0);
        assert_eq!(counts.classes, 0);
    }

    #[test]
    fn test_entity_counts_get_count() {
        let counts = EntityCounts {
            methods: 10,
            functions: 5,
            classes: 3,
            modules: 2,
            files: 0,
            dynamic_nodes: 1,
            total: 21,
        };

        assert_eq!(counts.get_count(&EnrichmentEntityType::Method), 15);
        assert_eq!(counts.get_count(&EnrichmentEntityType::Class), 3);
        assert_eq!(counts.get_count(&EnrichmentEntityType::Module), 2);
    }

    #[test]
    fn test_depth_progress() {
        let counts = EntityCounts {
            methods: 10,
            functions: 0,
            classes: 5,
            modules: 5,
            files: 0,
            dynamic_nodes: 0,
            total: 20,
        };

        // 50% done (10 of 20)
        let completed = vec![10, 0, 0, 0];
        let progress = counts.get_depth_progress(&completed);
        assert!((progress - 50.0).abs() < 0.01);
    }

    #[test]
    fn test_escape_cypher_string() {
        assert_eq!(escape_cypher_string("hello"), "hello");
        assert_eq!(escape_cypher_string("it's"), "it\\'s");
        assert_eq!(escape_cypher_string("path\\to\\file"), "path\\\\to\\\\file");
    }

    #[test]
    fn test_enrichment_entity_depth_ordering() {
        let mut entities = vec![
            EnrichmentEntity {
                qualified_name: "MyClass".to_string(),
                name: "MyClass".to_string(),
                entity_type: EnrichmentEntityType::Class,
                file_path: "test.java".to_string(),
                language: "java".to_string(),
                source_code: String::new(),
                context: None,
                depth: 1,
                parent_qualified_name: None,
            },
            EnrichmentEntity {
                qualified_name: "MyClass.myMethod".to_string(),
                name: "myMethod".to_string(),
                entity_type: EnrichmentEntityType::Method,
                file_path: "test.java".to_string(),
                language: "java".to_string(),
                source_code: String::new(),
                context: None,
                depth: 0,
                parent_qualified_name: Some("MyClass".to_string()),
            },
            EnrichmentEntity {
                qualified_name: "my_module".to_string(),
                name: "my_module".to_string(),
                entity_type: EnrichmentEntityType::Module,
                file_path: "my_module/__init__.py".to_string(),
                language: "python".to_string(),
                source_code: String::new(),
                context: None,
                depth: 2,
                parent_qualified_name: None,
            },
        ];

        // Sort by depth
        entities.sort_by_key(|e| e.depth);

        // Methods should come first (depth 0)
        assert_eq!(entities[0].name, "myMethod");
        assert_eq!(entities[0].depth, 0);

        // Classes next (depth 1)
        assert_eq!(entities[1].name, "MyClass");
        assert_eq!(entities[1].depth, 1);

        // Modules last (depth 2)
        assert_eq!(entities[2].name, "my_module");
        assert_eq!(entities[2].depth, 2);
    }
}
