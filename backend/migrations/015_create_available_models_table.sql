-- Migration: 015_create_available_models_table
-- Description: Model registry with pricing and capabilities
-- Source: OpenRouter API (https://openrouter.ai/api/v1/models) - Dec 2025
-- Date: 2025-12-09

CREATE TABLE IF NOT EXISTS available_models (
    id CHAR(36) PRIMARY KEY,

    -- Provider and model identification
    provider ENUM(
        'openrouter', 'google', 'openai', 'anthropic', 'ollama', 'azure_openai'
    ) NOT NULL,
    model_id VARCHAR(100) NOT NULL,
    display_name VARCHAR(150) NOT NULL,

    -- Model capabilities
    context_length INT NOT NULL,                         -- Max context window
    supports_json_mode BOOLEAN DEFAULT FALSE,
    supports_function_calling BOOLEAN DEFAULT FALSE,
    supports_vision BOOLEAN DEFAULT FALSE,

    -- Pricing (per 1M tokens, USD)
    input_price_per_1m DECIMAL(10,4) DEFAULT NULL,
    output_price_per_1m DECIMAL(10,4) DEFAULT NULL,

    -- Recommended use cases
    recommended_for JSON DEFAULT NULL,                   -- ["enrichment_class", "cypher_generation"]

    -- Status
    is_active BOOLEAN NOT NULL DEFAULT TRUE,

    -- Timestamps
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,

    -- Constraints
    UNIQUE INDEX idx_provider_model (provider, model_id),
    INDEX idx_provider_active (provider, is_active)
);

-- ============================================================================
-- COMPREHENSIVE MODEL REGISTRY (Updated: Dec 2025)
-- Sources: OpenRouter API (https://openrouter.ai/api/v1/models), Provider APIs
-- Total Models: 120+ models across 6 providers
-- ============================================================================

INSERT INTO available_models (id, provider, model_id, display_name, context_length, supports_json_mode, supports_function_calling, supports_vision, input_price_per_1m, output_price_per_1m, recommended_for) VALUES

    -- =========================================================================
    -- OPENROUTER MODELS (Unified Gateway - 150+ models)
    -- Format: "provider/model-name"
    -- =========================================================================

    -- Anthropic Models (via OpenRouter) - Updated Dec 2025
    (UUID(), 'openrouter', 'anthropic/claude-sonnet-4.5', 'Claude Sonnet 4.5', 1000000, TRUE, TRUE, TRUE, 3.00, 15.00, '["enrichment_class", "enrichment_module", "system_prompt_generation"]'),
    (UUID(), 'openrouter', 'anthropic/claude-sonnet-4', 'Claude Sonnet 4', 1000000, TRUE, TRUE, TRUE, 3.00, 15.00, '["enrichment_class", "enrichment_module", "system_prompt_generation"]'),
    (UUID(), 'openrouter', 'anthropic/claude-opus-4.5', 'Claude Opus 4.5', 200000, TRUE, TRUE, TRUE, 5.00, 25.00, '["enrichment_class", "enrichment_module"]'),
    (UUID(), 'openrouter', 'anthropic/claude-opus-4.1', 'Claude Opus 4.1', 200000, TRUE, TRUE, TRUE, 15.00, 75.00, '["enrichment_class"]'),
    (UUID(), 'openrouter', 'anthropic/claude-opus-4', 'Claude Opus 4', 200000, TRUE, TRUE, TRUE, 15.00, 75.00, '["enrichment_class"]'),
    (UUID(), 'openrouter', 'anthropic/claude-3.7-sonnet', 'Claude 3.7 Sonnet', 200000, TRUE, TRUE, TRUE, 3.00, 15.00, '["enrichment_class", "cypher_generation"]'),
    (UUID(), 'openrouter', 'anthropic/claude-3.7-sonnet:thinking', 'Claude 3.7 Sonnet (Thinking)', 200000, TRUE, TRUE, TRUE, 3.00, 15.00, '["enrichment_class"]'),
    (UUID(), 'openrouter', 'anthropic/claude-3.5-sonnet', 'Claude 3.5 Sonnet', 200000, TRUE, TRUE, TRUE, 6.00, 30.00, '["enrichment_class", "enrichment_module"]'),
    (UUID(), 'openrouter', 'anthropic/claude-3-opus', 'Claude 3 Opus', 200000, TRUE, TRUE, TRUE, 15.00, 75.00, '["enrichment_class"]'),
    (UUID(), 'openrouter', 'anthropic/claude-haiku-4.5', 'Claude Haiku 4.5', 200000, TRUE, TRUE, TRUE, 1.00, 5.00, '["enrichment_method", "feature_suggestion"]'),
    (UUID(), 'openrouter', 'anthropic/claude-3.5-haiku', 'Claude 3.5 Haiku', 200000, TRUE, TRUE, FALSE, 0.80, 4.00, '["enrichment_method", "feature_suggestion"]'),
    (UUID(), 'openrouter', 'anthropic/claude-3-haiku', 'Claude 3 Haiku', 200000, TRUE, TRUE, TRUE, 0.25, 1.25, '["enrichment_method", "rule_suggestion"]'),

    -- OpenAI Models (via OpenRouter) - Updated Dec 2025
    (UUID(), 'openrouter', 'openai/gpt-4.1', 'GPT-4.1', 1047576, TRUE, TRUE, TRUE, 2.00, 8.00, '["cypher_generation", "enrichment_class"]'),
    (UUID(), 'openrouter', 'openai/gpt-4.1-mini', 'GPT-4.1 Mini', 1047576, TRUE, TRUE, TRUE, 0.40, 1.60, '["enrichment_method", "feature_suggestion"]'),
    (UUID(), 'openrouter', 'openai/gpt-4.1-nano', 'GPT-4.1 Nano', 1047576, TRUE, TRUE, TRUE, 0.10, 0.40, '["rule_suggestion"]'),
    (UUID(), 'openrouter', 'openai/gpt-4o', 'GPT-4o', 128000, TRUE, TRUE, TRUE, 2.50, 10.00, '["cypher_generation", "enrichment_class"]'),
    (UUID(), 'openrouter', 'openai/gpt-4o-2024-11-20', 'GPT-4o (Nov 2024)', 128000, TRUE, TRUE, TRUE, 2.50, 10.00, '["cypher_generation"]'),
    (UUID(), 'openrouter', 'openai/gpt-4o-mini', 'GPT-4o Mini', 128000, TRUE, TRUE, TRUE, 0.15, 0.60, '["enrichment_method", "feature_suggestion", "rule_suggestion"]'),
    (UUID(), 'openrouter', 'openai/o3', 'o3', 200000, TRUE, TRUE, TRUE, 2.00, 8.00, '["enrichment_class", "cypher_generation"]'),
    (UUID(), 'openrouter', 'openai/o3-pro', 'o3 Pro', 200000, TRUE, TRUE, TRUE, 20.00, 80.00, '["enrichment_class"]'),
    (UUID(), 'openrouter', 'openai/o3-mini', 'o3 Mini', 200000, TRUE, TRUE, FALSE, 1.10, 4.40, '["cypher_generation", "enrichment_method"]'),
    (UUID(), 'openrouter', 'openai/o3-mini-high', 'o3 Mini High', 200000, TRUE, TRUE, FALSE, 1.10, 4.40, '["cypher_generation"]'),
    (UUID(), 'openrouter', 'openai/o1', 'o1', 200000, TRUE, TRUE, TRUE, 15.00, 60.00, '["enrichment_class", "cypher_generation"]'),
    (UUID(), 'openrouter', 'openai/o1-pro', 'o1 Pro', 200000, TRUE, TRUE, TRUE, 150.00, 600.00, '["enrichment_class"]'),
    (UUID(), 'openrouter', 'openai/gpt-4-turbo', 'GPT-4 Turbo', 128000, TRUE, TRUE, TRUE, 10.00, 30.00, '["enrichment_class"]'),
    (UUID(), 'openrouter', 'openai/gpt-4', 'GPT-4', 8191, TRUE, TRUE, TRUE, 30.00, 60.00, '["enrichment_class"]'),

    -- Google Models (via OpenRouter) - Updated Dec 2025
    (UUID(), 'openrouter', 'google/gemini-3-pro-preview', 'Gemini 3 Pro Preview', 1048576, TRUE, TRUE, TRUE, 2.00, 12.00, '["enrichment_class", "cypher_generation"]'),
    (UUID(), 'openrouter', 'google/gemini-2.5-pro', 'Gemini 2.5 Pro', 1048576, TRUE, TRUE, TRUE, 1.25, 10.00, '["enrichment_class", "cypher_generation"]'),
    (UUID(), 'openrouter', 'google/gemini-2.5-pro-preview', 'Gemini 2.5 Pro Preview', 1048576, TRUE, TRUE, TRUE, 1.25, 10.00, '["enrichment_class"]'),
    (UUID(), 'openrouter', 'google/gemini-2.5-flash', 'Gemini 2.5 Flash', 1048576, TRUE, TRUE, TRUE, 0.30, 2.50, '["enrichment_method", "feature_suggestion"]'),
    (UUID(), 'openrouter', 'google/gemini-2.5-flash-lite', 'Gemini 2.5 Flash Lite', 1048576, TRUE, TRUE, TRUE, 0.10, 0.40, '["rule_suggestion"]'),
    (UUID(), 'openrouter', 'google/gemini-2.0-flash-001', 'Gemini 2.0 Flash', 1048576, TRUE, TRUE, TRUE, 0.10, 0.40, '["enrichment_method"]'),
    (UUID(), 'openrouter', 'google/gemini-2.0-flash-lite-001', 'Gemini 2.0 Flash Lite', 1048576, TRUE, TRUE, TRUE, 0.075, 0.30, '["rule_suggestion"]'),
    (UUID(), 'openrouter', 'google/gemini-2.0-flash-exp:free', 'Gemini 2.0 Flash (Free)', 1048576, TRUE, TRUE, TRUE, 0.00, 0.00, '["enrichment_method"]'),

    -- Meta Llama Models (via OpenRouter) - Updated Dec 2025
    (UUID(), 'openrouter', 'meta-llama/llama-4-maverick', 'Llama 4 Maverick', 1048576, TRUE, TRUE, TRUE, 0.136, 0.68, '["enrichment_method", "cypher_generation"]'),
    (UUID(), 'openrouter', 'meta-llama/llama-4-scout', 'Llama 4 Scout', 327680, TRUE, TRUE, TRUE, 0.08, 0.30, '["enrichment_method"]'),
    (UUID(), 'openrouter', 'meta-llama/llama-3.3-70b-instruct', 'Llama 3.3 70B Instruct', 131072, TRUE, TRUE, FALSE, 0.108, 0.32, '["enrichment_method", "cypher_generation"]'),
    (UUID(), 'openrouter', 'meta-llama/llama-3.3-70b-instruct:free', 'Llama 3.3 70B (Free)', 131072, TRUE, TRUE, FALSE, 0.00, 0.00, '["enrichment_method"]'),
    (UUID(), 'openrouter', 'meta-llama/llama-3.1-405b-instruct', 'Llama 3.1 405B Instruct', 130815, TRUE, TRUE, FALSE, 3.50, 3.50, '["enrichment_class"]'),
    (UUID(), 'openrouter', 'meta-llama/llama-3.1-70b-instruct', 'Llama 3.1 70B Instruct', 131072, TRUE, TRUE, FALSE, 0.40, 0.40, '["enrichment_method"]'),
    (UUID(), 'openrouter', 'meta-llama/llama-3.1-8b-instruct', 'Llama 3.1 8B Instruct', 131072, TRUE, TRUE, FALSE, 0.02, 0.03, '["feature_suggestion", "rule_suggestion"]'),
    (UUID(), 'openrouter', 'meta-llama/llama-3.2-90b-vision-instruct', 'Llama 3.2 90B Vision', 32768, TRUE, TRUE, TRUE, 0.35, 0.40, '["enrichment_class"]'),
    (UUID(), 'openrouter', 'meta-llama/llama-3.2-11b-vision-instruct', 'Llama 3.2 11B Vision', 131072, TRUE, TRUE, TRUE, 0.049, 0.049, '["enrichment_method"]'),
    (UUID(), 'openrouter', 'meta-llama/llama-3.2-3b-instruct:free', 'Llama 3.2 3B (Free)', 131072, TRUE, FALSE, FALSE, 0.00, 0.00, '["feature_suggestion"]'),

    -- Mistral Models (via OpenRouter) - Updated Dec 2025
    (UUID(), 'openrouter', 'mistralai/mistral-large-2512', 'Mistral Large 3', 262144, TRUE, TRUE, FALSE, 0.50, 1.50, '["enrichment_class", "cypher_generation"]'),
    (UUID(), 'openrouter', 'mistralai/mistral-large-2411', 'Mistral Large 2411', 131072, TRUE, TRUE, FALSE, 2.00, 6.00, '["enrichment_class"]'),
    (UUID(), 'openrouter', 'mistralai/mistral-medium-3.1', 'Mistral Medium 3.1', 131072, TRUE, TRUE, FALSE, 0.40, 2.00, '["enrichment_method"]'),
    (UUID(), 'openrouter', 'mistralai/mistral-medium-3', 'Mistral Medium 3', 131072, TRUE, TRUE, FALSE, 0.40, 2.00, '["enrichment_method"]'),
    (UUID(), 'openrouter', 'mistralai/mistral-small-3.2-24b-instruct', 'Mistral Small 3.2 24B', 131072, TRUE, TRUE, TRUE, 0.06, 0.18, '["enrichment_method"]'),
    (UUID(), 'openrouter', 'mistralai/mistral-small-3.1-24b-instruct', 'Mistral Small 3.1 24B', 131072, TRUE, TRUE, TRUE, 0.03, 0.11, '["enrichment_method"]'),
    (UUID(), 'openrouter', 'mistralai/mistral-small-3.1-24b-instruct:free', 'Mistral Small 3.1 24B (Free)', 128000, TRUE, TRUE, TRUE, 0.00, 0.00, '["enrichment_method"]'),
    (UUID(), 'openrouter', 'mistralai/codestral-2508', 'Codestral 2508', 256000, TRUE, TRUE, FALSE, 0.30, 0.90, '["cypher_generation"]'),
    (UUID(), 'openrouter', 'mistralai/devstral-medium', 'Devstral Medium', 131072, TRUE, TRUE, FALSE, 0.40, 2.00, '["cypher_generation"]'),
    (UUID(), 'openrouter', 'mistralai/devstral-small', 'Devstral Small', 128000, TRUE, TRUE, FALSE, 0.07, 0.28, '["cypher_generation"]'),
    (UUID(), 'openrouter', 'mistralai/mixtral-8x22b-instruct', 'Mixtral 8x22B Instruct', 65536, TRUE, TRUE, FALSE, 2.00, 6.00, '["enrichment_method"]'),
    (UUID(), 'openrouter', 'mistralai/mixtral-8x7b-instruct', 'Mixtral 8x7B Instruct', 32768, TRUE, FALSE, FALSE, 0.54, 0.54, '["feature_suggestion"]'),
    (UUID(), 'openrouter', 'mistralai/mistral-nemo', 'Mistral Nemo', 131072, TRUE, TRUE, FALSE, 0.02, 0.04, '["feature_suggestion"]'),
    (UUID(), 'openrouter', 'mistralai/mistral-7b-instruct', 'Mistral 7B Instruct', 32768, TRUE, FALSE, FALSE, 0.028, 0.054, '["feature_suggestion"]'),
    (UUID(), 'openrouter', 'mistralai/mistral-7b-instruct:free', 'Mistral 7B (Free)', 32768, TRUE, FALSE, FALSE, 0.00, 0.00, '["rule_suggestion"]'),
    (UUID(), 'openrouter', 'mistralai/pixtral-large-2411', 'Pixtral Large 2411', 131072, TRUE, TRUE, TRUE, 2.00, 6.00, '["enrichment_class"]'),
    (UUID(), 'openrouter', 'mistralai/pixtral-12b', 'Pixtral 12B', 32768, TRUE, TRUE, TRUE, 0.10, 0.10, '["enrichment_method"]'),

    -- DeepSeek Models (via OpenRouter) - Updated Dec 2025
    (UUID(), 'openrouter', 'deepseek/deepseek-v3.2', 'DeepSeek V3.2', 163840, TRUE, TRUE, FALSE, 0.26, 0.39, '["enrichment_method", "cypher_generation"]'),
    (UUID(), 'openrouter', 'deepseek/deepseek-chat-v3.1', 'DeepSeek V3.1', 163840, TRUE, TRUE, FALSE, 0.20, 0.80, '["enrichment_method"]'),
    (UUID(), 'openrouter', 'deepseek/deepseek-v3.1-terminus', 'DeepSeek V3.1 Terminus', 163840, TRUE, TRUE, FALSE, 0.21, 0.79, '["enrichment_method"]'),
    (UUID(), 'openrouter', 'deepseek/deepseek-chat', 'DeepSeek V3', 163840, TRUE, TRUE, FALSE, 0.30, 1.20, '["enrichment_method"]'),
    (UUID(), 'openrouter', 'deepseek/deepseek-r1', 'DeepSeek R1', 163840, TRUE, TRUE, FALSE, 0.30, 1.20, '["enrichment_class", "cypher_generation"]'),
    (UUID(), 'openrouter', 'deepseek/deepseek-r1-0528', 'DeepSeek R1 0528', 163840, TRUE, TRUE, FALSE, 0.40, 1.75, '["enrichment_class"]'),
    (UUID(), 'openrouter', 'deepseek/deepseek-r1-distill-llama-70b', 'DeepSeek R1 Distill 70B', 131072, TRUE, TRUE, FALSE, 0.03, 0.13, '["enrichment_method"]'),
    (UUID(), 'openrouter', 'deepseek/deepseek-r1-distill-qwen-32b', 'DeepSeek R1 Distill Qwen 32B', 64000, TRUE, TRUE, FALSE, 0.24, 0.24, '["enrichment_method"]'),
    (UUID(), 'openrouter', 'deepseek/deepseek-prover-v2', 'DeepSeek Prover V2', 163840, TRUE, FALSE, FALSE, 0.50, 2.18, '["cypher_generation"]'),

    -- Qwen Models (via OpenRouter) - Updated Dec 2025
    (UUID(), 'openrouter', 'qwen/qwen3-coder', 'Qwen3 Coder 480B', 262144, TRUE, TRUE, FALSE, 0.22, 0.95, '["cypher_generation"]'),
    (UUID(), 'openrouter', 'qwen/qwen3-coder:free', 'Qwen3 Coder 480B (Free)', 262000, TRUE, TRUE, FALSE, 0.00, 0.00, '["cypher_generation"]'),
    (UUID(), 'openrouter', 'qwen/qwen3-coder-flash', 'Qwen3 Coder Flash', 128000, TRUE, TRUE, FALSE, 0.30, 1.50, '["cypher_generation"]'),
    (UUID(), 'openrouter', 'qwen/qwen3-coder-plus', 'Qwen3 Coder Plus', 128000, TRUE, TRUE, FALSE, 1.00, 5.00, '["cypher_generation"]'),
    (UUID(), 'openrouter', 'qwen/qwen3-max', 'Qwen3 Max', 256000, TRUE, TRUE, FALSE, 1.20, 6.00, '["enrichment_class"]'),
    (UUID(), 'openrouter', 'qwen/qwen3-235b-a22b', 'Qwen3 235B', 40960, TRUE, TRUE, FALSE, 0.18, 0.54, '["enrichment_class", "enrichment_method"]'),
    (UUID(), 'openrouter', 'qwen/qwen3-235b-a22b:free', 'Qwen3 235B (Free)', 131072, TRUE, TRUE, FALSE, 0.00, 0.00, '["enrichment_method"]'),
    (UUID(), 'openrouter', 'qwen/qwen3-32b', 'Qwen3 32B', 40960, TRUE, TRUE, FALSE, 0.08, 0.24, '["enrichment_method"]'),
    (UUID(), 'openrouter', 'qwen/qwen3-14b', 'Qwen3 14B', 40960, TRUE, TRUE, FALSE, 0.05, 0.22, '["enrichment_method"]'),
    (UUID(), 'openrouter', 'qwen/qwen3-8b', 'Qwen3 8B', 128000, TRUE, TRUE, FALSE, 0.028, 0.11, '["feature_suggestion"]'),
    (UUID(), 'openrouter', 'qwen/qwen3-4b:free', 'Qwen3 4B (Free)', 40960, TRUE, TRUE, FALSE, 0.00, 0.00, '["feature_suggestion"]'),
    (UUID(), 'openrouter', 'qwen/qwen-2.5-72b-instruct', 'Qwen 2.5 72B Instruct', 32768, TRUE, TRUE, FALSE, 0.07, 0.26, '["enrichment_class", "enrichment_method"]'),
    (UUID(), 'openrouter', 'qwen/qwen-2.5-coder-32b-instruct', 'Qwen 2.5 Coder 32B', 32768, TRUE, TRUE, FALSE, 0.03, 0.11, '["cypher_generation"]'),
    (UUID(), 'openrouter', 'qwen/qwen-2.5-7b-instruct', 'Qwen 2.5 7B Instruct', 32768, TRUE, TRUE, FALSE, 0.04, 0.10, '["feature_suggestion", "rule_suggestion"]'),
    (UUID(), 'openrouter', 'qwen/qwq-32b', 'QwQ 32B', 32768, TRUE, FALSE, FALSE, 0.15, 0.40, '["enrichment_method"]'),
    (UUID(), 'openrouter', 'qwen/qwen-plus', 'Qwen Plus', 131072, TRUE, TRUE, FALSE, 0.40, 1.20, '["enrichment_method"]'),
    (UUID(), 'openrouter', 'qwen/qwen-turbo', 'Qwen Turbo', 1000000, TRUE, TRUE, FALSE, 0.05, 0.20, '["feature_suggestion"]'),
    (UUID(), 'openrouter', 'qwen/qwen3-vl-235b-a22b-instruct', 'Qwen3 VL 235B', 262144, TRUE, TRUE, TRUE, 0.20, 1.20, '["enrichment_class"]'),
    (UUID(), 'openrouter', 'qwen/qwen3-vl-30b-a3b-instruct', 'Qwen3 VL 30B', 131072, TRUE, TRUE, TRUE, 0.14, 1.00, '["enrichment_method"]'),

    -- xAI Grok Models (via OpenRouter) - Updated Dec 2025
    (UUID(), 'openrouter', 'x-ai/grok-4', 'Grok 4', 256000, TRUE, TRUE, TRUE, 3.00, 15.00, '["enrichment_class", "cypher_generation"]'),
    (UUID(), 'openrouter', 'x-ai/grok-4-fast', 'Grok 4 Fast', 2000000, TRUE, TRUE, TRUE, 0.20, 0.50, '["enrichment_method"]'),
    (UUID(), 'openrouter', 'x-ai/grok-4.1-fast', 'Grok 4.1 Fast', 2000000, TRUE, TRUE, TRUE, 0.20, 0.50, '["enrichment_method"]'),
    (UUID(), 'openrouter', 'x-ai/grok-code-fast-1', 'Grok Code Fast 1', 256000, TRUE, TRUE, FALSE, 0.20, 1.50, '["cypher_generation"]'),
    (UUID(), 'openrouter', 'x-ai/grok-3', 'Grok 3', 131072, TRUE, TRUE, TRUE, 3.00, 15.00, '["enrichment_class"]'),
    (UUID(), 'openrouter', 'x-ai/grok-3-beta', 'Grok 3 Beta', 131072, TRUE, TRUE, TRUE, 3.00, 15.00, '["enrichment_class"]'),
    (UUID(), 'openrouter', 'x-ai/grok-3-mini', 'Grok 3 Mini', 131072, TRUE, TRUE, TRUE, 0.30, 0.50, '["enrichment_method"]'),
    (UUID(), 'openrouter', 'x-ai/grok-3-mini-beta', 'Grok 3 Mini Beta', 131072, TRUE, TRUE, TRUE, 0.30, 0.50, '["enrichment_method"]'),

    -- Cohere Models (via OpenRouter) - Updated Dec 2025
    (UUID(), 'openrouter', 'cohere/command-a', 'Command A', 256000, TRUE, TRUE, FALSE, 2.50, 10.00, '["enrichment_class"]'),
    (UUID(), 'openrouter', 'cohere/command-r-plus-08-2024', 'Command R+ (Aug 2024)', 128000, TRUE, TRUE, FALSE, 2.50, 10.00, '["enrichment_class"]'),
    (UUID(), 'openrouter', 'cohere/command-r-08-2024', 'Command R (Aug 2024)', 128000, TRUE, TRUE, FALSE, 0.15, 0.60, '["enrichment_method"]'),
    (UUID(), 'openrouter', 'cohere/command-r7b-12-2024', 'Command R7B (Dec 2024)', 128000, TRUE, TRUE, FALSE, 0.0375, 0.15, '["feature_suggestion"]'),

    -- =========================================================================
    -- DIRECT GOOGLE AI MODELS (via Google AI Studio / Vertex AI)
    -- =========================================================================
    (UUID(), 'google', 'gemini-2.5-pro-preview-05-06', 'Gemini 2.5 Pro Preview', 1048576, TRUE, TRUE, TRUE, 1.25, 10.00, '["enrichment_class", "cypher_generation"]'),
    (UUID(), 'google', 'gemini-2.5-flash-preview-09-2025', 'Gemini 2.5 Flash Preview', 1048576, TRUE, TRUE, TRUE, 0.30, 2.50, '["enrichment_method", "feature_suggestion"]'),
    (UUID(), 'google', 'gemini-2.5-flash-lite-preview-09-2025', 'Gemini 2.5 Flash Lite', 1048576, TRUE, TRUE, TRUE, 0.10, 0.40, '["rule_suggestion"]'),
    (UUID(), 'google', 'gemini-2.0-flash', 'Gemini 2.0 Flash', 1048576, TRUE, TRUE, TRUE, 0.10, 0.40, '["enrichment_method"]'),
    (UUID(), 'google', 'gemini-2.0-flash-lite', 'Gemini 2.0 Flash Lite', 1048576, TRUE, TRUE, TRUE, 0.075, 0.30, '["rule_suggestion"]'),

    -- =========================================================================
    -- DIRECT OPENAI MODELS (via OpenAI API)
    -- =========================================================================
    (UUID(), 'openai', 'gpt-4.1', 'GPT-4.1', 1047576, TRUE, TRUE, TRUE, 2.00, 8.00, '["cypher_generation", "enrichment_class"]'),
    (UUID(), 'openai', 'gpt-4.1-mini', 'GPT-4.1 Mini', 1047576, TRUE, TRUE, TRUE, 0.40, 1.60, '["enrichment_method", "feature_suggestion"]'),
    (UUID(), 'openai', 'gpt-4.1-nano', 'GPT-4.1 Nano', 1047576, TRUE, TRUE, TRUE, 0.10, 0.40, '["rule_suggestion"]'),
    (UUID(), 'openai', 'gpt-4o', 'GPT-4o', 128000, TRUE, TRUE, TRUE, 2.50, 10.00, '["cypher_generation", "enrichment_class"]'),
    (UUID(), 'openai', 'gpt-4o-mini', 'GPT-4o Mini', 128000, TRUE, TRUE, TRUE, 0.15, 0.60, '["enrichment_method", "feature_suggestion", "rule_suggestion"]'),
    (UUID(), 'openai', 'o3', 'o3', 200000, TRUE, TRUE, TRUE, 2.00, 8.00, '["enrichment_class", "cypher_generation"]'),
    (UUID(), 'openai', 'o3-mini', 'o3 Mini', 200000, TRUE, TRUE, FALSE, 1.10, 4.40, '["cypher_generation"]'),
    (UUID(), 'openai', 'o1', 'o1', 200000, TRUE, TRUE, TRUE, 15.00, 60.00, '["enrichment_class", "cypher_generation"]'),
    (UUID(), 'openai', 'gpt-4-turbo', 'GPT-4 Turbo', 128000, TRUE, TRUE, TRUE, 10.00, 30.00, '["enrichment_class"]'),

    -- =========================================================================
    -- DIRECT ANTHROPIC MODELS (via Anthropic API)
    -- Model IDs follow Anthropic API format: claude-{version}-{date}
    -- =========================================================================
    (UUID(), 'anthropic', 'claude-sonnet-4-5-20250514', 'Claude Sonnet 4.5', 1000000, TRUE, TRUE, TRUE, 3.00, 15.00, '["enrichment_class", "enrichment_module", "system_prompt_generation"]'),
    (UUID(), 'anthropic', 'claude-sonnet-4-20250514', 'Claude Sonnet 4', 1000000, TRUE, TRUE, TRUE, 3.00, 15.00, '["enrichment_class", "enrichment_module", "system_prompt_generation"]'),
    (UUID(), 'anthropic', 'claude-opus-4-5-20250514', 'Claude Opus 4.5', 200000, TRUE, TRUE, TRUE, 5.00, 25.00, '["enrichment_class", "enrichment_module"]'),
    (UUID(), 'anthropic', 'claude-opus-4-20250514', 'Claude Opus 4', 200000, TRUE, TRUE, TRUE, 15.00, 75.00, '["enrichment_class"]'),
    (UUID(), 'anthropic', 'claude-3-7-sonnet-20250219', 'Claude 3.7 Sonnet', 200000, TRUE, TRUE, TRUE, 3.00, 15.00, '["enrichment_class", "cypher_generation"]'),
    (UUID(), 'anthropic', 'claude-3-5-sonnet-20241022', 'Claude 3.5 Sonnet', 200000, TRUE, TRUE, TRUE, 6.00, 30.00, '["enrichment_class", "enrichment_module"]'),
    (UUID(), 'anthropic', 'claude-3-opus-20240229', 'Claude 3 Opus', 200000, TRUE, TRUE, TRUE, 15.00, 75.00, '["enrichment_class"]'),
    (UUID(), 'anthropic', 'claude-haiku-4-5-20250514', 'Claude Haiku 4.5', 200000, TRUE, TRUE, TRUE, 1.00, 5.00, '["enrichment_method", "feature_suggestion"]'),
    (UUID(), 'anthropic', 'claude-3-5-haiku-20241022', 'Claude 3.5 Haiku', 200000, TRUE, TRUE, FALSE, 0.80, 4.00, '["enrichment_method", "feature_suggestion"]'),
    (UUID(), 'anthropic', 'claude-3-haiku-20240307', 'Claude 3 Haiku', 200000, TRUE, TRUE, TRUE, 0.25, 1.25, '["enrichment_method", "rule_suggestion"]'),

    -- =========================================================================
    -- OLLAMA MODELS (Local/Self-hosted - No cost)
    -- =========================================================================
    (UUID(), 'ollama', 'llama4:maverick', 'Llama 4 Maverick', 1048576, TRUE, TRUE, TRUE, NULL, NULL, '["enrichment_class", "cypher_generation"]'),
    (UUID(), 'ollama', 'llama4:scout', 'Llama 4 Scout', 327680, TRUE, TRUE, TRUE, NULL, NULL, '["enrichment_method"]'),
    (UUID(), 'ollama', 'llama3.3:70b', 'Llama 3.3 70B', 131072, TRUE, TRUE, FALSE, NULL, NULL, '["enrichment_method", "cypher_generation"]'),
    (UUID(), 'ollama', 'llama3.1:70b', 'Llama 3.1 70B', 131072, TRUE, TRUE, FALSE, NULL, NULL, '["enrichment_method"]'),
    (UUID(), 'ollama', 'llama3.1:8b', 'Llama 3.1 8B', 131072, TRUE, TRUE, FALSE, NULL, NULL, '["feature_suggestion"]'),
    (UUID(), 'ollama', 'llama3.2:3b', 'Llama 3.2 3B', 131072, TRUE, FALSE, FALSE, NULL, NULL, '["rule_suggestion"]'),
    (UUID(), 'ollama', 'qwen3:235b', 'Qwen3 235B', 40960, TRUE, TRUE, FALSE, NULL, NULL, '["enrichment_class"]'),
    (UUID(), 'ollama', 'qwen3-coder:480b', 'Qwen3 Coder 480B', 262144, TRUE, TRUE, FALSE, NULL, NULL, '["cypher_generation"]'),
    (UUID(), 'ollama', 'qwen2.5:72b', 'Qwen 2.5 72B', 32768, TRUE, TRUE, FALSE, NULL, NULL, '["enrichment_class"]'),
    (UUID(), 'ollama', 'qwen2.5:32b', 'Qwen 2.5 32B', 32768, TRUE, TRUE, FALSE, NULL, NULL, '["enrichment_method"]'),
    (UUID(), 'ollama', 'qwen2.5-coder:32b', 'Qwen 2.5 Coder 32B', 32768, TRUE, TRUE, FALSE, NULL, NULL, '["cypher_generation"]'),
    (UUID(), 'ollama', 'qwen2.5-coder:7b', 'Qwen 2.5 Coder 7B', 32768, TRUE, TRUE, FALSE, NULL, NULL, '["cypher_generation"]'),
    (UUID(), 'ollama', 'deepseek-v3:latest', 'DeepSeek V3', 163840, TRUE, TRUE, FALSE, NULL, NULL, '["enrichment_method"]'),
    (UUID(), 'ollama', 'deepseek-r1:70b', 'DeepSeek R1 70B', 163840, TRUE, TRUE, FALSE, NULL, NULL, '["enrichment_class"]'),
    (UUID(), 'ollama', 'deepseek-r1:32b', 'DeepSeek R1 32B', 64000, TRUE, TRUE, FALSE, NULL, NULL, '["enrichment_method"]'),
    (UUID(), 'ollama', 'mistral-large:latest', 'Mistral Large 3', 262144, TRUE, TRUE, FALSE, NULL, NULL, '["enrichment_class"]'),
    (UUID(), 'ollama', 'mistral-small:latest', 'Mistral Small 3.2', 131072, TRUE, TRUE, TRUE, NULL, NULL, '["enrichment_method"]'),
    (UUID(), 'ollama', 'mistral-nemo:latest', 'Mistral Nemo', 131072, TRUE, TRUE, FALSE, NULL, NULL, '["feature_suggestion"]'),
    (UUID(), 'ollama', 'codestral:latest', 'Codestral 2508', 256000, TRUE, TRUE, FALSE, NULL, NULL, '["cypher_generation"]'),
    (UUID(), 'ollama', 'mixtral:8x22b', 'Mixtral 8x22B', 65536, TRUE, TRUE, FALSE, NULL, NULL, '["enrichment_method"]'),
    (UUID(), 'ollama', 'mixtral:8x7b', 'Mixtral 8x7B', 32768, TRUE, FALSE, FALSE, NULL, NULL, '["feature_suggestion"]'),
    (UUID(), 'ollama', 'phi4:14b', 'Phi-4 14B', 128000, TRUE, FALSE, FALSE, NULL, NULL, '["feature_suggestion"]'),
    (UUID(), 'ollama', 'gemma2:27b', 'Gemma 2 27B', 8192, TRUE, FALSE, FALSE, NULL, NULL, '["enrichment_method"]'),
    (UUID(), 'ollama', 'gemma2:9b', 'Gemma 2 9B', 8192, TRUE, FALSE, FALSE, NULL, NULL, '["feature_suggestion"]');
