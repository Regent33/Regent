//! An answer made ready while the words may still go on: the model is asked
//! with what was said so far (`turn.head_start`) and its first sentence gets a
//! voice. None of it is heard before the real turn says that same sentence.

use super::note::with_note;
use super::synth::speakable;
use crate::domain::fence::FenceGate;
use crate::domain::sentences::SentenceSplitter;
use crate::domain::yes_no::words;
use crate::infra::deacon::DeaconRpc;
use crate::infra::engines::{CallAudio, TtsEngine};
use regent_kernel::AudioBuffer;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use tokio::sync::mpsc;
use tokio::task::{AbortHandle, JoinHandle};

/// One sentence being made, its sound handed over as it comes.
pub struct Made {
    text: String,
    voice: String,
    pub(super) sound: mpsc::Receiver<(AudioBuffer, bool)>,
    pub(super) work: JoinHandle<Result<(), String>>,
}

impl Made {
    pub(super) fn new(tts: Arc<dyn TtsEngine>, text: String, soon: bool) -> Self {
        let (tx, sound) = mpsc::channel(2);
        let (say, voice) = (text.clone(), voice(tts.as_ref()));
        let work = tokio::task::spawn_blocking(move || {
            match tts.sentence(&say, soon)? {
                CallAudio::Whole(audio) => {
                    let _ = tx.blocking_send((audio, false));
                }
                CallAudio::Stream(packets) => {
                    for chunk in packets {
                        if tx.blocking_send((chunk?, true)).is_err() {
                            break;
                        }
                    }
                }
            }
            Ok(())
        });
        Self {
            text,
            voice,
            sound,
            work,
        }
    }

    pub(super) fn says(&self, tts: &dyn TtsEngine, text: &str) -> bool {
        self.text == text && self.voice == voice(tts)
    }
}

fn voice(tts: &dyn TtsEngine) -> String {
    tts.local_warmup()
        .map(TtsEngine::cache_key)
        .unwrap_or_default()
}

#[derive(Default)]
struct Slot {
    session: String,
    /// The words the model was asked with, and all of what it was sent.
    heard: String,
    request: String,
    work: Option<AbortHandle>,
    made: Option<Made>,
}

impl Drop for Slot {
    fn drop(&mut self) {
        if let Some(work) = &self.work {
            work.abort();
        }
    }
}

#[derive(Default)]
pub struct Ready {
    slot: Mutex<Slot>,
    /// The hosted listener heard something else than this computer did.
    unlike: AtomicBool,
}

impl Ready {
    /// Whether what this computer hears counts: a hosted listener has the
    /// last word, and a request made for other words is wasted.
    pub fn alike(&self) -> bool {
        !self.unlike.load(Ordering::Relaxed)
    }

    /// One turn heard by both.
    pub fn compare(&self, here: &str, hosted: &str) {
        self.unlike.store(!same(here, hosted), Ordering::Relaxed);
    }

    /// `heard` as the model was asked with it already. Two hearings of the
    /// same words differ in their marks, and the turn would ask once more.
    pub fn as_asked(&self, session: &str, heard: String) -> String {
        let slot = self.slot.lock().unwrap();
        if slot.session == session && same(&slot.heard, &heard) {
            return slot.heard.clone();
        }
        heard
    }

    /// Starts on the answer to `heard`. The same words again change nothing,
    /// and other ones are asked by their turn: the engine sends one request
    /// ahead of each.
    pub fn begin(
        self: &Arc<Self>,
        rpc: Arc<DeaconRpc>,
        tts: Option<Arc<dyn TtsEngine>>,
        session: String,
        heard: &str,
        note: Option<&str>,
    ) {
        let mut slot = self.slot.lock().unwrap();
        let known = slot.session == session && same(&slot.heard, heard);
        let heard = if known { &slot.heard } else { heard.trim() };
        let (heard, request) = (heard.to_owned(), with_note(heard, note));
        if slot.session == session && slot.request == request {
            return;
        }
        let (ready, words, sid) = (Arc::clone(self), request.clone(), session.clone());
        let work = tokio::spawn(async move {
            let Some(mut answer) = rpc.head_start(&sid, &words).await else {
                let mut slot = ready.slot.lock().unwrap();
                if slot.session == sid && slot.request == words {
                    // Not yet (it is still looking at their screen, say).
                    slot.request.clear();
                }
                return;
            };
            // A hosted voice is paid for by the letter: only what is said.
            let Some(tts) = tts.filter(|tts| tts.local_warmup().is_some()) else {
                return;
            };
            if let Some(text) = first_sentence(&mut answer).await {
                let mut slot = ready.slot.lock().unwrap();
                if slot.session == sid && slot.request == words {
                    slot.made = Some(Made::new(tts, text, true));
                }
            }
        });
        *slot = Slot {
            session,
            heard,
            request,
            work: Some(work.abort_handle()),
            made: None,
        };
    }

    /// The turn itself begins, and does the rest on its own.
    pub(super) fn take(&self, session: &str) -> Option<Made> {
        let mut slot = self.slot.lock().unwrap();
        if slot.session != session {
            return None;
        }
        std::mem::take(&mut *slot).made.take()
    }
}

/// The same words, whatever the marks and capitals.
fn same(a: &str, b: &str) -> bool {
    words(a) == words(b)
}

/// The sentences `words` complete, or how far the first can already be said.
pub(super) fn written(splitter: &mut SentenceSplitter, words: &str) -> Vec<String> {
    let sentences = splitter.push(words);
    if sentences.is_empty() {
        return splitter.opening().into_iter().collect();
    }
    sentences
}

/// Cut exactly as the turn cuts it, or the turn would not say it.
async fn first_sentence(answer: &mut mpsc::UnboundedReceiver<Option<String>>) -> Option<String> {
    let (mut gate, mut splitter) = (FenceGate::new(), SentenceSplitter::new());
    while let Some(word) = answer.recv().await {
        let sentences = match &word {
            Some(word) => written(&mut splitter, &gate.push(word)),
            None => splitter.flush().into_iter().collect(),
        };
        if let Some(text) = sentences.iter().find_map(|s| speakable(s)) {
            return Some(text);
        }
    }
    None
}

#[cfg(test)]
#[path = "ready_tests.rs"]
mod tests;
