-- Migration: Add file_pattern column to project_rules table
-- Purpose: Allow users to specify glob patterns instead of just language
-- Examples: **/*.py, src/**/*.ts, tests/**/*.java

-- Add file_pattern column (nullable, optional)
ALTER TABLE project_rules
ADD COLUMN file_pattern VARCHAR(255) NULL AFTER language;

-- Add index for file_pattern queries
ALTER TABLE project_rules
ADD INDEX idx_project_rules_file_pattern (project_id, file_pattern);

-- Update comment: language is now optional if file_pattern is provided
-- The system will infer language from file extension when file_pattern is used
