//! Whether a stranger's file was read: it lies in Downloads, or Windows marked
//! it when it was saved. Any other file counts as the owner's, a project
//! somebody else wrote included (SECURITY.md says so).

use super::{ATTACHED, FILE};
use crate::domain::entities::ToolContext;
use crate::domain::paths::{folders_named, network_refusal};
use serde_json::Value;
use std::collections::{HashSet, VecDeque};
use std::path::{Component, Path};

/// So many names of a result are looked up. ponytail: what comes after them is
/// only found by the name of its folder; more, if results ever get longer.
const LOOKED_UP: usize = 300;
/// So many folders are looked into for a Downloads folder.
const LOOKED_IN: usize = 200;

pub(super) fn by_file(
    tool: &str,
    args: &Value,
    result: &str,
    ctx: &ToolContext,
) -> Option<&'static str> {
    let path = |key: &str| args[key].as_str().and_then(|path| ctx.resolve(path).ok());
    let here = path("cwd").unwrap_or_else(|| ctx.cwd.clone());
    match tool {
        "read_file" => stored(&path("path")?),
        "ls" | "glob" | "search_files" | "code_map" => {
            let start = path("path").unwrap_or_else(|| ctx.cwd.clone());
            // A list has names only, and theirs are looked up in a search.
            let names = match tool {
                "search_files" | "code_map" => LOOKED_UP,
                _ => 0,
            };
            stored(&start).or_else(|| shown(result, &ctx.cwd, names))
        }
        "terminal" => {
            let command = args["command"].as_str().unwrap_or_default();
            let named = command
                .split(|c: char| c.is_whitespace() || "\"'`<>|;&()=,".contains(c))
                .filter(|word| !word.is_empty())
                .take(200);
            stored(&here)
                .or_else(|| {
                    let mut folders = folders_named(command, &here).into_iter();
                    folders.find_map(|folder| {
                        let mut named = named.clone();
                        (named.find_map(|word| told(&folder, word)))
                            .or_else(|| meant(&folder, command))
                    })
                })
                .or_else(|| shown(result, &here, LOOKED_UP))
                .or_else(|| {
                    // What it printed is under the line about it: nothing there,
                    // nothing read (`rd /s old`).
                    let read = result.contains('\n') && reads_below(command);
                    (read && downloads_below(&here)).then_some(FILE)
                })
        }
        _ => None,
    }
}

/// The same for a path that a text names. One on another computer isn't
/// looked at: that alone dials it with the owner's Windows sign-in, and the
/// path can carry the chat there. A command they had said no to did that
/// (2026-12-28).
fn told(here: &Path, name: &str) -> Option<&'static str> {
    match network_refusal(name) {
        Some(_) => says_downloads(name).then_some(FILE),
        None => stored(&here.join(name)),
    }
}

/// `Get-Content notes\*.txt`: a stranger's file in the folder it looks in.
///
/// ponytail: any marked file there, whether the pattern means it or not. A
/// script that opens one says nothing about it, so that stays unseen.
fn meant(here: &Path, command: &str) -> Option<&'static str> {
    let words = command.split(|c: char| c.is_whitespace() || "\"'`<>|;&()=,".contains(c));
    let patterns =
        words.filter(|word| word.contains(['*', '?']) && network_refusal(word).is_none());
    patterns.take(20).find_map(|pattern| {
        let fixed = &pattern[..pattern.find(['*', '?'])?];
        let folder = &fixed[..fixed.rfind(['/', '\\']).map_or(0, |at| at + 1)];
        let files = std::fs::read_dir(here.join(folder)).ok()?;
        let mut files = files.flatten().map(|file| file.path()).take(LOOKED_UP);
        files.find_map(|file| by_name(&file).filter(|_| file.is_file()))
    })
}

/// Whether the file `name` in `folder`, open in the owner's editor, is a
/// stranger's.
#[must_use]
pub fn file_of_a_stranger(folder: &Path, name: &str) -> Option<&'static str> {
    told(folder, name)
}

/// By the name it was given, and by its real one: `mine` may be a link to
/// Downloads.
fn stored(path: &Path) -> Option<&'static str> {
    by_name(path).or_else(|| by_name(&path.canonicalize().ok()?))
}

fn by_name(path: &Path) -> Option<&'static str> {
    let has = |name: &str| {
        let there = |part: Component<'_>| part.as_os_str().eq_ignore_ascii_case(name);
        path.components().any(there)
    };
    if has("attachments") {
        return Some(ATTACHED);
    }
    let mut mark = path.to_path_buf().into_os_string();
    mark.push(":Zone.Identifier");
    let marked = || cfg!(windows) && path.is_file() && std::fs::metadata(mark).is_ok();
    // Long results are put aside there, a page's too.
    (has("downloads") || has("tool-output") || marked()).then_some(FILE)
}

/// A search that began further up found something. It may name the file from
/// where it began: `Downloads\invoice.txt: Invoice 42`.
fn shown(result: &str, here: &Path, look_up: usize) -> Option<&'static str> {
    let mut texts = Vec::new();
    match serde_json::from_str::<Value>(result) {
        Ok(result) => strings(&result, &mut texts),
        // A line of JSON with the text as it is under it (`files::under`).
        Err(_) => texts.push(result.to_owned()),
    }
    if texts.iter().any(|text| says_downloads(text)) {
        return Some(FILE);
    }
    let lines = texts.iter().flat_map(|text| text.lines());
    let names: HashSet<&str> = lines.flat_map(names).take(look_up).collect();
    // A folder's name alone isn't what lies in it (`dir` in a home folder).
    let file = |name: &&str| network_refusal(name).is_some() || !here.join(name).is_dir();
    names
        .into_iter()
        .filter(file)
        .find_map(|name| told(here, name))
}

fn strings(value: &Value, into: &mut Vec<String>) {
    match value {
        Value::String(text) => into.push(text.clone()),
        Value::Array(items) => items.iter().for_each(|item| strings(item, into)),
        Value::Object(fields) => fields.values().for_each(|field| strings(field, into)),
        _ => {}
    }
}

fn says_downloads(text: &str) -> bool {
    let text = text.to_lowercase().replace('\\', "/");
    let mut places = text.match_indices("downloads/");
    // Not "mydownloads/x", not "12 downloads/day", and not the folder's own name
    // in a list: in a home folder every coding task then counted as having read
    // a stranger's file.
    places.any(|(at, found)| {
        let (before, after) = (&text[..at], &text[at + found.len()..]);
        if !after.starts_with(|c: char| c.is_alphanumeric() || "._-~$%[({*?".contains(c)) {
            return false;
        }
        let counted = before
            .strip_suffix(' ')
            .is_some_and(|before| before.ends_with(|c: char| c.is_ascii_digit()));
        !counted && !before.ends_with(char::is_alphanumeric)
    })
}

/// What a line may begin with: all of it (`dir /b`), or what stands before a
/// colon (`notes\bill.txt:12:Invoice`, with a drive's colon in front or not).
fn names(line: &str) -> impl Iterator<Item = &str> {
    let line = line.trim();
    let colons = line.match_indices(':').map(|(at, _)| at);
    let ends = colons.filter(|at| *at > 1).take(1).chain([line.len()]);
    ends.map(|end| line[..end].trim())
        .filter(|name| (1..400).contains(&name.len()))
}

/// Whether a command goes through every folder below. Then its output may hold
/// a file without its name: `Get-ChildItem -Recurse | Get-Content`.
fn reads_below(command: &str) -> bool {
    let command = command.to_lowercase();
    let flag = |word: &str| {
        let short = word.starts_with('-') && !word.starts_with("--") && word.len() < 5;
        ["/s", "/r", "-rec", "--recurs"]
            .iter()
            .any(|f| word.starts_with(f))
            || (short && word.contains('r'))
            || ["find", "tree", "rg"].contains(&word)
            || word.starts_with("dir/")
    };
    ["**", "*/", "*\\", "os.walk", "rglob"]
        .iter()
        .any(|way| command.contains(way))
        || command.split_whitespace().any(flag)
}

/// Near enough that such a command reads it: a home folder, or one that holds
/// a few projects. The nearest folders first.
fn downloads_below(here: &Path) -> bool {
    let mut next = VecDeque::from([here.to_path_buf()]);
    for _ in 0..LOOKED_IN {
        let Some(folder) = next.pop_front() else {
            return false;
        };
        for entry in std::fs::read_dir(folder).into_iter().flatten().flatten() {
            // Not behind a link: that could go round in a circle.
            if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
                if entry.file_name().eq_ignore_ascii_case("downloads") {
                    return true;
                }
                next.push_back(entry.path());
            }
        }
    }
    false
}

#[cfg(test)]
#[path = "../tests/provenance_files.rs"]
mod tests;
