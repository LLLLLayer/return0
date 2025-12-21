use std::fmt;
use std::collections::HashMap;
use serde::{Serialize, Deserialize};

/// Supported LLM protocols.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Protocol {
    OpenAI,
    Anthropic,
    Google,
    OpenRouter,
    Volcengine,
}

/// Configuration for a model provider (e.g., OpenAI, Anthropic).
#[derive(Clone, Serialize, Deserialize)]
pub struct ModelProviderConfig {
    /// The protocol to use for this provider (e.g., openai, anthropic).
    pub protocol: Protocol,

    /// The authentication key for the model provider API.
    /// This is sensitive information and should be masked in logs.
    pub api_key: String,

    /// The base URL of the API endpoint (e.g., "https://api.openai.com/v1").
    /// Optional. If not provided, the default URL for the provider will be used.
    pub base_url: Option<String>,

    /// The API version string (e.g., "2024-02-15-preview").
    /// Primarily required for Azure OpenAI or other versioned APIs.
    pub api_version: Option<String>,
}

// Implement Debug manually to mask the API key.
impl fmt::Debug for ModelProviderConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ModelProviderConfig")
            .field("protocol", &self.protocol)
            .field("api_key", &"***MASKED***")
            .field("base_url", &self.base_url)
            .field("api_version", &self.api_version)
            .finish()
    }
}

/// Configuration for a specific model instance.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelConfig {
    /// The reference key to the provider configuration (e.g., "openai_main").
    /// Must match a key in the `model_providers` map in `RootConfig`.
    pub provider: String,

    /// The specific model identifier used by the API (e.g., "gpt-4-turbo", "claude-3-sonnet").
    #[serde(rename = "model")]
    pub model_name: String,

    /// Sampling temperature controls randomness (0.0 to 1.0).
    /// Lower values (e.g., 0.2) make output more focused and deterministic.
    pub temperature: f32,

    /// The maximum number of tokens to generate in the completion.
    /// Optional. If not set, the provider's default limit applies.
    pub max_tokens: Option<u32>,
}

/// Configuration for an AI agent.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentConfig {
    /// The reference key to the model configuration.
    /// Must match a key in the `models` map in `RootConfig`.
    pub model: String,

    /// List of tool names enabled for this agent.
    /// E.g., ["bash", "str_replace_based_edit_tool"].
    pub tools: Vec<String>,

    /// Maximum number of steps (thoughts/actions) the agent can take for a single task.
    /// Optional. Defaults to a reasonable limit if not set.
    pub max_steps: Option<u32>,
}

/// The root configuration structure, typically loaded from a YAML file.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RootConfig {
    /// A map of model provider configurations, keyed by provider name (e.g., "openai").
    pub model_providers: HashMap<String, ModelProviderConfig>,

    /// A map of model configurations, keyed by model alias (e.g., "default_model").
    pub models: HashMap<String, ModelConfig>,

    /// A map of agent configurations, keyed by agent name (e.g., "default_agent").
    pub agents: HashMap<String, AgentConfig>,
}
