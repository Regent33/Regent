//! A session's tool context: where it runs, whether it is jailed, whether its
//! input is untrusted. Split from `session_ctx.rs` (file-size rule).

use super::super::SessionManager;
use super::super::guest::guest;
use super::env_flag;
use crate::domain::entities::RpcNotification;
use regent_tools::{DenyAll, HeldCalls, ToolContext};
use serde_json::json;
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};

/// Where a session's tools resolve relative paths: its own opened workspace
/// when it has one, else the manager's boot cwd. Sessions without an override
/// (every CLI, platform, and background session) keep the historical behavior
/// exactly — this is the ONE place that choice is made.
pub(super) fn resolve_cwd(default_cwd: &Path, workspace: Option<&Path>) -> PathBuf {
    workspace.unwrap_or(default_cwd).to_path_buf()
}

/// Whether a session's tools are jailed to their cwd. Pure so the security
/// decision is testable on its own (no `SessionManager` needed).
///
/// `workspace_set` is a trigger in its OWN right: a local session is otherwise
/// unsandboxed, and `ToolContext::resolve` then returns any absolute path
/// unchecked. That is only tolerable while the root is a disposable artifacts
/// dir — once the user opens their real repo, an unjailed session puts their
/// home dir, dotfiles, and sibling projects one bad absolute path away.
pub(super) fn should_sandbox(
    external: bool,
    sandbox_env: bool,
    workspace_set: bool,
    unsafe_opt_out: bool,
) -> bool {
    // These two are never opt-out-able. External ingress is untrusted by
    // definition, and a folder the user opened is their real work.
    if external || workspace_set {
        return true;
    }
    // Otherwise jailed by DEFAULT. An unsandboxed context returns any absolute
    // path from `resolve()` unchecked, so a hallucinated or injected path could
    // reach anything on the machine; living in the artifacts folder was only
    // ever a convention about where files land, never containment.
    sandbox_env || !unsafe_opt_out
}

/// Whether the session's INPUT is untrusted — a different question from
/// [`should_sandbox`]. Opening a workspace is deliberately NOT a trigger: the
/// user opening their own repo is still the user. Conflating the two banned the
/// shell and direct memory writes in every session for a day (ADR-042).
pub(super) fn is_untrusted_input(external: bool, sandbox_env: bool) -> bool {
    external || sandbox_env
}

impl SessionManager {
    /// [`Self::tool_context`] for the chat `sid`: a save that waits for the
    /// owner says which chat it came from, and shows up there.
    pub(in super::super) fn tool_context_for(
        &self,
        sid: &Arc<OnceLock<String>>,
        key: Option<&str>,
        approval: Arc<dyn regent_tools::ApprovalHandler>,
        workspace: Option<&Path>,
    ) -> ToolContext {
        let (client, chat) = (self.out_tx.clone(), Arc::clone(sid));
        let told = Arc::new(move || {
            let event = RpcNotification::new("memory.waiting", json!({"session_id": chat.get()}));
            if let Ok(line) = serde_json::to_string(&event) {
                client.send(line).ok();
            }
        });
        let waiting = HeldCalls::new(Arc::clone(&self.store)).for_chat(Arc::clone(sid), told);
        self.tool_context(key, approval, workspace)
            .with_waiting_list(Arc::new(waiting))
    }

    /// Tool context for a session. Keyed sessions are external ingress
    /// (platform webhooks / gateway conversations), so they are always jailed
    /// to the workspace — an unauthorized or injected external turn must not
    /// reach `$REGENT_HOME/.env` or `~/.ssh`. `REGENT_SANDBOX` widens the
    /// jail to local sessions too; it can no longer narrow the external one.
    pub(in super::super) fn tool_context(
        &self,
        key: Option<&str>,
        approval: Arc<dyn regent_tools::ApprovalHandler>,
        workspace: Option<&Path>,
    ) -> ToolContext {
        let external = key.is_some();
        // A platform session gets an area of its own (critic I1); its jail,
        // its outputs and its Create store all follow from this one folder.
        let artifacts = super::super::prompt_lines::artifacts_area(key);
        // Gap T6 spill area for oversized tool results — INSIDE the artifacts
        // subtree, so jailed sessions can still read_file the receipt.
        let scratch = artifacts.join("tool-output");
        // A session that opened a project folder runs THERE, jailed to it.
        // A guest only ever has its own area, and nobody to approve an action.
        let (cwd, approval) = if guest(key) {
            (artifacts.clone(), Arc::new(DenyAll) as _)
        } else {
            (resolve_cwd(&self.cwd, workspace), approval)
        };
        // Sampled ONCE: reading the env twice lets a concurrent mutation land a
        // jailed-but-trusted context out of an explicit REGENT_SANDBOX run.
        let sandbox_env = regent_tools::sandbox_enabled();
        let untrusted = is_untrusted_input(external, sandbox_env);
        let ctx = if should_sandbox(
            external,
            sandbox_env,
            workspace.is_some(),
            env_flag("REGENT_UNSAFE_NO_SANDBOX"),
        ) {
            // The artifacts area is the ONE spot outside the jail a session may
            // write — the system prompt points every artifact/screenshot there,
            // and without this a jailed gateway session dumped them into its
            // cwd (the user saw a `.regent/` folder appear inside the repo).
            // Only the subtree: `$REGENT_HOME/.env` and state.db stay sealed.
            let _ = std::fs::create_dir_all(&artifacts);
            // And what the owner pastes or attaches, staged by `attachment.put`
            // (`dispatcher::attachment_ops::attachments_root`): refused here, a
            // PDF dropped in chat could never be read. A platform session's
            // seal still keeps it to its own area.
            let ctx = ToolContext::new_sandboxed(cwd.clone(), cwd, approval)
                .allow_subtree(artifacts.clone());
            let ctx = if untrusted {
                ctx
            } else {
                let root = crate::application::http_serve::regent_home().join("attachments");
                // The jail needs an existing root to canonicalize, even before the first paste.
                let _ = std::fs::create_dir_all(&root);
                ctx.allow_subtree(root)
            };
            ctx.with_scratch_dir(scratch).with_artifacts_dir(artifacts)
        } else {
            ToolContext::new(cwd, approval)
                .with_scratch_dir(scratch)
                .with_artifacts_dir(artifacts)
        };
        // A save that may come from a page waits for the owner (ADR-051).
        let waiting = HeldCalls::new(Arc::clone(&self.store));
        let ctx = ctx.with_waiting_list(Arc::new(waiting));
        // Marked separately from the jail so the local shell and direct memory
        // writes stay available to ordinary sessions.
        if untrusted { ctx.untrusted() } else { ctx }
    }
}
