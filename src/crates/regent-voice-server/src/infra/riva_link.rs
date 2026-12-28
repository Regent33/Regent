//! NVIDIA's gRPC connection for a call's voice and its listening: opened
//! while they still talk or on first use, inside the server's runtime, kept
//! between requests, and driven from the blocking thread a sentence or a turn
//! is handled on.

use super::key_ring::Failure;
use regent_speech::call_voices::{another_key_may_help, riva, riva_online};
use std::future::Future;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use tokio::runtime::Handle;
use tonic::transport::Channel;

/// An idle connection is trusted this long.
const FRESH: Duration = Duration::from_secs(60);
/// How long the next piece of sound may take.
const PIECE: Duration = Duration::from_secs(20);

#[derive(Default)]
pub struct RivaLink {
    link: Mutex<Option<(Channel, Instant)>>,
    /// NVIDIA didn't send the sound in pieces: it is asked for whole.
    whole: AtomicBool,
}

/// A sentence's raw samples.
pub enum RivaSound {
    Whole(Vec<u8>),
    Pieces(Box<dyn Iterator<Item = Result<Vec<u8>, String>> + Send>),
}

fn runtime() -> Result<Handle, Failure> {
    Handle::try_current()
        .map_err(|_| Failure::other("NVIDIA: no runtime to reach it on".to_owned()))
}

fn failure((why, status): riva::Failure) -> Failure {
    Failure {
        why,
        next_key: another_key_may_help(status),
    }
}

impl RivaLink {
    /// Runs `call` on the connection, blocking this (non-runtime) thread; a
    /// refusal reads, and switches keys, like any provider's.
    pub fn run<T, F>(&self, call: impl FnOnce(Channel) -> F) -> Result<T, Failure>
    where
        F: Future<Output = Result<T, riva::Failure>>,
    {
        let handle = runtime()?;
        let channel = {
            let mut link = self.link.lock().unwrap_or_else(|e| e.into_inner());
            let channel = match link.take() {
                Some((channel, _)) => channel,
                None => {
                    let _in_runtime = handle.enter();
                    riva::channel().map_err(Failure::other)?
                }
            };
            *link = Some((channel.clone(), Instant::now()));
            channel
        };
        handle.block_on(call(channel)).map_err(failure)
    }

    /// Opens the connection, unless it was used just now. No key goes along.
    pub fn warm(&self) {
        let used = |link: &Option<(Channel, Instant)>| {
            link.as_ref().is_some_and(|(_, at)| at.elapsed() < FRESH)
        };
        if used(&self.link.lock().unwrap_or_else(|e| e.into_inner())) {
            return;
        }
        let Ok(handle) = runtime() else { return };
        if let Ok(channel) = handle.block_on(riva::connect()) {
            let mut link = self.link.lock().unwrap_or_else(|e| e.into_inner());
            if !used(&link) {
                *link = Some((channel, Instant::now()));
            }
        }
    }

    /// `text` in `voice`, in pieces as it is made. Whole if NVIDIA only does
    /// that, and from then on.
    pub fn speak(&self, key: &str, voice: &str, text: &str) -> Result<RivaSound, Failure> {
        let whole = || {
            let bytes = self.run(|ch| async move { riva::speak(&ch, key, voice, text).await })?;
            if bytes.is_empty() {
                return Err(Failure::other("NVIDIA sent no audio".to_owned()));
            }
            Ok(RivaSound::Whole(bytes))
        };
        if self.whole.load(Ordering::Relaxed) {
            return whole();
        }
        let speaking = self.run(|ch| async move {
            let begun = riva_online::speak(ch, key, voice, text);
            let late = |_| ("NVIDIA didn't answer in time".to_owned(), 503_u16);
            tokio::time::timeout(PIECE, begun).await.map_err(late)?
        });
        let mut speaking = match speaking {
            Ok(speaking) => speaking,
            Err(refused) if refused.next_key => return Err(refused),
            Err(_) => {
                let sound = whole()?;
                self.whole.store(true, Ordering::Relaxed);
                return Ok(sound);
            }
        };
        let handle = runtime()?;
        let pieces = std::iter::from_fn(move || {
            let next = async { tokio::time::timeout(PIECE, speaking.next()).await };
            let late = |_| Err("NVIDIA stopped in the middle of a sentence".to_owned());
            handle.block_on(next).unwrap_or_else(late).transpose()
        });
        Ok(RivaSound::Pieces(Box::new(pieces)))
    }
}
