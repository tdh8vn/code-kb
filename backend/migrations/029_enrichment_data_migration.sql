-- Migration 029: Data migration for enrichment fixes
-- Date: 2025-12-16
-- Purpose: Fix data issues identified in ENRICHMENT_FIX_PLAN.md
--
-- This migration creates stored procedures to update FalkorDB graph data.
-- The actual graph updates are performed via the Rust backend using these procedures.

-- Note: This is a placeholder migration for MySQL.
-- The actual graph data migration is performed via FalkorDB Cypher queries
-- executed by the backend when this migration is run.

-- Create a migration tracking table if not exists
CREATE TABLE IF NOT EXISTS falkordb_migrations (
    id INT AUTO_INCREMENT PRIMARY KEY,
    migration_name VARCHAR(255) NOT NULL UNIQUE,
    executed_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    success BOOLEAN DEFAULT FALSE,
    error_message TEXT
);

-- Insert migration record (will be updated by backend)
INSERT INTO falkordb_migrations (migration_name, success, error_message)
VALUES ('029_enrichment_data_migration', FALSE, 'Pending execution by backend')
ON DUPLICATE KEY UPDATE
    executed_at = CURRENT_TIMESTAMP,
    success = FALSE,
    error_message = 'Re-queued for execution';
