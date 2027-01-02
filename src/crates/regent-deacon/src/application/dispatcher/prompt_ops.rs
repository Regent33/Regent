//! The streamed `prompt.submit` turn: delta notifications, queueing, the
//! post-turn telemetry, and the raw-error → actionable-sentence mapping.
//! Split from `session_ops.rs` (file-size rule).

use super::Dispatcher;
use crate::application::session_manager::SessionManager;
use crate::domain::entities::{RpcNotification, RpcRequest, err_response, ok_response};
use crate::domain::errors::DeaconError;
use regent_kernel::{RegentError, SessionId};
use serde_json::json;
use std::sync::Arc;

impl Dispatcher {
    pub(super) fn prompt_submit(&self, req: RpcRequest) {
        let id = req.id.clone();
        let Some(sid_str) = req
            .params
            .get("session_id")
            .and_then(|v| v.as_str())
            .map(str::to_owned)
        else {
            self.send(err_response(req.id, -32602, "missing session_id"));
            return;
        };
        let Some(mut text) = req
            .params
            .get("text")
            .and_then(|v| v.as_str())
            .map(str::to_owned)
        else {
            self.send(err_response(req.id, -32602, "missing text"));
            return;
        };
        let turn_provider = match self.one_turn_provider(&mut text) {
            Ok(provider) => provider,
            Err((code, why)) => return self.send(err_response(req.id, code, why)),
        };
        let title_source = text.clone();
        // `/learn`, `/init`, `/create`: rewrite the message into the command's
        // instruction. The live session does the work with its own tools, and
        // the rewrite is shared with the gateway and the HTTP surfaces. This
        // is the Desktop/CLI path, so it is trusted.
        if let Some(prompt) = regent_agent::rewrite_command(&text, true) {
            text = prompt;
        }
        let goal = regent_agent::goal_in(&text).map(str::to_owned);
        if let Some(goal) = &goal {
            if goal.is_empty() {
                let usage = "usage: /goal <what should be true when it's done>";
                return self.send(err_response(req.id, -32602, usage));
            }
            text = regent_agent::goal_prompt(goal);
        }
        let session_id = SessionId::from_string(sid_str.clone());

        // Optional staged attachments (M8): append one ref line per path so the
        // agent's file tools can open it. Only paths under
        // `$REGENT_HOME/attachments` are honored — anything else is rejected so a
        // client can't smuggle an arbitrary filesystem path into the prompt.
        if let Some(items) = req.params.get("attachments").and_then(|v| v.as_array()) {
            let root = super::attachment_ops::attachments_root();
            for item in items {
                let Some(p) = item.as_str() else { continue };
                if !super::attachment_ops::attachment_within_root(&root, std::path::Path::new(p)) {
                    self.send(err_response(
                        req.id,
                        -32602,
                        format!("attachment path is outside the attachments root: {p}"),
                    ));
                    return;
                }
                text.push_str(&super::attachment_ops::attachment_line(p));
            }
        }

        let editor_note = editor_context::editor_note(&req.params);
        let selected = editor_context::selected(&req.params);
        let editor_open = editor_note.is_some();
        if let Some(note) = editor_note {
            text.push_str(&note);
        }

        // Decide up-front whether this turn should title the session: only an
        // untitled session whose first user turn is about to run (checked before
        // `run_turn` appends the user message). Cheap store reads.
        let should_title = SessionManager::should_generate_title(
            self.sessions.session_has_title(&session_id),
            self.sessions.prior_user_turns(&session_id),
        );

        // Measure retrieval on the original query, before job wrapping.
        crate::application::memory_shadow::record_would_inject(self.sessions.graph(), &text);
        // Gatekeeper turn setup (plan §15.1): Jev is asked how this turn
        // should start. Never waited for, and acted on only while this token
        // says the turn is still running.
        let turn_started = regent_store::now_epoch();
        let turn_over = tokio_util::sync::CancellationToken::new();
        let mut decision = None;
        if let (Some(runtime), None) = (&self.gatekeeper, &turn_provider) {
            let has_attachment = req.params.get("attachments").and_then(|v| v.as_array());
            let facts = crate::application::session_manager::TurnFacts {
                text: title_source.clone(),
                has_attachment: has_attachment.is_some_and(|a| !a.is_empty()),
                editor_open,
                turn_over: turn_over.clone(),
            };
            decision = Some(self.sessions.spawn_turn_setup(runtime, &session_id, facts));
        }

        // Deliver background-task results/status with the user's turn — only
        // real client turns pass through here, never detached job sessions.
        // `pending` is confirmed on the SUCCESS arm below: a turn that never
        // ran must not consume the only copy of a job's report.
        let (text, pending_jobs) =
            crate::application::background_task_tool::wrap_prompt(&self.sessions.jobs(), &text);
        self.notify("turn.started", json!({"session_id": sid_str}));

        let sessions = Arc::clone(&self.sessions);
        let out_tx = self.out_tx.clone();
        tokio::spawn(async move {
            let send = |payload: String| {
                out_tx.send(payload).ok();
            };
            let notify = |method: &str, params: serde_json::Value| {
                if let Ok(line) = serde_json::to_string(&RpcNotification::new(method, params)) {
                    out_tx.send(line).ok();
                }
            };
            let text = sessions
                .by_its_command(&session_id, &title_source, text)
                .await;
            // The rest of `text` is Regent's wording, not the person's.
            sessions.owner_says(&session_id, &title_source).await;
            sessions.begin_turn_files(&session_id).await;
            if let Some((file, words)) = selected {
                sessions.selected(&session_id, &file, &words).await;
            }
            if sessions.jobs().may_be_from_outside(&pending_jobs) {
                sessions.heard(&session_id, "a background job", &text).await;
            }
            // Scope the notice to this RPC only. Detached workers and
            // unrelated voice sessions must never receive each other's notices.
            let tx = out_tx.clone();
            let result = regent_providers::with_credit_notice(
                move |text| {
                    let params = json!({"session_id": sid_str, "text": text});
                    let note = RpcNotification::new("model.credit", params);
                    if let Ok(line) = serde_json::to_string(&note) {
                        tx.send(line).ok();
                    }
                },
                sessions.run_to_goal(&session_id, &text, turn_provider, goal.as_deref()),
            )
            .await;
            turn_over.cancel();
            match result {
                Ok(reply) => {
                    // The turn ran and the user has the reply, so any job report
                    // it carried has now actually been delivered. Only here —
                    // the error/interrupt arm deliberately leaves them pending
                    // so the next turn repeats the news instead of losing it.
                    if !pending_jobs.is_empty() {
                        sessions.jobs().mark_delivered(&pending_jobs);
                    }
                    if let Some(row) = decision {
                        sessions.label_turn_setup(&session_id, turn_started, row);
                    }
                    notify(
                        "message.complete",
                        json!({"session_id": session_id.to_string(), "reply": reply}),
                    );
                    let complete =
                        delivery::turn_complete(&sessions, &session_id, turn_started).await;
                    notify("turn.complete", complete);
                    // First-turn title generation (M8): a cheap aux model call
                    // names the session, then emits `session.titled` so the rail
                    // updates live. Detached so it never delays the reply, and
                    // best-effort so a failure only warns. Titled from the whole
                    // opening EXCHANGE: call sessions open with a bare "hey
                    // boss" — only the reply carries the topic.
                    if should_title {
                        let sessions = Arc::clone(&sessions);
                        let sid = session_id.clone();
                        let source = crate::application::session_manager::exchange_snippet(
                            &title_source,
                            &reply,
                        );
                        tokio::spawn(async move {
                            sessions.generate_title(sid, source).await;
                        });
                    }
                    let resp = ok_response(
                        id,
                        json!({"reply": reply, "session_id": session_id.to_string()}),
                    );
                    if let Ok(line) = serde_json::to_string(&resp) {
                        send(line);
                    }
                }
                Err(error) => {
                    let interrupted = matches!(&error, DeaconError::Core(RegentError::Interrupted));
                    // Interruptions are internal control flow; every other turn
                    // failure is shown/spoken to the user, so make it a clear,
                    // actionable sentence instead of a raw provider dump.
                    let mut told = json!({ "session_id": session_id.to_string() });
                    let (event, message) = if interrupted {
                        ("turn.interrupted", error.to_string())
                    } else {
                        let failed = explain(&error.to_string());
                        told["why"] = json!(failed.why);
                        told["about"] = json!(failed.about);
                        ("turn.complete", failed.words)
                    };
                    told["error"] = json!(message);
                    notify(event, told);
                    let resp = err_response(id, -32000, message);
                    if let Ok(line) = serde_json::to_string(&resp) {
                        send(line);
                    }
                }
            }
        });
    }
}

use turn_errors::explain;
pub(crate) use turn_errors::humanize_turn_error;

mod turn_errors;

mod delivery;

#[path = "editor_context.rs"]
mod editor_context;
