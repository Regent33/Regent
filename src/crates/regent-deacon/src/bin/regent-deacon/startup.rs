//! The first steps of a deacon's run: its home, its log, its credentials.
//! Split from `main.rs` (file-size rule); nothing here may resolve a provider.

use crate::boot::regent_home;
use regent_deacon::DeaconConfig;
use regent_tools::SandboxHost;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tracing_appender::non_blocking::WorkerGuard;

/// Resolves and prepares `$REGENT_HOME`, starts logging and merges `.env`.
/// Returns the home and the log guard, which flushes on drop: hold it for the
/// whole run.
pub(crate) fn prepare() -> Result<(PathBuf, Option<WorkerGuard>), Box<dyn std::error::Error>> {
    prepare_at(regent_home()?)
}

/// [`prepare`] for a home already known.
pub(crate) fn prepare_at(
    home: PathBuf,
) -> Result<(PathBuf, Option<WorkerGuard>), Box<dyn std::error::Error>> {
    regent_kernel::paths::private_home(&home)?;
    // Publish the resolved home so every crate's `$REGENT_HOME`-relative lookup
    // agrees with the one this process actually uses. `regent_home()` FALLS BACK
    // to `~/.regent` without setting the variable, so anything reading the env
    // directly simply failed whenever the parent hadn't set it — silently. That
    // took out the whole `.env` credential path (`key_tool::env_path` returns
    // "REGENT_HOME is not set"): the boot merge below, `run_turn`'s live
    // re-merge, and `manage_keys`/`env_var_status` all no-opped for any deacon
    // spawned without it — a CLI one-shot, the voice server's, this test
    // harness. Idempotent when the parent already set it.
    // SAFETY: single-threaded boot, before any task is spawned.
    unsafe { std::env::set_var("REGENT_HOME", &home) };
    // Base area for agent-generated artifacts (one subfolder per object); the
    // system prompt points the agent here (see session_manager::artifacts_line).
    std::fs::create_dir_all(home.join("artifacts"))?;

    // Logs to stderr (stdout carries the JSON-RPC stream) + a redacted rolling
    // file under $REGENT_HOME/logs/. Guard flushes on drop — hold it for the
    // whole run.
    let log_guard = regent_deacon::init_logging(&home.join("logs"));

    // ── Credentials ───────────────────────────────────────────────────────────
    // Merge `$REGENT_HOME/.env` into the process env BEFORE anything resolves a
    // provider. Only `run_turn` used to do this, so every provider built before
    // the first turn — the cron runner's, and the routing snapshot logged below
    // — saw no keys at all. A fallback chain drops members whose key is missing,
    // so it collapsed to a single provider and the process ran with NO failover
    // while the keys sat in `.env` the whole time ("fallback chain
    // unresolvable; using single provider … has no API key", 20 times in one day
    // on a machine whose .env had both keys). The per-turn re-merge stays: it is
    // what picks up a key saved while the deacon is already running.
    let merged = regent_tools::reload_credentials_from_dotenv();
    if merged > 0 {
        tracing::info!(merged, "merged credentials from .env at boot");
    }
    Ok((home, log_guard))
}

/// The person's own folder.
fn user_home(home: &Path) -> PathBuf {
    (std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")))
        .map(PathBuf::from)
        .or_else(|| home.parent().map(Path::to_path_buf))
        .unwrap_or_default()
}

/// Where Claude Code and Codex keep this person's chats, also when they moved
/// a tool's folder. Nothing is read before they ask for it.
pub(crate) fn chats(home: &Path, store: &Arc<regent_store::Store>) -> regent_import::Importer {
    let moved = |name| std::env::var_os(name).filter(|v| !v.is_empty());
    let places = regent_import::Places::under(&user_home(home)).moved(
        moved("CLAUDE_CONFIG_DIR").map(PathBuf::from),
        moved("CODEX_HOME").map(PathBuf::from),
    );
    regent_import::Importer::new(places, Arc::clone(store))
}

/// Part H: the sandbox every session's commands run in, on by default on
/// every OS. What sandboxes that died without dropping left (a crash, a
/// kill) is swept first, and logged.
pub(crate) async fn sandbox(cfg: &DeaconConfig, home: &Path) -> Arc<SandboxHost> {
    let host = SandboxHost::new(user_home(home), home.to_path_buf(), cfg.sandbox.clone());
    match host.sweep().await {
        Ok(swept) => tracing::info!(swept, "sandbox: swept what crashed sandboxes left"),
        Err(error) => tracing::warn!(%error, "sandbox: the start-up sweep failed"),
    }
    Arc::new(host)
}

/// Leaving waits this long for work on the side: enough to finish a write, not
/// for a model that is still being downloaded or loaded.
const LEAVE: std::time::Duration = std::time::Duration::from_millis(200);

/// Runs the engine, and lets it go at once when it's done.
pub(crate) fn until_done(engine: impl Future<Output = ()>) {
    let runtime = tokio::runtime::Runtime::new().unwrap_or_else(|e| {
        eprintln!("fatal: {e}");
        std::process::exit(1);
    });
    runtime.block_on(engine);
    runtime.shutdown_timeout(LEAVE);
}
