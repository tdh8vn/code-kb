-- Migration: Add enriching and enriched statuses to projects table
-- Task: Fix data truncation error when updating project status to enriching
-- Description: Add 'enriching', 'enriched', and 'configured' to the projects status enum
-- Date: 2025-12-15

-- First, we need to modify the ENUM column. MySQL doesn't support adding values to ENUM directly,
-- so we need to alter the column with the complete ENUM definition

ALTER TABLE projects
MODIFY COLUMN status ENUM(
    'created',
    'uploading',
    'uploaded',
    'indexing',
    'indexed',
    'configuring',  -- Adding this for completeness
    'configured',
    'enriching',
    'enriched',
    'error',
    'deleted'
) NOT NULL DEFAULT 'created';