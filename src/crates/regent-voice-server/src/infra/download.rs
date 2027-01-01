//! First-run model download (`local-onnx` feature): fetch + extract the
//! sherpa-onnx release bundles into the models dir. Skipped when the folder
//! already exists, or entirely with `REGENT_VOICE_AUTODOWNLOAD=0`. NOTE: any
//! kokoro-v1.0/piper/Qwen3 files there are left from the retired Python server.
//! The sherpa engines can't read them, so this download is genuinely needed.

use sha2::Digest;
use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};

const ASR_BASE: &str = "https://github.com/k2-fsa/sherpa-onnx/releases/download/asr-models";
const TTS_BASE: &str = "https://github.com/k2-fsa/sherpa-onnx/releases/download/tts-models";

/// An archive's size and checksum. The release may replace its files.
type Measured = (u64, &'static str);

/// Hears English on this computer (`super::parakeet`), as measured in
/// `tests/hearing.rs`. The file of 2026-12-25 has its weights beside the
/// encoder, and gets the same words wrong as the one before.
const PARAKEET: &str = "sherpa-onnx-nemo-parakeet-unified-en-0.6b-int8-non-streaming";
const PARAKEET_FILE: Measured = (
    501_143_838,
    "b27b56caa981ab573c6768ba1fb54a00775b34634ac69d8950059f0b3f790eeb",
);
/// The two every computer gets, as measured on 2026-12-28 (Kokoro's is on the
/// release's page too). Another size of Whisper, which the owner has to name
/// themselves, is taken as it comes.
const CHECKED: &[(&str, Measured)] = &[
    (
        "sherpa-onnx-whisper-small",
        (
            639_387_718,
            "486a46afbb7ba798507190ffe02fea2dd726049af212e774537efac6afb210a6",
        ),
    ),
    (
        "kokoro-en-v0_19",
        (
            319_625_534,
            "912804855a04745fa77a30be545b3f9a5d15c4d66db00b88cbcd4921df605ac7",
        ),
    ),
];
/// The archive and its files take 1.2 GB for a moment, 0.7 GB after. A disk
/// with less than this left is not the place for a second recognizer.
const PARAKEET_ROOM: u64 = 3_000_000_000;

#[must_use]
pub fn parakeet_dir(base: &Path) -> PathBuf {
    base.join(PARAKEET)
}

/// The Parakeet folder, fetched if this computer has room for it.
pub fn ensure_parakeet(base: &Path) -> Result<PathBuf, String> {
    let dir = parakeet_dir(base);
    if dir.exists() {
        return Ok(dir);
    }
    if !allowed() {
        return Err("model downloads are off (REGENT_VOICE_AUTODOWNLOAD)".into());
    }
    std::fs::create_dir_all(base).map_err(|e| e.to_string())?;
    let free = fs2::available_space(base).map_err(|e| e.to_string())?;
    if free < PARAKEET_ROOM {
        return Err(format!(
            "it needs 3 GB free to install and {:.1} GB is",
            free as f64 / 1e9
        ));
    }
    let url = format!("{ASR_BASE}/{PARAKEET}.tar.bz2");
    fetch_and_unpack(&url, Some(PARAKEET_FILE), base, PARAKEET, &|line| {
        println!("  {line}");
    })?;
    Ok(dir)
}

fn allowed() -> bool {
    std::env::var("REGENT_VOICE_AUTODOWNLOAD")
        .map_or(true, |v| !matches!(v.trim(), "0" | "false" | "no"))
}

/// Ensure the whisper + kokoro bundles exist under `base`, reporting live
/// progress (shown in /health and the call UI while loading). Returns notes
/// for anything that failed.
pub fn ensure_models(base: &Path, whisper_size: &str, progress: &dyn Fn(String)) -> Vec<String> {
    if !allowed() {
        return Vec::new();
    }
    let mut notes = Vec::new();
    let bundles = [
        (
            format!("sherpa-onnx-whisper-{whisper_size}"),
            format!("{ASR_BASE}/sherpa-onnx-whisper-{whisper_size}.tar.bz2"),
        ),
        (
            "kokoro-en-v0_19".to_owned(),
            format!("{TTS_BASE}/kokoro-en-v0_19.tar.bz2"),
        ),
    ];
    for (dir_name, url) in bundles {
        if base.join(&dir_name).exists() {
            continue;
        }
        progress(format!("downloading {dir_name} (one-time)…"));
        let measured = CHECKED.iter().find(|(name, _)| *name == dir_name);
        let measured = measured.map(|(_, measured)| *measured);
        if let Err(e) = fetch_and_unpack(&url, measured, base, &dir_name, progress) {
            notes.push(format!("{dir_name} download failed: {e}"));
        } else {
            progress(format!("{dir_name} ready"));
        }
    }
    notes
}

/// Counts bytes read through it and reports coarse progress.
struct Counting<'a, R> {
    inner: R,
    read: u64,
    last_report: u64,
    total_mb: Option<u64>,
    name: &'a str,
    progress: &'a dyn Fn(String),
}

impl<R: Read> Read for Counting<'_, R> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let n = self.inner.read(buf)?;
        self.read += n as u64;
        if self.read - self.last_report >= 25_000_000 {
            self.last_report = self.read;
            let got = self.read / 1_000_000;
            (self.progress)(match self.total_mb {
                Some(total) => format!("downloading {} — {got}/{total} MB", self.name),
                None => format!("downloading {} — {got} MB", self.name),
            });
        }
        Ok(n)
    }
}

/// Stream a .tar.bz2 to disk, then unpack into a temp dir and move the bundle
/// folder into place — a killed process never leaves a half-extracted folder
/// that the probe would mistake for an install.
fn fetch_and_unpack(
    url: &str,
    measured: Option<Measured>,
    base: &Path,
    name: &str,
    progress: &dyn Fn(String),
) -> Result<(), String> {
    std::fs::create_dir_all(base).map_err(|e| e.to_string())?;
    let resp = reqwest::blocking::Client::builder()
        .timeout(None) // large files on slow links — the read itself streams
        .build()
        .map_err(|e| e.to_string())?
        .get(url)
        .send()
        .map_err(|e| e.to_string())?
        .error_for_status()
        .map_err(|e| e.to_string())?;
    // Asked before the download: a replaced file was fetched whole with every
    // start, to be thrown away.
    if let (Some((want, _)), Some(got)) = (measured, resp.content_length())
        && want != got
    {
        return Err(format!(
            "its publisher replaced the file ({got} bytes, not {want})"
        ));
    }
    let total_mb = resp.content_length().map(|l| l / 1_000_000);
    let mut counted = Counting {
        inner: resp,
        read: 0,
        last_report: 0,
        total_mb,
        name,
        progress,
    };
    let tmp_file = base.join(format!(".download-{name}.tar.bz2"));
    let tmp_dir = base.join(format!(".extract-{name}"));
    let result = (|| {
        let mut file = File::create(&tmp_file).map_err(|e| e.to_string())?;
        std::io::copy(&mut counted, &mut file).map_err(|e| e.to_string())?;
        if let Some((_, want)) = measured {
            verify(&tmp_file, want)?;
        }
        progress(format!("unpacking {name}…"));
        let _ = std::fs::remove_dir_all(&tmp_dir);
        let file = File::open(&tmp_file).map_err(|e| e.to_string())?;
        tar::Archive::new(bzip2::read::BzDecoder::new(file))
            .unpack(&tmp_dir)
            .map_err(|e| e.to_string())?;
        std::fs::rename(tmp_dir.join(name), base.join(name)).map_err(|e| e.to_string())
    })();
    let _ = std::fs::remove_file(&tmp_file);
    let _ = std::fs::remove_dir_all(&tmp_dir);
    result
}

pub(super) fn verify(file: &Path, want: &str) -> Result<(), String> {
    let mut hash = sha2::Sha256::new();
    let mut file = File::open(file).map_err(|e| e.to_string())?;
    let mut part = vec![0; 1 << 20];
    loop {
        match file.read(&mut part).map_err(|e| e.to_string())? {
            0 => break,
            n => hash.update(&part[..n]),
        }
    }
    let got: String = hash.finalize().iter().map(|b| format!("{b:02x}")).collect();
    (got == want)
        .then_some(())
        .ok_or_else(|| format!("the file's checksum is {got}, not {want}"))
}

#[cfg(test)]
#[path = "tests/download.rs"]
mod tests;
