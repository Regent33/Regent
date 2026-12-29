//! `file_edit` — anchored, unique string-replace edit (Claude Code's FileEdit
//! contract). Replace an exact `old_string` with `new_string`; fail if it is
//! absent or non-unique. The single biggest editing win over whole-file
//! `write_file`: the model changes one spot without rewriting (or clobbering)
//! the rest. The matching is `domain::edit_match` (shared with `apply_patch`);
//! the executor does the I/O through the path jail.

use crate::domain::contracts::ToolExecutor;
use crate::domain::edit_match::{EditError, Matched, replace_unique};
use crate::domain::entities::ToolContext;
use async_trait::async_trait;
use regent_kernel::{RegentError, ToolDefinition, tool_error_json};
use serde_json::{Value, json};

#[must_use]
pub fn definition() -> ToolDefinition {
    ToolDefinition {
        name: "file_edit".into(),
        description: "Edit a file by replacing an exact, UNIQUE snippet. `old_string` must match \
                      the file content exactly (including whitespace/indentation) and appear \
                      exactly once; the edit fails if it is missing or matches multiple places \
                      (add surrounding lines to make it unique). Prefer this over write_file when \
                      changing part of a file."
            .into(),
        parameters: json!({
            "type": "object",
            "properties": {
                "path": {"type": "string"},
                "old_string": {"type": "string", "description": "Exact snippet to replace; must be unique in the file."},
                "new_string": {"type": "string", "description": "Replacement text."}
            },
            "required": ["path", "old_string", "new_string"]
        }),
        toolset: "file".into(),
    }
}

pub struct FileEditTool;

#[async_trait]
impl ToolExecutor for FileEditTool {
    async fn execute(&self, args: Value, ctx: &ToolContext) -> Result<String, RegentError> {
        let (Some(path), Some(old), Some(new)) = (
            args.get("path").and_then(Value::as_str),
            args.get("old_string").and_then(Value::as_str),
            args.get("new_string").and_then(Value::as_str),
        ) else {
            return Ok(tool_error_json(
                "missing required parameters: path, old_string, new_string",
            ));
        };
        if old.is_empty() {
            return Ok(tool_error_json("old_string must not be empty"));
        }
        if old == new {
            return Ok(tool_error_json(
                "old_string and new_string are identical — nothing to do",
            ));
        }
        if let Some(refusal) = crate::infra::files::masked_secret_refusal(new) {
            return Ok(refusal);
        }
        let resolved = match ctx.resolve(path) {
            Ok(resolved) => resolved,
            Err(error) => return Ok(tool_error_json(error.to_string())),
        };
        let src = match tokio::fs::read_to_string(&resolved).await {
            Ok(text) => text,
            Err(error) => {
                return Ok(tool_error_json(format!(
                    "cannot read {}: {error}",
                    resolved.display()
                )));
            }
        };
        let (edited, matched) = match replace_unique(&src, old, new) {
            Ok(hit) => hit,
            Err(EditError::NotFound) => {
                return Ok(tool_error_json(format!(
                    "old_string not found in {}",
                    resolved.display()
                )));
            }
            Err(EditError::Ambiguous { count }) => {
                return Ok(tool_error_json(format!(
                    "old_string is not unique in {} ({count} matches) — add more surrounding context",
                    resolved.display()
                )));
            }
        };
        if let Some(refusal) =
            super::files::asked_to_empty("file_edit", &resolved, &edited, ctx).await
        {
            return Ok(tool_error_json(refusal));
        }
        match tokio::fs::write(&resolved, &edited).await {
            // Line stats for the activity surface (chat renders "+N −M").
            Ok(()) => {
                let mut out = json!({
                    "path": resolved.display().to_string(),
                    "replaced": 1,
                    "lines_added": new.lines().count(),
                    "lines_removed": old.lines().count(),
                });
                // Only a non-exact hit is worth the prompt bytes: it tells the
                // model its snippet drifted from the file.
                let how = match matched {
                    Matched::Exact => None,
                    Matched::LineEndings => Some("line_endings"),
                    Matched::Loose => Some("loose (whitespace, indentation or quotes differed)"),
                };
                if let Some(how) = how {
                    out["match"] = how.into();
                }
                Ok(out.to_string())
            }
            Err(error) => Ok(tool_error_json(format!(
                "cannot write {}: {error}",
                resolved.display()
            ))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::contracts::DenyAll;
    use std::sync::Arc;

    fn ctx(dir: &std::path::Path) -> ToolContext {
        ToolContext::new(dir.to_path_buf(), Arc::new(DenyAll))
    }

    #[tokio::test]
    async fn executor_edits_a_file_in_place() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.txt");
        tokio::fs::write(&path, "hello world").await.unwrap();
        let out = FileEditTool
            .execute(
                json!({"path": "a.txt", "old_string": "world", "new_string": "regent"}),
                &ctx(dir.path()),
            )
            .await
            .unwrap();
        assert!(out.contains("\"replaced\":1"), "got: {out}");
        assert_eq!(
            tokio::fs::read_to_string(&path).await.unwrap(),
            "hello regent"
        );
    }

    #[tokio::test]
    async fn executor_reports_ambiguous_and_leaves_file_untouched() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.txt");
        tokio::fs::write(&path, "x x").await.unwrap();
        let out = FileEditTool
            .execute(
                json!({"path": "a.txt", "old_string": "x", "new_string": "y"}),
                &ctx(dir.path()),
            )
            .await
            .unwrap();
        assert!(out.contains("not unique"), "got: {out}");
        assert_eq!(
            tokio::fs::read_to_string(&path).await.unwrap(),
            "x x",
            "unchanged"
        );
    }

    #[tokio::test]
    async fn executor_edits_a_crlf_file_and_says_how_it_matched() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("w.txt");
        tokio::fs::write(&path, "one\r\ntwo\r\n").await.unwrap();
        let out = FileEditTool
            .execute(
                json!({"path": "w.txt", "old_string": "one\ntwo", "new_string": "one\n2"}),
                &ctx(dir.path()),
            )
            .await
            .unwrap();
        assert!(out.contains("\"match\":\"line_endings\""), "got: {out}");
        assert_eq!(
            tokio::fs::read_to_string(&path).await.unwrap(),
            "one\r\n2\r\n"
        );
    }

    #[tokio::test]
    async fn executor_rejects_empty_old_string() {
        let dir = tempfile::tempdir().unwrap();
        let out = FileEditTool
            .execute(
                json!({"path": "a.txt", "old_string": "", "new_string": "y"}),
                &ctx(dir.path()),
            )
            .await
            .unwrap();
        assert!(out.contains("must not be empty"), "got: {out}");
    }
}
