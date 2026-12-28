//! Commands that name something: "click Save", "switch to Chrome", "close this
//! tab", "where is Export". The words only say what is wanted. Whether it is
//! there, once and plain to see, is found out on the screen (`sure`); when it
//! isn't, nothing is done and the model gets them.

use super::instant::InstantCommand;
use super::named::says_its_kind;
use serde_json::{Value, json};

/// A command that is only done when there is no doubt what it means.
pub(super) fn command(args: Value, said: String) -> Option<InstantCommand> {
    let mut args = args;
    args["sure"] = json!(true);
    args["look"] = json!(false);
    Some(InstantCommand {
        tool: "computer_use",
        args,
        said,
        unclear: false,
    })
}

/// Leaves out what isn't given.
pub(super) fn strip(args: &mut Value) {
    if let Some(args) = args.as_object_mut() {
        args.retain(|_, v| !v.is_null() && v != "");
    }
}

/// What a click is called, longest first.
const CLICKS: &[(&str, &str, &str)] = &[
    ("double click on ", "double_click", "Double-clicked"),
    ("double click ", "double_click", "Double-clicked"),
    ("right click on ", "right_click", "Right-clicked"),
    ("right click ", "right_click", "Right-clicked"),
    ("click on ", "click", "Clicked"),
    ("click ", "click", "Clicked"),
    ("tap on ", "click", "Clicked"),
    ("tap ", "click", "Clicked"),
    ("press on ", "click", "Clicked"),
    ("press ", "click", "Clicked"),
    ("push ", "click", "Clicked"),
    ("hit ", "click", "Clicked"),
];
const WHERE: &[&str] = &["where is ", "where's ", "point to ", "point at "];
/// Longer than this it is a description, and no name on a button.
const LONGEST_NAME: usize = 6;
/// Not a name: which one is meant takes knowing what was said before.
const NOT_NAMES: &[&str] = &[
    "a",
    "an",
    "it",
    "its",
    "this",
    "that",
    "here",
    "there",
    "them",
    "these",
    "those",
    "one",
    "something",
    "anything",
    "everything",
    "me",
    "my",
    "you",
    "your",
    "again",
];
/// Nor these for a window or a tab: places in a page, and in a talk.
const NOT_WINDOWS: &[&str] = &[
    "first",
    "second",
    "third",
    "last",
    "next",
    "previous",
    "new",
    "other",
    "what",
    "where",
    "when",
    "how",
    "who",
    "page",
    "line",
    "top",
    "bottom",
    "start",
    "beginning",
    "end",
    "work",
    "sleep",
];

/// "Click Save", "press the Export button", "where is the Layout tab".
/// `said`: lower case, politeness and "the" already off.
pub(super) fn on_a_name(said: &str) -> Option<InstantCommand> {
    let said = said.replacen("double-click", "double click", 1);
    let said = said.replacen("right-click", "right click", 1);
    if let Some((name, action, done)) = CLICKS
        .iter()
        .find_map(|(words, action, done)| Some((said.strip_prefix(words)?, action, done)))
    {
        let args = json!({"action": action, "target": a_name(name)?});
        return command(args, format!("{done} {name}."));
    }
    let name = WHERE.iter().find_map(|words| said.strip_prefix(words))?;
    // "Where is Paris" is most likely no button: a short look has to do.
    let short = !says_its_kind(name);
    let args = json!({"action": "show", "target": a_name(name)?, "short": short});
    command(args, "Here it is.".into())
}

pub(super) fn a_name(name: &str) -> Option<&str> {
    let words: Vec<&str> = name.split(' ').collect();
    let named = words.len() <= LONGEST_NAME && !words[0].is_empty();
    (named && !NOT_NAMES.contains(&words[0])).then_some(name)
}

/// The name of an app, a page or a tab.
pub(super) fn a_window(name: &str) -> Option<&str> {
    let words: Vec<&str> = a_name(name)?.split(' ').collect();
    (words.len() <= 4 && !NOT_WINDOWS.contains(&words[0])).then_some(name)
}

/// "Switch to Chrome", "close this tab", "maximize the window", "close Word".
pub(super) fn on_a_window(said: &str) -> Option<InstantCommand> {
    const THIS: &[&str] = &["", "this ", "that ", "current ", "this current "];
    let this = |verb: &str, thing: &str| {
        THIS.iter()
            .any(|this| said.strip_prefix(verb) == Some(&format!(" {this}{thing}")))
    };
    if this("close", "tab") {
        return command(json!({"action": "close_tab"}), "Closed the tab.".into());
    }
    if this("close", "window") {
        return command(
            json!({"action": "close_window"}),
            "Closed the window.".into(),
        );
    }
    for (verb, action, done) in [
        ("maximize", "maximize", "Maximized."),
        ("maximise", "maximize", "Maximized."),
        ("minimize", "minimize", "Minimized."),
        ("minimise", "minimize", "Minimized."),
    ] {
        if said == verb || this(verb, "window") {
            return command(json!({"action": action}), done.into());
        }
    }
    let to = ["switch to ", "switch over to ", "go to ", "go back to "];
    if let Some(name) = to.iter().find_map(|words| said.strip_prefix(words)) {
        let name = a_window(name)?;
        if let Some(tab) = name.strip_suffix(" tab") {
            let args = json!({"action": "select_tab", "target": tab});
            return command(args, format!("Switched to {tab}."));
        }
        let name = name.strip_suffix(" window").unwrap_or(name);
        let args = json!({"action": "focus_window", "name": name});
        return command(args, format!("Switched to {name}."));
    }
    let name = a_window(said.strip_prefix("close ")?)?;
    if let Some(tab) = name.strip_suffix(" tab") {
        let args = json!({"action": "close_tab", "target": tab});
        return command(args, format!("Closed {tab}."));
    }
    let name = name.strip_suffix(" window").unwrap_or(name);
    let args = json!({"action": "close_window", "name": name});
    command(args, format!("Closed {name}."))
}

#[cfg(test)]
#[path = "tests/instant_named.rs"]
mod tests;
