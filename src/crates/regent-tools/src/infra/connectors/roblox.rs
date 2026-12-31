//! Roblox Studio's own MCP server (create.roblox.com/docs/studio/mcp): how it
//! is started, and what may go on there without a person in Auto mode.

use super::Server;
use super::wire::Wire;
use super::words::said;
use regex::Regex;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::Duration;
use tokio::process::Command;
use tokio::sync::{Mutex, MutexGuard};

const ON_A_MAC: &str = "/Applications/RobloxStudio.app/Contents/MacOS/StudioMCP";
const PROGRAM: &str = "StudioMCP.exe";

/// Where Studio keeps itself on Windows, a folder for each version.
fn versions() -> Option<PathBuf> {
    let home = std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
    let home = home.filter(|home| cfg!(windows) && home.is_absolute())?;
    Some(home.join("Roblox").join("Versions"))
}

/// The server that came with the newest Studio here. Roblox says to start it
/// through its `mcp.bat`, which Windows refused on 2026-12-31: "The syntax of the
/// command is incorrect", its lines end the Unix way.
#[must_use]
pub fn studio() -> Option<PathBuf> {
    if cfg!(target_os = "macos") {
        return Some(PathBuf::from(ON_A_MAC)).filter(|program| program.is_file());
    }
    newest(&versions()?)
}

fn newest(versions: &Path) -> Option<PathBuf> {
    let all = versions.read_dir().ok()?.flatten();
    let all = all.map(|version| version.path().join(PROGRAM));
    all.filter_map(|program| Some((program.metadata().ok()?.modified().ok()?, program)))
        .max()
        .map(|(_, program)| program)
}

pub(super) fn is_studio(server: &Server) -> bool {
    let Some(program) = server.command.as_deref().map(Path::new) else {
        return false;
    };
    let in_a_version = || {
        program.file_name().is_some_and(|name| name == PROGRAM)
            && program.parent().and_then(Path::parent) == versions().as_deref()
    };
    server.url.is_none()
        && server.args.is_empty()
        && (cfg!(target_os = "macos") && program == Path::new(ON_A_MAC)
            || versions().is_some() && in_a_version())
}

/// What to start for `server`: Studio updates itself about once a week, into a
/// new folder, and the owner shouldn't have to connect it again.
pub(super) fn current(server: &Server) -> Option<PathBuf> {
    is_studio(server).then(studio).flatten()
}

/// Studio is closed, or its switch is off: then it offers no tools.
pub(super) const CLOSED: &str = "Roblox Studio didn't answer. Open it, then click Assistant, …, Manage MCP \
    Servers, and turn on \"Enable Studio as MCP server\".";

/// It finds Studio, and the word it proves itself with, in the owner's folder:
/// without that Studio turned it away.
pub(super) fn configure(server: &Server, start: &mut Command) {
    let folders = ["LOCALAPPDATA", "HOME"].into_iter();
    if is_studio(server) {
        start.envs(folders.filter_map(|key| Some((key, std::env::var_os(key)?))));
    }
}

/// The connection to Studio stays open between calls. Studio looks for a server
/// that was started only every three seconds, and a game is many steps
/// (measured 2026-12-31). It ends with Regent.
static OPEN: Mutex<Option<Wire>> = Mutex::const_new(None);

/// One call at a time has it. `None`: not Studio, which is started for each call.
pub(super) async fn held(server: &Server) -> Option<MutexGuard<'static, Option<Wire>>> {
    match is_studio(server) {
        true => Some(OPEN.lock().await),
        false => None,
    }
}

/// Waits until the open Studio has found its server.
pub(super) async fn found(wire: &mut Wire) -> Result<(), String> {
    for look in 0..40 {
        let ask = json!({"name": "list_roblox_studios", "arguments": {}});
        let answer = wire.send(Some(100 + look), "tools/call", ask).await?;
        let said = answer["content"][0]["text"].as_str().unwrap_or_default();
        let said: Value = serde_json::from_str(said).unwrap_or_default();
        if said["studios"]
            .as_array()
            .is_some_and(|all| !all.is_empty())
        {
            return Ok(());
        }
        tokio::time::sleep(Duration::from_millis(150)).await;
    }
    Err(CLOSED.to_owned())
}

/// Studio was closed since.
pub(super) fn lost(reply: &Value) -> bool {
    reply["isError"] == true && reply.to_string().contains("No Roblox Studio")
}

/// They bring what others made or wrote. All the rest is the owner's own place,
/// or Roblox's guides, which come with Studio.
pub(super) fn from_others(tool: &str) -> bool {
    matches!(
        tool,
        "http_get" | "insert_asset" | "open_cloud_invoke" | "search_asset"
    )
}

/// They stay in the place that is open. Saving never publishes, and Studio asks
/// itself before it closes one with changes.
const STAYS: &[&str] = &[
    "auto_setup_avatar",
    "character_navigation",
    "close_place",
    "generate_animation",
    "generate_avatar",
    "generate_material",
    "generate_mesh",
    "generate_procedural_model",
    "generate_scene",
    "generate_texture",
    "open_place",
    "save_place",
    "segment_mesh",
    "start_stop_play",
    "user_keyboard_input",
    "user_mouse_input",
    "video_capture",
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
        "request_permission_change" => {
            Some("It asks Studio for more rights over your game than Regent has now.")
        }
        "submit_feedback" => Some("It sends Roblox a report about your work in Studio."),
        _ => None,
    }
}

#[cfg(test)]
#[path = "tests/roblox.rs"]
mod tests;
