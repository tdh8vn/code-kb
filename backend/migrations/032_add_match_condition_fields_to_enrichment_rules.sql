-- Migration: Add match_condition fields to enrichment_rules table
-- Task: Refactor EnrichmentRule to support entity metadata matching
-- Date: 2025-12-18
-- Description: Add fields for matching entities based on name patterns, markers, inheritance, and interfaces

-- ============================================================================
-- STEP 1: Add name_pattern column
-- ============================================================================
-- Regex pattern for matching entity names (e.g., ".*Controller$", ".*ServiceImpl$")
-- Case-sensitive regex matching

ALTER TABLE enrichment_rules
ADD COLUMN name_pattern VARCHAR(255) DEFAULT NULL
COMMENT 'Regex pattern for entity name matching (e.g., ".*Controller$"). Case-sensitive.';

-- ============================================================================
-- STEP 2: Add has_marker column
-- ============================================================================
-- JSON array of markers to match (match ANY, not ALL)
-- Markers are language-agnostic: Java annotations (@Entity), Python decorators (@dataclass), Rust attributes (#[derive])

ALTER TABLE enrichment_rules
ADD COLUMN has_marker TEXT DEFAULT NULL
COMMENT 'JSON array of markers to match. Matches if entity has ANY marker in list. E.g., ["@Entity", "@Table"]';

-- ============================================================================
-- STEP 3: Add extends_class column
-- ============================================================================
-- Parent class the entity must extend

ALTER TABLE enrichment_rules
ADD COLUMN extends_class VARCHAR(255) DEFAULT NULL
COMMENT 'Parent class the entity must extend for this rule to match.';

-- ============================================================================
-- STEP 4: Add implements_interface column
-- ============================================================================
-- Interface the entity must implement

ALTER TABLE enrichment_rules
ADD COLUMN implements_interface VARCHAR(255) DEFAULT NULL
COMMENT 'Interface the entity must implement for this rule to match.';

-- ============================================================================
-- STEP 5: Add indexes for efficient rule matching
-- ============================================================================

-- Index for rules that filter by extends_class
CREATE INDEX idx_enrichment_rules_extends
ON enrichment_rules (project_id, extends_class);

-- Index for rules that filter by implements_interface
CREATE INDEX idx_enrichment_rules_implements
ON enrichment_rules (project_id, implements_interface);

-- ============================================================================
-- VERIFICATION
-- ============================================================================

-- Verify new columns were added
SELECT COLUMN_NAME, COLUMN_TYPE, COLUMN_COMMENT
FROM INFORMATION_SCHEMA.COLUMNS
WHERE TABLE_SCHEMA = DATABASE()
  AND TABLE_NAME = 'enrichment_rules'
  AND COLUMN_NAME IN ('name_pattern', 'has_marker', 'extends_class', 'implements_interface');

-- Show full table structure
DESCRIBE enrichment_rules;
