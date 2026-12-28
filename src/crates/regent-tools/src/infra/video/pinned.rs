//! An approval-gated, SHA-256 pinned download for `setup_matting` and
//! `setup_sounds`: refused in a chat-platform session, named in full (URL,
//! size, hash, licence) before it starts, and checked before anything is
//! kept. It streams through `download.rs`, like `setup_ffmpeg`.

use super::download::Fetcher;
use super::ffmpeg_setup::sha256_hex;
use crate::domain::entities::ToolContext;
use std::path::Path;

/// One pinned file.
#[derive(Clone, Copy)]
pub(crate) struct Pin {
    pub tool: &'static str,
    pub what: &'static str,
    pub url: &'static str,
    pub bytes: u64,
    pub sha256: &'static str,
    pub licence: &'static str,
}

/// The refusal for a chat-platform session, before anything is asked.
pub(crate) fn refuse_untrusted(pin: &Pin, ctx: &ToolContext) -> Result<(), String> {
    if !ctx.is_untrusted() {
        return Ok(());
    }
    Err(format!(
        "{} downloads and installs files, so it only runs in a session the user started; \
         ask them to run it themselves.",
        pin.tool
    ))
}

/// Whether `file` is already the pinned file.
pub(crate) fn installed(pin: &Pin, file: &Path) -> bool {
    file.is_file() && sha256_hex(file).is_ok_and(|h| h.eq_ignore_ascii_case(pin.sha256))
}

/// The download, approved and checked, as a temporary file inside `dir` (the
/// same disk, so the caller renames it into place). On any failure nothing is
/// left behind: the temporary file goes when dropped.
pub(crate) async fn fetch_pinned(
    pin: &Pin,
    fetcher: &dyn Fetcher,
    ctx: &ToolContext,
    dir: &Path,
) -> Result<tempfile::NamedTempFile, String> {
    refuse_untrusted(pin, ctx)?;
    let action = format!(
        "download {} ({:.1} MB, licence {}) from {}, check its SHA-256 is {}, and install it \
         into {}",
        pin.what,
        pin.bytes as f64 / 1_000_000.0,
        pin.licence,
        pin.url,
        pin.sha256,
        dir.display()
    );
    let decision = ctx.approval.request(pin.tool, &action, "download").await;
    if decision.denied() {
        return Err(match decision.feedback() {
            Some(why) => format!("{} was denied: {why}", pin.tool),
            None => format!(
                "{} was denied by the user; nothing was downloaded.",
                pin.tool
            ),
        });
    }
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let tmp = tempfile::Builder::new()
        .prefix(".download-")
        .tempfile_in(dir)
        .map_err(|e| e.to_string())?;
    fetcher.fetch(pin.url, tmp.path()).await?;
    let got = sha256_hex(tmp.path()).map_err(|e| e.to_string())?;
    if !got.eq_ignore_ascii_case(pin.sha256) {
        return Err(format!(
            "the download's SHA-256 is {got}, not the approved {}; nothing was installed.",
            pin.sha256
        ));
    }
    Ok(tmp)
}
