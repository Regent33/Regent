//! Launch the installed Edge/Chrome/Chromium headless and hand back its DevTools
//! address. The profile is a throwaway temp folder and the process is killed
//! when the `Browser` is dropped.

use super::cdp::Cdp;
use super::network::ALLOWED_HOSTS;
use crate::domain::error::MediaError;
use serde_json::json;
use std::path::PathBuf;
use std::process::Stdio;
use std::time::{Duration, Instant};
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::{Child, Command};

const LAUNCH_TIMEOUT: Duration = Duration::from_secs(20);
const EXIT_WAIT: Duration = Duration::from_secs(5);

/// The installed browser: `REGENT_CHROMIUM_PATH`, else the first of the usual
/// install locations that exists (same list as the CLI's `browser.ts`).
pub fn discover_browser() -> Result<PathBuf, MediaError> {
    if let Ok(path) = std::env::var("REGENT_CHROMIUM_PATH")
        && !path.is_empty()
    {
        let p = PathBuf::from(&path);
        return if p.exists() {
            Ok(p)
        } else {
            Err(MediaError::Browser(format!(
                "REGENT_CHROMIUM_PATH does not exist: {path}"
            )))
        };
    }
    candidates()
        .into_iter()
        .find(|c| c.exists())
        .ok_or_else(|| {
            MediaError::Browser(
                "no Chrome/Edge/Chromium found - install one or set REGENT_CHROMIUM_PATH to a browser executable"
                    .into(),
            )
        })
}

fn candidates() -> Vec<PathBuf> {
    if cfg!(target_os = "windows") {
        let var = |k: &str, d: &str| std::env::var(k).unwrap_or_else(|_| d.to_owned());
        let pf = var("PROGRAMFILES", r"C:\Program Files");
        let x86 = var("PROGRAMFILES(X86)", r"C:\Program Files (x86)");
        let mut v = vec![
            format!(r"{pf}\Google\Chrome\Application\chrome.exe"),
            format!(r"{x86}\Google\Chrome\Application\chrome.exe"),
        ];
        if let Ok(local) = std::env::var("LOCALAPPDATA") {
            v.push(format!(r"{local}\Google\Chrome\Application\chrome.exe"));
        }
        v.push(format!(r"{x86}\Microsoft\Edge\Application\msedge.exe"));
        v.push(format!(r"{pf}\Microsoft\Edge\Application\msedge.exe"));
        v.into_iter().map(PathBuf::from).collect()
    } else if cfg!(target_os = "macos") {
        [
            "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
            "/Applications/Microsoft Edge.app/Contents/MacOS/Microsoft Edge",
            "/Applications/Chromium.app/Contents/MacOS/Chromium",
        ]
        .map(PathBuf::from)
        .to_vec()
    } else {
        [
            "/usr/bin/google-chrome",
            "/usr/bin/google-chrome-stable",
            "/usr/bin/chromium",
            "/usr/bin/chromium-browser",
            "/snap/bin/chromium",
        ]
        .map(PathBuf::from)
        .to_vec()
    }
}

pub struct Browser {
    /// Taken by `Drop`, which hands it to the thread that waits for the exit.
    child: Option<Child>,
    /// Removed by `Drop`, once the browser has exited.
    profile: PathBuf,
    ws_url: String,
}

impl Drop for Browser {
    /// Kill now; wait for the exit, then remove the profile, on a thread of
    /// its own, so an async worker is never blocked (lead review m1). Chrome's
    /// helper processes let go of its files a moment after the browser dies,
    /// so the removal retries; a bare `TempDir` drop failed and leaked ~10 MB
    /// a run. ponytail: if Regent itself exits before this thread is done (a
    /// one-shot CLI run), the temp profile stays for the OS temp cleanup.
    fn drop(&mut self) {
        let Some(mut child) = self.child.take() else {
            return;
        };
        let _ = child.start_kill();
        let profile = std::mem::take(&mut self.profile);
        std::thread::spawn(move || {
            let until = Instant::now() + EXIT_WAIT;
            while matches!(child.try_wait(), Ok(None)) && Instant::now() < until {
                std::thread::sleep(Duration::from_millis(20));
            }
            super::process::remove_soon(&profile);
        });
    }
}

const LEAST_WINDOW: u32 = 500;

impl Browser {
    pub async fn launch(width: u32, height: u32) -> Result<Browser, MediaError> {
        let exe = discover_browser()?;
        let profile = tempfile::Builder::new()
            .prefix("regent-browser-")
            .tempdir()?
            .keep();
        // A dead SOCKS proxy catches what request interception cannot see:
        // WebSockets and IP literals. `<-loopback>` removes Chrome's built-in
        // exemption, so a page cannot reach services on this machine either.
        let bypass = format!("{};<-loopback>", ALLOWED_HOSTS.join(";"));
        let mut cmd = Command::new(&exe);
        cmd.args([
            "--headless=new",
            // Create owns the virtual clock. Do not pace offline frames at
            // the desktop display refresh rate.
            "--disable-frame-rate-limit",
            "--disable-gpu-vsync",
            "--remote-debugging-port=0",
            "--hide-scrollbars",
            "--mute-audio",
            "--no-first-run",
            "--no-default-browser-check",
            // Linux: with a locked keyring Chrome opens a password window and
            // the page waits for it. This profile is thrown away anyway.
            "--password-store=basic",
            "--disable-extensions",
            "--disable-background-networking",
            "--force-device-scale-factor=1",
            "--force-webrtc-ip-handling-policy=disable_non_proxied_udp",
            "--proxy-server=socks5://127.0.0.1:9",
        ])
        .arg(format!("--proxy-bypass-list={bypass}"))
        // The page's own size is set apart from this. On a Mac a window as small
        // as a tiny page has no room for the page, which then never draws.
        .arg(format!(
            "--window-size={},{}",
            width.max(LEAST_WINDOW),
            height.max(LEAST_WINDOW)
        ))
        .arg(format!("--user-data-dir={}", profile.display()))
        .arg("about:blank")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
        super::process::prepare(&mut cmd);
        let mut child = match cmd.spawn() {
            Ok(c) => c,
            Err(e) => {
                super::process::remove_soon(&profile);
                return Err(MediaError::Browser(format!(
                    "cannot start {}: {e}",
                    exe.display()
                )));
            }
        };
        let stderr = child.stderr.take().expect("stderr is piped");
        // Owned from here, so a start-up that fails still cleans up.
        let mut browser = Browser {
            child: Some(child),
            profile,
            ws_url: String::new(),
        };
        browser.ws_url = tokio::time::timeout(LAUNCH_TIMEOUT, read_ws_url(stderr))
            .await
            .map_err(|_| {
                MediaError::Browser(format!("no DevTools address in {LAUNCH_TIMEOUT:?}"))
            })??;
        Ok(browser)
    }

    #[must_use]
    pub fn ws_url(&self) -> &str {
        &self.ws_url
    }

    #[must_use]
    pub fn pid(&self) -> Option<u32> {
        self.child.as_ref().and_then(Child::id)
    }

    /// A new blank tab, attached: the returned `Cdp` talks to that tab only.
    pub async fn open_page(&self) -> Result<Cdp, MediaError> {
        let browser = Cdp::connect(&self.ws_url).await?;
        let target = browser
            .call("Target.createTarget", json!({"url": "about:blank"}))
            .await?;
        let attached = browser
            .call(
                "Target.attachToTarget",
                json!({"targetId": target["targetId"], "flatten": true}),
            )
            .await?;
        let session = attached["sessionId"]
            .as_str()
            .ok_or_else(|| MediaError::Cdp("attachToTarget gave no sessionId".into()))?;
        Ok(browser.with_session(session.to_owned()))
    }
}

/// Reads stderr until `DevTools listening on ws://...`, then keeps draining it
/// in the background so a chatty browser never blocks on a full pipe.
async fn read_ws_url(stderr: tokio::process::ChildStderr) -> Result<String, MediaError> {
    let mut lines = BufReader::new(stderr).lines();
    let mut seen = String::new();
    while let Some(line) = lines.next_line().await? {
        if let Some(at) = line.find("ws://") {
            let url = line[at..].trim().to_owned();
            tokio::spawn(async move { while let Ok(Some(_)) = lines.next_line().await {} });
            return Ok(url);
        }
        if seen.len() < 500 {
            seen.push_str(&line);
        }
    }
    Err(MediaError::Browser(format!(
        "the browser exited at start-up: {seen}"
    )))
}

#[cfg(test)]
#[path = "tests/browser.rs"]
mod tests;
