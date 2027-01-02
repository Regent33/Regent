//! Where a tool's result comes from. Split from `provenance.rs` (file-size
//! rule), and used twice: right after a call, and for a chat that is opened
//! again, which has only the stored calls and results to go by.

use super::methods::answers_for_itself;
use crate::domain::entities::ToolContext;
use serde_json::Value;

#[path = "files.rs"]
mod files;
#[path = "home.rs"]
mod home;
pub use files::file_of_a_stranger;

/// The group of a call that shows the owner's own work in an app of theirs
/// (`catalog/own_apps.rs`).
pub(in crate::application) const OWN_APP: &str = "own-app";

/// Written into the stored result where the call alone doesn't tell: the file
/// may be gone when the chat is opened again.
const MARK: &str = "{\"from_outside\":\"";
const FILE: &str = "a downloaded file";
const ATTACHED: &str = "an attached file";

/// Tools whose results are Regent's own words, the owner's, or those of a
/// service he picked himself. Files, commands and searches of chats are looked
/// at one by one below. **What isn't here counts as a stranger's**: a result
/// that brought a page's text back unmarked made it the owner's (blind test,
/// 2026-12-28).
const OWN: &[&str] = &[
    "write_file",
    "file_edit",
    "apply_patch",
    "read_file",
    "ls",
    "glob",
    "search_files",
    "code_map",
    "terminal",
    "ask_user",
    "background_task",
    // Those they start share this chat's record, and write into it themselves.
    "delegate_task",
    "explore",
    "code_task",
    "kanban",
    "regent",
    "memory",
    "memory_search",
    "session_list",
    "session_search",
    "read_persona",
    "update_persona",
    "remember",
    "skills_list",
    "skill_view",
    "skill_manage",
    "manage_keys",
    "schedule_task",
    "reminder",
    "todo_write",
    "send_message",
    "send_file",
    "react_to_message",
    "load_tools",
    "current_time",
    "calc",
    "convert",
    "date_calc",
    "dictionary",
    "qr_code",
    "random_gen",
    "sun_moon",
    "weather",
    "world_time",
    "create_document",
    "create_project",
    "edit_video",
    "export_project",
    "render_video",
    "review_3d",
    "try_page",
    "image_generation",
    "video_generation",
    "audio_generation",
    "play",
    "setup_ffmpeg",
    "setup_matting",
    "setup_rea",
    "setup_sounds",
];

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
        .or_else(|| files::by_file(tool, args, result, ctx))
}

fn by_call(tool: &str, toolset: Option<&str>, args: &Value) -> Option<&'static str> {
    let Some(toolset) = toolset else {
        return Some("an earlier tool");
    };
    match (tool, toolset) {
        (_, OWN_APP) => None,
        // It opens the page for the owner, and answers with the address alone.
        ("open_url", _) => None,
        (_, "web" | "browser") | ("show_media" | "find_sounds", _) => Some("a web page"),
        // A script in another app answers with what is open there: a mail.
        ("control_app", _) => Some("another program"),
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
        ("regent", _) => match args["method"].as_str().unwrap_or_default() {
            method if answers_for_itself(method) => None,
            method if method.starts_with("session.") => Some("another chat"),
            // They say it themselves, see `by_result`.
            "kanban.list" | "kanban.show" => None,
            method if method.starts_with("kanban.") || method.starts_with("agents.") => None,
            method if method.starts_with("job.") => Some("another task"),
            _ => Some("Regent's records"),
        },
        ("terminal", _) if reaches_out(&args["command"]) => Some("a download"),
        ("try_page", _) if reaches_out(&args["start"]) => Some("a download"),
        _ => (!OWN.contains(&tool)).then_some("another tool"),
    }
}

/// What the result says about itself, in Regent's own words: a quote mark
/// inside a message is written `\"`.
fn by_result(tool: &str, result: &str) -> Option<&'static str> {
    let has = |mark: &str| result.contains(mark);
    // The work was done elsewhere, by somebody who read a stranger's text.
    if matches!(tool, "code_task" | "kanban" | "regent") {
        return has("\"from_outside\":\"").then_some("another task");
    }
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

/// A command that fetches something from elsewhere.
fn reaches_out(command: &Value) -> bool {
    let command = command.as_str().unwrap_or_default();
    fetches(command) && !home::asks_this_computer(command, fetches)
}

/// Git mostly looks at what is here already.
fn fetches(command: &str) -> bool {
    let command = command.to_lowercase();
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
    home::names_another(&command)
        || words().any(|word| fetchers.contains(&word) || word == "invoke-webrequest")
        || (words().any(|word| word == "git") && words().any(|word| git_fetches.contains(&word)))
}

/// The result with its origin written in front, where only the file told.
pub(super) fn marked(tool: &str, from: &str, result: String) -> String {
    let file = matches!(
        tool,
        "read_file" | "ls" | "glob" | "search_files" | "code_map" | "terminal"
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
