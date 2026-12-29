//! "Scroll down" is done before the model hears it (`turn.instant`).

use super::{TurnDeps, timing};
use serde_json::json;
use std::time::{Duration, Instant};
use tokio::sync::mpsc;

/// Whether `request` was a command the computer has now done. The caller
/// reads what happened; nothing is said, since they can see it. False:
/// nothing happened and it is the model's to answer.
pub(super) async fn done(
    deps: &TurnDeps,
    request: &str,
    out: &mpsc::Sender<String>,
    t0: Instant,
    t_asr: Duration,
) -> bool {
    let Some(rpc) = &deps.deacon else {
        return false;
    };
    let Some(said) = rpc.instant(deps.session.as_deref(), request).await else {
        return false;
    };
    // Finished: what they say next is a new request, not the rest of this one.
    deps.last_heard
        .forget(deps.session.as_deref().unwrap_or(""));
    out.send(json!({"reply": said}).to_string()).await.ok();
    let timing = timing::report(t0, t_asr, None, None, None);
    out.send(json!({"timing": timing}).to_string()).await.ok();
    true
}
