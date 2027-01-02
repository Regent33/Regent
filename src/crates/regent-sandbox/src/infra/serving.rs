//! A server in the sandbox that somebody outside is to reach: the browser of
//! `try_page`. On Windows and macOS its port is the computer's anyway. The
//! Linux sandbox has a network of its own (`linux/door.rs`).

use std::future::Future;

tokio::task_local! {
    static PORT: u16;
}

/// Runs `command`, with what it serves on `port` reachable at the same port of
/// this computer's `127.0.0.1`.
pub async fn serving<T>(port: u16, command: impl Future<Output = T>) -> T {
    PORT.scope(port, command).await
}

#[cfg(target_os = "linux")]
pub(super) fn port() -> Option<u16> {
    PORT.try_with(|port| *port).ok()
}
