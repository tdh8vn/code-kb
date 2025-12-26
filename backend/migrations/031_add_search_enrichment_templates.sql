-- Migration: Add Search-Optimized Enrichment Templates (v2)
-- These templates generate structured summaries with pseudo-code for semantic search
-- Designed for codebases with obscure variable names (e.g., Japanese code)

-- ============================================================================
-- Function/Method Enrichment Template v2
-- ============================================================================
INSERT INTO default_enrichment_templates (
    template_name,
    description,
    entity_types,
    required_fields,
    prompt_template,
    created_at,
    updated_at
) VALUES (
    'function_enrichment_v2',
    'Comprehensive function/method enrichment with structured summary for semantic search. Generates detailed pseudo-code and keywords.',
    '["Function", "Method"]',
    '[
        {
            "name": "summary",
            "field_type": "Object",
            "description": "Comprehensive structured summary with pseudo-code",
            "is_required": true,
            "object_schema": {
                "overview": {
                    "field_type": "Simple",
                    "description": "Business purpose and what this function does (200-400 words)",
                    "is_required": true
                },
                "logic_steps": {
                    "field_type": "Simple",
                    "description": "Detailed pseudo-code steps explaining the algorithm (500-1500 words). Use numbered steps like: 1. Initialize... 2. For each item... 2.1. Check condition...",
                    "is_required": true
                },
                "io_description": {
                    "field_type": "Simple",
                    "description": "Detailed description of input parameters and return value. Include types, constraints, and examples.",
                    "is_required": true
                },
                "error_handling": {
                    "field_type": "Simple",
                    "description": "Error cases, exceptions thrown, edge cases handled. Include what happens when inputs are invalid.",
                    "is_required": true
                },
                "dependencies": {
                    "field_type": "Simple",
                    "description": "External dependencies, side effects, state modifications. What other functions/services does this call?",
                    "is_required": true
                },
                "usage_example": {
                    "field_type": "Simple",
                    "description": "Example usage code snippet showing how to call this function",
                    "is_required": false
                }
            }
        },
        {
            "name": "keywords",
            "field_type": "Array",
            "description": "15-30 search keywords in both English and original language (e.g., Japanese). Include: function name variations, business terms, technical terms, action verbs.",
            "is_required": true,
            "array_item_type": "Simple"
        },
        {
            "name": "business_domain",
            "field_type": "Enum",
            "description": "Primary business domain classification",
            "is_required": true,
            "enum_values": ["authentication", "authorization", "payment", "order", "inventory", "user_management", "notification", "reporting", "data_processing", "integration", "validation", "calculation", "file_handling", "caching", "logging", "configuration", "utility", "other"]
        },
        {
            "name": "complexity_indicators",
            "field_type": "Object",
            "description": "Complexity analysis",
            "is_required": false,
            "object_schema": {
                "time_complexity": {
                    "field_type": "Simple",
                    "description": "Big-O time complexity (e.g., O(n), O(n log n))",
                    "is_required": false
                },
                "space_complexity": {
                    "field_type": "Simple",
                    "description": "Big-O space complexity",
                    "is_required": false
                },
                "cognitive_complexity": {
                    "field_type": "Enum",
                    "description": "How hard is this to understand?",
                    "is_required": false,
                    "enum_values": ["simple", "moderate", "complex", "very_complex"]
                }
            }
        }
    ]',
    '# Function/Method Analysis Task

You are analyzing a {{entity_type}} from a codebase. Your goal is to create a comprehensive, searchable summary that helps developers find and understand this code.

## Important Context
- Variable and function names may be in a non-English language (e.g., Japanese) or use abbreviations
- Extract the ACTUAL business logic, not just translate the code literally
- Write pseudo-code that anyone can understand regardless of the original naming

## Code to Analyze

**Qualified Name**: {{qualified_name}}
**File**: {{file_path}}
**Language**: {{language}}

```{{language}}
{{source_code}}
```

{{#if docstring}}
**Existing Documentation**:
{{docstring}}
{{/if}}

{{#if context}}
**Additional Context**:
{{context}}
{{/if}}

## Output Requirements

Generate a JSON object with the following structure:

```json
{
  "summary": {
    "overview": "Clear explanation of what this function does and its business purpose (200-400 words)",
    "logic_steps": "Detailed pseudo-code steps:\n1. First step\n2. Second step\n   2.1. Sub-step\n   2.2. Sub-step\n3. Third step\n... (500-1500 words)",
    "io_description": "Input: param1 (Type) - description\nInput: param2 (Type) - description\nOutput: (Type) - description",
    "error_handling": "Throws X when Y\nReturns null when Z\nHandles edge case A by...",
    "dependencies": "Calls: ServiceA.method(), Utils.helper()\nModifies: this.state, database\nReads: config, environment",
    "usage_example": "// Example usage\nresult = functionName(arg1, arg2);"
  },
  "keywords": ["keyword1", "keyword2", "日本語キーワード", ...],
  "business_domain": "one_of_the_enum_values",
  "complexity_indicators": {
    "time_complexity": "O(n)",
    "space_complexity": "O(1)",
    "cognitive_complexity": "moderate"
  }
}
```

Return ONLY valid JSON, no markdown code blocks or explanations.',
    NOW(),
    NOW()
);

-- ============================================================================
-- Class Enrichment Template v2
-- ============================================================================
INSERT INTO default_enrichment_templates (
    template_name,
    description,
    entity_types,
    required_fields,
    prompt_template,
    created_at,
    updated_at
) VALUES (
    'class_enrichment_v2',
    'Comprehensive class enrichment with structured summary for semantic search. Analyzes responsibilities, patterns, and relationships.',
    '["Class", "Interface"]',
    '[
        {
            "name": "summary",
            "field_type": "Object",
            "description": "Comprehensive structured summary of the class",
            "is_required": true,
            "object_schema": {
                "overview": {
                    "field_type": "Simple",
                    "description": "Class purpose, responsibilities, and role in the system (200-400 words)",
                    "is_required": true
                },
                "key_methods": {
                    "field_type": "Simple",
                    "description": "Important public methods and their purposes. List the main API of this class.",
                    "is_required": true
                },
                "relationships": {
                    "field_type": "Simple",
                    "description": "How this class relates to others: inheritance, composition, dependencies. What does it use? What uses it?",
                    "is_required": true
                },
                "state_management": {
                    "field_type": "Simple",
                    "description": "Key fields/properties, how state is managed, thread safety considerations",
                    "is_required": true
                },
                "design_patterns": {
                    "field_type": "Simple",
                    "description": "Design patterns used (Singleton, Factory, Repository, etc.) and architectural role",
                    "is_required": false
                }
            }
        },
        {
            "name": "keywords",
            "field_type": "Array",
            "description": "15-30 search keywords in both English and original language. Include: class name variations, business terms, pattern names, responsibility keywords.",
            "is_required": true,
            "array_item_type": "Simple"
        },
        {
            "name": "business_domain",
            "field_type": "Enum",
            "description": "Primary business domain this class belongs to",
            "is_required": true,
            "enum_values": ["authentication", "authorization", "payment", "order", "inventory", "user_management", "notification", "reporting", "data_processing", "integration", "validation", "calculation", "file_handling", "caching", "logging", "configuration", "utility", "model", "controller", "service", "repository", "other"]
        },
        {
            "name": "architectural_layer",
            "field_type": "Enum",
            "description": "Which architectural layer does this class belong to?",
            "is_required": true,
            "enum_values": ["presentation", "application", "domain", "infrastructure", "cross_cutting", "unknown"]
        },
        {
            "name": "class_stereotype",
            "field_type": "Enum",
            "description": "What type of class is this?",
            "is_required": true,
            "enum_values": ["entity", "value_object", "dto", "service", "repository", "controller", "factory", "builder", "adapter", "facade", "strategy", "handler", "listener", "validator", "mapper", "helper", "configuration", "exception", "enum", "interface", "abstract_base", "other"]
        }
    ]',
    '# Class Analysis Task

You are analyzing a {{entity_type}} from a codebase. Your goal is to create a comprehensive, searchable summary that helps developers find and understand this class.

## Important Context
- Class and method names may be in a non-English language (e.g., Japanese) or use abbreviations
- Focus on the ACTUAL business purpose and responsibilities
- Identify architectural patterns and design decisions

## Class to Analyze

**Qualified Name**: {{qualified_name}}
**File**: {{file_path}}
**Language**: {{language}}

```{{language}}
{{source_code}}
```

{{#if docstring}}
**Existing Documentation**:
{{docstring}}
{{/if}}

{{#if context}}
**Additional Context** (methods already analyzed):
{{context}}
{{/if}}

## Output Requirements

Generate a JSON object with the following structure:

```json
{
  "summary": {
    "overview": "Clear explanation of what this class does, its responsibilities, and role in the system (200-400 words)",
    "key_methods": "Main public methods:\n- methodA(): Does X\n- methodB(param): Does Y\n- methodC(): Does Z",
    "relationships": "Extends: BaseClass\nImplements: InterfaceA, InterfaceB\nDepends on: ServiceX, RepositoryY\nUsed by: ControllerZ",
    "state_management": "Key fields:\n- fieldA: stores X\n- fieldB: caches Y\nThread safety: Not thread-safe / Thread-safe via synchronization",
    "design_patterns": "Uses Repository pattern for data access\nImplements Strategy pattern for..."
  },
  "keywords": ["keyword1", "keyword2", "日本語キーワード", ...],
  "business_domain": "one_of_the_enum_values",
  "architectural_layer": "one_of_the_layers",
  "class_stereotype": "one_of_the_stereotypes"
}
```

Return ONLY valid JSON, no markdown code blocks or explanations.',
    NOW(),
    NOW()
);

-- ============================================================================
-- Module Enrichment Template v2
-- ============================================================================
INSERT INTO default_enrichment_templates (
    template_name,
    description,
    entity_types,
    required_fields,
    prompt_template,
    created_at,
    updated_at
) VALUES (
    'module_enrichment_v2',
    'Comprehensive module/package enrichment with structured summary for semantic search. Analyzes module purpose and components.',
    '["Module", "Package"]',
    '[
        {
            "name": "summary",
            "field_type": "Object",
            "description": "Comprehensive structured summary of the module",
            "is_required": true,
            "object_schema": {
                "overview": {
                    "field_type": "Simple",
                    "description": "Module purpose in the system, what functionality it provides (150-300 words)",
                    "is_required": true
                },
                "key_components": {
                    "field_type": "Simple",
                    "description": "Main classes, functions, and sub-modules. What are the key exports?",
                    "is_required": true
                },
                "external_dependencies": {
                    "field_type": "Simple",
                    "description": "External packages and libraries this module depends on",
                    "is_required": true
                },
                "module_role": {
                    "field_type": "Simple",
                    "description": "Role in the architecture: Is this a utility module? Domain module? Infrastructure?",
                    "is_required": true
                }
            }
        },
        {
            "name": "keywords",
            "field_type": "Array",
            "description": "10-20 search keywords in both English and original language. Include: module name, key class names, functionality keywords.",
            "is_required": true,
            "array_item_type": "Simple"
        },
        {
            "name": "business_domain",
            "field_type": "Enum",
            "description": "Primary business domain this module serves",
            "is_required": true,
            "enum_values": ["authentication", "authorization", "payment", "order", "inventory", "user_management", "notification", "reporting", "data_processing", "integration", "validation", "calculation", "file_handling", "caching", "logging", "configuration", "utility", "core", "api", "web", "database", "messaging", "other"]
        },
        {
            "name": "module_type",
            "field_type": "Enum",
            "description": "What type of module is this?",
            "is_required": true,
            "enum_values": ["feature_module", "shared_module", "core_module", "infrastructure_module", "api_module", "utility_module", "test_module", "configuration_module", "other"]
        },
        {
            "name": "cohesion_level",
            "field_type": "Enum",
            "description": "How focused is this module on a single responsibility?",
            "is_required": false,
            "enum_values": ["high", "medium", "low"]
        }
    ]',
    '# Module Analysis Task

You are analyzing a {{entity_type}} from a codebase. Your goal is to create a comprehensive, searchable summary that helps developers find and understand this module.

## Important Context
- Module and component names may be in a non-English language (e.g., Japanese) or use abbreviations
- Focus on the ACTUAL business purpose and what functionality this module provides
- Identify the architectural role and responsibilities

## Module to Analyze

**Qualified Name**: {{qualified_name}}
**File/Path**: {{file_path}}
**Language**: {{language}}

{{#if source_code}}
```{{language}}
{{source_code}}
```
{{/if}}

{{#if docstring}}
**Existing Documentation**:
{{docstring}}
{{/if}}

{{#if context}}
**Additional Context** (classes/functions in this module):
{{context}}
{{/if}}

## Output Requirements

Generate a JSON object with the following structure:

```json
{
  "summary": {
    "overview": "Clear explanation of what this module does and its role in the system (150-300 words)",
    "key_components": "Main exports:\n- ClassA: handles X\n- ClassB: manages Y\n- functionC(): utility for Z",
    "external_dependencies": "External packages:\n- package1: used for X\n- package2: provides Y",
    "module_role": "This is a domain module handling order processing logic..."
  },
  "keywords": ["keyword1", "keyword2", "日本語キーワード", ...],
  "business_domain": "one_of_the_enum_values",
  "module_type": "one_of_the_types",
  "cohesion_level": "high"
}
```

Return ONLY valid JSON, no markdown code blocks or explanations.',
    NOW(),
    NOW()
);

-- ============================================================================
-- DynamicNode Enrichment Template v2
-- ============================================================================
INSERT INTO default_enrichment_templates (
    template_name,
    description,
    entity_types,
    required_fields,
    prompt_template,
    created_at,
    updated_at
) VALUES (
    'dynamic_node_enrichment_v2',
    'Enrichment template for dynamically discovered nodes (API endpoints, configs, etc.) with structured summary for semantic search.',
    '["DynamicNode"]',
    '[
        {
            "name": "summary",
            "field_type": "Object",
            "description": "Comprehensive structured summary of the dynamic node",
            "is_required": true,
            "object_schema": {
                "overview": {
                    "field_type": "Simple",
                    "description": "What this node represents and its purpose (100-200 words)",
                    "is_required": true
                },
                "details": {
                    "field_type": "Simple",
                    "description": "Specific details about this node (configuration values, endpoint parameters, etc.)",
                    "is_required": true
                },
                "usage_context": {
                    "field_type": "Simple",
                    "description": "How and where this is used in the system",
                    "is_required": true
                }
            }
        },
        {
            "name": "keywords",
            "field_type": "Array",
            "description": "10-20 search keywords related to this node",
            "is_required": true,
            "array_item_type": "Simple"
        },
        {
            "name": "node_category",
            "field_type": "Enum",
            "description": "What category does this dynamic node belong to?",
            "is_required": true,
            "enum_values": ["api_endpoint", "configuration", "database_entity", "message_queue", "scheduled_task", "event_handler", "middleware", "route", "permission", "feature_flag", "other"]
        }
    ]',
    '# Dynamic Node Analysis Task

You are analyzing a dynamically discovered node from a codebase. This could be an API endpoint, configuration, database entity, or other runtime-discovered element.

## Node to Analyze

**Qualified Name**: {{qualified_name}}
**Node Type**: {{node_type}}
**File**: {{file_path}}

{{#if extracted_data}}
**Extracted Data**:
{{extracted_data}}
{{/if}}

{{#if context}}
**Additional Context**:
{{context}}
{{/if}}

## Output Requirements

Generate a JSON object with the following structure:

```json
{
  "summary": {
    "overview": "What this node represents and its purpose (100-200 words)",
    "details": "Specific details about this node",
    "usage_context": "How and where this is used"
  },
  "keywords": ["keyword1", "keyword2", ...],
  "node_category": "one_of_the_categories"
}
```

Return ONLY valid JSON, no markdown code blocks or explanations.',
    NOW(),
    NOW()
);
