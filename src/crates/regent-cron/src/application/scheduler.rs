//! The tick scheduler — all the hardening invariants live here, in
//! harness code: tick lock, catch-up clamp, hard run timeout, one-shot
//! retirement. The runner only ever sees one due job at a time.

use crate::domain::contracts::{JobRepository, JobRunner};
use crate::domain::entities::{CronJob, RunOutcome, RunStatus};
use crate::domain::errors::CronError;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::Semaphore;

#[derive(Debug, Clone)]
pub struct SchedulerConfig {
    /// The longest one run may take.
    pub hard_timeout_secs: u64,
    /// Catch-up window clamp bounds (half the period, clamped to these).
    pub catchup_min_secs: u64,
    pub catchup_max_secs: u64,
    /// Grace for one-shot jobs whose fire time was missed.
    pub oneshot_grace_secs: u64,
    /// Which jobs this scheduler runs, matched against `CronJob::target`.
    /// `None` (the deacon) runs untargeted jobs only; `Some("telegram")`
    /// (the gateway) runs `telegram:*`. Every process shares one job store,
    /// so without this split a chat-scheduled job could fire in a process
    /// with no way to answer the chat.
    pub owner: Option<String>,
}

impl Default for SchedulerConfig {
    fn default() -> Self {
        Self {
            hard_timeout_secs: 180,
            catchup_min_secs: 120,
            catchup_max_secs: 7_200,
            oneshot_grace_secs: 120,
            owner: None,
        }
    }
}

impl SchedulerConfig {
    /// True when this scheduler is the one that should run `job`.
    #[must_use]
    pub fn owns(&self, job: &CronJob) -> bool {
        match (&self.owner, &job.target) {
            (None, None) => true,
            (Some(owner), Some(target)) => {
                target == owner || target.starts_with(&format!("{owner}:"))
            }
            _ => false,
        }
    }
}

pub struct Scheduler {
    repository: Arc<dyn JobRepository>,
    runner: Arc<dyn JobRunner>,
    config: SchedulerConfig,
    slots: Semaphore,
}

/// Jobs of the same minute that run side by side; the others wait their turn.
const AT_ONCE: usize = 5;

fn outcome(job: &CronJob, status: RunStatus, summary: String) -> RunOutcome {
    RunOutcome {
        job_id: job.id.clone(),
        job_name: job.name.clone(),
        status,
        summary,
    }
}

/// For the log. A finished job's summary is its whole answer: that stays out.
fn tell(o: &RunOutcome) {
    let why = (o.status != RunStatus::Ok).then_some(&o.summary);
    tracing::info!(job = o.job_name, status = ?o.status, summary = why, "scheduled job");
}

impl Scheduler {
    #[must_use]
    pub fn new(
        repository: Arc<dyn JobRepository>,
        runner: Arc<dyn JobRunner>,
        config: SchedulerConfig,
    ) -> Self {
        Self {
            repository,
            runner,
            config,
            slots: Semaphore::new(AT_ONCE),
        }
    }

    /// Starts every due job on its own and returns at once: a long job holds
    /// up neither the next one nor the next look at the schedule.
    pub fn start_due(self: &Arc<Self>, now: f64) -> Result<(), CronError> {
        let (due, late) = self.claim(now)?;
        late.iter().for_each(tell);
        for job in due {
            let me = Arc::clone(self);
            tokio::spawn(async move {
                if let Ok(_slot) = me.slots.acquire().await {
                    tell(&me.run(&job).await);
                }
            });
        }
        Ok(())
    }

    /// One look at the schedule, waited for: the outcomes of every due job, or
    /// none when nothing was due or the lock was held elsewhere.
    pub async fn tick(&self, now: f64) -> Result<Vec<RunOutcome>, CronError> {
        let (due, mut outcomes) = self.claim(now)?;
        for job in &due {
            outcomes.push(self.run(job).await);
        }
        Ok(outcomes)
    }

    /// Takes the due jobs, and moves each on to its next time before it runs,
    /// so no other Regent program starts it too. Also returns those that are
    /// too late to run.
    // ponytail: an engine that dies during a run loses that run (the job ledger
    // says "stopped before it finished"). A lease on the job would bring it back.
    fn claim(&self, now: f64) -> Result<(Vec<CronJob>, Vec<RunOutcome>), CronError> {
        let (mut due, mut late) = (Vec::new(), Vec::new());
        let Some(_guard) = self.repository.try_lock_tick()? else {
            tracing::debug!("tick lock held elsewhere; skipping");
            return Ok((due, late));
        };
        let waits = |j: &CronJob| self.config.owns(j) && j.is_due(now);
        if !self.repository.load()?.iter().any(waits) {
            return Ok((due, late));
        }
        self.repository.mutate(&mut |jobs| {
            for job in jobs.iter_mut().filter(|j| waits(j)) {
                if std::mem::take(&mut job.run_once) {
                    job.last_run_at = Some(now);
                    due.push(job.clone());
                    continue;
                }
                let lateness = now - job.next_run_at;
                let missed = lateness > self.catchup_window(job);
                Self::advance(job, now);
                if missed {
                    let summary = format!("missed by {lateness:.0}s — skipped");
                    late.push(outcome(job, RunStatus::SkippedCatchup, summary));
                } else {
                    job.last_run_at = Some(now);
                    due.push(job.clone());
                }
            }
        })?;
        Ok((due, late))
    }

    async fn run(&self, job: &CronJob) -> RunOutcome {
        let limit = self.config.hard_timeout_secs;
        let run = tokio::time::timeout(Duration::from_secs(limit), self.runner.run(job));
        let (status, summary) = match run.await {
            Err(_) => (
                RunStatus::TimedOut,
                format!("hard timeout after {limit}s (run aborted)"),
            ),
            Ok(Err(error)) => (RunStatus::Failed, error.to_string()),
            Ok(Ok(summary)) => (RunStatus::Ok, summary),
        };
        outcome(job, status, summary)
    }

    fn catchup_window(&self, job: &CronJob) -> f64 {
        match job.schedule.period_seconds() {
            Some(period) => (period / 2)
                .clamp(self.config.catchup_min_secs, self.config.catchup_max_secs)
                as f64,
            None => self.config.oneshot_grace_secs as f64,
        }
    }

    fn advance(job: &mut CronJob, now: f64) {
        match job.schedule.next_after(now) {
            Some(next) => job.next_run_at = next,
            None => {
                // Exhausted one-shot retires; rows are never deleted.
                job.enabled = false;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::entities::Schedule;

    fn job(target: Option<&str>) -> CronJob {
        let j = CronJob::new("j", Schedule::Every { seconds: 60 }, "p", 0.0).unwrap();
        match target {
            Some(t) => j.for_target(t),
            None => j,
        }
    }

    #[test]
    fn each_scheduler_runs_only_its_own_jobs() {
        let deacon = SchedulerConfig::default();
        let gateway = SchedulerConfig {
            owner: Some("telegram".to_owned()),
            ..SchedulerConfig::default()
        };
        // A chat's job must not fire in the deacon (it has no way to reply),
        // and the deacon's must not fire in the gateway.
        assert!(deacon.owns(&job(None)));
        assert!(!deacon.owns(&job(Some("telegram:42"))));
        assert!(gateway.owns(&job(Some("telegram:42"))));
        assert!(!gateway.owns(&job(None)));
        assert!(!gateway.owns(&job(Some("discord:42"))));
        // Prefix match is on the ':' boundary, not the raw string.
        assert!(!gateway.owns(&job(Some("telegramx:42"))));
    }
}
