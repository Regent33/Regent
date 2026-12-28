//! The cut-out's frame loop, on threads of its own (critic I8). ffmpeg decodes
//! each frame twice, at full size and at the model's size (scaled by ffmpeg's
//! own threads); a few model workers take frames as they come; one thread
//! puts the mattes back in order, smooths them, stretches them to full size
//! and feeds the encoder. So decode, model and encode overlap, and memory
//! stays at a few frames.

use crate::domain::error::MediaError;
use crate::domain::export::LOCAL_ONLY;
use crate::domain::matte::{Keep, frame_out, model_size, smooth, upscale};
use crate::domain::probe::ProbeReport;
use crate::infra::encoder::ffmpeg;
use crate::infra::process::last_words;
use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::path::Path;
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, SyncSender, sync_channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// One model: a frame at `model_size` in, one alpha byte a pixel out.
pub(crate) type Model = Box<dyn FnMut(&[u8]) -> Result<Vec<u8>, MediaError> + Send>;
/// A frame's number, its full-size RGB, and its small RGB or its matte.
type Frame = (usize, Vec<u8>, Vec<u8>);

/// The rate every decode and the encoder run at: the clip's real rate, so a
/// variable-rate phone clip comes out constant and as long as it was (I4).
pub(crate) fn rate_of(p: &ProbeReport) -> String {
    p.fps.clamp(1.0, 60.0).to_string()
}

/// One decode of `input` to raw RGB on stdout, at `size` when given.
fn decode_args(input: &Path, rate: &str, size: Option<(u32, u32)>) -> Vec<String> {
    let mut vf = format!("fps={rate}");
    if let Some((w, h)) = size {
        vf += &format!(",scale={w}:{h}:flags=bilinear");
    }
    let mut a: Vec<String> = ["-v", "error"]
        .into_iter()
        .chain(LOCAL_ONLY)
        .map(String::from)
        .collect();
    a.extend(["-i".into(), input.to_string_lossy().into_owned()]);
    a.extend(
        [
            "-map", "0:v:0", "-vf", &vf, "-f", "rawvideo", "-pix_fmt", "rgb24", "-",
        ]
        .map(String::from),
    );
    a
}

fn spawn(args: &[String], stdin: Stdio, stdout: Stdio) -> Result<Child, MediaError> {
    let mut cmd = Command::new(ffmpeg()?);
    cmd.args(args)
        .stdin(stdin)
        .stdout(stdout)
        .stderr(Stdio::piped());
    crate::infra::process::prepare_std(&mut cmd);
    cmd.spawn()
        .map_err(|e| MediaError::Ffmpeg(format!("cannot start ffmpeg: {e}")))
}

/// Decode, add alpha, encode, with one worker per model in `models` (fakes
/// in tests). Past `limit`, or on any error, everything stops and every
/// ffmpeg is killed.
pub(crate) fn pipe(
    input: &Path,
    p: &ProbeReport,
    encode: Vec<String>,
    keep: Keep,
    plate: Option<Vec<u8>>,
    models: Vec<Model>,
    limit: Duration,
) -> Result<(), MediaError> {
    let (full, small) = ((p.width, p.height), model_size(p.width, p.height));
    let rate = rate_of(p);
    let mut dec = spawn(
        &decode_args(input, &rate, None),
        Stdio::null(),
        Stdio::piped(),
    )?;
    let mut dec_small = spawn(
        &decode_args(input, &rate, Some(small)),
        Stdio::null(),
        Stdio::piped(),
    )?;
    let mut enc = spawn(&encode, Stdio::piped(), Stdio::null())?;
    let (from, from_small) = (
        dec.stdout.take().expect("piped"),
        dec_small.stdout.take().expect("piped"),
    );
    let to = enc.stdin.take().expect("piped");
    let said = [&mut dec, &mut dec_small, &mut enc].map(last_words);
    let (started, stop, n) = (Instant::now(), AtomicBool::new(false), models.len());
    let done = std::thread::scope(|scope| {
        let (frames_tx, frames) = sync_channel::<Frame>(n + 1);
        let (mattes, mattes_rx) = sync_channel::<Frame>(2 * n);
        let frames = Arc::new(Mutex::new(frames));
        let stop = &stop;
        let reader =
            scope.spawn(move || read_pairs(from, from_small, (full, small), frames_tx, stop));
        let workers: Vec<_> = models
            .into_iter()
            .map(|mut model| {
                let (frames, mattes) = (frames.clone(), mattes.clone());
                scope.spawn(move || {
                    let ran = work(&mut model, &frames, &mattes, stop, (started, limit));
                    if ran.is_err() {
                        stop.store(true, Ordering::Relaxed);
                    }
                    ran
                })
            })
            .collect();
        // Only the workers hold these now: when they stop, the reader and the
        // writer see it and stop too.
        drop((frames, mattes));
        let plate = plate.as_deref();
        let writer = scope.spawn(move || write_frames(to, mattes_rx, (full, small), keep, plate));
        let joined = |t: std::thread::ScopedJoinHandle<'_, Result<(), MediaError>>| {
            t.join()
                .unwrap_or_else(|_| Err(MediaError::Ffmpeg("a cut-out thread panicked".into())))
        };
        let ran = workers.into_iter().map(joined).fold(Ok(()), Result::and);
        ran.and(joined(reader)).and(joined(writer))
    });
    if done.is_err() {
        let _ = (dec.kill(), dec_small.kill(), enc.kill());
    }
    let ends = [dec.wait()?, dec_small.wait()?, enc.wait()?];
    done?;
    for (what, (end, said)) in ["decoding", "decoding", "encoding"]
        .iter()
        .zip(ends.iter().zip(said))
    {
        if !end.success() {
            let log = said.join().unwrap_or_default();
            return Err(MediaError::Ffmpeg(format!("{what} the cut-out: {log}")));
        }
    }
    Ok(())
}

/// One worker: frames in, mattes out, until there are no more or one fails.
fn work(
    model: &mut Model,
    frames: &Mutex<Receiver<Frame>>,
    mattes: &SyncSender<Frame>,
    stop: &AtomicBool,
    (started, limit): (Instant, Duration),
) -> Result<(), MediaError> {
    while !stop.load(Ordering::Relaxed) {
        let Ok((i, rgb, tiny)) = frames.lock().expect("never poisoned").recv() else {
            return Ok(());
        };
        if started.elapsed() > limit {
            return Err(MediaError::Ffmpeg(format!(
                "the cut-out did not finish within {} s and was stopped",
                limit.as_secs()
            )));
        }
        // A closed channel means the encoder stopped; its error says why.
        if mattes.send((i, rgb, model(&tiny)?)).is_err() {
            return Ok(());
        }
    }
    Ok(())
}

/// Pairs each full-size frame with the same frame at the model's size.
fn read_pairs(
    mut from: ChildStdout,
    mut from_small: ChildStdout,
    ((w, h), (mw, mh)): ((u32, u32), (u32, u32)),
    tx: SyncSender<Frame>,
    stop: &AtomicBool,
) -> Result<(), MediaError> {
    for i in 0.. {
        let mut rgb = vec![0u8; (w * h * 3) as usize];
        if stop.load(Ordering::Relaxed) || !read_frame(&mut from, &mut rgb)? {
            break;
        }
        let mut tiny = vec![0u8; (mw * mh * 3) as usize];
        if !read_frame(&mut from_small, &mut tiny)? {
            return Err(MediaError::Ffmpeg(
                "the two decodes gave different frame counts".into(),
            ));
        }
        // A closed channel means the models stopped; their error says why.
        if tx.send((i, rgb, tiny)).is_err() {
            break;
        }
    }
    Ok(())
}

/// Puts the mattes back in order, smooths each against the one before,
/// stretches it to full size and writes the frame to the encoder; dropping
/// `to` at the end tells the encoder there are no more.
fn write_frames(
    mut to: ChildStdin,
    mattes: Receiver<Frame>,
    (full, small): ((u32, u32), (u32, u32)),
    keep: Keep,
    plate: Option<&[u8]>,
) -> Result<(), MediaError> {
    let (mut waiting, mut next) = (BTreeMap::new(), 0);
    let mut prev: Option<Vec<f32>> = None;
    for (i, rgb, alpha) in mattes {
        waiting.insert(i, (rgb, alpha));
        while let Some((rgb, alpha)) = waiting.remove(&next) {
            let mut cur: Vec<f32> = alpha.iter().map(|a| f32::from(*a) / 255.0).collect();
            smooth(prev.as_deref(), &mut cur);
            let alpha: Vec<u8> = cur.iter().map(|v| (v * 255.0).round() as u8).collect();
            prev = Some(cur);
            to.write_all(&frame_out(&rgb, &upscale(&alpha, small, full), keep, plate))
                .map_err(|e| {
                    MediaError::Ffmpeg(format!("the encoder stopped taking frames: {e}"))
                })?;
            next += 1;
        }
    }
    Ok(())
}

/// Fills `buf` with the next frame; false at the end of the stream.
fn read_frame(from: &mut impl Read, buf: &mut [u8]) -> Result<bool, MediaError> {
    let mut got = 0;
    while got < buf.len() {
        match from.read(&mut buf[got..])? {
            0 if got == 0 => return Ok(false),
            0 => return Err(MediaError::Ffmpeg("the decoder stopped mid-frame".into())),
            n => got += n,
        }
    }
    Ok(true)
}
