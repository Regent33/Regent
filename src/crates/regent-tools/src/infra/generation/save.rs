//! Where a generated file goes: `artifacts/image-gen`, `video-gen` or
//! `audio-gen`, under a new name, and only once it is known to be what was
//! asked for.

use crate::domain::entities::ToolContext;
use crate::infra::video::paths::absolute;
use std::io::Read;
use std::path::{Path, PathBuf};
use tempfile::NamedTempFile;

pub(super) const IMAGE_CAP: u64 = 50 * 1024 * 1024;
pub(super) const VIDEO_CAP: u64 = 500 * 1024 * 1024;
pub(super) const AUDIO_CAP: u64 = 500 * 1024 * 1024;

/// The folder, made before anything is paid for.
pub(super) fn folder(ctx: &ToolContext, name: &str) -> Result<PathBuf, String> {
    let artifacts = ctx.artifacts_dir.clone();
    let dir = artifacts.unwrap_or_else(|| "artifacts".into()).join(name);
    let dir = ctx.resolve(&dir.to_string_lossy());
    let dir = absolute(&dir.map_err(|e| e.to_string())?)?;
    std::fs::create_dir_all(&dir)
        .map_err(|e| format!("can't make the folder {}: {e}", dir.display()))?;
    Ok(dir)
}

/// A file to download into. It is gone again unless `keep` keeps it.
pub(super) fn blank(dir: &Path) -> Result<NamedTempFile, String> {
    tempfile::Builder::new()
        .prefix(".making-")
        .tempfile_in(dir)
        .map_err(|e| format!("can't write in {}: {e}", dir.display()))
}

pub(super) fn keep(file: NamedTempFile, stem: &str, ext: &str) -> Result<PathBuf, String> {
    let name = format!("{stem}-{}.{ext}", uuid::Uuid::new_v4().simple());
    let path = file.path().with_file_name(name);
    file.persist_noclobber(&path)
        .map_err(|e| format!("can't save {}: {e}", path.display()))?;
    Ok(path)
}

/// The ending for this picture, once all of it opens. A drawing (SVG) is text:
/// some models make nothing else, and it is paid for.
pub(super) fn image_ending(bytes: &[u8]) -> Result<&'static str, String> {
    let start = String::from_utf8_lossy(&bytes[..bytes.len().min(1024)]);
    let start = start.trim_start();
    if start.starts_with("<svg") || (start.starts_with("<?xml") && start.contains("<svg")) {
        return Ok("svg");
    }
    let not_one = |_| "what came back isn't a picture that opens".to_owned();
    let format = image::guess_format(bytes).map_err(not_one)?;
    image::load_from_memory_with_format(bytes, format).map_err(not_one)?;
    Ok(format.extensions_str().first().copied().unwrap_or("png"))
}

/// The ending for this clip, from how the file starts.
pub(super) fn video_ending(file: &Path) -> Result<&'static str, String> {
    let start = start_of(file)?;
    if &start[4..8] == b"ftyp" {
        return Ok("mp4");
    }
    if start.starts_with(&[0x1A, 0x45, 0xDF, 0xA3]) {
        return Ok("webm");
    }
    Err("what came back isn't a video".to_owned())
}

/// The ending for this sound, from how the file starts.
pub(super) fn audio_ending(file: &Path) -> Result<&'static str, String> {
    let start = start_of(file)?;
    match &start[..4] {
        b"RIFF" if &start[8..] == b"WAVE" => Ok("wav"),
        b"fLaC" => Ok("flac"),
        b"OggS" => Ok("ogg"),
        [b'I', b'D', b'3', _] => Ok("mp3"),
        // An MP3 without a title starts with its first frame.
        [0xFF, next, ..] if next & 0xE6 == 0xE2 => Ok("mp3"),
        _ => Err("what came back isn't a sound".to_owned()),
    }
}

fn start_of(file: &Path) -> Result<[u8; 12], String> {
    let mut start = [0u8; 12];
    std::fs::File::open(file)
        .and_then(|mut f| f.read_exact(&mut start))
        .map_err(|_| "what came back is empty".to_owned())?;
    Ok(start)
}
