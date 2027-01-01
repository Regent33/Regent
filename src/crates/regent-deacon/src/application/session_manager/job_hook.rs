//! A background worker's tool calls, written to its job row (workers T1).
//!
//! The ledger is what every surface and the model read about a running job.
//! This hook is attached to background sessions
//! only, and gives the row its step count, its last activity, and the files
//! the worker wrote. `record_artifact` had no caller before this, so every job
//! reported "artifact_produced = no", even the one that wrote 35 files.

use crate::domain::contracts::OutboundTx;
use crate::domain::entities::RpcNotification;
use regent_jobs::JobLedger;
use regent_tools::DispatchHook;
use serde_json::{Value, json};
use std::collections::{HashSet, VecDeque};
use std::path::{Component, Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

/// At most one ledger write (and one `job.progress`) per this interval. A
/// deferred flush carries the newest state, so a long call is never hidden
/// behind the one before it.
const WRITE_EVERY: Duration = Duration::from_secs(2);

/// The tools whose successful call is a file the job produced.
const WRITE_TOOLS: &[&str] = &["write_file", "file_edit", "apply_patch"];

pub(super) struct JobHook(Arc<Inner>);

struct Inner {
    session: Arc<OnceLock<String>>,
    jobs: Arc<JobLedger>,
    /// The worker's cwd, which relative tool paths resolve against.
    root: PathBuf,
    /// `$REGENT_HOME/jobs`: where pre-images for undo are kept (T5.2).
    jobs_dir: PathBuf,
    out_tx: OutboundTx,
    state: Mutex<State>,
}

#[derive(Default)]
struct State {
    /// Looked up once from the ledger: the row points at this session.
    job: Option<String>,
    step: i64,
    activity: String,
    written_at: Option<Instant>,
    flush_scheduled: bool,
    /// Paths each write call targets, popped by its `after_dispatch`.
    // ponytail: FIFO per tool name; two parallel writes of the same tool
    // that fail out of order could swap which path is recorded.
    pending: VecDeque<(String, Vec<PathBuf>)>,
    recorded: HashSet<PathBuf>,
    /// Paths whose pre-image is already kept: only the first write counts.
    captured: HashSet<PathBuf>,
}

impl JobHook {
    pub(super) fn new(
        session: Arc<OnceLock<String>>,
        jobs: Arc<JobLedger>,
        root: PathBuf,
        jobs_dir: PathBuf,
        out_tx: OutboundTx,
    ) -> Self {
        Self(Arc::new(Inner {
            session,
            jobs,
            root,
            jobs_dir,
            out_tx,
            state: Mutex::default(),
        }))
    }
}

/// Inside the worker's folder, with no `..` to climb out of it. Only those
/// files get a pre-image: anything else is refused by the jail anyway, and a
/// copy of it must not land in Regent's home.
pub(super) fn inside(root: &Path, path: &Path) -> bool {
    path.starts_with(root) && !path.components().any(|c| c == Component::ParentDir)
}

impl Inner {
    fn job_id(&self, state: &mut State) -> Option<String> {
        if state.job.is_none() {
            state.job = self.jobs.job_for_session(self.session.get()?);
            // Taken up after Regent was closed, it counts on.
            let job = state.job.as_deref().map(|id| self.jobs.find(id));
            state.step = job.and_then(Result::ok).map_or(0, |job| job.step);
        }
        state.job.clone()
    }

    /// Writes the current step and activity, and tells the client.
    fn flush(&self, state: &mut State) {
        let Some(job) = state.job.clone() else { return };
        state.written_at = Some(Instant::now());
        self.jobs.progress(&job, state.step, &state.activity);
        let event = RpcNotification::new(
            "job.progress",
            json!({ "job_id": job, "step": state.step, "last_activity": state.activity }),
        );
        if let Ok(line) = serde_json::to_string(&event) {
            self.out_tx.send(line).ok();
        }
    }
}

/// `write_file src/play.tsx`, `terminal npm run build`: the tool and its
/// target, one line, short enough for a card.
pub(crate) fn describe(tool: &str, args: &Value) -> String {
    let target = ["path", "file_path", "command", "url", "query"]
        .iter()
        .find_map(|key| args.get(*key).and_then(Value::as_str))
        .and_then(|text| text.lines().next())
        .unwrap_or_default();
    let line = format!("{tool} {target}");
    let mut short: String = line.trim().chars().take(80).collect();
    if short.len() < line.trim().len() {
        short.push('…');
    }
    short
}

/// Patch sections that produce a file; a deleted one also needs a pre-image.
const PRODUCES: &[&str] = &["*** Add File:", "*** Update File:"];
const TOUCHES: &[&str] = &["*** Add File:", "*** Update File:", "*** Delete File:"];

/// The files a write call targets (patch sections named by `markers`),
/// resolved against the worker's cwd.
pub(super) fn written_paths(
    tool: &str,
    args: &Value,
    root: &Path,
    markers: &[&str],
) -> Vec<PathBuf> {
    let raw: Vec<&str> = match tool {
        "write_file" | "file_edit" => args
            .get("path")
            .and_then(Value::as_str)
            .into_iter()
            .collect(),
        "apply_patch" => args
            .get("patch")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .lines()
            .filter_map(|line| markers.iter().find_map(|m| line.strip_prefix(m)))
            .map(str::trim)
            .collect(),
        _ => Vec::new(),
    };
    raw.into_iter().map(|path| root.join(path)).collect()
}

/// Every file a call is about to change or delete.
pub(super) fn touched_paths(tool: &str, args: &Value, root: &Path) -> Vec<PathBuf> {
    match tool {
        "terminal" => regent_tools::files_deleted(args, root),
        _ => written_paths(tool, args, root, TOUCHES),
    }
}

impl Inner {
    /// Keeps each file's bytes before the job's first write to it (T5.2).
    fn capture(&self, state: &mut State, job: &str, tool: &str, args: &Value) {
        let files = crate::application::job_files::JobFiles::new(&self.jobs_dir, job);
        for path in touched_paths(tool, args, &self.root) {
            if inside(&self.root, &path)
                && state.captured.insert(path.clone())
                && let Err(error) = files.capture(&path)
            {
                tracing::warn!(%error, job, path = %path.display(), "pre-image not kept");
            }
        }
    }
}

impl DispatchHook for JobHook {
    fn before_dispatch(&self, tool: &str, args: &Value) {
        let inner = &self.0;
        let Ok(mut state) = inner.state.lock() else {
            return;
        };
        let Some(job) = inner.job_id(&mut state) else {
            return;
        };
        state.step += 1;
        state.activity = describe(tool, args);
        inner.capture(&mut state, &job, tool, args);
        if WRITE_TOOLS.contains(&tool) {
            let paths = written_paths(tool, args, &inner.root, PRODUCES);
            state.pending.push_back((tool.to_owned(), paths));
        }
        let wait = state.written_at.map_or(Duration::ZERO, |at| {
            WRITE_EVERY.saturating_sub(at.elapsed())
        });
        if wait.is_zero() {
            inner.flush(&mut state);
        } else if !state.flush_scheduled
            && let Ok(runtime) = tokio::runtime::Handle::try_current()
        {
            state.flush_scheduled = true;
            let inner = Arc::clone(inner);
            runtime.spawn(async move {
                tokio::time::sleep(wait).await;
                if let Ok(mut state) = inner.state.lock() {
                    state.flush_scheduled = false;
                    inner.flush(&mut state);
                }
            });
        }
    }

    fn after_dispatch(&self, tool: &str, result: &str) {
        if !WRITE_TOOLS.contains(&tool) {
            return;
        }
        let inner = &self.0;
        let Ok(mut state) = inner.state.lock() else {
            return;
        };
        let Some(at) = state.pending.iter().position(|(name, _)| name == tool) else {
            return;
        };
        let (_, paths) = state.pending.remove(at).unwrap_or_default();
        let failed = serde_json::from_str::<Value>(result).is_ok_and(|v| v.get("error").is_some());
        let Some(job) = state.job.clone().filter(|_| !failed) else {
            return;
        };
        for path in paths {
            if state.recorded.insert(path.clone()) {
                inner
                    .jobs
                    .record_artifact(&job, &path.display().to_string());
            }
        }
    }
}

#[cfg(test)]
#[path = "tests/job_hook.rs"]
mod tests;
