//! One window of the browser a page is tried in, and the picture of all looks.

use crate::domain::error::MediaError;
use crate::infra::browser::Browser;
use crate::infra::cdp::Cdp;
use crate::infra::frames::{self, exception_text};
use crate::infra::network::NetworkGuard;
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as B64;
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::sync::broadcast::error::RecvError;
use tokio::task::JoinHandle;

const HELP_JS: &str = include_str!("../../infra/try_page.js");
const LOADED: Duration = Duration::from_secs(30);
const MOST_ERRORS: usize = 30;

pub(super) struct Window {
    pub page: Cdp,
    guard: NetworkGuard,
    errors: Arc<Mutex<Vec<String>>>,
    watcher: JoinHandle<()>,
    told: Mutex<usize>,
}

impl Drop for Window {
    fn drop(&mut self) {
        self.watcher.abort();
    }
}

impl Window {
    pub async fn open(
        browser: &Browser,
        url: &str,
        may: impl Fn(&str) -> bool + Send + 'static,
    ) -> Result<Window, MediaError> {
        let page = browser.open_page().await?;
        let guard = NetworkGuard::install_with(&page, may).await?;
        let errors: Arc<Mutex<Vec<String>>> = Arc::default();
        let watcher = watch(&page, errors.clone());
        for method in ["Runtime.enable", "Log.enable"] {
            page.call(method, json!({})).await?;
        }
        let help = json!({ "source": HELP_JS });
        page.call("Page.addScriptToEvaluateOnNewDocument", help)
            .await?;
        let window = Window {
            page,
            guard,
            errors,
            watcher,
            told: Mutex::new(0),
        };
        window.load("Page.navigate", json!({ "url": url })).await?;
        Ok(window)
    }

    pub async fn reload(&self) -> Result<(), MediaError> {
        self.load("Page.reload", json!({})).await
    }

    async fn load(&self, method: &str, params: Value) -> Result<(), MediaError> {
        let mut events = self.page.subscribe();
        let went = self.page.call(method, params).await?;
        if let Some(why) = went["errorText"].as_str() {
            return Err(MediaError::Page(format!("the page would not open: {why}")));
        }
        self.page
            .wait_event(&mut events, "Page.loadEventFired", LOADED)
            .await?;
        // What it fetches for itself comes after that.
        tokio::time::sleep(Duration::from_millis(300)).await;
        self.eval("__regentTry.drawn()").await.map(drop)
    }

    /// Its size, and the light or dark that the person has chosen.
    pub async fn dress(&self, (width, height): (u32, u32), dark: bool) -> Result<(), MediaError> {
        let size = json!({
            "width": width, "height": height, "deviceScaleFactor": 1, "mobile": width < 600,
        });
        self.page
            .call("Emulation.setDeviceMetricsOverride", size)
            .await?;
        let scheme = if dark { "dark" } else { "light" };
        let media = json!({ "features": [{ "name": "prefers-color-scheme", "value": scheme }] });
        self.page
            .call("Emulation.setEmulatedMedia", media)
            .await
            .map(drop)
    }

    pub async fn eval(&self, code: &str) -> Result<Value, MediaError> {
        frames::eval(&self.page, code).await
    }

    /// With the mouse, where a person would: what lies on top gets it.
    pub async fn click(&self, what: &str) -> Result<Value, MediaError> {
        let at = self
            .eval(&format!("__regentTry.place({})", json!(what)))
            .await?;
        if let Some(there) = at["missing"].as_array() {
            return Err(MediaError::Invalid(format!(
                "nothing visible is called that. There is: {there:?}"
            )));
        }
        for kind in ["mouseMoved", "mousePressed", "mouseReleased"] {
            let button = if kind == "mouseMoved" { "none" } else { "left" };
            let event = json!({
                "type": kind, "x": at["x"], "y": at["y"], "button": button, "clickCount": 1,
            });
            self.page.call("Input.dispatchMouseEvent", event).await?;
        }
        self.eval("__regentTry.drawn()").await?;
        Ok(match at["covered"].as_str() {
            Some(other) => json!(format!("`{other}` lies over it and got the click")),
            None => Value::Null,
        })
    }

    pub async fn keys(&self, keys: impl IntoIterator<Item = Value>) -> Result<(), MediaError> {
        for key in keys {
            self.page.call("Input.dispatchKeyEvent", key).await?;
        }
        Ok(())
    }

    /// What went wrong since the last time this was asked.
    pub async fn complaints(&self) -> Vec<String> {
        let said = tokio::time::timeout(Duration::from_secs(5), self.eval("__regentTry.said()"));
        let said = said.await.ok().and_then(Result::ok).unwrap_or_default();
        let said = said
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str);
        let mut all: Vec<String> = said.map(str::to_owned).collect();
        all.append(&mut self.errors.lock().unwrap());
        let blocked = self.guard.blocked();
        let mut told = self.told.lock().unwrap();
        all.extend(
            blocked[*told..]
                .iter()
                .map(|url| format!("not loaded, it lies elsewhere: {url}")),
        );
        *told = blocked.len();
        all
    }
}

/// Collects what the browser says is wrong: uncaught errors, files that are
/// missing, answers that are none.
fn watch(page: &Cdp, errors: Arc<Mutex<Vec<String>>>) -> JoinHandle<()> {
    let (mut events, mine, page) = (page.subscribe(), page.session(), page.clone());
    tokio::spawn(async move {
        loop {
            let event = match events.recv().await {
                Ok(event) if event.session == mine => event,
                Ok(_) | Err(RecvError::Lagged(_)) => continue,
                Err(RecvError::Closed) => return,
            };
            // Left open, it would hold the page for ever.
            if event.method == "Page.javascriptDialogOpening" {
                let (page, yes) = (page.clone(), json!({ "accept": true }));
                tokio::spawn(async move { page.call("Page.handleJavaScriptDialog", yes).await });
            }
            let entry = &event.params["entry"];
            let said = match event.method.as_str() {
                "Runtime.exceptionThrown" => exception_text(&event.params["exceptionDetails"]),
                "Log.entryAdded" if entry["level"] == "error" => {
                    let (text, url) = (entry["text"].as_str(), entry["url"].as_str());
                    format!("{} {}", text.unwrap_or_default(), url.unwrap_or_default())
                }
                "Page.javascriptDialogOpening" => {
                    let asked = event.params["message"].as_str().unwrap_or_default();
                    format!("a box of the browser's own opened, and was answered with yes: {asked}")
                }
                _ => continue,
            };
            let mut errors = errors.lock().unwrap();
            if errors.len() < MOST_ERRORS && !said.contains("ERR_BLOCKED_BY_CLIENT") {
                errors.push(said.chars().take(400).collect());
            }
        }
    })
}

/// Every look under its name, on one picture the model can be given.
pub(super) async fn sheet(
    browser: &Browser,
    looks: &[(String, Vec<u8>)],
) -> Result<Vec<u8>, MediaError> {
    let across = match looks.len() {
        0 => return Ok(Vec::new()),
        1 => 1,
        2..=4 => 2,
        _ => 3,
    };
    let escaped = |text: &str| text.replace('&', "&amp;").replace('<', "&lt;");
    let figures: String = (looks.iter().enumerate())
        .map(|(n, (name, png))| {
            format!(
                "<figure><figcaption>{}. {}</figcaption><img src=\"data:image/png;base64,{}\"></figure>",
                n + 1, escaped(name), B64.encode(png)
            )
        })
        .collect();
    let html = format!(
        "<style>body{{margin:0;padding:12px;display:grid;grid-template-columns:repeat({across},1fr);\
         gap:12px;align-items:start;background:#777;font:600 18px sans-serif;color:#fff}}figure{{margin:0}}\
         img{{max-width:100%;max-height:1000px;display:block}}</style>{figures}"
    );
    let page = browser.open_page().await?;
    let size = json!({ "width": 1600, "height": 900, "deviceScaleFactor": 1, "mobile": false });
    page.call("Emulation.setDeviceMetricsOverride", size)
        .await?;
    let frame = page.call("Page.getFrameTree", json!({})).await?;
    let frame = &frame["frameTree"]["frame"]["id"];
    page.call(
        "Page.setDocumentContent",
        json!({ "frameId": frame, "html": html }),
    )
    .await?;
    let ready = "Promise.all([...document.images].map((i) => i.decode())).then(() => document.documentElement.scrollHeight)";
    let height = frames::eval(&page, ready).await?;
    let shot = json!({
        "format": "jpeg", "quality": 80, "captureBeyondViewport": true,
        "clip": { "x": 0, "y": 0, "width": 1600, "height": height, "scale": 1 },
    });
    let shot = page.screenshot(shot).await?;
    (B64.decode(shot["data"].as_str().unwrap_or_default()))
        .map_err(|e| MediaError::Cdp(format!("screenshot was not base64: {e}")))
}
