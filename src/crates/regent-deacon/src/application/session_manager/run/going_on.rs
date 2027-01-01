//! Work that nobody steers goes on until it is done: past the steps of one
//! turn (ADR-064), past a time without an answer, and after Regent was closed
//! (ADR-065).

use super::super::SessionManager;
use super::super::catalogs::STARTED_BY;
use super::super::lifecycle::SessionKind;
use crate::domain::errors::DeaconError;
use regent_agent::{CUT_OFF, NO_ANSWER, OUT_OF_STEPS, carry_on};
use regent_kernel::{RegentError, SessionId};
use regent_providers::ask_again_in;
use std::time::Duration;

/// So many turns in a row may do nothing but read before the work is stuck.
const STUCK_AFTER: usize = 3;

/// Between two tries of a job that gets no answer.
const LONGEST_WAIT: Duration = Duration::from_secs(30 * 60);

/// Whether work gets anywhere, turn after turn.
#[derive(Default)]
pub(in crate::application::session_manager) struct Idle {
    acted: usize,
    turns: usize,
}

impl Idle {
    /// After each turn, with `Agent::acted`: is it stuck?
    pub(in crate::application::session_manager) fn stuck(&mut self, acted: usize) -> bool {
        self.turns = if acted > self.acted {
            0
        } else {
            self.turns + 1
        };
        self.acted = acted;
        self.turns >= STUCK_AFTER
    }
}

impl SessionManager {
    /// A turn ends after so many steps. Work that nobody steers goes on in the
    /// next one until it ends by itself or gets nowhere: a big project was left
    /// half done, and its tests were red for that alone (2027-01-01).
    pub(in crate::application::session_manager) async fn to_the_end(
        &self,
        session_id: &SessionId,
        first: impl Future<Output = Result<String, DeaconError>>,
    ) -> Result<String, DeaconError> {
        let mut turn = first.await;
        let (mut idle, mut unanswered) = (Idle::default(), 0);
        loop {
            let why = match turn {
                Ok(reply) => {
                    let Some(agent) = self.agent_of(session_id).await else {
                        return Ok(reply);
                    };
                    let agent = agent.lock().await;
                    if !agent.ran_out_of_steps() || idle.stuck(agent.acted()) {
                        return Ok(reply);
                    }
                    unanswered = 0;
                    OUT_OF_STEPS
                }
                Err(error) => {
                    unanswered += 1;
                    let Some(wait) = self.waits(session_id, &error, unanswered) else {
                        return Err(error);
                    };
                    tokio::time::sleep(wait).await;
                    NO_ANSWER
                }
            };
            tracing::info!(session = %session_id, why, "the work goes on");
            turn = self.go_on(session_id, &carry_on(why), None).await;
        }
    }

    /// How long a job waits before it asks the model again, for the `tries`th
    /// time in a row. `None`: it isn't a job, the owner didn't switch that on,
    /// or waiting wouldn't help.
    fn waits(&self, session_id: &SessionId, error: &DeaconError, tries: u32) -> Option<Duration> {
        let DeaconError::Core(RegentError::Provider(refusal)) = error else {
            return None;
        };
        let wait = ask_again_in(refusal).filter(|_| self.asking.jobs_go_on())?;
        let job = self.jobs.job_for_session(session_id.as_str())?;
        // Longer each time: every try leaves a line in the chat.
        let wait = (wait * tries).min(LONGEST_WAIT);
        let step = self.jobs.find(&job).map_or(0, |job| job.step);
        let minutes = wait.as_secs() / 60;
        let says = format!("waits for the model, asks again in {minutes} minutes");
        tracing::warn!(%job, %error, minutes, "a job waits for the model");
        self.jobs.progress(&job, step, &says);
        Some(wait)
    }

    /// Goes on with a job's session after Regent was closed: as the job's own,
    /// with its tools, its folder and who may say yes. Opened to be read in the
    /// meantime, it was a chat's; that one is let go.
    pub(crate) async fn go_on_detached(
        &self,
        session_id: SessionId,
        parent: Option<String>,
        on_session: impl AsyncFnOnce(&SessionId),
    ) -> Result<String, DeaconError> {
        self.entries.lock().await.remove(&session_id);
        let job = self.resume_session_keyed(session_id, None, SessionKind::Background);
        let session_id = STARTED_BY.scope(parent, job).await?;
        on_session(&session_id).await;
        let again = carry_on(CUT_OFF);
        self.to_the_end(&session_id, self.go_on(&session_id, &again, None))
            .await
    }

    pub(crate) fn let_jobs_go_on(&self, on: bool) {
        self.asking.let_jobs_go_on(on);
    }
}
