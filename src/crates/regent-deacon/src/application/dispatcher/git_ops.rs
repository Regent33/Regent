//! `git.*` — status/diff/commit/push for a session's workspace, backing the
//! Desktop coding panel's Commit / Commit+Push / Push buttons. Thin wrappers:
//! all git behavior (and its tests) lives in `regent_code::git_ops`.
//!
//! Error codes follow `code_ops`, not `artifacts_ops`: -32602 for bad INPUT
//! (missing session_id/message, unknown session), -32000 for a git EXECUTION
//! failure carrying git's own stderr — not-a-repo, nothing-to-commit, no
//! upstream, auth, network. Those aren't client mistakes, and the fix is in
//! git's own wording.
//!
//! Status, diff and commit run in the session's sandbox when it has one
//! (sandbox critic r2 CR3); push signs in as the owner, so it stays on the
//! host.
//!
//! Each answers from a task of its own: requests are read one at a time, and
//! git, or the sandbox made for a folder's first one, can take seconds to
//! minutes. Awaited in line, opening a big folder froze the whole App.

use super::Dispatcher;
use crate::application::session_manager::SessionManager;
use crate::domain::entities::{RpcRequest, err_response, ok_response};
use regent_kernel::SessionId;
use regent_sandbox::Wrap;
use serde_json::{Value, json};
use std::path::PathBuf;
use std::sync::Arc;

/// The result, or an error's code and message.
type Answer = Result<Value, (i32, String)>;

fn failed(why: impl std::fmt::Display) -> (i32, String) {
    (-32000, why.to_string())
}

impl Dispatcher {
    /// `git.status { session_id }` → branch/upstream/ahead/behind + changed paths.
    /// `git.diff { session_id }` → the working tree against HEAD, new files too.
    /// `git.commit { session_id, message }` → `{sha}`. Stages everything first.
    /// `git.push { session_id }` → `{ok, summary}`.
    pub(super) fn git_request(&self, req: RpcRequest) {
        let (sessions, out_tx) = (Arc::clone(&self.sessions), self.out_tx.clone());
        tokio::spawn(async move {
            let answer = match req.method.as_str() {
                "git.status" => status(&sessions, &req).await,
                "git.diff" => diff(&sessions, &req).await,
                "git.commit" => commit(&sessions, &req).await,
                _ => push(&sessions, &req).await,
            };
            let reply = match answer {
                Ok(value) => ok_response(req.id, value),
                Err((code, message)) => err_response(req.id, code, message),
            };
            if let Ok(line) = serde_json::to_string(&reply) {
                out_tx.send(line).ok();
            }
        });
    }
}

async fn status(sessions: &SessionManager, req: &RpcRequest) -> Answer {
    let (root, sandbox) = sandboxed_workspace(sessions, req).await?;
    let status = regent_code::git_status(&root, sandbox.as_deref())
        .await
        .map_err(failed)?;
    Ok(json!({
        "is_repo": status.is_repo,
        "branch": status.branch,
        "upstream": status.upstream,
        "ahead": status.ahead,
        "behind": status.behind,
        "prefix": status.prefix,
        "dirty": status.dirty(),
        "entries": status.entries.iter().map(|e| json!({
            "path": e.path, "status": e.status, "staged": e.staged,
        })).collect::<Vec<_>>(),
    }))
}

async fn diff(sessions: &SessionManager, req: &RpcRequest) -> Answer {
    let (root, sandbox) = sandboxed_workspace(sessions, req).await?;
    let diff = regent_code::git_changes(&root, sandbox.as_deref()).await;
    Ok(json!({"is_repo": diff.is_some(), "diff": diff.unwrap_or_default()}))
}

async fn commit(sessions: &SessionManager, req: &RpcRequest) -> Answer {
    let message = req.params.get("message").and_then(Value::as_str);
    let message = message.map(str::trim).unwrap_or_default();
    if message.is_empty() {
        return Err((-32602, "missing commit message".to_owned()));
    }
    let (root, sandbox) = sandboxed_workspace(sessions, req).await?;
    let sha = regent_code::git_commit(&root, message, sandbox.as_deref()).await;
    Ok(json!({"sha": sha.map_err(failed)?}))
}

async fn push(sessions: &SessionManager, req: &RpcRequest) -> Answer {
    let (_, root) = workspace(sessions, req).await?;
    let summary = regent_code::git_push(&root).await.map_err(failed)?;
    Ok(json!({"ok": true, "summary": summary}))
}

/// [`workspace`] and the session's sandbox for git, if any.
async fn sandboxed_workspace(
    sessions: &SessionManager,
    req: &RpcRequest,
) -> Result<(PathBuf, Option<Arc<dyn Wrap>>), (i32, String)> {
    let (sid, root) = workspace(sessions, req).await?;
    Ok((root, sessions.session_sandbox(&sid).await))
}

/// The session and its workspace root, or -32602 when `session_id` is missing
/// or names a session that isn't live.
async fn workspace(
    sessions: &SessionManager,
    req: &RpcRequest,
) -> Result<(SessionId, PathBuf), (i32, String)> {
    let refused = |why: &str| (-32602, why.to_owned());
    let raw = req.params.get("session_id").and_then(Value::as_str);
    let sid = SessionId::from_string(raw.ok_or_else(|| refused("missing session_id"))?);
    let root = sessions.workspace_root(&sid).await;
    Ok((sid, root.ok_or_else(|| refused("unknown session"))?))
}

/// Validate a client-supplied workspace path for `session.create`: it must
/// exist and be a directory. Rejecting up front beats creating a session whose
/// every later file/git call fails against a path that was never there.
pub(super) fn resolve_workspace_path(raw: &str) -> Result<PathBuf, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("workspace must not be empty".to_owned());
    }
    let path = PathBuf::from(trimmed);
    if !path.is_dir() {
        return Err(format!("workspace is not a directory: {trimmed}"));
    }
    path.canonicalize()
        .map_err(|e| format!("workspace could not be resolved: {e}"))
}

#[cfg(test)]
#[path = "git_ops_tests.rs"]
mod tests;
