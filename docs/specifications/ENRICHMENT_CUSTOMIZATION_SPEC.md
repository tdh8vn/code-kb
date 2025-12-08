# Enrichment Customization Specification

**Version**: 1.0
**Date**: 2025-12-08
**Status**: Draft
**Related Tasks**: P5-029 to P5-035, P7-035 to P7-038

---

## 1. Overview

This specification defines how users can customize the enrichment process for their projects:

1. **Feature-based Clustering** - Define business features and cluster code entities
2. **Project System Prompt** - Project-specific context for LLM analysis
3. **Custom Enrichment Templates** - Per-project prompt templates with custom output fields

---

## 2. Feature-based Code Clustering

### 2.1 Purpose

Allow users to define business features/modules and cluster code entities (classes, methods, modules) into these features for better organization and searchability.

### 2.2 Feature Definition

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Feature {
    pub id: Uuid,
    pub project_id: Uuid,

    /// Unique code within project (e.g., "USER_AUTH", "PAYMENT")
    pub code: String,

    /// Display name (e.g., "User Authentication")
    pub name: String,

    /// Detailed description
    pub description: String,

    /// Business criticality
    pub criticality: Criticality,

    /// Team responsible (optional)
    pub owner_team: Option<String>,

    /// Package patterns for auto-assignment (e.g., ["com.example.auth.*"])
    pub package_patterns: Vec<String>,

    /// Keywords for LLM-based assignment
    pub keywords: Vec<String>,

    /// Display order in UI
    pub display_order: i32,

    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Criticality {
    Critical,   // Core business, cannot fail
    High,       // Important functionality
    Medium,     // Standard features
    Low,        // Nice-to-have
}
```

### 2.3 Assignment Methods

| Method | Confidence | Trigger |
|--------|------------|---------|
| Manual | 100% | User explicitly assigns |
| Pattern | 90% | Package path matches `package_patterns` |
| LLM | 70-95% | LLM assigns during enrichment based on code analysis |
| Inherited | 85% | Child class inherits from parent |

### 2.4 API Endpoints

```
POST   /api/projects/{id}/features           # Create feature
GET    /api/projects/{id}/features           # List all features
GET    /api/projects/{id}/features/{code}    # Get feature details
PUT    /api/projects/{id}/features/{code}    # Update feature
DELETE /api/projects/{id}/features/{code}    # Delete feature

POST   /api/projects/{id}/features/{code}/assign    # Manual assignment
DELETE /api/projects/{id}/features/{code}/assign    # Remove assignment

GET    /api/projects/{id}/features/analysis         # Clustering report
GET    /api/projects/{id}/features/unassigned       # Entities without feature
```

### 2.5 Clustering Report

```json
{
  "project_id": "...",
  "total_entities": 1500,
  "assigned_entities": 1200,
  "unassigned_entities": 300,
  "features": [
    {
      "code": "USER_AUTH",
      "name": "User Authentication",
      "entity_count": 150,
      "class_count": 25,
      "method_count": 120,
      "module_count": 5,
      "avg_confidence": 0.89,
      "assignment_breakdown": {
        "manual": 10,
        "pattern": 100,
        "llm": 35,
        "inherited": 5
      }
    }
  ],
  "cross_feature_dependencies": [
    {
      "from_feature": "USER_AUTH",
      "to_feature": "PAYMENT",
      "call_count": 15
    }
  ]
}
```

---

## 3. Project System Prompt

### 3.1 Purpose

A Claude.MD-style system prompt that provides project context to the LLM during all enrichment operations.

### 3.2 Creation Methods

| Method | Cost | Quality | Use Case |
|--------|------|---------|----------|
| Template | Free | Medium | Quick setup, known project types |
| LLM-Assisted | ~$0.05-0.10 | High | Complex projects, auto-detection |
| Manual | Free | Variable | Full control, custom domains |
| Hybrid | ~$0.05-0.10 | High | Best of both: template + LLM + edit |

**Recommended Flow**: Select Template → (Optional) LLM Enhancement → Manual Edit

### 3.3 Available Templates

| Template ID | Name | Best For |
|-------------|------|----------|
| `web-app` | Web Application | React, Vue, Angular frontends |
| `backend-service` | Backend Service | REST APIs, microservices |
| `library` | Library/SDK | Reusable packages |
| `microservices` | Microservices | Distributed systems |
| `monolith` | Monolith | Traditional layered apps |

### 3.4 Template Structure

```markdown
# Project: {{project_name}}

## System Description
{{description}}

## Architecture
- **Style**: {{architecture_style}}
- **Layers**: {{layers_description}}
- **Key Patterns**: {{design_patterns}}

## Technology Stack
- **Languages**: {{languages}}
- **Frameworks**: {{frameworks_with_purposes}}
- **Databases**: {{databases}}
- **External Services**: {{external_services}}

## Business Features
{{#each features}}
### {{this.code}}: {{this.name}}
{{this.description}}
- **Criticality**: {{this.criticality}}
- **Package Patterns**: {{this.package_patterns}}
{{/each}}

## Code Conventions
{{#each conventions}}
- {{this}}
{{/each}}

## Special Instructions for Code Analysis
{{custom_instructions}}

## Known Issues / Technical Debt
{{#each known_issues}}
- {{this}}
{{/each}}
```

### 3.5 API Endpoints

```
GET    /api/projects/{id}/system-prompt              # Get active prompt
PUT    /api/projects/{id}/system-prompt              # Update prompt
POST   /api/projects/{id}/system-prompt/generate     # Generate with LLM
GET    /api/projects/{id}/system-prompt/templates    # List available templates
POST   /api/projects/{id}/system-prompt/from-template # Create from template
GET    /api/projects/{id}/system-prompt/history      # Version history
```

---

## 4. Custom Enrichment Templates

### 4.1 Purpose

Allow users to customize what information is extracted during enrichment, including:
- Custom fields specific to their domain (e.g., regulatory compliance for banking)
- Modified extraction prompts
- Custom validation rules

### 4.2 Template Structure

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnrichmentPromptTemplate {
    pub id: Uuid,
    pub project_id: Uuid,

    /// Entity type this template applies to
    pub entity_type: EntityType,

    /// Template name (e.g., "Banking Class Analysis")
    pub template_name: String,

    /// Version for tracking changes
    pub template_version: String,

    /// Optional custom system prompt (overrides default)
    pub system_prompt: Option<String>,

    /// Main prompt template with Handlebars placeholders
    pub prompt_template: String,

    /// Required output fields (must be in JSON response)
    pub required_fields: Vec<FieldDefinition>,

    /// Optional custom fields (user-defined)
    pub custom_fields: Vec<FieldDefinition>,

    /// Validation rules for output
    pub validation_rules: Vec<ValidationRule>,

    /// Is this the active template for this entity type?
    pub is_active: bool,

    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum EntityType {
    Class,
    Method,
    Module,
}
```

### 4.3 Field Definition

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FieldDefinition {
    /// Field name in JSON output
    pub field_name: String,

    /// Data type
    pub field_type: FieldType,

    /// Description shown in prompt
    pub description: String,

    /// Is this field required in output?
    pub is_required: bool,

    /// Default value if not provided
    pub default_value: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum FieldType {
    String,
    Number,
    Boolean,
    Array(Box<FieldType>),
    Object(Vec<FieldDefinition>),
    Enum(Vec<String>),
}
```

### 4.4 Validation Rules

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationRule {
    pub rule_type: ValidationType,
    pub field: String,
    pub constraint: serde_json::Value,
    pub error_message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ValidationType {
    MinLength,
    MaxLength,
    Pattern,        // Regex
    Range,          // For numbers
    OneOf,          // Must be one of values
    Required,       // Field must exist
    Custom(String), // Custom validation function name
}
```

### 4.5 Default Templates

#### Class Template (Default)

```json
{
  "template_id": "default_class_v1",
  "entity_type": "Class",
  "required_fields": [
    {
      "field_name": "feature_code",
      "field_type": "String",
      "description": "Which feature module does this class belong to?",
      "is_required": true
    },
    {
      "field_name": "business_purpose",
      "field_type": "String",
      "description": "What business problem does this class solve? (1-2 sentences)",
      "is_required": true
    },
    {
      "field_name": "layer",
      "field_type": {"Enum": ["Presentation", "Application", "Business", "DataAccess", "Infrastructure", "CrossCutting"]},
      "description": "Which architectural layer?",
      "is_required": true
    },
    {
      "field_name": "architectural_role",
      "field_type": {"Enum": ["Controller", "Service", "Repository", "Entity", "DTO", "Utility", "Factory", "Other"]},
      "description": "Primary architectural role",
      "is_required": true
    },
    {
      "field_name": "complexity_level",
      "field_type": {"Enum": ["Low", "Medium", "High", "VeryHigh"]},
      "description": "Overall complexity",
      "is_required": true
    },
    {
      "field_name": "summary",
      "field_type": "String",
      "description": "1-2 sentence summary for search",
      "is_required": true
    }
  ],
  "custom_fields": [],
  "validation_rules": [
    {
      "rule_type": "MinLength",
      "field": "business_purpose",
      "constraint": 20,
      "error_message": "Business purpose must be at least 20 characters"
    },
    {
      "rule_type": "MinLength",
      "field": "summary",
      "constraint": 10,
      "error_message": "Summary must be at least 10 characters"
    }
  ]
}
```

#### Custom Template Example (Banking Domain)

```json
{
  "template_id": "banking_class_v1",
  "entity_type": "Class",
  "system_prompt": "You are an expert in banking domain modeling, financial regulations, and enterprise Java patterns.",
  "required_fields": [
    // ... inherit from default ...
  ],
  "custom_fields": [
    {
      "field_name": "regulatory_compliance",
      "field_type": {"Array": "String"},
      "description": "Which regulations does this class help comply with? (e.g., PSD2, GDPR, Basel III, SOX)",
      "is_required": true
    },
    {
      "field_name": "risk_level",
      "field_type": {"Enum": ["Low", "Medium", "High", "Critical"]},
      "description": "Financial/operational risk level",
      "is_required": true
    },
    {
      "field_name": "audit_requirements",
      "field_type": {"Array": "String"},
      "description": "What audit trails are needed for this component?",
      "is_required": false
    },
    {
      "field_name": "data_sensitivity",
      "field_type": {"Enum": ["Public", "Internal", "Confidential", "Restricted"]},
      "description": "Data sensitivity classification",
      "is_required": true,
      "default_value": "Internal"
    },
    {
      "field_name": "transaction_types",
      "field_type": {"Array": "String"},
      "description": "Types of financial transactions processed (if any)",
      "is_required": false
    }
  ],
  "validation_rules": [
    {
      "rule_type": "OneOf",
      "field": "regulatory_compliance",
      "constraint": ["PSD2", "GDPR", "Basel III", "SOX", "PCI-DSS", "MiFID II", "AML", "KYC", "FATCA"],
      "error_message": "Regulatory compliance must be from known regulations"
    }
  ]
}
```

### 4.6 API Endpoints

```
GET    /api/projects/{id}/enrichment-templates                    # List all templates
POST   /api/projects/{id}/enrichment-templates                    # Create template
GET    /api/projects/{id}/enrichment-templates/{type}             # Get active template for type
PUT    /api/projects/{id}/enrichment-templates/{template_id}      # Update template
DELETE /api/projects/{id}/enrichment-templates/{template_id}      # Delete template
POST   /api/projects/{id}/enrichment-templates/{template_id}/activate  # Set as active
GET    /api/projects/{id}/enrichment-templates/defaults           # Get default templates
POST   /api/projects/{id}/enrichment-templates/validate           # Validate template structure
```

### 4.7 Storage in FalkorDB

Custom enrichment data is stored as node properties:

```cypher
// Standard fields as typed properties (queryable)
MATCH (c:Class {qualified_name: $qn})
SET c.feature_code = $feature_code
SET c.business_purpose = $business_purpose
SET c.layer = $layer
SET c.architectural_role = $role
SET c.complexity_level = $complexity
SET c.summary = $summary

// Custom fields as JSON (flexible)
SET c.custom_enrichment_data = $custom_json

// Custom text for embedding
SET c.custom_enrichment_text = $custom_text

// Template metadata
SET c.enrichment_template_id = $template_id
SET c.enriched_at = $timestamp
```

### 4.8 Integration with Embedding

Custom enrichment text is appended to source code for embedding:

```rust
fn prepare_embedding_input(
    source_code: &str,
    enrichment: &EnrichmentResult,
) -> String {
    let mut input = String::new();

    // Add standard enrichment context
    input.push_str(&format!(
        "// Feature: {}\n// Purpose: {}\n// Layer: {}\n",
        enrichment.feature_code,
        enrichment.business_purpose,
        enrichment.layer
    ));

    // Add custom enrichment text (if any)
    if !enrichment.custom_text.is_empty() {
        input.push_str(&format!(
            "// Custom Context: {}\n",
            enrichment.custom_text
        ));
    }

    // Add source code
    input.push_str(source_code);

    input
}
```

---

## 5. UI Components

### 5.1 Feature Management UI

- **FeatureListPage**: Table with all features, CRUD actions
- **FeatureForm**: Create/edit form with code, name, description, criticality, package patterns
- **FeatureClusteringView**: Visual grouping of classes by feature
- **UnassignedEntitiesPanel**: List of entities without feature assignment

### 5.2 System Prompt UI

- **SystemPromptEditor**: Markdown editor with live preview
- **SystemPromptTemplateSelector**: Dropdown with 5 templates
- **LLMGenerateButton**: Button to generate with LLM (with loading state)
- **PromptHistoryModal**: View previous versions

### 5.3 Custom Template UI

- **EnrichmentTemplateListPage**: List templates by entity type
- **TemplateEditor**: JSON editor or visual builder
- **FieldDefinitionBuilder**: Add/edit fields with type selection
- **ValidationRuleBuilder**: Configure validation rules
- **TemplatePreviewPanel**: Preview generated prompt

---

## 6. Implementation Order

### Phase 1: Foundation (P5-017 to P5-025)
1. Feature node schema (FalkorDB)
2. Feature CRUD API
3. Project System Prompt schema (MySQL)
4. System Prompt CRUD API
5. System Prompt templates

### Phase 2: Enrichment Integration (P5-026 to P5-028)
1. Update enrichment prompts to inject features + system prompt
2. LLM feature assignment during enrichment
3. Output validation (feature_code exists, etc.)
4. BELONGS_TO_FEATURE relationship creation

### Phase 3: Custom Templates (P5-029 to P5-035)
1. EnrichmentPromptTemplate schema (MySQL)
2. Default templates for Class/Method/Module
3. Template CRUD API
4. Template validation service
5. LLM output validation against schema
6. Store custom fields in FalkorDB
7. Include in embedding

### Phase 4: Frontend (P7-029 to P7-038)
1. Feature management UI
2. System Prompt editor
3. Custom template UI

---

## 7. Cost Estimation

| Operation | Tokens (est.) | Cost (GPT-4o) |
|-----------|---------------|---------------|
| Generate System Prompt | ~3,000 | ~$0.05 |
| Enrich Class (with custom fields) | ~1,500 | ~$0.025 |
| Enrich Method (with custom fields) | ~1,200 | ~$0.02 |
| Template Validation | 0 | Free (local) |

**Total for 1,000 entities**: ~$25 (with custom templates)

---

## 8. References

- [DATA_ENRICHMENT_SPEC.md](./DATA_ENRICHMENT_SPEC.md) - Main enrichment specification
- [DATABASE_SCHEMA_SPEC.md](./DATABASE_SCHEMA_SPEC.md) - Feature node and relationships
- [USER_WORKFLOW_AND_API_SPEC.md](./USER_WORKFLOW_AND_API_SPEC.md) - API endpoints
