use return0::llm::client::{LlmClient, MockLlmClient};
use return0::llm::message::LLMMessage;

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
    let response = client.chat(&messages).await?;

    // 4. Print response
    println!("Received response: {:?}", response);

    assert_eq!(response.content, "pong");
    println!("Test passed!");

    Ok(())
}
