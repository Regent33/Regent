//! The script a preview page gets first: the message listener, and for a motion
//! or a mockup the virtual clock before it. The clock is the renderer's own
//! file (`regent-media`'s `clock.js`), included here, never copied, and gets
//! the composition's `seed` first, so `Math.random` draws what an export draws.
//! A prototype is used, not played: it runs on real time, or its timers, its
//! forms' answers and today's date would stand still. Before all of it goes what
//! takes WebRTC away, the renderer's own file too.

use serde_json::Value;
use std::io::Read;
use std::path::Path;

const CLOCK_JS: &str = include_str!("../../../../crates/regent-media/src/infra/clock.js");
pub(crate) const NO_CALLS_JS: &str =
    include_str!("../../../../crates/regent-media/src/infra/no_calls.js");
const LISTENER_JS: &str = include_str!("create_preview.js");
/// A composition.json is a few hundred bytes; more than this isn't one.
const MOST: u64 = 1 << 20;

/// Puts `script` first in the page's scripts: after `<head ...>`, else after
/// `<html ...>`, else after the doctype, else at the very start. Never before
/// the doctype, which would switch the page into quirks mode.
pub(crate) fn inject(html: &str, script: &str) -> String {
    let lower = html.to_ascii_lowercase();
    let after_tag = |name: &str| {
        let open = lower.find(&format!("<{name}"))?;
        let next = lower.as_bytes().get(open + name.len() + 1)?;
        if !(next.is_ascii_whitespace() || *next == b'>') {
            return None;
        }
        Some(open + lower[open..].find('>')? + 1)
    };
    let at = after_tag("head")
        .or_else(|| after_tag("html"))
        .or_else(|| {
            let start = lower.find("<!doctype")?;
            Some(start + lower[start..].find('>')? + 1)
        })
        .unwrap_or(0);
    format!("{}<script>{script}</script>{}", &html[..at], &html[at..])
}

/// The composition beside a page, `null` when it can't be read.
fn composition(page: &Path) -> Value {
    let mut json = Vec::new();
    std::fs::File::open(page.with_file_name("composition.json"))
        .and_then(|f| f.take(MOST).read_to_end(&mut json))
        .ok()
        .and_then(|_| serde_json::from_slice(&json).ok())
        .unwrap_or_default()
}

pub(super) fn preview_script(page: &Path) -> String {
    let comp = composition(page);
    if comp["kind"] == "prototype" {
        return format!("{NO_CALLS_JS}\n{LISTENER_JS}");
    }
    let seed = comp["seed"]
        .as_u64()
        .filter(|s| *s <= u64::from(u32::MAX))
        .unwrap_or(1);
    format!("{NO_CALLS_JS}\nwindow.__regentSeed = {seed};\n{CLOCK_JS}\n{LISTENER_JS}")
}
