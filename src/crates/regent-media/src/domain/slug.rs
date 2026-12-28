//! Project folder names: `[a-z0-9-]{1,48}`, made from a title.

use std::collections::BTreeSet;
use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};

pub const MAX_SLUG: usize = 48;
const FALLBACK: &str = "creation";

/// Whether `slug` is a folder name Create accepts. Windows device names
/// (`con`, `nul`, `com1`...) are refused: a folder by that name cannot exist
/// there, and a path through one reaches the device (critic M10).
#[must_use]
pub fn is_valid(slug: &str) -> bool {
    (1..=MAX_SLUG).contains(&slug.len())
        && slug
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        && !is_device(slug)
}

fn is_device(slug: &str) -> bool {
    let numbered = |stem: &str| {
        slug.strip_prefix(stem)
            .is_some_and(|n| n.len() == 1 && matches!(n.as_bytes()[0], b'1'..=b'9'))
    };
    matches!(slug, "con" | "prn" | "aux" | "nul") || numbered("com") || numbered("lpt")
}

/// Lower-case ASCII words joined by `-`: accents are dropped ("Café" is
/// "cafe"), anything else non-ASCII ends a word.
fn words(title: &str) -> String {
    let mut out = String::new();
    for c in title.nfd().filter(|c| !is_combining_mark(*c)) {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else if !out.ends_with('-') {
            out.push('-');
        }
    }
    out
}

fn clip(text: &str, max: usize) -> &str {
    text[..text.len().min(max)].trim_matches('-')
}

/// A slug for `title` that is not in `existing`: `-2`, `-3`... on a clash.
#[must_use]
pub fn slug_for(title: &str, existing: &BTreeSet<String>) -> String {
    let all = words(title);
    let base = Some(clip(&all, MAX_SLUG))
        .filter(|b| !b.is_empty())
        .unwrap_or(FALLBACK);
    if !existing.contains(base) && !is_device(base) {
        return base.to_owned();
    }
    (2..)
        .map(|n| {
            let tail = format!("-{n}");
            format!("{}{tail}", clip(base, MAX_SLUG - tail.len()))
        })
        .find(|s| !existing.contains(s))
        .expect("a free suffix exists")
}
