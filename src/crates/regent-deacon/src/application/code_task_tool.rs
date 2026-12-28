//! The `code_task` tool — automatic routing into the coding harness (ADR-027).
//!
//! Chat sessions carry this tool so the MODEL routes coding work to the
//! plan → execute → verify → revert-on-fail harness instead of freestyle
//! editing — no classifier, no extra model call: the routing decision rides
//! on the turn the model was already making. A re-entrancy flag stops the
//! harness's own execute session from recursing into another code_task.

use crate::application::session_manager::SessionManager;
use async_trait::async_trait;
use regent_kernel::{RegentError, ToolDefinition, tool_error_json};
use regent_tools::{ToolContext, ToolExecutor};
use serde_json::{Value, json};
use std::sync::Weak;
use std::sync::atomic::{AtomicBool, Ordering};

static CODE_TASK_IN_FLIGHT: AtomicBool = AtomicBool::new(false);

/// The one code-task slot, held for the length of a run and freed however
/// the run ends: returned, or dropped at an `.await` by a stopped turn.
struct InFlight;

impl InFlight {
    fn claim() -> Option<Self> {
        (!CODE_TASK_IN_FLIGHT.swap(true, Ordering::SeqCst)).then_some(Self)
    }
}

impl Drop for InFlight {
    fn drop(&mut self) {
        CODE_TASK_IN_FLIGHT.store(false, Ordering::SeqCst);
    }
}

#[must_use]
pub fn definition() -> ToolDefinition {
    ToolDefinition {
        name: "code_task".into(),
        description: "Run a coding task through the coding harness: plan (read-only) → \
             execute → verify with the repo's tests/build → revert on failure. USE THIS for \
             any nontrivial code change — direct edits skip verification and can't roll \
             back. Skip for trivial one-liners or an explicit raw-edit ask. Films, designs and \
             documents, 'made from code' too, are never this: see the `create` skill."
            .into(),
        parameters: json!({
            "type": "object",
            "properties": {
                "task": {"type": "string", "description": "The user's request in full, with any context."},
                "skill": {"type": "string", "description": "Optional skill name; \
                     'ponytail' = minimal-diff work."}
            },
            "required": ["task"]
        }),
        toolset: "code".into(),
    }
}

/// Drives `code_plan` + `code_start` on the live manager. `Weak` so the tool
/// never keeps the manager alive past shutdown.
pub struct CodeTaskTool {
    sessions: Weak<SessionManager>,
}

impl CodeTaskTool {
    #[must_use]
    pub fn new(sessions: Weak<SessionManager>) -> Self {
        Self { sessions }
    }
}

#[async_trait]
impl ToolExecutor for CodeTaskTool {
    async fn execute(&self, args: Value, ctx: &ToolContext) -> Result<String, RegentError> {
        // The harness plans and executes in a fresh session with a local shell;
        // an externally-triggered session must not reach one through it.
        if ctx.is_untrusted() {
            return Ok(tool_error_json(
                "code_task is unavailable in this externally-triggered session: the turn \
                 came from outside the user, and the coding harness runs a local shell. Ask \
                 the user to run the change from their own Regent session.",
            ));
        }
        let Some(task) = args.get("task").and_then(Value::as_str) else {
            return Ok(tool_error_json("missing required parameter: task"));
        };
        let skill = args.get("skill").and_then(Value::as_str);
        let Some(sessions) = self.sessions.upgrade() else {
            return Ok(tool_error_json("deacon is shutting down"));
        };
        let Some(_slot) = InFlight::claim() else {
            return Ok(tool_error_json(
                "a code task is already running — you are inside it; finish it directly",
            ));
        };
        // The harness runs in the CALLING session's own tree: `ctx.cwd` is that
        // session's resolved workspace (its opened folder, else the deacon's
        // cwd — identical to the old behavior for every non-Desktop caller).
        let from = ctx.outside().asked_by(task);
        Ok(run(&sessions, task, skill, ctx.cwd.clone(), from).await)
    }
}

async fn run(
    sessions: &SessionManager,
    task: &str,
    skill: Option<&str>,
    workspace: std::path::PathBuf,
    from: Option<&'static str>,
) -> String {
    let (_plan_sid, plan) = match sessions
        .code_plan(task, skill, Some(workspace.clone()), from)
        .await
    {
        Ok(v) => v,
        Err(e) => return tool_error_json(format!("code.plan failed: {e}")),
    };
    match sessions
        .code_start(task, &plan, skill, &[], Some(workspace), from)
        .await
    {
        Ok(outcome) => json!({
            "success": true,
            "plan": plan,
            "report": outcome.report,
            "verify": outcome.verify.as_ref().map(|v| json!({
                "passed": v.passed,
                "summary": v.summary,
            })),
            "fix_attempts": outcome.fix_attempts,
            "reverted": outcome.reverted,
        })
        .to_string(),
        Err(e) => tool_error_json(format!("code.start failed: {e}")),
    }
}

#[cfg(test)]
mod tests {
    use super::InFlight;

    /// Blind audit 2026-10-17: a stopped turn drops the tool's future at its
    /// `.await`, so a flag cleared on the line after it stayed set, and every
    /// later `code_task` refused ("already running") until a restart.
    #[tokio::test]
    async fn a_stopped_code_task_frees_its_slot() {
        let mut run = Box::pin(async {
            let _slot = InFlight::claim().expect("free at start");
            std::future::pending::<()>().await;
        });
        let stopped = tokio::time::timeout(std::time::Duration::from_millis(20), &mut run).await;
        assert!(stopped.is_err(), "the run was still going");
        drop(run);
        assert!(InFlight::claim().is_some(), "the slot is free again");
    }
}
