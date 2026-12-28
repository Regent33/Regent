//! Loads the speech engines that run on this computer, whichever of them it
//! can: Parakeet and Whisper to listen, Kokoro to speak.

use super::download::{ensure_parakeet, parakeet_dir};
use super::engines::{AsrEngine, Engines, ModelFiles, TtsEngine, models_dir, probe_whisper};
use super::key_ring::Lookup;
use super::parakeet::{EnglishFirst, Parakeet, wanted};
use super::sherpa::{KokoroEngine, WhisperAsr};
use super::spawn::live_env;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// The note while the models are read from disk, which takes seconds. A first
/// run's download, which takes minutes, has notes of its own.
pub const LOADING: &str = "loading local engines…";

pub fn load(progress: &dyn Fn(String)) -> Engines {
    let base = models_dir();
    let size = std::env::var("REGENT_WHISPER_SIZE").unwrap_or_else(|_| "small".into());
    // First run: fetch the sherpa bundles (skips folders that exist).
    let mut notes: Vec<String> = crate::infra::download::ensure_models(&base, &size, progress);
    progress(LOADING.into());

    let whisper_dir = std::env::var("REGENT_WHISPER_DIR").map_or_else(
        |_| base.join(format!("sherpa-onnx-whisper-{size}")),
        PathBuf::from,
    );
    let asr = match probe_whisper(&whisper_dir) {
        Some(files) => load_listener(files, &base, &mut notes),
        None => {
            notes.push(format!(
                "no whisper model in {} (put an extracted sherpa-onnx whisper release there, \
                 or set REGENT_WHISPER_DIR)",
                whisper_dir.display()
            ));
            None
        }
    };

    let kokoro_dir = std::env::var("REGENT_KOKORO_DIR")
        .map_or_else(|_| base.join("kokoro-en-v0_19"), PathBuf::from);
    let tts: Option<Arc<dyn TtsEngine>> = match KokoroEngine::load(&kokoro_dir) {
        Ok(engine) => Some(Arc::new(engine)),
        Err(e) => {
            notes.push(format!(
                "{e} (extract a sherpa-onnx kokoro release there, or set \
                                REGENT_KOKORO_DIR)"
            ));
            None
        }
    };

    // Whisper and Kokoro stay the fallbacks; the routers listen and speak
    // with hosted providers when picked (they work even if the local engines
    // didn't load).
    let asr: Option<Arc<dyn AsrEngine>> = Some(Arc::new(crate::infra::call_asr::CallAsr::new(asr)));
    let tts: Option<Arc<dyn TtsEngine>> = Some(Arc::new(crate::infra::call_tts::CallTts::new(tts)));
    Engines {
        asr,
        tts,
        note: if notes.is_empty() {
            "local engines ready".into()
        } else {
            notes.join(" · ")
        },
    }
}

/// With Parakeet the voice server holds about 2.5 GB, and 1.5 GB with Whisper
/// (Windows, 2026-12-22): too much for an 8 GB computer with a browser open.
const PARAKEET_MEMORY_GB: f64 = 12.0;

fn enough_memory() -> Result<(), String> {
    match super::memory::total_gb() {
        Some(gb) if gb < PARAKEET_MEMORY_GB => Err(format!(
            "it needs a computer with {PARAKEET_MEMORY_GB} GB of memory and this one has {gb:.0}"
        )),
        _ => Ok(()),
    }
}

/// Parakeet for English with Whisper behind it. One of the two is loaded now:
/// Parakeet when this computer has it and English is what it will hear.
fn load_listener(
    files: ModelFiles,
    base: &Path,
    notes: &mut Vec<String>,
) -> Option<Arc<dyn AsrEngine>> {
    let load = |dir: PathBuf| match Parakeet::load(&dir) {
        Ok(engine) => Some(Arc::new(engine) as Arc<dyn AsrEngine>),
        Err(why) => {
            println!("  Parakeet can't listen: {why}. Whisper does.");
            None
        }
    };
    let settings: Lookup = Box::new(live_env);
    let here = parakeet_dir(base);
    let now = wanted(&settings, None) && here.exists() && enough_memory().is_ok();
    let parakeet = now.then(|| load(here)).flatten();
    let whisper = Arc::new(WhisperAsr::new(files));
    if parakeet.is_none()
        && let Err(e) = whisper.load()
    {
        notes.push(format!("whisper load failed: {e}"));
        return None;
    }
    let base = base.to_owned();
    let fetch = move || match enough_memory().and_then(|()| ensure_parakeet(&base)) {
        Ok(dir) => load(dir),
        Err(why) => {
            println!("  Parakeet stays out: {why}. Whisper listens.");
            None
        }
    };
    let ears = EnglishFirst::new(whisper, settings, Box::new(fetch));
    if let Some(engine) = parakeet {
        ears.ready(engine);
    }
    Some(Arc::new(ears))
}
