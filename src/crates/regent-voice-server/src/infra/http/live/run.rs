//! One live turn from the open line to the kept conversation.
use super::{
    abilities,
    calls::{Line, dial},
    exchange::{Turn, exchange},
    hand_over::Caller,
    output::{Exchange, Output, Result},
    socket::Socket,
    wire,
};
use crate::infra::deacon::files::given_name;
use base64::{Engine, engine::general_purpose::STANDARD};
use futures::FutureExt;
use regent_speech::live::{Choice, Wire};
use serde_json::json;
use std::{sync::Arc, time::Duration};
use tokio::time::timeout;

/// Returns the line, for the next turn, when it stays open.
pub(super) async fn run(
    choice: &Choice,
    key: &str,
    samples: &[f32],
    (line, history): (Option<Line>, Vec<Exchange>),
    caller: &Caller,
    out: &mut Output,
) -> Result<Option<Socket>> {
    let model = choice.model;
    let turn = prepare(choice, samples, caller).await;
    // Its first call may have to load the models.
    let patience = if model.is_local() { 60 } else { 12 };
    let line = line.unwrap_or_else(|| dial(choice.clone(), key.to_owned(), history));
    let mut ws = timeout(Duration::from_secs(patience), line)
        .await
        .map_err(|_| "Live voice connection timed out.")??;
    if let Err(why) = exchange(&mut ws, model, &turn, &caller.tx, out).await {
        // The work is done and its answer is here: only the live voice is gone.
        return say_here(caller).await.map(|()| None).ok_or(why);
    }
    Ok((model.wire != Wire::Live).then_some(ws))
}

/// The recording, and what the caller handed over since they last spoke.
async fn prepare(choice: &Choice, samples: &[f32], caller: &Caller) -> Turn {
    let (state, session) = (&caller.state, &caller.session);
    let agent = state.deacon.read().await.clone();
    let names = agent.map(|a| a.new_files(session)).unwrap_or_default();
    let shown = state.live.shown(session);
    let (shown, pictures): (Vec<_>, Vec<_>) = shown.into_iter().unzip();
    let sees = abilities::sees(choice.model);
    let note = (!names.is_empty()).then(|| {
        let what = names.iter().map(|name| {
            let seen = sees && shown.contains(name);
            let how = if seen {
                "you see it"
            } else {
                "you can't see it, pass it on"
            };
            format!("{} ({how})", given_name(name))
        });
        let what = what.collect::<Vec<_>>().join(", ");
        format!("With what they say next, the caller gives you: {what}.")
    });
    if !names.is_empty() {
        caller
            .tx
            .send(json!({"files": names}).to_string())
            .await
            .ok();
    }
    let hand = caller.clone();
    Turn {
        pcm: wire::pcm(choice.model.wire, samples),
        pictures: if sees { pictures } else { Vec::new() },
        note,
        words: caller.words.clone(),
        hand_over: Box::new(move || hand.clone().ask().boxed()),
    }
}

/// The agent's answer in the voice of this computer. `None`: there is none.
async fn say_here(caller: &Caller) -> Option<()> {
    let said = caller.answer.lock().unwrap().clone()?;
    let reply = json!({"reply": said, "live": true});
    caller.tx.send(reply.to_string()).await.ok();
    let tts = caller.state.speech().await.tts;
    let spoken = tokio::task::spawn_blocking(move || tts?.synthesize(&said).ok());
    if let Some(audio) = spoken.await.ok().flatten() {
        let wav = STANDARD.encode(regent_speech::wav::encode(&audio));
        caller.tx.send(json!({"audio": wav}).to_string()).await.ok();
    }
    Some(())
}

/// What the live model answered by itself joins the call's conversation, so
/// Regent knows it when something is asked of it next. Cut off in the middle,
/// it is kept as far as it got.
pub(super) fn keep(caller: &Caller, out: &Output) {
    let reply = out.answered();
    let by_itself = !out.handed_over && !reply.is_empty();
    // Not the caller itself: that would hold their reply open.
    let (state, session) = (Arc::clone(&caller.state), caller.session.clone());
    let (words, exchange) = (caller.words.clone(), Arc::clone(&out.said));
    tokio::spawn(async move {
        let Some(said) = words.await else { return };
        {
            let mut exchange = exchange.lock().unwrap();
            if exchange.0.is_empty() {
                exchange.0.clone_from(&said);
            }
        }
        let agent = state.deacon.read().await.clone();
        if let Some(agent) = agent.filter(|_| by_itself) {
            agent.record(&session, &said, &reply).await;
        }
    });
}
