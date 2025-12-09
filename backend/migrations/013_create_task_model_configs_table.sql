-- Migration: 013_create_task_model_configs_table
-- Description: Per-project LLM model configurations for each task type
-- Date: 2025-12-09

CREATE TABLE IF NOT EXISTS task_model_configs (
    id CHAR(36) PRIMARY KEY,
    project_id CHAR(36) NOT NULL,

    -- Task type identification
    task_type ENUM(
        'enrichment_class',       -- Class enrichment
        'enrichment_method',      -- Method enrichment
        'enrichment_module',      -- Module enrichment
        'cypher_generation',      -- NL to Cypher query
        'system_prompt_generation', -- Auto-generate system prompt
        'feature_suggestion',     -- AI feature suggestion
        'rule_suggestion'         -- AI enrichment rule suggestion
    ) NOT NULL,

    -- Provider and model configuration
    provider ENUM(
        'openrouter',
        'google',
        'openai',
        'anthropic',
        'ollama',
        'azure_openai'
    ) NOT NULL,

    -- Model ID (format depends on provider)
    -- OpenRouter: "openai/gpt-4o", "anthropic/claude-3.5-sonnet"
    -- Google: "gemini-2.0-flash", "gemini-1.5-pro"
    -- OpenAI: "gpt-4o", "gpt-4o-mini", "o1-preview"
    -- Anthropic: "claude-3-5-sonnet-20241022", "claude-3-opus-20240229"
    -- Ollama: "llama3.1:70b", "mistral:7b"
    model_id VARCHAR(100) NOT NULL,

    -- Fallback configuration (optional)
    fallback_provider ENUM(
        'openrouter', 'google', 'openai', 'anthropic', 'ollama', 'azure_openai'
    ) DEFAULT NULL,
    fallback_model_id VARCHAR(100) DEFAULT NULL,

    -- Generation parameters
    temperature DECIMAL(3,2) DEFAULT 0.10,               -- 0.00 - 2.00
    max_tokens INT DEFAULT 4096,
    top_p DECIMAL(3,2) DEFAULT 0.95,
    frequency_penalty DECIMAL(3,2) DEFAULT 0.00,
    presence_penalty DECIMAL(3,2) DEFAULT 0.00,

    -- Cost control
    max_cost_per_request DECIMAL(10,4) DEFAULT NULL,     -- Max cost per single request (USD)

    -- Status
    is_active BOOLEAN NOT NULL DEFAULT TRUE,

    -- Timestamps
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,

    -- Constraints
    FOREIGN KEY (project_id) REFERENCES projects(id) ON DELETE CASCADE,
    UNIQUE INDEX idx_project_task (project_id, task_type),
    INDEX idx_project_active (project_id, is_active)
);
