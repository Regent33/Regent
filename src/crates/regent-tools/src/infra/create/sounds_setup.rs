//! `setup_sounds`: install the Regent CC0 sound pack from Regent's own GitHub
//! release (tag `sounds-v1`) after the user approves the exact URL, size,
//! SHA-256 and licence. Only the pack's own files are extracted (index,
//! licence, credits and `<category>/<name>.<ogg|wav|mp3>`); anything else, or
//! a pack without its licence, installs nothing.
//!
//! The pin is the uploaded asset itself (published 2026-11-28). A new pack is
//! a new tag (`sounds-v2`) and a new pin, never a replaced asset
//! (docs/superpowers/plans/2026-11-22-d2-sound-pack-release.md).

use super::sounds::{PACK_DIR, load, valid_id};
use crate::domain::contracts::ToolExecutor;
use crate::domain::entities::ToolContext;
use crate::infra::video::{Fetcher, Http, Pin, fetch_pinned, refuse_untrusted};
use async_trait::async_trait;
use regent_kernel::{RegentError, ToolDefinition, tool_error_json};
use serde_json::{Value, json};
use std::path::Path;
use std::sync::Arc;

pub(crate) const PACK: Pin = Pin {
    tool: "setup_sounds",
    what: "the Regent CC0 sound pack (175 sounds curated from Kenney.nl)",
    url: "https://github.com/Regent33/Regent/releases/download/sounds-v1/regent-sounds-v1.zip",
    bytes: 3_103_214,
    sha256: "BEB7A9F95535EB68F854B710A75A19FC30D712397A16780DC93FC47046182E18",
    licence: "CC0 1.0",
};
const CAP: u64 = 64 * 1024 * 1024;
/// What the pack may unpack to, all files together (a zip bomb stops here).
const MAX_UNPACKED: u64 = 200 * 1024 * 1024;
const ROOT: &str = "regent-sounds-v1/";

pub(super) fn definition() -> ToolDefinition {
    ToolDefinition {
        name: "setup_sounds".into(),
        description: "Install the Regent CC0 sound pack (175 effects and jingles from \
            Kenney.nl, CC0 1.0) so find_sounds and create_project's from: \"sound:<id>\" work. \
            It tells the user the exact URL, size, SHA-256 and licence and installs only \
            after they approve. Takes no arguments. Returns {ok, pack, sounds}."
            .into(),
        parameters: json!({"type": "object", "properties": {}}),
        toolset: "media".into(),
    }
}

pub(super) struct SetupSoundsTool {
    fetcher: Arc<dyn Fetcher>,
    pin: Pin,
}

impl SetupSoundsTool {
    pub(super) fn real() -> Self {
        Self {
            fetcher: Arc::new(Http { cap: CAP }),
            pin: PACK,
        }
    }

    #[cfg(test)]
    pub(super) fn with(fetcher: Arc<dyn Fetcher>, pin: Pin) -> Self {
        Self { fetcher, pin }
    }

    async fn setup(&self, ctx: &ToolContext) -> Result<Value, String> {
        refuse_untrusted(&self.pin, ctx)?;
        let pack = ctx
            .regent_home()
            .ok_or("no Regent home folder is known")?
            .join(PACK_DIR);
        if let Some(sounds) = load(&pack).ok().filter(|sounds| {
            !sounds.is_empty()
                && pack.join("LICENSE.txt").is_file()
                && sounds.iter().all(|s| pack.join(&s.file).is_file())
        }) {
            return Ok(
                json!({"ok": true, "already_installed": true, "pack": pack, "sounds": sounds.len()}),
            );
        }
        let parent = pack.parent().expect("the pack sits in a folder");
        let zip = fetch_pinned(&self.pin, self.fetcher.as_ref(), ctx, parent).await?;
        let staging = tempfile::Builder::new()
            .prefix(".sounds-")
            .tempdir_in(parent)
            .map_err(|e| e.to_string())?;
        unpack(zip.path(), staging.path())?;
        if !staging.path().join("LICENSE.txt").is_file() {
            return Err("the pack has no LICENSE.txt, so it was not installed".into());
        }
        let sounds = load(staging.path())?;
        if sounds.is_empty() {
            return Err("the sound index is empty".into());
        }
        if let Some(missing) = sounds
            .iter()
            .find(|s| !staging.path().join(&s.file).is_file())
        {
            return Err(format!(
                "the pack lists {} but lacks its file; nothing was installed",
                missing.id
            ));
        }
        replace_pack(&pack, staging.path())?;
        Ok(json!({"ok": true, "pack": pack, "sounds": sounds.len(), "licence": self.pin.licence}))
    }
}

/// Keep the old pack recoverable until the validated replacement is live.
/// The caller owns the staging directory and cleans it on every error.
fn replace_pack(pack: &Path, staging: &Path) -> Result<(), String> {
    let rename = |a: &Path, b: &Path| std::fs::rename(a, b).map_err(|e| e.to_string());
    if !pack.exists() {
        return rename(staging, pack);
    }
    if !pack.is_dir() || pack.is_symlink() {
        return Err("expected a local sound pack directory".into());
    }
    let backup = tempfile::Builder::new()
        .prefix(".previous-sounds-")
        .tempdir_in(pack.parent().expect("pack has a parent"))
        .map_err(|e| e.to_string())?;
    let saved = backup.path().join("pack");
    rename(pack, &saved)?;
    if let Err(error) = rename(staging, pack) {
        if let Err(restore) = rename(&saved, pack) {
            let path = backup.keep();
            return Err(format!(
                "install failed ({error}), restore failed ({restore}). Previous pack saved in {}",
                path.display()
            ));
        }
        return Err(error);
    }
    Ok(())
}

#[cfg(test)]
#[test]
fn failed_swap_restores_previous_pack() {
    let home = tempfile::tempdir().unwrap();
    let pack = home.path().join("pack");
    std::fs::create_dir(&pack).unwrap();
    std::fs::write(pack.join("old"), b"clip").unwrap();
    assert!(replace_pack(&pack, &home.path().join("missing")).is_err());
    assert_eq!(std::fs::read(pack.join("old")).unwrap(), b"clip");
    assert_eq!(std::fs::read_dir(home.path()).unwrap().count(), 1);
}

/// Whether `rest` (a path inside the pack) is one of the pack's own files.
fn allowed(rest: &str) -> bool {
    if ["index.json", "LICENSE.txt", "CREDITS.txt"].contains(&rest) {
        return true;
    }
    rest.rsplit_once('.')
        .is_some_and(|(id, ext)| valid_id(id) && ["ogg", "wav", "mp3"].contains(&ext))
}

/// Writes the pack's own files from `zip` into `to`; any other entry stops it.
fn unpack(zip: &Path, to: &Path) -> Result<(), String> {
    let file = std::fs::File::open(zip).map_err(|e| e.to_string())?;
    let mut zip = zip::ZipArchive::new(file).map_err(|e| format!("the pack is not a zip: {e}"))?;
    let mut total = 0u64;
    for i in 0..zip.len() {
        let mut entry = zip.by_index(i).map_err(|e| e.to_string())?;
        let name = entry.name().map_err(|e| e.to_string())?.replace('\\', "/");
        if entry.is_dir() {
            continue;
        }
        let rest = name
            .strip_prefix(ROOT)
            .filter(|r| allowed(r))
            .ok_or_else(|| {
                format!("the pack holds an unexpected file '{name}'; nothing was installed")
            })?;
        total = total.saturating_add(entry.size());
        if total > MAX_UNPACKED {
            return Err("the pack unpacks to more than 200 MB; nothing was installed".into());
        }
        let target = to.join(rest);
        std::fs::create_dir_all(target.parent().expect("inside the pack"))
            .map_err(|e| e.to_string())?;
        let mut out = std::fs::File::create(&target).map_err(|e| e.to_string())?;
        let size = entry.size();
        let mut limited = std::io::Read::take(&mut entry, size + 1);
        if std::io::copy(&mut limited, &mut out).map_err(|e| e.to_string())? != size {
            return Err("sound size differs from the index".into());
        }
    }
    Ok(())
}

#[async_trait]
impl ToolExecutor for SetupSoundsTool {
    async fn execute(&self, _args: Value, ctx: &ToolContext) -> Result<String, RegentError> {
        Ok(match self.setup(ctx).await {
            Ok(done) => done.to_string(),
            Err(message) => tool_error_json(message),
        })
    }
}
