//! Gemini API client (P5-002)
//!
//! Implementation of LLMProvider for Google Gemini API.

use async_trait::async_trait;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::time::Duration;

use crate::error::AppError;
use super::{ChatMessage, LLMConfig, LLMProvider, LLMResponse, TokenUsage};

/// Gemini API client
pub struct GeminiClient {
    client: Client,
    api_key: String,
    base_url: String,
    default_model: String,
}

impl GeminiClient {
    /// Create a new Gemini client
    pub fn new(api_key: String) -> Self {
        Self::with_config(api_key, "gemini-2.0-flash".to_string())
    }

    /// Create with custom model
    pub fn with_config(api_key: String, default_model: String) -> Self {
        let client = Client::builder()
            .timeout(Duration::from_secs(120))
            .build()
            .expect("Failed to create HTTP client");

        GeminiClient {
            client,
            api_key,
            base_url: "https://generativelanguage.googleapis.com/v1beta".to_string(),
            default_model,
        }
    }

    /// Build the API URL
    fn build_url(&self, model: &str) -> String {
        format!(
            "{}/models/{}:generateContent?key={}",
            self.base_url, model, self.api_key
        )
    }

    /// Convert chat messages to Gemini format
    fn convert_messages(&self, messages: Vec<ChatMessage>) -> GeminiRequest {
        let mut contents = Vec::new();
        let mut system_instruction = None;

        for msg in messages {
            if msg.role == "system" {
                // Gemini uses system_instruction separately
                system_instruction = Some(GeminiContent {
                    parts: vec![GeminiPart { text: msg.content }],
                    role: None,
                });
            } else {
                let role = if msg.role == "assistant" {
                    "model"
                } else {
                    "user"
                };
                contents.push(GeminiContent {
                    parts: vec![GeminiPart { text: msg.content }],
                    role: Some(role.to_string()),
                });
            }
        }

        GeminiRequest {
            contents,
            system_instruction,
            generation_config: None,
        }
    }
}

#[async_trait]
impl LLMProvider for GeminiClient {
    fn name(&self) -> &str {
        "gemini"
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

        let url = self.build_url(model);
        let mut request = self.convert_messages(messages);

        // Add generation config if provided
        request.generation_config = Some(GeminiGenerationConfig {
            temperature: config.temperature,
            top_p: config.top_p,
            max_output_tokens: config.max_tokens,
            response_mime_type: Some("application/json".to_string()),
        });

        let response = self
            .client
            .post(&url)
            .json(&request)
            .send()
            .await
            .map_err(|e| AppError::InternalError(format!("Gemini API request failed: {}", e)))?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await.unwrap_or_default();
            return Err(AppError::InternalError(format!(
                "Gemini API error ({}): {}",
                status, body
            )));
        }

        let gemini_response: GeminiResponse = response.json().await.map_err(|e| {
            AppError::InternalError(format!("Failed to parse Gemini response: {}", e))
        })?;

        // Extract content from response
        let content = gemini_response
            .candidates
            .first()
            .and_then(|c| c.content.parts.first())
            .map(|p| p.text.clone())
            .unwrap_or_default();

        let usage = gemini_response.usage_metadata.map(|u| TokenUsage {
            prompt_tokens: u.prompt_token_count,
            completion_tokens: u.candidates_token_count,
            total_tokens: u.total_token_count,
        });

        let finish_reason = gemini_response
            .candidates
            .first()
            .and_then(|c| c.finish_reason.clone());

        Ok(LLMResponse {
            content,
            usage,
            model: model.to_string(),
            finish_reason,
        })
    }
}

// Gemini API request/response structures

#[derive(Debug, Serialize)]
struct GeminiRequest {
    contents: Vec<GeminiContent>,
    #[serde(skip_serializing_if = "Option::is_none")]
    system_instruction: Option<GeminiContent>,
    #[serde(skip_serializing_if = "Option::is_none")]
    generation_config: Option<GeminiGenerationConfig>,
}

#[derive(Debug, Serialize, Deserialize)]
struct GeminiContent {
    parts: Vec<GeminiPart>,
    #[serde(skip_serializing_if = "Option::is_none")]
    role: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
struct GeminiPart {
    text: String,
}

#[derive(Debug, Serialize)]
struct GeminiGenerationConfig {
    #[serde(skip_serializing_if = "Option::is_none")]
    temperature: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    top_p: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    max_output_tokens: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    response_mime_type: Option<String>,
}

#[derive(Debug, Deserialize)]
struct GeminiResponse {
    candidates: Vec<GeminiCandidate>,
    #[serde(rename = "usageMetadata")]
    usage_metadata: Option<GeminiUsageMetadata>,
}

#[derive(Debug, Deserialize)]
struct GeminiCandidate {
    content: GeminiContent,
    #[serde(rename = "finishReason")]
    finish_reason: Option<String>,
}

#[derive(Debug, Deserialize)]
struct GeminiUsageMetadata {
    #[serde(rename = "promptTokenCount")]
    prompt_token_count: u32,
    #[serde(rename = "candidatesTokenCount")]
    candidates_token_count: u32,
    #[serde(rename = "totalTokenCount")]
    total_token_count: u32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_build_url() {
        let client = GeminiClient::new("test-key".to_string());
        let url = client.build_url("gemini-pro");
        assert!(url.contains("gemini-pro"));
        assert!(url.contains("test-key"));
    }

    #[test]
    fn test_convert_messages() {
        let client = GeminiClient::new("test-key".to_string());
        let messages = vec![
            ChatMessage::system("You are helpful"),
            ChatMessage::user("Hello"),
        ];

        let request = client.convert_messages(messages);
        assert!(request.system_instruction.is_some());
        assert_eq!(request.contents.len(), 1);
        assert_eq!(request.contents[0].role, Some("user".to_string()));
    }
}
