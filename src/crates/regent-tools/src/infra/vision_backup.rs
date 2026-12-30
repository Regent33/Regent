//! A second model for reading a picture. The chosen one can be slow or down:
//! two screen reads ran out of a call's six seconds on a busy free host and
//! Regent said it could not see the screen (owner, 2026-12-22). The deacon
//! names the backup in `REGENT_VISION_BACKUP_*`: the model the call itself
//! runs on, and only while automatic fallback is on.

use super::vision_route::route_settings;
use std::future::Future;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

const BACKUP: &str = "REGENT_VISION_BACKUP";
/// On a call: late enough that a healthy read is over, early enough for the
/// backup to answer inside the voice read's budget (`screen/voice.rs`).
const CALL_WAIT: Duration = Duration::from_millis(2000);
/// Elsewhere nobody is waiting in silence.
const CHAT_WAIT: Duration = Duration::from_secs(20);

/// The chosen model was slow last time: ask both at once until it is the
/// faster again. Set as soon as it is late, because a call may cut the read off
/// before either answers, and the next one then waited the two seconds again.
static BEHIND: AtomicBool = AtomicBool::new(false);

/// The backup's endpoint, model and key: `None` when none is set, or it is
/// the route already being asked.
pub(super) fn backup_route(
    main: (&str, &str),
    env: impl Fn(&str) -> Option<String>,
) -> Option<(String, String, String)> {
    env(&format!("{BACKUP}_BASE_URL"))?;
    env(&format!("{BACKUP}_MODEL"))?;
    let (base, model, key) = route_settings(BACKUP, env).ok()?;
    ((base.as_str(), model.as_str()) != main).then_some((base, model, key))
}

pub(super) fn wait(on_a_call: bool) -> Duration {
    if BEHIND.load(Ordering::Relaxed) {
        return Duration::ZERO;
    }
    if on_a_call { CALL_WAIT } else { CHAT_WAIT }
}

/// The first good answer. `backup` starts once `main` fails, or has taken
/// `wait`; both then run, and the loser is dropped.
pub(super) async fn first_answer(
    main: impl Future<Output = Result<String, String>>,
    backup: impl Future<Output = Result<String, String>>,
    wait: Duration,
) -> Result<String, String> {
    let both = |main: String, backup: String| format!("{main}; the backup model: {backup}");
    tokio::pin!(main, backup);
    let mut failed = match tokio::time::timeout(wait, &mut main).await {
        Ok(Ok(answer)) => return Ok(answer),
        Ok(Err(error)) => Some(error),
        Err(_) => {
            BEHIND.store(true, Ordering::Relaxed);
            None
        }
    };
    tracing::info!(
        failed = failed.is_some(),
        "reading the picture on the backup model too"
    );
    if failed.is_none() {
        tokio::select! {
            answer = &mut main => match answer {
                Ok(answer) => {
                    BEHIND.store(false, Ordering::Relaxed);
                    return Ok(answer);
                }
                Err(error) => failed = Some(error),
            },
            answer = &mut backup => return match answer {
                Ok(answer) => Ok(answer),
                Err(error) => main.await.map_err(|main| both(main, error)),
            },
        }
    }
    backup
        .await
        .map_err(|error| both(failed.unwrap_or_default(), error))
}

#[cfg(test)]
#[path = "tests/vision_backup.rs"]
mod tests;
