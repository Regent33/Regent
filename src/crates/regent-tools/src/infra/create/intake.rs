//! The assets a `create_project` call brings: inline base64, or a file named
//! by path (`from`). A path goes through the same jail as `read_file` and is
//! copied by Rust, so the model never carries the bytes; a video becomes a
//! frame-exact proxy (`regent_media::application::import`).

use super::sounds::{load, pack_dir, resolve};
use crate::domain::entities::ToolContext;
use crate::infra::video::paths::absolute;
use base64::Engine as _;
use regent_media::Composition;
use regent_media::application::import::{Imported, import_assets};
use regent_media::application::project::existing_dir;
use serde::Deserialize;
use serde_json::json;
use std::path::{Path, PathBuf};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Asset {
    path: String,
    base64: Option<String>,
    from: Option<String>,
}

/// What one call brings. `files` wait in a scratch folder inside the store
/// (same disk, so the write moves them by a rename); it goes when this drops.
pub(super) struct Intake {
    pub inline: Vec<(String, Vec<u8>)>,
    pub files: Vec<Imported>,
    _scratch: Option<tempfile::TempDir>,
}

fn decode(path: &str, text: &str) -> Result<Vec<u8>, String> {
    base64::engine::general_purpose::STANDARD
        .decode(text.trim())
        .map_err(|e| format!("asset {path} is not valid base64: {e}"))
}

/// A `from` path, through the session's jail (and, for a chat platform, its
/// seal: the owner's files are out of reach). `sound:<id>` names a sound in
/// the CC0 pack instead, and resolves inside the pack only.
fn source(ctx: &ToolContext, path: &str) -> Result<PathBuf, String> {
    if let Some(id) = path.strip_prefix("sound:") {
        let dir = pack_dir(ctx).ok_or("no Regent home folder is known")?;
        return resolve(&dir, &load(&dir)?, id);
    }
    let resolved = ctx.resolve(path).map_err(|e| e.to_string())?;
    absolute(&resolved)
}

/// Checks and gathers the assets. Every path is resolved before any file is
/// copied or encoded; `comp_json` gives a proxy its frame rate. An edit of
/// `slug` keeps what an unchanged `from` already made there.
pub(super) async fn take_in(
    assets: &[Asset],
    comp_json: &str,
    (store, slug): (&Path, Option<&str>),
    ctx: &ToolContext,
) -> Result<Intake, String> {
    let (mut inline, mut from) = (Vec::new(), Vec::new());
    for a in assets {
        match (&a.base64, &a.from) {
            (Some(b), None) => inline.push((a.path.clone(), decode(&a.path, b)?)),
            (None, Some(f)) => from.push((a.path.clone(), source(ctx, f)?)),
            _ => {
                return Err(format!(
                    "asset {} needs base64 or from (one of them)",
                    a.path
                ));
            }
        }
    }
    if from.is_empty() {
        return Ok(Intake {
            inline,
            files: Vec::new(),
            _scratch: None,
        });
    }
    let comp = Composition::parse(comp_json).map_err(|e| e.to_string())?;
    std::fs::create_dir_all(store).map_err(|e| e.to_string())?;
    let scratch = tempfile::Builder::new()
        .prefix(".import-")
        .tempdir_in(store)
        .map_err(|e| e.to_string())?;
    let project = match slug {
        Some(s) => existing_dir(store, s).map_err(|e| e.to_string())?,
        None => None,
    };
    let files = import_assets(
        &from,
        &comp,
        scratch.path(),
        ctx.is_untrusted(),
        project.as_deref(),
    )
    .await
    .map_err(|e| e.to_string())?;
    Ok(Intake {
        inline,
        files,
        _scratch: Some(scratch),
    })
}

/// `text` (a result object) with the proxies made, so the model knows each
/// clip's rate and length. Files copied as they are need no word.
pub(super) fn with_imported(mut text: String, files: &[Imported]) -> String {
    let proxies: Vec<&Imported> = files.iter().filter(|f| f.codec != "copy").collect();
    if proxies.is_empty() || !text.ends_with('}') {
        return text;
    }
    text.pop();
    format!("{text},\"imported\":{}}}", json!(proxies))
}
