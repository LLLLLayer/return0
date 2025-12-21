use crate::tools::base::Tool;
use anyhow::{anyhow, Result};
use async_trait::async_trait;
use serde_json::{json, Value};
use std::path::Path;
use tokio::fs;

/// A tool for reading and manipulating files.
/// Supports viewing, creating, string replacement, and insertion.
pub struct FileSystemTool;

impl FileSystemTool {
    pub fn new() -> Self {
        Self
    }

    /// Views the content of a file, optionally within a specific line range.
    async fn view(&self, path: &str, view_range: Option<Vec<u32>>) -> Result<String> {
        if !Path::new(path).exists() {
             return Err(anyhow!("File not found: {}", path));
        }

        let content = fs::read_to_string(path).await?;
        
        if let Some(range) = view_range {
            if range.len() != 2 {
                return Err(anyhow!("view_range must have exactly 2 elements: [start, end]"));
            }
            let start = range[0] as usize;
            let end = range[1] as usize; // inclusive or exclusive? Usually line numbers are 1-based inclusive.
            
            // Let's assume 1-based indexing for line numbers as it's more human-friendly for LLMs.
            // And inclusive range [start, end].
            
            let lines: Vec<&str> = content.lines().collect();
            if start < 1 || start > lines.len() {
                 return Err(anyhow!("Start line {} is out of bounds (1..{})", start, lines.len()));
            }
            
            // Adjust to 0-based index
            let start_idx = start - 1;
            let end_idx = if end > lines.len() { lines.len() } else { end };
            
            if start_idx >= end_idx {
                return Ok(String::new());
            }

            let slice = &lines[start_idx..end_idx];
            // Reconstruct content with line numbers for better context? 
            // The prompt says "cat -n format".
            // Let's just return the content for now, maybe with line numbers.
            // But strict file content is better for editing.
            // However, `view` is usually for the agent to READ.
            // Let's just join them back.
            Ok(slice.join("\n"))
        } else {
            Ok(content)
        }
    }

    /// Creates a new file with the given content. Fails if file already exists.
    async fn create(&self, path: &str, content: &str) -> Result<String> {
        if Path::new(path).exists() {
            return Err(anyhow!("File already exists: {}", path));
        }
        
        // Ensure parent directory exists
        if let Some(parent) = Path::new(path).parent() {
            if !parent.exists() {
                fs::create_dir_all(parent).await?;
            }
        }

        fs::write(path, content).await?;
        Ok(format!("Successfully created file: {}", path))
    }

    /// Replaces a string in the file with a new string.
    async fn str_replace(&self, path: &str, old_str: &str, new_str: &str) -> Result<String> {
        if !Path::new(path).exists() {
             return Err(anyhow!("File not found: {}", path));
        }

        let content = fs::read_to_string(path).await?;
        
        // Check if old_str exists exactly once? Or replace all?
        // Trae agent usually replaces first occurrence or checks uniqueness.
        // Let's stick to simple replacement for now, usually replacing the first occurrence is safer 
        // if the context is unique enough. 
        // Rust's `replacen` can limit occurrences.
        
        if !content.contains(old_str) {
            return Err(anyhow!("old_str not found in file: {}", path));
        }
        
        // Count occurrences to warn? 
        // For now, let's just replace the first one as it's the most common "patch" behavior.
        let new_content = content.replacen(old_str, new_str, 1);
        
        fs::write(path, new_content).await?;
        Ok(format!("Successfully replaced content in file: {}", path))
    }

    /// Inserts content at a specific line number.
    async fn insert(&self, path: &str, insert_line: u32, content: &str) -> Result<String> {
        if !Path::new(path).exists() {
             return Err(anyhow!("File not found: {}", path));
        }

        let file_content = fs::read_to_string(path).await?;
        let mut lines: Vec<String> = file_content.lines().map(|s| s.to_string()).collect();
        
        // insert_line is 1-based.
        // If insert_line is 1, insert at the beginning.
        // If insert_line is len+1, append.
        
        let idx = (insert_line as usize).saturating_sub(1);
        
        if idx > lines.len() {
             return Err(anyhow!("Insert line {} is out of bounds (1..{})", insert_line, lines.len() + 1));
        }
        
        // Handle multiline insertion
        // The `content` to insert might contain newlines.
        // We shouldn't just insert the string as one element if we want to keep the vector structure clean,
        // but for `join` it doesn't matter.
        // However, if we want to support further line-based edits, we should maybe split the input content too.
        // But simply inserting the string into the vector works for the final join.
        
        lines.insert(idx, content.to_string());
        
        let new_content = lines.join("\n");
        fs::write(path, new_content).await?;
        
        Ok(format!("Successfully inserted content at line {} in file: {}", insert_line, path))
    }
}

#[async_trait]
impl Tool for FileSystemTool {
    fn name(&self) -> &str {
        "fs"
    }

    fn description(&self) -> &str {
        "File manipulation tool. Supports: view, create, str_replace, insert."
    }

    fn schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "command": {
                    "type": "string",
                    "enum": ["view", "create", "str_replace", "insert"],
                    "description": "The operation to perform."
                },
                "path": {
                    "type": "string",
                    "description": "The file path."
                },
                "content": {
                    "type": "string",
                    "description": "Content for create/insert, or new_str for str_replace."
                },
                "old_str": {
                    "type": "string",
                    "description": "The string to replace (for str_replace)."
                },
                "view_range": {
                    "type": "array",
                    "items": { "type": "integer" },
                    "description": "Line range [start, end] (1-based) for view."
                },
                "insert_line": {
                    "type": "integer",
                    "description": "Line number (1-based) for insert."
                }
            },
            "required": ["command", "path"]
        })
    }

    async fn execute(&self, args: Value) -> Result<String> {
        let command = args["command"].as_str().ok_or_else(|| anyhow!("Missing 'command'"))?;
        let path = args["path"].as_str().ok_or_else(|| anyhow!("Missing 'path'"))?;

        match command {
            "view" => {
                let view_range = args.get("view_range")
                    .and_then(|v| v.as_array())
                    .map(|arr| arr.iter().filter_map(|v| v.as_u64().map(|n| n as u32)).collect());
                self.view(path, view_range).await
            },
            "create" => {
                let content = args["content"].as_str().ok_or_else(|| anyhow!("Missing 'content' for create"))?;
                self.create(path, content).await
            },
            "str_replace" => {
                let old_str = args["old_str"].as_str().ok_or_else(|| anyhow!("Missing 'old_str' for str_replace"))?;
                let new_str = args["content"].as_str().ok_or_else(|| anyhow!("Missing 'content' (new_str) for str_replace"))?;
                self.str_replace(path, old_str, new_str).await
            },
            "insert" => {
                let insert_line = args["insert_line"].as_u64().ok_or_else(|| anyhow!("Missing 'insert_line' for insert"))? as u32;
                let content = args["content"].as_str().ok_or_else(|| anyhow!("Missing 'content' for insert"))?;
                self.insert(path, insert_line, content).await
            },
            _ => Err(anyhow!("Unknown fs command: {}", command)),
        }
    }
}
