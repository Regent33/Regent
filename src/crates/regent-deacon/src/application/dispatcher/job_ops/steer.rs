//! `job.steer` / `job.pause` / `job.resume`: talking to a background worker
//! while it runs. Like `job.cancel` these leave a request in the ledger, and
//! the reply says what the worker will do, not that it has.

use super::Dispatcher;
use crate::domain::entities::{RpcRequest, err_response, ok_response};
use regent_store::domain::job_entities::JobMessage;
use serde_json::{Value, json};

/// A message is a nudge, not a document: a longer one goes in a file.
const LONGEST: usize = 20_000;

impl Dispatcher {
    pub(in crate::application::dispatcher) fn job_ask(&self, req: RpcRequest) {
        let answer = self.ask_worker(&req.method, &req.params);
        self.send(match answer {
            Ok((requested, note)) => {
                ok_response(req.id, json!({ "requested": requested, "note": note }))
            }
            Err(message) => err_response(req.id, -32602, message),
        });
    }

    pub(in crate::application::dispatcher) fn ask_worker(
        &self,
        method: &str,
        params: &Value,
    ) -> Result<(bool, String), String> {
        let word = |key: &str| params.get(key).and_then(Value::as_str).unwrap_or_default();
        let id = word("id").trim();
        if id.is_empty() {
            return Err(format!("{method} needs id"));
        }
        let jobs = self.sessions.jobs();
        let job = jobs.find(id)?;
        let (requested, note) = match method {
            "job.steer" => {
                let message = self.message(word("text").trim(), params)?;
                let when = if job.pause_requested {
                    "sent; the job reads it when you resume it"
                } else {
                    "sent; the job reads it before its next step"
                };
                (jobs.send_message(&job.id, &message), when)
            }
            "job.pause" => (
                jobs.request_pause(&job.id, true),
                "the job pauses after the step it is on; its time limit waits too",
            ),
            _ => (
                jobs.request_pause(&job.id, false),
                "the job goes on from where it paused",
            ),
        };
        if requested {
            return Ok((true, note.to_owned()));
        }
        let why = if matches!(job.kind.as_str(), "background" | "board") {
            format!("nothing to do: that job is over ({})", job.state)
        } else {
            format!(
                "only background jobs and board tasks can do this; that one is a {} job",
                job.kind
            )
        };
        Ok((false, why))
    }

    /// Who wrote the words (ADR-051). A client is the owner. The agent is not:
    /// its `regent` tool says where they came from.
    fn message(&self, text: &str, params: &Value) -> Result<JobMessage, String> {
        if text.is_empty() {
            return Err("job.steer needs text".into());
        }
        if text.chars().count() > LONGEST {
            return Err(format!(
                "that message is over {LONGEST} letters; save it to a file and tell the job to read it"
            ));
        }
        let by_owner = !self.caller.is_agent();
        let source = params.get("from").and_then(Value::as_str);
        Ok(JobMessage {
            text: text.to_owned(),
            by_owner,
            source: source.filter(|_| !by_owner).map(str::to_owned),
        })
    }
}
