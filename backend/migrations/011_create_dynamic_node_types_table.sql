-- P9-023: Dynamic Node Types table
-- Allows users to define custom node types for non-indexed files (e.g., HTML, JSP, config files)
-- These nodes are created via LLM extraction and linked to existing nodes

CREATE TABLE IF NOT EXISTS dynamic_node_types (
    id CHAR(36) PRIMARY KEY,
    project_id CHAR(36) NOT NULL,
    rule_name VARCHAR(100) NOT NULL,
    description VARCHAR(500),

    -- File matching patterns (JSON array of glob patterns)
    -- e.g., ["*.html", "*.jsp", "templates/**/*.hbs"]
    file_patterns JSON NOT NULL,

    -- Target node type to create in the graph
    -- e.g., "View", "Template", "Page", "Config"
    target_node_type VARCHAR(50) NOT NULL,

    -- LLM prompt for extracting structured data from files
    -- The prompt should instruct the LLM to extract specific fields
    extraction_prompt TEXT NOT NULL,

    -- Output field definitions (JSON array of field specs)
    -- e.g., [{"name": "title", "type": "string"}, {"name": "java_imports", "type": "array"}]
    output_fields JSON NOT NULL,

    -- Edge creation rules (JSON array of edge rule specs)
    -- e.g., [{"field": "java_imports", "edge_type": "REFERENCES", "target_node_type": "Class", "match_strategy": "qualified_name"}]
    edge_rules JSON,

    -- Priority and status
    priority INT NOT NULL DEFAULT 0,     -- Higher priority = evaluated first
    is_active BOOLEAN NOT NULL DEFAULT TRUE,

    -- Timestamps
    created_at BIGINT NOT NULL,
    updated_at BIGINT NOT NULL,

    FOREIGN KEY (project_id) REFERENCES projects(id) ON DELETE CASCADE,

    INDEX idx_dynamic_node_types_project (project_id),
    INDEX idx_dynamic_node_types_priority (project_id, priority DESC),
    INDEX idx_dynamic_node_types_active (project_id, is_active)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
