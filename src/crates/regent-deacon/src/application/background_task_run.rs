//! Driving one background job to a terminal state: the slot it holds, the
//! three ways out, and what a finished run entitles us to claim. Split from
//! `background_task_tool.rs` (file-size rule).

use super::background_task_tool::{DEFAULT_TIMEOUT_SECS, MAX_CONCURRENT_JOBS};
use crate::application::session_manager::{Checked, SessionManager};
use crate::domain::errors::DeaconError;
use regent_jobs::{Completion, Fact, JobLedger, StopReason};
use regent_kernel::SessionId;
use regent_store::domain::job_entities::JobMessage;
use serde_json::json;
use std::sync::{Arc, OnceLock};
use std::time::Duration;
use tokio::sync::OwnedSemaphorePermit;

/// What a finished run entitles us to claim: the process returned, we can count
/// what it registered as artifacts, and `checked` says what became of the work.
///
/// Its report is never evidence. Once "an artifact exists and the report is
/// non-empty" passed for success, and an artifact can be partial and a report
/// can describe its own failure. So `Yes` needs both: a separate check that
/// found all of the task done, and a look at the result after the last change
/// (ADR-062). Everything less is unverified, and is reported so.
pub(super) fn assess(artifacts: usize, checked: Checked) -> Completion {
    Completion {
        process_completed: Fact::Yes,
        artifact_produced: if artifacts > 0 { Fact::Yes } else { Fact::No },
        result_validated: match checked {
            Checked {
                looked: true,
                met: Some(_),
            } => Fact::Yes,
            _ => Fact::Unknown,
        },
        outcome_achieved: match checked {
            Checked {
                looked: true,
                met: Some(true),
            } => Fact::Yes,
            Checked {
                met: Some(false), ..
            } => Fact::No,
            _ => Fact::Unknown,
        },
    }
}

/// How often a running job checks whether cancellation was requested.
const CANCEL_POLL_SECS: u64 = 15;

/// A slot for one job, or the refusal to hand the model instead.
///
/// **Refuse, never queue.** A queued job would sit in the ledger's `queued`
/// state for minutes, and that is precisely what boot recovery reclaims — it
/// has no attempt row, so no lease can protect it, and waiting here would
/// reintroduce the bug the lease was added to fix. Refusing is also the more
/// useful answer: the model can say "once the current ones finish" rather than
/// leaving the user waiting on a queue nothing surfaces.
pub(super) fn take_slot(
    slots: &Arc<tokio::sync::Semaphore>,
) -> Result<OwnedSemaphorePermit, String> {
    Arc::clone(slots).try_acquire_owned().map_err(|_| {
        json!({
            "started": false,
            "note": format!(
                "already running the maximum of {MAX_CONCURRENT_JOBS} background jobs. This one \
                 was NOT started: tell the user so plainly, and that it needs starting again \
                 once one finishes. Do NOT describe it as queued or in progress."),
        })
        .to_string()
    })
}

/// What a job does, and where its wording may have come from when that wasn't
/// the user (ADR-051).
pub(super) struct Task {
    pub text: String,
    pub from: Option<&'static str>,
    /// The session it was started from.
    pub parent: Option<String>,
}

/// Drives one job to a terminal state. Three ways out, and each records a
/// DIFFERENT outcome — collapsing them is how a job that was killed for time
/// used to be indistinguishable from one that quietly succeeded.
pub(super) async fn run_to_completion(
    sessions: Arc<SessionManager>,
    ledger: Arc<JobLedger>,
    job_id: String,
    attempt: i64,
    task: Task,
    label: String,
    workspace: Option<std::path::PathBuf>,
) {
    // Records the transcript this job runs in the moment it exists, so the
    // evidence pointer is set even if the job is later interrupted or killed.
    // In a git repo, a checkpoint before its first turn lets `git diff <base>`
    // show everything since, terminal writes included (T5.2), taken in the
    // job session's sandbox (CR3). Not a repo: no-op.
    let root = workspace.clone();
    let text = format!("{}{}", sessions.about_its_card(&job_id), task.text);
    let runs_in = OnceLock::new();
    let begun = sessions.run_detached_task(&text, workspace, task.parent, async |session| {
        let _ = runs_in.set(session.clone());
        if let Some(from) = task.from {
            sessions.heard(session, from, &task.text).await;
        }
        ledger.attach_session(&job_id, &session.to_string());
        sessions.listen_as_job(session, &job_id).await;
        if let Some(root) = root.as_deref() {
            let files = crate::application::job_files::JobFiles::new(&sessions.jobs_dir(), &job_id);
            let sandbox = sessions.session_sandbox(session).await;
            files.record_git_base(root, sandbox).await;
        }
    });
    let state = drive(&sessions, &job_id, attempt, &task.text, &runs_in, begun).await;
    over(&sessions, &job_id, &label, state);
}

/// What follows once a job has ended, however it began.
pub(super) fn over(sessions: &SessionManager, job_id: &str, label: &str, state: &str) {
    // A job that was stopped may leave a message nobody will read.
    sessions.jobs().take_messages(job_id);
    sessions.job_card_over(job_id, state != "finished");
    // The ONE push a background job makes. Until this existed, a finished job
    // reached the user only by riding `wrap_prompt` into their next message —
    // so a job could complete and sit silent indefinitely while the user waited
    // for the "I'll report back" the tool told the model to promise. This does
    // not speak for the agent (no model call, no cost, nothing to barge into a
    // live turn); it tells the client the news exists. The detail still arrives
    // with the next turn.
    //
    // Emitted at the single exit, not at each of the four `return`s inside
    // `drive`, so a new way for a job to end cannot forget to announce itself.
    sessions.emit_event(
        "job.finished",
        json!({ "job_id": job_id, "label": label, "state": state }),
    );
}

/// Drives the job and records its outcome, returning the terminal state it
/// reached. Split from the notification above so every exit is announced.
/// `first`: its first turn here, which says in `runs_in` where it runs.
pub(super) async fn drive(
    sessions: &Arc<SessionManager>,
    job_id: &str,
    attempt: i64,
    task: &str,
    runs_in: &OnceLock<SessionId>,
    first: impl Future<Output = Result<String, DeaconError>>,
) -> &'static str {
    let ledger = sessions.jobs();
    let work = async {
        let report = first.await?;
        Ok::<_, DeaconError>(match runs_in.get() {
            Some(session) => sessions.check_job(job_id, session, task, report).await,
            None => (report, Checked::default()),
        })
    };
    tokio::pin!(work);
    // One that was taken up has what is left of its time.
    let whole = Duration::from_secs(DEFAULT_TIMEOUT_SECS);
    let deadline = tokio::time::sleep(ledger.time_left(job_id).unwrap_or(whole));
    tokio::pin!(deadline);
    let mut poll = tokio::time::interval(Duration::from_secs(CANCEL_POLL_SECS));
    poll.tick().await; // the first tick is immediate; skip it

    loop {
        tokio::select! {
            outcome = &mut work => {
                return match outcome {
                    Ok((report, checked)) => {
                        if let Some(session) = runs_in.get()
                            && !sessions.read_from_outside(session).await
                        {
                            ledger.read_nothing(job_id);
                        }
                        let report = with_unread(report, &ledger.take_messages(job_id));
                        let artifacts = ledger.artifacts(job_id).len();
                        let came = assess(artifacts, checked);
                        let stuck = came.outcome_achieved == Fact::No;
                        ledger.finish(job_id, attempt, came, Some(&report));
                        if stuck { "stuck" } else { "finished" }
                    }
                    Err(error) => {
                        ledger.fail(job_id, attempt, &error.to_string());
                        "failed"
                    }
                };
            }
            () = &mut deadline => {
                // A pause stops the clock, and a resume moves the limit.
                if let Some(left) = ledger.time_left(job_id) {
                    deadline.as_mut().reset(tokio::time::Instant::now() + left);
                    continue;
                }
                // Dropping the future cancels the async chain. The job did not
                // finish, and we cannot say whether it would have.
                ledger.stop(
                    job_id,
                    attempt,
                    StopReason::TimedOut,
                    "stopped after 24 hours; it did not finish",
                );
                return "timed_out";
            }
            _ = poll.tick() => {
                // ponytail: a primary-key read every 15s, straight on the
                // runtime. Move to spawn_blocking if the poll ever gets hot.
                if ledger.cancel_requested(job_id) {
                    ledger.stop(job_id, attempt, StopReason::Cancelled, "cancelled by the user");
                    return "cancelled";
                }
                // Proof of life on the tick that was already happening. Without
                // it, any other deacon booting (the CLI spawns one per command)
                // reclaims this job as abandoned while it is still working.
                ledger.heartbeat(job_id, attempt);
            }
        }
    }
}

/// What was sent too late for the worker to read: the report says so.
pub(super) fn with_unread(report: String, unread: &[JobMessage]) -> String {
    if unread.is_empty() {
        return report;
    }
    let texts: Vec<_> = unread.iter().map(|m| format!("- {}", m.text)).collect();
    format!(
        "{report}\n\nNot done: this was sent as the job ended, and it never read it:\n{}",
        texts.join("\n")
    )
}
