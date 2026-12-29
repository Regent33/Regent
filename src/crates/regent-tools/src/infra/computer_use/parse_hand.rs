//! The arguments of a click, a held key and a window's place.

use super::ClickKind;
use crate::domain::placing::Place;
use crate::domain::pointing::Rect;
use crate::domain::strokes::{Line, written};
use serde_json::{Value, json};

/// The button, the keys held and how often, for a click or a drag.
pub(super) fn click_kind(args: &Value, action: &str) -> Result<ClickKind, String> {
    let mut kind = match action {
        "double_click" => ClickKind::DOUBLE,
        "right_click" => ClickKind::RIGHT,
        "hover" => ClickKind::HOVER,
        _ => ClickKind::LEFT,
    };
    kind = kind.using(args.get("keys").and_then(Value::as_str).unwrap_or_default())?;
    if action == "click"
        && let Some(times) = args.get("amount").and_then(Value::as_u64)
    {
        kind.times = u8::try_from(times)
            .ok()
            .filter(|n| (1..=3).contains(n))
            .ok_or("a click's amount is 1, 2 or 3")?;
    }
    if action != "drag" {
        kind.hold_ms = hold_ms(args)?;
    }
    Ok(kind)
}

/// Where a drag ends: straight across or down when one of the two is left out.
/// "y_to" ended a drawing after its eighth line (2026-12-28).
pub(super) fn end(args: &Value, from: (i32, i32)) -> Result<(i32, i32), String> {
    let given = |names: [&'static str; 2]| names.into_iter().find(|name| args[*name].is_number());
    let (x, y) = (given(["to_x", "x_to"]), given(["to_y", "y_to"]));
    if x.is_none() && y.is_none() {
        return Err("drag needs to_x and to_y".into());
    }
    let mut whole = json!({"x": from.0, "y": from.1});
    for (key, name) in [("x", x), ("y", y)] {
        if let Some(name) = name {
            whole[key] = args[name].clone();
        }
    }
    point(&whole, "x", "y")?.ok_or_else(|| "drag needs to_x and to_y".into())
}

/// A name or a few words, as a pen writes them into the box from `x`, `y` to
/// `to_x`, `to_y`.
pub(super) fn by_hand(args: &Value) -> Result<Vec<Line>, String> {
    const WHERE: &str = "to write by hand, give the box for it: x, y, to_x and to_y";
    let (Some(from), Some(to)) = (point(args, "x", "y")?, point(args, "to_x", "to_y")?) else {
        return Err(WHERE.into());
    };
    let area = Rect {
        x: from.0.min(to.0),
        y: from.1.min(to.1),
        width: (to.0 - from.0).abs(),
        height: (to.1 - from.1).abs(),
    };
    if area.width < 20 || area.height < 10 {
        return Err(WHERE.into());
    }
    let text = args["text"].as_str().map(str::trim).unwrap_or_default();
    let lines = super::ink::ink(text).map(|ink| written(ink, &area));
    let lines = lines.filter(|lines| !lines.is_empty());
    lines.ok_or_else(|| "that can't be written by hand: at most 60 letters".into())
}

/// How long a key or a button stays down; 0 when it isn't said.
pub(super) fn hold_ms(args: &Value) -> Result<u32, String> {
    const LONGEST: i64 = 30_000;
    let Some(ms) = args.get("hold_ms").filter(|ms| !ms.is_null()) else {
        return Ok(0);
    };
    let ms = ms.as_i64().filter(|ms| (0..=LONGEST).contains(ms));
    ms.map(|ms| ms as u32)
        .ok_or_else(|| format!("hold_ms is from 0 to {LONGEST}"))
}

/// A part of the screen by its name, or a place and a size in pixels.
pub(super) fn place(args: &Value) -> Result<Place, String> {
    let words = args.get("direction").and_then(Value::as_str);
    let named = match words.map(str::trim).filter(|w| !w.is_empty()) {
        Some(words) => Some(Place::named(words).ok_or_else(|| {
            format!(
                "'{words}' is no place for a window (left, right, top, bottom, top left…, center, \
                 next screen, smaller, larger, 800x600)"
            )
        })?),
        None => None,
    };
    match (point(args, "x", "y")?, named) {
        (at, Some(Place::At { size, .. })) => Ok(Place::At { at, size }),
        (None, Some(named)) => Ok(named),
        (Some(at), None) => Ok(Place::At {
            at: Some(at),
            size: None,
        }),
        (Some(_), Some(_)) => Err("give x and y with a size, or a named place, not both".into()),
        (None, None) => {
            Err("place needs direction (left, next screen, 800x600…) or x and y".into())
        }
    }
}

/// A point on the screen: both numbers or neither.
pub(super) fn point(args: &Value, x: &str, y: &str) -> Result<Option<(i32, i32)>, String> {
    let at = |key: &str| {
        let n = args.get(key).and_then(Value::as_i64)?;
        i32::try_from(n).ok()
    };
    match (at(x), at(y)) {
        (Some(x), Some(y)) => Ok(Some((x, y))),
        (None, None) => Ok(None),
        _ => Err(format!("give both {x} and {y}")),
    }
}

#[cfg(test)]
#[path = "tests/parse_hand.rs"]
mod tests;
