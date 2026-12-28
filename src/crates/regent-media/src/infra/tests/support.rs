//! Shared by the browser-gated tests: a browser on a one-file page, or `None`
//! (skipped, never failed) when this machine has no browser.

use super::browser::{Browser, discover_browser};
use super::cdp::{Cdp, Event};
use super::network::NetworkGuard;
use serde_json::{Value, json};
use std::time::Duration;
use tokio::sync::broadcast::Receiver;
use tokio::sync::{RwLock, RwLockReadGuard};

/// Process env is shared by every test in this binary. A test that sets
/// `REGENT_CHROMIUM_PATH` or `REGENT_FFMPEG` holds this for writing; a test
/// that starts a browser or ffmpeg (which read them) holds it for reading.
pub(crate) static ENV: RwLock<()> = RwLock::const_new(());

/// For a browser or ffmpeg test: no env change can land while it runs.
pub(crate) async fn env_read() -> RwLockReadGuard<'static, ()> {
    ENV.read().await
}

/// Puts `key` back as it was, so a test's override never outlives it.
/// Call it while holding `ENV` for writing.
pub(crate) fn restore_env(key: &str, before: Option<std::ffi::OsString>) {
    match before {
        Some(v) => unsafe { std::env::set_var(key, v) },
        None => unsafe { std::env::remove_var(key) },
    }
}

pub(crate) struct TestPage {
    pub _env: RwLockReadGuard<'static, ()>,
    pub _browser: Browser,
    pub cdp: Cdp,
    pub guard: NetworkGuard,
    pub _dir: tempfile::TempDir,
    pub events: Receiver<Event>,
}

impl TestPage {
    pub async fn eval(&self, expr: &str) -> Value {
        let v = self
            .cdp
            .call(
                "Runtime.evaluate",
                json!({"expression": expr, "returnByValue": true, "awaitPromise": true}),
            )
            .await
            .expect("evaluate");
        v["result"]["value"].clone()
    }
}

/// Writes `index.html` into a temp folder, opens it with the network lockdown
/// on, and returns once navigation has started (use [`wait_load`]).
pub(crate) async fn open_test_page(html: &str) -> Option<TestPage> {
    let env = env_read().await;
    if discover_browser().is_err() {
        eprintln!("skipped: no Chrome/Edge/Chromium found");
        return None;
    }
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("index.html"), html).unwrap();
    let browser = Browser::launch(640, 360).await.expect("launch");
    let cdp = browser.open_page().await.expect("page");
    let events = cdp.subscribe();
    let guard = NetworkGuard::install(&cdp, dir.path().to_path_buf())
        .await
        .expect("guard");
    for m in ["Page.enable", "Runtime.enable"] {
        cdp.call(m, json!({})).await.unwrap();
    }
    let url = url::Url::from_file_path(dir.path().join("index.html")).unwrap();
    cdp.call("Page.navigate", json!({"url": url.as_str()}))
        .await
        .unwrap();
    Some(TestPage {
        _env: env,
        _browser: browser,
        cdp,
        guard,
        _dir: dir,
        events,
    })
}

pub(crate) async fn wait_load(page: &mut TestPage) {
    let events = &mut page.events;
    let _ = page
        .cdp
        .wait_event(events, "Page.loadEventFired", Duration::from_secs(20))
        .await;
}
