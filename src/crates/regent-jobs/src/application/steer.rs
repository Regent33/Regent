//! Steering and pausing a running worker. Asking is durable and cooperative,
//! like cancelling: the request goes in the ledger, and the worker looks
//! there between its steps, whichever process it runs in.

use super::ledger::JobLedger;
use regent_store::domain::errors::StoreError;
use regent_store::domain::job_entities::{JobMessage, JobRow};
use std::time::Duration;

/// How soon to look again at a job whose clock is stopped.
const LOOK_AGAIN: Duration = Duration::from_secs(15);

impl JobLedger {
    /// Leaves a message for a running worker. `false`: no such worker.
    pub fn send_message(&self, id: &str, message: &JobMessage) -> bool {
        logged(id, self.store.send_job_message(id, message)).unwrap_or(false)
    }

    /// What was sent to the job and not yet handed over, oldest first.
    pub fn take_messages(&self, id: &str) -> Vec<JobMessage> {
        logged(id, self.store.take_job_messages(id)).unwrap_or_default()
    }

    /// Asks a running worker to pause (or go on). `false`: no such worker.
    pub fn request_pause(&self, id: &str, pause: bool) -> bool {
        logged(id, self.store.request_job_pause(id, pause)).unwrap_or(false)
    }

    pub fn pause_requested(&self, id: &str) -> bool {
        matches!(self.store.job(id), Ok(Some(job)) if job.pause_requested && job.state == "running")
    }

    /// The worker holds still (`true`) or goes on: its clock stops meanwhile.
    pub fn set_held(&self, id: &str, held: bool) {
        let done = if held {
            self.store.hold_job(id)
        } else {
            self.store.release_job(id)
        };
        logged(id, done);
    }

    /// How long until a job is worth checking for its time limit again, or
    /// `None` when that limit has passed. A paused job's limit never does.
    pub fn time_left(&self, id: &str) -> Option<Duration> {
        let job = self.store.job(id).ok().flatten()?;
        if is_paused(&job) {
            return Some(LOOK_AGAIN);
        }
        let left = job.deadline_at? - regent_store::infra::db::now_epoch();
        (left > 0.0).then(|| Duration::from_secs_f64(left))
    }
}

/// Holding still right now. A job that ended while paused is not paused, it
/// is over.
#[must_use]
pub fn is_paused(job: &JobRow) -> bool {
    job.state == "running" && job.paused_at.is_some()
}

fn logged<T>(id: &str, done: Result<T, StoreError>) -> Option<T> {
    done.inspect_err(|error| tracing::warn!(%error, job = id, "job ledger"))
        .ok()
}

#[cfg(test)]
#[path = "../tests/steer.rs"]
mod tests;
