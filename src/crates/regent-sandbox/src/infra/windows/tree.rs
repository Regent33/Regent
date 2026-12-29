//! A command outside the sandbox and everything it starts, ended together when
//! nobody waits for it any more (Stop, a timeout). `kill_on_drop` ends only the
//! command itself: a build or a server its shell had started went on.

use super::job::Job;
use tokio::process::Child;

/// Dropped, it ends them all. [`KillTree::leave`] lets them be.
pub struct KillTree(Option<Job>);

impl KillTree {
    /// Takes in a command that has just started, and what it starts from now on.
    // ponytail: what it started before this line is not in. Start it suspended
    // if that ever shows; a shell needs milliseconds to get that far.
    #[must_use]
    pub fn of(child: &Child) -> Self {
        let taken_in = Job::without_limits().and_then(|job| {
            let process = child.raw_handle().unwrap_or(std::ptr::null_mut());
            job.assign(process).map(|()| job)
        });
        if let Err(why) = &taken_in {
            tracing::debug!(%why, "only the command itself ends when it is stopped");
        }
        Self(taken_in.ok())
    }

    /// It ended by itself: what it opened on purpose, an app or a page, stays.
    pub fn leave(mut self) {
        if let Some(job) = self.0.take() {
            job.leave();
        }
    }
}
