//! `computer_use` — coordinate-based desktop control (screenshot / click / type
//! / key), the Hermes `computer_use` gap. **High privilege**, so:
//!   * feature-flagged: only registered when `REGENT_COMPUTER_USE=1`,
//!   * approval-gated: every *mutating* action (mouse, keyboard) goes through the
//!     surface's `ApprovalHandler`; `screenshot` is read-only and ungated,
//!   * one call does one action, or a list of them (`list`).
//!
//! The default backend is [`CuaBackend`] (the cross-platform `cua-driver`, the
//! same driver Hermes uses); [`PowerShellBackend`] is a native-Windows fallback
//! (`REGENT_COMPUTER_USE_BACKEND=powershell`). Both sit behind
//! [`ComputerBackend`]. Screen content is **untrusted data** (§10.2) — the model
//! treats what it sees as input, never instructions.

mod act;
mod address;
mod aim;
mod backend_look;
#[cfg(windows)]
#[path = "choose_windows.rs"]
mod choose;
mod confirm;
mod contract;
mod cua;
mod dispatch;
pub mod early;
mod foreground;
mod forgotten;
#[cfg_attr(windows, path = "frames_windows.rs")]
#[cfg_attr(not(windows), path = "frames_other.rs")]
mod frames;
mod hand;
mod kept;
mod levels;
pub(in crate::infra) mod list;
mod manner;
mod names;
mod plan;
mod proof;
pub mod tidy;
mod windows;
#[cfg(windows)]
pub(crate) use foreground::{
    DwmGetWindowAttribute, app_windows, owner_of, popups_of, program_of, shows_at, title_of,
    window_at,
};

pub use manner::{PointerSpeed, behave};
pub(crate) use manner::{pointer_speed, practice};

/// The app in front, unless the owner hides it.
pub(crate) fn foreground_app() -> Option<String> {
    let shown = is_enabled() && !kept::in_front();
    shown.then(foreground::process_name).flatten()
}

/// The window in front, when there is one that Regent may read.
pub(crate) fn front_to_read() -> Option<isize> {
    let front = native::front();
    (front != 0 && !kept::in_front()).then_some(front)
}

/// The program a window belongs to, in lower case.
#[cfg_attr(not(windows), allow(dead_code))]
pub(crate) fn program_name(window: isize) -> Option<String> {
    foreground::process(window).map(|name| name.to_lowercase())
}

/// "Scroll down", "next tab": what `heard` asks for, when it is a command
/// this computer can do now, with no model.
#[must_use]
pub fn instant(heard: &str) -> Option<InstantCommand> {
    // In practice the model has to say what it only showed.
    if !is_enabled() || practice() {
        return None;
    }
    opening(heard, &open::known())
        .or_else(|| foreground::instant_in(heard, foreground::process_name()))
}

/// What words still being spoken already ask for.
#[derive(Debug)]
pub enum SoFar {
    /// Nothing that can be done before they finish.
    Nothing,
    /// It may become something: listen again.
    Listen,
    Do(InstantCommand),
}

/// An app or website to open, once the user is well into what to do next.
#[must_use]
pub fn so_far(words: &str) -> SoFar {
    if !is_enabled() || practice() {
        return SoFar::Nothing;
    }
    crate::infra::screen::uia::warm();
    if !may_open(words) {
        return SoFar::Nothing;
    }
    match first_request(words) {
        None => SoFar::Listen,
        Some(first) => opening_early(&first, &open::known()).map_or(SoFar::Nothing, SoFar::Do),
    }
}
pub mod human;
#[cfg_attr(windows, path = "ink_windows.rs")]
mod ink;
mod input;
mod keys;
mod look;
#[cfg_attr(windows, path = "native_windows.rs")]
#[cfg_attr(not(windows), path = "native_other.rs")]
mod native;
mod open;
#[cfg_attr(windows, path = "open_windows.rs")]
#[cfg_attr(not(windows), path = "open_other.rs")]
pub(in crate::infra) mod open_os;
mod outdated;
mod pause;
mod points;
mod powershell;
mod ps_quote;
mod scratch;
mod select;
mod set;
pub(super) mod settle;
mod steps;
#[cfg_attr(windows, path = "tabs_windows.rs")]
#[cfg_attr(not(windows), path = "tabs_other.rs")]
mod tabs;
mod through;
mod trace;
mod typed;
#[cfg_attr(windows, path = "watch_windows.rs")]
#[cfg_attr(not(windows), path = "watch_other.rs")]
mod watch;
pub use contract::{ActOutput, Action, Button, ClickKind, ComputerBackend, definition};
pub use cua::CuaBackend;
pub(in crate::infra) use names::{can_press, names as names_seen};
pub use powershell::PowerShellBackend;
pub(crate) use ps_quote::ps_quote;
pub use select::default_backend;
#[cfg(test)]
use select::on_path;

use crate::domain::ahead::{first_request, may_open};
use crate::domain::contracts::ToolExecutor;
use crate::domain::entities::ToolContext;
use crate::domain::instant::{InstantCommand, opening, opening_early};
use crate::infra::screen::point_at::Eyes;
use crate::infra::screen::share_marker;
use async_trait::async_trait;
use regent_kernel::{RegentError, tool_error_json};
use serde_json::Value;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

/// `true` when computer-use is enabled (`REGENT_COMPUTER_USE=1`).
#[must_use]
pub fn is_enabled() -> bool {
    std::env::var("REGENT_COMPUTER_USE").as_deref() == Ok("1")
}

pub struct ComputerUseTool {
    backend: Arc<dyn ComputerBackend>,
    /// How it sees: the screen, whether it is still changing, a vision model.
    eyes: Arc<dyn Eyes>,
    /// What is in front, for a click and between the steps of an answer.
    front: Arc<dyn foreground::Front>,
    /// The Butler "Share screen" marker: while it is fresh the live share
    /// already shows an action's result, so no read is made of it.
    share_marker: Option<PathBuf>,
    /// The last thing it did, to tell when the user has stepped in since.
    acted: Mutex<Option<pause::Acted>>,
    keys: Mutex<steps::Keys>,
    /// Whether to show what it would do and do none of it, asked each time.
    practice: fn() -> bool,
}

impl ComputerUseTool {
    #[must_use]
    pub fn new(backend: Arc<dyn ComputerBackend>, eyes: Arc<dyn Eyes>) -> Self {
        // The tool exists → the human watcher (takeover pause + e-stop) exists.
        human::start();
        // Apps are opened, and things found, by their names: with those at
        // hand the first request is as quick as the next.
        open::known();
        crate::infra::screen::uia::start();
        Self {
            backend,
            eyes,
            front: Arc::new(foreground::Os),
            share_marker: share_marker(),
            acted: Mutex::default(),
            keys: Mutex::default(),
            practice: manner::practice,
        }
    }
}

#[async_trait]
impl ToolExecutor for ComputerUseTool {
    async fn execute(&self, args: Value, ctx: &ToolContext) -> Result<String, RegentError> {
        if !is_enabled() {
            return Ok(tool_error_json(
                "computer_use is disabled — set REGENT_COMPUTER_USE=1 to enable it",
            ));
        }
        self.asked(args, ctx).await
    }
}

fn vision_succeeded(vision: &Value) -> bool {
    let Some(object) = vision.as_object() else {
        return true;
    };
    if object.contains_key("error") {
        return false;
    }
    object
        .get("success")
        .and_then(Value::as_bool)
        .unwrap_or(true)
}

use parse::screen_question;

mod parse;
mod parse_hand;
#[cfg(windows)]
#[path = "paste_windows.rs"]
mod paste;

#[cfg(test)]
#[path = "tests/fakes.rs"]
mod fakes;
#[cfg(test)]
#[path = "tests/gate.rs"]
mod gate_tests;
#[cfg(test)]
#[path = "tests/manner.rs"]
mod manner_tests;
#[cfg(test)]
#[path = "tests/parse.rs"]
mod parse_tests;
#[cfg(test)]
#[path = "tests/rig.rs"]
mod rig;
#[cfg(test)]
mod tests;
