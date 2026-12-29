//! Commands for the rest of the mouse and keyboard: "ctrl click Report",
//! "hold W for two seconds", "press W and space together".

use super::instant::InstantCommand;
use super::instant_keys::key_called;
use super::instant_named::{a_name, command, strip};
use super::mouse::modifier;
use super::spoken_numbers::duration;
use serde_json::json;

/// Longer than this it is a slip of the ear.
const LONGEST_HOLD_MS: i64 = 30_000;

/// In the app in front: other clicks, and keys that are held.
pub(super) fn by_hand(said: &str) -> Option<InstantCommand> {
    held_button(said)
        .or_else(|| click(said))
        .or_else(|| held_keys(said))
        .or_else(|| together(said))
}

/// "Middle click", "ctrl click Report", "triple click the first line".
fn click(said: &str) -> Option<InstantCommand> {
    let said = said.replace("-click", " click");
    let mut words = said.split(' ');
    let (mut using, mut times) = (Vec::new(), 1);
    for word in words.by_ref() {
        match word {
            "click" => break,
            "and" | "plus" => {}
            "double" => times = 2,
            "triple" => times = 3,
            "left" | "right" | "middle" => using.push(word.to_owned()),
            held if held.split('+').all(|k| modifier(k).is_some()) => using.push(held.to_owned()),
            _ => return None,
        }
    }
    if !said.split(' ').any(|w| w == "click") {
        return None;
    }
    let name = words.collect::<Vec<_>>().join(" ");
    let name = name.strip_prefix("on ").unwrap_or(&name);
    // With no name: where their own mouse is.
    let here = ["", "here", "there"].contains(&name);
    let target = if here { None } else { Some(a_name(name)?) };
    // These have a name of their own (`instant_named`).
    let plain = using.is_empty() && times < 3 || times == 1 && using == ["right"];
    if plain && !here {
        return None;
    }
    let mut args = json!({"action": "click", "target": target, "keys": using.join("+")});
    if times > 1 {
        args["amount"] = times.into();
    }
    strip(&mut args);
    command(args, "Clicked.".into())
}

/// "Press and hold Record for two seconds".
fn held_button(said: &str) -> Option<InstantCommand> {
    let rest = said
        .strip_prefix("press and hold ")
        .or_else(|| said.strip_prefix("click and hold "))?;
    let (name, ms) = match rest.rsplit_once(" for ") {
        Some((name, long)) => (name, hold(long)?),
        None => (rest, 1000),
    };
    if keys(name).is_some() {
        return held_keys(&format!("hold {name} for {ms} ms"));
    }
    let args = json!({"action": "click", "target": a_name(name)?, "hold_ms": ms});
    command(args, format!("Held {name}."))
}

fn hold(said: &str) -> Option<i64> {
    duration(said).filter(|ms| (1..=LONGEST_HOLD_MS).contains(ms))
}

/// "Hold W for two seconds", "hold down shift and W for a second".
fn held_keys(said: &str) -> Option<InstantCommand> {
    let rest = said.strip_prefix("hold ")?;
    let rest = rest.strip_prefix("down ").unwrap_or(rest);
    let (names, long) = rest.rsplit_once(" for ")?;
    let (keys, ms) = (keys(names)?, hold(long)?);
    let done = format!("Held {}.", names.to_uppercase());
    command(json!({"action": "key", "keys": keys, "hold_ms": ms}), done)
}

/// "Press ctrl shift T", "press W and space together".
fn together(said: &str) -> Option<InstantCommand> {
    let rest = said
        .strip_prefix("press ")
        .or_else(|| said.strip_prefix("hit "))?;
    let (names, both) = match rest.strip_suffix(" together") {
        Some(names) => (names, true),
        None => (rest, false),
    };
    let held = names.split([' ', '+']).any(|w| modifier(w).is_some());
    let keys = keys(names).filter(|k| k.contains('+') && (both || held))?;
    command(
        json!({"action": "key", "keys": keys}),
        format!("Pressed {names}."),
    )
}

/// Keys as people name them, one after the other: "shift and w", "ctrl+s",
/// "the space bar". Every word of it has to be a key.
fn keys(names: &str) -> Option<String> {
    let names = names
        .replace('+', " ")
        .replace("space bar", "space")
        .replace(" arrow", "");
    let named: Option<Vec<&str>> = names
        .split_whitespace()
        .filter(|w| !["and", "plus", "key", "keys"].contains(w))
        .map(|w| modifier(w).map(|_| w).or_else(|| key_called(w)))
        .collect();
    named
        .filter(|keys| (1..=5).contains(&keys.len()))
        .map(|keys| keys.join("+"))
}

#[cfg(test)]
#[path = "tests/instant_hands.rs"]
mod tests;
