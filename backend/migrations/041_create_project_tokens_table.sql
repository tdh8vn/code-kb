-- Create project_tokens table for MCP authentication
-- Project tokens allow external tools (like Claude Code) to access project data via MCP API
CREATE TABLE IF NOT EXISTS project_tokens (
    id CHAR(36) PRIMARY KEY,
    project_id CHAR(36) NOT NULL,
    token_hash VARCHAR(255) NOT NULL,
    name VARCHAR(100) NOT NULL,
    created_by CHAR(36) NOT NULL,
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    expires_at TIMESTAMP NULL,
    last_used_at TIMESTAMP NULL,
    revoked_at TIMESTAMP NULL,
    FOREIGN KEY (project_id) REFERENCES projects(id) ON DELETE CASCADE,
    FOREIGN KEY (created_by) REFERENCES users(id),
    INDEX idx_project_tokens_token_hash (token_hash),
    INDEX idx_project_tokens_project_id (project_id),
    INDEX idx_project_tokens_created_by (created_by)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
