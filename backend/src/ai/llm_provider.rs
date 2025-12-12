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
            // Empty string means use provider's default model
            // This allows each provider (OpenRouter, Gemini, etc.) to use its own configured default
            model: String::new(),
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

// ============================================================================
// Tool-Calling Types (for feature discovery during enrichment)
// ============================================================================

/// Definition of a tool that the LLM can call
///
/// Follows OpenAI's function calling format for compatibility with most providers.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolDefinition {
    /// Tool name (e.g., "search_features")
    pub name: String,
    /// Human-readable description of what the tool does
    pub description: String,
    /// JSON Schema for the tool's parameters
    pub parameters: serde_json::Value,
}

impl ToolDefinition {
    /// Create a new tool definition
    pub fn new(
        name: impl Into<String>,
        description: impl Into<String>,
        parameters: serde_json::Value,
    ) -> Self {
        Self {
            name: name.into(),
            description: description.into(),
            parameters,
        }
    }
}

/// A tool call requested by the LLM
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolCall {
    /// Unique ID for this tool call (used to match with results)
    pub id: String,
    /// Name of the tool to call
    pub name: String,
    /// Arguments as JSON (parsed from LLM response)
    pub arguments: serde_json::Value,
}

impl ToolCall {
    /// Create a new tool call
    pub fn new(id: impl Into<String>, name: impl Into<String>, arguments: serde_json::Value) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            arguments,
        }
    }

    /// Parse arguments into a specific type
    pub fn parse_arguments<T: serde::de::DeserializeOwned>(&self) -> Result<T, serde_json::Error> {
        serde_json::from_value(self.arguments.clone())
    }
}

/// Result of executing a tool
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolResult {
    /// ID of the tool call this result corresponds to
    pub tool_call_id: String,
    /// Result content (typically JSON or text)
    pub content: String,
    /// Whether the tool execution was successful
    #[serde(default = "default_true")]
    pub success: bool,
}

fn default_true() -> bool {
    true
}

impl ToolResult {
    /// Create a successful tool result
    pub fn success(tool_call_id: impl Into<String>, content: impl Into<String>) -> Self {
        Self {
            tool_call_id: tool_call_id.into(),
            content: content.into(),
            success: true,
        }
    }

    /// Create a failed tool result
    pub fn error(tool_call_id: impl Into<String>, error: impl Into<String>) -> Self {
        Self {
            tool_call_id: tool_call_id.into(),
            content: error.into(),
            success: false,
        }
    }
}

/// Response from LLM that may include tool calls
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LLMResponseWithTools {
    /// Text content (may be empty if only tool calls)
    pub content: String,
    /// Tool calls requested by the LLM
    pub tool_calls: Vec<ToolCall>,
    /// Token usage statistics
    pub usage: Option<TokenUsage>,
    /// Model used
    pub model: String,
    /// Finish reason ("stop", "tool_calls", etc.)
    pub finish_reason: Option<String>,
}

impl LLMResponseWithTools {
    /// Check if the response has any tool calls
    pub fn has_tool_calls(&self) -> bool {
        !self.tool_calls.is_empty()
    }

    /// Convert to regular LLMResponse (ignoring tool calls)
    pub fn into_response(self) -> LLMResponse {
        LLMResponse {
            content: self.content,
            usage: self.usage,
            model: self.model,
            finish_reason: self.finish_reason,
        }
    }
}

/// Message with tool call content (for multi-turn tool conversations)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessageWithTools {
    /// Role: "system", "user", "assistant", or "tool"
    pub role: String,
    /// Text content (may be None for tool calls/results)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
    /// Tool calls (for assistant messages)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_calls: Option<Vec<ToolCall>>,
    /// Tool call ID (for tool result messages)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_call_id: Option<String>,
    /// Tool name (for tool result messages)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

impl ChatMessageWithTools {
    /// Create a system message
    pub fn system(content: impl Into<String>) -> Self {
        Self {
            role: "system".to_string(),
            content: Some(content.into()),
            tool_calls: None,
            tool_call_id: None,
            name: None,
        }
    }

    /// Create a user message
    pub fn user(content: impl Into<String>) -> Self {
        Self {
            role: "user".to_string(),
            content: Some(content.into()),
            tool_calls: None,
            tool_call_id: None,
            name: None,
        }
    }

    /// Create an assistant message with tool calls
    pub fn assistant_with_tools(content: Option<String>, tool_calls: Vec<ToolCall>) -> Self {
        Self {
            role: "assistant".to_string(),
            content,
            tool_calls: Some(tool_calls),
            tool_call_id: None,
            name: None,
        }
    }

    /// Create a tool result message
    pub fn tool_result(result: &ToolResult, tool_name: &str) -> Self {
        Self {
            role: "tool".to_string(),
            content: Some(result.content.clone()),
            tool_calls: None,
            tool_call_id: Some(result.tool_call_id.clone()),
            name: Some(tool_name.to_string()),
        }
    }

    /// Convert from regular ChatMessage
    pub fn from_chat_message(msg: ChatMessage) -> Self {
        Self {
            role: msg.role,
            content: Some(msg.content),
            tool_calls: None,
            tool_call_id: None,
            name: None,
        }
    }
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

    /// Check if this provider supports tool/function calling
    ///
    /// Returns false by default. Providers that support tools should override this.
    fn supports_tools(&self) -> bool {
        false
    }

    /// Generate a response with tool-calling support
    ///
    /// This method allows the LLM to call tools/functions during generation.
    /// The conversation can be multi-turn: after tool calls, add tool results
    /// to messages and call again until the LLM returns a final response.
    ///
    /// # Arguments
    ///
    /// * `messages` - Conversation history including tool calls and results
    /// * `tools` - Available tool definitions the LLM can call
    /// * `config` - Optional LLM configuration
    ///
    /// # Returns
    ///
    /// Response with optional tool calls. If `tool_calls` is non-empty,
    /// execute the tools, add results to messages, and call again.
    ///
    /// # Default Implementation
    ///
    /// Returns an error indicating tools are not supported. Providers that
    /// support tool-calling should override this method.
    async fn chat_with_tools(
        &self,
        _messages: Vec<ChatMessageWithTools>,
        _tools: Vec<ToolDefinition>,
        _config: Option<LLMConfig>,
    ) -> Result<LLMResponseWithTools, AppError> {
        Err(AppError::InternalError(format!(
            "Provider '{}' does not support tool calling",
            self.name()
        )))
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
        // Model is empty by default, provider will use its own default
        assert!(config.model.is_empty());
        assert_eq!(config.temperature, Some(0.1));
    }
}
