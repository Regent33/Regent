//! A job is compared with its task before it counts as done (ADR-062). First by
//! what the engine knows without a model: was anything looked at after the last
//! change? Then by the check `/goal` has, which reads what the tools returned.
//! Until that one is satisfied the worker goes on where it was, unless it gets
//! nowhere: then it ends, and says what is open.

use super::SessionManager;
use super::goal::{GOAL_TURNS, Verdict};
use super::run::Idle;
use regent_agent::{REPORT_ALL, goal_continue, look_again};
use regent_kernel::SessionId;

/// What is known of a job's work once it has ended.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Checked {
    /// Something showed the result after the last change.
    pub looked: bool,
    /// Whether the check found all of the task done. `None`: it couldn't tell.
    pub met: Option<bool>,
}

impl SessionManager {
    /// Goes over the work of `job`, which said `report`, and has the worker finish
    /// it. Returns its last report and what is known. A check that fails is no
    /// reason to lose the work: it is reported as unchecked, like before.
    pub(crate) async fn check_job(
        &self,
        job: &str,
        session: &SessionId,
        task: &str,
        mut report: String,
    ) -> (String, Checked) {
        let mut told_to_look = false;
        let (mut sent_back, mut idle) = (0, Idle::default());
        loop {
            let Some(agent) = self.agent_of(session).await else {
                return (report, Checked::default());
            };
            // Still out of steps: `to_the_end` gave it up, so more is no use.
            let (unseen, stuck) = {
                let agent = agent.lock().await;
                let stuck = idle.stuck(agent.acted()) || agent.ran_out_of_steps();
                (agent.left_unseen(), stuck)
            };
            let looked = unseen.is_none();
            let came = |met| Checked { looked, met };
            // It said itself, on its card, what stopped it.
            if self.job_got_stuck(job) {
                return (report, came(Some(false)));
            }
            // As many rounds as `/goal` has: each one costs money.
            let again = sent_back < GOAL_TURNS && !stuck;
            let note = match unseen.filter(|_| again && !told_to_look) {
                Some(changed) => {
                    told_to_look = true;
                    look_again(&changed)
                }
                None => match self.compare(session, task).await {
                    Ok(Verdict::Met(_)) => return (report, came(Some(true))),
                    Ok(Verdict::NotMet(missing)) if again => {
                        format!("{}\n\n{REPORT_ALL}", goal_continue(task, &missing))
                    }
                    Ok(Verdict::NotMet(open) | Verdict::Stuck(open)) => {
                        self.block_job_card(job, &open);
                        let report =
                            format!("{report}\n\nStill open, a check of the work found: {open}");
                        return (report, came(Some(false)));
                    }
                    Ok(Verdict::Unclear) => return (report, came(None)),
                    Err(error) => {
                        tracing::warn!(%error, job, "a job's work could not be checked");
                        return (report, came(None));
                    }
                },
            };
            sent_back += 1;
            tracing::info!(job, sent_back, told_to_look, "a job goes on: not done yet");
            let next = self.to_the_end(session, self.go_on(session, &note, None));
            match next.await {
                Ok(next) => report = next,
                Err(error) => {
                    tracing::warn!(%error, job, "a job could not go on after its check");
                    return (report, came(None));
                }
            }
        }
    }
}
