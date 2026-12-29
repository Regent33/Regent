use crate::domain::errors::CronError;
use serde::{Deserialize, Serialize};

pub use crate::domain::schedule::Schedule;

fn past() -> CronError {
    CronError::InvalidSchedule("one-shot time is in the past".into())
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CronJob {
    pub id: String,
    pub name: String,
    pub schedule: Schedule,
    /// The user-style prompt the job agent runs with fresh context.
    pub prompt: String,
    pub enabled: bool,
    /// Asked for by hand while it is off: it runs once, and stays off.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub run_once: bool,
    pub last_run_at: Option<f64>,
    pub next_run_at: f64,
    pub created_at: f64,
    /// Which surface owns this job, as `"<platform>:<chat_id>"` (e.g.
    /// `"telegram:12345"`). `None` = the local deacon's own job.
    ///
    /// One job store is shared by every process, so without this a job
    /// scheduled from a chat could be picked up by whichever scheduler won
    /// the tick lock — and its answer would land in a log file instead of
    /// the conversation that asked for it. Schedulers only run what they own
    /// (see `SchedulerConfig::owns`).
    #[serde(default)]
    pub target: Option<String>,
}

impl CronJob {
    pub fn new(
        name: impl Into<String>,
        schedule: Schedule,
        prompt: impl Into<String>,
        now: f64,
    ) -> Result<Self, CronError> {
        let next_run_at = schedule.next_after(now).ok_or_else(past)?;
        Ok(Self {
            id: format!("job_{}", uuid::Uuid::new_v4().simple()),
            name: name.into(),
            schedule,
            prompt: prompt.into(),
            enabled: true,
            run_once: false,
            last_run_at: None,
            next_run_at,
            created_at: now,
            target: None,
        })
    }

    /// Bind the job to the surface that created it (see [`CronJob::target`]).
    #[must_use]
    pub fn for_target(mut self, target: impl Into<String>) -> Self {
        self.target = Some(target.into());
        self
    }

    /// Due now, by hand. One that is off stays off.
    pub fn run_now(&mut self, now: f64) {
        match self.enabled {
            true => self.next_run_at = now,
            false => self.run_once = true,
        }
    }

    #[must_use]
    pub fn is_due(&self, now: f64) -> bool {
        self.run_once || (self.enabled && self.next_run_at <= now)
    }

    /// Another time for this job. One that is over is refused; a one-time job
    /// that has run is on again, for it was only off because it was done.
    pub fn reschedule(&mut self, schedule: Schedule, now: f64) -> Result<(), CronError> {
        let next = schedule.next_after(now).ok_or_else(past)?;
        self.enabled = self.enabled || self.schedule.next_after(now).is_none();
        (self.schedule, self.next_run_at) = (schedule, next);
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RunStatus {
    Ok,
    Failed,
    TimedOut,
    /// Missed beyond the catch-up window — skipped forward without running.
    SkippedCatchup,
}

#[derive(Debug, Clone)]
pub struct RunOutcome {
    pub job_id: String,
    pub job_name: String,
    pub status: RunStatus,
    pub summary: String,
}
