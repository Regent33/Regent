//! The same Kokoro voice, sooner. Kokoro held the last sound of every phrase
//! for half a second, nearly all of it silence, ran one step on a single core,
//! and worked as hard on silence as on speech: two thirds of the time for
//! "Paris,". `scripts/tools/quick-kokoro.py` changes all three in the model's
//! graph; the weights stay. What ships is the difference, 27 KB. It is applied
//! once, beside the downloaded model, which stays as it was.

use super::download::verify;
use std::fs::{self, File};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

/// `(copy from, how much, how much to add)` as three u64, then the bytes to add.
const EDITS: &[u8] = include_bytes!("kokoro-en-v0_19.patch");
/// The model the edits are for, and the result: size, then SHA-256.
const FROM: u64 = 345_555_491;
const TO: u64 = 345_567_669;
const TO_SHA256: &str = "7cd48b774038734245b59d3f786417c41763e86bdd79dfd0ee738041167a00b7";

/// The model file to load from `dir`: the quick one, made now if this is the
/// first time. Any other model, a full disk or a read-only folder keeps the
/// one that was downloaded.
pub(super) fn quick(dir: &Path) -> PathBuf {
    let (model, quick) = (dir.join("model.onnx"), dir.join("model.quick.onnx"));
    let size = |p: &Path| fs::metadata(p).map_or(0, |m| m.len());
    if size(&model) != FROM {
        return model;
    }
    if size(&quick) != TO {
        // Named after this process: two servers may start at once.
        let part = dir.join(format!(".quick-{}.onnx", std::process::id()));
        let made = rebuild(&model, EDITS, &part)
            .map_err(|e| e.to_string())
            .and_then(|()| verify(&part, TO_SHA256))
            .and_then(|()| fs::rename(&part, &quick).map_err(|e| e.to_string()));
        if let Err(e) = made {
            let _ = fs::remove_file(&part);
            eprintln!("[voice] the quicker Kokoro was not made: {e}");
        }
    }
    if size(&quick) == TO { quick } else { model }
}

fn rebuild(from: &Path, mut edits: &[u8], to: &Path) -> io::Result<()> {
    let mut old = File::open(from)?;
    let mut new = File::create(to)?;
    while !edits.is_empty() {
        let mut number = [0; 8];
        let mut next = || {
            edits
                .read_exact(&mut number)
                .map(|()| u64::from_le_bytes(number))
        };
        let (at, len, add) = (next()?, next()?, next()? as usize);
        old.seek(SeekFrom::Start(at))?;
        io::copy(&mut (&old).take(len), &mut new)?;
        let (added, rest) = edits
            .split_at_checked(add)
            .ok_or(io::ErrorKind::UnexpectedEof)?;
        new.write_all(added)?;
        edits = rest;
    }
    new.sync_all()
}

#[cfg(test)]
#[path = "tests/quick_kokoro.rs"]
mod tests;
