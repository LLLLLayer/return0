use crate::config::types::ModelConfig;
use crate::llm::client::{LlmClient, LLMResponse, TokenUsage};
use crate::llm::message::{LLMMessage, MessageRole, ToolCall};
use anyhow::{anyhow, Context, Result};
use async_trait::async_trait;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Clone)]
pub struct VolcengineClient {
    client: Client,
    api_key: String,
    base_url: String,
    model: String,
    temperature: f32,
    max_tokens: Option<u32>,
}

#[derive(Serialize)]
struct VolcengineRequest<'a> {
    model: &'a str,
    messages: Vec<VolcengineMessage>,
    temperature: f32,
    #[serde(skip_serializing_if = "Option::is_none")]
    max_tokens: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    tools: Option<Vec<Value>>, // We send raw JSON for tools definition
    #[serde(skip_serializing_if = "Option::is_none")]
    tool_choice: Option<String>,
}

#[derive(Serialize)]
struct VolcengineMessage {
    role: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    content: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    tool_calls: Option<Vec<VolcengineToolCallRequest>>, 
    #[serde(skip_serializing_if = "Option::is_none")]
    tool_call_id: Option<String>, // For tool result messages
}

#[derive(Serialize)]
struct VolcengineToolCallRequest {
    id: String,
    #[serde(rename = "type")]
    typ: String,
    function: VolcengineToolFunctionRequest,
}

#[derive(Serialize)]
struct VolcengineToolFunctionRequest {
    name: String,
    arguments: String, // Must be stringified JSON
}

#[derive(Deserialize)]
struct VolcengineResponse {
    choices: Vec<VolcengineChoice>,
    usage: Option<TokenUsage>,
}

#[derive(Deserialize)]
struct VolcengineChoice {
    message: VolcengineResponseMessage,
    #[allow(dead_code)]
    finish_reason: Option<String>,
}

#[derive(Deserialize)]
struct VolcengineResponseMessage {
    content: Option<String>,
    #[serde(default)]
    tool_calls: Vec<VolcengineToolCall>,
}

#[derive(Deserialize)]
struct VolcengineToolCall {
    id: String,
    #[serde(rename = "function")]
    function: VolcengineToolFunction,
}

#[derive(Deserialize)]
struct VolcengineToolFunction {
    name: String,
    arguments: String, // API returns a JSON string!
}

impl VolcengineClient {
    pub fn new(
        api_key: String,
        base_url: Option<String>,
        model_config: ModelConfig,
    ) -> Self {
        let base_url = base_url.unwrap_or_else(|| "https://ark.cn-beijing.volces.com/api/v3".to_string());
        
        Self {
            client: Client::new(),
            api_key,
            base_url: base_url.trim_end_matches('/').to_string(),
            model: model_config.model_name,
            temperature: model_config.temperature,
            max_tokens: model_config.max_tokens,
        }
    }

    /// Convert internal LLMMessage to Volcengine API message format
    fn convert_messages(&self, messages: &[LLMMessage]) -> Vec<VolcengineMessage> {
        messages.iter().map(|msg| {
            match msg.role {
                MessageRole::System => VolcengineMessage {
                    role: "system".to_string(),
                    content: msg.content.clone(),
                    tool_calls: None,
                    tool_call_id: None,
                },
                MessageRole::User => VolcengineMessage {
                    role: "user".to_string(),
                    content: msg.content.clone(),
                    tool_calls: None,
                    tool_call_id: None,
                },
                MessageRole::Assistant => VolcengineMessage {
                    role: "assistant".to_string(),
                    content: msg.content.clone(),
                    tool_calls: msg.tool_calls.as_ref().map(|calls| {
                        calls.iter().map(|tc| VolcengineToolCallRequest {
                            id: tc.id.clone(),
                            typ: "function".to_string(),
                            function: VolcengineToolFunctionRequest {
                                name: tc.name.clone(),
                                arguments: tc.arguments.to_string(), // Convert Value back to JSON string
                            },
                        }).collect()
                    }),
                    tool_call_id: None,
                },
                MessageRole::Tool => {
                    // Tool result message
                    // In OpenAI/Volcengine format, role is "tool", content is result, and tool_call_id is required.
                    // Our internal structure has tool_result which contains call_id and content.
                    if let Some(result) = &msg.tool_result {
                         VolcengineMessage {
                            role: "tool".to_string(),
                            content: Some(result.content.clone()),
                            tool_calls: None,
                            tool_call_id: Some(result.call_id.clone()),
                        }
                    } else {
                        // Fallback, shouldn't happen if constructed correctly
                         VolcengineMessage {
                            role: "tool".to_string(),
                            content: Some("Empty tool result".to_string()),
                            tool_calls: None,
                            tool_call_id: None, 
                        }
                    }
                }
            }
        }).collect()
    }
}

#[async_trait]
impl LlmClient for VolcengineClient {
    async fn chat(&self, messages: &[LLMMessage], tools: Option<Vec<Value>>) -> Result<LLMResponse> {
        let url = format!("{}/chat/completions", self.base_url);
        
        let api_messages = self.convert_messages(messages);
        
        let request = VolcengineRequest {
            model: &self.model,
            messages: api_messages,
            temperature: self.temperature,
            max_tokens: self.max_tokens,
            tools, 
            tool_choice: None,
        };

        let response = self.client.post(&url)
            .header("Authorization", format!("Bearer {}", self.api_key))
            .json(&request)
            .send()
            .await
            .context("Failed to send request to Volcengine")?;

        if !response.status().is_success() {
            let error_text = response.text().await.unwrap_or_default();
            return Err(anyhow!("Volcengine API error: {}", error_text));
        }

        let response_body: VolcengineResponse = response.json().await
            .context("Failed to parse Volcengine response")?;

        let choice = response_body.choices.into_iter().next()
            .ok_or_else(|| anyhow!("No choices in response"))?;

        // Convert Volcengine tool calls to internal ToolCall
        let tool_calls = choice.message.tool_calls.into_iter().map(|tc| {
            // Parse arguments string to Value
            let args: Value = serde_json::from_str(&tc.function.arguments)
                .unwrap_or_else(|_| Value::String(tc.function.arguments)); // Fallback to raw string if parse fails
            
            ToolCall {
                id: tc.id,
                name: tc.function.name,
                arguments: args,
            }
        }).collect();

        Ok(LLMResponse {
            content: choice.message.content.unwrap_or_default(),
            tool_calls,
            usage: response_body.usage,
        })
    }
}
