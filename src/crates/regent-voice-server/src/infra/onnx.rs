//! Speech models on this computer, through sherpa-onnx's own Rust library.
//! Version 1.13 on purpose: from 2.0 it no longer works out how a word is
//! pronounced (espeak-ng is gone), and Kokoro would say nothing.

use super::engines::ModelFiles;
use sherpa_onnx::{
    GenerationConfig, OfflineRecognizer, OfflineRecognizerConfig, OfflineTransducerModelConfig,
    OfflineTts, OfflineTtsConfig, OfflineTtsKokoroModelConfig, OfflineWhisperModelConfig,
};
use std::path::Path;
use std::sync::{Mutex, MutexGuard};
use std::time::Instant;

fn path(file: &Path) -> String {
    file.to_string_lossy().into_owned()
}

/// sherpa ends the whole process over a file that isn't there.
fn need(dir: &Path, name: &str) -> Result<Option<String>, String> {
    let file = dir.join(name);
    match file.exists() {
        true => Ok(Some(path(&file))),
        false => Err(format!("missing {}", file.display())),
    }
}

type Open<T> = Box<dyn Fn() -> Result<T, String> + Send + Sync>;

/// A model that can leave memory. Whoever needs it next reads it from disk
/// again, and everybody else waits for that.
pub struct Kept<T> {
    name: &'static str,
    model: Mutex<Option<T>>,
    open: Open<T>,
}

impl<T> Kept<T> {
    /// Loaded now, so a model that can't be is known at once.
    pub fn new(name: &'static str, open: Open<T>) -> Result<Self, String> {
        let model = Mutex::new(Some(open()?));
        Ok(Self { name, model, open })
    }

    /// Not loaded before somebody needs it.
    #[must_use]
    pub fn later(name: &'static str, open: Open<T>) -> Self {
        let model = Mutex::default();
        Self { name, model, open }
    }

    fn there(&self) -> Result<MutexGuard<'_, Option<T>>, String> {
        let mut model = self.model.lock().unwrap();
        if model.is_none() {
            let (name, began) = (self.name, Instant::now());
            let opened = (self.open)().inspect_err(|e| println!("[rest] {name} is not back: {e}"));
            *model = Some(opened?);
            println!("[rest] {name} is back in {:.2?}", began.elapsed());
        }
        Ok(model)
    }

    pub fn with<R>(&self, work: impl FnOnce(&T) -> R) -> Result<R, String> {
        let model = self.there()?;
        model.as_ref().map(work).ok_or_else(|| "no model".into())
    }

    pub fn wake(&self) {
        drop(self.there());
    }

    pub fn unload(&self) {
        *self.model.lock().unwrap() = None;
    }
}

pub struct Kokoro(OfflineTts);

impl Kokoro {
    /// Speaks with `model`; its voices and words are in `dir`.
    pub fn open(dir: &Path, model: &Path, threads: i32) -> Result<Self, String> {
        let there = |name: &str| need(dir, name).ok().flatten();
        let mut config = OfflineTtsConfig::default();
        config.model.kokoro = OfflineTtsKokoroModelConfig {
            model: Some(path(model)),
            voices: need(dir, "voices.bin")?,
            tokens: need(dir, "tokens.txt")?,
            data_dir: need(dir, "espeak-ng-data")?,
            dict_dir: there("dict"),
            lexicon: there("lexicon-us-en.txt"),
            length_scale: 1.0,
            ..Default::default()
        };
        config.model.num_threads = threads;
        let voice = OfflineTts::create(&config).ok_or("Kokoro did not load")?;
        Ok(Self(voice))
    }

    /// The sound, and its samples a second.
    pub fn say(&self, text: &str, speaker: i32, speed: f32) -> Result<(Vec<f32>, u32), String> {
        let how = GenerationConfig {
            sid: speaker,
            speed,
            ..Default::default()
        };
        let all = None::<fn(&[f32], f32) -> bool>;
        let sound = self
            .0
            .generate_with_config(&text.replace('\0', " "), &how, all);
        let sound = sound.ok_or("Kokoro made no sound")?;
        let rate = u32::try_from(sound.sample_rate()).map_err(|e| e.to_string())?;
        Ok((sound.samples().to_vec(), rate))
    }
}

/// A model that writes down what it hears.
pub struct Ear(OfflineRecognizer);

impl Ear {
    fn open(config: &OfflineRecognizerConfig) -> Result<Self, String> {
        let ear = OfflineRecognizer::create(config).ok_or("the speech model did not load")?;
        Ok(Self(ear))
    }

    pub fn parakeet(dir: &Path, threads: i32) -> Result<Self, String> {
        let mut config = OfflineRecognizerConfig::default();
        config.model_config.transducer = OfflineTransducerModelConfig {
            encoder: need(dir, "encoder.int8.onnx")?,
            decoder: need(dir, "decoder.int8.onnx")?,
            joiner: need(dir, "joiner.int8.onnx")?,
        };
        config.model_config.tokens = need(dir, "tokens.txt")?;
        config.model_config.model_type = Some("nemo_transducer".into());
        config.model_config.num_threads = threads;
        Self::open(&config)
    }

    /// `tail`: silence after the last word, in 10 ms frames.
    pub fn whisper(
        files: &ModelFiles,
        language: &str,
        threads: i32,
        tail: i32,
    ) -> Result<Self, String> {
        let mut config = OfflineRecognizerConfig::default();
        config.model_config.whisper = OfflineWhisperModelConfig {
            encoder: Some(files.encoder.clone()),
            decoder: Some(files.decoder.clone()),
            language: Some(language.to_owned()),
            task: Some("transcribe".into()),
            tail_paddings: tail,
            ..Default::default()
        };
        config.model_config.tokens = Some(files.tokens.clone());
        config.model_config.num_threads = threads;
        Self::open(&config)
    }

    #[must_use]
    pub fn hear(&self, rate: u32, samples: &[f32]) -> String {
        let stream = self.0.create_stream();
        stream.accept_waveform(rate as i32, samples);
        self.0.decode(&stream);
        stream.get_result().map(|r| r.text).unwrap_or_default()
    }
}

#[cfg(test)]
#[path = "tests/onnx.rs"]
mod tests;
