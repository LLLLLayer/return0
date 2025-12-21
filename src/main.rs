use clap::{Parser, Subcommand};
use dotenv::dotenv;
use return0::agent::core::Agent;
use return0::config::types::{AgentConfig, ModelConfig, ModelProviderConfig, Protocol, RootConfig};
use return0::llm::providers::volcengine::VolcengineClient;
use return0::tools::bash::BashTool;
use return0::tools::executor::ToolExecutor;
use return0::tools::fs::FileSystemTool;
use std::collections::HashMap;
use std::env;
use std::fs;
use std::path::Path;

#[derive(Parser)]
#[command(name = "return0")]
#[command(about = "An AI coding agent that helps you write code", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Start the agent to perform a task
    Run {
        /// The task description
        #[arg(index = 1)]
        task: String,

        /// Path to config file (optional, defaults to ./return0.yaml)
        #[arg(short, long)]
        config: Option<String>,
    },
    
    /// Initialize a new configuration file
    Init,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenv().ok(); // Load .env file if present
    
    let cli = Cli::parse();

    match &cli.command {
        Commands::Init => {
            init_config()?;
        }
        Commands::Run { task, config } => {
            run_agent(task, config.as_deref()).await?;
        }
    }

    Ok(())
}

fn init_config() -> anyhow::Result<()> {
    let path = "return0.yaml";
    if Path::new(path).exists() {
        println!("Config file '{}' already exists.", path);
        return Ok(());
    }

    // Create a default config
    let default_config = r#"
model_providers:
  volcengine:
    protocol: volcengine
    api_key: "YOUR_API_KEY_HERE"
    base_url: "https://ark.cn-beijing.volces.com/api/v3"

models:
  default_model:
    provider: volcengine
    model: "ep-20250215002047-tckv4" # Example model ID, user should change this
    temperature: 0.0

agents:
  default_agent:
    model: default_model
    tools: ["bash", "fs"]
    max_steps: 10
"#;
    
    fs::write(path, default_config.trim())?;
    println!("Created default configuration at '{}'. Please edit it to add your API key.", path);
    Ok(())
}

async fn run_agent(task: &str, config_path: Option<&str>) -> anyhow::Result<()> {
    let config_file = config_path.unwrap_or("return0.yaml");
    
    if !Path::new(config_file).exists() {
        anyhow::bail!("Config file '{}' not found. Run 'return0 init' to create one.", config_file);
    }

    let config_content = fs::read_to_string(config_file)?;
    let root_config: RootConfig = serde_yaml::from_str(&config_content)?;

    // Setup Agent
    // For simplicity, we use "default_agent" from config
    let agent_config = root_config.agents.get("default_agent")
        .ok_or_else(|| anyhow::anyhow!("Agent 'default_agent' not found in config"))?
        .clone();

    let model_config = root_config.models.get(&agent_config.model)
        .ok_or_else(|| anyhow::anyhow!("Model '{}' not found in config", agent_config.model))?
        .clone();

    let provider_config = root_config.model_providers.get(&model_config.provider)
        .ok_or_else(|| anyhow::anyhow!("Provider '{}' not found in config", model_config.provider))?;

    // Initialize LLM Client based on protocol
    // Currently only Volcengine is fully implemented in our factory logic here
    let llm_client = match provider_config.protocol {
        Protocol::Volcengine => {
            Box::new(VolcengineClient::new(
                provider_config.api_key.clone(),
                provider_config.base_url.clone(),
                model_config,
            ))
        },
        _ => anyhow::bail!("Unsupported protocol: {:?}", provider_config.protocol),
    };

    // Initialize Tools
    let mut tools = ToolExecutor::new();
    if agent_config.tools.contains(&"bash".to_string()) {
        tools.register_tool(BashTool::new()?);
    }
    if agent_config.tools.contains(&"fs".to_string()) {
        tools.register_tool(FileSystemTool::new());
    }

    // Create Agent
    let mut agent = Agent::new(agent_config, llm_client, tools);

    println!("🤖 Return0 Agent starting...");
    println!("📝 Task: {}", task);
    
    let result = agent.run(task).await?;

    println!("\n✅ Execution finished!");
    println!("State: {:?}", result.agent_state);
    println!("Steps taken: {}", result.steps.len());
    println!("Total tokens: {}", result.total_tokens.total_tokens);

    if let Some(last_step) = result.steps.last() {
         if let Some(resp) = &last_step.llm_response {
             println!("\nLast response:\n{}", resp.content);
         }
    }

    Ok(())
}
