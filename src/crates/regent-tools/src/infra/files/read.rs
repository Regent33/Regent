//! `read_file`. Split from `files.rs` (file-size rule).

use super::under;
use crate::domain::contracts::ToolExecutor;
use crate::domain::entities::ToolContext;
use crate::infra::project::rules_on_the_way;
use crate::infra::search::Here;
use async_trait::async_trait;
use regent_kernel::{RegentError, ToolDefinition, tool_error_json};
use serde_json::{Value, json};
use std::path::Path;

/// The most one read gives, some 7,000 tokens. With the line about it that is
/// less than any result may have (`truncation`): at 64,000 the end was cut off
/// there, while that line said it had come (2026-12-29).
const MOST: usize = 28_000;
/// Of a file longer than that, asked for without a range, comes the beginning:
/// most of them are opened to find one thing, and what was read once is sent
/// again with every step that follows.
const BEGINNING: usize = 12_000;
/// More files than this aren't named in an answer about another one.
pub(super) const NEIGHBOURS: usize = 30;

#[must_use]
pub fn read_definition() -> ToolDefinition {
    ToolDefinition {
        name: "read_file".into(),
        description: "Read a text file. A long one comes as its beginning: find something in it \
                      with search_files."
            .into(),
        parameters: json!({
            "type": "object",
            "properties": {
                "path": {"type": "string"},
                "offset": {"type": "integer", "description": "First line, 1-based."},
                "limit": {"type": "integer", "description": "How many lines."}
            },
            "required": ["path"]
        }),
        toolset: "file".into(),
    }
}

pub struct ReadFileTool;

#[async_trait]
impl ToolExecutor for ReadFileTool {
    async fn execute(&self, args: Value, ctx: &ToolContext) -> Result<String, RegentError> {
        let Some(path) = args.get("path").and_then(Value::as_str) else {
            return Ok(tool_error_json("missing required parameter: path"));
        };
        let resolved = match ctx.resolve(path) {
            Ok(resolved) => resolved,
            Err(error) => return Ok(tool_error_json(error.to_string())),
        };
        let raw = match tokio::fs::read_to_string(&resolved).await {
            Ok(text) => text,
            Err(error) => {
                let beside = names_beside(&resolved, ctx);
                return Ok(tool_error_json(format!(
                    "cannot read {}: {error}{beside}",
                    resolved.display()
                )));
            }
        };
        let number = |name: &str| args.get(name).and_then(Value::as_u64);
        let (offset, limit) = (number("offset"), number("limit"));
        let all = offset.is_none() && limit.is_none();
        let start = offset.map_or(1, |n| n.max(1) as usize);
        let limit = limit.map_or(usize::MAX, |n| n as usize);
        let of = raw.lines().count();
        let (content, lines) = match all {
            true if raw.chars().nth(MOST).is_none() => (raw, of),
            true => page(&raw, start, limit, BEGINNING),
            false => page(&raw, start, limit, MOST),
        };
        let end = start + lines.max(1) - 1;
        let mut about = json!({ "path": Here::of(ctx).shown(&resolved) });
        about["lines"] = match end - start + 1 < of {
            true => format!("{start}-{end} of {of}").into(),
            false => of.into(),
        };
        if lines == 0 && !content.is_empty() {
            about["truncated"] = true.into();
        }
        if end < of && lines < limit {
            about["more"] = format!(
                "To find something in it, use search_files with this path. For the rest, read \
                 on from offset {}.",
                end + 1
            )
            .into();
        }
        if let Some(rules) = rules_on_the_way(&resolved, ctx) {
            about["rules"] = rules.into();
        }
        Ok(under(&about, &content))
    }
}

/// Whole lines from `start` on, at most `limit` of them and `most` letters, and
/// how many they are. None: the first is longer than that, and comes cut, as
/// long as a read can be: no range leads into the middle of it.
fn page(raw: &str, start: usize, limit: usize, most: usize) -> (String, usize) {
    let mut wanted = raw.lines().skip(start - 1).take(limit).peekable();
    let first = wanted.peek().copied().unwrap_or_default();
    let (mut text, mut lines, mut letters) = (String::new(), 0, 0);
    for line in wanted {
        letters += line.chars().count() + 1;
        if letters > most {
            break;
        }
        text.push_str(line);
        text.push('\n');
        lines += 1;
    }
    if lines == 0 {
        return (first.chars().take(MOST).collect(), 0);
    }
    text.pop();
    (text, lines)
}

/// What lies in the folder of a file that isn't there: a name that was guessed
/// is found again without another look.
fn names_beside(missing: &Path, ctx: &ToolContext) -> String {
    let folder = missing.parent().filter(|_| !missing.exists());
    let Some(Ok(entries)) = folder.map(std::fs::read_dir) else {
        return String::new();
    };
    let seal = ctx.seal();
    let sealed = |path: &Path| seal.as_ref().is_some_and(|seal| seal.seals_below(path));
    let mut names: Vec<_> = (entries.flatten().filter(|e| !sealed(&e.path())))
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .take(NEIGHBOURS + 1)
        .collect();
    names.sort();
    match names.len() {
        0 => ". The folder is empty.".to_owned(),
        n if n > NEIGHBOURS => ". The folder has many other files: use glob.".to_owned(),
        _ => format!(". The folder has: {}", names.join(", ")),
    }
}
