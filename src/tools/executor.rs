use std::collections::HashMap;
use std::sync::Arc;
use crate::tools::base::Tool;
use crate::llm::message::{ToolCall, ToolResult};

/// Manages and executes tools available to the agent.
#[derive(Default)]
pub struct ToolExecutor {
    /// The registered tools, keyed by their name.
    tools: HashMap<String, Arc<dyn Tool>>,
}

impl ToolExecutor {
    /// Creates a new, empty tool executor.
    pub fn new() -> Self {
        Self {
            tools: HashMap::new(),
        }
    }

    /// Registers a tool with the executor.
    pub fn register_tool(&mut self, tool: impl Tool + 'static) {
        let tool = Arc::new(tool);
        self.tools.insert(tool.name().to_string(), tool);
    }

    /// Executes a single tool call.
    pub async fn execute(&self, call: &ToolCall) -> ToolResult {
        let tool_name = &call.name;
        
        let (content, is_error) = if let Some(tool) = self.tools.get(tool_name) {
            match tool.execute(call.arguments.clone()).await {
                Ok(output) => (output, false),
                Err(e) => (format!("Error executing tool '{}': {}", tool_name, e), true),
            }
        } else {
            (format!("Error: Tool '{}' not found.", tool_name), true)
        };

        ToolResult {
            call_id: call.id.clone(),
            content,
            is_error,
        }
    }

    /// Executes multiple tool calls in parallel.
    pub async fn execute_batch(&self, calls: &[ToolCall]) -> Vec<ToolResult> {
        let mut futures = Vec::new();
        for call in calls {
            futures.push(self.execute(call));
        }
        
        // Join all futures to run them concurrently
        futures::future::join_all(futures).await
    }
    
    /// Returns the schemas of all registered tools.
    /// Each schema is wrapped in the OpenAI-compatible "function" format.
    pub fn get_schemas(&self) -> Vec<serde_json::Value> {
        self.tools.values().map(|t| {
            serde_json::json!({
                "type": "function",
                "function": {
                    "name": t.name(),
                    "description": t.description(),
                    "parameters": t.schema()
                }
            })
        }).collect()
    }
}
