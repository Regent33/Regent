//! `job.list` / `job.cancel` — W9's correctness half, and the one part of it
//! the plan's "comes free with W1" was wrong about.
//!
//! W1 built the whole cancellation path and left both ends unconnected.
//! `JobLedger::request_cancel` sets the flag; `run_to_completion` polls it every
//! 15 seconds and stops the job when it flips. Checked against source
//! 2026-07-29, **`request_cancel` had no caller outside its own test** — so the
//! poll could never fire in production, and a background job the user was told
//! would "report back" ran its full 45-minute deadline with no way to stop it.
//! The mechanism was complete and unreachable.
//!
//! Same for visibility: job state reached the user only by riding
//! `wrap_prompt` into their next turn. There was no way to ask.
//!
//! Cancellation is **cooperative and durable**, and the reply says so rather
//! than implying a kill: the flag is written to the ledger, the runner notices
//! on its next poll, and the job closes as `cancelled` — never as succeeded,
//! because `JobLedger::stop` takes a `StopReason` and not a free state.

use super::Dispatcher;
use crate::application::job_files::JobFiles;
use crate::domain::entities::{RpcRequest, err_response, ok_response};
use regent_store::domain::job_entities::JobRow;
use serde_json::{Value, json};

mod steer;

/// How many finished jobs `job.list {all: true}` adds.
const RECENT_FINISHED: usize = 20;

/// The known ceiling of job undo, said wherever it is offered (T5.2).
const UNCAPTURED: &str = "Covers files the job wrote with its file tools. Changes it made \
     through the terminal are not captured until the sandbox confines the shell.";

/// One job as every surface sees it: what it is, where it came from, and what
/// it is doing (workers T1).
fn job_json(job: &JobRow) -> Value {
    json!({
        "id": job.id,
        "kind": job.kind,
        "label": job.label,
        "state": job.state,
        "session_id": job.session_id,
        "parent_session_id": job.parent_session_id,
        "workspace": job.workspace,
        "step": job.step,
        "last_activity": job.last_activity,
        "last_activity_at": job.last_activity_at,
        "deadline_at": job.deadline_at,
        "cancel_requested": job.cancel_requested,
        "pause_requested": job.pause_requested,
        // Asked to pause and holding still are two things: the step it was on
        // when asked still runs to its end.
        "paused": regent_jobs::is_paused(job),
        "created_at": job.created_at,
        "updated_at": job.updated_at,
        "delivered": job.delivered_at.is_some(),
    })
}

impl Dispatcher {
    /// `asks`: the question it waits on, which no open chat would show.
    fn job_row(&self, job: &JobRow) -> Value {
        let mut row = job_json(job);
        let asks = job.session_id.as_deref();
        if let Some(card) = asks.and_then(|session| self.sessions.card_up(session)) {
            row["asks"] = card;
        }
        row
    }

    /// Live work PLUS finished work nobody has been told about yet.
    ///
    /// `job.finished` is a best-effort stdio notification held in client-local
    /// state, so a reload or restart loses it and the completion only resurfaced
    /// when the user happened to type again. Listing the undelivered set here
    /// gives every client — Desktop, CLI, anything later — one replay source,
    /// instead of each surface growing its own. `delivered` is what lets a
    /// client tell "still running" from "finished, and you have not heard".
    /// `all: true` adds the last 20 finished jobs, so a delivered job is still
    /// findable by id.
    pub(super) fn job_list(&self, req: RpcRequest) {
        let jobs = self.sessions.jobs();
        let mut rows = jobs.live();
        rows.extend(jobs.undelivered());
        if req.params.get("all").and_then(Value::as_bool) == Some(true) {
            for job in jobs.recent_finished(RECENT_FINISHED) {
                if !rows.iter().any(|r| r.id == job.id) {
                    rows.push(job);
                }
            }
        }
        let items: Vec<_> = rows.iter().map(|job| self.job_row(job)).collect();
        self.send(ok_response(req.id, json!(items)));
    }

    /// One job by its full id or a unique prefix, with what it produced.
    pub(super) fn job_get(&self, req: RpcRequest) {
        let Some(id) = req.params.get("id").and_then(Value::as_str) else {
            self.send(err_response(req.id, -32602, "job.get needs id"));
            return;
        };
        let jobs = self.sessions.jobs();
        match jobs.find(id) {
            Ok(job) => {
                let mut row = self.job_row(&job);
                row["task"] = json!(job.task);
                row["result"] = json!(job.result);
                row["error"] = json!(job.error);
                row["artifacts"] = json!(jobs.artifacts(&job.id));
                self.send(ok_response(req.id, row));
            }
            Err(message) => self.send(err_response(req.id, -32602, &message)),
        }
    }

    /// The job (by id or unique prefix) and its undo copies, or the refusal.
    fn job_files(&self, req: &RpcRequest) -> Result<(JobRow, JobFiles), String> {
        let id = req.params.get("id").and_then(Value::as_str);
        let job = self.sessions.jobs().find(id.unwrap_or_default())?;
        let files = JobFiles::new(&self.sessions.jobs_dir(), &job.id);
        Ok((job, files))
    }

    /// What a job changed, file by file, against the copies kept before its
    /// first write to each. `git_base` is set when the folder is a git repo.
    pub(super) fn job_diff(&self, req: RpcRequest) {
        match self.job_files(&req) {
            Ok((job, files)) => {
                let changes: Vec<_> = files
                    .diff()
                    .iter()
                    .map(|c| json!({ "path": c.path, "change": c.change }))
                    .collect();
                let result = json!({
                    "id": job.id,
                    "changes": changes,
                    "git_base": files.git_base(),
                    "note": UNCAPTURED,
                });
                self.send(ok_response(req.id, result));
            }
            Err(message) => self.send(err_response(req.id, -32602, &message)),
        }
    }

    /// Puts a stopped job's files back and deletes the ones it created.
    pub(super) fn job_undo(&self, req: RpcRequest) {
        let (job, files) = match self.job_files(&req) {
            Ok(found) => found,
            Err(message) => return self.send(err_response(req.id, -32602, &message)),
        };
        if job.state == "queued" || job.state == "running" {
            let message = format!("{} is still running; stop it first (job.cancel)", job.id);
            return self.send(err_response(req.id, -32602, &message));
        }
        match files.undo() {
            Ok(undone) => {
                let undone: Vec<_> = undone
                    .iter()
                    .map(|c| json!({ "path": c.path, "change": c.change }))
                    .collect();
                let result = json!({ "id": job.id, "undone": undone, "note": UNCAPTURED });
                self.send(ok_response(req.id, result));
            }
            Err(message) => self.send(err_response(req.id, -32602, &message)),
        }
    }

    pub(super) fn job_cancel(&self, req: RpcRequest) {
        let Some(id) = req.params.get("id").and_then(|v| v.as_str()) else {
            self.send(err_response(req.id, -32602, "job.cancel needs id"));
            return;
        };
        // False means the job is not live — already finished, or never existed.
        // Reported as `requested: false` rather than an error: asking to cancel
        // something that already stopped is not a failure, and the caller wants
        // to know which of the two happened.
        let requested = self.sessions.jobs().request_cancel(id);
        self.send(ok_response(
            req.id,
            json!({
                "requested": requested,
                "note": if requested {
                    "cancellation requested; the job stops at its next check (within 15s)"
                } else {
                    "no live job with that id — it may have already finished"
                },
            }),
        ));
    }
}
