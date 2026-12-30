//! JSON args -> Action parsing for computer_use. Split from `mod.rs`
//! (file-size rule).

use super::aim::Aim;
use super::parse_hand::{by_hand, click_kind, end, hold_ms, place, point};
use super::*;
use crate::domain::levels::Dial;
use crate::domain::rich::{Rich, rich};
use crate::domain::strokes::lines;

/// What vision is asked about a screenshot: the model's question, or a full
/// read of the screen when it left one out. A screenshot without a look came
/// back `"vision": null` and the model took it again (live, 2026-10-18).
const LOOK: &str = "Describe what is on this screen: the app and window in front, and transcribe any text, formulas or code exactly.";

pub(super) fn screen_question(args: &Value) -> &str {
    args.get("question")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|q| !q.is_empty())
        .unwrap_or(LOOK)
}

pub(super) fn parse_action(args: &Value) -> Result<Action, String> {
    let action = args
        .get("action")
        .and_then(Value::as_str)
        .ok_or("missing required parameter: action")?;
    match action {
        "screenshot" | "look" => Ok(Action::Screenshot),
        "list_windows" => Ok(Action::ListWindows),
        "open" => {
            let name = args.get("name").and_then(Value::as_str).map(str::trim);
            let name = name.filter(|n| !n.is_empty());
            Ok(Action::Open {
                name: name
                    .ok_or("open needs 'name' (an installed app, or a file's path)")?
                    .to_owned(),
                file: false,
            })
        }
        "focus_window" => Ok(Action::FocusWindow {
            window_id: window_id(args, action)?,
        }),
        "close_window" => Ok(Action::CloseWindow {
            window_id: window_id(args, action)?,
        }),
        "maximize" | "minimize" => Ok(Action::Resize {
            window_id: window_id(args, action)?,
            large: action == "maximize",
        }),
        "place" => Ok(Action::Place {
            window_id: window_id(args, action)?,
            to: place(args)?,
        }),
        "volume" | "brightness" => {
            let dial = match action {
                "volume" => Dial::Volume,
                _ => Dial::Brightness,
            };
            let way = args.get("direction").and_then(Value::as_str);
            let amount = args.get("amount").and_then(Value::as_i64);
            let change = dial.change(way, amount)?;
            Ok(Action::Level { dial, change })
        }
        "list_tabs" => Ok(Action::ListTabs {
            window_id: window_id(args, action)?,
        }),
        "select_tab" => Ok(Action::SelectTab {
            window_id: window_id(args, action)?,
            target: tab_target(args, action)?,
        }),
        // With no title: the one they are looking at.
        "close_tab" => Ok(Action::CloseTab {
            window_id: window_id(args, action)?,
            target: tab_target(args, action).unwrap_or_default(),
        }),
        "show" if click_target(args).is_some() => Ok(Action::Show { x: 0, y: 0 }),
        // Aimed at a label: the position is found at click time (`click_target`).
        "click" | "double_click" | "right_click" | "hover" => {
            let place = point(args, "x", "y")?;
            let (x, y) = match click_target(args) {
                Some(_) => place.unwrap_or_default(),
                None => place.ok_or_else(|| format!("{action} needs integer x and y"))?,
            };
            Ok(Action::Click {
                x,
                y,
                kind: click_kind(args, action)?,
            })
        }
        "scroll" => {
            let way = args.get("direction").and_then(Value::as_str);
            let (across, sign) = match way.unwrap_or("down") {
                "down" => (false, -1),
                "up" => (false, 1),
                "left" => (true, -1),
                "right" => (true, 1),
                other => return Err(format!("cannot scroll '{other}' (up|down|left|right)")),
            };
            // Enough for a long page; a slip of the model can't spin for ever.
            let amount = args.get("amount").and_then(Value::as_i64).unwrap_or(5);
            Ok(Action::Scroll {
                at: point(args, "x", "y")?,
                across,
                notches: sign * amount.clamp(1, 50) as i32,
            })
        }
        "drag" if click_target(args).is_some() => Ok(Action::Drag {
            from: (0, 0),
            to: (0, 0),
            kind: click_kind(args, action)?,
        }),
        "drag" if args["path"].is_string() => Ok(Action::Trace {
            lines: lines(args["path"].as_str().unwrap_or_default())?,
            kind: click_kind(args, action)?,
        }),
        "sign" => Ok(Action::Trace {
            lines: by_hand(args)?,
            kind: ClickKind::LEFT,
        }),
        "drag" => {
            let from = point(args, "x", "y")?
                .ok_or("drag needs target and to_target, or path, or x, y, to_x and to_y")?;
            let to = end(args, from)?;
            let kind = click_kind(args, action)?;
            Ok(Action::Drag { from, to, kind })
        }
        "set" => {
            let at = point(args, "x", "y")?;
            let target = args["target"].as_str().or(args["name"].as_str());
            let target = target.map(str::trim).unwrap_or_default();
            let value = match &args["text"] {
                Value::String(text) => text.clone(),
                Value::Null => return Err("set needs text: what to set it to".into()),
                // 7 and true, written without quotes.
                other => other.to_string(),
            };
            let (value, html) = formatted(args, value);
            Ok(Action::Set {
                target: target.to_owned(),
                at,
                value,
                html,
            })
        }
        "type" => {
            let text = args
                .get("text")
                .and_then(Value::as_str)
                .ok_or("type needs 'text'")?;
            if text.is_empty() && replaces(args).is_some() {
                return Ok(Action::Key {
                    combo: "delete".into(),
                    hold_ms: 0,
                });
            }
            let (text, html) = formatted(args, text.to_owned());
            Ok(Action::Type { text, html })
        }
        "key" => {
            let combo = args
                .get("keys")
                .and_then(Value::as_str)
                .filter(|k| !k.trim().is_empty())
                .ok_or("key needs 'keys' (e.g. 'ctrl+s')")?;
            Ok(Action::Key {
                combo: combo.to_owned(),
                hold_ms: hold_ms(args)?,
            })
        }
        other => Err(format!(
            "unknown action '{other}' (screenshot|list_windows|open|focus_window|close_window|maximize|minimize|place|list_tabs|select_tab|close_tab|click|double_click|right_click|hover|scroll|drag|sign|set|type|key|volume|brightness)"
        )),
    }
}

/// `text`, and with its formatting when it was written as Markdown.
fn formatted(args: &Value, text: String) -> (String, Option<String>) {
    if args["rich"] != true && args["markdown"] != true {
        return (text, None);
    }
    let Rich { html, plain } = rich(&text);
    (plain, Some(html))
}

/// The words that what is typed takes the place of.
pub(super) fn replaces(args: &Value) -> Option<&str> {
    let words = args["replace"]
        .as_str()
        .filter(|_| args["action"] == "type");
    words.filter(|words| !words.is_empty())
}

pub(super) fn tab_target(args: &Value, action: &str) -> Result<String, String> {
    args.get("target")
        .and_then(Value::as_str)
        .filter(|target| !target.trim().is_empty())
        .map(str::to_owned)
        .ok_or_else(|| format!("{action} needs non-empty 'target' (a tab title from list_tabs)"))
}

fn window_id(args: &Value, action: &str) -> Result<i64, String> {
    args.get("window_id")
        .and_then(Value::as_i64)
        .filter(|id| *id != 0)
        .ok_or_else(|| format!("{action} needs non-zero integer window_id from list_windows"))
}

/// The `target` of a click or drag that names a thing rather than a place: the
/// visible label, and its exact text (`name`) when it has some. Not the
/// `target` of the tab actions.
pub(super) fn click_target(args: &Value) -> Option<Aim> {
    let text = |key: &str| {
        args.get(key)
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|t| !t.is_empty())
            .map(str::to_owned)
    };
    let action = args.get("action").and_then(Value::as_str)?;
    let to = match action {
        "click" | "double_click" | "right_click" | "hover" | "show" => None,
        "drag" => Some(text("to_target")?),
        _ => return None,
    };
    // With no target, a name is one.
    text("target").or_else(|| text("name")).map(|target| Aim {
        target,
        name: text("name"),
        to,
        placed: action != "drag" && args["x"].is_number() && args["y"].is_number(),
    })
}
