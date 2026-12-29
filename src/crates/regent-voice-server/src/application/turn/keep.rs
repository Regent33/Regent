//! "Should I remember this?" at the end of an answer. The words are put
//! together here, from exactly what would be saved: asked in the model's own
//! words, a page could have it say one thing and save another.

use super::*;
use crate::infra::deacon::keep::KEEP;
use serde_json::Value;

/// How long the engine may take to say what waits.
const LOOK: Duration = Duration::from_secs(4);
/// Longer than this isn't read out: a "yes" would be to words nobody heard.
/// It is on their screen, and is decided there.
const READ_OUT: usize = 220;
const LONG: &str = "There is something I'd like to remember. Please read it on your screen.";

/// Asks about what waits, if anything does: `early` came while the answer was
/// still being said, else it is still on its way in `lines`.
pub(super) async fn ask(
    deps: &TurnDeps,
    early: Option<Value>,
    lines: &mut mpsc::UnboundedReceiver<Value>,
    synth: &mut Synth,
) {
    let line = match early {
        Some(line) => line,
        None => {
            let next = async {
                while let Some(line) = lines.recv().await {
                    if line.get("keep").is_some() {
                        return Some(line);
                    }
                    synth.out.send(line.to_string()).await.ok();
                }
                None
            };
            let Ok(Some(line)) = tokio::time::timeout(LOOK, next).await else {
                return;
            };
            line
        }
    };
    let (Some(id), Some(content)) = (
        line["keep"]["id"].as_str(),
        line["keep"]["content"].as_str(),
    ) else {
        return;
    };
    if synth.out.send(line.to_string()).await.is_err() {
        return;
    }
    if content.chars().count() > READ_OUT {
        return synth.card(LONG).await;
    }
    let prompt = format!("Should I remember this? {content}");
    let card = json!({"id": id, "questions": [{"id": KEEP, "kind": "confirm", "prompt": prompt}]});
    let quiet = synth.quiet_from.unwrap_or_else(Instant::now);
    let session = deps.session.as_deref().unwrap_or("");
    deps.cards.put_free(session, &card, &synth.said, quiet);
    synth.card(&prompt).await;
}

/// What they said to it was carried out, or couldn't be: the card goes, and
/// they hear which. `aloud` is false while he is still being talked over.
pub(super) async fn decided(
    deps: &TurnDeps,
    heard: &str,
    (yes, done): (bool, bool),
    aloud: bool,
    out: &mpsc::Sender<String>,
) {
    println!("[turn] a memory was answered out loud: yes={yes} done={done}");
    deps.last_heard
        .forget(deps.session.as_deref().unwrap_or(""));
    out.send(json!({"keep": null}).to_string()).await.ok();
    if !aloud {
        return;
    }
    let said = match (done, yes) {
        (true, true) => "Okay, I'll remember that.",
        (true, false) => "Okay, I won't keep it.",
        (false, _) => "That didn't work. You can still decide it in Settings, under Memory.",
    };
    for line in [json!({"heard": heard}), json!({"reply": said})] {
        out.send(line.to_string()).await.ok();
    }
    Synth::new(deps, out, Instant::now()).sentence(said).await;
}

#[cfg(test)]
#[path = "keep_tests.rs"]
mod tests;
