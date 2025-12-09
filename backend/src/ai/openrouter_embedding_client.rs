//! OpenRouter Embedding Client
//!
//! Provides embedding generation using OpenAI's text-embedding-3-large model via OpenRouter.
//! Used for feature embeddings to enable semantic search during enrichment.

use log::{debug, warn};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::time::Duration;

use crate::config::OpenRouterConfig;
use crate::error::AppError;

/// Default embedding model (OpenAI's text-embedding-3-large via OpenRouter)
pub const DEFAULT_EMBEDDING_MODEL: &str = "openai/text-embedding-3-large";

/// Default embedding dimension for text-embedding-3-large
pub const DEFAULT_EMBEDDING_DIMENSION: usize = 3072;

/// Maximum texts per batch for embedding requests
pub const MAX_BATCH_SIZE: usize = 100;

/// OpenRouter Embedding Client
///
/// Generates embeddings using OpenAI's text-embedding-3-large model via OpenRouter API.
/// Primarily used for feature embeddings to enable semantic search.
pub struct OpenRouterEmbeddingClient {
    client: Client,
    api_key: String,
    base_url: String,
    model: String,
    dimension: usize,
    site_url: Option<String>,
    app_name: Option<String>,
}

impl OpenRouterEmbeddingClient {
    /// Create a new OpenRouter embedding client from config
    pub fn new(config: &OpenRouterConfig) -> Self {
        Self::with_model(
            config,
            DEFAULT_EMBEDDING_MODEL.to_string(),
            DEFAULT_EMBEDDING_DIMENSION,
        )
    }

    /// Create with custom model and dimension
    pub fn with_model(config: &OpenRouterConfig, model: String, dimension: usize) -> Self {
        let client = Client::builder()
            .timeout(Duration::from_secs(120))
            .build()
            .expect("Failed to create HTTP client");

        OpenRouterEmbeddingClient {
            client,
            api_key: config.api_key.clone(),
            base_url: config.base_url.clone(),
            model,
            dimension,
            site_url: config.site_url.clone(),
            app_name: config.app_name.clone(),
        }
    }

    /// Get the embedding dimension
    pub fn dimension(&self) -> usize {
        self.dimension
    }

    /// Get the model name
    pub fn model(&self) -> &str {
        &self.model
    }

    /// Build the embeddings API URL
    fn build_url(&self) -> String {
        format!("{}/embeddings", self.base_url)
    }

    /// Generate embedding for a single text
    pub async fn embed_text(&self, text: &str) -> Result<Vec<f32>, AppError> {
        let embeddings = self.embed_batch(&[text]).await?;
        embeddings
            .into_iter()
            .next()
            .ok_or_else(|| AppError::InternalError("Empty embedding response".to_string()))
    }

    /// Generate embeddings for multiple texts (batched)
    ///
    /// OpenRouter/OpenAI supports batched embedding requests for efficiency.
    /// Returns embeddings in the same order as input texts.
    pub async fn embed_batch(&self, texts: &[&str]) -> Result<Vec<Vec<f32>>, AppError> {
        if texts.is_empty() {
            return Ok(Vec::new());
        }

        if texts.len() > MAX_BATCH_SIZE {
            return Err(AppError::BadRequest(format!(
                "Batch size {} exceeds maximum {}",
                texts.len(),
                MAX_BATCH_SIZE
            )));
        }

        let url = self.build_url();
        let request = EmbeddingRequest {
            model: self.model.clone(),
            input: texts.iter().map(|s| s.to_string()).collect(),
            dimensions: Some(self.dimension),
        };

        debug!(
            "Requesting embeddings for {} texts using model {}",
            texts.len(),
            self.model
        );

        let mut req_builder = self
            .client
            .post(&url)
            .header("Authorization", format!("Bearer {}", self.api_key))
            .header("Content-Type", "application/json");

        // Add OpenRouter-specific headers
        if let Some(site_url) = &self.site_url {
            req_builder = req_builder.header("HTTP-Referer", site_url);
        }
        if let Some(app_name) = &self.app_name {
            req_builder = req_builder.header("X-Title", app_name);
        }

        let response = req_builder.json(&request).send().await.map_err(|e| {
            AppError::InternalError(format!("OpenRouter embedding request failed: {}", e))
        })?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await.unwrap_or_default();
            return Err(AppError::InternalError(format!(
                "OpenRouter embedding API error ({}): {}",
                status, body
            )));
        }

        let embedding_response: EmbeddingResponse = response.json().await.map_err(|e| {
            AppError::InternalError(format!("Failed to parse embedding response: {}", e))
        })?;

        // Sort by index to ensure correct order
        let mut data = embedding_response.data;
        data.sort_by_key(|d| d.index);

        let embeddings: Vec<Vec<f32>> = data.into_iter().map(|d| d.embedding).collect();

        if embeddings.len() != texts.len() {
            warn!(
                "Embedding count mismatch: expected {}, got {}",
                texts.len(),
                embeddings.len()
            );
        }

        debug!(
            "Received {} embeddings, {} tokens used",
            embeddings.len(),
            embedding_response.usage.total_tokens
        );

        Ok(embeddings)
    }

    /// Generate embeddings for multiple texts with automatic batching
    ///
    /// Splits large input into batches of MAX_BATCH_SIZE and processes them sequentially.
    pub async fn embed_batch_auto(
        &self,
        texts: Vec<String>,
        batch_size: usize,
    ) -> Result<Vec<Vec<f32>>, AppError> {
        let batch_size = batch_size.min(MAX_BATCH_SIZE);
        let mut all_embeddings = Vec::with_capacity(texts.len());

        for chunk in texts.chunks(batch_size) {
            let refs: Vec<&str> = chunk.iter().map(|s| s.as_str()).collect();
            let embeddings = self.embed_batch(&refs).await?;
            all_embeddings.extend(embeddings);
        }

        Ok(all_embeddings)
    }
}

// ============================================================================
// Request/Response Structures
// ============================================================================

#[derive(Debug, Serialize)]
struct EmbeddingRequest {
    model: String,
    input: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    dimensions: Option<usize>,
}

#[derive(Debug, Deserialize)]
struct EmbeddingResponse {
    data: Vec<EmbeddingData>,
    usage: EmbeddingUsage,
}

#[derive(Debug, Deserialize)]
struct EmbeddingData {
    index: usize,
    embedding: Vec<f32>,
}

#[derive(Debug, Deserialize)]
struct EmbeddingUsage {
    prompt_tokens: u32,
    total_tokens: u32,
}

// ============================================================================
// Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_config() -> OpenRouterConfig {
        OpenRouterConfig {
            api_key: "test-key".to_string(),
            base_url: "https://openrouter.ai/api/v1".to_string(),
            default_model: "anthropic/claude-3.5-sonnet".to_string(),
            site_url: Some("https://example.com".to_string()),
            app_name: Some("test-app".to_string()),
        }
    }

    #[test]
    fn test_client_creation() {
        let config = create_test_config();
        let client = OpenRouterEmbeddingClient::new(&config);

        assert_eq!(client.model(), DEFAULT_EMBEDDING_MODEL);
        assert_eq!(client.dimension(), DEFAULT_EMBEDDING_DIMENSION);
    }

    #[test]
    fn test_build_url() {
        let config = create_test_config();
        let client = OpenRouterEmbeddingClient::new(&config);

        let url = client.build_url();
        assert_eq!(url, "https://openrouter.ai/api/v1/embeddings");
    }

    #[test]
    fn test_custom_model() {
        let config = create_test_config();
        let client = OpenRouterEmbeddingClient::with_model(
            &config,
            "openai/text-embedding-3-small".to_string(),
            1536,
        );

        assert_eq!(client.model(), "openai/text-embedding-3-small");
        assert_eq!(client.dimension(), 1536);
    }

    #[tokio::test]
    async fn test_empty_batch() {
        let config = create_test_config();
        let client = OpenRouterEmbeddingClient::new(&config);

        let result = client.embed_batch(&[]).await;
        assert!(result.is_ok());
        assert!(result.unwrap().is_empty());
    }

    #[tokio::test]
    async fn test_batch_size_limit() {
        let config = create_test_config();
        let client = OpenRouterEmbeddingClient::new(&config);

        // Create 101 texts (exceeds MAX_BATCH_SIZE)
        let texts: Vec<&str> = (0..101).map(|_| "test").collect();
        let result = client.embed_batch(&texts).await;

        assert!(result.is_err());
        if let Err(AppError::BadRequest(msg)) = result {
            assert!(msg.contains("exceeds maximum"));
        }
    }
}
