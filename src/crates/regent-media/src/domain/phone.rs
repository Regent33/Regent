//! Words on a vertical film. TikTok, Reels and Shorts lay their own buttons and
//! captions over its edges, and a phone is small: what lies under those or
//! can't be read there is named with its numbers.

use super::timeline::seconds;
use serde::Deserialize;
use std::collections::BTreeMap;

/// What the apps cover, as shares of the height and the width.
const TOP: f64 = 0.14;
const BOTTOM: f64 = 0.35;
const SIDE: f64 = 0.06;
/// The smallest letters, on a film 1080 wide.
const LEAST: f64 = 55.0;
/// A line's box is a little taller than its letters.
const SLACK: f64 = 0.01;
/// More names than this say no more to the model.
const NAMES: usize = 4;

/// One piece of text the page shows (`infra/text.js`).
#[derive(Debug, Clone, Deserialize)]
pub struct Words {
    pub words: String,
    pub px: f64,
    pub left: f64,
    pub top: f64,
    pub right: f64,
    pub bottom: f64,
}

/// A film for a phone: at least 1.6 times as high as wide. 4:5 is shown
/// whole, with everything beside it.
#[must_use]
pub fn is_vertical(width: u32, height: u32) -> bool {
    height * 10 >= width * 16
}

/// How far `t` reaches past the free part, and over which edge; 0 or less: inside.
fn outside(t: &Words, w: f64, h: f64) -> (f64, &'static str) {
    [
        (TOP * h - t.top, "too high"),
        (t.bottom - (1.0 - BOTTOM) * h, "too low"),
        (SIDE * w - t.left, "too far left"),
        (t.right - (1.0 - SIDE) * w, "too far right"),
    ]
    .into_iter()
    .max_by(|a, b| a.0.total_cmp(&b.0))
    .expect("four edges")
}

/// The worst of each text, worst first: `how` bad it is, and its sentence.
fn worst(found: BTreeMap<&str, (f64, String)>) -> Option<String> {
    let mut all: Vec<_> = found.into_values().collect();
    all.sort_by(|a, b| b.0.total_cmp(&a.0));
    let more = all.len().saturating_sub(NAMES);
    let named: Vec<String> = all.into_iter().take(NAMES).map(|(_, text)| text).collect();
    let rest = match more {
        0 => String::new(),
        n => format!("; and {n} more"),
    };
    (!named.is_empty()).then(|| named.join("; ") + &rest)
}

/// What is wrong with the words of a `w` by `h` film, from the moments looked
/// at (`ms`, and the text there).
#[must_use]
pub fn faults(moments: &[(f64, Vec<Words>)], w: u32, h: u32) -> Vec<String> {
    let (w, h) = (f64::from(w), f64::from(h));
    let (mut out, mut small) = (BTreeMap::new(), BTreeMap::new());
    fn note<'a>(
        list: &mut BTreeMap<&'a str, (f64, String)>,
        words: &'a str,
        how: f64,
        text: String,
    ) {
        if list.get(words).is_none_or(|(was, _)| how > *was) {
            list.insert(words, (how, text));
        }
    }
    for (ms, texts) in moments {
        for t in texts {
            let (past, edge) = outside(t, w, h);
            if past > SLACK * h {
                let text = format!("\"{}\" {past:.0} px {edge} at {} s", t.words, seconds(*ms));
                note(&mut out, &t.words, past, text);
            }
            let px = t.px * 1080.0 / w;
            if px < LEAST - 0.5 {
                let text = format!("\"{}\" {px:.0} px at {} s", t.words, seconds(*ms));
                note(&mut small, &t.words, LEAST - px, text);
            }
        }
    }
    let outside = worst(out).map(|list| {
        format!(
            "a phone app covers the top 14%, the bottom 35% and 6% at each side of a vertical \
             film. Words there: {list}"
        )
    });
    let small = worst(small).map(|list| {
        format!("too small on a phone (at least {LEAST} px on a film 1080 wide): {list}")
    });
    outside.into_iter().chain(small).collect()
}

#[cfg(test)]
#[path = "tests/phone.rs"]
mod tests;
