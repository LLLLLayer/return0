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
            let mut current_step = AgentStep::new(step_count);

            // 1. Thinking: Call LLM
            let response = self.llm_client.chat(&messages).await?;
            current_step.llm_response = Some(response.clone());
            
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
                // No tools called, assume conversation or completion
                // For now, let's assume if no tools are called, it's a completion or just chat.
                // We might need a specific "task_done" tool later, but for now this is a simple exit condition.
                // Or we can check if the content contains a specific keyword. 
                // Let's keep it simple: if no tools, we pause/finish for this turn.
                // But in an autonomous loop, we usually expect a "task_done" tool.
                // If not, maybe the model is just talking. We mark step as finished.
                current_step.state = AgentStepState::Finished;
                execution.add_step(current_step);
                
                // If the model says "I have completed the task" or similar, we might want to stop.
                // But without a structured output/tool, it's hard to know for sure.
                // For this phase, let's just break if no tool calls.
                execution.agent_state = AgentState::Completed;
                break;
            }

            // 3. Executing Tools
            current_step.state = AgentStepState::CallingTool;
            current_step.tool_calls = response.tool_calls.clone();
            
            // Execute tools in parallel
            let tool_results = self.tools.execute_batch(&response.tool_calls).await;
            current_step.tool_results = tool_results.clone();
            
            // Append tool results to history
            for result in tool_results {
                let tool_msg = LLMMessage {
                    role: MessageRole::Tool,
                    content: None, // Tool result content is in tool_result field for our struct, wait.
                                   // LLMMessage definition: content: Option<String>, tool_result: Option<ToolResult>
                                   // Usually Tool messages have content as the result string.
                                   // Let's check LLMMessage definition again.
                                   // pub tool_result: Option<ToolResult>,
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
