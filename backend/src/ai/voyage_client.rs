//! VoyageClient for Voyage AI embeddings API with batch embedding support
//!
//! Supports multiple models:
//! - voyage-3.5: General multilingual text embeddings (1024-dim)
//! - voyage-code-3: Code-specialized embeddings (1024-dim)
//!
//! Implements batch embedding with retry logic, auto-chunking for large batches,
//! and support for document/query input types.

use reqwest;
use serde::{Deserialize, Serialize};
use std::time::Duration;
use thiserror::Error;

/// Maximum number of texts per batch (Voyage AI limit)
const MAX_BATCH_SIZE: usize = 128;

/// Maximum retry attempts for failed requests
const MAX_RETRIES: u32 = 3;

/// Default embedding dimension for voyage models
const DEFAULT_DIMENSION: u32 = 1024;

/// Voyage model for code embeddings
const VOYAGE_CODE_3_MODEL: &str = "voyage-code-3";

/// Voyage model for text embeddings
const VOYAGE_35_MODEL: &str = "voyage-3.5";

// ============================================================================
// VOYAGE MODEL ENUM
// ============================================================================

/// Supported Voyage AI embedding models
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VoyageModel {
    /// voyage-3.5: General multilingual text embeddings (1024-dim)
    /// Best for: Summaries, documentation, natural language
    Voyage35,
    /// voyage-code-3: Code-specialized embeddings (1024-dim)
    /// Best for: Source code, code snippets, programming
    VoyageCode3,
}

impl VoyageModel {
    /// Get the model name as string for API requests
    pub fn as_str(&self) -> &'static str {
        match self {
            VoyageModel::Voyage35 => VOYAGE_35_MODEL,
            VoyageModel::VoyageCode3 => VOYAGE_CODE_3_MODEL,
        }
    }

    /// Get the embedding dimension for this model
    pub fn dimension(&self) -> u32 {
        match self {
            VoyageModel::Voyage35 => 1024,
            VoyageModel::VoyageCode3 => 1024,
        }
    }

    /// Check if this is a code-specialized model
    pub fn is_code_model(&self) -> bool {
        matches!(self, VoyageModel::VoyageCode3)
    }
}

impl Default for VoyageModel {
    fn default() -> Self {
        VoyageModel::Voyage35
    }
}

/// Default timeout in milliseconds
const DEFAULT_TIMEOUT_MS: u64 = 30000;

/// Voyage AI API endpoint
const VOYAGE_API_ENDPOINT: &str = "https://api.voyageai.com/v1/embeddings";

/// Input type for embeddings
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EmbeddingInputType {
    /// For indexing/storing documents
    Document,
    /// For search queries
    Query,
}

impl EmbeddingInputType {
    fn as_str(&self) -> &'static str {
        match self {
            EmbeddingInputType::Document => "document",
            EmbeddingInputType::Query => "query",
        }
    }
}

/// Errors that can occur when using VoyageClient
#[derive(Debug, Error)]
pub enum VoyageError {
    #[error("HTTP error: {0}")]
    Http(#[from] reqwest::Error),

    #[error("API error: {status_code}: {message}")]
    Api {
        status_code: u16,
        message: String,
    },

    #[error("Rate limited, retry after {retry_after_ms}ms")]
    RateLimited {
        retry_after_ms: u64,
    },

    #[error("Invalid input: {0}")]
    InvalidInput(String),

    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
}

/// Request payload for Voyage AI embeddings API
#[derive(Debug, Serialize)]
struct EmbeddingRequest {
    model: String,
    input: Vec<String>,
    input_type: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    output_dimension: Option<u32>,
}

/// Single embedding data point from API response
#[derive(Debug, Deserialize)]
struct EmbeddingData {
    index: usize,
    embedding: Vec<f32>,
}

/// Usage statistics from API response
#[derive(Debug, Deserialize)]
struct EmbeddingUsage {
    total_tokens: u32,
}

/// Response from Voyage AI embeddings API
#[derive(Debug, Deserialize)]
struct EmbeddingResponse {
    data: Vec<EmbeddingData>,
    usage: EmbeddingUsage,
}

/// API error response
#[derive(Debug, Deserialize)]
struct ApiErrorResponse {
    error: ApiErrorDetail,
}

#[derive(Debug, Deserialize)]
struct ApiErrorDetail {
    message: String,
    #[serde(rename = "type")]
    error_type: Option<String>,
}

/// Client for Voyage AI embeddings API
pub struct VoyageClient {
    client: reqwest::Client,
    api_key: String,
    model: String,
    model_type: VoyageModel,
    dimension: Option<u32>,
    timeout_ms: u64,
}

impl VoyageClient {
    /// Create a new VoyageClient with default settings (voyage-3.5, 1024 dimensions)
    pub fn new(api_key: String) -> Self {
        Self::new_with_model(api_key, VoyageModel::Voyage35)
    }

    /// Create a VoyageClient for code embeddings (voyage-code-3)
    ///
    /// Optimized for source code, code snippets, and programming content.
    /// Uses 1024-dimensional embeddings.
    pub fn new_for_code(api_key: String) -> Self {
        Self::new_with_model(api_key, VoyageModel::VoyageCode3)
    }

    /// Create a VoyageClient for text embeddings (voyage-3.5)
    ///
    /// Optimized for natural language, documentation, and summaries.
    /// Uses 1024-dimensional embeddings.
    pub fn new_for_text(api_key: String) -> Self {
        Self::new_with_model(api_key, VoyageModel::Voyage35)
    }

    /// Create a VoyageClient with a specific model
    pub fn new_with_model(api_key: String, model: VoyageModel) -> Self {
        let client = reqwest::Client::builder()
            .timeout(Duration::from_millis(DEFAULT_TIMEOUT_MS))
            .build()
            .expect("Failed to create HTTP client");

        Self {
            client,
            api_key,
            model: model.as_str().to_string(),
            model_type: model,
            dimension: Some(model.dimension()),
            timeout_ms: DEFAULT_TIMEOUT_MS,
        }
    }

    /// Get the model type
    pub fn model_type(&self) -> VoyageModel {
        self.model_type
    }

    /// Get the model name
    pub fn model_name(&self) -> &str {
        &self.model
    }

    /// Check if this client uses a code-specialized model
    pub fn is_code_model(&self) -> bool {
        self.model_type.is_code_model()
    }

    /// Set the model (builder pattern)
    pub fn with_model(&mut self, model: &str) -> &mut Self {
        self.model = model.to_string();
        self
    }

    /// Set the embedding dimension (builder pattern)
    pub fn with_dimension(&mut self, dim: u32) -> &mut Self {
        self.dimension = Some(dim);
        self
    }

    /// Set the timeout in milliseconds (builder pattern)
    pub fn with_timeout(&mut self, timeout_ms: u64) -> &mut Self {
        self.timeout_ms = timeout_ms;

        // Rebuild client with new timeout
        self.client = reqwest::Client::builder()
            .timeout(Duration::from_millis(timeout_ms))
            .build()
            .expect("Failed to create HTTP client");

        self
    }

    /// Embed a single text
    pub async fn embed_text(
        &self,
        text: &str,
        input_type: EmbeddingInputType,
    ) -> Result<Vec<f32>, VoyageError> {
        if text.is_empty() {
            return Err(VoyageError::InvalidInput("Text cannot be empty".to_string()));
        }

        let result = self.embed_batch(&[text.to_string()], input_type).await?;

        result.into_iter().next()
            .ok_or_else(|| VoyageError::InvalidInput("No embedding returned".to_string()))
    }

    /// Embed multiple texts in a batch with auto-chunking if > MAX_BATCH_SIZE
    pub async fn embed_batch(
        &self,
        texts: &[String],
        input_type: EmbeddingInputType,
    ) -> Result<Vec<Vec<f32>>, VoyageError> {
        if texts.is_empty() {
            return Err(VoyageError::InvalidInput("Texts cannot be empty".to_string()));
        }

        // If batch size exceeds limit, split into chunks
        if texts.len() > MAX_BATCH_SIZE {
            return self.embed_large_batch(texts, input_type).await;
        }

        // Single batch request
        let response = self.embed_batch_internal(texts, input_type.as_str()).await?;

        // Sort by index and extract embeddings
        let mut embeddings = response.data;
        embeddings.sort_by_key(|e| e.index);

        Ok(embeddings.into_iter().map(|e| e.embedding).collect())
    }

    /// Embed a large batch by splitting into chunks of MAX_BATCH_SIZE
    async fn embed_large_batch(
        &self,
        texts: &[String],
        input_type: EmbeddingInputType,
    ) -> Result<Vec<Vec<f32>>, VoyageError> {
        let mut all_embeddings = Vec::with_capacity(texts.len());

        for chunk in texts.chunks(MAX_BATCH_SIZE) {
            let chunk_embeddings = self.embed_batch_internal(chunk, input_type.as_str()).await?;

            // Sort by index and extract embeddings
            let mut embeddings = chunk_embeddings.data;
            embeddings.sort_by_key(|e| e.index);

            all_embeddings.extend(embeddings.into_iter().map(|e| e.embedding));
        }

        Ok(all_embeddings)
    }

    /// Internal batch embedding with retry logic
    async fn embed_batch_internal(
        &self,
        texts: &[String],
        input_type: &str,
    ) -> Result<EmbeddingResponse, VoyageError> {
        let request_body = EmbeddingRequest {
            model: self.model.clone(),
            input: texts.to_vec(),
            input_type: input_type.to_string(),
            output_dimension: self.dimension,
        };

        let mut retry_count = 0;
        let mut backoff_ms = 1000u64; // Start with 1 second

        loop {
            let response = self.client
                .post(VOYAGE_API_ENDPOINT)
                .header("Authorization", format!("Bearer {}", self.api_key))
                .header("Content-Type", "application/json")
                .json(&request_body)
                .send()
                .await?;

            let status = response.status();

            if status.is_success() {
                let embedding_response = response.json::<EmbeddingResponse>().await?;
                return Ok(embedding_response);
            }

            // Handle rate limiting
            if status.as_u16() == 429 {
                if retry_count >= MAX_RETRIES {
                    return Err(VoyageError::RateLimited {
                        retry_after_ms: backoff_ms,
                    });
                }

                // Exponential backoff
                tokio::time::sleep(Duration::from_millis(backoff_ms)).await;
                backoff_ms *= 2;
                retry_count += 1;
                continue;
            }

            // Handle other API errors
            let error_text = response.text().await.unwrap_or_else(|_| "Unknown error".to_string());

            // Try to parse as structured error
            if let Ok(api_error) = serde_json::from_str::<ApiErrorResponse>(&error_text) {
                return Err(VoyageError::Api {
                    status_code: status.as_u16(),
                    message: api_error.error.message,
                });
            }

            // Fallback to raw error text
            return Err(VoyageError::Api {
                status_code: status.as_u16(),
                message: error_text,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // =========================================================================
    // VoyageModel Tests
    // =========================================================================

    #[test]
    fn test_voyage_model_as_str() {
        assert_eq!(VoyageModel::Voyage35.as_str(), "voyage-3.5");
        assert_eq!(VoyageModel::VoyageCode3.as_str(), "voyage-code-3");
    }

    #[test]
    fn test_voyage_model_dimension() {
        assert_eq!(VoyageModel::Voyage35.dimension(), 1024);
        assert_eq!(VoyageModel::VoyageCode3.dimension(), 1024);
    }

    #[test]
    fn test_voyage_model_is_code_model() {
        assert!(!VoyageModel::Voyage35.is_code_model());
        assert!(VoyageModel::VoyageCode3.is_code_model());
    }

    #[test]
    fn test_voyage_model_default() {
        assert_eq!(VoyageModel::default(), VoyageModel::Voyage35);
    }

    // =========================================================================
    // EmbeddingInputType Tests
    // =========================================================================

    #[test]
    fn test_embedding_input_type_as_str() {
        assert_eq!(EmbeddingInputType::Document.as_str(), "document");
        assert_eq!(EmbeddingInputType::Query.as_str(), "query");
    }

    // =========================================================================
    // VoyageClient Creation Tests
    // =========================================================================

    #[test]
    fn test_voyage_client_creation() {
        let client = VoyageClient::new("test_api_key".to_string());
        assert_eq!(client.model, "voyage-3.5");
        assert_eq!(client.model_type, VoyageModel::Voyage35);
        assert_eq!(client.dimension, Some(DEFAULT_DIMENSION));
        assert_eq!(client.timeout_ms, DEFAULT_TIMEOUT_MS);
    }

    #[test]
    fn test_voyage_client_for_code() {
        let client = VoyageClient::new_for_code("test_api_key".to_string());
        assert_eq!(client.model, "voyage-code-3");
        assert_eq!(client.model_type, VoyageModel::VoyageCode3);
        assert_eq!(client.dimension, Some(1024));
        assert!(client.is_code_model());
    }

    #[test]
    fn test_voyage_client_for_text() {
        let client = VoyageClient::new_for_text("test_api_key".to_string());
        assert_eq!(client.model, "voyage-3.5");
        assert_eq!(client.model_type, VoyageModel::Voyage35);
        assert_eq!(client.dimension, Some(1024));
        assert!(!client.is_code_model());
    }

    #[test]
    fn test_voyage_client_with_model() {
        let client = VoyageClient::new_with_model(
            "test_api_key".to_string(),
            VoyageModel::VoyageCode3,
        );
        assert_eq!(client.model, "voyage-code-3");
        assert_eq!(client.model_type(), VoyageModel::VoyageCode3);
        assert_eq!(client.model_name(), "voyage-code-3");
    }

    #[test]
    fn test_voyage_client_builder() {
        let mut client = VoyageClient::new("test_api_key".to_string());
        client
            .with_model("voyage-3")
            .with_dimension(512)
            .with_timeout(60000);

        assert_eq!(client.model, "voyage-3");
        assert_eq!(client.dimension, Some(512));
        assert_eq!(client.timeout_ms, 60000);
    }

    // =========================================================================
    // Embedding Tests
    // =========================================================================

    #[tokio::test]
    async fn test_embed_text_empty_fails() {
        let client = VoyageClient::new("test_api_key".to_string());
        let result = client.embed_text("", EmbeddingInputType::Document).await;
        assert!(result.is_err());

        if let Err(VoyageError::InvalidInput(msg)) = result {
            assert_eq!(msg, "Text cannot be empty");
        } else {
            panic!("Expected InvalidInput error");
        }
    }

    #[tokio::test]
    async fn test_embed_batch_empty_fails() {
        let client = VoyageClient::new("test_api_key".to_string());
        let result = client.embed_batch(&[], EmbeddingInputType::Document).await;
        assert!(result.is_err());

        if let Err(VoyageError::InvalidInput(msg)) = result {
            assert_eq!(msg, "Texts cannot be empty");
        } else {
            panic!("Expected InvalidInput error");
        }
    }

    #[tokio::test]
    async fn test_embed_text_empty_fails_for_code_client() {
        let client = VoyageClient::new_for_code("test_api_key".to_string());
        let result = client.embed_text("", EmbeddingInputType::Document).await;
        assert!(result.is_err());

        if let Err(VoyageError::InvalidInput(msg)) = result {
            assert_eq!(msg, "Text cannot be empty");
        } else {
            panic!("Expected InvalidInput error");
        }
    }

    // =========================================================================
    // Constants Tests
    // =========================================================================

    #[test]
    fn test_constants() {
        assert_eq!(MAX_BATCH_SIZE, 128);
        assert_eq!(MAX_RETRIES, 3);
        assert_eq!(DEFAULT_DIMENSION, 1024);
        assert_eq!(DEFAULT_TIMEOUT_MS, 30000);
        assert_eq!(VOYAGE_CODE_3_MODEL, "voyage-code-3");
        assert_eq!(VOYAGE_35_MODEL, "voyage-3.5");
    }
}
