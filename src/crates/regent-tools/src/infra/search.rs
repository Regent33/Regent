use crate::domain::contracts::ToolExecutor;
use crate::domain::entities::{Seal, ToolContext};
use async_trait::async_trait;
use regent_kernel::{RegentError, ToolDefinition, tool_error_json};
use regex::Regex;
use serde_json::{Value, json};
use std::fs::File;
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};

const DEFAULT_MAX_RESULTS: usize = 50;
/// A bigger file is only searched when it is the one that was named.
const MAX_FILE_BYTES: u64 = 1_048_576;
/// So many of those that were left out are named.
const LEFT_OUT: usize = 5;
/// The most of one line that is shown, and how much of it before the find.
const LINE: usize = 500;
const BEFORE: usize = 150;
const SKIP_DIRS: &[&str] = &[".git", "target", "node_modules", ".venv", "__pycache__"];

#[must_use]
pub fn definition() -> ToolDefinition {
    ToolDefinition {
        name: "search_files".into(),
        description: "Search a folder, or one file of any length, with a regular expression. \
                      Returns matching lines with file and line number."
            .into(),
        parameters: json!({
            "type": "object",
            "properties": {
                "pattern": {"type": "string", "description": "Rust-flavored regex."},
                "path": {"type": "string", "description": "Folder or file (default: cwd)."},
                "max_results": {"type": "integer", "description": "Default 50."}
            },
            "required": ["pattern"]
        }),
        toolset: "file".into(),
    }
}

pub struct SearchFilesTool;

#[async_trait]
impl ToolExecutor for SearchFilesTool {
    async fn execute(&self, args: Value, ctx: &ToolContext) -> Result<String, RegentError> {
        let Some(pattern) = args.get("pattern").and_then(Value::as_str) else {
            return Ok(tool_error_json("missing required parameter: pattern"));
        };
        let regex = match Regex::new(pattern) {
            Ok(re) => re,
            Err(error) => return Ok(tool_error_json(format!("invalid regex: {error}"))),
        };
        let path = args.get("path").and_then(Value::as_str).unwrap_or(".");
        let root = match ctx.resolve(path) {
            Ok(resolved) => resolved,
            Err(error) => return Ok(tool_error_json(error.to_string())),
        };
        let max_results = args
            .get("max_results")
            .and_then(Value::as_u64)
            .map_or(DEFAULT_MAX_RESULTS, |n| n as usize);
        let (seal, here) = (ctx.seal(), Here::of(ctx));

        // Directory walking is blocking I/O — keep it off the async runtime.
        let result = tokio::task::spawn_blocking(move || {
            walk_and_match(&root, &here, &regex, max_results, seal)
        })
        .await
        .map_err(|e| RegentError::Tool {
            tool: "search_files".into(),
            message: e.to_string(),
        })?;
        Ok(result)
    }
}

/// The session's folder, as it was opened and as the system calls it.
pub(crate) struct Here([PathBuf; 2]);

impl Here {
    pub(crate) fn of(ctx: &ToolContext) -> Self {
        let real = ctx.cwd.canonicalize().unwrap_or_else(|_| ctx.cwd.clone());
        Self([plain(&ctx.cwd), plain(&real)])
    }

    /// A file the way the model can hand it on: from the session's folder, when
    /// it lies in it. With the whole path each file was some 40 tokens instead of
    /// 5, and came back as long in every call that used it (2026-12-28).
    pub(crate) fn shown(&self, file: &Path) -> String {
        let whole = plain(file);
        match self.0.iter().find_map(|here| whole.strip_prefix(here).ok()) {
            Some(rest) => rest.to_string_lossy().replace('\\', "/"),
            None => whole.display().to_string(),
        }
    }
}

/// Without the mark that Windows puts in front of a long path.
fn plain(path: &Path) -> PathBuf {
    let text = path.to_string_lossy();
    PathBuf::from(text.strip_prefix(r"\\?\").unwrap_or(&text))
}

fn walk_and_match(
    root: &Path,
    here: &Here,
    regex: &Regex,
    max_results: usize,
    seal: Option<Seal>,
) -> String {
    if !root.exists() {
        return tool_error_json(format!("path does not exist: {}", root.display()));
    }
    let mut found = Found {
        regex,
        max_results,
        matches: Vec::new(),
        truncated: false,
    };
    if root.is_file() {
        if !is_text(root) {
            return tool_error_json(format!(
                "{} isn't plain text, so nothing was searched. Windows programs write some logs \
                 as UTF-16: the terminal can read those.",
                root.display()
            ));
        }
        // Line by line: a log can be larger than the memory.
        if let Err(error) = found.in_one(root, &here.shown(root)) {
            return tool_error_json(format!("cannot read {}: {error}", root.display()));
        }
        return found.said(&[]);
    }
    let mut too_big = Vec::new();
    let walker = walkdir::WalkDir::new(root)
        .sort_by_file_name()
        .into_iter()
        .filter_entry(|entry| {
            let name = entry.file_name().to_string_lossy();
            let skipped = entry.file_type().is_dir() && SKIP_DIRS.contains(&name.as_ref());
            !(skipped || seal.as_ref().is_some_and(|s| s.seals_below(entry.path())))
        });
    'outer: for entry in walker.flatten() {
        if !entry.file_type().is_file() {
            continue;
        }
        if entry.metadata().map_or(true, |m| m.len() > MAX_FILE_BYTES) {
            if too_big.len() < LEFT_OUT && is_text(entry.path()) {
                too_big.push(here.shown(entry.path()));
            }
            continue;
        }
        let Ok(content) = std::fs::read_to_string(entry.path()) else {
            continue; // binary or unreadable — skip silently
        };
        let file = here.shown(entry.path());
        for (index, line) in content.lines().enumerate() {
            if !found.add(&file, index, line) {
                break 'outer;
            }
        }
    }
    found.said(&too_big)
}

struct Found<'a> {
    regex: &'a Regex,
    max_results: usize,
    matches: Vec<Value>,
    truncated: bool,
}

impl Found<'_> {
    /// `false`: there are enough.
    fn add(&mut self, file: &str, index: usize, line: &str) -> bool {
        let Some(at) = self.regex.find(line) else {
            return true;
        };
        if self.matches.len() >= self.max_results {
            self.truncated = true;
            return false;
        }
        self.matches.push(json!({
            "file": file,
            "line_number": index + 1,
            "line": around(line.trim_end(), at.start()),
        }));
        true
    }

    fn in_one(&mut self, path: &Path, file: &str) -> std::io::Result<()> {
        let mut reader = BufReader::new(File::open(path)?);
        let mut line = Vec::new();
        for index in 0.. {
            line.clear();
            if reader.read_until(b'\n', &mut line)? == 0 {
                break;
            }
            let text = String::from_utf8_lossy(&line);
            if !self.add(file, index, text.trim_end_matches(['\r', '\n'])) {
                break;
            }
        }
        Ok(())
    }

    /// The answer. "Nothing found" and a file nobody opened are two things.
    fn said(self, too_big: &[String]) -> String {
        let mut said = json!({"matches": self.matches, "truncated": self.truncated});
        if !too_big.is_empty() {
            said["not_searched"] =
                json!({"over_1_mb": too_big, "search": "one at a time, as path"});
        }
        said.to_string()
    }
}

/// The part of a long line that the find is in.
fn around(line: &str, at: usize) -> String {
    if line.len() <= LINE {
        return line.to_owned();
    }
    let from = line.floor_char_boundary(at.saturating_sub(BEFORE));
    let to = line.floor_char_boundary(from + LINE);
    format!("…{}…", &line[from..to])
}

/// A film or a database has a zero byte near its beginning.
fn is_text(path: &Path) -> bool {
    let mut start = Vec::new();
    let read = File::open(path).and_then(|file| file.take(1_024).read_to_end(&mut start));
    read.is_ok() && !start.contains(&0)
}

#[cfg(test)]
#[path = "tests/search.rs"]
mod tests;

#[cfg(test)]
#[path = "tests/long_files.rs"]
mod long_files;

#[cfg(test)]
#[path = "tests/walk_seal.rs"]
mod walk_seal;
