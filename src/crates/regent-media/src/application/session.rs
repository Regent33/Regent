//! One composition opened in a locked-down headless browser, ready to be
//! seeked to any moment and captured.

use crate::domain::composition::Composition;
use crate::domain::error::MediaError;
use crate::infra::browser::Browser;
use crate::infra::cdp::{Cdp, Event};
use crate::infra::frames::{self, CLOCK_JS};
use crate::infra::network::NetworkGuard;
use serde_json::{Value, json};
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::sync::{Notify, broadcast};
use tokio::task::JoinHandle;

const LOAD_TIMEOUT: Duration = Duration::from_secs(30);
const MAX_ERRORS: usize = 50;

pub struct PageSession {
    // The page and its helpers go before the browser, which is killed last.
    page: Cdp,
    guard: NetworkGuard,
    errors: Arc<Mutex<Vec<String>>>,
    watcher: JoinHandle<()>,
    width: u32,
    height: u32,
    _browser: Browser,
}

impl Drop for PageSession {
    fn drop(&mut self) {
        self.watcher.abort();
    }
}

impl PageSession {
    pub async fn open(dir: &Path, comp: &Composition) -> Result<PageSession, MediaError> {
        let index = dir.join("index.html");
        if !index.is_file() {
            return Err(MediaError::Invalid(format!(
                "{} has no index.html",
                dir.display()
            )));
        }
        let browser = Browser::launch(comp.width, comp.height).await?;
        let page = browser.open_page().await?;
        let guard = NetworkGuard::install(&page, dir.to_path_buf()).await?;

        let errors: Arc<Mutex<Vec<String>>> = Arc::default();
        let loaded = Arc::new(Notify::new());
        let watcher = watch(page.subscribe(), errors.clone(), loaded.clone());
        for method in ["Page.enable", "Runtime.enable"] {
            page.call(method, json!({})).await?;
        }
        page.call(
            "Emulation.setDeviceMetricsOverride",
            json!({"width": comp.width, "height": comp.height,
                   "deviceScaleFactor": 1, "mobile": false}),
        )
        .await?;
        // Local-time Date fields read the same on every machine (critic M2).
        page.call(
            "Emulation.setTimezoneOverride",
            json!({"timezoneId": "UTC"}),
        )
        .await?;
        if comp.transparent {
            page.call(
                "Emulation.setDefaultBackgroundColorOverride",
                json!({"color": {"r": 0, "g": 0, "b": 0, "a": 0}}),
            )
            .await?;
        }
        // The seed goes first, so the clock's Math.random starts from it.
        let source = format!("window.__regentSeed = {};\n{CLOCK_JS}", comp.seed);
        page.call(
            "Page.addScriptToEvaluateOnNewDocument",
            json!({"source": source}),
        )
        .await?;

        let session = PageSession {
            page,
            guard,
            errors,
            watcher,
            width: comp.width,
            height: comp.height,
            _browser: browser,
        };
        session.load(&index, &loaded).await?;
        Ok(session)
    }

    async fn load(&self, index: &Path, loaded: &Notify) -> Result<(), MediaError> {
        let url = url::Url::from_file_path(index)
            .map_err(|()| MediaError::Invalid(format!("{} is not a file path", index.display())))?;
        let nav = self
            .page
            .call("Page.navigate", json!({"url": url.as_str()}))
            .await?;
        if let Some(why) = nav["errorText"].as_str() {
            return Err(MediaError::Page(format!(
                "index.html would not open: {why}"
            )));
        }
        let ready = async {
            loaded.notified().await;
            frames::eval(
                &self.page,
                "Promise.all([document.fonts.ready, ...[...document.images].map(i => i.decode().catch(() => {}))]).then(() => __regentVideoProblems())",
            )
            .await
        };
        let videos = match tokio::time::timeout(LOAD_TIMEOUT, ready).await {
            Err(_) => return Err(load_timeout(&self.page_errors(), self.describe_problems())),
            Ok(r) => r?,
        };
        if let Some(first) = self.page_errors().first() {
            return Err(MediaError::Page(format!("the page threw: {first}")));
        }
        let videos: Vec<&str> = videos
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .collect();
        if videos.is_empty() {
            return Ok(());
        }
        Err(MediaError::Page(format!(
            "{}{}",
            videos.join("; "),
            self.describe_problems()
        )))
    }

    fn describe_problems(&self) -> String {
        let (errors, blocked) = (self.page_errors(), self.blocked());
        let mut out = String::new();
        if !errors.is_empty() {
            out += &format!("; page errors: {}", errors.join(" | "));
        }
        if !blocked.is_empty() {
            out += &format!("; blocked requests: {}", blocked.join(", "));
        }
        out
    }

    /// Moves the page to virtual time `ms` and waits until it has painted.
    pub async fn seek(&self, ms: f64) -> Result<(), MediaError> {
        frames::seek(&self.page, ms).await
    }

    pub async fn capture_png(&self) -> Result<Vec<u8>, MediaError> {
        frames::capture_png(&self.page, self.width, self.height).await
    }

    /// The whole frame shrunk to at most `width` px wide, cheap even at 4K.
    pub async fn capture_small(&self, width: u32) -> Result<Vec<u8>, MediaError> {
        let scale = (f64::from(width) / f64::from(self.width)).min(1.0);
        frames::capture_scaled(&self.page, self.width, self.height, scale).await
    }

    /// Evaluates a JS expression in the page (used by tests and diagnostics).
    pub async fn eval(&self, expr: &str) -> Result<Value, MediaError> {
        frames::eval(&self.page, expr).await
    }

    /// Sends one DevTools command to the page (printing to PDF, clipped
    /// screenshots). The page stays under the network lockdown.
    pub async fn call(&self, method: &str, params: Value) -> Result<Value, MediaError> {
        self.page.call(method, params).await
    }

    /// A screenshot with these parameters (a page's part, beyond the window).
    pub async fn screenshot(&self, params: Value) -> Result<Value, MediaError> {
        self.page.screenshot(params).await
    }

    /// URLs the lockdown refused, first-seen order.
    #[must_use]
    pub fn blocked(&self) -> Vec<String> {
        self.guard.blocked()
    }

    /// Uncaught exceptions the page raised, first-seen order.
    #[must_use]
    pub fn page_errors(&self) -> Vec<String> {
        self.errors.lock().unwrap().clone()
    }
}

/// Collects exceptions and signals the load event, in the order they arrive,
/// so an exception thrown by a script is always recorded before "loaded".
fn watch(
    mut events: broadcast::Receiver<Event>,
    errors: Arc<Mutex<Vec<String>>>,
    loaded: Arc<Notify>,
) -> JoinHandle<()> {
    tokio::spawn(async move {
        loop {
            let e = match events.recv().await {
                Ok(e) => e,
                // Missed events are gone; the next load or exception still counts.
                Err(broadcast::error::RecvError::Lagged(_)) => continue,
                Err(broadcast::error::RecvError::Closed) => return,
            };
            match e.method.as_str() {
                "Runtime.exceptionThrown" => {
                    let text = frames::exception_text(&e.params["exceptionDetails"]);
                    let mut list = errors.lock().unwrap();
                    if list.len() < MAX_ERRORS && !list.contains(&text) {
                        list.push(text);
                    }
                }
                "Page.loadEventFired" => loaded.notify_one(),
                _ => {}
            }
        }
    })
}

/// A load that ran out of time. It is the page's fault only when the page
/// threw; a bare timeout is a slow or busy machine, which never takes a write
/// back nor sends the model to fix a page that is fine (critic M6).
fn load_timeout(errors: &[String], problems: String) -> MediaError {
    let why = format!(
        "the page did not finish loading in {}s{problems}",
        LOAD_TIMEOUT.as_secs()
    );
    if errors.is_empty() {
        MediaError::Browser(format!("{why}; the machine may be busy, so try again"))
    } else {
        MediaError::Page(why)
    }
}

#[cfg(test)]
#[path = "tests/clock_more.rs"]
mod clock_tests;
#[cfg(test)]
#[path = "tests/clock_show.rs"]
mod show_tests;
#[cfg(test)]
#[path = "tests/session.rs"]
mod tests;
