//! The streaming TTS synthesizer for a call turn.
//! Split from `turn.rs` (file-size rule).

use super::ready::Made;
use super::*;
#[path = "packets.rs"]
mod packets;

/// While the brain is still working (long think / tool calls) it streams nothing,
/// so emit a silent `keepalive` line this often. The client resets its hung-turn
/// watchdog on any streamed line, so a legit long turn is never mistaken for a
/// dead one. Must stay well under the client's silence threshold.
pub(super) const KEEPALIVE_WAIT: Duration = Duration::from_secs(8);
/// Give up on a turn only after this much *continuous* brain silence (a real
/// stall — deacon hung or dropped), rather than keepalive-ing forever. 10 min:
/// deep context searches legitimately stream nothing for minutes (keepalives
/// bridge the client), and 3 min was ending real turns early.
pub(super) const STALL_TIMEOUT: Duration = Duration::from_secs(600);
/// How many sentences Butler actually SPEAKS before handing off to the screen.
/// The full reply always streams to the transcript; this caps only the voice.
/// A low cap cut explanations off mid-thought (text complete, but the voice
/// stopped), so this is set high enough to speak a real, long explanation all
/// the way through — it is only a backstop against a runaway essay, never the
/// target length. The conversational prompt keeps ordinary chatter short.
const MAX_SPOKEN_SENTENCES: u8 = 12;
const SPOKEN_HANDOFF: &str = "I've put the rest on screen.";

/// Sanitize a sentence once and emit ordered WAV packets as they arrive.
pub(super) struct Synth {
    pub(super) engines: Engines,
    pub(super) out: mpsc::Sender<String>,
    pub(super) idx: u32,
    pub(super) first_audio: Option<Duration>,
    /// When the caller will have heard everything sent so far.
    pub(super) quiet_from: Option<Instant>,
    pub(super) t0: Instant,
    pub(super) spoken_sentences: u8,
    /// Everything this turn has said out loud: heard back through the mic,
    /// these words are Regent, not the owner (A7).
    pub(super) said: String,
    /// The first sentence, when its voice was made ready (`ready`).
    pub(super) made: Option<Made>,
}

/// What is said of a sentence, if anything.
pub(super) fn speakable(text: &str) -> Option<String> {
    let clean = strip_markdown(&strip_spoken(text));
    (!clean.is_empty()).then_some(clean)
}

impl Synth {
    pub(super) fn new(deps: &TurnDeps, out: &mpsc::Sender<String>, t0: Instant) -> Self {
        Self {
            engines: deps.engines.clone(),
            out: out.clone(),
            idx: 0,
            first_audio: None,
            quiet_from: None,
            t0,
            spoken_sentences: 0,
            said: String::new(),
            made: None,
        }
    }

    /// Words about to be heard that are not reply text: for the client's echo
    /// veto, and for what this turn has said.
    pub(super) async fn announce(&mut self, text: &str) {
        let line = json!({"filler": text}).to_string();
        self.out.send(line).await.ok();
        self.said.push_str(text);
        self.said.push(' ');
    }

    pub(super) async fn failed(&mut self, why: &str) {
        let line = json!({"error": format!("TTS: {why}")}).to_string();
        self.out.send(line).await.ok();
    }

    pub(super) async fn sentence(&mut self, text: &str) {
        let Some(mut clean) = speakable(text) else {
            return;
        };
        if self.spoken_sentences < MAX_SPOKEN_SENTENCES {
            self.spoken_sentences += 1;
        } else if self.spoken_sentences == MAX_SPOKEN_SENTENCES {
            self.spoken_sentences += 1;
            clean = SPOKEN_HANDOFF.to_owned();
        } else {
            return;
        }
        let Some(tts) = self.engines.tts.clone() else {
            return;
        };
        self.said.push_str(&clean);
        self.said.push(' ');
        self.play_sentence(tts, clean).await;
    }
}

#[cfg(test)]
#[path = "synth_tests.rs"]
mod tests;
