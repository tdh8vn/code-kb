//! LLM Provider trait (P5-001)
//!
//! Defines the interface for different LLM backends (Gemini, OpenAI, Ollama).
//!
//! Note: `generate_json` is a free function, not a trait method, because
//! generic methods make traits not object-safe (can't use `dyn LLMProvider`).

use async_trait::async_trait;
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use std::sync::Arc;
use std::time::Duration;

use crate::error::AppError;

/// Configuration for LLM requests
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LLMConfig {
    /// Model name (e.g., "gemini-2.0-flash", "gpt-4")
    pub model: String,
    /// Maximum tokens in response
    pub max_tokens: Option<u32>,
    /// Temperature (0.0 - 2.0)
    pub temperature: Option<f32>,
    /// Top-p sampling
    pub top_p: Option<f32>,
    /// Request timeout
    #[serde(skip)]
    pub timeout: Option<Duration>,
}

impl Default for LLMConfig {
    fn default() -> Self {
        LLMConfig {
            model: "gemini-2.0-flash".to_string(),
            max_tokens: Some(4096),
            temperature: Some(0.1), // Low temperature for consistent outputs
            top_p: Some(0.95),
            timeout: Some(Duration::from_secs(60)),
        }
    }
}

/// A single message in a conversation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    /// Role: "system", "user", or "assistant"
    pub role: String,
    /// Message content
    pub content: String,
}

impl ChatMessage {
    pub fn system(content: impl Into<String>) -> Self {
        ChatMessage {
            role: "system".to_string(),
            content: content.into(),
        }
    }

    pub fn user(content: impl Into<String>) -> Self {
        ChatMessage {
            role: "user".to_string(),
            content: content.into(),
        }
    }

    pub fn assistant(content: impl Into<String>) -> Self {
        ChatMessage {
            role: "assistant".to_string(),
            content: content.into(),
        }
    }
}

/// Response from LLM
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LLMResponse {
    /// Generated text content
    pub content: String,
    /// Token usage statistics
    pub usage: Option<TokenUsage>,
    /// Model used
    pub model: String,
    /// Finish reason
    pub finish_reason: Option<String>,
}

/// Token usage statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenUsage {
    /// Tokens in prompt
    pub prompt_tokens: u32,
    /// Tokens in response
    pub completion_tokens: u32,
    /// Total tokens
    pub total_tokens: u32,
}

/// Trait for LLM providers
#[async_trait]
pub trait LLMProvider: Send + Sync {
    /// Get provider name (e.g., "gemini", "openai")
    fn name(&self) -> &str;

    /// Generate a response from a list of messages
    async fn chat(
        &self,
        messages: Vec<ChatMessage>,
        config: Option<LLMConfig>,
    ) -> Result<LLMResponse, AppError>;

    /// Generate a response from a single prompt (convenience method)
    async fn generate(
        &self,
        prompt: &str,
        system_prompt: Option<&str>,
        config: Option<LLMConfig>,
    ) -> Result<LLMResponse, AppError> {
        let mut messages = Vec::new();

        if let Some(sys) = system_prompt {
            messages.push(ChatMessage::system(sys));
        }

        messages.push(ChatMessage::user(prompt));

        self.chat(messages, config).await
    }
}

// ============================================================================
// Free functions for object-safe usage with `dyn LLMProvider`
// ============================================================================

/// Generate JSON response from LLM (free function for object-safety)
///
/// This is a free function instead of a trait method because generic methods
/// make traits not object-safe (can't use `dyn LLMProvider`).
pub async fn generate_json<T: DeserializeOwned>(
    provider: &dyn LLMProvider,
    prompt: &str,
    system_prompt: Option<&str>,
    config: Option<LLMConfig>,
) -> Result<T, AppError> {
    let response = provider.generate(prompt, system_prompt, config).await?;

    // Try to parse as JSON
    let content = response.content.trim();

    // Handle markdown code blocks
    let json_str = if content.starts_with("```json") {
        content
            .strip_prefix("```json")
            .and_then(|s| s.strip_suffix("```"))
            .unwrap_or(content)
            .trim()
    } else if content.starts_with("```") {
        content
            .strip_prefix("```")
            .and_then(|s| s.strip_suffix("```"))
            .unwrap_or(content)
            .trim()
    } else {
        content
    };

    serde_json::from_str(json_str).map_err(|e| {
        AppError::InternalError(format!(
            "Failed to parse LLM response as JSON: {}. Response: {}",
            e,
            json_str.chars().take(500).collect::<String>()
        ))
    })
}

/// Generate JSON response using Arc<dyn LLMProvider>
pub async fn generate_json_arc<T: DeserializeOwned>(
    provider: Arc<dyn LLMProvider>,
    prompt: &str,
    system_prompt: Option<&str>,
    config: Option<LLMConfig>,
) -> Result<T, AppError> {
    generate_json(provider.as_ref(), prompt, system_prompt, config).await
}

/// Rate limiting configuration
#[derive(Debug, Clone)]
pub struct RateLimitConfig {
    /// Maximum requests per minute
    pub requests_per_minute: u32,
    /// Maximum tokens per minute
    pub tokens_per_minute: u32,
    /// Retry delay on rate limit
    pub retry_delay: Duration,
    /// Maximum retries
    pub max_retries: u32,
}

impl Default for RateLimitConfig {
    fn default() -> Self {
        RateLimitConfig {
            requests_per_minute: 60,
            tokens_per_minute: 100_000,
            retry_delay: Duration::from_secs(5),
            max_retries: 3,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_chat_message_constructors() {
        let sys = ChatMessage::system("You are a helpful assistant.");
        assert_eq!(sys.role, "system");

        let user = ChatMessage::user("Hello!");
        assert_eq!(user.role, "user");

        let assistant = ChatMessage::assistant("Hi there!");
        assert_eq!(assistant.role, "assistant");
    }

    #[test]
    fn test_llm_config_default() {
        let config = LLMConfig::default();
        assert_eq!(config.model, "gemini-2.0-flash");
        assert_eq!(config.temperature, Some(0.1));
    }
}
