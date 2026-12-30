//! ASR/TTS engine ports. The server logic depends only on these traits; the
//! local ONNX implementations (sherpa-onnx: whisper + Kokoro) live behind the
//! `local-onnx` cargo feature — a base build reports why speech is
//! unavailable instead of failing silently.

use regent_kernel::AudioBuffer;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Speech → text. Blocking (called via `spawn_blocking`).
pub trait AsrEngine: Send + Sync {
    /// Transcribe an audio container's bytes (WAV from the call UI).
    /// `language` is a hint, `None` = auto.
    fn transcribe(&self, audio: &[u8], language: Option<&str>) -> Result<String, String>;

    /// What is said in a moment of the room, asked for all day. A noise without
    /// words gets no second opinion: that costs seconds, or makes words up.
    fn glance(&self, audio: &[u8], language: Option<&str>) -> Result<String, String> {
        self.transcribe(audio, language)
    }

    /// The one that listens for "Hey Regent" all day, where there is one: it
    /// costs little, and the others may leave memory beside it.
    fn all_day(&self) -> Option<Arc<dyn AsrEngine>> {
        None
    }

    /// An interactive turn may have already prepared a local result.
    fn transcribe_call(
        &self,
        audio: &[u8],
        language: Option<&str>,
        prepared: &mut dyn FnMut() -> Option<String>,
    ) -> Result<String, String> {
        prepared().map_or_else(|| self.transcribe(audio, language), Ok)
    }

    /// Local-only recognizer and language setting. Never speculate on a hosted provider.
    fn local_preview(&self) -> Option<(Arc<dyn AsrEngine>, Option<String>)> {
        None
    }

    /// The recognizer on this computer, whichever one calls use.
    fn on_this_computer(&self) -> Option<Arc<dyn AsrEngine>> {
        None
    }

    /// True while turns go to a hosted listener: the startup warm-up then
    /// skips, so it never spends the owner's key on silence.
    fn hosted_active(&self) -> bool {
        false
    }

    /// A turn is coming: open the connection it will need. Blocks.
    fn warm(&self) {}

    /// Give the model's memory back; the next turn loads it again.
    fn unload(&self) {}

    /// The same, but only what nobody used for a while.
    fn settle(&self) {}

    /// Load it again now, before a turn has to wait for it. Blocks.
    fn wake(&self) {}
}

pub enum CallAudio {
    Whole(AudioBuffer),
    Stream(Box<dyn Iterator<Item = Result<AudioBuffer, String>> + Send>),
}

impl From<AudioBuffer> for CallAudio {
    fn from(audio: AudioBuffer) -> Self {
        Self::Whole(audio)
    }
}

/// Text → speech. Blocking (called via `spawn_blocking`).
pub trait TtsEngine: Send + Sync {
    fn synthesize(&self, text: &str) -> Result<AudioBuffer, String>;

    /// A call can start playing before the whole sentence is ready. `soon`:
    /// the caller is about to hear nothing.
    fn sentence(&self, text: &str, _soon: bool) -> Result<CallAudio, String> {
        self.synthesize(text).map(Into::into)
    }

    /// A sentence is coming: open the connection it will need. Blocks.
    fn warm(&self) {}

    /// Startup must never spend a hosted key or invoke a cloud fallback.
    fn local_warmup(&self) -> Option<&dyn TtsEngine> {
        None
    }

    /// Stable identity for audio that may be cached. Engines with live voice
    /// settings must include every setting that changes synthesized output.
    fn cache_key(&self) -> String {
        "default".to_owned()
    }

    /// Both as in [`AsrEngine`].
    fn unload(&self) {}
    fn wake(&self) {}
}

/// The loaded engine pair — either may be absent, with the reason kept for
/// `/health` and the console (never a silent fallback).
#[derive(Clone, Default)]
pub struct Engines {
    pub asr: Option<Arc<dyn AsrEngine>>,
    pub tts: Option<Arc<dyn TtsEngine>>,
    /// Why an engine is missing (shown in /health and at startup).
    pub note: String,
}

impl Engines {
    #[must_use]
    pub fn unavailable(note: &str) -> Self {
        Self {
            asr: None,
            tts: None,
            note: note.to_owned(),
        }
    }

    #[must_use]
    pub fn ready(&self) -> bool {
        self.asr.is_some() && self.tts.is_some()
    }

    /// A turn is coming: whoever is on the network gets their connection now.
    pub fn warm(&self) {
        if let Some(asr) = self.asr.clone() {
            tokio::task::spawn_blocking(move || asr.warm());
        }
        if let Some(tts) = self.tts.clone() {
            tokio::task::spawn_blocking(move || tts.warm());
        }
    }

    /// The local models leave memory, or come back in the background.
    pub fn unload(&self) {
        self.asr.iter().for_each(|asr| asr.unload());
        self.tts.iter().for_each(|tts| tts.unload());
    }

    pub fn wake(&self) {
        if let Some(asr) = self.asr.clone() {
            tokio::task::spawn_blocking(move || asr.wake());
        }
        if let Some(tts) = self.tts.clone() {
            tokio::task::spawn_blocking(move || tts.wake());
        }
    }

    /// Load the local engines this build carries. Heavy (model load + a
    /// possible first-run download) — call off the request path. `progress`
    /// receives live status lines (surfaced via /health and the call UI).
    /// Without the `local-onnx` feature, explains how to get engines.
    #[must_use]
    pub fn from_env_with(progress: &dyn Fn(String)) -> Self {
        #[cfg(feature = "local-onnx")]
        {
            super::local::load(progress)
        }
        #[cfg(not(feature = "local-onnx"))]
        {
            let _ = progress;
            Self::unavailable(
                "this build has no local engines — rebuild with `--features local-onnx` \
                 (cargo build -p regent-voice-server --release --features local-onnx)",
            )
        }
    }

    #[must_use]
    pub fn from_env() -> Self {
        Self::from_env_with(&|_| {})
    }
}

/// The whisper model files sherpa needs, resolved from a release folder.
#[derive(Clone)]
pub struct ModelFiles {
    pub encoder: String,
    pub decoder: String,
    pub tokens: String,
}

/// Where models live: `REGENT_MODELS_DIR` (default `tts-asr-local-models`).
#[must_use]
pub fn models_dir() -> PathBuf {
    PathBuf::from(
        std::env::var("REGENT_MODELS_DIR").unwrap_or_else(|_| "tts-asr-local-models".into()),
    )
}

/// Find whisper files in an extracted sherpa-onnx whisper release folder
/// (`*-encoder.int8.onnx` preferred over f32, `*-tokens.txt` or `tokens.txt`).
#[must_use]
pub fn probe_whisper(dir: &Path) -> Option<ModelFiles> {
    let names: Vec<String> = std::fs::read_dir(dir)
        .ok()?
        .filter_map(|e| e.ok()?.file_name().into_string().ok())
        .collect();
    let pick = |suffix: &str| {
        names
            .iter()
            .find(|n| n.ends_with(&format!("{suffix}.int8.onnx")))
            .or_else(|| {
                names
                    .iter()
                    .find(|n| n.ends_with(&format!("{suffix}.onnx")))
            })
            .map(|n| dir.join(n).to_string_lossy().into_owned())
    };
    let tokens = names
        .iter()
        .find(|n| n.ends_with("tokens.txt"))
        .map(|n| dir.join(n).to_string_lossy().into_owned())?;
    Some(ModelFiles {
        encoder: pick("-encoder")?,
        decoder: pick("-decoder")?,
        tokens,
    })
}

#[cfg(test)]
#[path = "tests/engines.rs"]
mod tests;
