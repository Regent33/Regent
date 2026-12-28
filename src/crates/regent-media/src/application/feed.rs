//! Feeding frames: seek and capture every frame at its exact moment, then
//! pipe the PNGs to ffmpeg or write them as files. Split from `render.rs`.

use crate::application::session::PageSession;
use crate::domain::composition::Composition;
use crate::domain::error::MediaError;
use crate::infra::encoder::ffmpeg;
use std::path::Path;
use std::process::Stdio;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::process::Command;
use tokio::sync::mpsc;

/// How many captured frames may wait for ffmpeg: capture overlaps encoding.
const FRAME_QUEUE: usize = 6;

/// The moment frame `i` shows, in virtual milliseconds.
fn frame_ms(comp: &Composition, i: u32) -> f64 {
    f64::from(i) * 1000.0 / f64::from(comp.fps.unwrap_or(30))
}

// Report at most 100 updates. Reserve the final 10% for encoding, probing and placement.
fn rendered(done: u32, total: u32, progress: &impl Fn(f32)) {
    let percent = done * 90 / total;
    if percent != (done - 1) * 90 / total {
        progress(percent as f32 / 100.0);
    }
}

async fn capture(session: &PageSession, comp: &Composition, i: u32) -> Result<Vec<u8>, MediaError> {
    session.seek(frame_ms(comp, i)).await?;
    session.capture_png().await
}

pub(super) async fn write_pngs(
    session: &PageSession,
    comp: &Composition,
    out: &Path,
    progress: &impl Fn(f32),
) -> Result<(), MediaError> {
    std::fs::create_dir_all(out)?;
    for i in 0..comp.frames() {
        let png = capture(session, comp, i).await?;
        std::fs::write(out.join(format!("frame_{:05}.png", i + 1)), png)?;
        rendered(i + 1, comp.frames(), progress);
    }
    Ok(())
}

pub(super) async fn pipe_to_ffmpeg(
    session: &PageSession,
    comp: &Composition,
    args: Vec<String>,
    progress: &impl Fn(f32),
) -> Result<(), MediaError> {
    let mut cmd = Command::new(ffmpeg()?);
    cmd.args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    crate::infra::process::prepare(&mut cmd);
    let mut child = cmd
        .spawn()
        .map_err(|e| MediaError::Ffmpeg(format!("cannot start ffmpeg: {e}")))?;
    let mut stdin = child.stdin.take().expect("stdin is piped");
    let mut stderr = child.stderr.take().expect("stderr is piped");
    let (tx, mut rx) = mpsc::channel::<Vec<u8>>(FRAME_QUEUE);
    let writer = tokio::spawn(async move {
        while let Some(png) = rx.recv().await {
            stdin.write_all(&png).await?;
        }
        stdin.shutdown().await
    });
    let errors = tokio::spawn(async move {
        let mut text = String::new();
        let _ = stderr.read_to_string(&mut text).await;
        text
    });

    let mut capture_error = None;
    for i in 0..comp.frames() {
        match capture(session, comp, i).await {
            Ok(png) => {
                // A closed channel means ffmpeg stopped; its own error explains why.
                if tx.send(png).await.is_err() {
                    break;
                }
                rendered(i + 1, comp.frames(), progress);
            }
            Err(e) => {
                capture_error = Some(e);
                break;
            }
        }
    }
    drop(tx);
    let wrote = writer.await;
    let status = child.wait().await?;
    let log = errors.await.unwrap_or_default();
    if let Some(e) = capture_error {
        return Err(e);
    }
    if !status.success() {
        let log = log.trim();
        let from = log.char_indices().rev().nth(599).map_or(0, |(i, _)| i);
        return Err(MediaError::Ffmpeg(format!(
            "exited with {status}: {}",
            &log[from..]
        )));
    }
    if let Ok(Err(e)) = wrote {
        return Err(MediaError::Ffmpeg(format!("could not feed frames: {e}")));
    }
    Ok(())
}
