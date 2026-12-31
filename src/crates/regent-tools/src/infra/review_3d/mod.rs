//! `review_3d`: what a saved .blend looks like from all sides and at several
//! frames, beside the reference, with what can be measured. In one day Regent
//! said "done" to a change of 2 percent, to claws that flew off and to a fire
//! that nobody could see (owner, 2026-12-31).
//!
//! It runs Regent's own two scripts in a second Blender without a window, so
//! that a crash there leaves the owner's alone. `-Y`: no script that lies in
//! the file runs. The file is only read.

mod find;

use crate::application::catalog::ToolCatalog;
use crate::domain::contracts::ToolExecutor;
use crate::domain::entities::ToolContext;
use async_trait::async_trait;
use base64::Engine;
use base64::engine::general_purpose::STANDARD as B64;
use regent_kernel::{Picture, RegentError, ToolDefinition, helper::helper, tool_error_json};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::Mutex;

const REVIEW: &str = include_str!("review.py");
const LOOKS: &str = include_str!("looks.py");
const LIMIT: Duration = Duration::from_secs(200);
/// One at a time: several took the graphics driver down with them.
static ONE: Mutex<()> = Mutex::const_new(());

const NEXT: &str = "The picture beside this shows the tiles named in `pictures`, row by row. (If \
you don't see it, ask vision_analyze about `picture`.) Write down the three biggest differences to \
the reference, or to what was asked: outline and proportions first. Fix those, save, and review \
again. What `comes_off` is fixed first, unless it is meant to fly. An outline that changed by less \
than 10% on every side is a change nobody sees.";

#[must_use]
pub fn definition() -> ToolDefinition {
    ToolDefinition {
        name: "review_3d".into(),
        description: "Look at a saved Blender file from all sides, at several frames and in its \
                      real light, beside a reference picture, and measure what is wrong: parts \
                      that come off, frames the camera misses, how much changed. Takes up to two \
                      minutes; the file isn't changed. Call it after every save that matters and \
                      before you say that 3D work is done."
            .into(),
        parameters: json!({
            "type": "object",
            "properties": {
                "file": {"type": "string", "description": "The .blend, saved."},
                "reference": {"type": "string", "description": "A picture of what it should look like."},
                "before": {"type": "string", "description": "The .blend it was made from, to see how much changed."},
                "frames": {"type": "array", "items": {"type": "integer"}, "maxItems": 5, "description": "Moments that matter, such as the fire. Without it: spread over the animation."}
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

/// A file of theirs that Blender may be given, or why not.
fn file(
    args: &Value,
    key: &str,
    kinds: &[&str],
    ctx: &ToolContext,
) -> Result<Option<PathBuf>, String> {
    let Some(path) = args[key].as_str().filter(|path| !path.trim().is_empty()) else {
        return Ok(None);
    };
    let path = ctx.resolve(path).map_err(|e| e.to_string())?;
    let kind = path.extension().and_then(|kind| kind.to_str());
    if !kind.is_some_and(|kind| kinds.contains(&kind.to_lowercase().as_str())) {
        return Err(format!("`{key}` has to be a {} file", kinds.join(", ")));
    }
    if !path.is_file() {
        return Err(format!("`{key}`: there is no {}", path.display()));
    }
    Ok(Some(dunce(&path)))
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
    let blend = file(args, "file", &["blend"], ctx)?.ok_or("missing required parameter: file")?;
    let before = file(args, "before", &["blend"], ctx)?.filter(|before| *before != blend);
    let reference = file(
        args,
        "reference",
        &["png", "jpg", "jpeg", "webp", "bmp"],
        ctx,
    )?;
    let blender = find::blender().ok_or(
        "Blender isn't installed on this computer, or not where programs usually are. The \
         connector's own `look` still shows the live scene.",
    )?;
    let _one = ONE.lock().await;
    let work = tempfile::tempdir().map_err(|e| e.to_string())?;
    let at = |name: &str| work.path().join(name);
    let job = |only: bool| {
        json!({
            "out": work.path(), "looks": at("looks.py"), "reference": reference,
            "frames": args["frames"], "outline_only": only,
        })
    };
    for (name, text) in [
        ("review.py", REVIEW.to_owned()),
        ("looks.py", LOOKS.to_owned()),
        ("before.json", job(true).to_string()),
        ("job.json", job(false).to_string()),
    ] {
        std::fs::write(at(name), text).map_err(|e| e.to_string())?;
    }
    if let Some(before) = &before {
        run(&blender, before, work.path(), "before.json").await;
    }
    let ended = run(&blender, &blend, work.path(), "job.json").await;
    let found = std::fs::read(at("found.json")).ok();
    let found = found.and_then(|text| serde_json::from_slice::<Value>(&text).ok());
    let Some(mut found) = found else {
        return Err(format!("Blender couldn't look at the file: {ended}"));
    };
    if found["error"].is_string() {
        return Ok(found);
    }
    if let Ok(sheet) = std::fs::read(at("sheet.jpg")) {
        found["picture"] = json!(keep(&sheet, &blend).map_err(|e| e.to_string())?);
        let picture = Picture::new("image/jpeg", B64.encode(&sheet), || true);
        ctx.outside().hand_over("the screen", picture);
        found["next"] = json!(NEXT);
    } else {
        found["no_picture"] = json!(ended);
    }
    Ok(found)
}

/// Beside the model, where the owner and `vision_analyze` can open it.
fn keep(sheet: &[u8], blend: &Path) -> std::io::Result<PathBuf> {
    let folder = blend.parent().unwrap_or(Path::new(".")).join("review");
    std::fs::create_dir_all(&folder)?;
    let name = blend.file_stem().unwrap_or_default().to_string_lossy();
    let to = folder.join(format!("{name}.jpg"));
    std::fs::write(&to, sheet)?;
    Ok(to)
}

/// Runs the review of `blend`. What it found stands in its folder, also when
/// Blender crashed on the way; this is how it ended.
async fn run(blender: &Path, blend: &Path, work: &Path, job: &str) -> String {
    let mut command = tokio::process::Command::from(helper(blender));
    // Its own settings and add-ons stay out: they could open a second connector.
    command
        .args(["-b", "--factory-startup", "--disable-autoexec"])
        .arg(blend)
        .arg("--python")
        .arg(work.join("review.py"))
        .arg("--")
        .arg(work.join(job))
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    match tokio::time::timeout(LIMIT, command.output()).await {
        Err(_) => "it took longer than three minutes and was stopped".to_owned(),
        Ok(Err(error)) => format!("it didn't start: {error}"),
        Ok(Ok(output)) => {
            let said = String::from_utf8_lossy(&output.stderr).into_owned()
                + &String::from_utf8_lossy(&output.stdout);
            let wrong = said.lines().rfind(|line| line.contains("Error"));
            let wrong = wrong.unwrap_or("it closed without a word");
            wrong.chars().take(300).collect()
        }
    }
}

#[cfg(test)]
#[path = "../tests/review_3d.rs"]
mod tests;
