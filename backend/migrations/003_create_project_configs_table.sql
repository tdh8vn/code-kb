-- Create project_configs table
CREATE TABLE IF NOT EXISTS project_configs (
    project_id CHAR(36) PRIMARY KEY,
    system_overview JSON,
    tech_stack JSON,
    domains JSON,
    feature_mapping JSON,
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
    FOREIGN KEY (project_id) REFERENCES projects(id) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
