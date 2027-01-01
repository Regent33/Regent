//! Boot helpers for the deacon binary: home-dir resolution, legacy-skill
//! retirement, and the cron scheduler loop. Split from main.rs (file-size rule).

use std::path::PathBuf;
use std::sync::Arc;

pub(crate) fn regent_home() -> Result<PathBuf, Box<dyn std::error::Error>> {
    if let Ok(custom) = std::env::var("REGENT_HOME") {
        return Ok(custom.into());
    }
    let home = std::env::var("USERPROFILE").or_else(|_| std::env::var("HOME"))?;
    Ok(PathBuf::from(home).join(".regent"))
}

/// `doc-forge` predated compiled-in skills and was seeded into the user's
/// repository from a root-level asset. `documents` now owns that capability in
/// `regent-skills`; archive only our legacy copy so it cannot keep steering the
/// model toward Python. A user-authored skill of the same name always wins.
pub(crate) fn retire_legacy_skills(skills: &regent_skills::SkillLibrary) {
    match skills.repository().load("doc-forge") {
        Ok(record) if record.meta.created_by == "bundled" => {
            // `archive` moves an on-disk directory. A skill resolved from the
            // BUNDLED set compiled into the binary has no directory to move, so
            // for those this call can only ever fail — and it warned on EVERY
            // boot (16 times in one day) about work that was never possible.
            // There is also nothing to retire in that case: no user copy exists.
            match skills.repository().archive("doc-forge") {
                Ok(()) => tracing::info!(skill = "doc-forge", "retired legacy bundled skill"),
                Err(regent_skills::SkillError::NotFound(_)) => tracing::debug!(
                    skill = "doc-forge",
                    "bundled-only legacy skill — nothing on disk to archive"
                ),
                Err(error) => {
                    tracing::warn!(skill = "doc-forge", %error, "legacy bundled skill archive failed");
                }
            }
        }
        Ok(_) | Err(regent_skills::SkillError::NotFound(_)) => {}
        Err(error) => tracing::warn!(skill = "doc-forge", %error, "legacy skill lookup failed"),
    }
}

/// Spawns the cron scheduler tick loop.
///
/// The runner is wrapped in [`LedgerCronRunner`] so every execution lands in
/// the shared job ledger (W1/W7) — one ledger for all work, not a second one
/// for cron. That also gives cron its overlap guard: a tick that fires while
/// the previous execution is still running is refused rather than stacking.
///
/// The budget and the scheduler's watchdog come from one pair of constants, so
/// the run's own deadline is the one that fires and the ledger records why.
pub(crate) fn spawn_cron(
    cron_repo: &Arc<regent_cron::FsJobRepository>,
    sessions: Arc<regent_deacon::SessionManager>,
    mut config: tokio::sync::watch::Receiver<Arc<regent_deacon::DeaconConfig>>,
) {
    let cron_repo_for_scheduler = Arc::clone(cron_repo);
    let jobs = Arc::new(regent_deacon::ScheduledJobs(Arc::clone(&sessions)));
    let runner = Arc::new(
        regent_jobs::LedgerCronRunner::new(jobs, sessions.jobs())
            .with_budget(regent_jobs::CRON_BUDGET_SECS),
    );
    tokio::spawn(async move {
        let scheduler = Arc::new(regent_cron::Scheduler::new(
            cron_repo_for_scheduler,
            runner,
            regent_cron::SchedulerConfig {
                hard_timeout_secs: regent_jobs::CRON_WATCHDOG_SECS,
                ..regent_cron::SchedulerConfig::default()
            },
        ));
        loop {
            crate::live::next_tick(&mut config).await;
            // Saved by the App or a terminal while this one runs by itself.
            sessions.follow_config();
            if let Err(e) = scheduler.start_due(regent_store::now_epoch()) {
                tracing::warn!(error = %e, "cron tick failed");
            }
        }
    });
}

/// `--keepalive` / REGENT_KEEPALIVE=1: run without a connected client so the
/// cron/board loops keep firing (the mode `regent cron autostart` registers).
pub(crate) fn keepalive_requested() -> bool {
    std::env::args().any(|a| a == "--keepalive")
        || std::env::var("REGENT_KEEPALIVE").is_ok_and(|v| matches!(v.trim(), "1" | "true"))
}

/// Opt-in board dispatcher + HTTP ingress, and the hourly maintenance loops.
pub(crate) async fn spawn_services(
    cfg: &regent_deacon::DeaconConfig,
    store: &Arc<regent_store::Store>,
    live: &crate::live::Live,
    graph: &Arc<regent_graph::GraphMemory>,
    skills: &Arc<regent_skills::SkillLibrary>,
    sessions: &Arc<regent_deacon::SessionManager>,
) -> Result<(), Box<dyn std::error::Error>> {
    // ── Agents on the board (opt-in; off by default) ────────────────────────
    // Autonomous task execution + its token spend is never enabled silently.
    // `regent status` and the like start an engine for one command.
    let one_command = std::env::var_os("REGENT_ONE_COMMAND").is_some() && !keepalive_requested();
    let takes = match one_command {
        true => regent_deacon::Takes::ItsOwn,
        false => regent_deacon::Takes::Due,
    };
    regent_deacon::spawn_board_dispatcher(
        Arc::clone(store),
        Arc::clone(sessions),
        std::env::current_dir()?,
        live.config(),
        takes,
    );
    regent_deacon::spawn_take_up(Arc::clone(sessions), live.config(), takes);

    // ── HTTP listener (opt-in REST ingress; off by default) ──────────────────
    if cfg.http.enabled
        && let Err(error) =
            regent_deacon::spawn_http_listener(Arc::clone(sessions), &cfg.http).await
    {
        tracing::warn!(%error, "http listener not started");
    }

    // ── Maintenance loops (hourly) ────────────────────────────────────────────
    regent_deacon::spawn_ttl_purge(Arc::clone(graph));
    regent_deacon::spawn_pending_expiry(Arc::clone(sessions));
    // Only when the agent can touch the desktop is there anything to stop.
    if regent_tools::infra::computer_use::is_enabled() {
        regent_deacon::spawn_emergency_stop(Arc::clone(sessions));
    }
    regent_deacon::spawn_curator(Arc::clone(skills));
    // SPL P5: the Distiller watches persona-store fill and stages human-gated
    // consolidation proposals (memory.pending) before budgets fail-closed.
    regent_deacon::spawn_distiller(Arc::clone(store), Arc::clone(sessions));
    Ok(())
}

/// The Gatekeeper layer (ADR-047): off by default. Built at boot so the App and
/// CLI can configure, test and bench it; it holds the only HTTP adapter it uses.
pub fn gatekeeper(
    cfg: &regent_deacon::DeaconConfig,
    store: &Arc<regent_store::Store>,
    home: &std::path::Path,
) -> Arc<regent_deacon::application::gatekeeper_runtime::GatekeeperRuntime> {
    Arc::new(
        regent_deacon::application::gatekeeper_runtime::GatekeeperRuntime::new(
            &cfg.gatekeeper,
            Arc::clone(store),
            Arc::new(regent_deacon::infra::gatekeeper_http::ReqwestJsonHttp::new()),
        )
        .with_config_file(home.join("config.yaml")),
    )
}

#[cfg(test)]
mod tests {
    use super::retire_legacy_skills;
    use regent_skills::{FsSkillRepository, SkillLibrary, SkillMeta};
    use std::sync::Arc;

    fn library() -> (tempfile::TempDir, SkillLibrary) {
        let dir = tempfile::tempdir().unwrap();
        let repo = Arc::new(FsSkillRepository::new(dir.path()).unwrap());
        (dir, SkillLibrary::new(repo))
    }

    #[test]
    fn bundled_doc_forge_is_archived() {
        let (_dir, skills) = library();
        let mut meta = SkillMeta::new(
            "doc-forge",
            "Build designed pptx, docx, xlsx, PDF, and CSV files.",
            "bundled",
        );
        meta.version = "0.1.0".into();
        skills
            .repository()
            .save(&meta, "legacy python instructions")
            .unwrap();

        retire_legacy_skills(&skills);

        assert!(
            !skills
                .list()
                .unwrap()
                .iter()
                .any(|summary| summary.name == "doc-forge")
        );
        let archived = skills.repository().list_archived().unwrap();
        assert!(
            archived
                .iter()
                .any(|record| record.body == "legacy python instructions")
        );
    }

    #[test]
    fn user_owned_doc_forge_is_never_replaced() {
        let (_dir, skills) = library();
        let meta = SkillMeta::new(
            "doc-forge",
            "Build designed pptx, docx, xlsx, PDF, and CSV files.",
            "user",
        );
        skills
            .repository()
            .save(&meta, "my custom workflow")
            .unwrap();

        retire_legacy_skills(&skills);

        let current = skills.repository().load("doc-forge").unwrap();
        assert_eq!(current.meta.created_by, "user");
        assert_eq!(current.body, "my custom workflow");
        assert!(skills.repository().list_archived().unwrap().is_empty());
    }
}
