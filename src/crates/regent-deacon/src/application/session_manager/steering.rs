//! A background worker's ear: between its steps it looks at its ledger row,
//! holds still while paused, and takes in what was said to it. The ledger, not
//! memory, because the CLI asks from a deacon of its own.

use crate::application::session_manager::SessionManager;
use crate::domain::entities::RpcNotification;
use regent_agent::{Said, StepGate};
use regent_jobs::JobLedger;
use regent_kernel::SessionId;
use regent_store::domain::job_entities::JobMessage;
use serde_json::json;
use std::sync::Arc;
use std::time::Duration;

/// How often a paused worker looks whether it may go on.
const LOOK_EVERY: Duration = Duration::from_secs(1);

impl SessionManager {
    /// Lets the worker in `session` be paused and talked to as `job`.
    pub(crate) async fn listen_as_job(&self, session: &SessionId, job: &str) {
        if let Some(agent) = self.agent_of(session).await {
            agent.lock().await.set_step_gate(self.ear(job));
        }
    }

    /// What `job` listens with between its steps.
    pub(crate) fn ear(&self, job: &str) -> StepGate {
        let (jobs, out, job) = (self.jobs(), self.out_tx.clone(), job.to_owned());
        let tell = Arc::new(move |job: &str, method: &str| {
            let event = RpcNotification::new(method, json!({ "job_id": job }));
            if let Ok(line) = serde_json::to_string(&event) {
                out.send(line).ok();
            }
        });
        Arc::new(move || {
            let (jobs, job, tell) = (Arc::clone(&jobs), job.clone(), Arc::clone(&tell));
            Box::pin(async move {
                if jobs.pause_requested(&job) {
                    hold(&jobs, &job, tell.as_ref()).await;
                }
                jobs.take_messages(&job).into_iter().map(said).collect()
            })
        })
    }
}

/// Holds still until someone resumes the job, or ends it. The tools it used
/// and what it knows stay as they are: only its next step waits.
async fn hold(jobs: &JobLedger, job: &str, tell: &(impl Fn(&str, &str) + Sync)) {
    jobs.set_held(job, true);
    tell(job, "job.paused");
    // ponytail: one indexed read a second per paused job.
    while jobs.pause_requested(job) {
        tokio::time::sleep(LOOK_EVERY).await;
    }
    jobs.set_held(job, false);
    tell(job, "job.resumed");
}

fn said(message: JobMessage) -> Said {
    if message.by_owner {
        return Said::Owner(message.text);
    }
    Said::PassedOn {
        text: message.text,
        from: message.source.as_deref().map(known_source),
    }
}

/// The places `provenance::origin` names, back from the ledger. One it added
/// since still counts as outside, only less exactly.
fn known_source(source: &str) -> &'static str {
    const PLACES: [&str; 9] = [
        "a web page",
        "a connector",
        "the screen",
        "a picture",
        "a document",
        "a download",
        "an earlier tool",
        "a file",
        "an imported chat",
    ];
    let place = PLACES.into_iter().find(|place| *place == source);
    place.unwrap_or("an earlier chat")
}
