//! Spoken commands that need no model: "scroll down", "next tab". Opening an
//! app or an everyday website is also done while the user is still saying what
//! to do there.

use super::{SessionManager, now_epoch};
use regent_agent::Agent;
use regent_kernel::SessionId;
use regent_tools::infra::computer_use::{self, SoFar};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};
use tokio::sync::OwnedMutexGuard;

/// A turn just ending lets go well within this. One still running keeps the
/// session, and then the words go to the model, which stops it.
const BUSY: Duration = Duration::from_millis(150);

impl SessionManager {
    /// Does what `heard` asks and returns what to tell the user, when it is a
    /// command this computer can do now without asking first. `None`: nothing
    /// happened and the words are the model's.
    pub async fn instant(&self, session_id: &SessionId, heard: &str) -> Option<String> {
        let began = Instant::now();
        let command = computer_use::instant(heard)?;
        let (mut agent, last_turn_at) = self.idle_agent(session_id).await?;
        if command.unclear && agent.just_did_something() {
            return None;
        }
        // Like any new request, it lifts the emergency stop.
        computer_use::human::rearm();
        let said = agent
            .run_command(heard, command.tool, &command.args, &command.said)
            .await?;
        last_turn_at.store(now_epoch(), Ordering::Release);
        let ms = began.elapsed().as_millis() as u64;
        tracing::info!(ms, "did a spoken command without the model");
        Some(said)
    }

    /// Does what `so_far`, words still being spoken, already asks for. Whether
    /// it did, and whether listening again before they finish can still help.
    pub async fn ahead(&self, session_id: &SessionId, so_far: &str) -> (bool, bool) {
        let command = match computer_use::so_far(so_far) {
            SoFar::Nothing => return (false, false),
            SoFar::Listen => return (false, true),
            SoFar::Do(command) => command,
        };
        // Unlike a finished request, half of one never lifts the emergency
        // stop: with it on, the step is refused and left to the turn.
        let Some((mut agent, _)) = self.idle_agent(session_id).await else {
            return (false, false);
        };
        let began = Instant::now();
        let done = agent.step_ahead(command.tool, &command.args).await;
        let ms = began.elapsed().as_millis() as u64;
        tracing::info!(ms, done, "a step while the user was still talking");
        (done, false)
    }

    /// The session's agent when no turn is running, and when it last had one.
    async fn idle_agent(&self, id: &SessionId) -> Option<(OwnedMutexGuard<Agent>, Arc<AtomicU64>)> {
        // Auto mode may have been turned off in another window just now.
        self.follow_config();
        let (agent, last_turn_at) = {
            let entries = self.entries.lock().await;
            let entry = entries.get(id)?;
            (Arc::clone(&entry.agent), Arc::clone(&entry.last_turn_at))
        };
        let agent = tokio::time::timeout(BUSY, agent.lock_owned()).await.ok()?;
        Some((agent, last_turn_at))
    }
}
