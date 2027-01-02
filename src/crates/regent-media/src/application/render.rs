//! The render pipeline: open the composition, seek and capture every frame at
//! its exact moment, and feed the PNGs to ffmpeg (or write them as files).

use super::feed::{pipe_to_ffmpeg, write_pngs};
use super::output::{Partial, render_limit, slot, within};
use super::soundtrack::mixed;
use crate::application::session::PageSession;
use crate::domain::composition::{AudioTrack, Composition};
use crate::domain::error::MediaError;
use crate::domain::export::{ExportFormat, encoder_args};
use crate::domain::probe::{ProbeReport, check};
use crate::infra::encoder::encoders;
use crate::infra::frames::SOUND_JS;
use crate::infra::paths::plain;
use crate::infra::probe_run::probe;
use base64::Engine as _;
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// The longest sound a page may make, and how long it may take to make it.
const MAX_PAGE_SOUND_S: u32 = 120;
const PAGE_SOUND_WAIT: Duration = Duration::from_secs(60);
/// The most that sound can be as base64: 120 s of 48 kHz 16-bit stereo WAV.
/// The page runs `sound.js` itself, so its own checks can be worked around.
const MAX_PAGE_SOUND_B64: usize = (MAX_PAGE_SOUND_S as usize * 48_000 * 4 + 44).div_ceil(3) * 4;

#[derive(Debug, Clone, Serialize)]
pub struct RenderReport {
    pub path: PathBuf,
    pub frames: u32,
    pub elapsed_ms: u64,
    /// URLs the page tried to load that the lockdown refused.
    pub blocked: Vec<String>,
    /// Uncaught exceptions the page raised.
    pub page_errors: Vec<String>,
    /// What ffprobe read back from the file; `None` for a png sequence.
    pub probe: Option<ProbeReport>,
}

/// Soundtrack paths made absolute, each checked to exist inside the folder.
fn with_audio_paths(dir: &Path, comp: &Composition) -> Result<Composition, MediaError> {
    let root = dir.canonicalize().map(plain)?;
    let mut comp = comp.clone();
    for t in &mut comp.audio {
        let real = root
            .join(&t.file)
            .canonicalize()
            .map(plain)
            .ok()
            .filter(|p| p.is_file() && p.starts_with(&root));
        match real {
            Some(p) => t.file = p,
            None => {
                return Err(MediaError::Invalid(format!(
                    "audio file {} was not found in the composition folder",
                    t.file.display()
                )));
            }
        }
    }
    Ok(comp)
}

/// [`render_for`] in the owner's own session.
pub async fn render(dir: &Path, fmt: ExportFormat, out: &Path) -> Result<RenderReport, MediaError> {
    render_for(dir, fmt, out, false).await
}

/// Renders the composition in `dir` to `out` and returns where it landed:
/// `out`, or `out-2`... if another run took that name meanwhile. `out` must
/// not exist (a png sequence's `out` is a folder). The run writes to a name of
/// its own and takes the real one only after ffprobe agrees, so a failed or
/// stopped render leaves nothing at `out`. `untrusted` (a chat-platform
/// session) runs in the one slot such sessions share.
pub async fn render_for(
    dir: &Path,
    fmt: ExportFormat,
    out: &Path,
    untrusted: bool,
) -> Result<RenderReport, MediaError> {
    render_progress(dir, fmt, out, untrusted, &|_| {}).await
}

pub(super) async fn render_progress(
    dir: &Path,
    fmt: ExportFormat,
    out: &Path,
    untrusted: bool,
    progress: &impl Fn(f32),
) -> Result<RenderReport, MediaError> {
    let comp = Composition::load(dir)?;
    if out.exists() {
        return Err(MediaError::Invalid(format!(
            "{} already exists; choose another output name",
            out.display()
        )));
    }
    let comp = with_audio_paths(dir, &comp)?;
    if let Some(parent) = out.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let _slot = slot(untrusted).await?;
    let partial = Partial::beside(out);
    let video = fmt != ExportFormat::PngSequence;
    if video {
        // Checked before a browser starts; built again once page sound is known.
        encoder_args(&fmt, &comp, encoders().await?, None, partial.path())?;
    }
    let sound_dir = tempfile::tempdir()?;
    let started = Instant::now();
    let (session, probed) = within(render_limit(comp.frames()), "the render", async {
        let session = PageSession::open(dir, &comp).await?;
        let mut comp = comp.clone();
        if !video {
            write_pngs(&session, &comp, partial.path(), progress).await?;
        } else {
            if fmt.audio_codec().is_none() {
                comp.audio.clear();
            } else {
                comp.audio
                    .extend(page_sound(&session, sound_dir.path()).await?);
            }
            let sound = mixed(&comp, fmt, sound_dir.path()).await?;
            let sound = sound.as_ref().map(|(mix, master)| (mix.as_path(), *master));
            let args = encoder_args(&fmt, &comp, encoders().await?, sound, partial.path())?;
            pipe_to_ffmpeg(&session, &comp, args, progress).await?;
        }
        let probed = verify(&fmt, &comp, partial.path()).await?;
        Ok((session, probed))
    })
    .await?;
    Ok(RenderReport {
        path: partial.keep()?,
        frames: comp.frames(),
        elapsed_ms: started.elapsed().as_millis() as u64,
        blocked: session.blocked(),
        page_errors: session.page_errors(),
        probe: probed,
    })
}

/// Sound the page makes itself (`window.__regentSound`, rendered offline so
/// it repeats exactly), as a track from 0 s; `None` when the page makes none.
/// Anything wrong is the page's fault, named before any frame is rendered.
async fn page_sound(session: &PageSession, dir: &Path) -> Result<Option<AudioTrack>, MediaError> {
    let expr = format!("window.__regentSound ? ({SOUND_JS})({MAX_PAGE_SOUND_S}) : null");
    let page = |m: String| MediaError::Page(format!("window.__regentSound failed: {m}"));
    let got = tokio::time::timeout(PAGE_SOUND_WAIT, session.eval(&expr))
        .await
        .map_err(|_| {
            page(format!(
                "it did not finish within {} s",
                PAGE_SOUND_WAIT.as_secs()
            ))
        })?
        .map_err(|e| match e {
            MediaError::Page(m) => page(m),
            other => other,
        })?;
    let Some(text) = got.as_str() else {
        return Ok(None);
    };
    if text.len() > MAX_PAGE_SOUND_B64 {
        return Err(page(format!(
            "its sound is over {MAX_PAGE_SOUND_S} s of 48 kHz stereo"
        )));
    }
    let wav = base64::engine::general_purpose::STANDARD
        .decode(text)
        .map_err(|e| page(format!("its WAV was not base64: {e}")))?;
    // What ffmpeg opens is a WAV, whatever the page did to btoa (critic C1).
    if !(wav.len() >= 44 && wav.starts_with(b"RIFF") && &wav[8..12] == b"WAVE") {
        return Err(page("what it returned is not a WAV".into()));
    }
    let file = dir.join("page-sound.wav");
    std::fs::write(&file, wav)?;
    Ok(Some(AudioTrack::whole(file)))
}

/// ffprobe the export and refuse it if it is not what was asked for.
async fn verify(
    fmt: &ExportFormat,
    comp: &Composition,
    out: &Path,
) -> Result<Option<ProbeReport>, MediaError> {
    if *fmt == ExportFormat::PngSequence {
        return Ok(None);
    }
    let report = probe(out).await?;
    let mismatches = check(&report, fmt, comp);
    if mismatches.is_empty() {
        return Ok(Some(report));
    }
    Err(MediaError::Probe(format!(
        "the export does not match the composition: {}",
        mismatches.join("; ")
    )))
}

#[cfg(test)]
#[path = "tests/render_sound.rs"]
pub(crate) mod sound_tests;
#[cfg(test)]
#[path = "tests/render.rs"]
mod tests;
