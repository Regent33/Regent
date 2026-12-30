//! English on this computer: NVIDIA's Parakeet hears it, and Whisper keeps
//! every other language and any turn Parakeet heard nothing in. Measured on
//! the same recordings by `tests/hearing.rs`.

use super::all_day::AllDay;
use super::engines::AsrEngine;
use super::key_ring::Lookup;
use super::onnx::{Ear, Kept};
use crate::domain::{pieces::pieces, wav::parse_pcm16_mono};
use regent_kernel::AudioBuffer;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Arc, Mutex, OnceLock};

pub struct Parakeet {
    ear: Kept<Ear>,
    all_day: Arc<AllDay>,
}

impl Parakeet {
    pub fn load(dir: &Path) -> Result<Self, String> {
        let all_day = Arc::new(AllDay::new(dir));
        let threads = std::thread::available_parallelism().map_or(4, |n| n.get().min(4));
        let dir = dir.to_owned();
        let ear = Kept::new("Parakeet", Box::new(move || open(&dir, threads as i32)))?;
        Ok(Self { ear, all_day })
    }
}

pub(super) fn open(dir: &Path, threads: i32) -> Result<Ear, String> {
    let mark = strike(dir)?;
    let ear = Ear::parakeet(dir, threads);
    if let Ok(ear) = &ear {
        let _ = ear.hear(16_000, &level(&[0.0; 8000])); // the first run builds the graph
    }
    // Not in a destructor: those still run while sherpa's failure ends the
    // process, and would wipe the mark.
    let _ = std::fs::remove_file(mark);
    ear
}

impl AsrEngine for Parakeet {
    fn transcribe(&self, audio: &[u8], _: Option<&str>) -> Result<String, String> {
        let (rate, samples) = parse_pcm16_mono(audio)?;
        self.ear.with(|ear| ear.hear(rate, &level(&samples)))
    }

    fn all_day(&self) -> Option<Arc<dyn AsrEngine>> {
        Some(self.all_day.clone())
    }

    fn unload(&self) {
        self.ear.unload();
        self.all_day.settle();
    }

    fn wake(&self) {
        self.ear.wake();
        self.all_day.unload();
    }
}

/// Bring the voice to full level over a faint steady hiss. The App sends
/// quiet voices as they are and its noise suppression leaves near-digital
/// silence; heard like that, whole clear sentences came back empty.
pub(super) fn level(samples: &[f32]) -> Vec<f32> {
    let peak = samples.iter().fold(0f32, |m, s| m.max(s.abs()));
    let gain = (0.9 / peak.max(1e-6)).min(30.0);
    let mut seed = 7u32;
    let mut hiss = || {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (seed as f32 / u32::MAX as f32 - 0.5) * 0.007
    };
    samples.iter().map(|s| s * gain + hiss()).collect()
}

/// Left in the model's folder while it loads.
const MARK: &str = "loading.mark";

/// sherpa ends the whole process on a damaged file or too little memory. A
/// load that did so twice in a row is not tried again, so a computer that
/// can't run Parakeet still gets its calls, on Whisper.
fn strike(dir: &Path) -> Result<PathBuf, String> {
    let mark = dir.join(MARK);
    let died = std::fs::read(&mark).map_or(0, |marks| marks.len());
    if died >= 2 {
        return Err(format!(
            "it stopped the voice server {died} times while loading; delete {} to try again",
            mark.display()
        ));
    }
    std::fs::write(&mark, vec![b'x'; died + 1]).map_err(|e| e.to_string())?;
    Ok(mark)
}

type Engine = Arc<dyn AsrEngine>;
type Fetch = Box<dyn FnOnce() -> Option<Engine> + Send>;

/// Whether the settings leave English to Parakeet. A language pin wins over
/// the caller's hint, and an empty one asks Whisper to detect. Whisper chosen
/// by name, by folder, or in any size but the default, is the owner's choice.
#[must_use]
pub fn wanted(settings: &Lookup, hint: Option<&str>) -> bool {
    let pin = settings("REGENT_WHISPER_LANG");
    let english = |l: &str| l.trim().to_ascii_lowercase().starts_with("en");
    pin.as_deref().or(hint).is_some_and(english)
        && settings("REGENT_CALL_ASR_MODEL").as_deref() != Some("whisper")
        && settings("REGENT_WHISPER_DIR").is_none()
        && settings("REGENT_WHISPER_SIZE").is_none_or(|size| matches!(size.trim(), "" | "small"))
}

pub struct EnglishFirst {
    whisper: Engine,
    parakeet: Arc<OnceLock<Engine>>,
    settings: Lookup,
    /// Gets the model the first time someone speaks English.
    fetch: Mutex<Option<Fetch>>,
    /// Parakeet's turn was the last: after a rest it comes back, not Whisper.
    english: AtomicBool,
}

impl EnglishFirst {
    #[must_use]
    pub fn new(whisper: Engine, settings: Lookup, fetch: Fetch) -> Self {
        Self {
            whisper,
            parakeet: Arc::default(),
            settings,
            fetch: Mutex::new(Some(fetch)),
            english: AtomicBool::new(false),
        }
    }

    /// Start with the model already loaded.
    pub fn ready(&self, parakeet: Engine) {
        let _ = self.parakeet.set(parakeet);
        self.english.store(true, Relaxed);
    }

    /// Whisper hears until the model is here, then leaves memory to it.
    fn fetch_behind(&self) {
        let Some(fetch) = self.fetch.lock().unwrap().take() else {
            return;
        };
        let (slot, whisper) = (Arc::clone(&self.parakeet), Arc::clone(&self.whisper));
        std::thread::spawn(move || {
            if let Some(engine) = fetch() {
                let _ = slot.set(engine);
                whisper.unload();
            }
        });
    }

    /// `sure`: Whisper checks a turn that Parakeet heard nothing in.
    fn hear(&self, audio: &[u8], language: Option<&str>, sure: bool) -> Result<String, String> {
        let english = wanted(&self.settings, language);
        self.english.store(english, Relaxed);
        if english {
            if let Some(parakeet) = self.parakeet.get() {
                // Not to be had again after a rest: Whisper hears.
                let heard = parakeet.transcribe(audio, language).unwrap_or_default();
                let heard = heard.trim();
                if !sure || !heard.is_empty() || silent(audio) {
                    return Ok(heard.to_owned());
                }
            } else {
                self.fetch_behind();
            }
        }
        self.whisper.transcribe(audio, language)
    }
}

/// A long recording is heard piece by piece.
pub(super) fn by_pieces(
    audio: &[u8],
    hear: impl Fn(&[u8]) -> Result<String, String>,
) -> Result<String, String> {
    let (rate, samples) = parse_pcm16_mono(audio)?;
    let cut = pieces(&samples, rate);
    if cut.len() == 1 {
        return hear(audio);
    }
    let heard = cut.into_iter().map(|piece| {
        let pcm = piece.iter().map(|s| (s * 32768.0) as i16).collect();
        let wav = regent_speech::wav::encode(&AudioBuffer::new(pcm, rate, 1));
        Ok(hear(&wav)?.trim().to_owned())
    });
    Ok(heard.collect::<Result<Vec<_>, String>>()?.join(" "))
}

impl AsrEngine for EnglishFirst {
    fn transcribe(&self, audio: &[u8], language: Option<&str>) -> Result<String, String> {
        by_pieces(audio, |piece| self.hear(piece, language, true))
    }

    fn glance(&self, audio: &[u8], language: Option<&str>) -> Result<String, String> {
        by_pieces(audio, |piece| self.hear(piece, language, false))
    }

    /// The phrase is English.
    fn all_day(&self) -> Option<Arc<dyn AsrEngine>> {
        let english = wanted(&self.settings, Some("en"));
        self.parakeet.get().filter(|_| english)?.all_day()
    }

    fn unload(&self) {
        self.parakeet.get().iter().for_each(|ear| ear.unload());
        self.whisper.unload();
    }

    fn wake(&self) {
        let parakeet = self.parakeet.get().filter(|_| self.english.load(Relaxed));
        parakeet.unwrap_or(&self.whisper).wake();
    }
}

fn silent(audio: &[u8]) -> bool {
    parse_pcm16_mono(audio).is_ok_and(|(_, samples)| samples.iter().all(|s| s.abs() < 0.002))
}

#[cfg(test)]
#[path = "tests/parakeet.rs"]
mod tests;
