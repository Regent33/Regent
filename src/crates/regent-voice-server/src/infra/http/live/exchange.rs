//! One turn with a live model: the caller's recording goes in, its voice comes
//! back, and what it asks for in between is done.
use super::{
    abilities::{self, Ask, Call},
    output::{Output, Result},
    socket::{Socket, TIMEOUT, read, send},
    wire,
};
use futures::future::{BoxFuture, FutureExt, Shared};
use regent_speech::live::{Model, Wire};
use serde_json::{Value, json};
use tokio::sync::mpsc::Sender;
use tokio::time::{Duration, Instant, MissedTickBehavior, interval, sleep_until, timeout};

/// GPT-Live doesn't say when it is done: this long without a sound, it is.
const QUIET: Duration = Duration::from_millis(1400);
/// A quick model is done before this computer has written the words down.
const WRITTEN: Duration = Duration::from_secs(3);
const DRAWN: &str = "It is on their screen now. Talk about it.";
const ONCE: &str = "That was passed on already. Tell them what came back.";

/// What goes in with the caller's voice, and who does what the model asks for.
pub(super) struct Turn {
    pub pcm: Vec<u8>,
    /// JPEGs, for a model that sees.
    pub pictures: Vec<Vec<u8>>,
    /// Something it should know before the words.
    pub note: Option<String>,
    /// The caller's words, as this computer hears them.
    pub words: Shared<BoxFuture<'static, Option<String>>>,
    /// Has Regent's agent do what those words ask for; its answer.
    pub hand_over: Box<dyn Fn() -> BoxFuture<'static, String> + Send + Sync>,
}

async fn speak(ws: &mut Socket, model: &Model, turn: &Turn) -> Result<()> {
    let api = model.wire;
    if let Some(note) = &turn.note {
        send(ws, abilities::note(model, note)).await?;
    }
    if api == Wire::Gemini {
        send(ws, json!({"realtimeInput":{"activityStart":{}}})).await?;
    }
    // Alibaba takes a picture only once there is sound.
    let first = usize::from(api == Wire::Qwen);
    let mut chunks = turn.pcm.chunks(9600);
    for chunk in chunks.by_ref().take(first) {
        send(ws, wire::audio(api, chunk)).await?;
    }
    for picture in &turn.pictures {
        send(ws, abilities::picture(api, picture)).await?;
    }
    for chunk in chunks {
        send(ws, wire::audio(api, chunk)).await?;
    }
    for event in wire::finish(api) {
        send(ws, event).await?;
    }
    Ok(())
}

/// The answers so far go to the model, and it speaks again.
async fn tell(ws: &mut Socket, api: Wire, answers: &mut Vec<Value>) -> Result<()> {
    for answer in answers.drain(..).chain(abilities::go_on(api)) {
        send(ws, answer).await?;
    }
    Ok(())
}

pub(super) async fn exchange(
    ws: &mut Socket,
    model: &Model,
    turn: &Turn,
    tx: &Sender<String>,
    out: &mut Output,
) -> Result<()> {
    let api = model.wire;
    let patience = Duration::from_secs(match api {
        Wire::Live => 18,
        _ if model.is_local() => 100,
        _ => 22,
    });
    speak(ws, model, turn).await?;
    let mut words = turn.words.clone();
    // OpenAI and Alibaba send the caller's words only for a price.
    let mut listening = matches!(api, Wire::Realtime | Wire::Qwen);
    let mut work: Option<BoxFuture<'static, (Call, String)>> = None;
    let mut answers: Vec<Value> = Vec::new();
    // How much sound there was when it got an answer: more has to come.
    let mut answered_at: Option<usize> = None;
    let mut broken = None;
    let mut last = Instant::now();
    // GPT-Live has no commit. Keep its audio clock moving with silence after
    // the submitted microphone turn.
    let silence = wire::audio(api, &[0; 1920]);
    let mut tick = interval(Duration::from_millis(40));
    tick.set_missed_tick_behavior(MissedTickBehavior::Skip);
    loop {
        let owed = answered_at.is_some_and(|before| out.sound() <= before);
        tokio::select! {
            _ = tick.tick(), if api == Wire::Live && broken.is_none() => {
                if out.spoken() && !owed && work.is_none() && last.elapsed() >= QUIET {
                    break;
                }
                send(ws, silence.clone()).await?;
            }
            () = sleep_until(last + patience), if work.is_none() => {
                if out.spoken() { break; }
                return Err(TIMEOUT);
            }
            heard = &mut words, if listening => {
                listening = false;
                out.hear(tx, heard.as_deref().unwrap_or_default()).await?;
            }
            (call, text) = async { work.as_mut().unwrap().await }, if work.is_some() => {
                work = None;
                if let Some(why) = broken { return Err(why); }
                answers.push(abilities::answer(api, &call, &text));
                tell(ws, api, &mut answers).await?;
                (answered_at, last) = (Some(out.sound()), Instant::now());
            }
            event = read(ws), if broken.is_none() => {
                let event = match event {
                    // What is being done is still finished, and then said here.
                    Err(why) if work.is_some() => { broken = Some(why); continue; }
                    event => event?,
                };
                let calls = abilities::calls(api, &event);
                if calls.is_empty() {
                    let before = out.sound();
                    let done = out.accept(api, &event, tx).await?;
                    if api != Wire::Live || out.sound() > before { last = Instant::now(); }
                    if done && work.is_none() && !owed { break; }
                    continue;
                }
                for call in calls {
                    let text = match &call.ask {
                        Ask::HandOver if !out.handed_over => {
                            out.handed_over = true;
                            let done = (turn.hand_over)();
                            work = Some(async move { (call, done.await) }.boxed());
                            continue;
                        }
                        Ask::HandOver => ONCE,
                        Ask::Draw(diagram) => {
                            tx.send(json!({"drawn":diagram}).to_string()).await.ok();
                            DRAWN
                        }
                        Ask::Not(why) => *why,
                    };
                    answers.push(abilities::answer(api, &call, text));
                }
                if work.is_none() {
                    tell(ws, api, &mut answers).await?;
                    answered_at = Some(out.sound());
                }
                last = Instant::now();
            }
        }
    }
    if api == Wire::Live {
        send(ws, json!({"type":"session.close"})).await.ok();
    }
    if listening && let Ok(heard) = timeout(WRITTEN, &mut words).await {
        out.hear(tx, heard.as_deref().unwrap_or_default()).await?;
    }
    if !out.spoken() {
        return Err("The live model returned no speech. Check model support and your key.");
    }
    Ok(())
}

#[cfg(test)]
#[path = "exchange_tests.rs"]
mod tests;
