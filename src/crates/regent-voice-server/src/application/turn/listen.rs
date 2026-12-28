//! The turn's front half: what the caller said, heard (noise gates, then
//! ASR) or typed, handed to the agent. Split from `turn.rs` (file-size rule).

use super::{TurnDeps, keep, run_agent_turn};
use crate::domain::spoken_answer::Heard;
use crate::infra::deacon::keep::KEEP;
use crate::infra::engines::Engines;
use serde_json::json;
use std::time::{Duration, Instant};
use tokio::sync::mpsc;

/// Warm the whisper graph so the FIRST real transcribe of the session doesn't
/// pay the cold start (ONNX graph build + first-inference allocation) on top of
/// the caller's wait — ASR is fully serial ahead of the model, so that penalty
/// lands squarely in the gap before Regent answers. The fillers are
/// pre-synthesized the same way; whisper was the one hot-path engine left cold.
/// Blocking (runs an inference) — call from `spawn_blocking`.
pub fn warm_asr(engines: &Engines) {
    let Some(asr) = engines.asr.clone() else {
        return;
    };
    if asr.hosted_active() {
        println!("[warm] listening is hosted; the local recognizer stays cold");
        return;
    }
    // 0.3s of 16 kHz mono silence: whisper pads to its fixed window internally,
    // so this still exercises the full encoder/decoder. The (blank) transcript
    // is thrown away — we only want the graph hot.
    match asr.transcribe(&silent_wav_16k(4800), None) {
        Ok(_) => println!("[warm] listening warmed"),
        Err(e) => println!("[warm] listening warmup skipped ({e})"),
    }
}

/// A minimal PCM16 mono WAV of `samples` silent frames at 16 kHz, for warmup.
pub(super) fn silent_wav_16k(samples: usize) -> Vec<u8> {
    const RATE: u32 = 16_000;
    let data_len = samples * 2;
    let mut w = Vec::with_capacity(44 + data_len);
    w.extend_from_slice(b"RIFF");
    w.extend_from_slice(&((36 + data_len) as u32).to_le_bytes());
    w.extend_from_slice(b"WAVE");
    w.extend_from_slice(b"fmt ");
    w.extend_from_slice(&16u32.to_le_bytes()); // fmt chunk size
    w.extend_from_slice(&1u16.to_le_bytes()); // PCM
    w.extend_from_slice(&1u16.to_le_bytes()); // mono
    w.extend_from_slice(&RATE.to_le_bytes());
    w.extend_from_slice(&(RATE * 2).to_le_bytes()); // byte rate
    w.extend_from_slice(&2u16.to_le_bytes()); // block align
    w.extend_from_slice(&16u16.to_le_bytes()); // bits per sample
    w.extend_from_slice(b"data");
    w.extend_from_slice(&(data_len as u32).to_le_bytes());
    w.resize(44 + data_len, 0); // silence
    w
}

/// Run one turn, sending NDJSON lines (without trailing newline) into `out`.
pub async fn run_turn(
    deps: TurnDeps,
    body: Vec<u8>,
    language: Option<String>,
    out: mpsc::Sender<String>,
    early: Option<super::early::Transcript>,
    verify_only: bool,
) {
    let emit = |line: serde_json::Value| {
        let out = out.clone();
        async move {
            out.send(line.to_string()).await.ok();
        }
    };
    let t0 = Instant::now();
    let Some(asr) = deps.engines.asr.clone() else {
        emit(json!({"error": format!("ASR: {}", deps.engines.note)})).await;
        return;
    };

    // Server-side VAD safety net (see domain::vad). The client already
    // energy-gates the mic, but its VAD runs on the browser main thread and a
    // noise burst can clip past it — and whisper then hallucinates words from
    // that room noise, which drives a phantom agent turn (the reported "picks
    // up noise" bug). Decode the PCM once and, if it's near-silence or a blip
    // too short to be speech, drop it BEFORE whisper runs (also saves the
    // wasted ASR latency). Parse failures fall through to ASR, which reports
    // them with a clear message.
    let vad = crate::domain::vad::VadConfig::from_env();
    let stats = crate::domain::wav::parse_pcm16_mono(&body)
        .ok()
        .map(|(rate, samples)| crate::domain::vad::analyze(&samples, rate, vad.min_rms));
    if let Some(stats) = &stats
        && let Some(reason) = crate::domain::vad::pre_asr_reject(stats, &vad)
    {
        println!(
            "[turn] gated ({reason}): peak_rms={:.4} floor_rms={:.4} voiced={:.2}s — no ASR",
            stats.peak_rms, stats.floor_rms, stats.voiced_secs
        );
        emit(json!({"noise": {"reason": reason}})).await;
        return; // stay listening; don't flash a spurious "heard"
    }

    let mut early = early.or_else(|| {
        stats.as_ref()?;
        super::early::backup(asr.as_ref(), language.as_deref(), &body)
    });
    let hosted = asr.hosted_active();
    let (heard, unused) = tokio::task::spawn_blocking(move || {
        let result = asr.transcribe_call(&body, language.as_deref(), &mut || {
            let job = early.take()?;
            tokio::runtime::Handle::current()
                .block_on(job)
                .ok()?
                .ok()
                .filter(|s| !s.trim().is_empty())
        });
        (result, early)
    })
    .await
    .unwrap_or_else(|e| (Err(e.to_string()), None));
    let heard = match heard {
        Ok(h) => {
            let session = deps.session.as_deref().unwrap_or("");
            let asked = crate::domain::wake::request(h.trim().to_owned());
            deps.ready.as_asked(session, asked)
        }
        Err(e) => {
            emit(json!({"error": format!("ASR: {e}")})).await;
            return;
        }
    };
    if let Some(unused) = unused {
        if hosted && unused.is_finished() {
            if let Ok(Ok(here)) = unused.await {
                deps.ready.compare(&here, &heard);
            }
        } else {
            unused.abort();
        }
    }
    let t_asr = t0.elapsed();
    if heard.is_empty() {
        println!("[turn] asr={:.2}s · no speech", t_asr.as_secs_f32());
        emit(json!({"noise": {"reason": "empty_asr"}})).await;
        return; // VAD blip — nothing said
    }
    // Post-ASR net: quiet audio + a stock whisper silence-phrase = a
    // hallucination, not a turn. Drop it rather than answer phantom noise.
    if let Some(stats) = &stats
        && crate::domain::vad::is_noise_hallucination(&heard, stats, &vad)
    {
        println!(
            "[turn] dropped likely hallucination {heard:?}: voiced_rms={:.4}",
            stats.voiced_rms
        );
        emit(json!({"noise": {"reason": "asr_hallucination"}})).await;
        return;
    }
    if answered_card(&deps, &heard, true, !verify_only, &out).await {
        return;
    }
    // The caller must compare this transcript with playback before the
    // engine can interrupt the old answer. A dropped probe starts no work.
    if verify_only {
        emit(json!({"heard": heard})).await;
        return;
    }
    run_agent_turn(deps, heard, out, t0, t_asr).await;
}

/// A short yes or no while a permission card waits answers it, as do the
/// words said or typed while any other card waits; the paused turn carries
/// on. Regent's own prompt heard back, or words that are no answer, leave the
/// card waiting: no turn starts, so nothing interrupts the paused one. `heard`
/// is not sent: the client would take it as a new turn and cut the paused one
/// off. Typed words (`spoken` false) are never held. `aloud`: Regent may speak
/// here. False: a new turn.
async fn answered_card(
    deps: &TurnDeps,
    heard: &str,
    spoken: bool,
    aloud: bool,
    out: &mpsc::Sender<String>,
) -> bool {
    let Some(rpc) = deps.deacon.as_ref() else {
        return false;
    };
    let key = deps.session.as_deref().unwrap_or("");
    let judged = if spoken {
        deps.cards.answer(key, heard)
    } else {
        deps.cards.answer_typed(key, heard)
    };
    let answer = match judged {
        Heard::Answer(answer) => answer,
        // Logs tell Regent's own voice apart from words that are no answer.
        held @ (Heard::Echo | Heard::Waits) => {
            let reason = if held == Heard::Echo {
                "card_echo"
            } else {
                "card_waits"
            };
            println!("[turn] card still waiting ({reason})");
            out.send(json!({"noise": {"reason": reason}}).to_string())
                .await
                .ok();
            return true;
        }
        Heard::NewTurn => return false,
    };
    let Some(session) = rpc.caller_session(deps.session.as_deref()).await else {
        return false;
    };
    let given = answer["answers"][0][1].clone();
    let memory = answer["answers"][0][0] == KEEP;
    let done = rpc.answer_question(&session, answer).await;
    if !done && !memory {
        return false; // the card already went (answered, timed out)
    }
    println!("[turn] card answered out loud: {}", given["kind"]);
    out.send(json!({"answered": given}).to_string()).await.ok();
    if memory {
        let yes = given["yes"] == true;
        keep::decided(deps, heard, (yes, done), aloud, out).await;
    }
    true
}

/// Typed Butler input joins the same agent/TTS/diagram stream after the ASR
/// boundary, so keyboard and microphone turns share one session and behavior.
pub async fn run_text_turn(deps: TurnDeps, text: String, out: mpsc::Sender<String>, spoken: bool) {
    let heard = text.trim().to_owned();
    if heard.is_empty() {
        out.send(json!({"error": "typed message is empty"}).to_string())
            .await
            .ok();
        return;
    }
    let t0 = Instant::now();
    if answered_card(&deps, &heard, spoken, true, &out).await {
        return;
    }
    run_agent_turn(deps, heard, out, t0, Duration::ZERO).await;
}

#[cfg(test)]
#[path = "listen_tests.rs"]
mod tests;
