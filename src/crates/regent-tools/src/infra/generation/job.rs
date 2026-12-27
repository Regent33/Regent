//! Waiting for something a provider makes in its own time.

use super::http::{Api, Found, Refused};
use super::settings::Provider;
use super::{comfyui, higgsfield, openrouter, route::fits_a_url};
use serde_json::Value;
use std::path::Path;
use std::time::{Duration, Instant};

pub(super) enum State {
    Working,
    Done(Found),
    Failed(String),
}

/// How often to look, and when to stop looking.
#[derive(Clone, Copy)]
pub(super) struct Timing {
    pub(super) first: Duration,
    pub(super) longest: Duration,
    pub(super) limit: Duration,
}

impl Default for Timing {
    fn default() -> Self {
        Self {
            first: Duration::from_secs(2),
            longest: Duration::from_secs(15),
            limit: Duration::from_secs(600),
        }
    }
}

/// How a job ended without a file.
pub(super) enum Ended {
    Failed(String),
    /// Still going, or out of reach: the file may yet turn up.
    Unfinished(String),
}

/// A job's name, safe to put in an address.
pub(super) fn id_in(value: &Value) -> Result<String, String> {
    value
        .as_str()
        .filter(|id| fits_a_url(id, "_-"))
        .map(str::to_owned)
        .ok_or_else(|| "the provider didn't say which job it started".to_owned())
}

async fn check(api: &Api, id: &str) -> Result<State, Refused> {
    match api.provider {
        Provider::Higgsfield => higgsfield::check(api, id).await,
        Provider::ComfyUi => comfyui::check(api, id).await,
        _ => openrouter::check(api, id).await,
    }
}

/// Waits until the job is done.
pub(super) async fn wait(api: &Api, id: &str, timing: Timing) -> Result<Found, Ended> {
    let started = Instant::now();
    let mut pause = timing.first;
    loop {
        tokio::time::sleep(pause).await;
        let why = match check(api, id).await {
            Ok(State::Done(found)) => return Ok(found),
            Ok(State::Failed(why)) => return Err(Ended::Failed(why)),
            Ok(State::Working) => "it is still being made".to_owned(),
            Err(refused) if refused.passing() => refused.text,
            Err(refused) => return Err(Ended::Unfinished(refused.text)),
        };
        if started.elapsed() >= timing.limit {
            return Err(Ended::Unfinished(why));
        }
        pause = (pause * 3 / 2).min(timing.longest);
    }
}

/// Waits for a picture or a sound, and calls it off when Stop is pressed.
pub(super) async fn finished(api: &Api, id: &str, timing: Timing) -> Result<Found, String> {
    let from = api.provider.label();
    tracing::info!(provider = api.provider.id(), job = %id, "generation started");
    let stopped = CallOff::if_stopped(api, id);
    let found = wait(api, id, timing).await;
    stopped.no_more();
    found.map_err(|ended| match ended {
        Ended::Failed(why) => format!("{from} couldn't make it: {why}"),
        Ended::Unfinished(why) if api.provider.is_offline() => format!(
            "It isn't ready yet ({why}). {from} may still be working on it. Tell the user before \
             trying again."
        ),
        Ended::Unfinished(why) => format!(
            "It didn't arrive in time ({why}). {from} may still charge for it; its request is \
             {id}. Tell the user before trying again."
        ),
    })
}

/// The finished file, asked for up to three times: it is already paid for.
pub(super) async fn fetch(
    api: &Api,
    found: &Found,
    dest: &Path,
    cap: u64,
    timing: Timing,
) -> Result<(), String> {
    let mut tries = 1;
    loop {
        match api.fetch(found, dest, cap).await {
            Err(_) if tries < 3 => tries += 1,
            done => return done,
        }
        tokio::time::sleep(timing.first).await;
    }
}

/// Held while waiting. Stop drops the call and this with it, which calls the
/// job off. ComfyUI can at any time, Higgsfield only while the job is still in
/// its queue.
pub(super) struct CallOff<'a> {
    api: &'a Api,
    id: &'a str,
    waiting: bool,
}

impl<'a> CallOff<'a> {
    pub(super) fn if_stopped(api: &'a Api, id: &'a str) -> Self {
        let waiting = true;
        Self { api, id, waiting }
    }

    pub(super) fn no_more(mut self) {
        self.waiting = false;
    }
}

impl Drop for CallOff<'_> {
    fn drop(&mut self) {
        let comfy = self.api.provider == Provider::ComfyUi;
        if !self.waiting || !(comfy || self.api.provider == Provider::Higgsfield) {
            return;
        }
        if let Ok(runtime) = tokio::runtime::Handle::try_current() {
            let (api, id) = (self.api.clone(), self.id.to_owned());
            runtime.spawn(async move {
                if comfy {
                    comfyui::cancel(&api, &id).await;
                } else {
                    higgsfield::cancel(&api, &id).await;
                }
            });
        }
    }
}
