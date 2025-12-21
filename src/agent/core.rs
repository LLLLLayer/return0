use crate::config::types::AgentConfig;
use crate::llm::client::LlmClient;
use crate::llm::message::{LLMMessage, MessageRole};
use crate::tools::executor::ToolExecutor;
use crate::agent::state::{AgentExecution, AgentStep, AgentState, AgentStepState};
use crate::agent::prompt::render_system_prompt;
use anyhow::Result;
use std::env;

/// The core Agent struct that orchestrates the interaction between LLM, tools, and state.
pub struct Agent {
    /// Configuration for this agent.
    pub config: AgentConfig,
    
    /// The LLM client used for generating responses.
    pub llm_client: Box<dyn LlmClient>,
    
    /// The executor for managing and running tools.
    pub tools: ToolExecutor,
}

impl Agent {
    /// Creates a new Agent instance.
    pub fn new(
        config: AgentConfig,
        llm_client: Box<dyn LlmClient>,
        tools: ToolExecutor,
    ) -> Self {
        Self {
            config,
            llm_client,
            tools,
        }
    }

    /// Runs the agent loop for a given task.
    pub async fn run(&mut self, task: &str) -> Result<AgentExecution> {
        let mut execution = AgentExecution::new(task.to_string());
        
        // Initialize system prompt
        let project_root = env::current_dir()?.to_string_lossy().to_string();
        let system_prompt = render_system_prompt(&project_root);
        
        // Initial messages: System Prompt + User Task
        let mut messages = vec![
            LLMMessage::system(system_prompt),
            LLMMessage::user(task),
        ];

        let max_steps = self.config.max_steps.unwrap_or(10);
        let mut step_count = 0;

        while step_count < max_steps {
            step_count += 1;
            println!("\n🔄 Step {}/{}", step_count, max_steps);
            let mut current_step = AgentStep::new(step_count);

            // 1. Thinking: Call LLM
            println!("🤖 Thinking...");
            let tools_schema = self.tools.get_schemas();
            let tools_arg = if tools_schema.is_empty() { None } else { Some(tools_schema) };
            
            let response = self.llm_client.chat(&messages, tools_arg).await?;
            current_step.llm_response = Some(response.clone());
            
            // Print Assistant Response
            if !response.content.is_empty() {
                println!("💬 Assistant: {}", response.content);
            }
            
            // Update token usage
            if let Some(usage) = &response.usage {
                execution.update_usage(usage);
            }

            // Append assistant response to history
            let assistant_msg = LLMMessage {
                role: MessageRole::Assistant,
                content: Some(response.content.clone()),
                tool_calls: if response.tool_calls.is_empty() { None } else { Some(response.tool_calls.clone()) },
                tool_result: None,
            };
            messages.push(assistant_msg);

            // 2. Check for completion or tool calls
            if response.tool_calls.is_empty() {
                // ... existing logic ...
                current_step.state = AgentStepState::Finished;
                execution.add_step(current_step);
                
                execution.agent_state = AgentState::Completed;
                break;
            }

            // 3. Executing Tools
            current_step.state = AgentStepState::CallingTool;
            current_step.tool_calls = response.tool_calls.clone();
            
            // Execute tools in parallel
            for call in &response.tool_calls {
                println!("🛠️  Tool Call: {}({})", call.name, call.arguments);
            }

            let tool_results = self.tools.execute_batch(&response.tool_calls).await;
            current_step.tool_results = tool_results.clone();
            
            // Print Tool Results
            for result in &tool_results {
                let output_preview = if result.content.len() > 200 {
                    format!("{}...", &result.content[..200].replace('\n', " "))
                } else {
                    result.content.replace('\n', " ")
                };
                if result.is_error {
                    println!("❌ Tool Error: {}", output_preview);
                } else {
                    println!("✅ Tool Output: {}", output_preview);
                }
            }
            
            // Append tool results to history
            for result in tool_results {
                let tool_msg = LLMMessage {
                    role: MessageRole::Tool,
                    content: None, 
                    tool_calls: None,
                    tool_result: Some(result),
                };
                messages.push(tool_msg);
            }

            current_step.state = AgentStepState::Finished;
            execution.add_step(current_step);
        }

        if execution.agent_state == AgentState::Running && step_count >= max_steps {
             execution.agent_state = AgentState::Error("Max steps reached".to_string());
        }

        Ok(execution)
    }
}
