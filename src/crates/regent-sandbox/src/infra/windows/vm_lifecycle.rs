//! Own a single VM across idle stops. The blocking HCS operations, including
//! a boot whose caller went away, must finish before a stop or release returns.

use crate::domain::run::SandboxError;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;
use tokio::runtime::Handle;
use tokio::sync::watch;

pub(super) struct Lifecycle<T> {
    state: Mutex<State<T>>,
    commands: watch::Sender<usize>,
}

struct State<T> {
    running: Option<T>,
    released: bool,
}

/// Lives for the entire command, including cancellation and channel errors.
pub(super) struct Activity(watch::Sender<usize>);

impl Drop for Activity {
    fn drop(&mut self) {
        self.0.send_modify(|n| *n -= 1);
    }
}

impl<T: Send + 'static> Lifecycle<T> {
    pub(super) fn new(running: T, rt: &Handle, idle: Duration) -> Arc<Self> {
        let (commands, mut changes) = watch::channel(0);
        let lifecycle = Arc::new(Self {
            state: Mutex::new(State {
                running: Some(running),
                released: false,
            }),
            commands,
        });
        let weak = Arc::downgrade(&lifecycle);
        rt.spawn(async move {
            while changes.wait_for(|n| *n == 0).await.is_ok() {
                let ticket = changes.clone();
                match tokio::time::timeout(idle, changes.changed()).await {
                    Ok(Ok(())) => continue,
                    Ok(Err(_)) => break,
                    Err(_) => {}
                }
                let Some(vm) = weak.upgrade() else { break };
                tokio::task::spawn_blocking(move || vm.stop_if_idle(ticket));
                if changes.changed().await.is_err() {
                    break;
                }
            }
        });
        lifecycle
    }

    fn lock(&self) -> MutexGuard<'_, State<T>> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(super) fn acquire<R>(
        &self,
        ensure: impl FnOnce(&mut Option<T>) -> Result<R, SandboxError>,
    ) -> Result<(R, Activity), SandboxError> {
        let mut state = self.lock();
        if state.released {
            return Err(SandboxError::Unavailable(
                "this VM session was released".into(),
            ));
        }
        let channel = ensure(&mut state.running)?;
        self.commands.send_modify(|n| *n += 1);
        Ok((channel, Activity(self.commands.clone())))
    }

    /// An expired timer may have waited in the blocking queue through a
    /// whole new command. Check its version under the same lock as acquire.
    fn stop_if_idle(&self, ticket: watch::Receiver<usize>) {
        let mut state = self.lock();
        if matches!(ticket.has_changed(), Ok(false)) {
            state.running = None;
        }
    }

    pub(super) fn stop(&self) {
        self.lock().running = None;
    }

    pub(super) fn release(&self, revoke: impl FnOnce()) {
        let mut state = self.lock();
        if !state.released {
            state.released = true;
            state.running = None;
            revoke();
        }
    }
}

#[cfg(test)]
#[path = "vm_lifecycle_tests.rs"]
mod tests;
