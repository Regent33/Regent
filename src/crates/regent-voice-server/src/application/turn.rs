//! One `/call/turn`: mic WAV → ASR → agent stream → per-sentence TTS, emitted
//! as NDJSON lines (`heard` → `reply` updates → ordered `audio` packets →
//! `timing`). The voice starts after sentence 1 while the model is still
//! writing; waits are bridged with a short filler.

use crate::domain::fence::FenceGate;
use crate::domain::sentences::SentenceSplitter;
use crate::domain::speakable::{strip_markdown, strip_spoken};
use crate::infra::deacon::DeaconRpc;
use crate::infra::engines::Engines;
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as B64;
use serde_json::json;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::mpsc;
pub mod early;
mod fillers;
mod instant;
mod keep;
mod listen;
pub mod note;
mod question;
pub mod ready;
mod synth;
mod timing;

pub use fillers::warm_fillers;
use fillers::{
    FILLER_REPEAT, FILLER_RETRY, FILLER_WAIT, FILLERS, MAX_FILLERS_PER_GAP, should_bridge_dead_air,
};
pub use listen::{run_text_turn, run_turn, warm_asr};
use question::spoken_question;
use synth::{KEEPALIVE_WAIT, STALL_TIMEOUT, Synth};

pub struct TurnDeps {
    pub engines: Engines,
    pub deacon: Option<Arc<DeaconRpc>>,
    /// Why the agent is off (spoken once in echo mode so the caller isn't
    /// left guessing what "I heard you say" means).
    pub agent_note: String,
    /// Regent anywhere: where the caller is, appended to what they said.
    pub note: Option<String>,
    /// The caller's own call session (`x-call-session`); `None` = the latest.
    pub session: Option<String>,
    /// The caller went on before Regent answered: join the words before.
    pub continues: bool,
    pub last_heard: Arc<crate::domain::continuation::LastHeard>,
    pub cards: Arc<crate::domain::spoken_answer::PendingCards>,
    pub ready: Arc<ready::Ready>,
}

pub(super) async fn run_agent_turn(
    deps: TurnDeps,
    heard: String,
    out: mpsc::Sender<String>,
    t0: Instant,
    t_asr: Duration,
) {
    let emit = |line: serde_json::Value| {
        let out = out.clone();
        async move {
            out.send(line.to_string()).await.ok();
        }
    };
    emit(json!({"heard": heard})).await;
    // `heard` stays this turn's own words (the client checks them against
    // Regent's voice); the agent gets the whole request.
    let session_key = deps.session.as_deref().unwrap_or("");
    let card = deps.cards.guard(session_key);
    let request = deps
        .last_heard
        .join(session_key, &heard, deps.continues, Instant::now());
    if request != heard {
        println!(
            "[turn] joined with the words before: {} chars",
            request.len()
        );
    }

    if instant::done(&deps, &request, &out, t0, t_asr).await {
        return;
    }

    // Without a voice, say why once and up front, like the ASR-missing path.
    if deps.engines.tts.is_none() {
        let why = &deps.engines.note;
        emit(json!({"error": format!("No voice yet, so this answer is text only: {why}")})).await;
    }

    // The agent, streamed token by token; with no deacon the call says why.
    let (dtx, mut drx) = mpsc::unbounded_channel();
    // Structured questions the agent asks mid-turn. They arrive on their own
    // channel because they are not reply text: they get a card and a spoken
    // prompt, never the sentence splitter.
    let (qtx, mut qrx) = mpsc::unbounded_channel();
    match deps.deacon.clone() {
        Some(rpc) => {
            let text = note::with_note(&request, deps.note.as_deref());
            let session = deps.session.clone();
            tokio::spawn(async move {
                rpc.stream_turn_with_questions(session.as_deref(), &text, dtx, Some(qtx))
                    .await;
            });
        }
        None => {
            let why = &deps.agent_note;
            let echo = format!(
                "I heard you say: {heard}. My agent brain isn't connected right now — {why}."
            );
            dtx.send(echo).ok();
            drop((dtx, qtx)); // that is all: left open, the turn waits until it stalls
        }
    }

    let mut synth = Synth::new(&deps, &out, t0);
    synth.made = deps.ready.take(session_key);
    // What it would like to remember: asked once the answer is over.
    let mut waiting = None;
    let mut splitter = SentenceSplitter::new();
    // Gate ```fenced``` spans (e.g. an appended `present` diagram spec) out of
    // the spoken stream; `full` still keeps everything for the client to parse.
    let mut gate = FenceGate::new();
    let mut full = String::new();
    let mut t_first_tok: Option<Duration> = None;
    // When the diagram spec reached the client, from t0 like `first_audio`, so
    // "did the diagram beat the voice?" is a subtraction.
    let mut t_spec: Option<Duration> = None;
    let mut bridged_dead_air = false;
    // True once a question, or a step for them to do, is on the screen: "let me
    // check that" would be a lie, and talking over them is worse than silence.
    let mut awaiting_answer = false;
    loop {
        // Barge-in or hang-up: the client drops the stream. Stop then, or the
        // abandoned answer burns CPU and delays the next one. (The deacon's own
        // turn is cancelled by the next turn's `turn.interrupt`.)
        if out.is_closed() {
            println!("[turn] caller disconnected (barge-in / hang-up) — stopping");
            return;
        }
        // Wait for the next brain delta. A long think / tool call streams nothing,
        // so bridge the silence with SPOKEN lines: the first at FILLER_WAIT (or
        // the first keepalive tick mid-reply), then one every ~FILLER_REPEAT
        // while the gap continues, capped per gap — the old single filler per
        // turn left minutes of tool work in dead air. Between fillers, a silent
        // `keepalive` line every KEEPALIVE_WAIT keeps the client's hung-turn
        // watchdog fed (it resets on any streamed line). End the turn only
        // after STALL_TIMEOUT of true continuous silence (deacon hung/dropped).
        let mut silent = Duration::ZERO;
        let mut fillers_spoken = 0usize;
        let mut retry = false;
        let next = loop {
            let waiting_first = t_first_tok.is_none() && fillers_spoken == 0;
            let wait = match (retry, waiting_first) {
                (true, _) => FILLER_RETRY,
                (_, true) => FILLER_WAIT,
                _ => KEEPALIVE_WAIT,
            };
            // A question paused the turn: put the card on screen and SAY the
            // prompt, so the caller can answer out loud or tap — the mic is
            // never closed for either.
            // A pointer (`{"point": …}`) is only drawn, never spoken.
            while let Ok(line) = qrx.try_recv() {
                if line.get("keep").is_some() {
                    waiting = Some(line);
                    continue;
                }
                emit(line.clone()).await;
                let Some(questionnaire) = line.get("question") else {
                    awaiting_answer |= line.pointer("/point/wait").is_some();
                    continue;
                };
                deps.cards.put(session_key, questionnaire, &synth.said);
                if let Some(prompt) = spoken_question(questionnaire) {
                    synth.card(&prompt).await;
                }
                awaiting_answer = true;
                silent = Duration::ZERO;
            }
            match tokio::time::timeout(wait, drx.recv()).await {
                Ok(d) => break d,
                Err(_) => {
                    silent += wait;
                    if silent >= STALL_TIMEOUT {
                        break None; // a real stall — end the turn
                    }
                    let due = FILLER_WAIT + FILLER_REPEAT * fillers_spoken as u32;
                    if !awaiting_answer && fillers_spoken < MAX_FILLERS_PER_GAP && silent >= due {
                        let said = synth.bridge().await;
                        bridged_dead_air |= said;
                        fillers_spoken += usize::from(said);
                        retry = !said && silent < KEEPALIVE_WAIT;
                    } else {
                        // Still working — keep the client's watchdog alive.
                        emit(json!({"keepalive": true})).await;
                    }
                }
            }
        };
        let Some(delta) = next else { break };
        if t_first_tok.is_none() {
            t_first_tok = Some(t0.elapsed());
        }
        full.push_str(&delta);
        // Speak only the un-fenced portion; the fenced spec is dropped here so
        // it never reaches TTS, while `full` (sent to the client) keeps it.
        let speakable = gate.push(&delta);
        // A butler reply LEADS with its diagram spec, and a fenced span yields
        // no speakable text, so the loop below sends no `reply` line for it.
        // Sent as it is written, it grows on the page before the voice begins.
        if gate.closed_fence() {
            t_spec.get_or_insert_with(|| t0.elapsed());
            emit(json!({"reply": full})).await;
        } else if gate.grown(t0.elapsed()) {
            emit(json!({"reply": full})).await;
        }
        let sentences = ready::written(&mut splitter, &speakable);
        // Bridge only the gap while the first real sentence is still forming.
        if sentences.is_empty()
            && should_bridge_dead_air(synth.first_audio, t0.elapsed(), bridged_dead_air)
        {
            let i = rand::random::<u32>() as usize % FILLERS.len();
            synth.filler(i, FILLERS[i]).await;
            bridged_dead_air = true;
        }
        for sentence in sentences {
            if out.is_closed() {
                return; // barged over mid-reply — don't synth the rest
            }
            // Update the transcript per SENTENCE, not per token — per-token
            // floods the client and degrades its main-thread VAD.
            emit(json!({"reply": full})).await;
            synth.sentence(&sentence).await;
        }
    }
    emit(json!({"reply": full})).await;
    synth
        .finish(splitter.flush(), &full, t_spec.is_some())
        .await;
    drop(card);
    keep::ask(&deps, waiting, &mut qrx, &mut synth).await;

    let timing = timing::report(t0, t_asr, t_first_tok, synth.first_audio, t_spec);
    emit(json!({"timing": timing})).await;
}

#[cfg(test)]
#[path = "turn_tests.rs"]
mod tests;
