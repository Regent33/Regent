//! One video brought in by path becomes an all-intra proxy: at the
//! composition's frame rate, turned upright, no bigger than twice the
//! composition, and stopped at the room the project has left (critic I1).

use super::import::{Imported, ext_of};
use super::output::step_limit;
use crate::domain::composition::{Composition, Kind};
use crate::domain::error::MediaError;
use crate::domain::export::LOCAL_ONLY;
use crate::infra::ffmpeg_run::ffmpeg_run;
use crate::infra::probe_run::probe;
use std::path::Path;

fn invalid(m: String) -> MediaError {
    MediaError::Invalid(m)
}

/// The proxy's encoder: H.264 for `.mp4`, VP9 for `.webm` (keeping alpha).
pub(super) fn codec_args(path: &str, alpha: bool) -> Result<Vec<&'static str>, MediaError> {
    let stem = path.rsplit_once('.').map_or(path, |(s, _)| s);
    match (ext_of(Path::new(path)).as_str(), alpha) {
        ("mp4", false) => Ok(vec![
            "-c:v",
            "libx264",
            "-g",
            "1",
            "-crf",
            "16",
            "-preset",
            "veryfast",
            "-pix_fmt",
            "yuv420p",
            "-movflags",
            "+faststart",
            "-c:a",
            "aac",
            "-b:a",
            "192k",
        ]),
        ("mp4", true) => Err(invalid(format!(
            "{path}: the clip is transparent and mp4 would drop that; name it {stem}.webm to keep it"
        ))),
        ("webm", alpha) => Ok(vec![
            "-c:v",
            "libvpx-vp9",
            "-g",
            "1",
            "-crf",
            "24",
            "-b:v",
            "0",
            "-row-mt",
            "1",
            "-deadline",
            "good",
            "-cpu-used",
            "4",
            "-auto-alt-ref",
            "0",
            "-pix_fmt",
            if alpha { "yuva420p" } else { "yuv420p" },
            "-c:a",
            "libopus",
            "-b:a",
            "160k",
        ]),
        _ => Err(invalid(format!(
            "{path}: a video becomes a frame-exact proxy, so name it {stem}.mp4 (or {stem}.webm \
             to keep transparency)"
        ))),
    }
}

/// The rate a proxy is made at: the composition's (a mockup's or
/// prototype's: the clip's own, rounded).
pub(super) fn proxy_fps(comp: &Composition, clip_fps: f64) -> u32 {
    match comp.kind {
        Kind::Motion => comp.fps.unwrap_or(30),
        _ => (clip_fps.round() as u32).clamp(1, 60),
    }
}

/// An all-intra copy of `src` with its first sound track, at most `room`
/// bytes: a proxy that reaches that is refused, not kept cut short.
pub(super) async fn proxy(
    path: &str,
    src: &Path,
    comp: &Composition,
    to: &Path,
    room: u64,
) -> Result<Imported, MediaError> {
    let p = probe(src).await?;
    let codec = codec_args(path, p.alpha)?;
    let fps = proxy_fps(comp, p.fps);
    let mut args = proxy_args(src, (fps, (comp.width, comp.height)), &codec, to);
    // ffmpeg stops writing at the room left, so a huge proxy never fills the disk.
    let out = args.pop().expect("the output is last");
    args.extend(["-fs".into(), room.to_string(), out]);
    let dir = to.parent().unwrap_or(Path::new("."));
    ffmpeg_run(&args, dir, step_limit(p.duration_s()))
        .await
        .map_err(|e| MediaError::Ffmpeg(format!("making a proxy of {}: {e}", src.display())))?;
    if std::fs::metadata(to).map_or(0, |m| m.len()) >= room {
        return Err(invalid(format!(
            "the proxy of {} would take this project past the 4 GB one project may use. Trim \
             the clip first (edit_video), or start a new project.",
            src.display()
        )));
    }
    let q = probe(to).await?;
    Ok(Imported {
        path: path.to_owned(),
        file: to.to_path_buf(),
        codec: q.codec,
        fps: q.fps,
        frames: q.frames,
        has_audio: q.has_audio,
        source: None,
    })
}

/// The proxy's ffmpeg command line: `src` read through [`LOCAL_ONLY`], at
/// `fps`, scaled down (never up) to fit twice the composition's `box_size`,
/// so a 4K phone clip in a 1080p project is not stored at 4K (critic I1).
pub(super) fn proxy_args(
    src: &Path,
    (fps, (bw, bh)): (u32, (u32, u32)),
    codec: &[&str],
    to: &Path,
) -> Vec<String> {
    let mut args: Vec<String> = ["-hide_banner", "-loglevel", "error", "-n"]
        .into_iter()
        .chain(LOCAL_ONLY)
        .map(String::from)
        .collect();
    args.extend(["-i".into(), src.to_string_lossy().into_owned()]);
    let rest = [
        "-map",
        "0:v:0",
        "-map",
        "0:a:0?",
        "-sn",
        "-dn",
        "-map_metadata",
        "-1",
    ];
    args.extend(rest.map(String::from));
    let (bw, bh) = (2 * bw, 2 * bh);
    let fit = format!(
        "scale='min(iw,{bw})':'min(ih,{bh})':force_original_aspect_ratio=decrease:force_divisible_by=2"
    );
    args.extend(["-vf".into(), format!("fps={fps},{fit}")]);
    args.extend(codec.iter().map(|a| (*a).to_owned()));
    args.push(to.to_string_lossy().into_owned());
    args
}
