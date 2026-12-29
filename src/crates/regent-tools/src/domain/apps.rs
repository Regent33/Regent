//! "Open Notepad": which installed app the words mean. A whole name only;
//! anything else, or a name two apps share, is the model's to sort out.

use super::instant::bare;
use super::settings_pages::{SETTINGS, pages};

/// An app in the computer's own list of them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct App {
    /// As the Start menu shows it.
    pub name: String,
    /// What Windows starts it by.
    pub id: String,
    /// What people call it.
    said: String,
}

/// In the Start menu, but nothing to open by voice: they change the computer.
const NOT_APPS: &[&str] = &[
    "uninstall",
    "uninstaller",
    "remove",
    "repair",
    "reset",
    "install",
    "installer",
    "setup",
    "update",
    "updater",
];
/// Left out when people say a name: "Chrome", "Edge", "Photoshop".
const MAKERS: &[&str] = &["adobe", "google", "microsoft", "mozilla", "windows"];
/// Mean something in the app they are using, or in Regent, as often as an app.
const UNCLEAR: &[&str] = &["camera", "regent", "settings"];
const ALSO: &[(&str, &str)] = &[
    ("vs code", "visual studio code"),
    ("vscode", "visual studio code"),
    ("explorer", "file explorer"),
    ("calc", "calculator"),
    ("wi-fi settings", "wifi settings"),
    ("colour settings", "color settings"),
    ("notifications settings", "notification settings"),
    ("printers settings", "printer settings"),
    ("privacy and security settings", "privacy settings"),
    ("network and internet settings", "network settings"),
    ("notepad plus plus", "notepad++"),
];

/// Holding Ctrl or Alt while these start asks for something else: Office
/// offers its safe mode, Adobe's apps forget their settings.
const MIND_HELD_KEYS: &[&str] = &[
    "access",
    "adobe",
    "excel",
    "onenote",
    "outlook",
    "powerpoint",
    "project",
    "publisher",
    "visio",
    "word",
];

fn words(name: &str) -> Vec<String> {
    name.split_whitespace()
        .map(bare)
        .filter(|w| !w.is_empty())
        .collect()
}

/// `name` as people say it: no maker in front, no year behind.
fn spoken(name: &str) -> String {
    let mut words = words(name);
    if words.len() > 1 && ["the", "my"].contains(&words[0].as_str()) {
        words.remove(0);
    }
    if words.len() > 1 && MAKERS.contains(&words[0].as_str()) {
        words.remove(0);
    }
    let year = |w: &String| w.len() == 4 && w.starts_with("20") && w.parse::<u16>().is_ok();
    if words.len() > 1 && words.last().is_some_and(year) {
        words.pop();
    }
    words.join(" ")
}

impl App {
    /// `None` for an entry that isn't an app to open.
    #[must_use]
    pub fn listed(name: &str, id: &str) -> Option<Self> {
        let said = spoken(name);
        let not_one = words(name).iter().any(|w| NOT_APPS.contains(&w.as_str()));
        (!said.is_empty() && !id.trim().is_empty() && !not_one).then(|| Self {
            name: name.trim().to_owned(),
            id: id.trim().to_owned(),
            said,
        })
    }

    /// The pages of Windows' own Settings, opened as an app is.
    pub(crate) fn settings() -> impl Iterator<Item = Self> {
        pages().map(|(name, id)| Self {
            said: spoken(&name),
            name,
            id,
        })
    }

    /// Whether it can start while the user holds Ctrl + Alt to talk.
    #[must_use]
    pub fn opens_with_keys_held(&self) -> bool {
        !words(&self.name)
            .iter()
            .any(|w| MIND_HELD_KEYS.contains(&w.as_str()))
    }
}

/// `name` as an app is listed: no maker, and "vs code" in full.
pub(super) fn called(name: &str) -> String {
    let said = spoken(name);
    let full = ALSO.iter().find(|(also, _)| *also == said);
    full.map_or(said, |(_, name)| (*name).to_owned())
}

/// The app `name` is, when exactly one is called that.
#[must_use]
pub fn named<'a>(name: &str, apps: &'a [App]) -> Option<&'a App> {
    // A page of Settings by its address, as Windows and models name it.
    let page = name.trim().to_ascii_lowercase();
    if page.starts_with(SETTINGS) {
        return apps.iter().find(|app| app.id == page);
    }
    let said = called(name);
    let mut same = apps.iter().filter(|app| app.said == said);
    let app = same.next()?;
    same.next().is_none().then_some(app)
}

/// The app that `said` (lower case, politeness already off) asks to open.
#[must_use]
pub fn asked_to_open<'a>(said: &str, apps: &'a [App]) -> Option<&'a App> {
    let name = ["open up ", "open ", "launch ", "start "]
        .iter()
        .find_map(|verb| said.strip_prefix(verb))?;
    let name = name.strip_suffix(" app").unwrap_or(name);
    if UNCLEAR.contains(&name) {
        return None;
    }
    named(name, apps)
}

#[cfg(test)]
#[path = "tests/apps.rs"]
mod tests;
