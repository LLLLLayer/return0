use anyhow::Result;
use async_trait::async_trait;
use serde_json::Value;

/// A trait representing a tool that can be executed by the agent.
#[async_trait]
pub trait Tool: Send + Sync {
    /// Returns the name of the tool (e.g., "bash", "read_file").
    fn name(&self) -> &str;

    /// Returns a description of what the tool does.
    fn description(&self) -> &str;

    /// Returns the JSON schema for the tool's arguments.
    /// This is used to inform the LLM about how to call the tool.
    fn schema(&self) -> Value;

    /// Executes the tool with the provided arguments.
    async fn execute(&self, args: Value) -> Result<String>;
}
