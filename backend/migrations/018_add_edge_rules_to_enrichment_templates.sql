-- Migration: Add output_fields and edge_rules to enrichment_templates
-- Task: P9-030 - Enable edge creation from Enrichment Templates
-- Description: Allows enrichment templates to define additional output fields
--              and edge rules for creating relationships from enriched nodes
-- Date: 2025-12-10

-- ============================================================================
-- ALTER TABLE: enrichment_templates
-- Add output_fields and edge_rules columns
-- ============================================================================

-- Output fields for additional LLM extraction (similar to Dynamic Node Types)
-- JSON array of OutputFieldDef: [{name, field_type, description, required}]
ALTER TABLE enrichment_templates
ADD COLUMN output_fields JSON DEFAULT NULL
COMMENT 'Additional output fields for LLM extraction (JSON array)'
AFTER validation_rules;

-- Edge rules for creating relationships from extracted data
-- JSON array of EdgeRule: [{source_field, edge_type, target_node_type, match_strategy}]
ALTER TABLE enrichment_templates
ADD COLUMN edge_rules JSON DEFAULT NULL
COMMENT 'Edge creation rules (JSON array)'
AFTER output_fields;

-- ============================================================================
-- COMMENTS
-- ============================================================================

-- Example output_fields:
-- [
--   {"name": "views_used", "field_type": "string_array", "description": "JSP views referenced by this class", "required": false},
--   {"name": "related_services", "field_type": "string_array", "description": "Service classes this class depends on", "required": false}
-- ]

-- Example edge_rules:
-- [
--   {
--     "source_field": "views_used",           -- Field from output_fields containing target identifiers
--     "edge_type": "USES_VIEW",               -- Relationship type to create
--     "target_node_type": "View",             -- Target node type to link to
--     "match_strategy": "file_name"           -- How to match: qualified_name, name, file_name, file_path
--   },
--   {
--     "source_field": "related_services",
--     "edge_type": "DEPENDS_ON",
--     "target_node_type": "Class",
--     "match_strategy": "qualified_name"
--   }
-- ]
