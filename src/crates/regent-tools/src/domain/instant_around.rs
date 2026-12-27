//! Commands that go to no app: the sound, the light and where a window is.
//! "Volume to 40", "brighter", "move this window to the left half".

use super::instant::InstantCommand;
use super::instant_named::{a_window, command, strip};
use super::placing::Place;
use super::spoken_numbers::number;
use serde_json::json;

/// Whatever is in front: the sound, the light, where a window goes.
pub(super) fn anywhere(said: &str) -> Option<InstantCommand> {
    level(said).or_else(|| window(said))
}

/// "Volume to 40", "mute", "brighter", "turn the brightness down by 20".
fn level(said: &str) -> Option<InstantCommand> {
    let turn = |dial: &str, way: Option<&str>, amount: Option<i64>| {
        let mut args = json!({"action": dial});
        args["direction"] = way.into();
        args["amount"] = amount.into();
        strip(&mut args);
        // The tool tells the level it then has.
        command(args, "Done.".into())
    };
    match said {
        "mute" | "mute sound" | "mute volume" | "mute computer" => {
            return turn("volume", Some("mute"), None);
        }
        "unmute" | "unmute sound" | "unmute volume" | "unmute computer" => {
            return turn("volume", Some("unmute"), None);
        }
        "louder" | "turn it up" => return turn("volume", Some("up"), None),
        "quieter" | "turn it down" => return turn("volume", Some("down"), None),
        "brighter" | "dimmer" => {
            let way = if said == "brighter" { "up" } else { "down" };
            let mut brighter = turn("brightness", Some(way), None)?;
            // Of the picture it just showed, perhaps.
            brighter.unclear = true;
            return Some(brighter);
        }
        "make screen brighter" => return turn("brightness", Some("up"), None),
        "make screen darker" | "make screen dimmer" | "dim screen" => {
            return turn("brightness", Some("down"), None);
        }
        _ => {}
    }
    let ask = said
        .strip_prefix("what's ")
        .or_else(|| said.strip_prefix("what is "));
    if let Some(dial @ ("volume" | "brightness")) = ask {
        return turn(dial, None, None);
    }
    let rest = ["set ", "turn ", "put ", "change "]
        .iter()
        .find_map(|verb| said.strip_prefix(verb))
        .unwrap_or(said);
    let said_way = |words: &str| ["up", "down"].iter().find(|w| **w == words).copied();
    // "Up volume", said "turn up the volume".
    let (first, rest) = rest.split_once(' ')?;
    if let Some(way) = said_way(first) {
        let dial = ["volume", "brightness"].iter().find(|d| **d == rest)?;
        return turn(dial, Some(way), None);
    }
    let dial = ["volume", "brightness"].iter().find(|d| **d == first)?;
    let (word, by) = rest.split_once(' ').unwrap_or((rest, ""));
    let way = said_way(word);
    // "Up to 60" is a level, "up by 20" a step.
    let to = if way.is_some() { by } else { rest };
    let step = by.strip_prefix("by ");
    if way.is_some() && (by.is_empty() || step.is_some()) {
        let step = step.map(percent).map_or(Some(None), |n| n.map(Some))?;
        return turn(dial, way, step);
    }
    let level = to.strip_prefix("to ").or_else(|| to.strip_prefix("at "));
    let level = level.or(way.is_none().then_some(to))?;
    let n = percent(level).filter(|n| (0..=100).contains(n))?;
    turn(dial, None, Some(n))
}

fn percent(said: &str) -> Option<i64> {
    let said = said
        .trim_end_matches(" percent")
        .trim_end_matches(" per cent");
    match said {
        "half" => Some(50),
        "max" | "maximum" | "full" => Some(100),
        "min" | "minimum" => Some(0),
        _ => number(said),
    }
}

/// "Move this window to the left half", "next monitor", "make it smaller".
fn window(said: &str) -> Option<InstantCommand> {
    let place = |name: Option<&str>, to: &str| {
        let told = Place::named(to)?.told();
        let mut args = json!({"action": "place", "direction": to, "name": name});
        strip(&mut args);
        command(args, told)
    };
    const THIS: &[&str] = &["window", "this window", "that window", "it", "this"];
    if [
        "next monitor",
        "next screen",
        "other monitor",
        "other screen",
    ]
    .contains(&said)
    {
        return place(None, said);
    }
    if let Some(rest) = said.strip_prefix("make ") {
        let (what, size) = rest.rsplit_once(' ')?;
        if !["smaller", "bigger", "larger"].contains(&size) || !THIS.contains(&what) {
            return None;
        }
        let mut made = place(None, size)?;
        // "It" may be the picture or the text it just wrote.
        made.unclear = what == "it" || what == "this";
        return Some(made);
    }
    let rest = ["move ", "put ", "snap ", "send "]
        .iter()
        .find_map(|verb| said.strip_prefix(verb))?;
    let (what, to) = [" to ", " on ", " in ", " into "]
        .iter()
        .find_map(|to| rest.split_once(to))
        .or_else(|| rest.rsplit_once(' '))?;
    if THIS.contains(&what) {
        let mut moved = place(None, to)?;
        moved.unclear = !what.ends_with("window");
        return Some(moved);
    }
    let name = a_window(what.strip_suffix(" window").unwrap_or(what))?;
    place(Some(name), to)
}
