//! Coding-harness session flows: `code.plan` (read-only → PLAN) and `code.start`
//! (snapshot → execute the approved plan → verify → revert-on-fail). Split from
//! `mod.rs` to keep that file on generic session lifecycle. Reuses the existing
//! session turn path, so the execute turn streams + approves like any other.

use super::SessionManager;
use super::lifecycle::SessionKind;
use crate::domain::errors::DeaconError;
use regent_code::{Checkpoint, Verifier};
use regent_kernel::SessionId;
use std::path::PathBuf;
use std::sync::{Arc, OnceLock};

/// Result of `code.start`: the execute phase's report, the verify outcome (when
/// a lane was detected), how many fix turns ran after a red verify, and whether
/// the working tree was reverted.
pub struct CodeStartResult {
    pub session_id: SessionId,
    pub report: String,
    pub verify: Option<regent_code::VerifyOutcome>,
    pub fix_attempts: u32,
    pub reverted: bool,
    /// What the run read from outside, if anything: its report may repeat it.
    pub from: Option<&'static str>,
}

/// Gap H4: bounded fix turns after a red verify before the revert backstop.
const MAX_FIX_ATTEMPTS: u32 = 2;

impl SessionManager {
    /// `code.plan` — a read-only session researches the task and returns a PLAN.
    /// Plan-mode strips the catalog to read-only tools, so the turn cannot edit.
    /// `skill` names a library skill (bundled or on disk) whose body is appended
    /// to the session's system prompt at build; unknown names error out.
    /// `from`: what may have asked for the task, when it wasn't the user.
    pub async fn code_plan(
        &self,
        task: &str,
        skill: Option<&str>,
        workspace: Option<PathBuf>,
        from: Option<&'static str>,
    ) -> Result<(SessionId, String), DeaconError> {
        let session_id = self
            .create_session_keyed(None, SessionKind::CodePlan, skill, workspace)
            .await?;
        // Announce the plan session so a chat that routed here via code_task
        // can follow its read-only exploration live (same contract as
        // `code.started` below).
        self.emit_event(
            "code.planning",
            serde_json::json!({"session_id": session_id.to_string()}),
        );
        if let Some(from) = from {
            self.heard(&session_id, from, task).await;
        }
        let plan = self
            .run_turn(&session_id, &regent_code::plan_prompt(task))
            .await?;
        Ok((session_id, plan))
    }

    /// `code.start` — snapshot the tree, run the approved plan (the existing
    /// approval/streaming/interrupt path applies), verify
    /// with the repo's detected lane, and revert to the snapshot on failure.
    /// Outside a git repo the snapshot is `None` and revert degrades to
    /// report-only (the failure is still surfaced, never silently kept).
    /// `review_skills` (Wave 3e) names review skills (`code-reviewer`,
    /// `secure-code-guardian`, or any library skill) each run as a read-only
    /// phase over the resulting diff; findings append to the report.
    /// Without a `plan`, nobody was shown one: a chat handed the task over, and
    /// the run looks for itself and goes on to the end (ADR-057).
    pub async fn code_start(
        &self,
        task: &str,
        plan: Option<&str>,
        skill: Option<&str>,
        review_skills: &[String],
        workspace: Option<PathBuf>,
        from: Option<&'static str>,
    ) -> Result<CodeStartResult, DeaconError> {
        // Snapshot/verify/diff/revert all act on the tree this run edits: the
        // caller's opened workspace when it has one, else the deacon's cwd.
        let cwd = workspace.clone().unwrap_or_else(|| self.cwd.clone());
        let (kind, asked) = match plan {
            Some(plan) => (
                SessionKind::CodeExecute,
                regent_code::execute_prompt(task, plan),
            ),
            None => (SessionKind::CodeTask, regent_code::task_prompt(task)),
        };
        let session_id = self
            .create_session_keyed(None, kind, skill, workspace.clone())
            .await?;
        // Its git runs in the run's own sandbox (sandbox critic r2 CR3).
        let sandbox = self.session_sandbox(&session_id).await;
        let mut checkpoint = regent_code::GitCheckpoint::new(cwd.clone());
        if let Some(sandbox) = sandbox.clone() {
            checkpoint = checkpoint.with_sandbox(sandbox);
        }
        let snapshot = checkpoint.snapshot().await.map_err(DeaconError::Core)?;
        // Announce the run session BEFORE the (minutes-long) execute turn: the
        // client planned in a different, read-only session, and without this id
        // its Stop / approval / streaming bindings all target the wrong one.
        self.emit_event(
            "code.started",
            serde_json::json!({"session_id": session_id.to_string()}),
        );
        if let Some(from) = from {
            self.heard(&session_id, from, plan.unwrap_or(task)).await;
        }
        let mut report = self.run_turn(&session_id, &asked).await?;

        // Gap H4: a red verify feeds its failure output back into the SAME
        // session for a bounded fix turn (the session's context holds what it
        // just did); the pre-execute snapshot still backstops the whole run.
        let verifier = self.code_verifier(&session_id).await?;
        // `Err` = the tests could not be run here: no verdict, nothing undone.
        let (mut verify, mut unchecked) = match verifier.verify(&cwd).await {
            Ok(verify) => (verify, None),
            Err(why) => (None, Some(why)),
        };
        let mut fix_attempts = 0;
        loop {
            if let Some(outcome) = &verify {
                self.emit_event(
                    "code.verify",
                    serde_json::json!({
                        "session_id": session_id.to_string(),
                        "passed": outcome.passed,
                        "summary": outcome.summary,
                        "fix_attempts": fix_attempts,
                    }),
                );
            }
            match &verify {
                Some(outcome) if !outcome.passed && fix_attempts < MAX_FIX_ATTEMPTS => {}
                _ => break,
            }
            fix_attempts += 1;
            let summary = verify
                .as_ref()
                .map(|o| o.summary.clone())
                .unwrap_or_default();
            tracing::info!(fix_attempts, "verify red — running a fix turn");
            report = self
                .run_turn(&session_id, &regent_code::fix_prompt(&summary))
                .await?;
            match verifier.verify(&cwd).await {
                Ok(again) => verify = again,
                Err(why) => {
                    // The red verdict stands: nothing has shown a fix.
                    unchecked = Some(why);
                    break;
                }
            }
        }
        if let Some(why) = unchecked {
            tracing::warn!(session = %session_id, %why, "the tests could not be run");
            report.push_str(&format!("\n\nNot checked: the tests weren't run. {why}"));
        }

        let reverted = match &verify {
            Some(outcome) if !outcome.passed => match &snapshot {
                Some(id) => {
                    checkpoint.restore(id).await.map_err(DeaconError::Core)?;
                    // The backtracking moment, live: the tree is back at the
                    // pre-task snapshot.
                    self.emit_event(
                        "code.reverted",
                        serde_json::json!({"session_id": session_id.to_string()}),
                    );
                    true
                }
                None => false,
            },
            _ => false,
        };

        // Wave 3e: optional review phases — a read-only session wearing the
        // named review skill judges the surviving diff; findings append to
        // the report. Nothing to review after a revert.
        if !review_skills.is_empty() && !reverted {
            match regent_code::git_diff(&cwd, sandbox.as_deref()).await {
                Some(diff) if !diff.trim().is_empty() => {
                    for name in review_skills {
                        let findings = self
                            .run_review_phase(name, task, &diff, workspace.clone())
                            .await?;
                        report.push_str(&format!("\n\n## Review — {name}\n{findings}"));
                    }
                }
                _ => report.push_str("\n\n(review skipped — no diff to review)"),
            }
        }

        let from = match self.agent_of(&session_id).await {
            Some(agent) => agent.lock().await.has_read().1,
            None => Some("another task"),
        };
        Ok(CodeStartResult {
            from,
            session_id,
            report,
            verify,
            fix_attempts,
            reverted,
        })
    }

    /// What runs the project's tests after a turn: the terminal of the session
    /// that did the work, so its sandbox and none of Regent's keys. It knows
    /// what that session read: a page may be behind the tests.
    async fn code_verifier(
        &self,
        session_id: &SessionId,
    ) -> Result<regent_code::VerifyRunner, DeaconError> {
        let terminal = self
            .terminal_backend(&Arc::new(OnceLock::from(session_id.to_string())))
            .map_err(DeaconError::Core)?;
        let agent = self.agent_of(session_id).await;
        let agent = agent.ok_or_else(|| DeaconError::SessionNotFound(session_id.to_string()))?;
        let ctx = agent.lock().await.context();
        Ok(regent_code::VerifyRunner::new(terminal, ctx))
    }

    /// One read-only review turn: a `CodePlan`-kind session (write tools
    /// physically absent) wearing `skill` reviews the diff.
    async fn run_review_phase(
        &self,
        skill: &str,
        task: &str,
        diff: &str,
        workspace: Option<PathBuf>,
    ) -> Result<String, DeaconError> {
        // The reviewer reads surrounding files for context, so it must sit in
        // the same tree the diff came from.
        let session_id = self
            .create_session_keyed(None, SessionKind::CodePlan, Some(skill), workspace)
            .await?;
        self.run_turn(
            &session_id,
            &format!(
                "Review the changes just made for the task below, following your active \
                 skill's instructions. Judge the DIFF (you may read surrounding files for \
                 context). Report your findings as your reply.\n\nTask: {task}\n\nDiff:\n{diff}"
            ),
        )
        .await
    }
}
