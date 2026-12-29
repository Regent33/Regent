//! What cannot be taken back once it is done on the screen: sending,
//! deleting, paying, giving a password, closing unsaved work, running a
//! command that can do damage. Judged by plain rules from the name of the
//! thing pressed and the app it is in, so no text on the screen can argue.
//!
//! ponytail: English names only, and a button that tells nothing ("OK", an
//! icon without a name) is not asked about. More languages are more words.

use super::guard::detect_dangerous_command;
use super::instant::{is_browser, is_terminal};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Final {
    Send,
    Delete,
    Pay,
    Password,
    Unsaved,
    Command,
}

impl Final {
    /// Why it is asked about, on the card.
    #[must_use]
    pub fn why(self) -> &'static str {
        match self {
            Self::Send => "this sends or publishes something",
            Self::Delete => "this deletes something",
            Self::Pay => "this spends money",
            Self::Password => "this types into a password field",
            Self::Unsaved => "this closes work that isn't saved",
            Self::Command => "this runs a command that can do damage",
        }
    }
}

/// Where keys go. `None` around it: it couldn't be told.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Focus {
    /// The name of the button that Enter would press, if a button has focus.
    pub button: Option<String>,
    /// A box to write in.
    pub text: bool,
    pub password: bool,
}

/// The window in front.
#[derive(Debug, Clone, Default)]
pub struct Place {
    /// Its program's name, without the extension.
    pub app: String,
    pub title: String,
    pub focus: Option<Focus>,
}

/// What a button's name starts with. The first that fits counts, so "Don't
/// save" and "Send money" come before "send".
const NAMES: &[(Final, &str)] = &[
    (
        Final::Unsaved,
        "don't save|do not save|discard|close without saving|leave without saving|\
         exit without saving|quit without saving",
    ),
    (
        Final::Pay,
        "pay|buy|purchase|place order|place your order|order now|confirm order|\
         confirm purchase|confirm payment|confirm and pay|complete order|complete purchase|\
         send money|send payment|transfer|donate",
    ),
    (
        Final::Delete,
        "delete|permanently delete|remove|erase|wipe|uninstall|empty trash|empty bin|\
         empty recycle bin|move to trash|move to bin|move to recycle bin|factory reset|\
         reset this pc|clear all|clear data|clear history|clear browsing data|deactivate|\
         close account|unfriend|leave server|leave group",
    ),
    (
        Final::Send,
        "send|submit|publish|tweet|post now|post all|share now",
    ),
];
/// These send only when they are the whole name: "Post 3 of 12" is a place.
const ALONE: &[&str] = &["post"];
/// These send once something is written; before that they open the box.
const ONCE_WRITTEN: &[&str] = &["reply", "comment"];
/// Longer than this it is something to read, not a button.
const MAX_WORDS: usize = 6;

/// Programs, and words in a browser tab's title, where Enter sends.
const CHATS: &[&str] = &[
    "whatsapp",
    "telegram",
    "discord",
    "slack",
    "teams",
    "ms-teams",
    "signal",
    "messenger",
    "viber",
    "skype",
    "wechat",
    "weixin",
    "element",
    "instagram",
];
const MAIL: &[&str] = &["outlook", "olk", "thunderbird", "hxoutlook"];
/// Programs where the Delete key deletes files or messages. Elsewhere it edits
/// a document, which can be undone.
const KEEPERS: &[&str] = &["explorer", "photos"];

fn words(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_alphanumeric() && !"'’-".contains(c))
        .map(|w| w.replace('’', "'").to_lowercase())
        .filter(|w| !w.is_empty())
        .collect()
}

fn starts(words: &[String], phrase: &str) -> bool {
    let mut words = words.iter();
    phrase
        .split(' ')
        .all(|p| words.next().is_some_and(|w| w == p))
}

/// What pressing the thing called `name` does for good.
#[must_use]
pub fn pressed(name: &str, focus: Option<&Focus>) -> Option<Final> {
    let words = words(name);
    if words.len() > MAX_WORDS {
        return None;
    }
    let whole = words.join(" ");
    let writing = focus.is_some_and(|f| f.text);
    if ALONE.contains(&whole.as_str()) || (writing && ONCE_WRITTEN.contains(&whole.as_str())) {
        return Some(Final::Send);
    }
    named(&words)
}

fn named(words: &[String]) -> Option<Final> {
    let fits = |(_, names): &&(Final, &str)| names.split('|').any(|name| starts(words, name));
    NAMES.iter().find(fits).map(|(what, _)| *what)
}

/// The same for the model's own description of it ("the blue Send button at
/// the bottom"), for where the screen gives no name.
#[must_use]
pub fn described(target: &str) -> Option<Final> {
    const PLACES: &[&str] = &[
        "in", "at", "on", "of", "next", "near", "under", "below", "above", "beside", "from",
        "with", "that", "where", "which", "for",
    ];
    const KINDS: &[&str] = &["button", "icon", "link", "option", "item", "menu", "key"];
    let mut words = words(target);
    let place = words.iter().position(|w| PLACES.contains(&w.as_str()));
    words.truncate(place.unwrap_or(words.len()));
    while words.last().is_some_and(|w| KINDS.contains(&w.as_str())) {
        words.pop();
    }
    if words
        .first()
        .is_some_and(|w| ["the", "a", "an"].contains(&w.as_str()))
    {
        words.remove(0);
    }
    // A word or two may come before it: "blue Send". Not before "post",
    // which is a thing as often as a button: "the first post".
    let after = |skip: usize| named(&words[skip..]);
    pressed(&words.join(" "), None).or_else(|| (1..words.len().min(3)).find_map(after))
}

/// What dropping something on `name` does for good.
#[must_use]
pub fn dropped_on(name: &str) -> Option<Final> {
    let words = words(name).join(" ");
    let bins = ["recycle bin", "trash", "bin"];
    let bin = bins
        .iter()
        .any(|bin| words == *bin || words.starts_with(&format!("{bin} ")));
    bin.then_some(Final::Delete)
}

/// What a key combination does for good, sent to `place`.
#[must_use]
pub fn keyed(combo: &str, place: &Place) -> Option<Final> {
    let combo: String = combo.split_whitespace().collect::<String>().to_lowercase();
    let combo = combo.replace("return", "enter").replace("control", "ctrl");
    let combo = combo.replace("cmd", "ctrl").replace("command", "ctrl");
    let app = place.app.to_lowercase();
    let focus = place.focus.as_ref();
    let writing = focus.is_some_and(|f| f.text);
    let is = |list: &[&str]| list.contains(&app.as_str());
    match combo.as_str() {
        "enter" | "space" if focus.is_some_and(|f| f.button.is_some()) => {
            pressed(focus?.button.as_deref()?, focus)
        }
        "enter" => (is(CHATS) || chat_in_tab(&app, &place.title)).then_some(Final::Send),
        "ctrl+enter" => (is(CHATS) || is(MAIL) || is_browser(&app)).then_some(Final::Send),
        "alt+s" => is(MAIL).then_some(Final::Send),
        "delete" | "del" | "shift+delete" | "shift+del" => {
            (!writing && (is(KEEPERS) || is(MAIL) || is_browser(&app))).then_some(Final::Delete)
        }
        "ctrl+d" => (!writing && is(KEEPERS)).then_some(Final::Delete),
        "ctrl+f4" => closed(&place.title),
        _ => None,
    }
}

fn chat_in_tab(app: &str, title: &str) -> bool {
    is_browser(app) && words(title).iter().any(|w| CHATS.contains(&w.as_str()))
}

/// What typing `text` into `place` does for good.
#[must_use]
pub fn typed(text: &str, place: &Place) -> Option<Final> {
    if place.focus.as_ref().is_some_and(|f| f.password) {
        return Some(Final::Password);
    }
    if is_terminal(&place.app.to_lowercase()) && detect_dangerous_command(text).is_some() {
        return Some(Final::Command);
    }
    // A line break is the Enter key.
    let enters = text.contains(['\n', '\r']);
    enters.then(|| keyed("enter", place)).flatten()
}

/// What closing the window or tab with this title does for good. Programs
/// mark unsaved work with a star or a dot at its name.
#[must_use]
pub fn closed(title: &str) -> Option<Final> {
    let starred = title
        .replace(['–', '—'], "-")
        .split(" - ")
        .any(|part| part.trim().starts_with('*') || part.trim().ends_with('*'));
    (starred || title.contains('●')).then_some(Final::Unsaved)
}

#[cfg(test)]
#[path = "tests/irreversible.rs"]
mod tests;
