-- Migration: Fix enrichment template unique constraint to support multiple active templates
-- Task: Fix duplicate template error when creating templates with different node_classifications
-- Description: Remove or update the unique constraint to allow multiple active templates per entity_type
-- Date: 2025-12-15

-- First, drop the existing unique constraint
ALTER TABLE enrichment_templates DROP INDEX unique_active_template;

-- Add a new constraint that allows multiple active templates for different use cases
-- Option 1: No constraint at all (recommended since templates are selected by match_condition and priority)
-- This allows multiple active templates per entity_type with different node_classifications, priorities, etc.

-- Option 2: If we need some constraint, we could use:
-- ALTER TABLE enrichment_templates ADD UNIQUE KEY unique_template (project_id, entity_type, template_name);
-- But this would prevent duplicate template names which might be too restrictive

-- For now, we'll go with Option 1 - no unique constraint, allowing the selection logic
-- in the service layer to determine which template to use based on node_classifications,
-- match_condition, and priority.