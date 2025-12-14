-- Migration: Add node_classification support for Two-Step Enrichment
-- Task: P9-040 - Implement Two-Step Enrichment System
-- Description: Add node_classification field for classification-based template selection
-- Date: 2025-12-12

-- ============================================================================
-- STEP 1: Add node_classifications column to enrichment_templates
-- ============================================================================

-- This allows templates to specify which classifications they apply to
-- E.g., ["Entity", "DTO"] means this template is for Entity and DTO classified classes
ALTER TABLE enrichment_templates
ADD COLUMN node_classifications JSON DEFAULT NULL
COMMENT 'Array of node_classification values this template applies to. E.g., ["Entity", "DTO", "Service"]';

-- ============================================================================
-- STEP 2: Add node_classifications column to default_enrichment_templates
-- ============================================================================

ALTER TABLE default_enrichment_templates
ADD COLUMN node_classifications JSON DEFAULT NULL
COMMENT 'Array of node_classification values this default template applies to';

-- Remove the unique constraint on entity_type to allow multiple templates per entity type
ALTER TABLE default_enrichment_templates
DROP INDEX unique_entity_template;

-- Add new index for entity_type lookup (non-unique)
CREATE INDEX idx_default_templates_entity_type
ON default_enrichment_templates (entity_type);

-- ============================================================================
-- STEP 3: Add node_classification column to enrichment_rules
-- ============================================================================

-- Rules can now filter by node_classification in addition to path/node_type
ALTER TABLE enrichment_rules
ADD COLUMN node_classification VARCHAR(100) DEFAULT NULL
COMMENT 'Required node_classification for this rule to match. E.g., "Entity", "Controller"';

-- Add index for efficient rule matching
CREATE INDEX idx_enrichment_rules_classification
ON enrichment_rules (project_id, node_type, node_classification);

-- ============================================================================
-- STEP 4: Create classification_templates table for Step 1 prompts
-- ============================================================================

CREATE TABLE IF NOT EXISTS classification_templates (
    -- Primary key
    id CHAR(36) NOT NULL PRIMARY KEY,

    -- Foreign key to projects table (NULL = system default)
    project_id CHAR(36) DEFAULT NULL,

    -- Node type this classification template applies to
    node_type ENUM('Class', 'Method', 'Module', 'Function', 'Interface', 'Enum', 'Struct') NOT NULL,

    -- Template metadata
    template_name VARCHAR(255) NOT NULL,
    description TEXT DEFAULT NULL,

    -- Valid classification values for this node type (JSON array of strings)
    -- E.g., ["Entity", "DTO", "Service", "Controller", "Repository", "Utility", "Unknown"]
    classification_values JSON NOT NULL,

    -- Detection rules for pre-LLM classification (JSON array of DetectionRule)
    -- Structure: [{"classification": "Entity", "conditions": {...}, "confidence": 0.95}]
    detection_rules JSON DEFAULT NULL
    COMMENT 'Pre-LLM heuristic rules: annotations, name patterns, inheritance',

    -- Prompt template for LLM classification (Handlebars format)
    prompt_template LONGTEXT NOT NULL,

    -- Optional system prompt override
    system_prompt TEXT DEFAULT NULL,

    -- Model configuration for classification (use small/fast model)
    -- E.g., {"model": "gemini-1.5-flash", "temperature": 0.1, "max_tokens": 200}
    model_config JSON DEFAULT NULL
    COMMENT 'LLM model config for classification. Recommend small/fast model for cost efficiency.',

    -- Is this the active template for this node type?
    is_active BOOLEAN NOT NULL DEFAULT TRUE,

    -- Is this a system-provided default template?
    is_system BOOLEAN NOT NULL DEFAULT FALSE,

    -- Timestamps
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,

    -- Foreign key constraints (project_id can be NULL for system templates)
    FOREIGN KEY (project_id) REFERENCES projects(id) ON DELETE CASCADE,

    -- Indexes
    INDEX idx_classification_project_node_type (project_id, node_type),
    INDEX idx_classification_active (is_active),
    INDEX idx_classification_system (is_system)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci
COMMENT = 'Classification templates for Step 1 of Two-Step Enrichment process';

-- ============================================================================
-- STEP 5: Insert default classification templates
-- ============================================================================

-- Class Classification Template
INSERT INTO classification_templates (
    id, project_id, node_type, template_name, description,
    classification_values, detection_rules, prompt_template,
    model_config, is_active, is_system
) VALUES (
    'default-class-classification',
    NULL,
    'Class',
    'Default Class Classification',
    'Classifies classes into categories: Entity, DTO, Service, Controller, Repository, View, BatchJob, Exception, Config, Utility, Factory, Mapper, Validator, Client, Unknown',
    '["Entity", "DTO", "Service", "Controller", "Repository", "View", "BatchJob", "Exception", "Config", "Utility", "Factory", "Mapper", "Validator", "Client", "Unknown"]',
    '[
        {"classification": "Entity", "conditions": {"annotations": ["@Entity", "@Table", "@Document", "@Model"], "extends_classes": ["BaseEntity", "AbstractEntity"]}, "confidence": 0.95},
        {"classification": "Controller", "conditions": {"annotations": ["@Controller", "@RestController", "@RequestMapping"], "name_patterns": [".*Controller$"]}, "confidence": 0.95},
        {"classification": "Service", "conditions": {"annotations": ["@Service", "@Component"], "name_patterns": [".*Service$", ".*ServiceImpl$"]}, "confidence": 0.90},
        {"classification": "Repository", "conditions": {"annotations": ["@Repository"], "implements_interfaces": ["JpaRepository", "CrudRepository"], "name_patterns": [".*Repository$", ".*Dao$"]}, "confidence": 0.95},
        {"classification": "DTO", "conditions": {"name_patterns": [".*DTO$", ".*Dto$", ".*Request$", ".*Response$", ".*Payload$"]}, "confidence": 0.85},
        {"classification": "Exception", "conditions": {"extends_classes": ["Exception", "RuntimeException", "Error", "Throwable"], "name_patterns": [".*Exception$", ".*Error$"]}, "confidence": 0.95},
        {"classification": "Config", "conditions": {"annotations": ["@Configuration", "@ConfigurationProperties"], "name_patterns": [".*Config$", ".*Configuration$", ".*Settings$"]}, "confidence": 0.90},
        {"classification": "View", "conditions": {"annotations": ["@Component"], "name_patterns": [".*View$", ".*Screen$", ".*Page$", ".*Component$"], "path_patterns": ["**/views/**", "**/screens/**", "**/pages/**", "**/components/**"]}, "confidence": 0.85},
        {"classification": "BatchJob", "conditions": {"annotations": ["@Scheduled", "@Job"], "name_patterns": [".*Job$", ".*Task$", ".*Worker$", ".*Scheduler$"]}, "confidence": 0.90},
        {"classification": "Utility", "conditions": {"name_patterns": [".*Utils$", ".*Util$", ".*Helper$", ".*Helpers$"]}, "confidence": 0.85},
        {"classification": "Factory", "conditions": {"annotations": ["@Bean"], "name_patterns": [".*Factory$"]}, "confidence": 0.85},
        {"classification": "Mapper", "conditions": {"name_patterns": [".*Mapper$", ".*Converter$", ".*Transformer$"]}, "confidence": 0.85},
        {"classification": "Validator", "conditions": {"annotations": ["@Valid", "@Validated"], "name_patterns": [".*Validator$"]}, "confidence": 0.85},
        {"classification": "Client", "conditions": {"annotations": ["@FeignClient"], "name_patterns": [".*Client$", ".*Api$"]}, "confidence": 0.85}
    ]',
    'Classify this class into one of the following categories:
{{classification_values}}

Source code:
```{{language}}
{{source_code}}
```

Context:
- Class name: {{name}}
- File path: {{file_path}}
- Package: {{package_name}}
- Extends: {{extends_class}}
- Implements: {{implements_interfaces}}
- Annotations: {{annotations}}

Instructions:
1. Analyze the class structure, naming conventions, annotations, and inheritance
2. Select the MOST appropriate classification from the list
3. If no clear match, choose "Unknown"

Return ONLY valid JSON:
{
  "node_classification": "<classification>",
  "confidence": <0.0-1.0>,
  "reason": "<brief explanation in 1 sentence>"
}',
    '{"model": "gemini-1.5-flash", "temperature": 0.1, "max_tokens": 200}',
    TRUE,
    TRUE
);

-- Method Classification Template
INSERT INTO classification_templates (
    id, project_id, node_type, template_name, description,
    classification_values, detection_rules, prompt_template,
    model_config, is_active, is_system
) VALUES (
    'default-method-classification',
    NULL,
    'Method',
    'Default Method Classification',
    'Classifies methods into categories: APIHandler, EventHandler, CRUD, Validator, BusinessLogic, Getter, Setter, Constructor, Factory, Callback, Lifecycle, Unknown',
    '["APIHandler", "EventHandler", "CRUD", "Validator", "BusinessLogic", "Getter", "Setter", "Constructor", "Factory", "Callback", "Lifecycle", "Unknown"]',
    '[
        {"classification": "APIHandler", "conditions": {"annotations": ["@GetMapping", "@PostMapping", "@PutMapping", "@DeleteMapping", "@PatchMapping", "@RequestMapping"]}, "confidence": 0.95},
        {"classification": "EventHandler", "conditions": {"annotations": ["@EventListener", "@Subscribe"], "name_patterns": ["on.*", "handle.*"]}, "confidence": 0.85},
        {"classification": "Getter", "conditions": {"name_patterns": ["^get[A-Z].*", "^is[A-Z].*", "^has[A-Z].*"], "parameter_count": 0, "max_lines": 3}, "confidence": 0.90},
        {"classification": "Setter", "conditions": {"name_patterns": ["^set[A-Z].*"], "parameter_count": 1, "max_lines": 3}, "confidence": 0.90},
        {"classification": "Constructor", "conditions": {"name_patterns": ["__init__", "constructor", "^<init>$"]}, "confidence": 0.95},
        {"classification": "CRUD", "conditions": {"name_patterns": ["^(create|save|insert|add|get|find|read|fetch|update|modify|delete|remove).*"]}, "confidence": 0.80},
        {"classification": "Validator", "conditions": {"name_patterns": ["^(validate|check|verify|assert).*"]}, "confidence": 0.85},
        {"classification": "Factory", "conditions": {"name_patterns": ["^(create|build|make|of|from|new).*"], "return_type_not_void": true}, "confidence": 0.80},
        {"classification": "Lifecycle", "conditions": {"annotations": ["@PostConstruct", "@PreDestroy"], "name_patterns": ["^(init|destroy|setup|teardown|cleanup).*"]}, "confidence": 0.85},
        {"classification": "Callback", "conditions": {"name_patterns": ["^(on|after|before).*"]}, "confidence": 0.75}
    ]',
    'Classify this method into one of the following categories:
{{classification_values}}

Source code:
```{{language}}
{{source_code}}
```

Context:
- Method name: {{name}}
- Class name: {{class_name}}
- File path: {{file_path}}
- Signature: {{signature}}
- Annotations: {{annotations}}
- Line count: {{line_count}}

Instructions:
1. Analyze the method signature, naming, annotations, and body
2. Select the MOST appropriate classification
3. Simple getters/setters should be classified as Getter/Setter
4. If no clear match, choose "Unknown"

Return ONLY valid JSON:
{
  "node_classification": "<classification>",
  "confidence": <0.0-1.0>,
  "reason": "<brief explanation in 1 sentence>"
}',
    '{"model": "gemini-1.5-flash", "temperature": 0.1, "max_tokens": 200}',
    TRUE,
    TRUE
);

-- Function Classification Template
INSERT INTO classification_templates (
    id, project_id, node_type, template_name, description,
    classification_values, detection_rules, prompt_template,
    model_config, is_active, is_system
) VALUES (
    'default-function-classification',
    NULL,
    'Function',
    'Default Function Classification',
    'Classifies standalone functions: Handler, Processor, Validator, Transformer, BatchStep, Utility, Factory, Unknown',
    '["Handler", "Processor", "Validator", "Transformer", "BatchStep", "Utility", "Factory", "Unknown"]',
    '[
        {"classification": "Handler", "conditions": {"name_patterns": ["^handle.*", "^process.*", "^on.*"], "path_patterns": ["**/handlers/**", "**/api/**"]}, "confidence": 0.85},
        {"classification": "Processor", "conditions": {"name_patterns": ["^process.*", "^run.*", "^execute.*"]}, "confidence": 0.80},
        {"classification": "Validator", "conditions": {"name_patterns": ["^validate.*", "^check.*", "^verify.*", "^is_valid.*"]}, "confidence": 0.85},
        {"classification": "Transformer", "conditions": {"name_patterns": ["^transform.*", "^convert.*", "^map.*", "^to_.*", "^from_.*"]}, "confidence": 0.85},
        {"classification": "BatchStep", "conditions": {"name_patterns": ["^step_.*", "^task_.*", "^job_.*"], "path_patterns": ["**/batch/**", "**/jobs/**", "**/tasks/**"]}, "confidence": 0.85},
        {"classification": "Factory", "conditions": {"name_patterns": ["^create.*", "^build.*", "^make.*", "^new_.*"]}, "confidence": 0.80},
        {"classification": "Utility", "conditions": {"name_patterns": ["^util_.*", "^helper_.*", "^format.*", "^parse.*"], "path_patterns": ["**/utils/**", "**/helpers/**"]}, "confidence": 0.80}
    ]',
    'Classify this function into one of the following categories:
{{classification_values}}

Source code:
```{{language}}
{{source_code}}
```

Context:
- Function name: {{name}}
- File path: {{file_path}}
- Module: {{module_name}}
- Signature: {{signature}}

Instructions:
1. Analyze the function name, signature, and body
2. Select the MOST appropriate classification
3. If no clear match, choose "Unknown"

Return ONLY valid JSON:
{
  "node_classification": "<classification>",
  "confidence": <0.0-1.0>,
  "reason": "<brief explanation in 1 sentence>"
}',
    '{"model": "gemini-1.5-flash", "temperature": 0.1, "max_tokens": 200}',
    TRUE,
    TRUE
);

-- Enum Classification Template
INSERT INTO classification_templates (
    id, project_id, node_type, template_name, description,
    classification_values, detection_rules, prompt_template,
    model_config, is_active, is_system
) VALUES (
    'default-enum-classification',
    NULL,
    'Enum',
    'Default Enum Classification',
    'Classifies enums: StatusEnum, TypeEnum, ErrorCodeEnum, ConfigEnum, FlagEnum, Unknown',
    '["StatusEnum", "TypeEnum", "ErrorCodeEnum", "ConfigEnum", "FlagEnum", "Unknown"]',
    '[
        {"classification": "StatusEnum", "conditions": {"name_patterns": [".*Status$", ".*State$"]}, "confidence": 0.90},
        {"classification": "TypeEnum", "conditions": {"name_patterns": [".*Type$", ".*Category$", ".*Kind$"]}, "confidence": 0.90},
        {"classification": "ErrorCodeEnum", "conditions": {"name_patterns": [".*Error$", ".*ErrorCode$", "ErrorCode.*"]}, "confidence": 0.90},
        {"classification": "ConfigEnum", "conditions": {"name_patterns": [".*Config$", ".*Option$", ".*Mode$", ".*Setting$"]}, "confidence": 0.85},
        {"classification": "FlagEnum", "conditions": {"name_patterns": [".*Flag$", "Is.*"]}, "confidence": 0.85}
    ]',
    'Classify this enum into one of the following categories:
{{classification_values}}

Source code:
```{{language}}
{{source_code}}
```

Context:
- Enum name: {{name}}
- File path: {{file_path}}
- Values: {{enum_values}}

Instructions:
1. Analyze the enum name and values
2. Select the MOST appropriate classification
3. If no clear match, choose "Unknown"

Return ONLY valid JSON:
{
  "node_classification": "<classification>",
  "confidence": <0.0-1.0>,
  "reason": "<brief explanation in 1 sentence>"
}',
    '{"model": "gemini-1.5-flash", "temperature": 0.1, "max_tokens": 200}',
    TRUE,
    TRUE
);

-- Module Classification Template
INSERT INTO classification_templates (
    id, project_id, node_type, template_name, description,
    classification_values, detection_rules, prompt_template,
    model_config, is_active, is_system
) VALUES (
    'default-module-classification',
    NULL,
    'Module',
    'Default Module Classification',
    'Classifies modules/packages: DomainModule, InfraModule, APIModule, UIModule, DataModule, UtilModule, ConfigModule, Unknown',
    '["DomainModule", "InfraModule", "APIModule", "UIModule", "DataModule", "UtilModule", "ConfigModule", "Unknown"]',
    '[
        {"classification": "DomainModule", "conditions": {"path_patterns": ["**/domain/**", "**/core/**", "**/business/**", "**/model/**"]}, "confidence": 0.85},
        {"classification": "InfraModule", "conditions": {"path_patterns": ["**/infra/**", "**/infrastructure/**", "**/external/**"]}, "confidence": 0.85},
        {"classification": "APIModule", "conditions": {"path_patterns": ["**/api/**", "**/controllers/**", "**/handlers/**", "**/rest/**", "**/graphql/**"]}, "confidence": 0.85},
        {"classification": "UIModule", "conditions": {"path_patterns": ["**/ui/**", "**/views/**", "**/pages/**", "**/components/**", "**/screens/**"]}, "confidence": 0.85},
        {"classification": "DataModule", "conditions": {"path_patterns": ["**/data/**", "**/repositories/**", "**/dao/**", "**/persistence/**"]}, "confidence": 0.85},
        {"classification": "UtilModule", "conditions": {"path_patterns": ["**/util/**", "**/utils/**", "**/common/**", "**/shared/**", "**/helpers/**"]}, "confidence": 0.85},
        {"classification": "ConfigModule", "conditions": {"path_patterns": ["**/config/**", "**/settings/**", "**/configuration/**"]}, "confidence": 0.85}
    ]',
    'Classify this module/package into one of the following categories:
{{classification_values}}

Context:
- Module name: {{name}}
- Full path: {{file_path}}
- Exports: {{exports}}

Instructions:
1. Analyze the module path and exports
2. Select the MOST appropriate classification based on path patterns
3. If no clear match, choose "Unknown"

Return ONLY valid JSON:
{
  "node_classification": "<classification>",
  "confidence": <0.0-1.0>,
  "reason": "<brief explanation in 1 sentence>"
}',
    '{"model": "gemini-1.5-flash", "temperature": 0.1, "max_tokens": 200}',
    TRUE,
    TRUE
);

-- ============================================================================
-- STEP 6: Update existing default_enrichment_templates with node_classifications
-- ============================================================================

-- Update default Class template to apply to all class classifications
UPDATE default_enrichment_templates
SET node_classifications = '["Entity", "DTO", "Service", "Controller", "Repository", "View", "BatchJob", "Exception", "Config", "Utility", "Factory", "Mapper", "Validator", "Client", "Unknown"]'
WHERE id = 'default-class-v1';

-- Update default Method template to apply to all method classifications
UPDATE default_enrichment_templates
SET node_classifications = '["APIHandler", "EventHandler", "CRUD", "Validator", "BusinessLogic", "Getter", "Setter", "Constructor", "Factory", "Callback", "Lifecycle", "Unknown"]'
WHERE id = 'default-method-v1';

-- Update default Module template to apply to all module classifications
UPDATE default_enrichment_templates
SET node_classifications = '["DomainModule", "InfraModule", "APIModule", "UIModule", "DataModule", "UtilModule", "ConfigModule", "Unknown"]'
WHERE id = 'default-module-v1';

-- ============================================================================
-- VERIFICATION
-- ============================================================================

-- Verify enrichment_templates columns
SELECT COLUMN_NAME, COLUMN_TYPE, COLUMN_COMMENT
FROM INFORMATION_SCHEMA.COLUMNS
WHERE TABLE_SCHEMA = DATABASE()
  AND TABLE_NAME = 'enrichment_templates'
  AND COLUMN_NAME = 'node_classifications';

-- Verify enrichment_rules columns
SELECT COLUMN_NAME, COLUMN_TYPE, COLUMN_COMMENT
FROM INFORMATION_SCHEMA.COLUMNS
WHERE TABLE_SCHEMA = DATABASE()
  AND TABLE_NAME = 'enrichment_rules'
  AND COLUMN_NAME = 'node_classification';

-- Verify classification_templates table exists
SELECT COUNT(*) as classification_template_count
FROM classification_templates;

-- Verify default classification templates were inserted
SELECT id, node_type, template_name, is_system
FROM classification_templates
WHERE is_system = TRUE;
