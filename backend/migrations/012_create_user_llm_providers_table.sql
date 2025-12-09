-- Migration: 012_create_user_llm_providers_table
-- Description: Store user's API keys for each LLM provider
-- Date: 2025-12-09

CREATE TABLE IF NOT EXISTS user_llm_providers (
    id CHAR(36) PRIMARY KEY,
    user_id CHAR(36) NOT NULL,

    -- Provider identification
    provider ENUM(
        'openrouter',     -- OpenRouter.ai (unified gateway)
        'google',         -- Google AI (Gemini)
        'openai',         -- OpenAI
        'anthropic',      -- Anthropic (Claude)
        'ollama',         -- Ollama (local)
        'azure_openai'    -- Azure OpenAI
    ) NOT NULL,

    -- Encrypted API key (NULL for Ollama if self-hosted)
    api_key_encrypted VARBINARY(512),              -- AES-256-GCM encrypted
    api_key_hash VARCHAR(64),                      -- SHA-256 hash for lookup

    -- Provider-specific configuration
    base_url VARCHAR(255) DEFAULT NULL,            -- Custom endpoint (e.g., Ollama: http://localhost:11434)
    organization_id VARCHAR(100) DEFAULT NULL,     -- For OpenAI/Azure
    project_id VARCHAR(100) DEFAULT NULL,          -- For Google Cloud

    -- Key metadata
    key_name VARCHAR(100) NOT NULL DEFAULT 'Default',

    -- Usage tracking
    last_used_at TIMESTAMP NULL,
    total_requests INT DEFAULT 0,
    total_cost_usd DECIMAL(12,4) DEFAULT 0.0000,

    -- Status
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    is_default BOOLEAN NOT NULL DEFAULT FALSE,     -- Default provider for this user

    -- Timestamps
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,

    -- Constraints
    FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE,
    UNIQUE INDEX idx_user_provider_name (user_id, provider, key_name),
    INDEX idx_user_default (user_id, is_default),
    INDEX idx_key_hash (api_key_hash)
);
