//! Where a tool's result comes from. Split from `provenance.rs` (file-size
//! rule), and used twice: right after a call, and for a chat that is opened
//! again, which has only the stored calls and results to go by.

use crate::domain::entities::ToolContext;
use serde_json::Value;
use std::path::{Component, Path};

/// Written into the stored result where the call alone doesn't tell: the file
/// may be gone when the chat is opened again.
const MARK: &str = "{\"from_outside\":\"";
const FILE: &str = "a downloaded file";
const ATTACHED: &str = "an attached file";

/// Where a result comes from, or `None` when it is Regent's own or the
/// owner's. `toolset` is `None` for a tool that is no longer registered.
pub(in crate::application) fn of(
    tool: &str,
    toolset: Option<&str>,
    args: &Value,
    result: &str,
    ctx: &ToolContext,
) -> Option<&'static str> {
    by_call(tool, toolset, args)
        .or_else(|| by_result(tool, result))
        .or_else(|| by_file(tool, args, result, ctx))
}

fn by_call(tool: &str, toolset: Option<&str>, args: &Value) -> Option<&'static str> {
    let Some(toolset) = toolset else {
        return Some("an earlier tool");
    };
    match (tool, toolset) {
        (_, "web" | "browser") | ("show_media", _) => Some("a web page"),
        (_, set) if set.starts_with("mcp-") => Some("a connector"),
        // What a connector says about its own tools is the connector's text.
        ("load_tools", _) => {
            let mut names = args["names"].as_array().into_iter().flatten();
            let theirs = names.any(|name| name.as_str().is_some_and(|name| name.contains("__")));
            theirs.then_some("a connector")
        }
        (_, "computer" | "screen") => Some("the screen"),
        (_, "vision") | ("camera_capture" | "video_analyze", _) => Some("a picture"),
        ("read_document", _) => Some("a document"),
        // Its pages are what other people's documents say.
        ("library", _) => Some("the Library"),
        // Every chat, a stranger's in a chat app too.
        ("regent", _) => matches!(
            args["method"].as_str().unwrap_or_default(),
            "session.history" | "session.search" | "session.list" | "session.export"
        )
        .then_some("another chat"),
        ("terminal", _) if reaches_out(args) => Some("a download"),
        _ => None,
    }
}

/// What the result says about itself, in Regent's own words: a quote mark
/// inside a message is written `\"`.
fn by_result(tool: &str, result: &str) -> Option<&'static str> {
    let has = |mark: &str| result.contains(mark);
    if let Some(from) = result.strip_prefix(MARK) {
        let attached = from.starts_with(ATTACHED);
        return Some(if attached { ATTACHED } else { FILE });
    }
    match tool {
        // A note kept from a page is still that page's words when it comes back.
        "memory_search" if has("| web_content |") => Some("a saved note"),
        // A chat copied in from another tool was never said to Regent.
        "session_search" | "session_list" if has("\"imported_from\":") => Some("an imported chat"),
        // Somebody wrote there from a chat app, or a tool brought it.
        "session_search" | "session_list"
            if has("\"chat_app\":") || has("\"role\":\"tool\"") || has("\"actions\":[{") =>
        {
            Some("another chat")
        }
        _ => None,
    }
}

/// Whether what came from the internet was read: it lies in Downloads, or
/// Windows marked it when it was saved. Any other file counts as the owner's,
/// a project somebody else wrote included (SECURITY.md says so).
fn by_file(tool: &str, args: &Value, result: &str, ctx: &ToolContext) -> Option<&'static str> {
    let path = |key: &str| args[key].as_str().and_then(|path| ctx.resolve(path).ok());
    let here = path("cwd").unwrap_or_else(|| ctx.cwd.clone());
    match tool {
        "read_file" => stored(&path("path")?),
        "ls" | "glob" | "search_files" => {
            let start = path("path").unwrap_or_else(|| ctx.cwd.clone());
            stored(&start).or_else(|| shows_downloads(result))
        }
        "terminal" => {
            let command = args["command"].as_str().unwrap_or_default();
            let mut named = command
                .split(|c: char| c.is_whitespace() || "\"'`<>|;&()=,".contains(c))
                .filter(|word| !word.is_empty())
                .take(200);
            in_downloads(&here)
                .then_some(FILE)
                .or_else(|| named.find_map(|word| stored(&here.join(word))))
                .or_else(|| shows_downloads(result))
        }
        _ => None,
    }
}

fn stored(path: &Path) -> Option<&'static str> {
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
    (in_downloads(path) || marked()).then_some(FILE)
}

fn in_downloads(path: &Path) -> bool {
    let there = |part: Component<'_>| part.as_os_str().eq_ignore_ascii_case("downloads");
    path.components().any(there)
}

/// A search that began further up found something in there. It may name the
/// file from where it began: `Downloads\invoice.txt: Invoice 42`.
fn shows_downloads(result: &str) -> Option<&'static str> {
    fn any(value: &Value, test: &impl Fn(&str) -> bool) -> bool {
        match value {
            Value::String(text) => test(text),
            Value::Array(items) => items.iter().any(|item| any(item, test)),
            Value::Object(fields) => fields.values().any(|field| any(field, test)),
            _ => false,
        }
    }
    let there = |text: &str| {
        let text = text.to_lowercase().replace('\\', "/");
        let mut places = text.match_indices("downloads/");
        // Not "mydownloads/x", and not "12 downloads/day".
        places.any(|(at, _)| {
            let before = &text[..at];
            let counted = before
                .strip_suffix(' ')
                .is_some_and(|before| before.ends_with(|c: char| c.is_ascii_digit()));
            !counted && !before.ends_with(char::is_alphanumeric)
        })
    };
    let result: Value = serde_json::from_str(result).unwrap_or_default();
    any(&result, &there).then_some(FILE)
}

/// A command that fetches something. Git mostly looks at what is here already.
fn reaches_out(args: &Value) -> bool {
    let command = args["command"].as_str().unwrap_or_default().to_lowercase();
    let fetchers = ["curl", "wget", "irm", "iwr", "gh", "npx", "ssh"];
    let git_fetches = [
        "clone",
        "fetch",
        "pull",
        "push",
        "ls-remote",
        "submodule",
        "remote",
    ];
    let words = || command.split(|c: char| !c.is_alphanumeric() && c != '-');
    command.contains("://")
        || words().any(|word| fetchers.contains(&word) || word == "invoke-webrequest")
        || (words().any(|word| word == "git") && words().any(|word| git_fetches.contains(&word)))
}

/// The result with its origin written in front, where only the file told.
pub(super) fn marked(tool: &str, from: &str, result: String) -> String {
    let file = matches!(
        tool,
        "read_file" | "ls" | "glob" | "search_files" | "terminal"
    ) && matches!(from, FILE | ATTACHED);
    match result.strip_prefix('{') {
        Some(rest) if file && rest.starts_with('"') && !result.starts_with(MARK) => {
            format!("{MARK}{from}\",{rest}")
        }
        _ => result,
    }
}

#[cfg(test)]
#[path = "../tests/provenance_origin.rs"]
mod tests;
