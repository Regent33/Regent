//! Background loops spawned at boot by the composition root. Each is a
//! self-contained `tokio::spawn` extracted from the bin so the composition
//! root stays linear wiring. (The board dispatcher loop lives in its own
//! `board_dispatch` module; the cron loop stays in the bin, coupled to the
//! cron repository the JSON-RPC dispatcher also holds.)

use crate::application::session_manager::SessionManager;
use regent_graph::GraphMemory;
use regent_skills::{CurationAction, CuratorConfig, SkillLibrary, curate, plan_curation};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

const HOURLY: u64 = 3_600;
const CURATOR_INTERVAL: u64 = 6 * HOURLY;

/// Periodic skill curation (the inactivity-curator analog): every
/// `CURATOR_INTERVAL`, transition stale agent-created skills toward archived
/// over usage telemetry. Deterministic + idempotent; pinned/user skills are
/// exempt. The first pass waits one interval so short CLI sessions skip it.
///
/// W5: the pass also logs what it *cannot* act on. A skill with no telemetry
/// row is invisible to the curator, and 12 of the owner's 13 skills are in
/// that state — so "no transitions" and "blind to the whole library" produced
/// identical silence. They no longer do.
pub fn spawn_curator(skills: Arc<SkillLibrary>) {
    tokio::spawn(async move {
        let config = CuratorConfig::default();
        loop {
            tokio::time::sleep(Duration::from_secs(CURATOR_INTERVAL)).await;
            let skills = Arc::clone(&skills);
            let config = config.clone();
            match tokio::task::spawn_blocking(move || {
                let now = regent_store::now_epoch();
                let untracked = plan_curation(&skills, now, &config)
                    .map(|s| {
                        s.into_iter()
                            .filter(|s| s.action == CurationAction::Untracked)
                            .map(|s| s.name)
                            .collect::<Vec<_>>()
                    })
                    .unwrap_or_default();
                curate(&skills, now, &config).map(|report| (report, untracked))
            })
            .await
            {
                Ok(Ok((report, untracked))) => {
                    if !report.archived.is_empty() || !report.marked_stale.is_empty() {
                        tracing::info!(
                            archived = report.archived.len(),
                            stale = report.marked_stale.len(),
                            "skill curation pass"
                        );
                    }
                    if !untracked.is_empty() {
                        tracing::info!(
                            count = untracked.len(),
                            skills = %untracked.join(","),
                            "skills with no usage telemetry — the curator cannot age these"
                        );
                    }
                }
                Ok(Err(error)) => tracing::warn!(%error, "skill curation failed"),
                _ => {}
            }
        }
    });
}

/// Loads the local ONNX embedder off the runtime and *attaches it when ready*,
/// then backfills missing embeddings. The deacon serves immediately (memory
/// runs on FTS and graph until the model binds); a load failure degrades to FTS
/// and graph rather than failing. `wanted` is `memory.embeddings` now: turned off
/// while the model loads, it is not attached any more.
pub fn attach_embedder(graph: Arc<GraphMemory>, wanted: Arc<AtomicBool>) {
    tokio::spawn(async move {
        // The download (90 MB) is for an engine that stays. One that answers a
        // single command is gone in a moment: it would throw the download away,
        // and the next command would begin it again.
        if !regent_embed::is_downloaded() {
            tokio::time::sleep(Duration::from_secs(5)).await;
        }
        match tokio::task::spawn_blocking(regent_embed::FastEmbedProvider::new).await {
            Ok(Ok(_)) if !wanted.load(Ordering::Acquire) => {}
            Ok(Ok(provider)) => {
                graph.attach_embedder(Arc::new(provider));
                tracing::info!("embedding model attached; semantic lane active");
                let graph_bf = Arc::clone(&graph);
                let backfilled =
                    tokio::task::spawn_blocking(move || graph_bf.backfill_embeddings(1000)).await;
                match backfilled {
                    Ok(Ok(n)) if n > 0 => {
                        tracing::info!(embedded = n, "memory embeddings backfilled")
                    }
                    Ok(Err(error)) => tracing::warn!(%error, "embedding backfill failed"),
                    _ => {}
                }
            }
            Ok(Err(error)) => {
                tracing::warn!(%error, "embedding model unavailable; memory uses FTS + graph only");
            }
            Err(error) => {
                tracing::warn!(%error, "embedder init task failed; memory uses FTS + graph only");
            }
        }
    });
}

/// Hourly graph TTL purge (the sync store call runs off the runtime).
pub fn spawn_ttl_purge(graph: Arc<GraphMemory>) {
    tokio::spawn(async move {
        loop {
            tokio::time::sleep(Duration::from_secs(HOURLY)).await;
            let graph = Arc::clone(&graph);
            match tokio::task::spawn_blocking(move || graph.purge_expired()).await {
                Ok(Ok(count)) if count > 0 => tracing::info!(count, "TTL purge"),
                Ok(Err(error)) => tracing::warn!(%error, "TTL purge failed"),
                _ => {}
            }
        }
    });
}

/// Desktop emergency stop: when the global chord fires (see
/// `computer_use::human`), cancel every live turn and stop the agents on the
/// board. The latch stays set, so desktop actions keep refusing and no card is
/// begun, until the user sends a new message.
pub fn spawn_emergency_stop(sessions: Arc<SessionManager>) {
    use regent_tools::infra::computer_use::human;
    human::start();
    tokio::spawn(async move {
        loop {
            human::estop_notified().await;
            let cancelled = sessions.interrupt_all().await;
            let cards = sessions.stop_cards();
            tracing::warn!(
                cancelled,
                cards,
                chord = human::ESTOP_CHORD,
                "emergency stop: every turn cancelled; desktop actions refused until the next user message"
            );
        }
    });
}

/// Hourly pending-write expiry — auto-rejects staged memory writes whose
/// approval TTL elapsed, so a missed decision never commits.
pub fn spawn_pending_expiry(sessions: Arc<SessionManager>) {
    tokio::spawn(async move {
        loop {
            tokio::time::sleep(Duration::from_secs(HOURLY)).await;
            match sessions.expire_memory_writes() {
                Ok(n) if n > 0 => {
                    tracing::info!(rejected = n, "stale pending memory writes expired")
                }
                Err(error) => tracing::warn!(%error, "pending-write expiry failed"),
                _ => {}
            }
        }
    });
}
