//! The network lockdown. A composition may load only from its own folder,
//! `data:`/`blob:` and a short list of CDNs. Two layers: this module answers
//! every request the page makes (CDP `Fetch`), and the browser's launch flags
//! send everything `Fetch` cannot see (WebSockets, WebRTC) to a dead proxy.

use super::cdp::Cdp;
use super::paths::plain;
use crate::domain::error::MediaError;
use serde_json::json;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use tokio::sync::broadcast::error::RecvError;
use tokio::task::JoinHandle;
use url::Url;

pub const ALLOWED_HOSTS: [&str; 5] = [
    "cdnjs.cloudflare.com",
    "cdn.jsdelivr.net",
    "unpkg.com",
    "fonts.googleapis.com",
    "fonts.gstatic.com",
];
const MAX_REPORTED: usize = 100;

/// Whether a composition rooted at `root` may load `url`. Pure.
#[must_use]
pub fn allowed(url: &str, root: &Path) -> bool {
    let Ok(url) = Url::parse(url) else {
        return false;
    };
    match url.scheme() {
        "data" | "blob" => true,
        "https" => {
            url.username().is_empty()
                && url.password().is_none()
                && matches!(url.port(), None | Some(443))
                && url.host_str().is_some_and(|h| ALLOWED_HOSTS.contains(&h))
        }
        "file" => local_file_path(&url).is_some_and(|p| inside(&p, root)),
        _ => false,
    }
}

/// The local path a `file:` URL names. Pure: no disk or network access. A URL
/// with a host has none: on Windows it would be a UNC share, and even asking
/// the disk about one opens an SMB connection (`localhost` parses as no host).
fn local_file_path(url: &Url) -> Option<PathBuf> {
    if url.host_str().is_some_and(|h| !h.is_empty()) {
        return None;
    }
    url.to_file_path().ok()
}

fn inside(path: &Path, root: &Path) -> bool {
    let (Some(root), Some(path)) = (real(root), real(path)) else {
        return false;
    };
    path.starts_with(root)
}

/// The canonical form of a path, even one that is not there yet (a 404): the
/// deepest folder that exists is canonicalised and the rest appended. `..` in
/// the part that does not exist is refused.
fn real(path: &Path) -> Option<PathBuf> {
    let mut rest = Vec::new();
    let mut at = path;
    loop {
        if let Ok(done) = at.canonicalize() {
            return Some(rest.iter().rev().fold(plain(done), |p, c| p.join(c)));
        }
        let name = at.file_name()?; // `..` has none, so this also refuses it
        rest.push(name);
        at = at.parent()?;
    }
}

/// Answers every paused request for one page and remembers what it refused.
pub struct NetworkGuard {
    blocked: Arc<Mutex<Vec<String>>>,
    task: JoinHandle<()>,
}

impl NetworkGuard {
    pub async fn install(page: &Cdp, root: PathBuf) -> Result<NetworkGuard, MediaError> {
        let blocked: Arc<Mutex<Vec<String>>> = Arc::default();
        let mut events = page.subscribe();
        let (cdp, list) = (page.clone(), blocked.clone());
        let task = tokio::spawn(async move {
            loop {
                let e = match events.recv().await {
                    Ok(e) => e,
                    Err(RecvError::Lagged(_)) => continue,
                    Err(RecvError::Closed) => return,
                };
                if e.method != "Fetch.requestPaused" {
                    continue;
                }
                let (id, url) = (
                    e.params["requestId"].clone(),
                    e.params["request"]["url"].as_str().unwrap_or(""),
                );
                let (method, params) = if allowed(url, &root) {
                    ("Fetch.continueRequest", json!({"requestId": id}))
                } else {
                    note(&list, url);
                    (
                        "Fetch.failRequest",
                        json!({"requestId": id, "errorReason": "BlockedByClient"}),
                    )
                };
                // Answer off the loop so a slow reply never stalls the next request.
                let cdp = cdp.clone();
                tokio::spawn(async move {
                    let _ = cdp.call(method, params).await;
                });
            }
        });
        page.call("Fetch.enable", json!({"patterns": [{"urlPattern": "*"}]}))
            .await?;
        Ok(NetworkGuard { blocked, task })
    }

    /// Every URL refused so far, in first-seen order.
    #[must_use]
    pub fn blocked(&self) -> Vec<String> {
        self.blocked.lock().unwrap().clone()
    }
}

impl Drop for NetworkGuard {
    fn drop(&mut self) {
        self.task.abort();
    }
}

fn note(list: &Mutex<Vec<String>>, url: &str) {
    let mut list = list.lock().unwrap();
    if list.len() < MAX_REPORTED && !list.iter().any(|u| u == url) {
        // A data: payload can be megabytes; the host is what matters.
        list.push(url.chars().take(300).collect());
    }
}

#[cfg(test)]
#[path = "tests/network.rs"]
mod tests;
