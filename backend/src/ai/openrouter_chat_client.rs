//! OpenRouter Chat Client with Tool-Calling Support (P5-002)
//!
//! Implementation of LLMProvider for OpenRouter API with function/tool calling.
//! OpenRouter uses OpenAI-compatible format.
//!
//! Supports:
//! - Regular chat completion
//! - Tool/function calling for feature discovery
//! - Multi-turn conversations with tool results

use async_trait::async_trait;
use log::{debug, warn, info};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::time::Duration;
use tokio::time::sleep;

use crate::config::OpenRouterConfig;
use crate::error::AppError;
use super::{
    ChatMessage, ChatMessageWithTools, LLMConfig, LLMProvider, LLMResponse, LLMResponseWithTools,
    TokenUsage, ToolCall, ToolDefinition,
};

/// Maximum number of retries for transient errors
const MAX_RETRIES: u32 = 5;
/// Base delay for exponential backoff (in milliseconds)
const BASE_DELAY_MS: u64 = 1000;
/// Maximum delay between retries (in milliseconds)
const MAX_DELAY_MS: u64 = 30000;

/// OpenRouter chat client with tool-calling support
pub struct OpenRouterChatClient {
    client: Client,
    api_key: String,
    base_url: String,
    default_model: String,
    site_url: Option<String>,
    app_name: Option<String>,
}

impl OpenRouterChatClient {
    /// Create a new OpenRouter client from config
    pub fn new(config: &OpenRouterConfig) -> Self {
        let client = Client::builder()
            .timeout(Duration::from_secs(120))
            .build()
            .expect("Failed to create HTTP client");

        OpenRouterChatClient {
            client,
            api_key: config.api_key.clone(),
            base_url: config.base_url.clone(),
            default_model: config.default_model.clone(),
            site_url: config.site_url.clone(),
            app_name: config.app_name.clone(),
        }
    }

    /// Create with API key and default model
    pub fn with_api_key(api_key: String, default_model: String) -> Self {
        let client = Client::builder()
            .timeout(Duration::from_secs(120))
            .build()
            .expect("Failed to create HTTP client");

        OpenRouterChatClient {
            client,
            api_key,
            base_url: "https://openrouter.ai/api/v1".to_string(),
            default_model,
            site_url: None,
            app_name: None,
        }
    }

    /// Build chat completion URL
    fn build_url(&self) -> String {
        format!("{}/chat/completions", self.base_url)
    }

    /// Convert ChatMessage to OpenAI format
    fn convert_message(msg: &ChatMessage) -> OpenAIMessage {
        OpenAIMessage {
            role: msg.role.clone(),
            content: Some(msg.content.clone()),
            tool_calls: None,
            tool_call_id: None,
            name: None,
        }
    }

    /// Convert ChatMessageWithTools to OpenAI format
    fn convert_message_with_tools(msg: &ChatMessageWithTools) -> OpenAIMessage {
        let tool_calls = msg.tool_calls.as_ref().map(|calls| {
            calls.iter().map(|tc| OpenAIToolCall {
                id: tc.id.clone(),
                r#type: "function".to_string(),
                function: OpenAIFunctionCall {
                    name: tc.name.clone(),
                    arguments: serde_json::to_string(&tc.arguments).unwrap_or_default(),
                },
            }).collect()
        });

        OpenAIMessage {
            role: msg.role.clone(),
            content: msg.content.clone(),
            tool_calls,
            tool_call_id: msg.tool_call_id.clone(),
            name: msg.name.clone(),
        }
    }

    /// Convert ToolDefinition to OpenAI format
    fn convert_tool(tool: &ToolDefinition) -> OpenAITool {
        OpenAITool {
            r#type: "function".to_string(),
            function: OpenAIFunctionDef {
                name: tool.name.clone(),
                description: tool.description.clone(),
                parameters: tool.parameters.clone(),
            },
        }
    }

    /// Parse tool calls from OpenAI response
    fn parse_tool_calls(response_tool_calls: Option<Vec<OpenAIToolCall>>) -> Vec<ToolCall> {
        response_tool_calls
            .unwrap_or_default()
            .into_iter()
            .map(|tc| {
                let arguments = serde_json::from_str(&tc.function.arguments)
                    .unwrap_or_else(|_| serde_json::json!({}));
                ToolCall::new(tc.id, tc.function.name, arguments)
            })
            .collect()
    }

    /// Check if an error is retryable (transient errors)
    fn is_retryable_error(status: reqwest::StatusCode, body: &str) -> bool {
        // Retry on rate limits, server errors, and certain transient errors
        if status == reqwest::StatusCode::TOO_MANY_REQUESTS {
            return true;
        }
        if status.is_server_error() {
            return true;
        }
        // Check for specific error messages that are retryable
        if body.contains("rate_limit") || body.contains("overloaded") || body.contains("timeout") {
            return true;
        }
        false
    }

    /// Calculate delay for exponential backoff
    fn calculate_backoff_delay(attempt: u32) -> Duration {
        let delay_ms = BASE_DELAY_MS * 2u64.pow(attempt);
        let delay_ms = delay_ms.min(MAX_DELAY_MS);
        // Add some jitter (0-500ms)
        let jitter = rand::random::<u64>() % 500;
        Duration::from_millis(delay_ms + jitter)
    }
}

/// Helper to add random jitter
mod rand {
    use std::time::{SystemTime, UNIX_EPOCH};

    pub fn random<T: From<u64>>() -> T {
        let seed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos() as u64;
        T::from(seed % 1000)
    }
}

#[async_trait]
impl LLMProvider for OpenRouterChatClient {
    fn name(&self) -> &str {
        "openrouter"
    }

    fn supports_tools(&self) -> bool {
        true
    }

    async fn chat(
        &self,
        messages: Vec<ChatMessage>,
        config: Option<LLMConfig>,
    ) -> Result<LLMResponse, AppError> {
        let config = config.unwrap_or_default();
        let model = if config.model.is_empty() {
            &self.default_model
        } else {
            &config.model
        };

        let url = self.build_url();
        let openai_messages: Vec<OpenAIMessage> = messages.iter().map(Self::convert_message).collect();

        let request = OpenAIChatRequest {
            model: model.to_string(),
            messages: openai_messages,
            temperature: config.temperature,
            top_p: config.top_p,
            max_tokens: config.max_tokens,
            tools: None,
            tool_choice: None,
        };

        debug!("OpenRouter chat request to model: {}", model);

        // Retry loop with exponential backoff
        let mut last_error: Option<AppError> = None;
        for attempt in 0..=MAX_RETRIES {
            if attempt > 0 {
                let delay = Self::calculate_backoff_delay(attempt - 1);
                info!("Retrying OpenRouter request (attempt {}/{}) after {:?}", attempt + 1, MAX_RETRIES + 1, delay);
                sleep(delay).await;
            }

            let mut req_builder = self.client.post(&url)
                .header("Authorization", format!("Bearer {}", self.api_key))
                .header("Content-Type", "application/json");

            if let Some(site_url) = &self.site_url {
                req_builder = req_builder.header("HTTP-Referer", site_url);
            }
            if let Some(app_name) = &self.app_name {
                req_builder = req_builder.header("X-Title", app_name);
            }

            let response = match req_builder.json(&request).send().await {
                Ok(resp) => resp,
                Err(e) => {
                    let err_msg = format!("OpenRouter API request failed: {}", e);
                    warn!("{} (attempt {}/{})", err_msg, attempt + 1, MAX_RETRIES + 1);
                    last_error = Some(AppError::InternalError(err_msg));
                    continue; // Retry on network errors
                }
            };

            let status = response.status();
            let body = response.text().await.unwrap_or_default();

            if !status.is_success() {
                warn!("OpenRouter API error ({}): {} (attempt {}/{})", status, body, attempt + 1, MAX_RETRIES + 1);

                // Check if error is retryable
                if Self::is_retryable_error(status, &body) && attempt < MAX_RETRIES {
                    last_error = Some(AppError::InternalError(format!(
                        "OpenRouter API error ({}): {}", status, body
                    )));
                    continue; // Retry
                }

                return Err(AppError::InternalError(format!(
                    "OpenRouter API error ({}): {}", status, body
                )));
            }

            let openai_response: OpenAIChatResponse = match serde_json::from_str(&body) {
                Ok(resp) => resp,
                Err(e) => {
                    warn!("Failed to parse OpenRouter response: {}. Body: {}", e, &body[..body.len().min(1000)]);
                    return Err(AppError::InternalError(format!(
                        "Failed to parse OpenRouter response: {}. Body snippet: {}", e, &body[..body.len().min(500)]
                    )));
                }
            };

            // Check for error in response (OpenRouter sometimes returns errors with HTTP 200)
            if let Some(error) = &openai_response.error {
                warn!("OpenRouter returned error: {} (type: {:?}, code: {:?}) (attempt {}/{})",
                    error.message, error.error_type, error.code, attempt + 1, MAX_RETRIES + 1);

                // Check if this error is retryable
                let is_retryable = error.error_type.as_deref() == Some("rate_limit_error")
                    || error.message.contains("rate_limit")
                    || error.message.contains("overloaded");

                if is_retryable && attempt < MAX_RETRIES {
                    last_error = Some(AppError::InternalError(format!(
                        "OpenRouter error: {}", error.message
                    )));
                    continue; // Retry
                }

                return Err(AppError::InternalError(format!(
                    "OpenRouter error: {}", error.message
                )));
            }

            let choice = openai_response.choices.first().ok_or_else(|| {
                warn!("OpenRouter returned no choices. Body: {}", &body[..body.len().min(500)]);
                AppError::InternalError("No response from OpenRouter".to_string())
            })?;

            let content = choice.message.content.clone().unwrap_or_default();

            let usage = openai_response.usage.map(|u| TokenUsage {
                prompt_tokens: u.prompt_tokens,
                completion_tokens: u.completion_tokens,
                total_tokens: u.total_tokens,
            });

            // Success - return the response
            return Ok(LLMResponse {
                content,
                usage,
                model: openai_response.model.unwrap_or_else(|| model.to_string()),
                finish_reason: choice.finish_reason.clone(),
            });
        }

        // All retries exhausted - return the last error
        Err(last_error.unwrap_or_else(|| AppError::InternalError("OpenRouter request failed after all retries".to_string())))
    }

    async fn chat_with_tools(
        &self,
        messages: Vec<ChatMessageWithTools>,
        tools: Vec<ToolDefinition>,
        config: Option<LLMConfig>,
    ) -> Result<LLMResponseWithTools, AppError> {
        let config = config.unwrap_or_default();
        let model = if config.model.is_empty() {
            &self.default_model
        } else {
            &config.model
        };

        let url = self.build_url();
        let openai_messages: Vec<OpenAIMessage> = messages.iter()
            .map(Self::convert_message_with_tools)
            .collect();

        let openai_tools: Vec<OpenAITool> = tools.iter()
            .map(Self::convert_tool)
            .collect();

        // Use "auto" for tool choice - let LLM decide when to use tools
        let tool_choice = if openai_tools.is_empty() {
            None
        } else {
            Some(serde_json::json!("auto"))
        };

        let request = OpenAIChatRequest {
            model: model.to_string(),
            messages: openai_messages,
            temperature: config.temperature,
            top_p: config.top_p,
            max_tokens: config.max_tokens,
            tools: if openai_tools.is_empty() { None } else { Some(openai_tools) },
            tool_choice,
        };

        debug!("OpenRouter chat_with_tools request to model: {} with {} tools", model, tools.len());

        // Retry loop with exponential backoff
        let mut last_error: Option<AppError> = None;
        for attempt in 0..=MAX_RETRIES {
            if attempt > 0 {
                let delay = Self::calculate_backoff_delay(attempt - 1);
                info!("Retrying OpenRouter request with tools (attempt {}/{}) after {:?}", attempt + 1, MAX_RETRIES + 1, delay);
                sleep(delay).await;
            }

            let mut req_builder = self.client.post(&url)
                .header("Authorization", format!("Bearer {}", self.api_key))
                .header("Content-Type", "application/json");

            if let Some(site_url) = &self.site_url {
                req_builder = req_builder.header("HTTP-Referer", site_url);
            }
            if let Some(app_name) = &self.app_name {
                req_builder = req_builder.header("X-Title", app_name);
            }

            let response = match req_builder.json(&request).send().await {
                Ok(resp) => resp,
                Err(e) => {
                    let err_msg = format!("OpenRouter API request failed: {}", e);
                    warn!("{} (attempt {}/{})", err_msg, attempt + 1, MAX_RETRIES + 1);
                    last_error = Some(AppError::InternalError(err_msg));
                    continue; // Retry on network errors
                }
            };

            let status = response.status();
            let body = response.text().await.unwrap_or_default();

            if !status.is_success() {
                warn!("OpenRouter API error ({}): {} (attempt {}/{})", status, body, attempt + 1, MAX_RETRIES + 1);

                // Check if error is retryable
                if Self::is_retryable_error(status, &body) && attempt < MAX_RETRIES {
                    last_error = Some(AppError::InternalError(format!(
                        "OpenRouter API error ({}): {}", status, body
                    )));
                    continue; // Retry
                }

                return Err(AppError::InternalError(format!(
                    "OpenRouter API error ({}): {}", status, body
                )));
            }

            let openai_response: OpenAIChatResponse = match serde_json::from_str(&body) {
                Ok(resp) => resp,
                Err(e) => {
                    warn!("Failed to parse OpenRouter response (tools): {}. Body: {}", e, &body[..body.len().min(1000)]);
                    return Err(AppError::InternalError(format!(
                        "Failed to parse OpenRouter response: {}. Body snippet: {}", e, &body[..body.len().min(500)]
                    )));
                }
            };

            // Check for error in response (OpenRouter sometimes returns errors with HTTP 200)
            if let Some(error) = &openai_response.error {
                warn!("OpenRouter returned error (tools): {} (type: {:?}, code: {:?}) (attempt {}/{})",
                    error.message, error.error_type, error.code, attempt + 1, MAX_RETRIES + 1);

                // Check if this error is retryable
                let is_retryable = error.error_type.as_deref() == Some("rate_limit_error")
                    || error.message.contains("rate_limit")
                    || error.message.contains("overloaded");

                if is_retryable && attempt < MAX_RETRIES {
                    last_error = Some(AppError::InternalError(format!(
                        "OpenRouter error: {}", error.message
                    )));
                    continue; // Retry
                }

                return Err(AppError::InternalError(format!(
                    "OpenRouter error: {}", error.message
                )));
            }

            let choice = openai_response.choices.first().ok_or_else(|| {
                warn!("OpenRouter returned no choices (tools). Body: {}", &body[..body.len().min(500)]);
                AppError::InternalError("No response from OpenRouter".to_string())
            })?;

            let content = choice.message.content.clone().unwrap_or_default();
            let tool_calls = Self::parse_tool_calls(choice.message.tool_calls.clone());

            let usage = openai_response.usage.map(|u| TokenUsage {
                prompt_tokens: u.prompt_tokens,
                completion_tokens: u.completion_tokens,
                total_tokens: u.total_tokens,
            });

            debug!(
                "OpenRouter response: {} tool calls, finish_reason: {:?}",
                tool_calls.len(),
                choice.finish_reason
            );

            // Success - return the response
            return Ok(LLMResponseWithTools {
                content,
                tool_calls,
                usage,
                model: openai_response.model.unwrap_or_else(|| model.to_string()),
                finish_reason: choice.finish_reason.clone(),
            });
        }

        // All retries exhausted - return the last error
        Err(last_error.unwrap_or_else(|| AppError::InternalError("OpenRouter request failed after all retries".to_string())))
    }
}

// ============================================================================
// OpenAI-compatible request/response structures
// ============================================================================

#[derive(Debug, Serialize)]
struct OpenAIChatRequest {
    model: String,
    messages: Vec<OpenAIMessage>,
    #[serde(skip_serializing_if = "Option::is_none")]
    temperature: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    top_p: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    max_tokens: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    tools: Option<Vec<OpenAITool>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    tool_choice: Option<serde_json::Value>,
}

#[derive(Debug, Serialize, Deserialize)]
struct OpenAIMessage {
    role: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    content: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    tool_calls: Option<Vec<OpenAIToolCall>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    tool_call_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    name: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
struct OpenAIToolCall {
    id: String,
    r#type: String,
    function: OpenAIFunctionCall,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
struct OpenAIFunctionCall {
    name: String,
    arguments: String,
}

#[derive(Debug, Serialize)]
struct OpenAITool {
    r#type: String,
    function: OpenAIFunctionDef,
}

#[derive(Debug, Serialize)]
struct OpenAIFunctionDef {
    name: String,
    description: String,
    parameters: serde_json::Value,
}

#[derive(Debug, Deserialize)]
struct OpenAIChatResponse {
    /// Choices - may be empty or missing in error cases
    #[serde(default)]
    choices: Vec<OpenAIChoice>,
    model: Option<String>,
    usage: Option<OpenAIUsage>,
    /// Error field - OpenRouter may return errors with HTTP 200
    error: Option<OpenAIError>,
}

#[derive(Debug, Deserialize)]
struct OpenAIError {
    message: String,
    #[serde(rename = "type")]
    error_type: Option<String>,
    code: Option<String>,
}

#[derive(Debug, Deserialize)]
struct OpenAIChoice {
    message: OpenAIMessage,
    finish_reason: Option<String>,
}

#[derive(Debug, Deserialize)]
struct OpenAIUsage {
    prompt_tokens: u32,
    completion_tokens: u32,
    total_tokens: u32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_convert_message() {
        let msg = ChatMessage::user("Hello");
        let openai_msg = OpenRouterChatClient::convert_message(&msg);
        assert_eq!(openai_msg.role, "user");
        assert_eq!(openai_msg.content, Some("Hello".to_string()));
    }

    #[test]
    fn test_convert_tool() {
        let tool = ToolDefinition::new(
            "search_features",
            "Search for features by keywords",
            serde_json::json!({
                "type": "object",
                "properties": {
                    "query": { "type": "string" }
                },
                "required": ["query"]
            }),
        );

        let openai_tool = OpenRouterChatClient::convert_tool(&tool);
        assert_eq!(openai_tool.r#type, "function");
        assert_eq!(openai_tool.function.name, "search_features");
    }

    #[test]
    fn test_parse_tool_calls() {
        let openai_calls = vec![OpenAIToolCall {
            id: "call_123".to_string(),
            r#type: "function".to_string(),
            function: OpenAIFunctionCall {
                name: "search_features".to_string(),
                arguments: r#"{"query": "authentication"}"#.to_string(),
            },
        }];

        let tool_calls = OpenRouterChatClient::parse_tool_calls(Some(openai_calls));
        assert_eq!(tool_calls.len(), 1);
        assert_eq!(tool_calls[0].id, "call_123");
        assert_eq!(tool_calls[0].name, "search_features");
        assert_eq!(tool_calls[0].arguments["query"], "authentication");
    }
}
