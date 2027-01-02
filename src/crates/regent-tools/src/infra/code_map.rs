//! `code_map`: what the code in a project declares, where, who uses it and how
//! its parts hang together. Read from the files themselves
//! (`domain::declarations`): nothing is started and nothing has to be installed.
//! A big project is understood from some hundred lines this way, where reading
//! its files took hundreds of thousands of tokens.

use crate::domain::contracts::ToolExecutor;
use crate::domain::declarations::Declaration;
use crate::domain::entities::ToolContext;
use crate::infra::search::Here;
use async_trait::async_trait;
use files::{Shelf, Source};
use reach::Web;
use regent_kernel::{RegentError, ToolDefinition, tool_error_json};
use serde_json::{Value, json};
use std::path::Path;
use std::sync::Arc;

mod files;
mod map;
mod reach;
mod ties;

/// Letters of one file's outline.
const OUTLINE: usize = 14_000;
/// So many lines of the one place that declares a name come along.
const BODY: usize = 24;

#[must_use]
pub fn definition() -> ToolDefinition {
    ToolDefinition {
        name: "code_map".into(),
        description: "Find your way in code without reading it. With `name`: where that function, \
                      type or constant is declared, its first lines, which files use it and how \
                      far a change goes; with `to` as well: how the two hang together. With \
                      `path` to a \
                      file: everything it declares, which files it leans on and which lean on \
                      it. With a folder (default: the project): its parts with what others use \
                      most (`·12`: in 12 files), and how it hangs together with the rest. Always \
                      as the files are now. \
                      Read from the text of the files: names made at run time are missing."
            .into(),
        parameters: json!({
            "type": "object",
            "properties": {
                "name": {"type": "string", "description": "A name as the code writes it."},
                "to": {"type": "string", "description": "With `name`: another name or a file. Gives the way between the two."},
                "path": {"type": "string", "description": "File or folder."}
            }
        }),
        toolset: "file".into(),
    }
}

#[derive(Default)]
pub struct CodeMapTool {
    shelf: Arc<Shelf>,
}

#[async_trait]
impl ToolExecutor for CodeMapTool {
    async fn execute(&self, args: Value, ctx: &ToolContext) -> Result<String, RegentError> {
        let word = |key: &str| {
            args[key]
                .as_str()
                .map(str::trim)
                .filter(|word| !word.is_empty())
        };
        let asked = match ctx.resolve(word("path").unwrap_or(".")) {
            Ok(asked) if asked.exists() => asked,
            Ok(asked) => return Ok(tool_error_json(format!("there is no {}", asked.display()))),
            Err(error) => return Ok(tool_error_json(error.to_string())),
        };
        // `Shop::open`, `shop.open()`: declared is the last part.
        let plain = |name: &str| {
            let name = name.trim_end_matches("()");
            name.rsplit(['.', ':', '#'])
                .next()
                .unwrap_or(name)
                .to_owned()
        };
        let (name, seal, here) = (word("name").map(plain), ctx.seal(), Here::of(ctx));
        // A file is named by its path, and keeps its dot.
        let to = word("to").map(|to| {
            if to.contains('/') {
                to.to_owned()
            } else {
                plain(to)
            }
        });
        let (shelf, cwd) = (Arc::clone(&self.shelf), ctx.cwd.clone());
        let look = move || {
            // What hangs together with a part lies outside of it.
            let whole = if asked.starts_with(&cwd) {
                cwd.as_path()
            } else {
                asked.as_path()
            };
            if let Some(name) = name {
                let files = shelf.read_all(&asked, &here, seal.as_ref());
                return match to {
                    Some(to) => between(&name, &to, &files),
                    None => about(&name, &files),
                };
            }
            let files = shelf.read_all(whole, &here, seal.as_ref());
            match asked.is_file() {
                true => outline(&asked, &files),
                false => part(&asked, &here, files),
            }
        };
        (tokio::task::spawn_blocking(look).await).map_err(|e| RegentError::Tool {
            tool: "code_map".into(),
            message: e.to_string(),
        })
    }
}

/// The map of a folder, and for one inside the project what it hangs together
/// with.
fn part(asked: &Path, here: &Here, files: Vec<Source>) -> String {
    let inside = |file: &Source| file.path.starts_with(asked);
    if files.iter().all(inside) {
        return map::drawn(&files);
    }
    let depth = here.shown(asked).split('/').count();
    let (leans_on, used_by) = ties::of(&files, &inside, &ties::by_folder(depth));
    let own: Vec<Source> = files.into_iter().filter(inside).collect();
    let ties = json!({ "leans_on": leans_on, "used_by": used_by });
    format!("{}{ties}\n", map::drawn(&own))
}

/// The files that declare `name`, or the one of that path.
fn homes(name: &str, files: &[Source]) -> Vec<usize> {
    let declares = |f: &Source| f.code.declares.iter().any(|d| is(d, name));
    let home = |(at, f): (usize, &Source)| (f.file == name || declares(f)).then_some(at);
    files.iter().enumerate().filter_map(home).collect()
}

fn is(d: &Declaration, name: &str) -> bool {
    d.name == name || d.name.rsplit([':', '.']).next() == Some(name)
}

/// What lies between two names.
fn between(name: &str, to: &str, files: &[Source]) -> String {
    let (from, end) = (homes(name, files), homes(to, files));
    for (asked, found) in [(name, &from), (to, &end)] {
        if found.is_empty() {
            return tool_error_json(format!(
                "no file of code here declares {asked} or is called so"
            ));
        }
    }
    match Web::of(files).way(&from, &end) {
        Some(way) => json!({ "way": way }).to_string(),
        None => json!({ "way": null, "said": format!("{name} and {to} have nothing to do with each other") }).to_string(),
    }
}

/// Where `name` is declared with the lines around it, who uses it, and how far a
/// change there goes.
fn about(name: &str, files: &[Source]) -> String {
    let declared: Vec<(&Source, &Declaration)> = (files.iter())
        .flat_map(|f| {
            f.code
                .declares
                .iter()
                .filter(|d| is(d, name))
                .map(move |d| (f, d))
        })
        .collect();
    // Names of two letters aren't kept: those are looked for in every file.
    let word = files::number(name);
    let may = files.iter().filter(|f| name.len() < 3 || f.uses(word));
    let text = |f: &Source| std::fs::read_to_string(&f.path).unwrap_or_default();
    let mut used: Vec<(usize, &str)> = (may.map(|f| (times(name, &text(f)), f.file.as_str())))
        .filter(|(times, _)| *times > 0)
        .collect();
    if declared.is_empty() && used.is_empty() {
        return tool_error_json(format!(
            "nothing in {} files of code is called {name}",
            files.len()
        ));
    }
    used.sort_by_key(|(times, _)| std::cmp::Reverse(*times));
    let most = used
        .iter()
        .take(25)
        .map(|(times, file)| format!("{file} ×{times}"));
    let place = |(f, d): &(&Source, &Declaration)| format!("{}:{}  {}", f.file, d.line, d.text);
    let mut said = json!({
        "declared": declared.iter().take(20).map(place).collect::<Vec<_>>(),
        "used_in_files": used.len(),
        "most": most.collect::<Vec<_>>(),
    });
    if declared.len() > 20 {
        said["declared_more"] = (declared.len() - 20).into();
    }
    // Of many with one name nobody knows which was meant.
    let [(home, d)] = declared[..] else {
        return said.to_string();
    };
    let (direct, all) = Web::of(files).reached(&homes(name, files));
    said["a_change_in_this_file_reaches"] = json!({ "files_directly": direct, "in_all": all });
    let body: Vec<String> = text(home)
        .lines()
        .skip(d.line - 1)
        .take(BODY)
        .map(str::to_owned)
        .collect();
    format!("{said}\n{}", body.join("\n"))
}

/// How often `name` stands in `text` as a word of its own.
fn times(name: &str, text: &str) -> usize {
    let part = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '_');
    let own = |at: &usize| {
        !part(text[..*at].chars().next_back()) && !part(text[at + name.len()..].chars().next())
    };
    text.match_indices(name)
        .map(|(at, _)| at)
        .filter(own)
        .count()
}

/// All that one file declares, and what it hangs together with.
fn outline(asked: &Path, files: &[Source]) -> String {
    let Some(file) = files.iter().find(|file| file.path == asked) else {
        return tool_error_json("that isn't a file of code I can read this way: use read_file");
    };
    let mut lines = String::new();
    for d in &file.code.declares {
        if lines.len() > OUTLINE {
            lines += "… more: ask for a name\n";
            break;
        }
        lines += &format!("{:>5}  {}\n", d.line, d.text);
    }
    let itself = |source: &Source| source.path == asked;
    let (leans_on, used_by) = ties::of(files, &itself, &|source| source.file.clone());
    let about = json!({
        "path": file.file, "lines": file.code.lines, "declares": file.code.declares.len(),
        "leans_on": leans_on, "used_by": used_by,
    });
    format!("{about}\n{lines}")
}

#[cfg(test)]
#[path = "tests/code_map.rs"]
mod tests;
