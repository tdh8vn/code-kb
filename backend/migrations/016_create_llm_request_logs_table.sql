-- Migration: 016_create_llm_request_logs_table
-- Description: Track LLM API usage for cost monitoring and analytics
-- Date: 2025-12-09

CREATE TABLE IF NOT EXISTS llm_request_logs (
    id CHAR(36) PRIMARY KEY,
    project_id CHAR(36) NOT NULL,
    user_id CHAR(36) NOT NULL,

    -- Request details
    task_type VARCHAR(50) NOT NULL,
    provider ENUM(
        'openrouter', 'google', 'openai', 'anthropic', 'ollama', 'azure_openai'
    ) NOT NULL,
    model_id VARCHAR(100) NOT NULL,

    -- Token usage
    input_tokens INT NOT NULL,
    output_tokens INT NOT NULL,
    total_tokens INT NOT NULL,

    -- Cost (USD) - NULL for local models like Ollama
    cost_usd DECIMAL(10,6) DEFAULT NULL,

    -- Performance
    latency_ms INT NOT NULL,

    -- Status
    status ENUM('success', 'error', 'timeout', 'rate_limited') NOT NULL,
    error_message TEXT NULL,

    -- Request/Response metadata (optional, for debugging)
    request_hash VARCHAR(64) NULL,        -- SHA-256 hash of request for deduplication

    -- Timestamps
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,

    -- Foreign keys
    FOREIGN KEY (project_id) REFERENCES projects(id) ON DELETE CASCADE,
    FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE,

    -- Indexes for analytics
    INDEX idx_project_created (project_id, created_at),
    INDEX idx_user_created (user_id, created_at),
    INDEX idx_task_type (task_type, created_at),
    INDEX idx_provider_model (provider, model_id, created_at),
    INDEX idx_status (status, created_at)
);

-- Create a view for monthly cost summary per project
CREATE OR REPLACE VIEW v_monthly_project_costs AS
SELECT
    project_id,
    DATE_FORMAT(created_at, '%Y-%m') as month,
    provider,
    model_id,
    task_type,
    COUNT(*) as request_count,
    SUM(input_tokens) as total_input_tokens,
    SUM(output_tokens) as total_output_tokens,
    SUM(total_tokens) as total_tokens,
    SUM(cost_usd) as total_cost_usd,
    AVG(latency_ms) as avg_latency_ms,
    SUM(CASE WHEN status = 'success' THEN 1 ELSE 0 END) as success_count,
    SUM(CASE WHEN status = 'error' THEN 1 ELSE 0 END) as error_count
FROM llm_request_logs
GROUP BY project_id, DATE_FORMAT(created_at, '%Y-%m'), provider, model_id, task_type;

-- Create a view for user usage summary
CREATE OR REPLACE VIEW v_user_usage_summary AS
SELECT
    user_id,
    DATE(created_at) as date,
    COUNT(*) as request_count,
    SUM(total_tokens) as total_tokens,
    SUM(cost_usd) as total_cost_usd
FROM llm_request_logs
GROUP BY user_id, DATE(created_at);
