//! Everyday spoken commands that need no model: "scroll down", "next tab",
//! "go back". Whole phrases only, in English. Anything else, however close,
//! is the model's to answer.

use super::apps::{App, asked_to_open};
use super::sites::asked_to_visit;
use super::{instant_around, instant_hands, instant_keys, instant_named};
use serde_json::{Value, json};

#[derive(Debug, Clone, PartialEq)]
pub struct InstantCommand {
    /// What does it, and with what.
    pub tool: &'static str,
    pub args: Value,
    /// What the user reads once it is done.
    pub said: String,
    /// Right after Regent did something the words may be about that instead:
    /// "undo" the file it moved, "zoom in" on the picture it showed.
    pub unclear: bool,
}

const UNCLEAR: &[&str] = &[
    "ctrl+z",
    "ctrl+y",
    "alt+left",
    "alt+right",
    "ctrl+add",
    "ctrl+subtract",
    "ctrl+0",
];

/// Said around a command without changing it.
pub(super) const BEFORE: &[&str] = &[
    "hey",
    "ok",
    "okay",
    "regent",
    "please",
    "now",
    "just",
    "can you",
    "could you",
    "would you",
];
const AFTER: &[&str] = &["please", "now", "for me", "regent", "thanks", "thank you"];

const BROWSERS: &[&str] = &[
    "arc",
    "brave",
    "chrome",
    "chromium",
    "firefox",
    "librewolf",
    "msedge",
    "opera",
    "vivaldi",
    "waterfox",
    "zen",
];
/// Here Ctrl + Z suspends a program and Ctrl + Home eats the line.
const TERMINALS: &[&str] = &[
    "alacritty",
    "cmd",
    "conhost",
    "mintty",
    "openconsole",
    "powershell",
    "putty",
    "pwsh",
    "wezterm-gui",
    "windowsterminal",
];

/// Both take a process name, in lower case.
pub(crate) fn is_browser(app: &str) -> bool {
    BROWSERS.contains(&app)
}

pub(crate) fn is_terminal(app: &str) -> bool {
    TERMINALS.contains(&app)
}

/// The command `heard` is, in the app in `front` (its process name).
#[must_use]
pub fn instant_command(heard: &str, front: &str) -> Option<InstantCommand> {
    let said = plain(heard);
    let front = front.to_lowercase();
    if let Some(command) = instant_anywhere(heard) {
        return Some(command);
    }
    if let Some(command) = instant_keys::scroll(&said) {
        return Some(command);
    }
    if is_terminal(&front) {
        return None;
    }
    let in_browser = is_browser(&front);
    let known = anywhere(&said).or_else(|| in_browser.then(|| browser(&said)).flatten());
    let Some((keys, done)) = known else {
        return instant_keys::text(heard)
            .or_else(|| instant_keys::key(&said, &front))
            .or_else(|| instant_hands::by_hand(&said))
            .or_else(|| instant_named::on_a_name(&said));
    };
    let args = json!({"action": "key", "keys": keys});
    let mut command = instant_named::command(args, done.to_owned())?;
    command.unclear = UNCLEAR.contains(&keys);
    Some(command)
}

/// A command that doesn't depend on what is in front: a window by its name,
/// the volume.
#[must_use]
pub fn instant_anywhere(heard: &str) -> Option<InstantCommand> {
    let said = plain(heard);
    // The next tab is a place, not a name.
    if browser(&said).is_some() || anywhere(&said).is_some() {
        return None;
    }
    instant_keys::everywhere(&said)
        .or_else(|| instant_around::anywhere(&said))
        .or_else(|| instant_named::on_a_window(&said))
}

/// "Open Notepad", "go to YouTube": one installed app or one everyday website
/// and nothing more. Whatever is in front, as it doesn't matter there.
#[must_use]
pub fn opening(heard: &str, apps: &[App]) -> Option<InstantCommand> {
    opened(&plain(heard), apps, |_| true)
}

/// [`opening`], while they still hold the keys they talk on.
#[must_use]
pub fn opening_early(heard: &str, apps: &[App]) -> Option<InstantCommand> {
    opened(&plain(heard), apps, App::opens_with_keys_held)
}

/// An installed app comes before the website of the same name.
fn opened(said: &str, apps: &[App], can: impl Fn(&App) -> bool) -> Option<InstantCommand> {
    let site = asked_to_visit(said);
    // The app that is only called Maps isn't "Google Maps".
    let app = asked_to_open(said, apps)
        .filter(|app| site.is_none_or(|(name, _)| name.eq_ignore_ascii_case(&app.name)));
    match app {
        Some(app) => can(app).then(|| open(app)),
        None => site.map(|(name, address)| InstantCommand {
            tool: "open_url",
            args: json!({"target": format!("https://{address}")}),
            said: format!("Opening {name}."),
            unclear: false,
        }),
    }
}

fn open(app: &App) -> InstantCommand {
    InstantCommand {
        tool: "computer_use",
        args: json!({"action": "open", "name": app.name, "look": false}),
        said: format!("Opening {}.", app.name),
        unclear: false,
    }
}

/// One word as it is compared: lowercase, no punctuation around it. "Notepad++"
/// keeps its plus signs: it isn't Notepad.
pub(super) fn bare(word: &str) -> String {
    word.trim_matches(|c: char| !c.is_alphanumeric() && c != '+')
        .to_lowercase()
        .replace('’', "'")
}

/// The bare command: lowercase, no punctuation, "the" or politeness.
fn plain(heard: &str) -> String {
    let words: Vec<String> = heard
        .split_whitespace()
        .map(bare)
        .filter(|w| !w.is_empty() && w != "the")
        .collect();
    let mut said = words.join(" ");
    while let Some(rest) = BEFORE
        .iter()
        .find_map(|b| said.strip_prefix(b)?.strip_prefix(' '))
    {
        said = rest.to_owned();
    }
    while let Some(rest) = AFTER
        .iter()
        .find_map(|a| said.strip_suffix(a)?.strip_suffix(' '))
    {
        said = rest.to_owned();
    }
    said
}

/// Keys that mean the same in every app with a page or a document.
fn anywhere(said: &str) -> Option<(&'static str, &'static str)> {
    Some(match said {
        "page down" => ("pagedown", "One page down."),
        "page up" => ("pageup", "One page up."),
        "go to top" | "scroll to top" | "go to top of page" | "scroll to top of page" => {
            ("ctrl+home", "At the top.")
        }
        "go to bottom"
        | "scroll to bottom"
        | "go to bottom of page"
        | "scroll to bottom of page" => ("ctrl+end", "At the bottom."),
        // Not "undo that": what "that" is takes knowing the conversation.
        "undo" => ("ctrl+z", "Undone."),
        "redo" => ("ctrl+y", "Redone."),
        _ => return None,
    })
}

/// Keys that mean this in a browser and something else elsewhere: F5 starts
/// debugging in an editor.
fn browser(said: &str) -> Option<(&'static str, &'static str)> {
    Some(match said {
        "next tab" | "go to next tab" | "switch to next tab" => ("ctrl+tab", "Next tab."),
        "previous tab" | "go to previous tab" | "switch to previous tab" => {
            ("ctrl+shift+tab", "Previous tab.")
        }
        "new tab" | "open a new tab" | "open new tab" => ("ctrl+t", "New tab."),
        "go back" | "go back a page" | "go back one page" => ("alt+left", "Went back."),
        "go forward" | "go forward a page" | "go forward one page" => {
            ("alt+right", "Went forward.")
        }
        "reload" | "refresh" | "reload page" | "refresh page" | "reload this page"
        | "refresh this page" => ("f5", "Reloaded."),
        "zoom in" => ("ctrl+add", "Zoomed in."),
        "zoom out" => ("ctrl+subtract", "Zoomed out."),
        "reset zoom" => ("ctrl+0", "Zoom reset."),
        _ => return None,
    })
}

#[cfg(test)]
#[path = "tests/instant.rs"]
mod tests;
