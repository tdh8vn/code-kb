use serde::Deserialize;
use std::env;
use std::fmt;
use std::str::FromStr;

/// Supported LLM Providers
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LlmProvider {
    OpenRouter,
    Google,
    OpenAI,
    Anthropic,
    Ollama,
    AzureOpenAI,
}

impl fmt::Display for LlmProvider {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LlmProvider::OpenRouter => write!(f, "openrouter"),
            LlmProvider::Google => write!(f, "google"),
            LlmProvider::OpenAI => write!(f, "openai"),
            LlmProvider::Anthropic => write!(f, "anthropic"),
            LlmProvider::Ollama => write!(f, "ollama"),
            LlmProvider::AzureOpenAI => write!(f, "azure_openai"),
        }
    }
}

impl FromStr for LlmProvider {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "openrouter" => Ok(LlmProvider::OpenRouter),
            "google" => Ok(LlmProvider::Google),
            "openai" => Ok(LlmProvider::OpenAI),
            "anthropic" => Ok(LlmProvider::Anthropic),
            "ollama" => Ok(LlmProvider::Ollama),
            "azure_openai" | "azure-openai" | "azureopenai" => Ok(LlmProvider::AzureOpenAI),
            _ => Err(format!("Unknown provider: {}", s)),
        }
    }
}

impl Default for LlmProvider {
    fn default() -> Self {
        LlmProvider::OpenRouter
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct Config {
    pub server: ServerConfig,
    pub database: DatabaseConfig,
    pub redis: RedisConfig,
    pub falkordb: FalkorDBConfig,
    pub jwt: JwtConfig,
    pub storage: StorageConfig,
    pub llm_providers: LlmProvidersConfig,
    pub task_models: TaskModelsConfig,
    pub llm: LlmConfig, // Legacy - deprecated
    pub embedding: EmbeddingConfig,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DatabaseConfig {
    pub host: String,
    pub port: u16,
    pub database: String,
    pub user: String,
    pub password: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RedisConfig {
    pub host: String,
    pub port: u16,
}

#[derive(Debug, Clone, Deserialize)]
pub struct FalkorDBConfig {
    pub host: String,
    pub port: u16,
    pub batch_size: usize,
}

#[derive(Debug, Clone, Deserialize)]
pub struct JwtConfig {
    pub secret: String,
    pub expiration: i64, // seconds
}

#[derive(Debug, Clone, Deserialize)]
pub struct StorageConfig {
    pub path: String,
    pub max_upload_size: usize, // bytes
}

/// All LLM Provider Configurations
/// Users can configure API keys and settings for multiple providers
#[derive(Debug, Clone, Deserialize)]
pub struct LlmProvidersConfig {
    pub default_provider: LlmProvider,
    pub openrouter: OpenRouterConfig,
    pub google: GoogleConfig,
    pub openai: OpenAIConfig,
    pub anthropic: AnthropicConfig,
    pub ollama: OllamaConfig,
    pub azure_openai: AzureOpenAIConfig,
}

/// OpenRouter Configuration
/// OpenRouter provides unified access to 100+ LLM models via a single API
#[derive(Debug, Clone, Deserialize)]
pub struct OpenRouterConfig {
    pub api_key: String,
    pub base_url: String,
    pub default_model: String,
    pub site_url: Option<String>,
    pub app_name: Option<String>,
}

/// Google AI (Gemini) Configuration
#[derive(Debug, Clone, Deserialize)]
pub struct GoogleConfig {
    pub api_key: String,
    pub base_url: String,
    pub default_model: String,
}

/// OpenAI Configuration
#[derive(Debug, Clone, Deserialize)]
pub struct OpenAIConfig {
    pub api_key: String,
    pub base_url: String,
    pub default_model: String,
    pub organization_id: Option<String>,
}

/// Anthropic Configuration
#[derive(Debug, Clone, Deserialize)]
pub struct AnthropicConfig {
    pub api_key: String,
    pub base_url: String,
    pub default_model: String,
}

/// Ollama Configuration (local LLM server)
#[derive(Debug, Clone, Deserialize)]
pub struct OllamaConfig {
    pub base_url: String,
    pub default_model: String,
}

/// Azure OpenAI Configuration
#[derive(Debug, Clone, Deserialize)]
pub struct AzureOpenAIConfig {
    pub api_key: String,
    pub endpoint: String,
    pub deployment_name: String,
    pub api_version: String,
}

/// Per-Task Model Configuration with provider selection
#[derive(Debug, Clone, Deserialize)]
pub struct TaskModelConfig {
    pub provider: LlmProvider,
    pub model: String,
    pub fallback_provider: Option<LlmProvider>,
    pub fallback_model: Option<String>,
}

/// Task-specific model configurations
#[derive(Debug, Clone, Deserialize)]
pub struct TaskModelsConfig {
    pub enrichment_class: TaskModelConfig,
    pub enrichment_method: TaskModelConfig,
    pub enrichment_module: TaskModelConfig,
    pub cypher: TaskModelConfig,
    pub system_prompt: TaskModelConfig,
    pub suggestion: TaskModelConfig,
    /// Model for synthesizing description from enriched fields
    /// Used after enrichment to generate optimized description for semantic search
    pub description_synthesis: TaskModelConfig,
}

/// Legacy LLM Config (deprecated - use OpenRouterConfig)
#[derive(Debug, Clone, Deserialize)]
pub struct LlmConfig {
    pub orchestrator_provider: String,
    pub orchestrator_model: String,
    pub orchestrator_api_key: String,
    pub cypher_provider: String,
    pub cypher_model: String,
    pub cypher_api_key: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct EmbeddingConfig {
    pub model_path: String,
    pub dimension: usize,
}

impl Config {
    /// Get API key with fallback chain - returns first non-empty value found
    fn get_api_key_with_fallback(keys: &[&str]) -> String {
        for key in keys {
            if let Ok(value) = env::var(key) {
                if !value.is_empty() {
                    return value;
                }
            }
        }
        String::new()
    }

    pub fn from_env() -> Result<Self, config::ConfigError> {
        Ok(Config {
            server: ServerConfig {
                host: env::var("SERVER_HOST").unwrap_or_else(|_| "0.0.0.0".to_string()),
                port: env::var("SERVER_PORT")
                    .unwrap_or_else(|_| "8080".to_string())
                    .parse()
                    .unwrap_or(8080),
            },
            database: DatabaseConfig {
                host: env::var("MYSQL_HOST").unwrap_or_else(|_| "localhost".to_string()),
                port: env::var("MYSQL_PORT")
                    .unwrap_or_else(|_| "3306".to_string())
                    .parse()
                    .unwrap_or(3306),
                database: env::var("MYSQL_DATABASE").unwrap_or_else(|_| "graphcode".to_string()),
                user: env::var("MYSQL_USER").unwrap_or_else(|_| "graphcode_user".to_string()),
                password: env::var("MYSQL_PASSWORD").expect("MYSQL_PASSWORD must be set"),
            },
            redis: RedisConfig {
                host: env::var("REDIS_HOST").unwrap_or_else(|_| "localhost".to_string()),
                port: env::var("REDIS_PORT")
                    .unwrap_or_else(|_| "6379".to_string())
                    .parse()
                    .unwrap_or(6379),
            },
            falkordb: FalkorDBConfig {
                host: env::var("FALKORDB_HOST").unwrap_or_else(|_| "localhost".to_string()),
                port: env::var("FALKORDB_PORT")
                    .unwrap_or_else(|_| "6379".to_string())
                    .parse()
                    .unwrap_or(6379),
                batch_size: env::var("FALKORDB_BATCH_SIZE")
                    .unwrap_or_else(|_| "1000".to_string())
                    .parse()
                    .unwrap_or(1000),
            },
            jwt: JwtConfig {
                secret: env::var("JWT_SECRET").expect("JWT_SECRET must be set"),
                expiration: env::var("JWT_EXPIRATION")
                    .unwrap_or_else(|_| "86400".to_string())
                    .parse()
                    .unwrap_or(86400),
            },
            storage: StorageConfig {
                path: env::var("STORAGE_PATH")
                    .unwrap_or_else(|_| "/var/graphcode/storage".to_string()),
                max_upload_size: env::var("MAX_UPLOAD_SIZE")
                    .unwrap_or_else(|_| "1073741824".to_string())
                    .parse()
                    .unwrap_or(1073741824), // 1GB
            },
            // LLM Provider Configurations
            llm_providers: LlmProvidersConfig {
                default_provider: env::var("DEFAULT_LLM_PROVIDER")
                    .unwrap_or_else(|_| "openrouter".to_string())
                    .parse()
                    .unwrap_or(LlmProvider::OpenRouter),
                // OpenRouter Configuration (unified gateway to 100+ models)
                openrouter: OpenRouterConfig {
                    api_key: env::var("OPENROUTER_API_KEY")
                        .unwrap_or_else(|_| String::new()),
                    base_url: env::var("OPENROUTER_BASE_URL")
                        .unwrap_or_else(|_| "https://openrouter.ai/api/v1".to_string()),
                    default_model: env::var("OPENROUTER_DEFAULT_MODEL")
                        .unwrap_or_else(|_| "anthropic/claude-3.5-sonnet".to_string()),
                    site_url: env::var("OPENROUTER_SITE_URL").ok().filter(|s| !s.is_empty()),
                    app_name: env::var("OPENROUTER_APP_NAME").ok().filter(|s| !s.is_empty()),
                },
                // Google AI (Gemini) Configuration
                google: GoogleConfig {
                    api_key: env::var("GOOGLE_API_KEY")
                        .unwrap_or_else(|_| String::new()),
                    base_url: env::var("GOOGLE_BASE_URL")
                        .unwrap_or_else(|_| "https://generativelanguage.googleapis.com/v1beta".to_string()),
                    default_model: env::var("GOOGLE_DEFAULT_MODEL")
                        .unwrap_or_else(|_| "gemini-2.0-flash".to_string()),
                },
                // OpenAI Configuration
                openai: OpenAIConfig {
                    api_key: env::var("OPENAI_API_KEY")
                        .unwrap_or_else(|_| String::new()),
                    base_url: env::var("OPENAI_BASE_URL")
                        .unwrap_or_else(|_| "https://api.openai.com/v1".to_string()),
                    default_model: env::var("OPENAI_DEFAULT_MODEL")
                        .unwrap_or_else(|_| "gpt-4o".to_string()),
                    organization_id: env::var("OPENAI_ORGANIZATION_ID").ok().filter(|s| !s.is_empty()),
                },
                // Anthropic Configuration
                anthropic: AnthropicConfig {
                    api_key: env::var("ANTHROPIC_API_KEY")
                        .unwrap_or_else(|_| String::new()),
                    base_url: env::var("ANTHROPIC_BASE_URL")
                        .unwrap_or_else(|_| "https://api.anthropic.com/v1".to_string()),
                    default_model: env::var("ANTHROPIC_DEFAULT_MODEL")
                        .unwrap_or_else(|_| "claude-3-5-sonnet-20241022".to_string()),
                },
                // Ollama Configuration (local LLM server - no API key required)
                ollama: OllamaConfig {
                    base_url: env::var("OLLAMA_BASE_URL")
                        .unwrap_or_else(|_| "http://localhost:11434".to_string()),
                    default_model: env::var("OLLAMA_DEFAULT_MODEL")
                        .unwrap_or_else(|_| "llama3.1".to_string()),
                },
                // Azure OpenAI Configuration
                azure_openai: AzureOpenAIConfig {
                    api_key: env::var("AZURE_OPENAI_API_KEY")
                        .unwrap_or_else(|_| String::new()),
                    endpoint: env::var("AZURE_OPENAI_ENDPOINT")
                        .unwrap_or_else(|_| String::new()),
                    deployment_name: env::var("AZURE_OPENAI_DEPLOYMENT")
                        .unwrap_or_else(|_| String::new()),
                    api_version: env::var("AZURE_OPENAI_API_VERSION")
                        .unwrap_or_else(|_| "2024-02-15-preview".to_string()),
                },
            },
            // Per-Task Model Configuration (defaults - can be overridden per project in database)
            task_models: TaskModelsConfig {
                enrichment_class: TaskModelConfig {
                    provider: env::var("ENRICHMENT_CLASS_PROVIDER")
                        .unwrap_or_else(|_| "openrouter".to_string())
                        .parse()
                        .unwrap_or(LlmProvider::OpenRouter),
                    model: env::var("ENRICHMENT_CLASS_MODEL")
                        .unwrap_or_else(|_| "anthropic/claude-3.5-sonnet".to_string()),
                    fallback_provider: env::var("ENRICHMENT_CLASS_FALLBACK_PROVIDER")
                        .ok()
                        .and_then(|s| s.parse().ok()),
                    fallback_model: env::var("ENRICHMENT_CLASS_FALLBACK_MODEL")
                        .ok()
                        .filter(|s| !s.is_empty()),
                },
                enrichment_method: TaskModelConfig {
                    provider: env::var("ENRICHMENT_METHOD_PROVIDER")
                        .unwrap_or_else(|_| "openrouter".to_string())
                        .parse()
                        .unwrap_or(LlmProvider::OpenRouter),
                    model: env::var("ENRICHMENT_METHOD_MODEL")
                        .unwrap_or_else(|_| "openai/gpt-4o-mini".to_string()),
                    fallback_provider: env::var("ENRICHMENT_METHOD_FALLBACK_PROVIDER")
                        .ok()
                        .and_then(|s| s.parse().ok()),
                    fallback_model: env::var("ENRICHMENT_METHOD_FALLBACK_MODEL")
                        .ok()
                        .filter(|s| !s.is_empty()),
                },
                enrichment_module: TaskModelConfig {
                    provider: env::var("ENRICHMENT_MODULE_PROVIDER")
                        .unwrap_or_else(|_| "openrouter".to_string())
                        .parse()
                        .unwrap_or(LlmProvider::OpenRouter),
                    model: env::var("ENRICHMENT_MODULE_MODEL")
                        .unwrap_or_else(|_| "anthropic/claude-3.5-sonnet".to_string()),
                    fallback_provider: env::var("ENRICHMENT_MODULE_FALLBACK_PROVIDER")
                        .ok()
                        .and_then(|s| s.parse().ok()),
                    fallback_model: env::var("ENRICHMENT_MODULE_FALLBACK_MODEL")
                        .ok()
                        .filter(|s| !s.is_empty()),
                },
                cypher: TaskModelConfig {
                    provider: env::var("CYPHER_PROVIDER")
                        .unwrap_or_else(|_| "openrouter".to_string())
                        .parse()
                        .unwrap_or(LlmProvider::OpenRouter),
                    model: env::var("CYPHER_MODEL")
                        .unwrap_or_else(|_| "openai/gpt-4o".to_string()),
                    fallback_provider: env::var("CYPHER_FALLBACK_PROVIDER")
                        .ok()
                        .and_then(|s| s.parse().ok()),
                    fallback_model: env::var("CYPHER_FALLBACK_MODEL")
                        .ok()
                        .filter(|s| !s.is_empty()),
                },
                system_prompt: TaskModelConfig {
                    provider: env::var("SYSTEM_PROMPT_PROVIDER")
                        .unwrap_or_else(|_| "openrouter".to_string())
                        .parse()
                        .unwrap_or(LlmProvider::OpenRouter),
                    model: env::var("SYSTEM_PROMPT_MODEL")
                        .unwrap_or_else(|_| "anthropic/claude-3.5-sonnet".to_string()),
                    fallback_provider: None,
                    fallback_model: None,
                },
                suggestion: TaskModelConfig {
                    provider: env::var("SUGGESTION_PROVIDER")
                        .unwrap_or_else(|_| "openrouter".to_string())
                        .parse()
                        .unwrap_or(LlmProvider::OpenRouter),
                    model: env::var("SUGGESTION_MODEL")
                        .unwrap_or_else(|_| "openai/gpt-4o-mini".to_string()),
                    fallback_provider: None,
                    fallback_model: None,
                },
                description_synthesis: TaskModelConfig {
                    provider: env::var("DESCRIPTION_SYNTHESIS_PROVIDER")
                        .unwrap_or_else(|_| "openrouter".to_string())
                        .parse()
                        .unwrap_or(LlmProvider::OpenRouter),
                    model: env::var("DESCRIPTION_SYNTHESIS_MODEL")
                        .unwrap_or_else(|_| "openai/gpt-4o-mini".to_string()),
                    fallback_provider: env::var("DESCRIPTION_SYNTHESIS_FALLBACK_PROVIDER")
                        .ok()
                        .and_then(|s| s.parse().ok()),
                    fallback_model: env::var("DESCRIPTION_SYNTHESIS_FALLBACK_MODEL")
                        .ok()
                        .filter(|s| !s.is_empty()),
                },
            },
            // Legacy LLM Config (deprecated - for backward compatibility)
            // Falls back to provider-specific keys if legacy keys not set or empty
            llm: LlmConfig {
                orchestrator_provider: env::var("ORCHESTRATOR_PROVIDER")
                    .unwrap_or_else(|_| "openrouter".to_string()),
                orchestrator_model: env::var("ORCHESTRATOR_MODEL")
                    .unwrap_or_else(|_| "anthropic/claude-3.5-sonnet".to_string()),
                orchestrator_api_key: Self::get_api_key_with_fallback(&[
                    "ORCHESTRATOR_API_KEY",
                    "OPENROUTER_API_KEY",
                    "GOOGLE_API_KEY",
                    "OPENAI_API_KEY",
                    "ANTHROPIC_API_KEY",
                ]),
                cypher_provider: env::var("CYPHER_PROVIDER")
                    .unwrap_or_else(|_| "openrouter".to_string()),
                cypher_model: env::var("CYPHER_MODEL")
                    .unwrap_or_else(|_| "openai/gpt-4o".to_string()),
                cypher_api_key: Self::get_api_key_with_fallback(&[
                    "CYPHER_API_KEY",
                    "OPENROUTER_API_KEY",
                    "GOOGLE_API_KEY",
                    "OPENAI_API_KEY",
                ]),
            },
            embedding: EmbeddingConfig {
                model_path: env::var("EMBEDDING_MODEL_PATH")
                    .unwrap_or_else(|_| "./models/unixcoder-base.onnx".to_string()),
                dimension: env::var("EMBEDDING_DIMENSION")
                    .unwrap_or_else(|_| "768".to_string())
                    .parse()
                    .unwrap_or(768),
            },
        })
    }
}
