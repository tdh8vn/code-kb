//! Embedding Input Builder (P5-035)
//!
//! This module provides utilities for building embedding input text
//! from code entities, including custom enrichment data.
//!
//! When embedding generation (P4-003) is implemented, this module
//! will be used to prepare the text input for vector embedding.

use serde::{Deserialize, Serialize};

use crate::db::graph_schema::CustomEnrichmentProperties;

// ============================================================================
// EMBEDDING INPUT TYPES
// ============================================================================

/// Entity information for embedding input
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntityEmbeddingContext {
    /// Entity name
    pub name: String,
    /// Qualified name
    pub qualified_name: String,
    /// Entity type (Class, Method, Function, Module)
    pub entity_type: String,
    /// File path
    pub file_path: String,
    /// Programming language
    pub language: String,
    /// Source code (optional, may be truncated)
    pub source_code: Option<String>,
    /// Docstring or documentation
    pub docstring: Option<String>,
    /// Signature (for methods/functions)
    pub signature: Option<String>,
}

/// Standard enrichment data for embedding
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct StandardEnrichmentContext {
    /// Business purpose
    pub business_purpose: Option<String>,
    /// Summary
    pub summary: Option<String>,
    /// Architectural layer
    pub layer: Option<String>,
    /// Architectural role
    pub architectural_role: Option<String>,
    /// Logic steps (for methods)
    pub logic_steps: Option<Vec<String>>,
    /// Feature code
    pub feature_code: Option<String>,
}

/// Complete embedding input with all context
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmbeddingInput {
    /// Entity context
    pub entity: EntityEmbeddingContext,
    /// Standard enrichment (if available)
    pub standard_enrichment: Option<StandardEnrichmentContext>,
    /// Custom enrichment text (P5-035)
    pub custom_enrichment_text: Option<String>,
}

// ============================================================================
// EMBEDDING INPUT BUILDER
// ============================================================================

/// Builder for embedding input text
pub struct EmbeddingInputBuilder {
    entity: Option<EntityEmbeddingContext>,
    standard_enrichment: Option<StandardEnrichmentContext>,
    custom_enrichment_text: Option<String>,
    max_source_code_length: usize,
    include_source_code: bool,
}

impl Default for EmbeddingInputBuilder {
    fn default() -> Self {
        Self::new()
    }
}

impl EmbeddingInputBuilder {
    /// Create a new builder
    pub fn new() -> Self {
        Self {
            entity: None,
            standard_enrichment: None,
            custom_enrichment_text: None,
            max_source_code_length: 1000,
            include_source_code: true,
        }
    }

    /// Set entity context
    pub fn with_entity(mut self, entity: EntityEmbeddingContext) -> Self {
        self.entity = Some(entity);
        self
    }

    /// Set standard enrichment
    pub fn with_standard_enrichment(mut self, enrichment: StandardEnrichmentContext) -> Self {
        self.standard_enrichment = Some(enrichment);
        self
    }

    /// Set custom enrichment text (P5-035)
    pub fn with_custom_enrichment_text(mut self, text: String) -> Self {
        if !text.is_empty() {
            self.custom_enrichment_text = Some(text);
        }
        self
    }

    /// Set custom enrichment from properties
    pub fn with_custom_enrichment_properties(mut self, props: &CustomEnrichmentProperties) -> Self {
        if let Some(ref text) = props.custom_enrichment_text {
            if !text.is_empty() {
                self.custom_enrichment_text = Some(text.clone());
            }
        }
        self
    }

    /// Configure max source code length
    pub fn with_max_source_code_length(mut self, length: usize) -> Self {
        self.max_source_code_length = length;
        self
    }

    /// Configure whether to include source code
    pub fn with_include_source_code(mut self, include: bool) -> Self {
        self.include_source_code = include;
        self
    }

    /// Build the embedding input
    pub fn build(self) -> Result<EmbeddingInput, String> {
        let entity = self.entity.ok_or("Entity context is required")?;

        Ok(EmbeddingInput {
            entity,
            standard_enrichment: self.standard_enrichment,
            custom_enrichment_text: self.custom_enrichment_text,
        })
    }

    /// Build and generate text for embedding
    pub fn build_text(self) -> Result<String, String> {
        let input = self.build()?;
        Ok(generate_embedding_text(&input))
    }
}

// ============================================================================
// EMBEDDING TEXT GENERATION
// ============================================================================

/// Generate text for embedding from EmbeddingInput
///
/// The text is structured to optimize semantic similarity matching:
/// 1. Entity name and type (most important for matching)
/// 2. Summary and business purpose (semantic meaning)
/// 3. Standard enrichment context
/// 4. Custom enrichment text (P5-035)
/// 5. Source code (if enabled)
pub fn generate_embedding_text(input: &EmbeddingInput) -> String {
    let mut parts = Vec::new();

    // 1. Entity identification
    parts.push(format!(
        "{} {} in {}",
        input.entity.entity_type,
        input.entity.name,
        input.entity.language
    ));

    // 2. Signature (for methods/functions)
    if let Some(ref sig) = input.entity.signature {
        parts.push(sig.clone());
    }

    // 3. Docstring
    if let Some(ref doc) = input.entity.docstring {
        if !doc.is_empty() {
            parts.push(doc.clone());
        }
    }

    // 4. Standard enrichment
    if let Some(ref se) = input.standard_enrichment {
        if let Some(ref summary) = se.summary {
            parts.push(summary.clone());
        }
        if let Some(ref purpose) = se.business_purpose {
            parts.push(purpose.clone());
        }
        if let Some(ref layer) = se.layer {
            parts.push(format!("Layer: {}", layer));
        }
        if let Some(ref role) = se.architectural_role {
            parts.push(format!("Role: {}", role));
        }
        if let Some(ref steps) = se.logic_steps {
            if !steps.is_empty() {
                parts.push(format!("Steps: {}", steps.join("; ")));
            }
        }
        if let Some(ref feature) = se.feature_code {
            parts.push(format!("Feature: {}", feature));
        }
    }

    // 5. Custom enrichment text (P5-035)
    if let Some(ref custom) = input.custom_enrichment_text {
        if !custom.is_empty() {
            parts.push(custom.clone());
        }
    }

    // 6. Source code (limited)
    if let Some(ref code) = input.entity.source_code {
        if !code.is_empty() {
            // Truncate if needed
            let code_snippet = if code.len() > 500 {
                format!("{}...", &code[..500])
            } else {
                code.clone()
            };
            parts.push(code_snippet);
        }
    }

    // Join with separators
    parts.join(" | ")
}

/// Generate embedding text for a class
pub fn generate_class_embedding_text(
    name: &str,
    qualified_name: &str,
    language: &str,
    source_code: Option<&str>,
    docstring: Option<&str>,
    standard_enrichment: Option<StandardEnrichmentContext>,
    custom_enrichment: Option<&CustomEnrichmentProperties>,
) -> String {
    let mut builder = EmbeddingInputBuilder::new()
        .with_entity(EntityEmbeddingContext {
            name: name.to_string(),
            qualified_name: qualified_name.to_string(),
            entity_type: "Class".to_string(),
            file_path: String::new(),
            language: language.to_string(),
            source_code: source_code.map(|s| s.to_string()),
            docstring: docstring.map(|s| s.to_string()),
            signature: None,
        });

    if let Some(se) = standard_enrichment {
        builder = builder.with_standard_enrichment(se);
    }

    if let Some(ce) = custom_enrichment {
        builder = builder.with_custom_enrichment_properties(ce);
    }

    builder.build_text().unwrap_or_else(|e| {
        log::warn!("Failed to build embedding text: {}", e);
        name.to_string()
    })
}

/// Generate embedding text for a method/function
pub fn generate_method_embedding_text(
    name: &str,
    qualified_name: &str,
    language: &str,
    signature: Option<&str>,
    source_code: Option<&str>,
    docstring: Option<&str>,
    standard_enrichment: Option<StandardEnrichmentContext>,
    custom_enrichment: Option<&CustomEnrichmentProperties>,
) -> String {
    let mut builder = EmbeddingInputBuilder::new()
        .with_entity(EntityEmbeddingContext {
            name: name.to_string(),
            qualified_name: qualified_name.to_string(),
            entity_type: "Method".to_string(),
            file_path: String::new(),
            language: language.to_string(),
            source_code: source_code.map(|s| s.to_string()),
            docstring: docstring.map(|s| s.to_string()),
            signature: signature.map(|s| s.to_string()),
        });

    if let Some(se) = standard_enrichment {
        builder = builder.with_standard_enrichment(se);
    }

    if let Some(ce) = custom_enrichment {
        builder = builder.with_custom_enrichment_properties(ce);
    }

    builder.build_text().unwrap_or_else(|e| {
        log::warn!("Failed to build embedding text: {}", e);
        name.to_string()
    })
}

// ============================================================================
// TESTS
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_embedding_input_builder() {
        let entity = EntityEmbeddingContext {
            name: "UserService".to_string(),
            qualified_name: "com.example.UserService".to_string(),
            entity_type: "Class".to_string(),
            file_path: "UserService.java".to_string(),
            language: "java".to_string(),
            source_code: Some("public class UserService {}".to_string()),
            docstring: Some("Service for user management".to_string()),
            signature: None,
        };

        let enrichment = StandardEnrichmentContext {
            business_purpose: Some("Handles user authentication".to_string()),
            summary: Some("User auth service".to_string()),
            layer: Some("Service".to_string()),
            ..Default::default()
        };

        let text = EmbeddingInputBuilder::new()
            .with_entity(entity)
            .with_standard_enrichment(enrichment)
            .with_custom_enrichment_text("custom_field: test value".to_string())
            .build_text()
            .unwrap();

        assert!(text.contains("UserService"));
        assert!(text.contains("java"));
        assert!(text.contains("User auth service"));
        assert!(text.contains("custom_field: test value"));
    }

    #[test]
    fn test_generate_embedding_text() {
        let input = EmbeddingInput {
            entity: EntityEmbeddingContext {
                name: "processPayment".to_string(),
                qualified_name: "PaymentService.processPayment".to_string(),
                entity_type: "Method".to_string(),
                file_path: "payment.py".to_string(),
                language: "python".to_string(),
                source_code: Some("def processPayment(amount): pass".to_string()),
                docstring: None,
                signature: Some("processPayment(amount: float) -> bool".to_string()),
            },
            standard_enrichment: Some(StandardEnrichmentContext {
                summary: Some("Process a payment transaction".to_string()),
                feature_code: Some("PAYMENT".to_string()),
                ..Default::default()
            }),
            custom_enrichment_text: Some("priority: high | category: financial".to_string()),
        };

        let text = generate_embedding_text(&input);

        assert!(text.contains("Method"));
        assert!(text.contains("processPayment"));
        assert!(text.contains("python"));
        assert!(text.contains("Process a payment transaction"));
        assert!(text.contains("Feature: PAYMENT"));
        assert!(text.contains("priority: high"));
    }

    #[test]
    fn test_generate_class_embedding_text() {
        let text = generate_class_embedding_text(
            "AuthController",
            "controllers.AuthController",
            "typescript",
            Some("class AuthController {}"),
            Some("Handles authentication endpoints"),
            Some(StandardEnrichmentContext {
                layer: Some("Presentation".to_string()),
                architectural_role: Some("Controller".to_string()),
                ..Default::default()
            }),
            None,
        );

        assert!(text.contains("Class"));
        assert!(text.contains("AuthController"));
        assert!(text.contains("typescript"));
        assert!(text.contains("Handles authentication endpoints"));
        assert!(text.contains("Layer: Presentation"));
    }

    #[test]
    fn test_custom_enrichment_integration() {
        let custom_props = CustomEnrichmentProperties {
            custom_enrichment_data: Some(r#"{"field": "value"}"#.to_string()),
            custom_enrichment_text: Some("field: value | other: data".to_string()),
            enrichment_template_id: Some("template_1".to_string()),
            enrichment_template_version: Some("1.0".to_string()),
            custom_enriched_at: Some(1234567890),
        };

        let text = generate_method_embedding_text(
            "calculate",
            "math.calculate",
            "python",
            Some("calculate(x, y)"),
            None,
            None,
            None,
            Some(&custom_props),
        );

        assert!(text.contains("field: value"));
        assert!(text.contains("other: data"));
    }
}
