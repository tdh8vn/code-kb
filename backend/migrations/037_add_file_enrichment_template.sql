-- Migration: Add Default File Enrichment Template
-- Task: File Enrichment Feature (Two-Phase File Enrichment)
-- Description: Insert default enrichment template for File entity type
-- Date: 2025-12-22

-- ============================================================================
-- STEP 1: ALTER ENUM to include 'File' value
-- ============================================================================

ALTER TABLE default_enrichment_templates
MODIFY COLUMN entity_type ENUM('Class', 'Method', 'Module', 'File')
COLLATE utf8mb4_unicode_ci NOT NULL;

-- Also update enrichment_templates table if it has the same ENUM
ALTER TABLE enrichment_templates
MODIFY COLUMN entity_type ENUM('Class', 'Method', 'Module', 'File')
COLLATE utf8mb4_unicode_ci NOT NULL;

-- ============================================================================
-- STEP 2: FILE ENRICHMENT TEMPLATE (Phase 1: Analysis)
-- Applies to: File nodes
-- Purpose: Extract file metadata
-- ============================================================================

INSERT INTO default_enrichment_templates (
    id, entity_type, template_name, template_version, description,
    prompt_template, required_fields, node_classifications, display_order
) VALUES (
    'tmpl-file-v1',
    'File',
    'File Enrichment Template',
    '1.0',
    'Two-phase enrichment for files. Phase 1 extracts file metadata (file_type, main_functions, key_concepts, dependencies, summary, keywords). Phase 2 discovers relationships between files in the project.',
    '# Task: Analyze File for Documentation

## Project Context
{{system_prompt}}

## File Information
- File Name: {{name}}
- File Path: {{file_path}}
- Extension: {{extension}}
- Language: {{language}}

## File Content
```{{language}}
{{source_code}}
```

## Instructions
Analyze this file and extract the following information:

1. **file_type**: A short description of what type of file this is (e.g., "React component", "REST API controller", "Database model", "Configuration file", "Test file")

2. **main_functions**: List of main functions, classes, or components defined in this file (max 10)

3. **key_concepts**: Important concepts, algorithms, patterns, or domain-specific logic found in this file (max 5)

4. **dependencies**: External libraries or imports used (max 10)

5. **summary**: A 2-3 sentence summary of what this file does and its purpose in the project

6. **keywords**: Keywords for search, including non-English terms for domain concepts (max 10)

Return ONLY valid JSON matching the schema.',
    '[
        {"field_name": "file_type", "field_type": "String", "description": "Description of file type (e.g., React component, REST controller)", "is_required": true},
        {"field_name": "main_functions", "field_type": {"Array": "String"}, "description": "Main functions, classes, or components defined (max 10)", "is_required": true},
        {"field_name": "key_concepts", "field_type": {"Array": "String"}, "description": "Important concepts, patterns, or algorithms (max 5)", "is_required": false},
        {"field_name": "dependencies", "field_type": {"Array": "String"}, "description": "External libraries or imports (max 10)", "is_required": false},
        {"field_name": "summary", "field_type": "String", "description": "2-3 sentence summary of file purpose", "is_required": true},
        {"field_name": "keywords", "field_type": {"Array": "String"}, "description": "Search keywords (max 10)", "is_required": false}
    ]',
    '[]',
    80
);

-- ============================================================================
-- STEP 3: FILE RELATIONSHIP TEMPLATE (Phase 2: Relationship Discovery)
-- This is used by the FileEnrichmentService for Phase 2
-- Stored separately for reference but used programmatically
-- ============================================================================

INSERT INTO default_enrichment_templates (
    id, entity_type, template_name, template_version, description,
    prompt_template, required_fields, node_classifications, display_order
) VALUES (
    'tmpl-file-relationship-v1',
    'File',
    'File Relationship Discovery Template',
    '1.0',
    'Phase 2 template for discovering relationships between files. Creates FILE_DIRECT_MATCH, FILE_PARTIAL_MATCH, FILE_REFERENCES, and FILE_UTILITY edges.',
    '# Task: Discover File Relationships

## Project Context
{{system_prompt}}

## Source File Analysis
- Path: {{source_file_path}}
- Type: {{source_file_type}}
- Summary: {{source_summary}}
- Key Concepts: {{source_key_concepts}}
- Dependencies: {{source_dependencies}}

## Project Files
{{project_files_list}}

## Instructions
For each file that has a meaningful relationship with the source file, provide:

1. **relationship_type**: One of:
   - `direct_match`: Files that directly implement or extend the same functionality
   - `partial_match`: Files that share some functionality or patterns
   - `reference`: Files that are referenced by or reference the source file
   - `utility`: Utility files that could help with the source file functionality

2. **confidence_score**: How confident you are in this relationship (0.0 - 1.0)

3. **helpful_aspects**: Specific aspects of the target file that could help (max 3)

4. **potential_contributions**: How the target file contributes to source file functionality (max 3)

5. **usage_suggestions**: A detailed suggestion on how to use the target file with source

Rules:
- Only include files with meaningful relationships (confidence > 0.5)
- Maximum 10 relationships per file
- Focus on functional relationships, not just import/export

Return ONLY valid JSON.',
    '[
        {"field_name": "relationships", "field_type": {"Array": {"Object": {"target_file_path": "String", "relationship_type": {"Enum": ["direct_match", "partial_match", "reference", "utility"]}, "confidence_score": "Float", "helpful_aspects": {"Array": "String"}, "potential_contributions": {"Array": "String"}, "usage_suggestions": "String"}}}, "description": "Discovered file relationships", "is_required": true}
    ]',
    '[]',
    81
);
