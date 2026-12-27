//! The arguments of a click, a held key and a window's place.

use super::ClickKind;
use crate::domain::placing::Place;
use serde_json::Value;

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
