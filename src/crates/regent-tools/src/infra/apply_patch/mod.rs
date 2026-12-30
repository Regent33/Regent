//! `apply_patch` — apply a multi-file V4A patch (Claude Code / Hermes
//! `patch_parser` format): Add / Update / Delete files in one call. The pure
//! parser lives in `parser`; this module applies the ops through the path jail.
//! Update hunks are applied as anchored replaces — the hunk's context+removed
//! block must appear exactly in the file (like `file_edit`, but multi-line and
//! multi-hunk). Prefer `file_edit` for a single small edit; `apply_patch` for
//! coordinated multi-file/multi-hunk changes.

mod parser;

/// The files `patch` would write or delete, as the tool itself reads it. A line
/// it can't read writes nothing.
pub(crate) fn written_by(patch: &str) -> Vec<String> {
    let path = |op| match op {
        parser::Op::Add { path, .. }
        | parser::Op::Delete { path }
        | parser::Op::Update { path, .. } => path,
    };
    let ops = parser::parse(patch).unwrap_or_default();
    ops.into_iter().map(path).collect()
}

use super::files::asked_to_empty;
use crate::domain::contracts::ToolExecutor;
use crate::domain::edit_match::replace_unique;
use crate::domain::edit_report::{stands, why_not};
use crate::domain::entities::ToolContext;
use async_trait::async_trait;
use parser::{HLine, Hunk, Op};
use regent_kernel::{RegentError, ToolDefinition, tool_error_json};
use serde_json::{Value, json};

#[must_use]
pub fn definition() -> ToolDefinition {
    ToolDefinition {
        name: "apply_patch".into(),
        description: "Apply a multi-file V4A patch: `*** Begin Patch`…`*** End Patch` with \
                      `*** Add File:` / `*** Update File:` / `*** Delete File:` sections; hunks \
                      use ` `/`-`/`+` lines and context must match the file exactly. For one \
                      small edit prefer file_edit."
            .into(),
        parameters: json!({
            "type": "object",
            "properties": {
                "patch": {"type": "string", "description": "The full V4A patch text."}
            },
            "required": ["patch"]
        }),
        toolset: "file".into(),
    }
}

pub struct ApplyPatchTool;

#[async_trait]
impl ToolExecutor for ApplyPatchTool {
    async fn execute(&self, args: Value, ctx: &ToolContext) -> Result<String, RegentError> {
        let Some(patch) = args.get("patch").and_then(Value::as_str) else {
            return Ok(tool_error_json("missing required parameter: patch"));
        };
        let added: String = patch.lines().filter(|l| l.starts_with('+')).collect();
        if let Some(refusal) = crate::infra::files::masked_secret_refusal(&added) {
            return Ok(refusal);
        }
        let ops = match parser::parse(patch) {
            Ok(ops) => ops,
            Err(error) => return Ok(tool_error_json(format!("patch parse error: {error}"))),
        };
        let gone: Vec<&str> = ops
            .iter()
            .filter_map(|op| match op {
                Op::Delete { path } => Some(path.as_str()),
                _ => None,
            })
            .collect();
        // As the terminal does: a page may be what wants them gone.
        if !gone.is_empty() && ctx.outside().source().is_some() {
            let ask = format!("Delete {}", gone.join(", "));
            let answer = ctx.ask_final("apply_patch", &ask, "deletes files").await;
            if answer.denied() {
                let why = answer.feedback().unwrap_or("the user said no");
                return Ok(tool_error_json(format!("nothing was changed: {why}")));
            }
        }
        // Worked out for every file before the first one is written: half of a
        // patch over five files was worse than none.
        let (mut ready, mut wrong) = (Vec::<Ready>::new(), Vec::new());
        for op in &ops {
            match prepared(op, ctx, &ready).await {
                Ok(change) => ready.push(change),
                Err(why) => wrong.push(why),
            }
        }
        if !wrong.is_empty() {
            let why = wrong.join("\n\n");
            return Ok(tool_error_json(format!("nothing was changed. {why}")));
        }
        let (mut applied, mut now) = (Vec::new(), serde_json::Map::new());
        for change in ready {
            if let Err(why) = write(&change).await {
                let done = applied.join(", ");
                return Ok(tool_error_json(format!("{why} (after applying: {done})")));
            }
            if !change.stands.is_empty() {
                now.insert(change.path.clone(), change.stands.join("\n…\n").into());
            }
            applied.push(format!("{} {}", change.what, change.path));
        }
        Ok(json!({"ok": true, "applied": applied, "now": now}).to_string())
    }
}

/// One file of a patch, worked out and not yet written.
struct Ready {
    path: String,
    what: &'static str,
    file: std::path::PathBuf,
    /// `None`: it is to be deleted.
    content: Option<String>,
    /// Where each change will stand.
    stands: Vec<String>,
}

async fn prepared(op: &Op, ctx: &ToolContext, before: &[Ready]) -> Result<Ready, String> {
    let (Op::Add { path, .. } | Op::Delete { path } | Op::Update { path, .. }) = op;
    let file = ctx.resolve(path).map_err(|e| e.to_string())?;
    // A patch may come back to a file it has changed.
    let earlier = before.iter().rev().find(|ready| ready.file == file);
    let change = |what, content, stands| Ready {
        path: path.clone(),
        what,
        file: file.clone(),
        content,
        stands,
    };
    match op {
        Op::Add { content, .. } => {
            let there = match earlier {
                Some(ready) => ready.content.is_some(),
                None => tokio::fs::try_exists(&file).await.unwrap_or(false),
            };
            if there {
                return Err(format!("Add File {path}: already exists"));
            }
            Ok(change("added", Some(content.clone()), Vec::new()))
        }
        Op::Delete { .. } => match tokio::fs::metadata(&file).await {
            Err(e) if earlier.is_none() => Err(format!("Delete File {path}: {e}")),
            _ => Ok(change("deleted", None, Vec::new())),
        },
        Op::Update { hunks, .. } => {
            let mut content = match earlier.and_then(|ready| ready.content.clone()) {
                Some(content) => content,
                None => tokio::fs::read_to_string(&file)
                    .await
                    .map_err(|e| format!("Update File {path}: {e}"))?,
            };
            let mut stand = Vec::new();
            for (i, hunk) in hunks.iter().enumerate() {
                let edited = apply_hunk(&content, hunk)
                    .map_err(|e| format!("Update File {path} hunk {}: {e}", i + 1))?;
                stand.push(stands(&content, &edited));
                content = edited;
            }
            if let Some(no) = asked_to_empty("apply_patch", &file, &content, ctx).await {
                return Err(no);
            }
            Ok(change("updated", Some(content), stand))
        }
    }
}

async fn write(change: &Ready) -> Result<(), String> {
    let done = async {
        let Some(content) = &change.content else {
            return tokio::fs::remove_file(&change.file).await;
        };
        if let Some(folder) = change.file.parent().filter(|_| change.what == "added") {
            tokio::fs::create_dir_all(folder).await?;
        }
        tokio::fs::write(&change.file, content).await
    };
    done.await.map_err(|e| format!("{}: {e}", change.path))
}

/// Apply one hunk by anchored replace (`domain::edit_match`, as `file_edit`):
/// the context+removed block must appear exactly once; it is swapped for the
/// context+added block.
fn apply_hunk(content: &str, hunk: &Hunk) -> Result<String, String> {
    let mut old_block = Vec::new();
    let mut new_block = Vec::new();
    for line in &hunk.lines {
        match line {
            HLine::Ctx(s) => {
                old_block.push(s.as_str());
                new_block.push(s.as_str());
            }
            HLine::Del(s) => old_block.push(s.as_str()),
            HLine::Add(s) => new_block.push(s.as_str()),
        }
    }
    let old = old_block.join("\n");
    let new = new_block.join("\n");
    if old.is_empty() {
        return Err("hunk has no context or removed lines to anchor on".into());
    }
    let edited = replace_unique(content, &old, &new).map(|(edited, _)| edited);
    edited.map_err(|error| {
        let why = why_not(content, &old, &new, &error);
        format!("the block of context and removed lines {why}")
    })
}

#[cfg(test)]
mod tests;
