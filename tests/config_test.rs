use return0::config::types::{RootConfig, Protocol, ModelProviderConfig};

#[test]
fn test_parse_yaml_config() {
    // A minimal example YAML config string
    let yaml_data = r#"
model_providers:
  anthropic:
    protocol: anthropic
    api_key: "sk-ant-test-key"

models:
  claude_model:
    provider: anthropic
    model: claude-3-sonnet-20240229
    max_tokens: 4096
    temperature: 0.5

agents:
  claude_agent:
    model: claude_model
    max_steps: 20
    tools:
      - bash
      - str_replace_based_edit_tool
"#;

    // Parse the YAML string into RootConfig
    let config: RootConfig = serde_yaml::from_str(yaml_data).expect("Failed to parse YAML");

    // Verify Model Provider
    let provider = config.model_providers.get("anthropic").unwrap();
    assert_eq!(provider.protocol, Protocol::Anthropic);
    assert_eq!(provider.api_key, "sk-ant-test-key");

    // Verify Model Config
    let model = config.models.get("claude_model").unwrap();
    assert_eq!(model.provider, "anthropic");
    assert_eq!(model.model_name, "claude-3-sonnet-20240229");
    assert_eq!(model.max_tokens, Some(4096));
    assert_eq!(model.temperature, 0.5);

    // Verify Agent Config
    let agent = config.agents.get("claude_agent").unwrap();
    assert_eq!(agent.model, "claude_model");
    assert_eq!(agent.max_steps, Some(20));
    assert_eq!(agent.tools.len(), 2);
    assert!(agent.tools.contains(&"bash".to_string()));
    assert!(agent.tools.contains(&"str_replace_based_edit_tool".to_string()));
}

#[test]
fn test_debug_masking() {
    let provider_config = ModelProviderConfig {
        protocol: Protocol::OpenAI,
        api_key: "sk-secret-key-123".to_string(),
        base_url: None,
        api_version: None,
    };

    // Format using Debug trait
    let debug_str = format!("{:?}", provider_config);

    // Assert that the real key is NOT in the output
    assert!(!debug_str.contains("sk-secret-key-123"));
    // Assert that the masked string IS in the output
    assert!(debug_str.contains("***MASKED***"));
}
