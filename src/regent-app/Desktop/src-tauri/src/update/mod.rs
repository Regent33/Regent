//! "Download and install" in the App (ADR-041): gets Regent Setup, checks it,
//! and opens it on a second click. None of the commands takes an address, path,
//! file name or version, so the page can only say "do it" or "stop". The
//! version is the one the engine's own check found.

mod curl;
mod release;
mod setup;
mod signature;

use crate::deacon::DeaconState;
use serde::Serialize;
use serde_json::json;
use setup::{Limits, Setup};
use std::path::PathBuf;
use std::time::Duration;
use tauri::ipc::Channel;
use tauri::{AppHandle, Manager, State, Url, WebviewWindow};
use tokio::sync::{Mutex, Notify};

const LIMITS: Limits = Limits {
    bytes: 1024 * 1024 * 1024, // the size limit `regent update` has
    silence: Duration::from_secs(30),
};

/// Why it didn't work. The page has the words (shared/i18n/en/appUpdate.ts).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Problem {
    /// The release has no Setup for this computer, or no checksum for it.
    NoSetup,
    /// The computer has no curl.
    NoCurl,
    Network,
    /// The download was sent on to a server that isn't GitHub's.
    Redirect,
    /// Not the published file: another hash, or too large.
    Mismatch,
    Disk,
    Cancelled,
    /// Setup didn't start.
    Open,
}

#[derive(Default)]
pub struct Updates {
    stop: Notify,
    /// The file this run of the App checked. Locked while a download runs.
    ready: Mutex<Option<Setup>>,
}

/// Downloads and checks Setup; answers its version. `percent` hears the progress.
#[tauri::command]
pub async fn update_download(
    window: WebviewWindow,
    deacon: State<'_, DeaconState>,
    updates: State<'_, Updates>,
    percent: Channel<u8>,
) -> Result<String, Problem> {
    if window.label() != "main" {
        return Err(Problem::NoSetup);
    }
    let app = window.app_handle();
    // One at a time: a page that reloaded starts over.
    updates.stop.notify_waiters();
    let mut ready = updates.ready.lock().await;
    *ready = None;
    // Listening from here, so a cancel counts while the engine is still asked.
    let stop = updates.stop.notified();
    tokio::pin!(stop);
    stop.as_mut().enable();

    let engine = deacon.client_or_respawn(app).await;
    let engine = engine.map_err(|_| Problem::Network)?;
    let answer = engine
        .request_with_timeout("update.status", json!({}), LIMITS.silence)
        .await
        .map_err(|_| Problem::Network)?;
    let version = release::offered(&answer, env!("CARGO_PKG_VERSION")).ok_or(Problem::NoSetup)?;
    let name = release::setup_name(&version).ok_or(Problem::NoSetup)?;
    let address = format!("{}/download/v{version}/{name}", release::RELEASES);
    let address = Url::parse(&address).map_err(|_| Problem::NoSetup)?;
    let dir = folder(app).ok_or(Problem::Disk)?;
    let by = signature::signers().ok_or(Problem::Mismatch)?;
    let tell = |done| {
        let _ = percent.send(done);
    };
    *ready = Some(setup::download(&address, &name, &dir, LIMITS, &by, stop, tell).await?);
    Ok(version)
}

#[tauri::command]
pub fn update_cancel(updates: State<'_, Updates>) {
    updates.stop.notify_waiters();
}

/// Checks the file again, opens Setup and closes the App. Setup replaces the
/// App's, the engine's and the voice server's files, and can't while they run:
/// the engine ends with the App, the voice server outlives it and is stopped.
#[tauri::command]
pub async fn update_open(
    window: WebviewWindow,
    updates: State<'_, Updates>,
) -> Result<(), Problem> {
    if window.label() != "main" {
        return Err(Problem::Open);
    }
    // Not while a download runs: that would open a file nobody clicked for yet.
    let setup = updates.ready.try_lock().ok().and_then(|mut r| r.take());
    let setup = setup.ok_or(Problem::Mismatch)?;
    let opened = tauri::async_runtime::spawn_blocking(move || {
        setup::open(&setup, setup::start)?;
        crate::voice::stop();
        Ok(())
    });
    match opened.await.unwrap_or(Err(Problem::Open)) {
        Ok(()) => {
            let _ = window.destroy();
            Ok(())
        }
        Err(problem) => {
            tidy(window.app_handle());
            Err(problem)
        }
    }
}

/// Removes a Setup file from an earlier run: nothing opens it any more.
pub fn tidy(app: &AppHandle) {
    if let Some(dir) = folder(app) {
        let _ = std::fs::remove_dir_all(dir);
    }
}

fn folder(app: &AppHandle) -> Option<PathBuf> {
    app.path().app_cache_dir().ok().map(|dir| dir.join("setup"))
}
