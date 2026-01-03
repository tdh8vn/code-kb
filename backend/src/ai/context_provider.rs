//! Extensible Context Provider System for Enrichment Templates
//!
//! This module provides a flexible way to build template context variables
//! for different entity types. Providers can query the graph database to
//! gather additional context (e.g., children summaries for Module enrichment).
//!
//! ## Usage in Templates
//! ```handlebars
//! {{entity_name}}          - from BaseContextProvider
//! {{children_classes}}     - from ChildrenContextProvider
//! {{children_summaries}}   - from ChildrenContextProvider
//! {{extends}}              - from RelationshipContextProvider
//! ```

use async_trait::async_trait;
use log::debug;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::Arc;

use crate::db::FalkorDBClient;
use crate::error::AppError;
use crate::indexing::property_value::escape_cypher_string;

// ============================================================================
// CONTEXT PROVIDER TRAIT
// ============================================================================

/// Input data for context providers
#[derive(Debug, Clone)]
pub struct ContextProviderInput {
    /// Project ID
    pub project_id: String,
    /// Entity type (Class, Method, Module, Function)
    pub entity_type: String,
    /// Entity name
    pub name: String,
    /// Fully qualified name
    pub qualified_name: String,
    /// File path
    pub file_path: String,
    /// Programming language
    pub language: String,
    /// Source code (may be empty for Module)
    pub source_code: Option<String>,
    /// Docstring/context
    pub docstring: Option<String>,
    /// Node classifications
    pub node_classifications: Vec<String>,
}

/// Trait for providing context variables to enrichment templates
#[async_trait]
pub trait ContextProvider: Send + Sync {
    /// Returns the list of variable names this provider supplies
    fn provides(&self) -> Vec<&'static str>;

    /// Returns which entity types this provider applies to (empty = all)
    fn applies_to(&self) -> Vec<&'static str> {
        vec![] // Default: applies to all entity types
    }

    /// Resolve context variables for the given entity
    async fn resolve(
        &self,
        input: &ContextProviderInput,
        graph_client: &FalkorDBClient,
    ) -> Result<HashMap<String, Value>, AppError>;
}

// ============================================================================
// CONTEXT PROVIDER REGISTRY
// ============================================================================

/// Registry that manages all context providers
pub struct ContextProviderRegistry {
    providers: Vec<Arc<dyn ContextProvider>>,
}

impl ContextProviderRegistry {
    /// Create a new registry with default providers
    pub fn new() -> Self {
        let mut registry = Self {
            providers: Vec::new(),
        };

        // Register built-in providers
        registry.register(Arc::new(BaseContextProvider));
        registry.register(Arc::new(ChildrenContextProvider));

        registry
    }

    /// Register a custom context provider
    pub fn register(&mut self, provider: Arc<dyn ContextProvider>) {
        self.providers.push(provider);
    }

    /// Build complete context by running all applicable providers
    pub async fn build_context(
        &self,
        input: &ContextProviderInput,
        graph_client: &FalkorDBClient,
        base_context: Value, // Existing context (system_prompt, features, etc.)
    ) -> Result<Value, AppError> {
        let mut context = base_context.as_object()
            .cloned()
            .unwrap_or_default();

        for provider in &self.providers {
            // Check if provider applies to this entity type
            let applies_to = provider.applies_to();
            if !applies_to.is_empty() && !applies_to.contains(&input.entity_type.as_str()) {
                continue;
            }

            // Resolve context variables from this provider
            match provider.resolve(input, graph_client).await {
                Ok(vars) => {
                    for (key, value) in vars {
                        context.insert(key, value);
                    }
                }
                Err(e) => {
                    debug!("Context provider error (non-fatal): {:?}", e);
                    // Continue with other providers
                }
            }
        }

        Ok(Value::Object(context))
    }

    /// List all available context variables
    pub fn list_variables(&self) -> Vec<(&'static str, Vec<&'static str>)> {
        self.providers
            .iter()
            .flat_map(|p| {
                let applies = if p.applies_to().is_empty() {
                    vec!["all"]
                } else {
                    p.applies_to()
                };
                p.provides().into_iter().map(move |v| (v, applies.clone()))
            })
            .collect()
    }
}

impl Default for ContextProviderRegistry {
    fn default() -> Self {
        Self::new()
    }
}

// ============================================================================
// BASE CONTEXT PROVIDER
// ============================================================================

/// Provides basic entity context variables
pub struct BaseContextProvider;

#[async_trait]
impl ContextProvider for BaseContextProvider {
    fn provides(&self) -> Vec<&'static str> {
        vec![
            "entity_name",
            "entity_type",
            "qualified_name",
            "file_path",
            "language",
            "source_code",
            "docstring",
            "node_classifications",
            "class_name",
            "method_name",
            "module_name",
            "markers",
        ]
    }

    async fn resolve(
        &self,
        input: &ContextProviderInput,
        _graph_client: &FalkorDBClient,
    ) -> Result<HashMap<String, Value>, AppError> {
        let mut vars = HashMap::new();

        vars.insert("entity_name".to_string(), json!(input.name));
        vars.insert("entity_type".to_string(), json!(input.entity_type));
        vars.insert("qualified_name".to_string(), json!(input.qualified_name));
        vars.insert("file_path".to_string(), json!(input.file_path));
        vars.insert("language".to_string(), json!(input.language));
        vars.insert("source_code".to_string(), json!(input.source_code.clone().unwrap_or_default()));
        vars.insert("docstring".to_string(), json!(input.docstring.clone().unwrap_or_default()));
        vars.insert("node_classifications".to_string(), json!(input.node_classifications));

        // Entity type specific names
        match input.entity_type.as_str() {
            "Class" => {
                vars.insert("class_name".to_string(), json!(input.name));
                vars.insert("method_name".to_string(), json!(""));
                vars.insert("module_name".to_string(), json!(""));
            }
            "Method" => {
                vars.insert("class_name".to_string(), json!(""));
                vars.insert("method_name".to_string(), json!(input.name));
                vars.insert("module_name".to_string(), json!(""));
            }
            "Module" => {
                vars.insert("class_name".to_string(), json!(""));
                vars.insert("method_name".to_string(), json!(""));
                vars.insert("module_name".to_string(), json!(input.name));
            }
            _ => {
                vars.insert("class_name".to_string(), json!(input.name));
                vars.insert("method_name".to_string(), json!(""));
                vars.insert("module_name".to_string(), json!(""));
            }
        }

        // Markers = node_classifications (for backwards compatibility)
        vars.insert("markers".to_string(), json!(input.node_classifications));

        Ok(vars)
    }
}

// ============================================================================
// CHILDREN CONTEXT PROVIDER (for Module)
// ============================================================================

/// Provides children context for Module entities
/// - children_classes: List of classes defined in this module
/// - children_summaries: Enrichment summaries of children
/// - exports: Public exports list
pub struct ChildrenContextProvider;

#[async_trait]
impl ContextProvider for ChildrenContextProvider {
    fn provides(&self) -> Vec<&'static str> {
        vec![
            "children_classes",
            "children_methods",
            "children_summaries",
            "exports",
        ]
    }

    fn applies_to(&self) -> Vec<&'static str> {
        vec!["Module"]
    }

    async fn resolve(
        &self,
        input: &ContextProviderInput,
        graph_client: &FalkorDBClient,
    ) -> Result<HashMap<String, Value>, AppError> {
        let mut vars = HashMap::new();
        let graph_name = format!("project_{}", input.project_id);

        // Build full FQN with project ID prefix (as stored in V2 schema)
        // The input.qualified_name has the project ID prefix stripped for template use,
        // but the graph stores the full FQN with prefix: "{project_id}.{qualified_name}"
        let full_fqn = format!("{}.{}", input.project_id, input.qualified_name);
        let escaped_fqn = escape_cypher_string(&full_fqn);

        // Query children classes and their summaries via DEFINES relationship
        let children_query = format!(
            r#"MATCH (m:DefinitionNode {{fqn: '{}'}})-[:DEFINES]->(c:DefinitionNode)
            WHERE c.definition_type IN ['Class', 'Interface', 'Enum']
            OPTIONAL MATCH (c)-[:HAS_SUMMARY_CHUNK]->(s:SummaryChunk)
            RETURN c.name AS name,
                   c.definition_type AS definition_type,
                   c.fqn AS fqn,
                   s.content AS summary
            ORDER BY c.definition_type, c.name"#,
            escaped_fqn
        );

        let mut children_classes: Vec<Value> = Vec::new();
        let mut children_summaries: Vec<Value> = Vec::new();
        let mut exports: Vec<String> = Vec::new();

        if let Ok(result) = graph_client.query_with_stats(&graph_name, &children_query) {
            // Skip header row (index 0)
            for row in result.data.iter().skip(1) {
                if row.len() >= 4 {
                    let name = row.get(0).cloned().unwrap_or_default();
                    let def_type = row.get(1).cloned().unwrap_or_else(|| "Class".to_string());
                    let fqn = row.get(2).cloned().unwrap_or_default();
                    let summary = row.get(3).cloned().filter(|s| !s.is_empty() && s != "NULL");

                    // Add to children_classes
                    children_classes.push(json!({
                        "name": name,
                        "definition_type": def_type,
                        "fqn": fqn,
                        "summary": summary.clone().unwrap_or_default(),
                    }));

                    // Add to exports
                    exports.push(format!("{} ({})", name, def_type));

                    // Add to children_summaries if enriched
                    if let Some(content) = summary {
                        children_summaries.push(json!({
                            "name": name,
                            "type": def_type,
                            "content": content,
                        }));
                    }
                }
            }
        }

        log::info!(
            "ChildrenContextProvider: Found {} classes, {} summaries for module {} (fqn: {})",
            children_classes.len(),
            children_summaries.len(),
            input.qualified_name,
            full_fqn
        );

        vars.insert("children_classes".to_string(), json!(children_classes));
        vars.insert("children_methods".to_string(), json!(Vec::<Value>::new())); // TODO: implement
        vars.insert("children_summaries".to_string(), json!(children_summaries));
        vars.insert("exports".to_string(), json!(exports.join(", ")));

        Ok(vars)
    }
}

// ============================================================================
// TESTS
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_registry_creation() {
        let registry = ContextProviderRegistry::new();
        let vars = registry.list_variables();

        // Should have variables from all providers
        assert!(vars.iter().any(|(v, _)| *v == "entity_name"));
        assert!(vars.iter().any(|(v, _)| *v == "children_classes"));
    }

    #[test]
    fn test_children_provider_applies_to_module() {
        let provider = ChildrenContextProvider;
        let applies = provider.applies_to();

        assert!(applies.contains(&"Module"));
        assert!(!applies.contains(&"Class"));
    }

    #[test]
    fn test_base_provider_applies_to_all() {
        let provider = BaseContextProvider;
        let applies = provider.applies_to();

        // Empty means applies to all
        assert!(applies.is_empty());
    }
}
