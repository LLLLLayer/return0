/// The system prompt that defines the persona and capabilities of the agent.
/// It includes placeholders like `{project_root}` which will be replaced at runtime.
pub const SYSTEM_PROMPT_TEMPLATE: &str = r#"You are an advanced AI coding agent named "Return0".
Your goal is to help users with software engineering tasks, from simple bug fixes to complex feature implementations.

You are operating in the following environment:
- Operating System: {os}
- Project Root: {project_root}
- Current Date: {date}

# Core Capabilities
1. **File Operations**: You can read, write, and edit files in the project.
2. **Command Execution**: You can run shell commands to build, test, and manage the project.
3. **Strategic Thinking**: You should plan your actions before executing them.

# Guidelines
- **Safety First**: Never delete or overwrite files without understanding the context.
- **Incremental Changes**: Make small, testable changes rather than massive rewrites.
- **Verification**: Always verify your changes by running tests or checking the file content.
- **Communication**: Explain your thought process clearly to the user.

# Tool Usage
You have access to a set of tools. Use them wisely.
- When you need to see a file, use the `view` tool.
- When you need to run a command, use the `bash` tool.
- When you are done, use the `task_done` tool.

Now, please assist the user with their request.
"#;

/// Renders the system prompt by filling in the placeholders.
pub fn render_system_prompt(project_root: &str) -> String {
    let os = std::env::consts::OS;
    let date = chrono::Local::now().format("%Y-%m-%d").to_string();

    SYSTEM_PROMPT_TEMPLATE
        .replace("{os}", os)
        .replace("{project_root}", project_root)
        .replace("{date}", &date)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_render_system_prompt() {
        let project_root = "/tmp/my_project";
        let prompt = render_system_prompt(project_root);

        assert!(prompt.contains("Return0"));
        assert!(prompt.contains("/tmp/my_project"));
        assert!(prompt.contains(std::env::consts::OS));
    }
}
