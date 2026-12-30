//! `/rollback`: a chat's files as they were before its last turn. Each file
//! is copied before the turn's first write to it, the way a background job's
//! are (`JobFiles`), under `$REGENT_HOME/jobs/chat/<session>/<turn>/`.
//!
//! Known ceiling, as for jobs: the file tools' writes are kept, and files a
//! terminal command deletes by name, not what else it changed.

use super::SessionManager;
use super::job_hook::{inside, touched_paths};
use crate::application::job_files::{FileChange, JobFiles};
use crate::domain::errors::DeaconError;
use regent_kernel::SessionId;
use regent_tools::DispatchHook;
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

/// Copies older than this are deleted when a chat next writes a file.
const KEEP_FOR: Duration = Duration::from_secs(14 * 24 * 60 * 60);

#[derive(Default)]
pub(super) struct TurnFiles {
    turns: Mutex<HashMap<String, Turn>>,
    /// A coding session, and the chat whose turn its writes belong to.
    works_for: Mutex<HashMap<String, String>>,
}

struct Turn {
    /// Where the session works; files outside it are never copied.
    root: PathBuf,
    chats: PathBuf,
    /// `<session>/<turn>`, which names the folder of copies.
    id: String,
    copied: HashSet<PathBuf>,
}

impl TurnFiles {
    fn begin(&self, session: &SessionId, root: PathBuf, chats: PathBuf) {
        let id = format!("{session}/{:013}", now_millis());
        let copied = HashSet::new();
        if let Ok(mut turns) = self.turns.lock() {
            turns.insert(
                session.to_string(),
                Turn {
                    root,
                    chats,
                    id,
                    copied,
                },
            );
        }
    }

    /// What `work` writes from here on, `chat` can put back: it said "nothing
    /// to put back" right after a coding task (blind test, 2026-12-30).
    pub(super) fn work_is_for(&self, work: &SessionId, chat: &str) {
        if let Ok(mut works_for) = self.works_for.lock() {
            works_for.insert(work.to_string(), chat.to_owned());
        }
    }

    fn before_write(&self, session: &str, tool: &str, args: &Value) {
        let chat = self.works_for.lock().ok();
        let chat = chat.and_then(|works_for| works_for.get(session).cloned());
        let Ok(mut turns) = self.turns.lock() else {
            return;
        };
        let Some(turn) = turns.get_mut(chat.as_deref().unwrap_or(session)) else {
            return;
        };
        let paths = touched_paths(tool, args, &turn.root);
        if turn.copied.is_empty() && !paths.is_empty() {
            forget_old(&turn.chats);
        }
        let files = JobFiles::new(&turn.chats, &turn.id);
        for path in paths {
            if inside(&turn.root, &path)
                && turn.copied.insert(path.clone())
                && let Err(error) = files.capture(&path)
            {
                tracing::warn!(%error, path = %path.display(), "no copy kept for /rollback");
            }
        }
    }
}

fn now_millis() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_millis())
}

fn forget_old(chats: &Path) {
    let old = |path: &Path| {
        let changed = std::fs::metadata(path).and_then(|m| m.modified()).ok();
        changed.is_some_and(|at| at.elapsed().is_ok_and(|age| age > KEEP_FOR))
    };
    for chat in std::fs::read_dir(chats).into_iter().flatten().flatten() {
        if old(&chat.path()) {
            std::fs::remove_dir_all(chat.path()).ok();
        }
    }
}

/// Copies what a write tool is about to change, in the session's open turn.
pub(super) struct TurnFilesHook {
    pub(super) session: Arc<OnceLock<String>>,
    pub(super) files: Arc<TurnFiles>,
}

impl DispatchHook for TurnFilesHook {
    fn before_dispatch(&self, tool: &str, args: &Value) {
        if let Some(session) = self.session.get() {
            self.files.before_write(session, tool, args);
        }
    }

    fn after_dispatch(&self, _tool: &str, _result: &str) {}
}

impl SessionManager {
    fn chat_files(&self) -> PathBuf {
        self.jobs_dir().join("chat")
    }

    /// A message from the owner starts a turn: copies from here on are its.
    pub async fn begin_turn_files(&self, session_id: &SessionId) {
        let Some(workspace) = self
            .entries
            .lock()
            .await
            .get(session_id)
            .map(|e| e.workspace.clone())
        else {
            return;
        };
        let root = workspace.unwrap_or_else(|| self.cwd.clone());
        let files = &self.live_turns.files;
        files.begin(session_id, root, self.chat_files());
    }

    /// The last turn that changed files and hasn't been rolled back, with what
    /// it changed.
    fn last_changed(&self, session_id: &SessionId) -> Option<(JobFiles, Vec<FileChange>)> {
        let chat = self.chat_files().join(session_id.as_str());
        let turns = std::fs::read_dir(&chat).ok()?.flatten();
        let mut names: Vec<_> = turns.map(|t| t.file_name()).collect();
        names.sort();
        names.into_iter().rev().find_map(|name| {
            let files = JobFiles::new(&chat, name.to_str()?);
            let mut changes = files.diff();
            changes.retain(|c| c.change != "unchanged");
            (!files.undone() && !changes.is_empty()).then_some((files, changes))
        })
    }

    /// The files `/rollback` would put back; empty when there are none.
    pub async fn turn_changes(
        &self,
        session_id: &SessionId,
    ) -> Result<Vec<FileChange>, DeaconError> {
        self.known(session_id).await?;
        let last = self.last_changed(session_id);
        Ok(last.map(|(_, changes)| changes).unwrap_or_default())
    }

    /// Puts them back. Asked again, it goes one turn further back.
    pub async fn roll_back(
        &self,
        session_id: &SessionId,
    ) -> Result<Result<Vec<FileChange>, String>, DeaconError> {
        let agent = self.known(session_id).await?;
        // Held to the end: a turn mustn't write while its files go back.
        let Ok(_agent) = agent.try_lock() else {
            return Ok(Err("a turn is running; stop it first".to_owned()));
        };
        Ok(match self.last_changed(session_id) {
            Some((files, _)) => files.undo(),
            None => Err("no file changes from this chat to put back".to_owned()),
        })
    }

    /// Deletes the copies with their chat.
    pub(super) fn forget_turn_files(&self, session_id: &SessionId) {
        std::fs::remove_dir_all(self.chat_files().join(session_id.as_str())).ok();
    }
}
