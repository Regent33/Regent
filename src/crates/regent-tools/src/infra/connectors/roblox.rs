//! Roblox Studio's own MCP server (create.roblox.com/docs/studio/mcp): how it
//! is started, and what may go on there without a person in Auto mode.

use super::Server;
use super::words::said;
use regex::Regex;
use serde_json::Value;
use std::path::PathBuf;
use std::sync::OnceLock;
use tokio::process::Command;

/// How Roblox says to start it. On Windows its launcher stays where it is when
/// Studio updates itself, and the program behind it doesn't.
#[must_use]
pub fn studio() -> Option<(PathBuf, Vec<String>)> {
    if cfg!(target_os = "macos") {
        let program = "/Applications/RobloxStudio.app/Contents/MacOS/StudioMCP";
        return Some((program.into(), vec![]));
    }
    let root = |key: &str| {
        let path = std::env::var_os(key).map(PathBuf::from);
        path.filter(|path| cfg!(windows) && path.is_absolute())
    };
    let launcher = root("LOCALAPPDATA")?.join(r"Roblox\mcp.bat");
    let args = vec!["/c".to_owned(), launcher.to_str()?.to_owned()];
    Some((root("SystemRoot")?.join(r"System32\cmd.exe"), args))
}

/// Studio is closed, or its switch is off: then it offers no tools.
pub(super) const CLOSED: &str = "Roblox Studio didn't answer. Open it, then click Assistant, …, Manage MCP \
    Servers, and turn on \"Enable Studio as MCP server\".";

pub(super) fn is_studio(server: &Server) -> bool {
    studio().is_some_and(|(program, args)| {
        server.url.is_none() && server.command.as_deref() == program.to_str() && server.args == args
    })
}

/// It finds Studio, and the word it proves itself with, in the owner's folder:
/// without that Studio turned it away.
pub(super) fn configure(server: &Server, start: &mut Command) {
    let folders = ["LOCALAPPDATA", "HOME"].into_iter();
    if is_studio(server) {
        start.envs(folders.filter_map(|key| Some((key, std::env::var_os(key)?))));
    }
}

/// They only look, whether or not they say so themselves.
const LOOKS: &[&str] = &[
    "get_best_practices",
    "get_console_output",
    "get_roblox_skill",
    "get_studio_state",
    "http_get",
    "inspect_instance",
    "list_place",
    "list_roblox_skills",
    "list_roblox_studios",
    "screen_capture",
    "script_grep",
    "script_read",
    "script_search",
    "search_asset",
    "search_game_tree",
    "skill",
    "wait_job_finished",
];

pub(super) fn only_looks(server: &Server, tool: &str) -> bool {
    LOOKS.contains(&tool) && is_studio(server)
}

/// They stay in the place that is open. Saving never publishes, and Studio asks
/// itself before it closes one with changes.
const STAYS: &[&str] = &[
    "character_navigation",
    "close_place",
    "generate_animation",
    "generate_avatar",
    "generate_material",
    "generate_mesh",
    "generate_procedural_model",
    "open_place",
    "save_place",
    "start_stop_play",
    "user_keyboard_input",
    "user_mouse_input",
];

/// Services that reach the web, saved data, money, or what others made.
const BEYOND: &str = r"(?x)
    \b( HttpService | HttpGet | HttpPost | GetAsync | PostAsync | RequestAsync | GetSecret
      | DataStoreService | MemoryStoreService | MessagingService | MarketplaceService
      | TeleportService | InsertService | LoadAsset | AssetService | PublishService
      | OpenCloudService | loadstring | getfenv | setfenv )\b";

/// `Some(None)` when a step only builds or plays in the open place, `Some(why)`
/// when it may do more, `None` for any other tool.
pub(super) fn beyond_the_place(tool: &str, args: &Value) -> Option<Option<String>> {
    match tool {
        "execute_luau" | "multi_edit" => Some(more_than_building(&said(args))),
        _ => STAYS.contains(&tool).then_some(None),
    }
}

/// ponytail: a list of what isn't fine, where Blender's code has one of what is.
/// Luau can't reach files or programs, and Studio keeps the web and saved data
/// shut until the owner opens them there. What this misses stays inside that.
fn more_than_building(code: &str) -> Option<String> {
    static CHECKS: OnceLock<[Regex; 4]> = OnceLock::new();
    let [beyond, service, pieces, number] = CHECKS.get_or_init(|| {
        [
            BEYOND,
            // Asked for by its plain name, straight away.
            r#"\b(GetService|FindService)\b(\s*\(\s*("[A-Za-z0-9]+"|'[A-Za-z0-9]+')\s*\))?"#,
            r#"["']\s*\.\.\s*["']|\bgame\s*\["#,
            r"\b(\d{6,}|0[xX][0-9a-fA-F_]+)\b",
        ]
        .map(|check| Regex::new(check).expect("pattern"))
    });
    if let Some(found) = beyond.find(code) {
        return Some(found.as_str().to_owned());
    }
    if service.captures_iter(code).any(|c| c.get(2).is_none()) {
        return Some("a service it doesn't name".to_owned());
    }
    if pieces.is_match(code) {
        return Some("a name put together from pieces".to_owned());
    }
    // `require(123456)` runs what a stranger published.
    (code.contains("require") && number.is_match(code)).then(|| "a module from outside".to_owned())
}

/// What a person answers each time, also in Auto mode and with "use without
/// asking".
pub(super) fn always(tool: &str, args: &Value) -> Option<&'static str> {
    match tool {
        "open_cloud_invoke" if args["method"] != "GET" => {
            Some("It can spend Robux, publish, or change a live game and its players.")
        }
        "submit_feedback" => Some("It sends Roblox a report about your work in Studio."),
        _ => None,
    }
}

#[cfg(test)]
#[path = "tests/roblox.rs"]
mod tests;
