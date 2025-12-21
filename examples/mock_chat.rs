use return0::llm::client::{LlmClient, LLMResponse, TokenUsage};
use return0::llm::message::LLMMessage;
use async_trait::async_trait;
use anyhow::Result;

/// A mock implementation of LlmClient for testing purposes.
#[derive(Debug, Default)]
pub struct MockLlmClient;

impl MockLlmClient {
    pub fn new() -> Self {
        Self
    }
}

use serde_json::Value;

#[async_trait]
impl LlmClient for MockLlmClient {
    async fn chat(&self, messages: &[LLMMessage], _tools: Option<Vec<Value>>) -> Result<LLMResponse> {
        // Simple logic: if the last message is from user "ping", reply "pong".
        // Otherwise, return a generic response.
        let response_content = if let Some(last_msg) = messages.last() {
            if let Some(content) = &last_msg.content {
                if content.contains("ping") {
                    "pong".to_string()
                } else {
                    format!("Mock response to: {}", content)
                }
            } else {
                "Mock response: [No content]".to_string()
            }
        } else {
            "Mock response: [Empty history]".to_string()
        };

        Ok(LLMResponse {
            content: response_content,
            tool_calls: vec![],
            usage: Some(TokenUsage {
                prompt_tokens: 10,
                completion_tokens: 5,
                total_tokens: 15,
            }),
        })
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // 1. Initialize the mock client
    let client = MockLlmClient::new();

    // 2. Prepare chat history
    let messages = vec![
        LLMMessage::system("You are a helpful assistant."),
        LLMMessage::user("ping"),
    ];

    println!("Sending messages: {:?}", messages);

    // 3. Call chat API
    let response = client.chat(&messages, None).await?;

    // 4. Print response
    println!("Received response: {:?}", response);

    assert_eq!(response.content, "pong");
    println!("Test passed!");

    Ok(())
}
