-- Migration: Multi-template support for enrichment
-- Task: Allow multiple active templates per entity type with conditions
-- Description: Remove unique constraint, add priority and match conditions
-- Date: 2025-12-11

-- ============================================================================
-- STEP 1: Remove the unique constraint that limits 1 active template per entity type
-- ============================================================================

-- First, check if the constraint exists and drop it
-- Note: MySQL requires dropping the index, not a constraint for UNIQUE KEY
ALTER TABLE enrichment_templates
DROP INDEX unique_active_template;

-- ============================================================================
-- STEP 2: Add priority column for template ordering
-- ============================================================================

ALTER TABLE enrichment_templates
ADD COLUMN priority INT NOT NULL DEFAULT 50
COMMENT 'Lower number = higher priority. Same priority templates run in parallel.';

-- ============================================================================
-- STEP 3: Add match_condition column for conditional template matching
-- ============================================================================

-- Match conditions determine which entities a template applies to
-- Structure:
-- {
--   "name_pattern": ".*Controller$",           // regex for class/method name
--   "path_pattern": "**/controller/**",        // glob pattern for file path
--   "has_annotation": ["@Controller"],         // annotations the entity must have
--   "extends_class": "BaseRepository",         // parent class name
--   "implements_interface": "JpaRepository",   // interface name
--   "node_properties": {                       // custom node properties to match
--     "layer": "Controller"
--   }
-- }

ALTER TABLE enrichment_templates
ADD COLUMN match_condition JSON DEFAULT NULL
COMMENT 'Conditions for matching entities: name_pattern, path_pattern, has_annotation, extends_class, implements_interface, node_properties';

-- ============================================================================
-- STEP 4: Add description column for better UI display
-- ============================================================================

ALTER TABLE enrichment_templates
ADD COLUMN description TEXT DEFAULT NULL
COMMENT 'Human-readable description of what this template extracts';

-- ============================================================================
-- STEP 5: Create new indexes for efficient querying
-- ============================================================================

-- Index for listing active templates by entity type with priority order
CREATE INDEX idx_templates_entity_priority
ON enrichment_templates (project_id, entity_type, is_active, priority);

-- ============================================================================
-- STEP 6: Update existing templates with default priority
-- ============================================================================

-- System templates get lower priority (run first as defaults)
UPDATE enrichment_templates
SET priority = 99
WHERE is_system = TRUE;

-- Custom templates get medium priority
UPDATE enrichment_templates
SET priority = 50
WHERE is_system = FALSE AND priority = 50;

-- ============================================================================
-- STEP 7: Add sample templates for Java project patterns (optional seed data)
-- ============================================================================

-- These are examples - users can create their own

-- Note: Uncomment to add sample templates for a specific project
-- INSERT INTO enrichment_templates
-- (id, project_id, entity_type, template_name, template_version, priority, match_condition,
--  prompt_template, required_fields, is_active, is_system, description)
-- VALUES
-- (UUID(), 'YOUR_PROJECT_ID', 'Class', 'Controller Enrichment', '1.0', 10,
--  '{"name_pattern": ".*Controller$", "has_annotation": ["@Controller", "@RestController"]}',
--  'Analyze this Spring Controller...', '[]', TRUE, FALSE,
--  'Extracts REST endpoints, JSP mappings, and request handling patterns');

-- ============================================================================
-- VERIFICATION
-- ============================================================================

-- Verify column additions
SELECT
  COLUMN_NAME,
  COLUMN_TYPE,
  IS_NULLABLE,
  COLUMN_DEFAULT,
  COLUMN_COMMENT
FROM INFORMATION_SCHEMA.COLUMNS
WHERE TABLE_SCHEMA = DATABASE()
  AND TABLE_NAME = 'enrichment_templates'
  AND COLUMN_NAME IN ('priority', 'match_condition', 'description');

-- Verify index was created
SHOW INDEX FROM enrichment_templates WHERE Key_name = 'idx_templates_entity_priority';
