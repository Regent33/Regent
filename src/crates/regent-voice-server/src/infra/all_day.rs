//! Who listens for "Hey Regent". Parakeet on one thread: 0.16 s of the processor
//! for each sound in the room, not 1.49 as on four, whose helpers keep a core busy
//! while they wait (measured 2026-12-28). It takes 207 ms and not 151, which a
//! call would feel. So calls have one of their own, and it leaves memory between.

use super::engines::AsrEngine;
use super::onnx::{Ear, Kept};
use super::parakeet::{by_pieces, level, open};
use crate::domain::wav::parse_pcm16_mono;
use std::path::Path;
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// Nobody made a sound for this long, or "Hey Regent" is off.
const STAYS: Duration = Duration::from_secs(300);

pub struct AllDay<T = Ear> {
    ear: Kept<T>,
    used: Mutex<Option<Instant>>,
}

impl AllDay {
    pub(super) fn new(dir: &Path) -> Self {
        let dir = dir.to_owned();
        Self::of(Kept::later(
            "Hey Regent's Parakeet",
            Box::new(move || open(&dir, 1)),
        ))
    }
}

impl<T> AllDay<T> {
    fn of(ear: Kept<T>) -> Self {
        let used = Mutex::default();
        Self { ear, used }
    }

    fn with<R>(&self, work: impl FnOnce(&T) -> R) -> Result<R, String> {
        *self.used.lock().unwrap() = Some(Instant::now());
        self.ear.with(work)
    }

    /// It leaves memory once it wasn't needed for a while.
    fn rest(&self, now: Instant) {
        let mut used = self.used.lock().unwrap();
        if used.is_some_and(|used| now.saturating_duration_since(used) >= STAYS) {
            *used = None;
            self.ear.unload();
        }
    }
}

impl AsrEngine for AllDay {
    fn transcribe(&self, audio: &[u8], _: Option<&str>) -> Result<String, String> {
        by_pieces(audio, |piece| {
            let (rate, samples) = parse_pcm16_mono(piece)?;
            self.with(|ear| ear.hear(rate, &level(&samples)))
        })
    }

    /// A call begins, and has its own.
    fn unload(&self) {
        *self.used.lock().unwrap() = None;
        self.ear.unload();
    }

    fn settle(&self) {
        self.rest(Instant::now());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};

    #[test]
    fn it_is_read_when_needed_and_leaves_when_the_room_is_quiet() {
        let reads = Arc::new(AtomicUsize::new(0));
        let count = Arc::clone(&reads);
        let read = move || Ok(count.fetch_add(1, SeqCst));
        let ear = AllDay::of(Kept::later("test", Box::new(read)));
        assert_eq!(reads.load(SeqCst), 0, "not before somebody listens");
        let began = Instant::now();
        ear.with(|_| ()).unwrap();
        ear.rest(began + STAYS / 2);
        ear.with(|_| ()).unwrap();
        assert_eq!(reads.load(SeqCst), 1, "it stayed");
        ear.rest(Instant::now() + STAYS);
        ear.with(|_| ()).unwrap();
        assert_eq!(reads.load(SeqCst), 2, "it had left");
    }
}
