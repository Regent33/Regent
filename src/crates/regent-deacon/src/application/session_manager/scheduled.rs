//! A scheduled job runs as a session of the owner's own: with every tool and
//! connector they have, on the model of the moment, and in Auto mode without
//! asking (ADR-055). It used to get the few core tools and a "no" to anything
//! that asks, so most of what a person schedules could not be done.

use super::SessionManager;
use super::lifecycle::SessionKind;
use crate::application::dispatcher::prompt_ops::humanize_turn_error;
use crate::domain::errors::DeaconError;
use async_trait::async_trait;
use regent_cron::{CronError, CronJob, JobRunner};
use std::sync::Arc;

pub struct ScheduledJobs(pub Arc<SessionManager>);

#[async_trait]
impl JobRunner for ScheduledJobs {
    async fn run(&self, job: &CronJob) -> Result<String, CronError> {
        let done = self.0.run_scheduled(job).await;
        done.map_err(|e| CronError::RunFailed(humanize_turn_error(&e.to_string())))
    }
}

impl SessionManager {
    async fn run_scheduled(&self, job: &CronJob) -> Result<String, DeaconError> {
        // The switches and the model of this moment, saved by another Regent
        // program or not: a job may be months old.
        self.follow_config();
        let refused = if self.asking.auto() {
            "If something wasn't allowed, say what."
        } else {
            "Auto mode is off, so steps that need permission are refused: say which ones, and that \
             Auto mode would allow them."
        };
        let session = self
            .create_session_keyed(None, SessionKind::Scheduled, None, None)
            .await?;
        self.go_on(
            &session,
            &format!(
                "[Scheduled job \"{}\", due now. The user set it up earlier and isn't here to \
                 answer questions. Do it yourself, to the end, then answer with the result: it \
                 is shown to them as it is. {refused}]\n\n{}",
                job.name, job.prompt
            ),
            None,
        )
        .await
    }
}
