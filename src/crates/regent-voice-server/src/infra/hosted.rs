//! The connection to a hosted voice or listener: opened while they still talk
//! (`warm`), and kept between sentences and turns. A new one costs three or
//! four trips to the provider before the first word can even be asked for.

use super::key_ring::Failure;
use regent_speech::call_voices::home;
use reqwest::blocking::{Client, RequestBuilder};
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, Instant};

/// An idle connection is trusted this long; the client drops it after 90 s.
const FRESH: Duration = Duration::from_secs(60);
const OPENING: Duration = Duration::from_secs(5);

/// Follows no redirect: a key only ever goes to its own provider.
static CLIENT: LazyLock<Result<Client, String>> = LazyLock::new(|| {
    let client = Client::builder().redirect(reqwest::redirect::Policy::none());
    client.build().map_err(|e| e.to_string())
});

/// Which providers have a connection waiting, and since when.
static IDLE: LazyLock<Mutex<HashMap<String, Instant>>> = LazyLock::new(Mutex::default);

fn client() -> Result<&'static Client, Failure> {
    CLIENT.as_ref().map_err(|e| Failure::other(e.clone()))
}

fn idle<T>(with: impl FnOnce(&mut HashMap<String, Instant>) -> T) -> T {
    with(&mut IDLE.lock().unwrap_or_else(|e| e.into_inner()))
}

/// A POST on `provider`'s connection, which is busy until [`finished`].
pub fn post(provider: &str, url: &str) -> Result<RequestBuilder, Failure> {
    if let Some(home) = home(provider) {
        idle(|idle| idle.remove(&address(home)));
    }
    Ok(client()?.post(address(url)))
}

/// The reply was read to its end: its connection can be used again. One left
/// in the middle is closed instead.
pub fn finished(provider: &str) {
    if let Some(home) = home(provider) {
        idle(|idle| idle.insert(address(home), Instant::now()));
    }
}

/// Opens a connection to `provider`, unless one is waiting. Nothing is asked
/// of it and no key goes along. Blocks: call it off the request path.
pub fn warm(provider: &str) {
    let Some(home) = home(provider).map(address) else {
        return;
    };
    let waiting = |idle: &mut HashMap<String, Instant>| {
        let waiting = idle.get(&home).is_some_and(|at| at.elapsed() < FRESH);
        idle.insert(home.clone(), Instant::now());
        waiting
    };
    if idle(waiting) {
        return;
    }
    let opened = client().map(|client| client.head(&home).timeout(OPENING).send());
    if !matches!(opened, Ok(Ok(_))) {
        idle(|idle| idle.remove(&home));
    }
}

#[cfg(not(test))]
fn address(url: &str) -> String {
    url.to_owned()
}

/// Tests talk to a stand-in on this computer: `https://host/path` there. One
/// that starts none finds nobody, and never a provider.
#[cfg(test)]
fn address(url: &str) -> String {
    let path = url.splitn(4, '/').nth(3).unwrap_or_default();
    let here = stand_in::HERE.with_borrow(Clone::clone);
    format!("{}/{path}", here.as_deref().unwrap_or("http://127.0.0.1:1"))
}

#[cfg(test)]
#[path = "tests/stand_in.rs"]
pub mod stand_in;

#[cfg(test)]
#[path = "tests/hosted.rs"]
mod tests;

#[cfg(test)]
#[path = "tests/hosted_speed.rs"]
mod hosted_speed;
