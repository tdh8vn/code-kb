-- Migration: Fix enrichment_templates column types
-- Task: Fix type mismatch for output_fields and edge_rules columns
-- Description: Change columns from VARCHAR to JSON type to match Rust struct expectations
-- Date: 2025-12-11

-- ============================================================================
-- ALTER TABLE: enrichment_templates
-- Fix column types to match JSON expectations
-- ============================================================================

-- Convert output_fields from VARCHAR to JSON if needed
-- This handles the case where the column was created as VARCHAR instead of JSON
ALTER TABLE enrichment_templates
MODIFY COLUMN output_fields JSON DEFAULT NULL
COMMENT 'Additional output fields for LLM extraction (JSON array)';

-- Convert edge_rules from VARCHAR to JSON if needed
ALTER TABLE enrichment_templates
MODIFY COLUMN edge_rules JSON DEFAULT NULL
COMMENT 'Edge creation rules (JSON array)';

-- ============================================================================
-- INDEXES (optional but recommended)
-- ============================================================================

-- Add JSON indexes for better query performance on extracted data
-- Note: MySQL 8.0+ supports JSON indexes on specific paths
-- CREATE INDEX idx_enrichment_templates_output_fields
--   ON enrichment_templates ((CAST(output_fields AS CHAR(255) ARRAY)));

-- ============================================================================
-- VERIFICATION
-- ============================================================================

-- Verify the column types
SELECT
  COLUMN_NAME,
  COLUMN_TYPE,
  DATA_TYPE,
  IS_NULLABLE,
  COLUMN_DEFAULT,
  COLUMN_COMMENT
FROM INFORMATION_SCHEMA.COLUMNS
WHERE TABLE_SCHEMA = DATABASE()
  AND TABLE_NAME = 'enrichment_templates'
  AND COLUMN_NAME IN ('output_fields', 'edge_rules');