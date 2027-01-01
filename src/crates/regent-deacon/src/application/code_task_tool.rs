//! The `code_task` tool — automatic routing into the coding harness (ADR-027).
//!
//! Chat sessions carry this tool so the MODEL routes coding work to the
//! harness (do it → verify → revert-on-fail) instead of freestyle
//! editing — no classifier, no extra model call: the routing decision rides
//! on the turn the model was already making. One session does all of it: a plan
//! that nobody is shown only had the project read twice (ADR-057).

use crate::application::session_manager::{CodeRun, CodeStartResult, SessionManager};
use crate::domain::errors::DeaconError;
use async_trait::async_trait;
use regent_kernel::{RegentError, SessionId, ToolDefinition, tool_error_json};
use regent_tools::{ToolContext, ToolExecutor};
use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock, Weak};

/// The folders a task is at work in. Two in one folder would take back each
/// other's changes; two projects don't meet.
static AT_WORK: Mutex<BTreeSet<PathBuf>> = Mutex::new(BTreeSet::new());

/// One folder, held for the length of a run and freed however the run ends:
/// returned, or dropped at an `.await` by a stopped turn.
struct InFlight(PathBuf);

impl InFlight {
    fn claim(folder: &Path) -> Option<Self> {
        let mut busy = AT_WORK.lock().unwrap_or_else(|e| e.into_inner());
        (busy.insert(folder.to_path_buf())).then(|| Self(folder.to_path_buf()))
    }
}

impl Drop for InFlight {
    fn drop(&mut self) {
        let mut busy = AT_WORK.lock().unwrap_or_else(|e| e.into_inner());
        busy.remove(&self.0);
    }
}

#[must_use]
pub fn definition() -> ToolDefinition {
    ToolDefinition {
        name: "code_task".into(),
        description: "Hand a coding task to a session that reads the code, changes it, runs \
             the repo's tests/build and takes the change back if they stay red. USE THIS for \
             any nontrivial code change, before reading files yourself. Not for one-line \
             edits. Films, designs and documents, 'made from code' too, are never this: see the `create` skill."
            .into(),
        parameters: json!({
            "type": "object",
            "properties": {
                "task": {"type": "string", "description": "Only what the user's last message, which \
                     goes along, doesn't say: your part of it, attached paths, what was said \
                     before."},
                "skill": {"type": "string", "description": "Skill to use; 'ponytail' = \
                     the smallest change."}
            }
        }),
        toolset: "code".into(),
    }
}

/// Drives `code_start` on the live manager. `Weak` so the tool
/// never keeps the manager alive past shutdown.
pub struct CodeTaskTool {
    sessions: Weak<SessionManager>,
    /// The chat it works for, once that exists.
    chat: Arc<OnceLock<String>>,
    /// The chat's last run, if its next one may go on from there.
    last: Mutex<Option<Last>>,
}

struct Last {
    session: SessionId,
    folder: PathBuf,
    /// It is in the session's instructions, so another one needs a new session.
    skill: Option<String>,
}

impl CodeTaskTool {
    #[must_use]
    pub fn new(sessions: Weak<SessionManager>, chat: Arc<OnceLock<String>>) -> Self {
        Self {
            sessions,
            chat,
            last: Mutex::default(),
        }
    }

    /// What this background job was given: nobody writes to it, so its task
    /// goes along where a chat hands over the user's message.
    fn given(&self, sessions: &SessionManager) -> Option<String> {
        let jobs = sessions.jobs();
        let job = jobs.job_for_session(self.chat.get()?)?;
        let job = jobs.find(&job).ok().filter(|job| job.state == "running")?;
        Some(job.task)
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
        let Some(sessions) = self.sessions.upgrade() else {
            return Ok(tool_error_json("deacon is shutting down"));
        };
        let given = self.given(&sessions);
        let in_a_job = given.is_some();
        // What was sent to a job while it works adds to its task.
        let said = match (given, ctx.outside().message()) {
            (Some(given), Some(said)) => Some(format!("{given}\n\n{said}")),
            (given, said) => given.or(said),
        };
        let part = args.get("task").and_then(Value::as_str);
        let Some(task) = whole_task(said.clone(), part) else {
            return Ok(tool_error_json("missing parameter: task"));
        };
        let task = task.as_str();
        let skill = args.get("skill").and_then(Value::as_str);
        let Some(_slot) = InFlight::claim(&ctx.cwd) else {
            return Ok(tool_error_json(
                "a coding task is at work in this folder; start this one when it is done",
            ));
        };
        // The harness runs in the CALLING session's own tree: `ctx.cwd` is that
        // session's resolved workspace (its opened folder, else the deacon's
        // cwd — identical to the old behavior for every non-Desktop caller).
        let from = ctx.outside().asked_by(task);
        // A job stands on the board already.
        if let Some(chat) = self.chat.get().filter(|_| !in_a_job) {
            sessions.work_begun(chat, said.as_deref().unwrap_or(task), from);
        }
        let mut last = self.last.lock().unwrap_or_else(|e| e.into_inner()).take();
        let same = |l: &mut Last| l.folder == ctx.cwd && l.skill.as_deref() == skill;
        let begin = CodeRun::Task {
            chat: self.chat.get().map(String::as_str),
            after: last.take_if(same).map(|last| last.session),
        };
        let done = sessions
            .code_start(task, begin, skill, &[], Some(ctx.cwd.clone()), from)
            .await;
        // Taken back, the files are not what that session believes.
        if let Ok(done) = done.as_ref()
            && !done.reverted
        {
            *self.last.lock().unwrap_or_else(|e| e.into_inner()) = Some(Last {
                session: done.session_id.clone(),
                folder: ctx.cwd.clone(),
                skill: skill.map(str::to_owned),
            });
        }
        Ok(told(done))
    }
}

/// The user's message as they wrote it, and what the chat adds. Typed out again
/// by the model it cost seconds, and lost words on the way.
fn whole_task(message: Option<String>, part: Option<&str>) -> Option<String> {
    let part = part.map(str::trim).filter(|part| !part.is_empty());
    match (message, part) {
        (Some(message), Some(part)) if !message.contains(part) => Some(format!(
            "{message}\n\nFrom the chat that hands this over, on which part of it is yours and \
             what was said before: {part}"
        )),
        (Some(message), _) => Some(message),
        (None, part) => part.map(str::to_owned),
    }
}

fn told(done: Result<CodeStartResult, DeaconError>) -> String {
    match done {
        Ok(outcome) => json!({
            "success": true,
            "report": outcome.report,
            "verify": outcome.verify.as_ref().map(|v| json!({
                "passed": v.passed,
                "summary": v.summary,
            })),
            "fix_attempts": outcome.fix_attempts,
            "reverted": outcome.reverted,
            // Read by `provenance`: the report counts as that one's words.
            "from_outside": outcome.from,
        })
        .to_string(),
        Err(e) => tool_error_json(format!("the coding task failed: {e}")),
    }
}

#[cfg(test)]
mod tests {
    use super::{InFlight, whole_task};
    use std::path::Path;

    /// Blind audit 2026-10-17: a stopped turn drops the tool's future at its
    /// `.await`, so a flag cleared on the line after it stayed set, and every
    /// later `code_task` refused ("already running") until a restart.
    #[tokio::test]
    async fn a_stopped_code_task_frees_its_slot() {
        let mut run = Box::pin(async {
            let _slot = InFlight::claim(Path::new("one")).expect("free at start");
            std::future::pending::<()>().await;
        });
        let stopped = tokio::time::timeout(std::time::Duration::from_millis(20), &mut run).await;
        assert!(stopped.is_err(), "the run was still going");
        drop(run);
        assert!(InFlight::claim(Path::new("one")).is_some(), "free again");
    }

    #[test]
    fn the_users_own_words_go_along_and_the_chat_adds_to_them() {
        let message = || Some("Fix the Login bug".to_owned());
        assert_eq!(whole_task(message(), None), message());
        assert_eq!(
            whole_task(message(), Some("Fix the Login")),
            message(),
            "said twice"
        );
        let both = whole_task(message(), Some("the one in auth.py")).unwrap();
        assert!(both.starts_with("Fix the Login bug\n\n") && both.ends_with("auth.py"));
        assert_eq!(
            whole_task(None, Some("tidy up")).as_deref(),
            Some("tidy up")
        );
        assert_eq!(whole_task(None, Some(" ")), None);
    }

    /// There was one slot for all of Regent, and the second chat was told it
    /// was inside a task that ran in another project (2026-12-28).
    #[test]
    fn two_projects_can_be_worked_on_at_once_but_not_one_twice() {
        let here = InFlight::claim(Path::new("here")).expect("free");
        assert!(InFlight::claim(Path::new("here")).is_none());
        assert!(InFlight::claim(Path::new("there")).is_some());
        drop(here);
        assert!(InFlight::claim(Path::new("here")).is_some());
    }
}
