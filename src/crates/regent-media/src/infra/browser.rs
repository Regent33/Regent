//! Launch the installed Edge/Chrome/Chromium headless and talk to it over a
//! pipe of its own (`pipe`). The profile is a throwaway temp folder and the
//! process is killed when the `Browser` is dropped.

use super::cdp::Cdp;
pub use super::find_browser::discover_browser;
use super::find_browser::{browsers, starts};
use super::network::lock_flags;
use super::pipe;
use crate::domain::error::MediaError;
use serde_json::json;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::{Duration, Instant};
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Child;

const LAUNCH_TIMEOUT: Duration = Duration::from_secs(20);
const EXIT_WAIT: Duration = Duration::from_secs(5);

pub struct Browser {
    /// Taken by `Drop`, which hands it to the thread that waits for the exit.
    child: Option<Child>,
    /// Removed by `Drop`, once the browser has exited.
    profile: PathBuf,
    /// The browser itself; `open_page` hands out one tab of it.
    cdp: Cdp,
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
        Self::start(width, height, &lock_flags(None)).await
    }

    /// [`Browser::launch`] for a page that a server on `port` of this computer
    /// gives out: nothing else here can be reached.
    pub async fn launch_beside(port: u16, size: (u32, u32)) -> Result<Browser, MediaError> {
        Self::start(size.0, size.1, &lock_flags(Some(port))).await
    }

    async fn start(width: u32, height: u32, network: &[String]) -> Result<Browser, MediaError> {
        let mut last = None;
        for exe in browsers()? {
            match Self::start_one(&exe, width, height, network).await {
                Ok(browser) => {
                    starts(exe);
                    return Ok(browser);
                }
                // One can be too old, as the Edge of a fresh Windows is, with a
                // good one beside it (owner's computer, 2027-01-02).
                Err(why) => last = Some(why),
            }
        }
        Err(last.expect("at least one was found"))
    }

    async fn start_one(
        exe: &Path,
        width: u32,
        height: u32,
        network: &[String],
    ) -> Result<Browser, MediaError> {
        let profile = tempfile::Builder::new()
            .prefix("regent-browser-")
            .tempdir()?
            .keep();
        let spawned = pipe::spawn(exe, |cmd| {
            cmd.args([
                "--headless=new",
                // Create owns the virtual clock. Do not pace offline frames at
                // the desktop display refresh rate.
                "--disable-frame-rate-limit",
                "--disable-gpu-vsync",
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
            ])
            .args(network)
            // The page's own size is set apart from this. On a Mac a window as small
            // as a tiny page has no room for the page, which then never draws.
            .arg(format!(
                "--window-size={},{}",
                width.max(LEAST_WINDOW),
                height.max(LEAST_WINDOW)
            ))
            .arg(format!("--user-data-dir={}", profile.display()))
            .arg("about:blank")
            .stderr(Stdio::piped())
            .kill_on_drop(true);
        });
        let (mut child, from, to) = match spawned {
            Ok(started) => started,
            Err(e) => {
                super::process::remove_soon(&profile);
                return Err(MediaError::Browser(format!(
                    "cannot start {}: {e}",
                    exe.display()
                )));
            }
        };
        let stderr = child.stderr.take().expect("stderr is piped");
        let said = tokio::spawn(first_words(stderr));
        // Owned from here, so a start-up that fails still cleans up.
        let browser = Browser {
            child: Some(child),
            profile,
            cdp: Cdp::over(from, to),
        };
        let up = browser.cdp.call("Browser.getVersion", json!({}));
        match tokio::time::timeout(LAUNCH_TIMEOUT, up).await {
            Ok(Ok(_)) => Ok(browser),
            Ok(Err(_)) => {
                let said = tokio::time::timeout(Duration::from_secs(1), said).await;
                let said = said.ok().and_then(Result::ok).unwrap_or_default();
                Err(MediaError::Browser(format!(
                    "{} exited at start-up: {said}",
                    exe.display()
                )))
            }
            Err(_) => Err(MediaError::Browser(format!(
                "the browser did not answer in {LAUNCH_TIMEOUT:?}"
            ))),
        }
    }

    #[must_use]
    pub fn pid(&self) -> Option<u32> {
        self.child.as_ref().and_then(Child::id)
    }

    /// A new blank tab, attached: the returned `Cdp` talks to that tab only.
    pub async fn open_page(&self) -> Result<Cdp, MediaError> {
        let target = self
            .cdp
            .call("Target.createTarget", json!({"url": "about:blank"}))
            .await?;
        let attached = self
            .cdp
            .call(
                "Target.attachToTarget",
                json!({"targetId": target["targetId"], "flatten": true}),
            )
            .await?;
        let session = attached["sessionId"]
            .as_str()
            .ok_or_else(|| MediaError::Cdp("attachToTarget gave no sessionId".into()))?;
        Ok(self.cdp.with_session(session.to_owned()))
    }
}

/// Reads what the browser complains about until it ends, so that it never waits
/// on a full pipe, and keeps the first of it for a start that fails.
async fn first_words(stderr: tokio::process::ChildStderr) -> String {
    let mut lines = BufReader::new(stderr).lines();
    let mut seen = String::new();
    while let Ok(Some(line)) = lines.next_line().await {
        if seen.len() < 500 {
            seen.push_str(&line);
        }
    }
    seen
}

#[cfg(test)]
#[path = "tests/packets.rs"]
mod packets;
#[cfg(test)]
#[path = "tests/browser.rs"]
mod tests;
