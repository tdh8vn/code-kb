-- P9-015: Enrichment Rules table
-- Allows users to define rules for selecting enrichment templates based on path patterns and node types

CREATE TABLE IF NOT EXISTS enrichment_rules (
    id CHAR(36) PRIMARY KEY,
    project_id CHAR(36) NOT NULL,
    rule_name VARCHAR(100) NOT NULL,
    description VARCHAR(500),

    -- Rule conditions
    rule_type ENUM('path', 'node_type', 'combined') NOT NULL DEFAULT 'combined',
    path_pattern VARCHAR(500),           -- Git-ignore style pattern (e.g., "src/services/**/*.ts")
    node_type VARCHAR(50),               -- Node type to match (e.g., "Function", "Class")

    -- Rule action
    action_type ENUM('use_template', 'skip') NOT NULL DEFAULT 'use_template',
    template_id CHAR(36),             -- FK to enrichment_templates (null if action_type = 'skip')

    -- Priority and status
    priority INT NOT NULL DEFAULT 0,     -- Higher priority = evaluated first
    is_active BOOLEAN NOT NULL DEFAULT TRUE,

    -- Timestamps
    created_at BIGINT NOT NULL,
    updated_at BIGINT NOT NULL,

    FOREIGN KEY (project_id) REFERENCES projects(id) ON DELETE CASCADE,
    FOREIGN KEY (template_id) REFERENCES enrichment_templates(id) ON DELETE SET NULL,

    INDEX idx_enrichment_rules_project (project_id),
    INDEX idx_enrichment_rules_priority (project_id, priority DESC),
    INDEX idx_enrichment_rules_active (project_id, is_active)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
