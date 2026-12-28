//! Which thing on the screen a name means, when that can be told for certain
//! from the names Windows gives them. Then no picture and no model is needed.
//! Two things of one name, or one that something else covers, are not certain.

use super::pointing::Rect;

/// What a thing is for, as far as a name is concerned.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    /// Words, a picture, a group.
    Other,
    /// To press, choose or write in.
    Control,
}

/// Something on the screen with a name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Named {
    pub name: String,
    pub rect: Rect,
    pub kind: Kind,
    /// Not greyed out.
    pub enabled: bool,
}

/// Said of a thing after its name: "the Save button".
const KINDS: &[&str] = &[
    "button", "tab", "link", "menu", "icon", "field", "box", "checkbox", "option", "item",
    "dropdown", "toggle", "switch", "tool", "shape", "color", "colour",
];
/// Then it is about something else than the thing with that name: something
/// beside it, one of several, or a picture of it.
const BESIDE: &[&str] = &[
    "next",
    "beside",
    "near",
    "above",
    "below",
    "under",
    "after",
    "before",
    "between",
    "behind",
    "background",
    "other",
    "another",
    "second",
    "third",
    "logo",
    "image",
    "picture",
    "photo",
    "symbol",
    "avatar",
    "thumbnail",
    "video",
    "shape",
    "arrow",
];

/// A name as it is compared: letters and digits only, no "the", no shortcut.
/// "Save As…", "Save as" and "&Save as (Ctrl+Shift+S)" are one name.
#[must_use]
pub fn same(name: &str) -> String {
    let name = name.split('\t').next().unwrap_or_default().trim();
    let bare = match name.rsplit_once(" (") {
        Some((bare, keys)) if keys.contains('+') && keys.ends_with(')') => bare,
        _ => name,
    };
    let letters: String = bare
        .to_lowercase()
        .split_whitespace()
        .filter(|w| *w != "the")
        .flat_map(str::chars)
        .filter(|c| c.is_alphanumeric())
        .collect();
    // A key that is all sign ("+", "÷") is compared as it is.
    if letters.is_empty() {
        name.to_owned()
    } else {
        letters
    }
}

/// The names that `target` may give a thing: as it stands, and without the
/// words for what kind of thing it is ("Rectangle shape tool").
#[must_use]
pub fn names_in(target: &str) -> Vec<String> {
    let mut words: Vec<&str> = target.split_whitespace().collect();
    if words.first().is_some_and(|w| w.eq_ignore_ascii_case("the")) {
        words.remove(0);
    }
    let mut names = vec![words.join(" ")];
    while let Some((last, name)) = words.split_last()
        && KINDS.contains(&last.to_lowercase().as_str())
    {
        names.push(name.join(" "));
        words.truncate(name.len());
    }
    names.retain(|n| !n.is_empty());
    // As it stands in the list of what can be pressed: "Colors: Red".
    let own = names.last().and_then(|n| n.rsplit_once(": "));
    names.extend(
        own.map(|(_, own)| own.trim().to_owned())
            .filter(|own| !own.is_empty()),
    );
    names
}

/// Whether `name` has the words of `part` in it, one after the other: "docs"
/// is in "Docs - Home", not in "Paradocs".
#[must_use]
pub fn in_whole_words(name: &str, part: &str) -> bool {
    let words = |text: &str| -> Vec<String> {
        let words = text.split(|c: char| !c.is_alphanumeric());
        let words = words.filter(|w| !w.is_empty()).map(str::to_lowercase);
        words.collect()
    };
    let part = words(part);
    !part.is_empty() && words(name).windows(part.len()).any(|w| w == part)
}

/// Whether a thing called `name` is what `target` speaks of: "Size" is what "the
/// Size dropdown next to Dark roast" is about, when that is where it was seen.
#[must_use]
pub fn speaks_of(target: &str, name: &str) -> bool {
    let own = same(name);
    !own.is_empty()
        && (names_in(target).iter().any(|n| same(n) == own)
            || in_whole_words(target, name)
            || in_whole_words(name, target))
}

/// Whether `target` ends with the word for a kind of thing: "Save button".
#[must_use]
pub fn says_its_kind(target: &str) -> bool {
    let last = target.split_whitespace().last().map(str::to_lowercase);
    last.is_some_and(|last| KINDS.contains(&last.as_str()))
}

/// Whether `target` asks for something beside the thing called `name`, or for
/// one of several: "the box next to Save", "the second Apply".
#[must_use]
pub fn asks_for_another(target: &str, name: &str) -> bool {
    let words = |text: &str| -> Vec<String> {
        text.split(|c: char| !c.is_alphanumeric())
            .map(str::to_lowercase)
            .collect()
    };
    let named = words(name);
    words(target)
        .iter()
        .any(|w| BESIDE.contains(&w.as_str()) && !named.contains(w))
}

/// What looking for a name comes to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Sight<T> {
    /// This, and it can be no other.
    One(T),
    /// More than one, or it is behind something: nobody's guess.
    Unclear,
    Nothing,
}

impl<T> Sight<T> {
    pub fn one(self) -> Option<T> {
        match self {
            Self::One(one) => Some(one),
            _ => None,
        }
    }
}

/// The one thing among `found` that is called one of `names`; an earlier name
/// wins. `shows`: whether a click in its middle would reach it.
pub fn the_one<'a>(
    names: &[String],
    found: &'a [Named],
    mut shows: impl FnMut(&Named) -> bool,
) -> Sight<&'a Named> {
    let dropdown = names
        .first()
        .is_some_and(|n| n.to_lowercase().ends_with("dropdown"));
    for (i, name) in names.iter().enumerate() {
        let (short, name) = (name, same(name));
        let mut called: Vec<&Named> = found.iter().filter(|n| same(&n.name) == name).collect();
        if called.is_empty() {
            continue;
        }
        // A control comes before the words written beside or on it.
        called.sort_by_key(|n| std::cmp::Reverse(n.kind));
        let mut places: Vec<&Named> = Vec::new();
        for one in called.iter().filter(|n| n.kind == called[0].kind) {
            // A link in a list row of the same name is one place.
            if !places.iter().any(|p| overlap(&p.rect, &one.rect)) {
                places.push(one);
            }
        }
        places.retain(|n| shows(n));
        // Paint has "Fill", a bucket, and "Shape fill", which drops down: the
        // "Fill dropdown" is not surely the first.
        let like = |n: &&Named| n.kind == Kind::Control && in_whole_words(&n.name, short);
        if dropdown && i > 0 && found.iter().filter(like).any(|n| same(&n.name) != name) {
            return Sight::Unclear;
        }
        return match places[..] {
            [one] => Sight::One(one),
            _ => Sight::Unclear,
        };
    }
    Sight::Nothing
}

/// Whether the middle of one lies in the other.
pub(crate) fn overlap(a: &Rect, b: &Rect) -> bool {
    let holds = |a: &Rect, b: &Rect| {
        let (x, y) = (b.x + b.width / 2, b.y + b.height / 2);
        (a.x..a.x + a.width).contains(&x) && (a.y..a.y + a.height).contains(&y)
    };
    holds(a, b) || holds(b, a)
}

#[cfg(test)]
#[path = "tests/named.rs"]
mod tests;
