//! `review_3d`: what a saved .blend looks like from all sides and at several
//! frames, beside the reference, with what can be measured. In one day Regent
//! said "done" to a change of 2 percent, to claws that flew off and to a fire
//! that nobody could see (owner, 2026-12-31).
//!
//! It runs Regent's own scripts in a second Blender without a window, so
//! that a crash there leaves the owner's alone. `-Y`: no script that lies in
//! the file runs. The file is only read.

mod find;
mod render;
mod run;

use crate::application::catalog::ToolCatalog;
use crate::domain::contracts::ToolExecutor;
use crate::domain::entities::ToolContext;
use async_trait::async_trait;
use base64::Engine;
use base64::engine::general_purpose::STANDARD as B64;
use regent_kernel::{Picture, RegentError, ToolDefinition, tool_error_json};
use run::{ONE, run};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

/// What Blender runs, and its parts beside it.
const SCRIPTS: &[(&str, &str)] = &[
    ("review.py", include_str!("review.py")),
    ("parts.py", include_str!("parts.py")),
    ("contact.py", include_str!("contact.py")),
    ("cuts.py", include_str!("cuts.py")),
    ("mesh.py", include_str!("mesh.py")),
    ("motion.py", include_str!("motion.py")),
    ("course.py", include_str!("course.py")),
    ("pictures.py", include_str!("pictures.py")),
    ("references.py", include_str!("references.py")),
    ("looks.py", include_str!("looks.py")),
];
/// More pictures than this, and nothing else fits on the sheet.
const MOST: usize = 4;
const LIMIT: Duration = Duration::from_secs(200);

const NEXT: &str = "The picture beside this shows the tiles named in `pictures`, row by row. (If \
you don't see it, ask vision_analyze about `picture`.) `faults` are measured, the worst first. Fix \
each one, or say by its name why it is meant, as an axle that goes through its wheel. \
`never_touches` and `comes_off` are parts with air around them: fix what should be attached. What \
flies or hangs on purpose is fine; name it as that and leave it. Then write down the three biggest \
differences to the reference, or to what was asked, outline and proportions first. Fix those, save, \
review again. An outline that changed by less than 10% on every side is a change nobody sees. Before \
you say that it is done, open `last_look` with vision_analyze, and `details` if there are any.";

#[must_use]
pub fn definition() -> ToolDefinition {
    ToolDefinition {
        name: "review_3d".into(),
        description: "Look at a saved Blender file from all sides, at several frames and in its \
                      real light, beside a reference picture, and measure what is wrong: parts \
                      that come off or cut into each other, broken meshes, jumps in the motion, a \
                      black picture, how much changed. Takes up to two minutes; the file isn't \
                      changed. Call it after every save that matters and before you say that 3D \
                      work is done. With `render` it makes the final pictures instead."
            .into(),
        parameters: json!({
            "type": "object",
            "properties": {
                "file": {"type": "string", "description": "The .blend, saved."},
                "reference": {"type": "array", "items": {"type": "string"}, "maxItems": MOST, "description": "Pictures of what it should look like, one for each side you have."},
                "before": {"type": "string", "description": "The .blend it was made from, to see how much changed."},
                "frames": {"type": "array", "items": {"type": "integer"}, "maxItems": 5, "description": "Moments that matter, such as the fire. Without it: spread over the animation."},
                "render": {"type": "string", "enum": ["still", "animation"], "description": "Render it for good, into `render` beside the file. It goes on where it stopped."}
            },
            "required": ["file"]
        }),
        toolset: "3d".into(),
    }
}

pub fn register(catalog: &mut ToolCatalog) -> Result<(), RegentError> {
    catalog.register(definition(), Arc::new(Review3dTool))
}

pub struct Review3dTool;

#[async_trait]
impl ToolExecutor for Review3dTool {
    async fn execute(&self, args: Value, ctx: &ToolContext) -> Result<String, RegentError> {
        Ok(match review(&args, ctx).await {
            Ok(found) => found.to_string(),
            Err(why) => tool_error_json(why),
        })
    }
}

/// The paths under `key`: a list, or a single one.
fn named<'a>(args: &'a Value, key: &str) -> Vec<&'a str> {
    let of = match &args[key] {
        Value::Array(list) => list.iter().filter_map(Value::as_str).collect(),
        one => Vec::from_iter(one.as_str()),
    };
    of.into_iter()
        .filter(|path| !path.trim().is_empty())
        .collect()
}

/// A file of theirs that Blender may be given, or why not.
fn file(path: &str, key: &str, kinds: &[&str], ctx: &ToolContext) -> Result<PathBuf, String> {
    let path = ctx.resolve(path).map_err(|e| e.to_string())?;
    let kind = path.extension().and_then(|kind| kind.to_str());
    if !kind.is_some_and(|kind| kinds.contains(&kind.to_lowercase().as_str())) {
        return Err(format!("`{key}` has to be a {} file", kinds.join(", ")));
    }
    if !path.is_file() {
        return Err(format!("`{key}`: there is no {}", path.display()));
    }
    Ok(dunce(&path))
}

/// Without the `\\?\` that Windows' long paths begin with: Blender can't read it.
fn dunce(path: &Path) -> PathBuf {
    let text = path.to_string_lossy();
    match text.strip_prefix(r"\\?\") {
        Some(plain) if !plain.starts_with("UNC") => PathBuf::from(plain),
        _ => path.to_path_buf(),
    }
}

async fn review(args: &Value, ctx: &ToolContext) -> Result<Value, String> {
    let blend = named(args, "file").first().copied();
    let blend = blend.ok_or("missing required parameter: file")?;
    let blend = file(blend, "file", &["blend"], ctx)?;
    let before = named(args, "before").first().copied();
    let before = before.map(|path| file(path, "before", &["blend"], ctx));
    let before = before.transpose()?.filter(|before| *before != blend);
    let pictures = ["png", "jpg", "jpeg", "webp", "bmp"];
    let references = (named(args, "reference").into_iter())
        .map(|path| file(path, "reference", &pictures, ctx))
        .collect::<Result<Vec<_>, _>>()?;
    if references.len() > MOST {
        return Err(format!("`reference`: {MOST} pictures at most in one call"));
    }
    let blender = find::blender().ok_or(
        "Blender isn't installed on this computer, or not where programs usually are. The \
         connector's own `look` still shows the live scene.",
    )?;
    if let Some(what) = args["render"].as_str() {
        return render::render(&blender, &blend, what, &args["frames"]).await;
    }
    let _one = ONE.lock().await;
    let work = tempfile::tempdir().map_err(|e| e.to_string())?;
    let at = |name: &str| work.path().join(name);
    let job = |only: bool| {
        json!({
            "out": work.path(), "references": references, "frames": args["frames"],
            "outline_only": only,
        })
    };
    let (old, new) = (job(true).to_string(), job(false).to_string());
    let jobs = [("before.json", old.as_str()), ("job.json", new.as_str())];
    for (name, text) in SCRIPTS.iter().copied().chain(jobs) {
        std::fs::write(at(name), text).map_err(|e| e.to_string())?;
    }
    if let Some(before) = &before {
        let job = ("review.py", "before.json");
        run(&blender, before, work.path(), job, LIMIT).await;
    }
    let job = ("review.py", "job.json");
    let ended = run(&blender, &blend, work.path(), job, LIMIT).await;
    let found = std::fs::read(at("found.json")).ok();
    let found = found.and_then(|text| serde_json::from_slice::<Value>(&text).ok());
    let Some(mut found) = found else {
        return Err(format!("Blender couldn't look at the file: {ended}"));
    };
    if found["error"].is_string() {
        return Ok(found);
    }
    let kept = |name: &str, what: &str| match std::fs::read(at(name)) {
        Ok(picture) => keep(&picture, &blend, what).map_or(Value::Null, |to| json!(to)),
        Err(_) => Value::Null,
    };
    let compared = found.get_mut("references").and_then(Value::as_array_mut);
    for one in compared.into_iter().flatten() {
        if let Some(name) = one["details"].as_str() {
            let number = name.trim_matches(|c: char| !c.is_ascii_digit());
            one["details"] = kept(name, &format!(" details {number}"));
        }
    }
    if at("last_look.jpg").is_file() {
        found["last_look"] = kept("last_look.jpg", " last look");
    }
    if let Ok(sheet) = std::fs::read(at("sheet.jpg")) {
        found["picture"] = json!(keep(&sheet, &blend, "").map_err(|e| e.to_string())?);
        let picture = Picture::new("image/jpeg", B64.encode(&sheet), || true);
        ctx.outside().hand_over("the screen", picture);
        found["next"] = json!(NEXT);
    } else {
        found["no_picture"] = json!(ended);
    }
    Ok(found)
}

/// Beside the model, where the owner and `vision_analyze` can open it.
fn keep(picture: &[u8], blend: &Path, what: &str) -> std::io::Result<PathBuf> {
    let folder = blend.parent().unwrap_or(Path::new(".")).join("review");
    std::fs::create_dir_all(&folder)?;
    let name = blend.file_stem().unwrap_or_default().to_string_lossy();
    let to = folder.join(format!("{name}{what}.jpg"));
    std::fs::write(&to, picture)?;
    Ok(to)
}

#[cfg(test)]
#[path = "../tests/review_3d.rs"]
mod tests;
