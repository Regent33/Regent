//! Jobs go on by themselves after Regent was closed in the middle of them
//! (ADR-065). Only where the owner switched it on (`tools.jobs_go_on`): it
//! spends with nobody there. A job goes on in its own session, with the tools,
//! the folder and the rules it had, and with what was left of its time.

use super::background_task_run::{drive, over};
use super::board_dispatch::Takes;
use super::session_manager::SessionManager;
use crate::domain::config::DeaconConfig;
use regent_kernel::SessionId;
use regent_store::domain::job_entities::JobRow;
use serde_json::json;
use std::sync::{Arc, OnceLock};
use std::time::Duration;
use tokio::sync::watch;

/// A Regent that dies leaves its jobs to the others after a minute.
const LOOK_EVERY: Duration = Duration::from_secs(20);

/// Looks after the jobs of Regents that were closed, at once and then again and
/// again. An engine that belongs to one command doesn't: the job would be cut
/// off again with it.
pub fn spawn_take_up(
    sessions: Arc<SessionManager>,
    mut config: watch::Receiver<Arc<DeaconConfig>>,
    takes: Takes,
) {
    if takes == Takes::ItsOwn {
        return;
    }
    tokio::spawn(async move {
        loop {
            let on = config.borrow_and_update().tools.jobs_go_on;
            sessions.let_jobs_go_on(on);
            // After an emergency stop nothing begins before they say something.
            if on && !regent_tools::infra::computer_use::human::halted() {
                take_up_all(&sessions);
            }
            tokio::select! {
                () = tokio::time::sleep(LOOK_EVERY) => {}
                changed = config.changed() => {
                    if changed.is_err() {
                        return;
                    }
                }
            }
        }
    });
}

fn take_up_all(sessions: &Arc<SessionManager>) {
    let ledger = sessions.jobs();
    ledger.recover();
    for job in ledger.cut_off() {
        let Ok(slot) = sessions.job_slots().try_acquire_owned() else {
            return;
        };
        // A chat that was shortened goes on under another number.
        let ran_in = SessionId::from_string(job.session_id.as_deref().unwrap_or_default());
        let Ok(session) = sessions.follow(ran_in) else {
            continue;
        };
        // Nobody else gets it: this opens the attempt or finds it taken.
        let Some(attempt) = ledger.start(&job.id, Some(session.as_str())) else {
            continue;
        };
        tracing::info!(job = %job.id, attempt, "a job goes on after Regent was closed");
        let about = json!({
            "job_id": job.id, "label": job.label, "parent_session_id": job.parent_session_id,
        });
        sessions.emit_event("job.started", about);
        let sessions = Arc::clone(sessions);
        tokio::spawn(async move {
            take_up(&sessions, &job, session, attempt).await;
            drop(slot);
        });
    }
}

async fn take_up(sessions: &Arc<SessionManager>, job: &JobRow, session: SessionId, attempt: i64) {
    let runs_in = OnceLock::new();
    let parent = job.parent_session_id.clone();
    let again = sessions.go_on_detached(session, parent, async |session| {
        let _ = runs_in.set(session.clone());
        sessions.listen_as_job(session, &job.id).await;
    });
    let state = drive(sessions, &job.id, attempt, &job.task, &runs_in, again).await;
    over(sessions, &job.id, &job.label, state);
}
