-- Migration: Fix missing columns in enrichment_templates
-- Task: Add columns that were skipped due to DELIMITER statements
-- Description: This migration adds columns that should have been added by migrations 018 and 021
-- Date: 2025-12-14

-- ============================================================================
-- Add missing columns to enrichment_templates table
-- ============================================================================

-- Note: These columns may already exist, but we're adding them to ensure they exist
-- If the columns already exist, MySQL will return an error which we can ignore
-- since the schema is already in the desired state

-- Add output_fields column
ALTER TABLE enrichment_templates
ADD COLUMN output_fields JSON DEFAULT NULL
COMMENT 'Additional output fields for LLM extraction (JSON array)';

-- Add edge_rules column
ALTER TABLE enrichment_templates
ADD COLUMN edge_rules JSON DEFAULT NULL
COMMENT 'Edge creation rules (JSON array)';

-- Add priority column
ALTER TABLE enrichment_templates
ADD COLUMN priority INT NOT NULL DEFAULT 50
COMMENT 'Lower number = higher priority';

-- Add match_condition column
ALTER TABLE enrichment_templates
ADD COLUMN match_condition JSON DEFAULT NULL
COMMENT 'Conditions for matching entities';

-- Add description column
ALTER TABLE enrichment_templates
ADD COLUMN description TEXT DEFAULT NULL
COMMENT 'Human-readable description of what this template extracts';

-- Add node_classifications column
ALTER TABLE enrichment_templates
ADD COLUMN node_classifications JSON DEFAULT NULL
COMMENT 'Node classifications this template applies to (e.g., ["Entity", "DTO"])';

-- ============================================================================
-- VERIFICATION
-- ============================================================================

-- Verify columns exist
SELECT
  COLUMN_NAME,
  DATA_TYPE,
  IS_NULLABLE,
  COLUMN_DEFAULT,
  COLUMN_COMMENT
FROM INFORMATION_SCHEMA.COLUMNS
WHERE TABLE_SCHEMA = DATABASE()
  AND TABLE_NAME = 'enrichment_templates'
  AND COLUMN_NAME IN ('output_fields', 'edge_rules', 'priority', 'match_condition', 'description', 'node_classifications')
ORDER BY COLUMN_NAME;