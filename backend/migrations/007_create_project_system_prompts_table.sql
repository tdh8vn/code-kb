-- Create project_system_prompts table
CREATE TABLE IF NOT EXISTS project_system_prompts (
    id CHAR(36) PRIMARY KEY,
    project_id CHAR(36) NOT NULL,
    version VARCHAR(20) NOT NULL DEFAULT '1.0',
    content TEXT NOT NULL,
    creation_method ENUM('Template', 'LLMGenerated', 'Manual', 'Hybrid') NOT NULL,
    template_id VARCHAR(100),
    generated_by_model VARCHAR(100),
    last_edited_by CHAR(36),
    codebase_hash VARCHAR(64),
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,

    FOREIGN KEY (project_id) REFERENCES projects(id) ON DELETE CASCADE,
    FOREIGN KEY (last_edited_by) REFERENCES users(id) ON DELETE SET NULL,
    INDEX idx_project_active (project_id, is_active)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;