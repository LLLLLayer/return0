use crate::tools::base::Tool;
use anyhow::{anyhow, Result};
use async_trait::async_trait;
use serde_json::{json, Value};
use std::process::Stdio;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::process::{Child, Command};
use tokio::sync::Mutex;
use std::sync::Arc;

/// A persistent Bash session tool.
/// It maintains a background bash process and sends commands to it via stdin,
/// reading results from stdout/stderr.
pub struct BashTool {
    /// The running bash process.
    /// Wrapped in Mutex because `Child` is not Sync, and we need mutable access to write/read.
    process: Arc<Mutex<Child>>,
}

impl BashTool {
    /// Creates a new BashTool instance.
    /// Starts a background bash process.
    pub fn new() -> Result<Self> {
        let mut command = Command::new("bash");
        // Use bash in interactive mode (-i) isn't strictly necessary for our piping,
        // but can sometimes help with environment loading.
        // However, for automation, non-interactive is often safer/cleaner.
        // We just need stdin/stdout/stderr piped.
        
        let child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            // Prevent localized output (e.g. error messages in Chinese) to ensure consistent parsing
            .env("LC_ALL", "C") 
            .spawn()
            .map_err(|e| anyhow!("Failed to start bash process: {}", e))?;

        Ok(Self {
            process: Arc::new(Mutex::new(child)),
        })
    }

    /// Internal helper to run a command in the persistent session.
    async fn run_command(&self, cmd: &str) -> Result<String> {
        let mut child_guard = self.process.lock().await;
        
        // Split borrows to avoid "cannot borrow `child_guard` as mutable more than once"
        // We need stdin for writing and stdout for reading.
        // Rust's borrow checker is strict about struct fields.
        // We can temporarily take the stdin/stdout out of the option, use them, and put them back?
        // Or better: child.stdin and child.stdout are separate fields, we can borrow them mutably separately if we have a mutable reference to child.
        // But `child_guard` is a MutexGuard, which derefs to `Child`.
        // The issue is `child_guard.stdin.as_mut()` borrows `child_guard`, and `child_guard.stdout.as_mut()` also borrows `child_guard`.
        // Rust usually allows splitting borrows if fields are disjoint. 
        // Let's try direct access without intermediate variables if possible, or verify why it fails.
        // Actually, Child struct fields are public.
        
        let child = &mut *child_guard;
        let stdin = child.stdin.as_mut().ok_or_else(|| anyhow!("Bash stdin not available"))?;
        let stdout = child.stdout.as_mut().ok_or_else(|| anyhow!("Bash stdout not available"))?;
        
        // ... rest of the code ...
        
        // Sentinel pattern:
        // We echo a unique string after the command finishes.
        // We also print the exit code.
        // let sentinel = "RETURN0_SENTINEL_END";
        // e.g. "ls -la; echo RETURN0_SENTINEL_END_$?"
        // We merge stderr to stdout (2>&1) to capture errors in the same stream.
        // let wrapped_cmd = format!("{}; echo {}_{{\n", cmd, sentinel); // Use $? for exit code if needed, but simple sentinel first.
        
        // Wait, to capture exit code robustly:
        // command; echo "RETURN0_EXIT_CODE:$?"
        // And we need a way to know when output stops.
        
        let start_marker = "RETURN0_CMD_START";
        let end_marker = "RETURN0_CMD_END";
        
        // Revised wrapping:
        // echo START
        // command 2>&1
        // echo END_CODE:$?
        let wrapped_cmd = format!(
            "echo {}; {} 2>&1; echo {}:$?\n",
            start_marker, cmd, end_marker
        );

        stdin.write_all(wrapped_cmd.as_bytes()).await?;
        stdin.flush().await?;

        // Read output line by line until we see the end marker
        let mut reader = BufReader::new(stdout);
        let mut output = String::new();
        let mut line = String::new();
        let mut in_command_output = false;

        loop {
            line.clear();
            let bytes_read = reader.read_line(&mut line).await?;
            if bytes_read == 0 {
                // EOF - Process died?
                return Err(anyhow!("Bash process terminated unexpectedly"));
            }

            let trimmed = line.trim();
            
            if trimmed == start_marker {
                in_command_output = true;
                continue;
            }
            
            if trimmed.starts_with(end_marker) {
                // Found the end marker. Parse exit code.
                // Format: RETURN0_CMD_END:0
                let parts: Vec<&str> = trimmed.split(':').collect();
                let exit_code = parts.get(1).unwrap_or(&"0");
                
                if *exit_code != "0" {
                   return Err(anyhow!("Command failed with exit code {}:\n{}", exit_code, output.trim()));
                }
                break;
            }

            if in_command_output {
                output.push_str(&line);
            }
        }

        Ok(output.trim().to_string())
    }
}

#[async_trait]
impl Tool for BashTool {
    fn name(&self) -> &str {
        "bash"
    }

    fn description(&self) -> &str {
        "Executes a bash command. Use this to run system commands, manage files, or run tests."
    }

    fn schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "command": {
                    "type": "string",
                    "description": "The bash command to execute."
                }
            },
            "required": ["command"]
        })
    }

    async fn execute(&self, args: Value) -> Result<String> {
        let command = args["command"]
            .as_str()
            .ok_or_else(|| anyhow!("Missing 'command' argument"))?;
            
        self.run_command(command).await
    }
}
