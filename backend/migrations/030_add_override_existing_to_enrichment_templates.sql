-- Migration: Add override_existing column to enrichment_templates
-- Description: Adds option to control whether enrichment should override existing enriched data
-- Default: FALSE (don't override existing enriched data)
-- Date: 2025-12-16

-- ============================================================================
-- ALTER TABLE: enrichment_templates
-- Add override_existing column
-- ============================================================================

ALTER TABLE enrichment_templates
ADD COLUMN override_existing BOOLEAN NOT NULL DEFAULT FALSE
COMMENT 'Whether to override existing enriched data when running enrichment (default: false)';

-- ============================================================================
-- ALTER TABLE: default_enrichment_templates
-- Add override_existing column
-- ============================================================================

ALTER TABLE default_enrichment_templates
ADD COLUMN override_existing BOOLEAN NOT NULL DEFAULT FALSE
COMMENT 'Whether to override existing enriched data when running enrichment (default: false)';

-- ============================================================================
-- VERIFICATION
-- ============================================================================

SELECT
  COLUMN_NAME,
  COLUMN_TYPE,
  IS_NULLABLE,
  COLUMN_DEFAULT,
  COLUMN_COMMENT
FROM INFORMATION_SCHEMA.COLUMNS
WHERE TABLE_SCHEMA = DATABASE()
  AND TABLE_NAME IN ('enrichment_templates', 'default_enrichment_templates')
  AND COLUMN_NAME = 'override_existing';
