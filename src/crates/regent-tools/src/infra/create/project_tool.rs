//! `create_project`: write (or edit) a Create project, then render its poster
//! so a broken page is caught in the same call.

use super::intake::{Asset, take_in, with_imported};
use super::store_root;
use crate::domain::contracts::ToolExecutor;
use crate::domain::entities::ToolContext;
use async_trait::async_trait;
use regent_kernel::{RegentError, ToolDefinition, tool_error_json};
use regent_media::MediaError;
use regent_media::application::export_request::{PosterReport, make_poster};
use regent_media::application::project::{
    Project, check_page, discard_last_write, get, write_held_with,
};
use serde::Deserialize;
use serde_json::{Value, json};
use std::path::Path;

pub(super) fn definition() -> ToolDefinition {
    ToolDefinition {
        name: "create_project".into(),
        description: "Make or edit a Regent Create project: a motion, mockup or prototype. \
            `html` is index.html; `composition` is composition.json ({width, height (even), \
            fps and duration_s for a motion; none for a mockup or prototype, whose screens \
            are <section data-screen=\"Name\">}); `kind` is motion|mockup|prototype. Link \
            kit/regent.css and kit/regent.js (installed for you). Give `slug` to edit an \
            existing project: the old files are kept as a version. The poster is rendered \
            right away; a page that throws fails the call with its error and the previous \
            version stays. Returns {slug, dir, poster, stills?, version, blocked}; stills is \
            one picture of nine moments of a motion, each with its second; blocked lists URLs \
            the page may not load. poster is null when this machine could not render one \
            (no browser, renders busy): the project is saved and poster_error says why. \
            A motion's timeline is checked and a prototype's controls are clicked: \
            `warnings`, when present, says which frames are empty, what stands still, does \
            nothing or throws, and which words a phone app would cover or nobody could read \
            there; fix them before exporting. Bring clips, \
            music and pictures in with assets [{path, from: <file path>}]: Regent copies \
            them, and each video becomes a frame-exact proxy (`imported` gives its fps and \
            frames). On an edit, send only new or changed assets: the ones you leave out \
            are kept, and a `from` file sent again unchanged is not brought in again. \
            Follow the `create` skill. If the user could mean AI footage instead, ask first: \
            video_generation with `ask_which`."
            .into(),
        parameters: json!({
            "type": "object",
            "properties": {
                "slug": {"type": "string", "description": "Existing project to edit; leave out for a new one."},
                "title": {"type": "string", "description": "What it is called, as you want it shown."},
                "kind": {"type": "string", "enum": ["motion", "mockup", "prototype"]},
                "html": {"type": "string", "description": "The whole index.html."},
                "composition": {"type": ["string", "object"], "description": "composition.json as text or an object; kind and title are filled in."},
                "assets": {"type": "array", "items": {
                    "type": "object",
                    "properties": {
                        "path": {"type": "string", "description": "assets/<name>, relative, no '..'."},
                        "base64": {"type": "string", "description": "Small inline files only (50 MB a call)."},
                        "from": {"type": "string", "description": "A file to copy in (any path read_file may read, up to 2 GB). A video becomes a frame-exact proxy at the composition fps: name it assets/<name>.mp4, or .webm to keep transparency. Or sound:<id> for a sound from find_sounds. On an edit, send only new or changed files: assets left out are kept."}
                    },
                    "required": ["path"]
                }}
            },
            "required": ["title", "kind", "html", "composition"]
        }),
        toolset: "media".into(),
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    slug: Option<String>,
    title: String,
    kind: String,
    html: String,
    composition: Value,
    #[serde(default)]
    assets: Vec<Asset>,
}

pub(super) struct CreateProjectTool;

#[async_trait]
impl ToolExecutor for CreateProjectTool {
    async fn execute(&self, args: Value, ctx: &ToolContext) -> Result<String, RegentError> {
        Ok(match run(args, ctx).await {
            Ok(done) => done,
            Err(message) => tool_error_json(message),
        })
    }
}

/// The composition as text, with `kind` set from the argument. A kind that
/// disagrees with the composition's own is an error, not a silent pick.
fn composition_text(raw: &Value, kind: &str) -> Result<String, String> {
    let mut value = match raw {
        Value::String(text) => serde_json::from_str::<Value>(text)
            .map_err(|e| format!("composition is not valid JSON: {e}"))?,
        other => other.clone(),
    };
    let object = value
        .as_object_mut()
        .ok_or("composition must be a JSON object")?;
    match object.get("kind").and_then(Value::as_str) {
        Some(own) if own != kind => {
            return Err(format!(
                "kind is '{kind}' but composition.json says '{own}'; make them match"
            ));
        }
        _ => object.insert("kind".into(), kind.into()),
    };
    Ok(value.to_string())
}

/// The result, with the slug first so a truncated summary still holds it.
/// `stills` is there only for a motion, `warnings` only when there are some.
fn result_json(project: &Project, version: u32, poster: &Result<PosterReport, String>) -> String {
    let s = |v: &str| serde_json::to_string(v).expect("a string");
    let (path, blocked, why) = match poster {
        Ok(r) => {
            let mut more = String::new();
            if let Some(stills) = &r.stills {
                more += &format!(",\"stills\":{}", s(&stills.to_string_lossy()));
            }
            if !r.warnings.is_empty() {
                more += &format!(",\"warnings\":{}", json!(r.warnings));
            }
            (s(&r.path.to_string_lossy()), json!(r.blocked), more)
        }
        Err(why) => (
            "null".into(),
            json!([]),
            format!(",\"poster_error\":{}", s(why)),
        ),
    };
    format!(
        "{{\"slug\":{},\"dir\":{},\"poster\":{path},\"version\":{version},\"blocked\":{blocked}{why}}}",
        s(&project.slug),
        s(&project.dir.to_string_lossy()),
    )
}

/// What a saved write ends as once its poster was tried. Only the page's own
/// failure takes the write back. A machine that cannot render (no browser,
/// renders busy) keeps it and says why, so the model never "fixes" a page
/// that is fine, and a new project is never deleted for it.
pub(super) fn settle(
    root: &Path,
    project: &Project,
    poster: Result<PosterReport, MediaError>,
) -> Result<String, String> {
    let poster = match poster {
        Ok(report) => Ok(report),
        Err(why @ MediaError::Page(_)) => {
            // Never leave a version the page cannot show.
            let kept = discard_last_write(root, &project.slug).is_ok();
            let note = if kept {
                "the previous version was kept (or, for a new project, nothing was saved)"
            } else {
                "the project could not be rolled back; check it before exporting"
            };
            return Err(format!(
                "{why}. Fix this and call create_project again; {note}"
            ));
        }
        Err(other) => Err(other.to_string()),
    };
    let version = get(root, &project.slug).map_or(1, |d| d.version);
    Ok(result_json(project, version, &poster))
}

async fn run(args: Value, ctx: &ToolContext) -> Result<String, String> {
    let a: Args = serde_json::from_value(args)
        .map_err(|e| format!("invalid create_project arguments: {e}"))?;
    let comp = composition_text(&a.composition, a.kind.trim())?;
    let root = store_root(ctx);
    // A bad page is refused before minutes of proxy encoding (critic M8).
    check_page(&a.title, &a.html, &comp).map_err(|e| e.to_string())?;
    let intake = take_in(&a.assets, &comp, (&root, a.slug.as_deref()), ctx).await?;
    // Held from the write through the poster to any rollback (critic I3), so a
    // parallel call or a restore never lands in between.
    let (project, _held) = write_held_with(
        &root,
        a.slug.as_deref(),
        &a.title,
        &a.html,
        &comp,
        &intake.inline,
        &intake.files,
    )
    .map_err(|e| e.to_string())?;
    let done = settle(&root, &project, make_poster(&project).await)?;
    Ok(with_imported(done, &intake.files))
}
