-- Migration: Unified Enrichment Templates (Replace v1 with v2)
-- Description:
--   1. Add entity_types, system_required_fields, and priority columns
--   2. Remove old v1 templates
--   3. Create unified v2 templates with structured summary output
--   4. system_required_fields defines fields that cannot be removed during customization
--   5. Priority mechanism for prompt chaining (output of prompt 1 -> input of prompt 2)
-- Date: 2025-12-18

-- ============================================================================
-- Step 1: Add new columns to default_enrichment_templates
-- ============================================================================

-- Add entity_types column (JSON array for multiple entity types per template)
-- This allows templates like "Function" and "Method" to share the same template
ALTER TABLE default_enrichment_templates
ADD COLUMN entity_types JSON DEFAULT NULL
COMMENT 'JSON array of entity types this template applies to, e.g., ["Function", "Method"]';

-- Add system_required_fields column (JSON array of field names that cannot be removed)
ALTER TABLE default_enrichment_templates
ADD COLUMN system_required_fields JSON DEFAULT NULL
COMMENT 'JSON array of field names that cannot be removed when customizing template';

-- Add priority column for ordering (lower number = process first, for leaf-first ordering)
ALTER TABLE default_enrichment_templates
ADD COLUMN priority INT NOT NULL DEFAULT 50
COMMENT 'Priority for processing order (lower = first). Functions=10, Classes=20, Modules=30, DynamicNodes=40';

-- Also add to enrichment_templates for custom project templates
ALTER TABLE enrichment_templates
ADD COLUMN entity_types JSON DEFAULT NULL
COMMENT 'JSON array of entity types this template applies to';

ALTER TABLE enrichment_templates
ADD COLUMN system_required_fields JSON DEFAULT NULL
COMMENT 'JSON array of system required field names';

-- ============================================================================
-- Step 2: Clear old v1 templates (keep classification templates)
-- ============================================================================

DELETE FROM default_enrichment_templates
WHERE template_name NOT LIKE '%classification%'
  AND id LIKE 'default-%';

-- ============================================================================
-- Step 3: Function/Method Enrichment Template
-- Priority: 10 (leaf nodes, processed first)
-- ============================================================================

INSERT INTO default_enrichment_templates (
    id,
    entity_type,
    entity_types,
    template_name,
    template_version,
    description,
    required_fields,
    system_required_fields,
    prompt_template,
    priority,
    display_order,
    created_at,
    updated_at
) VALUES (
    'function_enrichment',
    'Method',
    '["Function", "Method"]',
    'Function/Method Enrichment',
    '2.0',
    'Standard enrichment template for Function/Method nodes. Generates structured summary with pseudo-code for semantic search.',
    '[
        {
            "field_name": "summary",
            "field_type": {"Object": [
                {"field_name": "overview", "field_type": "String", "description": "Business purpose and what this function does (200-400 words)", "is_required": true},
                {"field_name": "logic_steps", "field_type": "String", "description": "Detailed pseudo-code steps (500-1500 words)", "is_required": true},
                {"field_name": "io_description", "field_type": "String", "description": "Input parameters and return value description", "is_required": true},
                {"field_name": "error_handling", "field_type": "String", "description": "Error cases, exceptions thrown, edge cases", "is_required": true},
                {"field_name": "dependencies", "field_type": "String", "description": "External dependencies and side effects", "is_required": true},
                {"field_name": "usage_example", "field_type": "String", "description": "Example usage code snippet", "is_required": false}
            ]},
            "description": "Structured summary with sections for chunking",
            "is_required": true
        },
        {
            "field_name": "keywords",
            "field_type": {"Array": "String"},
            "description": "15-30 search keywords (multi-language)",
            "is_required": true
        },
        {
            "field_name": "business_domain",
            "field_type": {"Enum": ["authentication", "authorization", "payment", "order", "inventory", "user_management", "notification", "reporting", "data_processing", "integration", "validation", "calculation", "file_handling", "caching", "logging", "configuration", "utility", "other"]},
            "description": "Primary business domain",
            "is_required": true
        }
    ]',
    '["summary", "keywords", "business_domain"]',
    '# Function/Method Analysis

You are analyzing a {{entity_type}} from a codebase.

## Context
{{#if system_prompt}}
**Project Context:**
{{system_prompt}}
{{/if}}

{{#if discovered_feature}}
**Assigned Feature:** {{discovered_feature.feature_code}} (confidence: {{discovered_feature.feature_confidence}})
{{/if}}

## Code Information
- **Qualified Name:** {{qualified_name}}
- **File:** {{file_path}}
- **Language:** {{language}}
{{#if start_line}}- **Lines:** {{start_line}}-{{end_line}}{{/if}}

```{{language}}
{{source_code}}
```

{{#if docstring}}
**Documentation:** {{docstring}}
{{/if}}

{{#if context}}
**Context:** {{context}}
{{/if}}

## Required Output (JSON)

You MUST return a JSON object with these exact fields:

```json
{
  "summary": {
    "overview": "Business purpose and what this function does (200-400 words). Explain the WHY, not just the WHAT.",
    "logic_steps": "Detailed pseudo-code steps (500-1500 words):\n1. First step\n   1.1. Sub-step detail\n2. Second step\n...",
    "io_description": "Input: param1 (Type) - description, constraints\nOutput: (Type) - what is returned and when",
    "error_handling": "Throws: ExceptionType when condition\nReturns null/empty when: condition\nEdge cases: ...",
    "dependencies": "Calls: ServiceA.method(), Utils.helper()\nModifies: this.state, database table X\nReads from: config, cache",
    "usage_example": "// Optional example\nresult = functionName(arg1, arg2);"
  },
  "keywords": ["keyword1", "keyword2", "日本語キーワード", ...],
  "business_domain": "one_of_the_enum_values"
}
```

IMPORTANT:
- Variable names may be in Japanese or abbreviated - extract the ACTUAL business logic
- Write pseudo-code that anyone can understand
- Include both English AND original language keywords
- Return ONLY valid JSON, no markdown blocks',
    10,
    1,
    NOW(),
    NOW()
);

-- ============================================================================
-- Step 4: Class Enrichment Template
-- Priority: 20 (depends on method enrichment)
-- ============================================================================

INSERT INTO default_enrichment_templates (
    id,
    entity_type,
    entity_types,
    template_name,
    template_version,
    description,
    required_fields,
    system_required_fields,
    prompt_template,
    priority,
    display_order,
    created_at,
    updated_at
) VALUES (
    'class_enrichment',
    'Class',
    '["Class", "Interface"]',
    'Class/Interface Enrichment',
    '2.0',
    'Standard enrichment template for Class/Interface nodes. Analyzes responsibilities, patterns, and relationships.',
    '[
        {
            "field_name": "summary",
            "field_type": {"Object": [
                {"field_name": "overview", "field_type": "String", "description": "Class purpose and responsibilities (200-400 words)", "is_required": true},
                {"field_name": "key_methods", "field_type": "String", "description": "Important public methods and their purposes", "is_required": true},
                {"field_name": "relationships", "field_type": "String", "description": "Inheritance, composition, dependencies", "is_required": true},
                {"field_name": "state_management", "field_type": "String", "description": "Key fields and state management", "is_required": true},
                {"field_name": "design_patterns", "field_type": "String", "description": "Design patterns used", "is_required": false}
            ]},
            "description": "Structured summary of the class",
            "is_required": true
        },
        {
            "field_name": "keywords",
            "field_type": {"Array": "String"},
            "description": "15-30 search keywords",
            "is_required": true
        },
        {
            "field_name": "business_domain",
            "field_type": {"Enum": ["authentication", "authorization", "payment", "order", "inventory", "user_management", "notification", "reporting", "data_processing", "integration", "validation", "calculation", "file_handling", "caching", "logging", "configuration", "utility", "model", "controller", "service", "repository", "other"]},
            "description": "Primary business domain",
            "is_required": true
        },
        {
            "field_name": "architectural_layer",
            "field_type": {"Enum": ["presentation", "application", "domain", "infrastructure", "cross_cutting", "unknown"]},
            "description": "Architectural layer",
            "is_required": true
        },
        {
            "field_name": "class_stereotype",
            "field_type": {"Enum": ["entity", "value_object", "dto", "service", "repository", "controller", "factory", "builder", "adapter", "facade", "strategy", "handler", "listener", "validator", "mapper", "helper", "configuration", "exception", "enum", "interface", "abstract_base", "other"]},
            "description": "Class type/stereotype",
            "is_required": true
        }
    ]',
    '["summary", "keywords", "business_domain", "architectural_layer", "class_stereotype"]',
    '# Class Analysis

You are analyzing a {{entity_type}} from a codebase.

## Context
{{#if system_prompt}}
**Project Context:**
{{system_prompt}}
{{/if}}

{{#if discovered_feature}}
**Assigned Feature:** {{discovered_feature.feature_code}}
{{/if}}

## Class Information
- **Qualified Name:** {{qualified_name}}
- **File:** {{file_path}}
- **Language:** {{language}}

```{{language}}
{{source_code}}
```

{{#if docstring}}
**Documentation:** {{docstring}}
{{/if}}

{{#if context}}
**Method Summaries (already enriched):**
{{context}}
{{/if}}

## Required Output (JSON)

```json
{
  "summary": {
    "overview": "Class purpose, responsibilities, and role in the system (200-400 words)",
    "key_methods": "Important public methods:\n- methodA(): Does X\n- methodB(param): Does Y",
    "relationships": "Extends: BaseClass\nImplements: InterfaceA\nDepends on: ServiceX\nUsed by: ControllerZ",
    "state_management": "Key fields:\n- fieldA: stores X\n- fieldB: caches Y\nThread safety: [Yes/No/Partial]",
    "design_patterns": "Uses Repository pattern, implements Strategy for..."
  },
  "keywords": ["keyword1", "keyword2", "日本語キーワード", ...],
  "business_domain": "one_of_the_enum_values",
  "architectural_layer": "one_of_the_layers",
  "class_stereotype": "one_of_the_stereotypes"
}
```

Return ONLY valid JSON.',
    20,
    2,
    NOW(),
    NOW()
);

-- ============================================================================
-- Step 5: Module Enrichment Template
-- Priority: 30 (depends on class enrichment)
-- ============================================================================

INSERT INTO default_enrichment_templates (
    id,
    entity_type,
    entity_types,
    template_name,
    template_version,
    description,
    required_fields,
    system_required_fields,
    prompt_template,
    priority,
    display_order,
    created_at,
    updated_at
) VALUES (
    'module_enrichment',
    'Module',
    '["Module", "Package"]',
    'Module/Package Enrichment',
    '2.0',
    'Standard enrichment template for Module/Package nodes. Analyzes module purpose and architecture role.',
    '[
        {
            "field_name": "summary",
            "field_type": {"Object": [
                {"field_name": "overview", "field_type": "String", "description": "Module purpose in the system (150-300 words)", "is_required": true},
                {"field_name": "key_components", "field_type": "String", "description": "Main classes, functions, and sub-modules", "is_required": true},
                {"field_name": "external_dependencies", "field_type": "String", "description": "External packages and libraries used", "is_required": true},
                {"field_name": "module_role", "field_type": "String", "description": "Role in the architecture", "is_required": true}
            ]},
            "description": "Structured summary of the module",
            "is_required": true
        },
        {
            "field_name": "keywords",
            "field_type": {"Array": "String"},
            "description": "10-20 search keywords",
            "is_required": true
        },
        {
            "field_name": "business_domain",
            "field_type": {"Enum": ["authentication", "authorization", "payment", "order", "inventory", "user_management", "notification", "reporting", "data_processing", "integration", "validation", "calculation", "file_handling", "caching", "logging", "configuration", "utility", "core", "api", "web", "database", "messaging", "other"]},
            "description": "Primary business domain",
            "is_required": true
        },
        {
            "field_name": "module_type",
            "field_type": {"Enum": ["feature_module", "shared_module", "core_module", "infrastructure_module", "api_module", "utility_module", "test_module", "configuration_module", "other"]},
            "description": "Module type classification",
            "is_required": true
        }
    ]',
    '["summary", "keywords", "business_domain", "module_type"]',
    '# Module Analysis

You are analyzing a {{entity_type}} from a codebase.

## Context
{{#if system_prompt}}
**Project Context:**
{{system_prompt}}
{{/if}}

## Module Information
- **Qualified Name:** {{qualified_name}}
- **Path:** {{file_path}}
- **Language:** {{language}}

{{#if source_code}}
```{{language}}
{{source_code}}
```
{{/if}}

{{#if context}}
**Class/Function Summaries (already enriched):**
{{context}}
{{/if}}

## Required Output (JSON)

```json
{
  "summary": {
    "overview": "Module purpose in the system (150-300 words)",
    "key_components": "Main exports:\n- ClassA: handles X\n- functionB(): utility for Y",
    "external_dependencies": "External packages:\n- package1: used for X\n- package2: provides Y",
    "module_role": "Role in architecture: domain module handling order processing..."
  },
  "keywords": ["keyword1", "keyword2", ...],
  "business_domain": "one_of_the_enum_values",
  "module_type": "one_of_the_types"
}
```

Return ONLY valid JSON.',
    30,
    3,
    NOW(),
    NOW()
);

-- ============================================================================
-- Step 6: DynamicNode Enrichment Template
-- Priority: 40 (after indexed entities)
-- ============================================================================

INSERT INTO default_enrichment_templates (
    id,
    entity_type,
    entity_types,
    template_name,
    template_version,
    description,
    required_fields,
    system_required_fields,
    prompt_template,
    priority,
    display_order,
    created_at,
    updated_at
) VALUES (
    'dynamic_node_enrichment',
    'Module',
    '["DynamicNode"]',
    'DynamicNode Enrichment',
    '2.0',
    'Standard enrichment template for DynamicNode (API endpoints, configs, etc.).',
    '[
        {
            "field_name": "summary",
            "field_type": {"Object": [
                {"field_name": "overview", "field_type": "String", "description": "What this node represents (100-200 words)", "is_required": true},
                {"field_name": "details", "field_type": "String", "description": "Specific configuration/endpoint details", "is_required": true},
                {"field_name": "usage_context", "field_type": "String", "description": "How and where this is used in the system", "is_required": true}
            ]},
            "description": "Structured summary of the dynamic node",
            "is_required": true
        },
        {
            "field_name": "keywords",
            "field_type": {"Array": "String"},
            "description": "10-20 search keywords",
            "is_required": true
        },
        {
            "field_name": "node_category",
            "field_type": {"Enum": ["api_endpoint", "configuration", "database_entity", "message_queue", "scheduled_task", "event_handler", "middleware", "route", "permission", "feature_flag", "other"]},
            "description": "Node category",
            "is_required": true
        }
    ]',
    '["summary", "keywords", "node_category"]',
    '# Dynamic Node Analysis

You are analyzing a dynamically discovered node.

## Node Information
- **Qualified Name:** {{qualified_name}}
- **Node Type:** {{node_type}}
- **File:** {{file_path}}

{{#if extracted_data}}
**Extracted Data:**
{{extracted_data}}
{{/if}}

{{#if context}}
**Context:**
{{context}}
{{/if}}

## Required Output (JSON)

```json
{
  "summary": {
    "overview": "What this node represents and its purpose (100-200 words)",
    "details": "Specific configuration/endpoint details",
    "usage_context": "How and where this is used in the system"
  },
  "keywords": ["keyword1", "keyword2", ...],
  "node_category": "one_of_the_categories"
}
```

Return ONLY valid JSON.',
    40,
    4,
    NOW(),
    NOW()
);

-- ============================================================================
-- VERIFICATION
-- ============================================================================

-- Verify new columns exist
SELECT COLUMN_NAME, COLUMN_TYPE, COLUMN_COMMENT
FROM INFORMATION_SCHEMA.COLUMNS
WHERE TABLE_SCHEMA = DATABASE()
  AND TABLE_NAME = 'default_enrichment_templates'
  AND COLUMN_NAME IN ('entity_types', 'system_required_fields', 'priority');

-- Verify new templates were inserted
SELECT id, template_name, entity_types, system_required_fields, priority
FROM default_enrichment_templates
WHERE template_version = '2.0';
