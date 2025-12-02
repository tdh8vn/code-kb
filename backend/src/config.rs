use serde::Deserialize;
use std::env;

#[derive(Debug, Clone, Deserialize)]
pub struct Config {
    pub server: ServerConfig,
    pub database: DatabaseConfig,
    pub redis: RedisConfig,
    pub falkordb: FalkorDBConfig,
    pub jwt: JwtConfig,
    pub storage: StorageConfig,
    pub llm: LlmConfig,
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
            llm: LlmConfig {
                orchestrator_provider: env::var("ORCHESTRATOR_PROVIDER")
                    .unwrap_or_else(|_| "google".to_string()),
                orchestrator_model: env::var("ORCHESTRATOR_MODEL")
                    .unwrap_or_else(|_| "gemini-2.0-flash".to_string()),
                orchestrator_api_key: env::var("ORCHESTRATOR_API_KEY")
                    .unwrap_or_else(|_| String::new()),
                cypher_provider: env::var("CYPHER_PROVIDER")
                    .unwrap_or_else(|_| "google".to_string()),
                cypher_model: env::var("CYPHER_MODEL")
                    .unwrap_or_else(|_| "gemini-2.0-flash".to_string()),
                cypher_api_key: env::var("CYPHER_API_KEY")
                    .unwrap_or_else(|_| String::new()),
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
