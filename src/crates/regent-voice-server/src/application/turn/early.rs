//! Start local recognition during trailing silence. Only a real final turn
//! can use the result, after its normal voice and noise checks.
use crate::domain::wav::parse_pcm16_mono;
use crate::infra::engines::AsrEngine;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tokio::sync::oneshot;
use tokio::task::JoinHandle;

pub type Transcript = JoinHandle<Result<String, String>>;
type Local = (Arc<dyn AsrEngine>, Option<String>);
const TTL: Duration = Duration::from_secs(3);

struct Pending {
    started: Instant,
    session: String,
    language: Option<String>,
    local: Local,
    samples: Vec<f32>,
    transcript: Transcript,
}

#[derive(Default)]
pub struct EarlySpeech(Mutex<Option<Pending>>);

impl EarlySpeech {
    /// What was heard, once it is known. `None`: this one isn't listened to.
    pub fn start(
        self: &Arc<Self>,
        session: String,
        language: Option<String>,
        local: Local,
        wav: Vec<u8>,
    ) -> Option<oneshot::Receiver<String>> {
        // Only short 16 kHz mono recordings. Bound memory and speculative CPU.
        if wav.len() > 16 * 32000 + 44 {
            return None;
        }
        let Ok((16000, samples)) = parse_pcm16_mono(&wav) else {
            return None;
        };
        if samples.len() < 4800 {
            return None;
        }
        let mut slot = self.0.lock().unwrap();
        if slot.as_ref().is_some_and(|p| !p.transcript.is_finished()) {
            return None;
        }
        let engine = Arc::clone(&local.0);
        let hint = language.clone();
        let started = Instant::now();
        let (tell, told) = oneshot::channel();
        let transcript = tokio::task::spawn_blocking(move || {
            let heard = engine.transcribe(&wav, hint.as_deref());
            if let Ok(heard) = &heard {
                tell.send(heard.clone()).ok();
            }
            heard
        });
        *slot = Some(Pending {
            started,
            session,
            language,
            local,
            samples,
            transcript,
        });
        let owner = Arc::clone(self);
        tokio::spawn(async move {
            tokio::time::sleep(TTL).await;
            owner.0.lock().unwrap().take_if(|p| p.started == started);
        });
        Some(told)
    }

    pub fn take(
        &self,
        session: &str,
        language: Option<&str>,
        local: &Local,
        wav: &[u8],
    ) -> Option<Transcript> {
        let pending = self.0.lock().unwrap().take_if(|p| p.session == session)?;
        if pending.started.elapsed() >= TTL
            || pending.language.as_deref() != language
            || !Arc::ptr_eq(&pending.local.0, &local.0)
            || pending.local.1 != local.1
        {
            return None;
        }
        let (rate, samples) = parse_pcm16_mono(wav).ok()?;
        if rate != 16000 {
            return None;
        }
        let tail = samples.strip_prefix(pending.samples.as_slice())?;
        // Even a soft final syllable or a changed prefix forces full recognition.
        if tail.len() > 24000 || !quiet(&samples, tail) {
            return None;
        }
        Some(pending.transcript)
    }
}

/// Who hears along on this computer. Beside a hosted listener it only gets
/// things ready: that one still hears the turn itself, once.
pub fn ears(asr: &dyn AsrEngine) -> Option<Local> {
    let beside = || Some((asr.on_this_computer()?, None));
    asr.local_preview().or_else(beside)
}

/// The voice fades at the end of the recording: its last 40 ms are under a
/// twentieth of the loudest 40 ms, or no more than the hum of the room.
pub fn fades(wav: &[u8]) -> bool {
    let Ok((rate, samples)) = parse_pcm16_mono(wav) else {
        return false;
    };
    let levels = samples
        .rchunks_exact((rate as usize / 25).max(1))
        .map(level);
    let levels: Vec<f32> = levels.collect();
    let loudest = levels.iter().copied().fold(0.0, f32::max);
    levels
        .first()
        .is_some_and(|last| *last < loudest / 20.0 || *last <= hum(&samples))
}

/// Nothing is said in `tail`: it is as good as silent, or the room only hums.
fn quiet(all: &[f32], tail: &[f32]) -> bool {
    let still = tail.chunks(160).all(|c| level(c) <= 0.001) && tail.iter().all(|s| s.abs() < 0.005);
    still || {
        let hum = hum(all);
        tail.chunks(320).all(|c| level(c) <= hum)
    }
}

/// How loud the room itself gets (16 kHz): near the calmest 100 ms, and far
/// under the loudest 40 ms, as a voice that never stops has no calm. Chosen on
/// 88 recordings in three kinds of noise: what it takes for the room is at
/// most 1.5 times the noise. Pure zeros are a microphone that has just opened.
fn hum(all: &[f32]) -> f32 {
    let levels: Vec<f32> = all.as_chunks::<320>().0.iter().map(|c| level(c)).collect();
    let calm = levels.windows(5).map(level).filter(|l| *l > 1e-5);
    let loudest = levels.windows(2).map(level).fold(0.0, f32::max);
    (calm.fold(f32::INFINITY, f32::min) * 1.7).min(loudest / 8.0)
}

fn level(samples: &[f32]) -> f32 {
    (samples.iter().map(|s| s * s).sum::<f32>() / samples.len().max(1) as f32).sqrt()
}

// With a short final recording and no matching preview, prepare Whisper
// while the selected listener works. Only the router can use its result.
// One permit limits background work even after a blocking job is cancelled.
pub(super) fn backup(
    asr: &dyn AsrEngine,
    language: Option<&str>,
    wav: &[u8],
) -> Option<Transcript> {
    static SLOT: tokio::sync::Semaphore = tokio::sync::Semaphore::const_new(1);
    if wav.len() > 16 * 32000 + 44 || !asr.hosted_active() {
        return None;
    }
    let (local, _) = asr.local_preview()?;
    let permit = SLOT.try_acquire().ok()?;
    let body = wav.to_vec();
    let hint = language.map(str::to_owned);
    Some(tokio::spawn(async move {
        // A fast response cancels this delay before any local inference.
        tokio::time::sleep(Duration::from_millis(100)).await;
        tokio::task::spawn_blocking(move || {
            let _permit = permit;
            local.transcribe(&body, hint.as_deref())
        })
        .await
        .map_err(|e| e.to_string())?
    }))
}

#[cfg(test)]
#[path = "early_tests.rs"]
mod tests;
