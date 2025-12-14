-- Migration: Add output_fields and edge_rules to 13 Classification-based Enrichment Templates
-- Task: Enable BELONGS_TO_FEATURE edge creation for all default templates
-- Description: Updates the 13 templates from migration 024 to include feature edge rules
-- Date: 2025-12-14
-- Related: Migration 022 (added columns), Migration 024 (created templates)

-- ============================================================================
-- UPDATE 1: TMPL_BASE (Base Template for Low Priority Nodes)
-- ============================================================================
UPDATE default_enrichment_templates
SET
    output_fields = JSON_ARRAY(
        JSON_OBJECT(
            'name', 'feature_code',
            'field_type', 'string',
            'description', 'Feature code this class belongs to (from defined features list)',
            'required', false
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
WHERE id = 'tmpl-base-v1';

-- ============================================================================
-- UPDATE 2: TMPL_ENTITY (Entity Classes)
-- ============================================================================
UPDATE default_enrichment_templates
SET
    output_fields = JSON_ARRAY(
        JSON_OBJECT(
            'name', 'feature_code',
            'field_type', 'string',
            'description', 'Feature code this entity belongs to (from defined features list)',
            'required', false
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
WHERE id = 'tmpl-entity-v1';

-- ============================================================================
-- UPDATE 3: TMPL_DTO (DTO Classes)
-- ============================================================================
UPDATE default_enrichment_templates
SET
    output_fields = JSON_ARRAY(
        JSON_OBJECT(
            'name', 'feature_code',
            'field_type', 'string',
            'description', 'Feature code this DTO belongs to (from defined features list)',
            'required', false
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
WHERE id = 'tmpl-dto-v1';

-- ============================================================================
-- UPDATE 4: TMPL_SERVICE (Service Classes)
-- ============================================================================
UPDATE default_enrichment_templates
SET
    required_fields = JSON_MERGE_PRESERVE(
        required_fields,
        JSON_ARRAY(
            JSON_OBJECT(
                'field_name', 'feature_code',
                'field_type', 'String',
                'description', 'Feature code this service belongs to',
                'is_required', false
            )
        )
    ),
    output_fields = JSON_ARRAY(
        JSON_OBJECT(
            'name', 'feature_code',
            'field_type', 'string',
            'description', 'Feature code this service belongs to (from defined features list)',
            'required', false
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
WHERE id = 'tmpl-service-v1';

-- ============================================================================
-- UPDATE 5: TMPL_API_CONTROLLER (Controller Classes)
-- ============================================================================
UPDATE default_enrichment_templates
SET
    required_fields = JSON_MERGE_PRESERVE(
        required_fields,
        JSON_ARRAY(
            JSON_OBJECT(
                'field_name', 'feature_code',
                'field_type', 'String',
                'description', 'Feature code this controller serves',
                'is_required', false
            )
        )
    ),
    output_fields = JSON_ARRAY(
        JSON_OBJECT(
            'name', 'feature_code',
            'field_type', 'string',
            'description', 'Feature code this controller belongs to (from defined features list)',
            'required', false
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
WHERE id = 'tmpl-api-controller-v1';

-- ============================================================================
-- UPDATE 6: TMPL_API_ENDPOINT (API Handler Methods)
-- ============================================================================
UPDATE default_enrichment_templates
SET
    required_fields = JSON_MERGE_PRESERVE(
        required_fields,
        JSON_ARRAY(
            JSON_OBJECT(
                'field_name', 'feature_code',
                'field_type', 'String',
                'description', 'Feature code this endpoint belongs to',
                'is_required', false
            )
        )
    ),
    output_fields = JSON_ARRAY(
        JSON_OBJECT(
            'name', 'feature_code',
            'field_type', 'string',
            'description', 'Feature code this endpoint belongs to (from defined features list)',
            'required', false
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
WHERE id = 'tmpl-api-endpoint-v1';

-- ============================================================================
-- UPDATE 7: TMPL_SCREEN (View/UI Classes)
-- ============================================================================
UPDATE default_enrichment_templates
SET
    required_fields = JSON_MERGE_PRESERVE(
        required_fields,
        JSON_ARRAY(
            JSON_OBJECT(
                'field_name', 'feature_code',
                'field_type', 'String',
                'description', 'Feature code this screen belongs to',
                'is_required', false
            )
        )
    ),
    output_fields = JSON_ARRAY(
        JSON_OBJECT(
            'name', 'feature_code',
            'field_type', 'string',
            'description', 'Feature code this screen belongs to (from defined features list)',
            'required', false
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
WHERE id = 'tmpl-screen-v1';

-- ============================================================================
-- UPDATE 8: TMPL_BATCH (Batch Job Classes)
-- ============================================================================
UPDATE default_enrichment_templates
SET
    required_fields = JSON_MERGE_PRESERVE(
        required_fields,
        JSON_ARRAY(
            JSON_OBJECT(
                'field_name', 'feature_code',
                'field_type', 'String',
                'description', 'Feature code this batch job belongs to',
                'is_required', false
            )
        )
    ),
    output_fields = JSON_ARRAY(
        JSON_OBJECT(
            'name', 'feature_code',
            'field_type', 'string',
            'description', 'Feature code this batch job belongs to (from defined features list)',
            'required', false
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
WHERE id = 'tmpl-batch-v1';

-- ============================================================================
-- UPDATE 9: TMPL_ERROR (Exception Classes)
-- ============================================================================
UPDATE default_enrichment_templates
SET
    required_fields = JSON_MERGE_PRESERVE(
        required_fields,
        JSON_ARRAY(
            JSON_OBJECT(
                'field_name', 'feature_code',
                'field_type', 'String',
                'description', 'Feature code this exception belongs to',
                'is_required', false
            )
        )
    ),
    output_fields = JSON_ARRAY(
        JSON_OBJECT(
            'name', 'feature_code',
            'field_type', 'string',
            'description', 'Feature code this exception belongs to (from defined features list)',
            'required', false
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
WHERE id = 'tmpl-error-v1';

-- ============================================================================
-- UPDATE 10: TMPL_ERROR_ENUM (Error Code Enums)
-- ============================================================================
UPDATE default_enrichment_templates
SET
    required_fields = JSON_MERGE_PRESERVE(
        required_fields,
        JSON_ARRAY(
            JSON_OBJECT(
                'field_name', 'feature_code',
                'field_type', 'String',
                'description', 'Feature code this error enum belongs to',
                'is_required', false
            )
        )
    ),
    output_fields = JSON_ARRAY(
        JSON_OBJECT(
            'name', 'feature_code',
            'field_type', 'string',
            'description', 'Feature code this error enum belongs to (from defined features list)',
            'required', false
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
WHERE id = 'tmpl-error-enum-v1';

-- ============================================================================
-- UPDATE 11: TMPL_STATUS_ENUM (Status/Type Enums)
-- ============================================================================
UPDATE default_enrichment_templates
SET
    required_fields = JSON_MERGE_PRESERVE(
        required_fields,
        JSON_ARRAY(
            JSON_OBJECT(
                'field_name', 'feature_code',
                'field_type', 'String',
                'description', 'Feature code this enum belongs to',
                'is_required', false
            )
        )
    ),
    output_fields = JSON_ARRAY(
        JSON_OBJECT(
            'name', 'feature_code',
            'field_type', 'string',
            'description', 'Feature code this enum belongs to (from defined features list)',
            'required', false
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
WHERE id = 'tmpl-status-enum-v1';

-- ============================================================================
-- UPDATE 12: TMPL_BUSINESS_METHOD (Business Logic Methods)
-- ============================================================================
UPDATE default_enrichment_templates
SET
    required_fields = JSON_MERGE_PRESERVE(
        required_fields,
        JSON_ARRAY(
            JSON_OBJECT(
                'field_name', 'feature_code',
                'field_type', 'String',
                'description', 'Feature code this method belongs to',
                'is_required', false
            )
        )
    ),
    output_fields = JSON_ARRAY(
        JSON_OBJECT(
            'name', 'feature_code',
            'field_type', 'string',
            'description', 'Feature code this method belongs to (from defined features list)',
            'required', false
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
WHERE id = 'tmpl-business-method-v1';

-- ============================================================================
-- UPDATE 13: TMPL_MODULE (Module/Package) - Uses feature_codes array
-- ============================================================================
UPDATE default_enrichment_templates
SET
    required_fields = JSON_MERGE_PRESERVE(
        required_fields,
        JSON_ARRAY(
            JSON_OBJECT(
                'field_name', 'feature_codes',
                'field_type', '{"Array": "String"}',
                'description', 'Feature codes this module belongs to',
                'is_required', false
            )
        )
    ),
    output_fields = JSON_ARRAY(
        JSON_OBJECT(
            'name', 'feature_codes',
            'field_type', 'string_array',
            'description', 'Feature codes this module belongs to (from defined features list)',
            'required', false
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
WHERE id = 'tmpl-module-v1';

-- ============================================================================
-- VERIFICATION
-- ============================================================================

-- Count templates with edge rules
SELECT
    COUNT(*) as total_templates,
    SUM(CASE WHEN JSON_LENGTH(edge_rules) > 0 THEN 1 ELSE 0 END) as templates_with_edge_rules
FROM default_enrichment_templates;

-- List all templates with their edge rules count
SELECT
    id,
    entity_type,
    template_name,
    JSON_LENGTH(output_fields) as output_fields_count,
    JSON_LENGTH(edge_rules) as edge_rules_count,
    template_version
FROM default_enrichment_templates
ORDER BY display_order;

-- Verify specific templates have feature edge rules
SELECT
    id,
    template_name,
    edge_rules
FROM default_enrichment_templates
WHERE id LIKE 'tmpl-%-v1'
ORDER BY display_order;