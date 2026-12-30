//! Which names in a piece of Blender code reach further than the scene.

use super::{BUILT_IN, IN_OPS, MODULES, NEVER, NEVER_FIRST, NEVER_IN, ONLY, Part, WORDS, among};
use std::collections::HashSet;

pub(super) fn name(parts: &[Part], i: Option<usize>) -> Option<&str> {
    match parts.get(i?)? {
        Part::Name(name) => Some(name),
        _ => None,
    }
}

pub(super) fn sign(parts: &[Part], i: Option<usize>) -> Option<char> {
    match parts.get(i?)? {
        Part::Sign(sign) => Some(*sign),
        _ => None,
    }
}

/// `=` that gives a value, not one of `==`, `<=`, `>=`, `!=`.
pub(super) fn gives(parts: &[Part], i: usize) -> bool {
    sign(parts, Some(i)) == Some('=')
        && sign(parts, Some(i + 1)) != Some('=')
        && !matches!(sign(parts, i.checked_sub(1)), Some('=' | '<' | '>' | '!'))
}

pub(super) fn attribute(parts: &[Part], i: usize) -> bool {
    sign(parts, i.checked_sub(1)) == Some('.')
}

/// What the name at `i` belongs to: `bpy.data` for the `x` of `bpy.data.x`, with a
/// `?` where that isn't a plain name.
fn owner(parts: &[Part], mut i: usize) -> String {
    let mut path = Vec::new();
    while attribute(parts, i) {
        let Some(before) = i.checked_sub(2) else {
            break;
        };
        path.push(name(parts, Some(before)).unwrap_or("?"));
        i = before;
    }
    path.reverse();
    path.join(".")
}

/// Two that sound worse than they are: the list of Blender's windows, and the
/// name of the file that is open.
fn harmless(parts: &[Part], i: usize) -> bool {
    let next = sign(parts, Some(i + 1));
    match name(parts, Some(i)) {
        Some("window_manager") => next == Some('.') && name(parts, Some(i + 2)) == Some("windows"),
        Some("filepath") => owner(parts, i) == "bpy.data" && !gives(parts, i + 1),
        _ => false,
    }
}

/// `Some(why)` when the part at `i` reaches out of the scene, or may.
pub(super) fn beyond(parts: &[Part], i: usize, made: &HashSet<String>) -> Option<String> {
    let (before, next) = (i.checked_sub(1), Some(i + 1));
    let Part::Name(word) = &parts[i] else {
        let all = parts[i] == Part::Sign('*') && name(parts, before) == Some("import");
        return all.then(|| "`import *`".to_owned());
    };
    let word = word.as_str();
    let found = |what: String| Some(format!("`{what}`"));
    let never = among(NEVER, word)
        || (NEVER_IN.split_whitespace()).any(|bad| word.contains(bad))
        || (NEVER_FIRST.split_whitespace()).any(|bad| word.starts_with(bad));
    if never && !harmless(parts, i) {
        // `bpy.ops.wm` says more than `wm`.
        let group = in_ops(parts, i).map(|_| format!("bpy.ops.{word}"));
        return found(group.unwrap_or_else(|| word.to_owned()));
    }
    let start = (0..i)
        .rev()
        .find(|j| parts[*j] == Part::Line)
        .map_or(0, |j| j + 1);
    let first = name(parts, Some(start)).unwrap_or_default();
    if matches!(first, "import" | "from") {
        return imported(&parts[start..], i - start).then(|| format!("`{word}`"));
    }
    if attribute(parts, i) {
        let module = owner(parts, i);
        if limits(&module).is_some_and(|kept| !among(kept, word)) {
            return found(format!("{module}.{word}"));
        }
        if word == "ops"
            && (!matches!(module.as_str(), "bpy" | "bmesh") || sign(parts, next) != Some('.'))
        {
            return found("bpy.ops".to_owned());
        }
        if in_ops(parts, i).is_some_and(|known| !known) {
            return found(format!("bpy.ops.{word}"));
        }
        return (word.starts_with('_') && word != "__init__").then(|| format!("`{word}`"));
    }
    if (among(MODULES, word) || word == "np") && sign(parts, next) != Some('.') {
        return found(word.to_owned());
    }
    let defined = name(parts, before) == Some("def");
    let argument = gives(parts, i + 1);
    // `{x!r}`, `{x:03d}`: how an f-text writes it.
    let last = matches!(parts.get(i + 1), None | Some(Part::Line));
    let written = word.len() == 1
        && last
        && matches!(
            parts.get(i.wrapping_sub(1)),
            Some(Part::Value | Part::Sign('!' | ':'))
        );
    let fine = defined
        || argument
        || written
        || among(WORDS, word)
        || among(BUILT_IN, word)
        || among(MODULES, word)
        || (made.contains(word) && !word.starts_with("__"));
    (!fine).then(|| format!("`{word}`, which this code doesn't make itself"))
}

/// For the `x` of `bpy.ops.x`: whether that group stays in the scene.
fn in_ops(parts: &[Part], i: usize) -> Option<bool> {
    let of_ops = attribute(parts, i) && name(parts, i.checked_sub(2)) == Some("ops");
    let bpy = of_ops && name(parts, i.checked_sub(4)) == Some("bpy");
    bpy.then(|| among(IN_OPS, name(parts, Some(i)).unwrap_or_default()))
}

/// Whether the name at `i` of an import line is one a model doesn't need.
fn imported(line: &[Part], i: usize) -> bool {
    let word = name(line, Some(i)).unwrap_or_default();
    let before = name(line, i.checked_sub(1)).unwrap_or_default();
    let import = (0..line.len()).find(|j| name(line, Some(*j)) == Some("import"));
    if matches!(word, "from" | "import" | "as") {
        return false;
    }
    if name(line, Some(0)) == Some("from") && import.is_some_and(|at| i > at) {
        // `from json import dumps`: what of it, unless this is the new name.
        // `from . import x`: from who knows where.
        let Some(module) = name(line, Some(1)) else {
            return true;
        };
        let kept_in = limits(module).is_none_or(|kept| among(kept, word));
        return word.starts_with('_') || (before != "as" && !kept_in);
    }
    if attribute(line, i) {
        let kept = limits(&owner(line, i));
        return word.starts_with('_') || kept.is_some_and(|kept| !among(kept, word));
    }
    if before == "as" {
        return word.starts_with('_');
    }
    // A module: `bpy` and those with limits keep their own name.
    let renamed = name(line, Some(i + 1)) == Some("as");
    let whole = name(line, Some(0)) == Some("from") && word == "bpy";
    let as_np = word == "numpy" && name(line, Some(i + 2)) == Some("np");
    !among(MODULES, word) || whole || (renamed && limits(word).is_some() && !as_np)
}

/// The names a module that has limits may be asked for.
fn limits(module: &str) -> Option<&'static str> {
    (ONLY.iter().find(|(name, _)| *name == module)).map(|(_, kept)| *kept)
}
