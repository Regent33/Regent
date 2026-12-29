//! How one action reaches the backend: refused if it would close the wrong
//! thing, and dropped if the user touches the keyboard or mouse.

use super::{ActOutput, Action, ComputerBackend, foreground, human, keys};
use regent_kernel::RegentError;
use std::time::Duration;

/// The user outranks the agent, on every backend: a real key or button press
/// while a mutating action runs drops it (a child process dies with the
/// future) and gives `None`. Observation is never raced. This used to live
/// inside the PowerShell backend only, so CUA, the default whenever
/// `cua-driver` is on PATH, typed straight through a person at the keyboard.
pub(super) async fn act_unless_human(
    backend: &dyn ComputerBackend,
    front: &dyn foreground::Front,
    action: &Action,
) -> Result<Option<ActOutput>, RegentError> {
    if !action.is_mutating() {
        return backend.act(action).await.map(Some);
    }
    if let Some(message) = foreground::refusal(action, front.process().as_deref()) {
        return Err(RegentError::Tool {
            tool: "computer_use".into(),
            message,
        });
    }
    // Someone talking to Regent holds Ctrl + Alt: a click now would be another.
    if human::holding() {
        human::hands_off(Duration::ZERO, Duration::from_secs(5)).await;
    }
    let started = human::now_ms();
    tokio::select! {
        biased;
        () = human::wait_for_human_input(started) => Ok(None),
        result = backend.act(action) => result.map(Some),
    }
}

pub(super) fn is_blind_close_combo(combo: &str) -> bool {
    let normalized = combo
        .chars()
        .filter(|character| !character.is_ascii_whitespace())
        .collect::<String>()
        .to_ascii_lowercase();
    matches!(
        normalized.as_str(),
        "cmd+w" | "cmd+q" | "command+w" | "command+q"
    ) || keys::closes(&normalized)
}
