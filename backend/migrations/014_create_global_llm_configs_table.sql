-- Migration: 014_create_global_llm_configs_table
-- Description: System-wide default LLM configurations for each task type
-- Date: 2025-12-09

CREATE TABLE IF NOT EXISTS global_llm_configs (
    id CHAR(36) PRIMARY KEY,

    -- Task type (system-wide default)
    task_type VARCHAR(50) NOT NULL UNIQUE,

    -- Default provider and model
    default_provider ENUM(
        'openrouter', 'google', 'openai', 'anthropic', 'ollama', 'azure_openai'
    ) NOT NULL DEFAULT 'openrouter',
    default_model_id VARCHAR(100) NOT NULL,

    -- Default fallback
    default_fallback_provider ENUM(
        'openrouter', 'google', 'openai', 'anthropic', 'ollama', 'azure_openai'
    ) DEFAULT NULL,
    default_fallback_model_id VARCHAR(100) DEFAULT NULL,

    -- Default generation parameters
    default_temperature DECIMAL(3,2) DEFAULT 0.10,
    default_max_tokens INT DEFAULT 4096,
    default_top_p DECIMAL(3,2) DEFAULT 0.95,

    -- Cost limits
    max_cost_per_request DECIMAL(10,4) DEFAULT NULL,

    -- Timestamps
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP
);

-- Insert default configurations (using OpenRouter as default gateway)
INSERT INTO global_llm_configs (id, task_type, default_provider, default_model_id, default_fallback_provider, default_fallback_model_id, default_temperature) VALUES
    (UUID(), 'enrichment_class', 'openrouter', 'anthropic/claude-3.7-sonnet', 'openrouter', 'openai/gpt-4o-mini', 0.10),
    (UUID(), 'enrichment_method', 'openrouter', 'openai/gpt-4o-mini', 'openrouter', 'google/gemini-2.5-flash', 0.10),
    (UUID(), 'enrichment_module', 'openrouter', 'anthropic/claude-3.7-sonnet', 'openrouter', 'openai/gpt-4o-mini', 0.10),
    (UUID(), 'cypher_generation', 'openrouter', 'openai/o3', 'openrouter', 'anthropic/claude-3.7-sonnet', 0.05),
    (UUID(), 'system_prompt_generation', 'openrouter', 'anthropic/claude-sonnet-4.5', 'openrouter', 'openai/gpt-4.1', 0.30),
    (UUID(), 'feature_suggestion', 'openrouter', 'openai/gpt-4.1-mini', 'openrouter', 'google/gemini-2.5-flash', 0.20),
    (UUID(), 'rule_suggestion', 'openrouter', 'openai/gpt-4.1-mini', 'openrouter', 'google/gemini-2.5-flash-lite', 0.20);
