-- P9-011: Create project_agent_configs table
-- Stores project-level agent configuration including Agent.md content and features raw text

CREATE TABLE IF NOT EXISTS project_agent_configs (
    project_id CHAR(36) PRIMARY KEY,
    agent_md_content TEXT,
    features_raw TEXT,
    created_at BIGINT NOT NULL,
    updated_at BIGINT NOT NULL,
    FOREIGN KEY (project_id) REFERENCES projects(id) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

-- Index for faster lookups
CREATE INDEX idx_project_agent_configs_updated_at ON project_agent_configs(updated_at);
