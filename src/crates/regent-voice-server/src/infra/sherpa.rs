//! Local ONNX engines via sherpa-onnx (`local-onnx` feature): whisper ASR +
//! Kokoro TTS. Models are file-system inputs — put the extracted sherpa-onnx
//! release folders under `REGENT_MODELS_DIR` (see [`super::engines::probe`]
//! for the expected layout); nothing downloads here.

use crate::domain::wav::parse_pcm16_mono;
use crate::infra::engines::{AsrEngine, ModelFiles, TtsEngine};
use crate::infra::onnx::{Ear, Kept, Kokoro};
use regent_kernel::AudioBuffer;
use std::sync::Mutex;

/// Whisper (sherpa offline recognizer). `REGENT_WHISPER_LANG` (process env or
/// `$REGENT_HOME/.env`) wins; otherwise the caller's two-letter locale hint is
/// used. An explicit empty setting means auto-detect. Sherpa fixes language at
/// recognizer construction, so a live setting change rebuilds it once before
/// the next turn instead of silently requiring a server restart.
/// It loads on its first turn: most English calls never need it.
pub struct WhisperAsr {
    files: ModelFiles,
    inner: Mutex<Option<WhisperState>>,
}

struct WhisperState {
    ear: Ear,
    language: String,
}

impl WhisperAsr {
    #[must_use]
    pub fn new(files: ModelFiles) -> Self {
        Self {
            files,
            inner: Mutex::new(None),
        }
    }

    pub fn load(&self) -> Result<(), String> {
        let mut state = self.inner.lock().unwrap();
        if state.is_none() {
            let language = whisper_language(None);
            let ear = make_whisper(&self.files, &language)?;
            *state = Some(WhisperState { ear, language });
        }
        Ok(())
    }
}

fn make_whisper(files: &ModelFiles, language: &str) -> Result<Ear, String> {
    // 0 or less means sherpa's own 1000 (10 s), encoded on every turn. 500
    // heard the same words and took 880 -> 736 ms on sentences; at 300 "Stop."
    // came back as "Stop. Stop." (tests/hearing.rs, English, 2026-12-22).
    Ear::whisper(files, language, whisper_threads(), 500)
}

/// Whisper's encoder scales with CPU threads at NO accuracy cost, but sherpa
/// defaults to a fixed count that ignores the machine. Use the box's real
/// parallelism, leaving a couple of cores for TTS and the deacon, and never drop
/// below the old fixed 4.
// ponytail: capped at 8 — whisper's gain flattens past that and oversubscribing
// hyperthreads can regress; raise the cap if profiling on big boxes shows more.
fn whisper_threads() -> i32 {
    std::thread::available_parallelism()
        .map(|n| (n.get().saturating_sub(2)).clamp(4, 8) as i32)
        .unwrap_or(4)
}

fn whisper_language(hint: Option<&str>) -> String {
    resolve_whisper_language(live_env("REGENT_WHISPER_LANG"), hint)
}

fn resolve_whisper_language(configured: Option<String>, hint: Option<&str>) -> String {
    configured.unwrap_or_else(|| {
        hint.filter(|value| {
            value.len() == 2 && value.bytes().all(|byte| byte.is_ascii_alphabetic())
        })
        .map(str::to_ascii_lowercase)
        .unwrap_or_default()
    })
}

impl AsrEngine for WhisperAsr {
    fn transcribe(&self, audio: &[u8], language: Option<&str>) -> Result<String, String> {
        let (rate, samples) = parse_pcm16_mono(audio)?;
        let desired = whisper_language(language);
        let mut state = self.inner.lock().unwrap();
        let ready = match state.take() {
            Some(loaded) if loaded.language == desired => loaded,
            _ => WhisperState {
                ear: make_whisper(&self.files, &desired)?,
                language: desired,
            },
        };
        let heard = ready.ear.hear(rate, &samples);
        *state = Some(ready);
        Ok(heard)
    }

    fn unload(&self) {
        *self.inner.lock().unwrap() = None;
    }

    fn wake(&self) {
        if let Err(e) = self.load() {
            println!("[rest] Whisper is not back: {e}");
        }
    }
}

/// Kokoro-82M (sherpa offline TTS). Voice via `REGENT_KOKORO_SPEAKER` (the
/// voices file's speaker index, else the default), re-read per synthesis so the
/// settings picker takes effect on the next reply.
pub struct KokoroEngine {
    inner: Kept<Kokoro>,
}

use super::spawn::live_env;
use regent_speech::call_voices::kokoro_speaker;

fn live_speaker() -> i32 {
    kokoro_speaker(live_env("REGENT_KOKORO_SPEAKER").as_deref()).into()
}

/// Speech rate for Kokoro's per-call `speed` arg (1.0 = normal). Clamped to
/// the same 0.5–2.0 range `voice.set` validates, so a hand-edited .env can't
/// ask sherpa for something absurd.
fn live_speed() -> f32 {
    live_env("REGENT_KOKORO_SPEED")
        .and_then(|s| s.parse::<f32>().ok())
        .filter(|v| (0.5..=2.0).contains(v))
        .unwrap_or(1.0)
}

impl KokoroEngine {
    pub fn load(dir: &std::path::Path) -> Result<Self, String> {
        if !dir.join("model.onnx").exists() {
            return Err(format!("missing {}", dir.join("model.onnx").display()));
        }
        // Sherpa defaults to one CPU thread. Six matched eight on a 24-thread
        // Windows host. Keep headroom on smaller machines.
        let threads = std::thread::available_parallelism()
            .map_or(1, |n| n.get().saturating_sub(2).clamp(1, 6) as i32);
        let dir = dir.to_owned();
        let open = move || Kokoro::open(&dir, &super::quick_kokoro::quick(&dir), threads);
        let inner = Kept::new("Kokoro", Box::new(open))?;
        Ok(Self { inner })
    }
}

impl TtsEngine for KokoroEngine {
    fn synthesize(&self, text: &str) -> Result<AudioBuffer, String> {
        let say = |voice: &Kokoro| voice.say(text, live_speaker(), live_speed());
        let (sound, rate) = self.inner.with(say)??;
        let samples = sound
            .iter()
            .map(|s| (s.clamp(-1.0, 1.0) * 32767.0) as i16)
            .collect();
        Ok(AudioBuffer::new(samples, rate, 1))
    }

    fn cache_key(&self) -> String {
        format!("kokoro:{}:{:.3}", live_speaker(), live_speed())
    }

    fn unload(&self) {
        self.inner.unload();
    }

    fn wake(&self) {
        self.inner.wake();
    }
}

#[cfg(test)]
mod whisper_tests {
    use super::resolve_whisper_language;

    #[test]
    fn explicit_setting_wins_and_empty_setting_preserves_auto_detect() {
        assert_eq!(
            resolve_whisper_language(Some("ja".into()), Some("en")),
            "ja"
        );
        assert_eq!(
            resolve_whisper_language(Some(String::new()), Some("en")),
            ""
        );
    }

    #[test]
    fn safe_caller_hint_is_used_only_without_a_setting() {
        assert_eq!(resolve_whisper_language(None, Some("EN")), "en");
        assert_eq!(resolve_whisper_language(None, Some("en-US")), "");
    }
}
