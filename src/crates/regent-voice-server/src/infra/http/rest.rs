//! The speech models hold up to 2.5 GB. When nobody has talked for a while
//! they leave memory, and the first sign of someone who will brings them back:
//! holding the keys opens a session, so they load while the words are spoken.

use super::{AppState, call, live};
use crate::infra::spawn::live_env;
use axum::extract::{Request, State};
use axum::middleware::Next;
use axum::response::Response;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// How often the server looks whether anyone is still there.
const LOOK: Duration = Duration::from_secs(30);
const MINUTES: f64 = 5.0;

/// `REGENT_VOICE_PREWARM=1`: the owner wants the first call without a wait and
/// gives the memory for it. Otherwise the models load when somebody talks.
#[must_use]
pub fn prewarm() -> bool {
    std::env::var("REGENT_VOICE_PREWARM").is_ok_and(|v| v.trim() == "1")
}

pub struct Rest(Mutex<Since>);

struct Since {
    used: Instant,
    resting: bool,
}

impl Default for Rest {
    fn default() -> Self {
        let (used, resting) = (Instant::now(), false);
        Self(Mutex::new(Since { used, resting }))
    }
}

impl Rest {
    /// Somebody is here. True: the models are away and should come back.
    pub fn used(&self, now: Instant) -> bool {
        let mut since = self.0.lock().unwrap();
        since.used = now;
        std::mem::take(&mut since.resting)
    }

    /// Puts the models away before anybody came.
    pub fn now(&self, put_away: impl FnOnce()) {
        let mut since = self.0.lock().unwrap();
        put_away();
        since.resting = true;
    }

    pub(super) fn resting(&self) -> bool {
        self.0.lock().unwrap().resting
    }

    /// Puts the models away once nobody was here for `limit`. Again each time
    /// it looks: a download that ends meanwhile loads one. The lock is held, so
    /// a caller who arrives right now brings them back after, never before.
    fn after(&self, limit: Duration, now: Instant, put_away: impl FnOnce()) {
        let mut since = self.0.lock().unwrap();
        if now.saturating_duration_since(since.used) < limit {
            return;
        }
        put_away();
        if !std::mem::replace(&mut since.resting, true) {
            println!("[rest] nobody talked for a while: the speech models left memory");
        }
    }
}

/// `REGENT_VOICE_REST_MINUTES`; 0 or less is never.
fn limit(saved: Option<String>) -> Option<Duration> {
    let minutes = saved.and_then(|m| m.trim().parse().ok());
    let limit = Duration::try_from_secs_f64(minutes.unwrap_or(MINUTES) * 60.0).ok()?;
    (!limit.is_zero()).then_some(limit)
}

/// Looks for as long as the server runs.
pub fn watch(state: Arc<AppState>) {
    std::thread::spawn(move || {
        loop {
            std::thread::sleep(LOOK);
            let Some(limit) = limit(live_env("REGENT_VOICE_REST_MINUTES")) else {
                continue;
            };
            let engines = state.engines.blocking_read().clone();
            let now = Instant::now();
            state.rest.after(limit, now, || engines.unload());
        }
    });
}

/// Every call and speech request is a use, but not "Hey Regent", which asks at
/// every sound in the room (`wake.rs`), nor `/call/jobs`, which goes on after
/// a call while a job works. An open call sends one every few
/// seconds, silent or not (its camera or its screen, on or off). `/health` is
/// none: the App asks it all day.
pub(super) async fn uses(
    State(state): State<Arc<AppState>>,
    request: Request,
    next: Next,
) -> Response {
    let path = request.uri().path();
    let calls = path.starts_with("/call/") && !matches!(path, "/call/wake" | "/call/jobs");
    let talks =
        (path.starts_with("/v1/audio/") || calls) && call::valid_token(&state, request.headers());
    if talks {
        came(&state).await;
    }
    next.run(request).await
}

/// Somebody talks: the models stay, or come back.
pub(super) async fn came(state: &AppState) {
    if state.rest.used(Instant::now()) {
        let mut engines = state.engines.read().await.clone();
        if live::selected().is_some() {
            engines.tts = None; // a live model speaks for itself
        }
        engines.wake();
    }
}

#[cfg(test)]
#[path = "rest_tests.rs"]
mod tests;
