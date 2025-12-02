-- Create indexing_jobs table
CREATE TABLE IF NOT EXISTS indexing_jobs (
    id CHAR(36) PRIMARY KEY,
    project_id CHAR(36) NOT NULL,
    status ENUM('pending', 'running', 'parsing', 'enriching', 'embedding', 'completed', 'failed', 'cancelled') NOT NULL DEFAULT 'pending',
    progress INT NOT NULL DEFAULT 0,
    total_files INT DEFAULT 0,
    processed_files INT DEFAULT 0,
    error_message TEXT,
    started_at TIMESTAMP NULL,
    completed_at TIMESTAMP NULL,
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
    FOREIGN KEY (project_id) REFERENCES projects(id) ON DELETE CASCADE,
    INDEX idx_indexing_jobs_project_id (project_id),
    INDEX idx_indexing_jobs_status (status),
    INDEX idx_indexing_jobs_created_at (created_at)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
