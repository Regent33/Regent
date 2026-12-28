//! The short lines that break a silence while he works ("One moment.").
//! Split from `synth.rs` (file-size rule).

use super::synth::Synth;
use super::*;
use crate::infra::engines::TtsEngine;
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

/// If the first reply token takes longer than this (tools running, model
/// thinking), speak one short line so the call isn't dead air. 2.5s — long
/// enough that quick replies never trigger it (it played on almost every
/// turn at 1.6s, which read as canned).
pub(super) const FILLER_WAIT: Duration = Duration::from_millis(2500);
/// After the first spoken filler, speak another roughly this often while the
/// silence continues (tool runs, deep searches) — one line per turn left the
/// caller in dead air for minutes.
pub(super) const FILLER_REPEAT: Duration = Duration::from_secs(16);
/// Cap the spoken bridge lines per silence gap; past this, keepalives only —
/// a fifth "still working" reads as a broken record, not reassurance.
pub(super) const MAX_FILLERS_PER_GAP: usize = 4;
/// When a line of an online voice was not made yet: look again this soon.
pub(super) const FILLER_RETRY: Duration = Duration::from_millis(500);
pub(super) const FILLERS: [&str; 12] = [
    "Just a sec.",
    "One moment.",
    "On it.",
    "Let me check.",
    "Hmm, let me see.",
    "Give me a second.",
    "Looking now.",
    "Okay, hold on.",
    "Still on it.",
    "Checking a few things.",
    "Almost there.",
    "Bear with me.",
];

/// Whether to speak one bridging line because the CALLER is hearing dead air.
///
/// Brain silence and audio silence are not the same thing: the model can stream
/// tokens steadily while the first sentence is still being assembled and
/// synthesized. Measured on 2026-07-25, first token landed at 2.1s and first
/// audio at 6.27s — four seconds of silence that the silence-gap fillers never
/// covered, because from their point of view the brain was busy talking. Keying
/// on `first_audio` bridges exactly that gap, at no synthesis cost when the
/// filler cache is warm. `bridged` is required because a missing TTS engine
/// leaves `first_audio` unset, which would otherwise re-fire on every delta.
pub(super) fn should_bridge_dead_air(
    first_audio: Option<Duration>,
    elapsed: Duration,
    bridged: bool,
) -> bool {
    first_audio.is_none() && !bridged && elapsed >= FILLER_WAIT
}

/// Encoded filler WAVs keyed by live voice profile and phrase index.
/// Startup warms the initial profile; settings changes populate their own cache.
static FILLER_CACHE: OnceLock<Mutex<HashMap<(String, usize), String>>> = OnceLock::new();

fn filler_cache() -> &'static Mutex<HashMap<(String, usize), String>> {
    FILLER_CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

/// Synthesizes every filler line into [`FILLER_CACHE`]. Blocking (TTS) — call
/// from `spawn_blocking`. All-or-nothing: a partial cache would bias the
/// random pick toward the cached lines.
pub fn warm_fillers(engines: &Engines) {
    let Some(router) = engines.tts.as_ref() else {
        return;
    };
    let Some(tts) = router.local_warmup() else {
        return;
    };
    let profile = tts.cache_key();
    let mut cache = Vec::with_capacity(FILLERS.len());
    for text in FILLERS {
        if router
            .local_warmup()
            .is_none_or(|t| t.cache_key() != profile)
        {
            println!("[warm] voice settings changed — abandoning stale filler warmup");
            return;
        }
        match tts.synthesize(text) {
            Ok(audio) => cache.push(B64.encode(regent_speech::wav::encode(&audio))),
            Err(e) => {
                println!("[warm] filler pre-synthesis failed ({e}) — fillers stay live");
                return;
            }
        }
    }
    if router
        .local_warmup()
        .is_none_or(|t| t.cache_key() != profile)
    {
        println!("[warm] voice settings changed — abandoning stale filler warmup");
        return;
    }
    filler_cache().lock().unwrap().extend(
        cache
            .into_iter()
            .enumerate()
            .map(|(i, audio)| ((profile.clone(), i), audio)),
    );
    println!("[warm] {} filler lines pre-synthesized", FILLERS.len());
}

/// The lines an online voice has made so far, in the order of [`FILLERS`].
#[derive(Default)]
struct Online {
    ready: Vec<(usize, String)>,
    said: usize,
    tried: usize,
    making: bool,
}
static ONLINE: OnceLock<Mutex<HashMap<String, Online>>> = OnceLock::new();

fn online() -> std::sync::MutexGuard<'static, HashMap<String, Online>> {
    ONLINE.get_or_init(Mutex::default).lock().unwrap()
}

/// One more line for this voice, made beside the turn. One at a time and each
/// asked for once: they cost a request.
fn make_another(tts: Arc<dyn TtsEngine>, voice: String) {
    let i = {
        let mut online = online();
        let own = online.entry(voice.clone()).or_default();
        if own.making || own.tried == FILLERS.len() {
            return;
        }
        own.making = true;
        own.tried += 1;
        own.tried - 1
    };
    tokio::task::spawn_blocking(move || {
        let made = tts.synthesize(FILLERS[i]);
        let same = tts.cache_key() == voice;
        let mut online = online();
        let own = online.entry(voice).or_default();
        own.making = false;
        if let (Ok(audio), true) = (made, same) {
            own.ready
                .push((i, B64.encode(regent_speech::wav::encode(&audio))));
        }
    });
}

impl Synth {
    /// One short line over a silence. False: none is ready yet. An online voice
    /// makes its lines beside the turn, as waiting for one could hold up the
    /// answer; until 2026-12-26 it said none, and a task was silence to its end.
    pub(super) async fn bridge(&mut self) -> bool {
        let online_voice = |tts: &Arc<dyn TtsEngine>| tts.local_warmup().is_none();
        let Some(tts) = self.engines.tts.clone().filter(online_voice) else {
            let i = rand::random::<u32>() as usize % FILLERS.len();
            self.filler(i, FILLERS[i]).await;
            return true;
        };
        let voice = tts.cache_key();
        let line = online().get_mut(&voice).and_then(|own| {
            let line = own.ready.get(own.said % own.ready.len().max(1)).cloned()?;
            own.said += 1;
            Some(line)
        });
        make_another(tts, voice);
        let Some((i, audio)) = line else {
            let _ = self.out.send(json!({"keepalive":true}).to_string()).await;
            return false;
        };
        self.announce(FILLERS[i]).await;
        self.cached(&audio).await;
        true
    }

    /// Emits an already-encoded WAV (the filler cache) — no TTS in the path.
    pub(super) async fn cached(&mut self, b64: &str) {
        // Filler audio is never counted as the start of an answer.
        let i = self.idx;
        self.idx += 1;
        self.out
            .send(json!({"audio": b64, "i": i}).to_string())
            .await
            .ok();
    }

    /// Emit a filler cached for the current live voice profile. The first use
    /// after a voice or speed change synthesizes a fresh variant.
    pub(super) async fn filler(&mut self, index: usize, text: &str) {
        let Some(tts) = self.engines.tts.clone() else {
            return;
        };
        // A hosted filler can block the answer behind a second network request.
        let Some(local) = tts.local_warmup() else {
            let _ = self.out.send(json!({"keepalive":true}).to_string()).await;
            return;
        };
        let key = (local.cache_key(), index);
        self.announce(text).await;
        let cached = filler_cache().lock().unwrap().get(&key).cloned();
        if let Some(audio) = cached {
            self.cached(&audio).await;
            return;
        }
        let (synth_tts, line) = (tts.clone(), text.to_owned());
        let result = tokio::task::spawn_blocking(move || {
            synth_tts
                .local_warmup()
                .ok_or_else(|| "Voice setting changed.".to_owned())?
                .synthesize(&line)
        })
        .await
        .unwrap_or_else(|e| Err(e.to_string()));
        match result {
            Ok(audio) => {
                let encoded = B64.encode(regent_speech::wav::encode(&audio));
                if tts.local_warmup().is_some_and(|t| t.cache_key() == key.0) {
                    filler_cache().lock().unwrap().insert(key, encoded.clone());
                }
                self.cached(&encoded).await;
            }
            Err(e) => self.failed(&e).await,
        }
    }
}

#[cfg(test)]
#[path = "fillers_tests.rs"]
mod tests;
