-- Migration: Change entity_type from ENUM to VARCHAR to support dynamic node types
-- This allows creating enrichment templates for custom node types like "View", "Controller", etc.

-- Change entity_type column in enrichment_templates from ENUM to VARCHAR(100)
ALTER TABLE enrichment_templates
MODIFY COLUMN entity_type VARCHAR(100) NOT NULL;

-- Change entity_type column in default_enrichment_templates from ENUM to VARCHAR(100)
ALTER TABLE default_enrichment_templates
MODIFY COLUMN entity_type VARCHAR(100) NOT NULL;

-- Add index for faster lookups by entity_type (if not exists)
-- Note: MySQL will automatically drop and recreate index if needed during ALTER TABLE
