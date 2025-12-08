-- Migration: Create enrichment_templates table
-- Task: P5-029 - EnrichmentPromptTemplate schema (MySQL)
-- Description: Stores custom enrichment prompt templates with field definitions
-- Date: 2025-12-08

-- ============================================================================
-- TABLE: enrichment_templates
-- Purpose: Store custom enrichment prompt templates per project
-- ============================================================================

CREATE TABLE IF NOT EXISTS enrichment_templates (
    -- Primary key
    id CHAR(36) NOT NULL PRIMARY KEY,

    -- Foreign key to projects table
    project_id CHAR(36) NOT NULL,

    -- Entity type this template applies to
    entity_type ENUM('Class', 'Method', 'Module') NOT NULL,

    -- Template metadata
    template_name VARCHAR(255) NOT NULL,
    template_version VARCHAR(20) NOT NULL DEFAULT '1.0',

    -- Optional custom system prompt (overrides project system prompt)
    system_prompt TEXT DEFAULT NULL,

    -- Main prompt template (Handlebars format)
    prompt_template LONGTEXT NOT NULL,

    -- Required output fields (JSON array of FieldDefinition)
    required_fields JSON NOT NULL,

    -- Custom output fields (JSON array of FieldDefinition)
    custom_fields JSON DEFAULT NULL,

    -- Validation rules for output (JSON array of ValidationRule)
    validation_rules JSON DEFAULT NULL,

    -- Is this the active template for this entity type?
    is_active BOOLEAN NOT NULL DEFAULT TRUE,

    -- Is this a system-provided default template?
    is_system BOOLEAN NOT NULL DEFAULT FALSE,

    -- Timestamps
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,

    -- Foreign key constraints
    FOREIGN KEY (project_id) REFERENCES projects(id) ON DELETE CASCADE,

    -- Unique constraint: only one active template per entity type per project
    UNIQUE KEY unique_active_template (project_id, entity_type, is_active),

    -- Indexes
    INDEX idx_project_entity (project_id, entity_type),
    INDEX idx_template_name (template_name),
    INDEX idx_is_active (is_active)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

-- ============================================================================
-- TABLE: default_enrichment_templates
-- Purpose: Store system-wide default enrichment templates
-- ============================================================================

CREATE TABLE IF NOT EXISTS default_enrichment_templates (
    -- Primary key
    id VARCHAR(50) NOT NULL PRIMARY KEY,

    -- Entity type
    entity_type ENUM('Class', 'Method', 'Module') NOT NULL,

    -- Template metadata
    template_name VARCHAR(255) NOT NULL,
    template_version VARCHAR(20) NOT NULL DEFAULT '1.0',
    description TEXT NOT NULL,

    -- Main prompt template
    prompt_template LONGTEXT NOT NULL,

    -- Required output fields (JSON array of FieldDefinition)
    required_fields JSON NOT NULL,

    -- Display order
    display_order INT NOT NULL DEFAULT 0,

    -- Timestamps
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,

    -- Indexes
    UNIQUE KEY unique_entity_template (entity_type),
    INDEX idx_entity_type (entity_type)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

-- ============================================================================
-- INSERT: Default enrichment templates
-- ============================================================================

-- Default Class Enrichment Template
INSERT INTO default_enrichment_templates (id, entity_type, template_name, template_version, description, prompt_template, required_fields, display_order)
VALUES (
    'default-class-v1',
    'Class',
    'Default Class Enrichment',
    '1.0',
    'Standard enrichment template for classes with 30+ fields including feature assignment, architectural role, and complexity analysis.',
    '# Task: Analyze the following class and extract metadata

## Project Context
{{system_prompt}}

## Available Features (MUST choose from this list)
{{#each features}}
- **{{this.code}}**: {{this.name}} - {{this.description}}
{{/each}}

## Class to Analyze
- **Name**: {{class_name}}
- **Qualified Name**: {{qualified_name}}
- **File**: {{file_path}}
- **Language**: {{language}}

```{{language}}
{{source_code}}
```

## Instructions
Analyze this class and provide the following information in JSON format:

1. **feature_code**: Which feature does this class belong to? (MUST be from the list above)
2. **business_purpose**: What business problem does this class solve? (1-2 sentences)
3. **layer**: Which architectural layer? (Presentation, Application, Business, DataAccess, Infrastructure, CrossCutting)
4. **architectural_role**: Primary role (Controller, Service, Repository, Entity, DTO, Utility, Factory, Other)
5. **complexity_level**: Overall complexity (Low, Medium, High, VeryHigh)
6. **design_patterns**: List of design patterns used
7. **code_smells**: Any code smells detected
8. **security_concerns**: Security-related issues
9. **summary**: 1-2 sentence summary for search

## Output Format
Return ONLY valid JSON matching the required fields.',
    '[
        {"field_name": "feature_code", "field_type": "String", "description": "Feature code from the defined list", "is_required": true},
        {"field_name": "business_purpose", "field_type": "String", "description": "Business purpose (1-2 sentences)", "is_required": true},
        {"field_name": "layer", "field_type": {"Enum": ["Presentation", "Application", "Business", "DataAccess", "Infrastructure", "CrossCutting"]}, "description": "Architectural layer", "is_required": true},
        {"field_name": "architectural_role", "field_type": {"Enum": ["Controller", "Service", "Repository", "Entity", "DTO", "Utility", "Factory", "Other"]}, "description": "Primary architectural role", "is_required": true},
        {"field_name": "complexity_level", "field_type": {"Enum": ["Low", "Medium", "High", "VeryHigh"]}, "description": "Overall complexity", "is_required": true},
        {"field_name": "design_patterns", "field_type": {"Array": "String"}, "description": "Design patterns used", "is_required": false},
        {"field_name": "code_smells", "field_type": {"Array": "String"}, "description": "Code smells detected", "is_required": false},
        {"field_name": "security_concerns", "field_type": {"Array": "String"}, "description": "Security concerns", "is_required": false},
        {"field_name": "summary", "field_type": "String", "description": "1-2 sentence summary", "is_required": true}
    ]',
    1
);

-- Default Method Enrichment Template
INSERT INTO default_enrichment_templates (id, entity_type, template_name, template_version, description, prompt_template, required_fields, display_order)
VALUES (
    'default-method-v1',
    'Method',
    'Default Method Enrichment',
    '1.0',
    'Standard enrichment template for methods with 35+ fields including logic steps, error scenarios, and complexity analysis.',
    '# Task: Analyze the following method and extract metadata

## Project Context
{{system_prompt}}

## Available Features
{{#each features}}
- **{{this.code}}**: {{this.name}}
{{/each}}

## Method to Analyze
- **Name**: {{method_name}}
- **Class**: {{class_name}}
- **Qualified Name**: {{qualified_name}}
- **File**: {{file_path}}
- **Language**: {{language}}

```{{language}}
{{source_code}}
```

## Instructions
Analyze this method and provide the following information in JSON format:

1. **feature_code**: Which feature does this method belong to?
2. **business_purpose**: What does this method do from a business perspective?
3. **logic_steps**: Step-by-step description of the logic (array of strings)
4. **input_validation**: How are inputs validated?
5. **error_scenarios**: Possible error conditions
6. **time_complexity**: Big O notation for time complexity
7. **space_complexity**: Big O notation for space complexity
8. **test_scenarios**: Suggested test cases
9. **summary**: 1-2 sentence summary

## Output Format
Return ONLY valid JSON.',
    '[
        {"field_name": "feature_code", "field_type": "String", "description": "Feature code", "is_required": true},
        {"field_name": "business_purpose", "field_type": "String", "description": "Business purpose", "is_required": true},
        {"field_name": "logic_steps", "field_type": {"Array": "String"}, "description": "Step-by-step logic", "is_required": true},
        {"field_name": "input_validation", "field_type": "String", "description": "Input validation approach", "is_required": false},
        {"field_name": "error_scenarios", "field_type": {"Array": "String"}, "description": "Possible errors", "is_required": false},
        {"field_name": "time_complexity", "field_type": "String", "description": "Time complexity (Big O)", "is_required": false},
        {"field_name": "space_complexity", "field_type": "String", "description": "Space complexity (Big O)", "is_required": false},
        {"field_name": "test_scenarios", "field_type": {"Array": "String"}, "description": "Suggested tests", "is_required": false},
        {"field_name": "summary", "field_type": "String", "description": "1-2 sentence summary", "is_required": true}
    ]',
    2
);

-- Default Module Enrichment Template
INSERT INTO default_enrichment_templates (id, entity_type, template_name, template_version, description, prompt_template, required_fields, display_order)
VALUES (
    'default-module-v1',
    'Module',
    'Default Module Enrichment',
    '1.0',
    'Standard enrichment template for modules with business capabilities and cohesion analysis.',
    '# Task: Analyze the following module and extract metadata

## Project Context
{{system_prompt}}

## Available Features
{{#each features}}
- **{{this.code}}**: {{this.name}}
{{/each}}

## Module to Analyze
- **Name**: {{module_name}}
- **Qualified Name**: {{qualified_name}}
- **File**: {{file_path}}
- **Language**: {{language}}
- **Exports**: {{exports}}

## Instructions
Analyze this module and provide the following information in JSON format:

1. **feature_codes**: Which features does this module support? (array)
2. **business_capabilities**: What business capabilities does this module provide?
3. **module_role**: Role in the system (Core, Support, Integration, Utility)
4. **cohesion_level**: How cohesive is this module? (High, Medium, Low)
5. **coupling_level**: How coupled is this module? (Low, Medium, High)
6. **summary**: 1-2 sentence summary

## Output Format
Return ONLY valid JSON.',
    '[
        {"field_name": "feature_codes", "field_type": {"Array": "String"}, "description": "Feature codes", "is_required": true},
        {"field_name": "business_capabilities", "field_type": {"Array": "String"}, "description": "Business capabilities", "is_required": true},
        {"field_name": "module_role", "field_type": {"Enum": ["Core", "Support", "Integration", "Utility"]}, "description": "Module role", "is_required": true},
        {"field_name": "cohesion_level", "field_type": {"Enum": ["High", "Medium", "Low"]}, "description": "Cohesion level", "is_required": true},
        {"field_name": "coupling_level", "field_type": {"Enum": ["Low", "Medium", "High"]}, "description": "Coupling level", "is_required": true},
        {"field_name": "summary", "field_type": "String", "description": "1-2 sentence summary", "is_required": true}
    ]',
    3
);

-- ============================================================================
-- COMMENTS
-- ============================================================================

ALTER TABLE enrichment_templates COMMENT = 'Custom enrichment prompt templates per project with JSON field definitions';
ALTER TABLE default_enrichment_templates COMMENT = 'System-wide default enrichment templates for Class, Method, Module';
