//! A `captions` op's file: its staged name, and a check of its bytes before
//! ffmpeg's `subtitles` filter opens it. That filter picks a demuxer by
//! content and takes no whitelist, so a DASH manifest named `captions.srt`
//! would open other files on the PC, UNC paths (SMB) included.

use super::edit::EditOp;
use super::error::MediaError;
use std::path::Path;

/// A captions file may be at most 5 MB.
const MAX_CAPTIONS_BYTES: usize = 5 * 1024 * 1024;

fn invalid(m: &str) -> MediaError {
    MediaError::Invalid(m.into())
}

pub(super) fn captions_name(file: &str) -> Result<String, MediaError> {
    let ext = Path::new(file)
        .extension()
        .and_then(|e| e.to_str())
        .map(str::to_ascii_lowercase);
    match ext.as_deref() {
        Some(e @ ("srt" | "ass" | "vtt")) => Ok(format!("captions.{e}")),
        _ => Err(invalid("captions file must be .srt, .ass or .vtt")),
    }
}

/// The name a captions file is staged under in the run's folder.
pub fn staged_captions_name(op: &EditOp) -> Option<String> {
    match op {
        EditOp::Captions { file, .. } => captions_name(file).ok(),
        _ => None,
    }
}

/// Whether `bytes` are captions of the kind `staged` (`captions.<ext>`)
/// names: UTF-8 text that starts the way that format starts. A manifest or
/// list (`<MPD`, `#EXTM3U`, `ffconcat`) is refused wherever it sits.
pub fn captions_text(staged: &str, bytes: &[u8]) -> Result<(), MediaError> {
    if bytes.len() > MAX_CAPTIONS_BYTES {
        return Err(invalid("the captions file is over 5 MB"));
    }
    let text =
        std::str::from_utf8(bytes).map_err(|_| invalid("the captions file is not UTF-8 text"))?;
    let text = text.trim_start_matches('\u{feff}').trim_start();
    let lower = text.to_ascii_lowercase();
    if ["<mpd", "#extm3u", "ffconcat", "<?xml"]
        .iter()
        .any(|m| lower.contains(m))
    {
        return Err(invalid("the captions file is a playlist, not captions"));
    }
    let first = lower.lines().next().unwrap_or_default();
    let ok = match staged.rsplit('.').next() {
        Some("vtt") => first.starts_with("webvtt"),
        Some("ass") => first.starts_with("[script info]"),
        // SubRip: a cue number, or a cue's times straight away.
        Some("srt") => first.trim().parse::<u32>().is_ok() || first.contains("-->"),
        _ => false,
    };
    if ok {
        return Ok(());
    }
    Err(invalid(
        "the captions file does not start like its kind: .srt with a cue number, .vtt with \
         WEBVTT, .ass with [Script Info]",
    ))
}

#[cfg(test)]
#[path = "tests/edit_captions.rs"]
mod tests;
