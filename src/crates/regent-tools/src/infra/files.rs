use crate::domain::contracts::ToolExecutor;
use crate::domain::entities::ToolContext;
use async_trait::async_trait;
use regent_kernel::{RegentError, ToolDefinition, tool_error_json};
use serde_json::{Value, json};
use std::path::Path;

mod read;
pub use read::{ReadFileTool, read_definition};

#[must_use]
pub fn write_definition() -> ToolDefinition {
    ToolDefinition {
        name: "write_file".into(),
        description: "Write text content to a file, creating parent directories \
                      as needed. Overwrites existing content."
            .into(),
        parameters: json!({
            "type": "object",
            "properties": {
                "path": {"type": "string"},
                "content": {"type": "string"}
            },
            "required": ["path", "content"]
        }),
        toolset: "file".into(),
    }
}

/// A result with a text in it: one line of JSON about the text, which is where
/// the notes on its origin go (`provenance`), and under it the text as it is.
/// Inside the JSON every line end and quote was escaped, a sixth more to read,
/// and an edit has to repeat the text exactly (2026-12-28).
pub(crate) fn under(about: &Value, text: &str) -> String {
    match text.is_empty() {
        true => about.to_string(),
        false => format!("{about}\n{text}"),
    }
}

pub struct WriteFileTool;

#[async_trait]
impl ToolExecutor for WriteFileTool {
    async fn execute(&self, args: Value, ctx: &ToolContext) -> Result<String, RegentError> {
        let (Some(path), Some(content)) = (
            args.get("path").and_then(Value::as_str),
            args.get("content").and_then(Value::as_str),
        ) else {
            return Ok(tool_error_json(
                "missing required parameters: path, content",
            ));
        };
        if let Some(refusal) = masked_secret_refusal(content) {
            return Ok(refusal);
        }
        let resolved = match ctx.resolve(path) {
            Ok(resolved) => resolved,
            Err(error) => return Ok(tool_error_json(error.to_string())),
        };
        if let Some(refusal) = asked_to_empty("write_file", &resolved, content, ctx).await {
            return Ok(tool_error_json(refusal));
        }
        if let Some(parent) = resolved.parent()
            && let Err(error) = tokio::fs::create_dir_all(parent).await
        {
            return Ok(tool_error_json(format!(
                "cannot create parent directory {}: {error}",
                parent.display()
            )));
        }
        // Line stats for the activity surface (chat renders "+N −M" chips):
        // an overwrite counts the replaced file's lines as removed.
        let lines_removed = match tokio::fs::read_to_string(&resolved).await {
            Ok(previous) => previous.lines().count(),
            Err(_) => 0,
        };
        // No file-manager reveal here: a coding run creates many files and
        // popping Explorer for each was pure noise. Generated images (a rare,
        // user-facing artifact) keep their reveal in image_generation.
        if !resolved.exists() {
            ctx.outside().has_made(&resolved);
        }
        match tokio::fs::write(&resolved, content).await {
            Ok(()) => Ok(json!({
                "path": resolved.display().to_string(),
                "bytes_written": content.len(),
                "lines_added": content.lines().count(),
                "lines_removed": lines_removed,
            })
            .to_string()),
            Err(error) => Ok(tool_error_json(format!(
                "cannot write {}: {error}",
                resolved.display()
            ))),
        }
    }
}

/// After something from outside was read: asks before nearly everything a file
/// holds goes. `write_file` with nothing in it was as good as deleting it, and
/// nobody was asked (blind test, 2026-12-28). `Some`: they said no.
pub(crate) async fn asked_to_empty(
    tool: &str,
    path: &Path,
    new: &str,
    ctx: &ToolContext,
) -> Option<String> {
    ctx.outside().source()?;
    // A shorter version of his own report is no loss.
    if ctx.outside().made(path) {
        return None;
    }
    let before = tokio::fs::metadata(path).await.ok()?;
    let left = u64::try_from(new.trim().len()).unwrap_or(u64::MAX);
    if !before.is_file() || before.len() == 0 || left.saturating_mul(10) > before.len() {
        return None;
    }
    let ask = format!("Empty {}", path.display());
    let answer = ctx.ask_final(tool, &ask, "nearly all of it goes").await;
    answer.denied().then(|| {
        let said = answer.feedback().unwrap_or("the user said no");
        format!("{tool}: {said}")
    })
}

/// The refusal for content carrying a value `redact_secrets` masked: it was
/// hidden from the model, and writing it would replace the real one.
pub(crate) fn masked_secret_refusal(text: &str) -> Option<String> {
    regent_kernel::contains_masked_secret(text).then(|| {
        tool_error_json(
            "refusing to write a masked secret (***): the value was hidden from you, and \
             writing it would replace the real one. Edit only the lines you need (read_file \
             shows the file as it is), or ask the user to change that value.",
        )
    })
}

#[cfg(test)]
#[path = "tests/files.rs"]
mod tests;

#[cfg(test)]
#[path = "tests/masked_writes.rs"]
mod masked_write_tests;
