-- Migration: Add output_fields and edge_rules to default_enrichment_templates
-- Task: Enable automatic BELONGS_TO_FEATURE edge creation from enrichment
-- Description:
--   1. Add output_fields and edge_rules columns to default_enrichment_templates
--   2. Update default templates with edge_rules to create BELONGS_TO_FEATURE edges
-- Date: 2025-12-12

-- ============================================================================
-- ALTER TABLE: default_enrichment_templates
-- Add output_fields and edge_rules columns to match enrichment_templates schema
-- ============================================================================

-- Check if columns exist and add them if not
-- MySQL 8.0 doesn't support IF NOT EXISTS for ADD COLUMN, so we use a procedure

DELIMITER //

DROP PROCEDURE IF EXISTS add_columns_if_not_exists//

CREATE PROCEDURE add_columns_if_not_exists()
BEGIN
    -- Add output_fields column if it doesn't exist
    IF NOT EXISTS (
        SELECT 1 FROM information_schema.columns
        WHERE table_schema = DATABASE()
        AND table_name = 'default_enrichment_templates'
        AND column_name = 'output_fields'
    ) THEN
        ALTER TABLE default_enrichment_templates
        ADD COLUMN output_fields JSON DEFAULT NULL
        COMMENT 'Additional output fields for LLM extraction (JSON array)'
        AFTER required_fields;
    END IF;

    -- Add edge_rules column if it doesn't exist
    IF NOT EXISTS (
        SELECT 1 FROM information_schema.columns
        WHERE table_schema = DATABASE()
        AND table_name = 'default_enrichment_templates'
        AND column_name = 'edge_rules'
    ) THEN
        ALTER TABLE default_enrichment_templates
        ADD COLUMN edge_rules JSON DEFAULT NULL
        COMMENT 'Edge creation rules (JSON array)'
        AFTER output_fields;
    END IF;
END//

DELIMITER ;

-- Execute the procedure
CALL add_columns_if_not_exists();

-- Clean up
DROP PROCEDURE IF EXISTS add_columns_if_not_exists;

-- ============================================================================
-- UPDATE: Default Class Template with Feature Edge Rule
-- ============================================================================

UPDATE default_enrichment_templates
SET
    output_fields = JSON_ARRAY(
        JSON_OBJECT(
            'name', 'feature_code',
            'field_type', 'string',
            'description', 'Feature code this class belongs to (from defined features list)',
            'required', true
        )
    ),
    edge_rules = JSON_ARRAY(
        JSON_OBJECT(
            'field', 'feature_code',
            'edge_type', 'BELONGS_TO_FEATURE',
            'target_node_type', 'Feature',
            'match_strategy', 'qualified_name',
            'target_property', 'code'
        )
    ),
    template_version = '1.1',
    updated_at = NOW()
WHERE id = 'default-class-v1';

-- ============================================================================
-- UPDATE: Default Method Template with Feature Edge Rule
-- ============================================================================

UPDATE default_enrichment_templates
SET
    output_fields = JSON_ARRAY(
        JSON_OBJECT(
            'name', 'feature_code',
            'field_type', 'string',
            'description', 'Feature code this method belongs to (from defined features list)',
            'required', true
        )
    ),
    edge_rules = JSON_ARRAY(
        JSON_OBJECT(
            'field', 'feature_code',
            'edge_type', 'BELONGS_TO_FEATURE',
            'target_node_type', 'Feature',
            'match_strategy', 'qualified_name',
            'target_property', 'code'
        )
    ),
    template_version = '1.1',
    updated_at = NOW()
WHERE id = 'default-method-v1';

-- ============================================================================
-- UPDATE: Default Module Template with Feature Edge Rules
-- Note: Module uses feature_codes (array) so needs different handling
-- ============================================================================

UPDATE default_enrichment_templates
SET
    output_fields = JSON_ARRAY(
        JSON_OBJECT(
            'name', 'feature_codes',
            'field_type', 'string_array',
            'description', 'Feature codes this module belongs to (from defined features list)',
            'required', true
        )
    ),
    edge_rules = JSON_ARRAY(
        JSON_OBJECT(
            'field', 'feature_codes',
            'edge_type', 'BELONGS_TO_FEATURE',
            'target_node_type', 'Feature',
            'match_strategy', 'qualified_name',
            'target_property', 'code'
        )
    ),
    template_version = '1.1',
    updated_at = NOW()
WHERE id = 'default-module-v1';

-- ============================================================================
-- VERIFICATION
-- ============================================================================

-- Verify the updates
SELECT
    id,
    entity_type,
    template_name,
    template_version,
    JSON_LENGTH(output_fields) as output_fields_count,
    JSON_LENGTH(edge_rules) as edge_rules_count
FROM default_enrichment_templates;

-- ============================================================================
-- COMMENTS
-- ============================================================================

-- Edge Rule Configuration:
-- - field: The output field from LLM response containing target identifier(s)
-- - edge_type: BELONGS_TO_FEATURE relationship
-- - target_node_type: Feature (business feature nodes)
-- - match_strategy: qualified_name (exact match)
-- - target_property: code (match against Feature.code property)
--
-- Flow:
-- 1. LLM extracts feature_code from entity during enrichment
-- 2. CustomEnrichmentService reads edge_rules from template
-- 3. For each feature_code value:
--    a. Find Feature node where code = feature_code
--    b. Create BELONGS_TO_FEATURE edge from entity to Feature
-- 4. Edge properties include confidence and assignment_method
