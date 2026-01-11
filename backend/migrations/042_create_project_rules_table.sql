-- Migration: Create project_rules table
-- Purpose: Store per-project YAML rules for ast-grep parsing
-- Allows users to create, edit, and manage custom parsing rules

CREATE TABLE IF NOT EXISTS project_rules (
    id CHAR(36) PRIMARY KEY,
    project_id CHAR(36) NOT NULL,

    -- Rule identification
    rule_name VARCHAR(100) NOT NULL,
    rule_id VARCHAR(100) NOT NULL,        -- Must match YAML id field
    description VARCHAR(500),

    -- Language and type
    language VARCHAR(30) NOT NULL,        -- python, javascript, java, etc.
    rule_type VARCHAR(50) NOT NULL,       -- definitions, calls, imports, custom_*

    -- Rule content
    yaml_content TEXT NOT NULL,

    -- Status and priority
    is_enabled BOOLEAN NOT NULL DEFAULT TRUE,
    priority INT NOT NULL DEFAULT 0,      -- Higher = processed first
    overrides_builtin BOOLEAN NOT NULL DEFAULT FALSE,  -- If TRUE, replaces builtin rule with same ID

    -- Metadata
    created_by CHAR(36),
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,

    FOREIGN KEY (project_id) REFERENCES projects(id) ON DELETE CASCADE,

    -- Unique constraint: one rule per (project, language, rule_id)
    UNIQUE KEY uk_project_rule (project_id, language, rule_id),

    INDEX idx_project_rules_project (project_id),
    INDEX idx_project_rules_language (project_id, language),
    INDEX idx_project_rules_type (project_id, rule_type),
    INDEX idx_project_rules_enabled (project_id, is_enabled)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
