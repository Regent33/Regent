//! The lines that keep a model: saving it under a new name, and rendering it
//! into the project. They reach a file, so the check beside this asks about
//! them, and a job that had looked at its own work couldn't keep it alone. Only
//! whole lines of these shapes count, with the path written out.

use crate::ToolContext;
use crate::domain::paths::{contained, network_refusal};
use std::path::{Component, Path};

const PICTURES: &[&str] = &["png", "jpg", "jpeg", "exr", "webp", "tif", "tiff"];

/// `code` without them, for the check of everything else.
pub(super) fn without_keeping(code: &str, ctx: &ToolContext) -> String {
    let mut into_the_project = false;
    let mut left = String::with_capacity(code.len());
    for line in code.lines() {
        let indent = &line[..line.len() - line.trim_start().len()];
        let said = line.trim();
        let fine = match said.strip_prefix("bpy.ops.") {
            Some(call) => {
                saves(call).is_some_and(|path| is_new(&path, &["blend"], ctx))
                    || (renders(call) && into_the_project)
            }
            None => match where_to(code, said) {
                Some(path) => {
                    into_the_project = is_new(&path, PICTURES, ctx);
                    into_the_project
                }
                None => false,
            },
        };
        left += indent;
        left += if fine { "pass" } else { said };
        left.push('\n');
    }
    left
}

/// The path of `wm.save_as_mainfile(filepath=r"...", copy=True)`.
fn saves(call: &str) -> Option<String> {
    let inside = call
        .strip_prefix("wm.save_as_mainfile(")?
        .strip_suffix(')')?;
    let (mut path, mut others) = (None, true);
    for part in inside.split(',') {
        match part.trim().strip_prefix("filepath=") {
            Some(text) if path.is_none() => path = literal(text),
            Some(_) => return None,
            None => {
                others &= switch(
                    part,
                    &["copy", "compress", "check_existing", "relative_remap"],
                )
            }
        }
    }
    path.filter(|_| others)
}

fn renders(call: &str) -> bool {
    let inside = call.strip_prefix("render.render(");
    inside
        .and_then(|rest| rest.strip_suffix(')'))
        .is_some_and(|inside| {
            (inside.split(',')).all(|part| switch(part, &["write_still", "animation"]))
        })
}

/// `copy=True`, of these names.
fn switch(part: &str, names: &[&str]) -> bool {
    let (name, value) = part.trim().split_once('=').unwrap_or_default();
    names.contains(&name) && matches!(value, "True" | "False")
}

/// The path of `scene.render.filepath = "..."`.
fn where_to(code: &str, line: &str) -> Option<String> {
    let (left, right) = line.split_once('=')?;
    let name = left.trim_end().strip_suffix(".render.filepath")?;
    // Another scene's path would leave the one that renders with its old one.
    (name == "bpy.context.scene" || this_scene(code, name)).then(|| literal(right.trim()))?
}

/// Whether `name` gets a value once, and that is the scene that renders.
fn this_scene(code: &str, name: &str) -> bool {
    let mut gets =
        (code.lines()).filter_map(|line| line.trim().strip_prefix(name)?.trim().strip_prefix('='));
    !name.is_empty()
        && gets.next().map(str::trim) == Some("bpy.context.scene")
        && gets.next().is_none()
}

/// A text that is nothing but its letters: no f-text, no escapes but `\\`.
fn literal(text: &str) -> Option<String> {
    let (raw, text) = match text.strip_prefix('r') {
        Some(rest) => (true, rest),
        None => (false, text),
    };
    let quote = text.chars().next().filter(|c| matches!(c, '"' | '\''))?;
    let body = text.strip_prefix(quote)?.strip_suffix(quote)?;
    if body.contains(['"', '\'', '\n']) || body.is_empty() {
        return None;
    }
    let plain = if raw {
        body.to_owned()
    } else {
        body.replace("\\\\", "/")
    };
    (raw || !plain.contains('\\')).then_some(plain)
}

/// In the project, of this kind, and nothing is there that would be lost. A
/// name without an ending gets one from Blender, with the picture's number.
fn is_new(path: &str, kinds: &[&str], ctx: &ToolContext) -> bool {
    let at = Path::new(path);
    let straight = at.is_absolute() && !at.components().any(|c| c == Component::ParentDir);
    if !straight || network_refusal(path).is_some() {
        return false;
    }
    let Some(real) = contained(&ctx.cwd, at) else {
        return false;
    };
    match at.extension().and_then(|e| e.to_str()) {
        Some(kind) => kinds.iter().any(|k| k.eq_ignore_ascii_case(kind)) && !real.exists(),
        None => kinds == PICTURES,
    }
}

#[cfg(test)]
#[path = "../tests/modelling_kept.rs"]
mod tests;
