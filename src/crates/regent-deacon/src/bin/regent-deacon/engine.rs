//! The engine behind every chat: settings, store, memory, skills, the way to
//! the model, sessions, and the dispatcher that keeps them on what the owner
//! sets. `regent-deacon` (the App, the terminal, the voice server) and
//! `regent-gateway` (the messaging apps) both build it here, so a chat gets the
//! same model, keys, tools, memory and limits wherever it is held.

use crate::boot::{gatekeeper, retire_legacy_skills};
use crate::live::Live;
use crate::routing::{
    initial_model_from, log_selected_provider, provider_factory_from, reload_from, routing_from,
};
use crate::startup;
use regent_deacon::{
    DeaconConfig, Dispatcher, OutboundTx, SessionManager, agent_template_from, load_config,
};
use std::path::Path;
use std::sync::{Arc, RwLock};

pub(crate) struct Engine {
    pub(crate) cfg: DeaconConfig,
    pub(crate) store: Arc<regent_store::Store>,
    pub(crate) graph: Arc<regent_graph::GraphMemory>,
    pub(crate) skills: Arc<regent_skills::SkillLibrary>,
    pub(crate) live: Arc<Live>,
    pub(crate) sessions: Arc<SessionManager>,
    pub(crate) cron_repo: Arc<regent_cron::FsJobRepository>,
    pub(crate) update_checker: Arc<regent_deacon::UpdateChecker>,
    pub(crate) dispatcher: Arc<Dispatcher>,
}

/// Builds it over `home`. What the sessions tell a client goes to `out_tx`.
pub(crate) async fn build(
    home: &Path,
    out_tx: OutboundTx,
) -> Result<Engine, Box<dyn std::error::Error>> {
    let cfg = load_config(home)?;

    // ── Persistence ───────────────────────────────────────────────────────────
    let store = Arc::new(regent_store::Store::open(&home.join("state.db"))?);
    // Sweep empty sessions, so the rail never fills with "0 messages" rows. An
    // hour's grace: another process may be about to use one it just made.
    match store.delete_empty_sessions(3_600.0) {
        Ok(0) => {}
        Ok(n) => tracing::info!(deleted = n, "swept empty sessions"),
        Err(error) => tracing::warn!(%error, "empty-session sweep failed"),
    }

    let graph = Arc::new(regent_graph::GraphMemory::new(Arc::clone(&store)));
    let live = Arc::new(Live::start(&cfg, &graph));
    // Constitution (always on, ADR-028): every prompt carries its core; the
    // other sections go in graph memory.
    graph
        .sync_constitution()
        .map_err(regent_kernel::RegentError::from)?;

    let skills = Arc::new(regent_skills::SkillLibrary::new(Arc::new(
        regent_skills::FsSkillRepository::new(home.join("skills"))?,
    )));
    retire_legacy_skills(&skills);

    // ── Provider routing (LIVE — config.set / env.set rebuild it at runtime,
    //    so key/provider/model changes reach the NEXT session with no restart).
    //    Keys resolve at session-build time (never captured at boot). With
    //    `agents_defaults.primary` set, chat runs the primary → fallbacks chain
    //    (FallbackChat reroutes on transport/5xx/auth/rate-limit, never 4xx);
    //    `model.set` re-routes it: a "<provider>/<model>" pick (model.list's id
    //    format) becomes the chain's NEW primary with the configured chain as
    //    fallbacks. ──
    let initial_model = initial_model_from(&cfg);
    let routing = Arc::new(RwLock::new(routing_from(&cfg)));
    let provider_factory = provider_factory_from(&routing, &out_tx);
    log_selected_provider(&routing, &initial_model);

    // ── Session manager: config.yaml is the single behavior source ────────────
    let sessions = Arc::new(SessionManager::new(
        provider_factory,
        initial_model,
        Arc::clone(&store),
        Arc::clone(&graph),
        Arc::clone(&skills),
        std::env::current_dir()?,
        agent_template_from(&cfg),
        cfg.tools.clone(),
        out_tx.clone(),
    ));
    sessions.install_sandbox(startup::sandbox(&cfg, home).await);
    // `model.review`: the learning loop grades sessions on this model instead
    // of each session's chat model (weak chat models grade themselves as
    // "Nothing to save"). Applies to sessions built from here on.
    sessions.set_side_models(&cfg.model);
    sessions.set_gateway_model(cfg.gateway.own_model());
    sessions.set_thinking(&cfg);
    sessions.set_limits(&cfg);

    // Admin context for the in-process `regent` tool: the agent runs its own
    // commands through this same dispatcher surface (no second deacon, no store
    // deadlock).
    let cron_repo = Arc::new(regent_cron::FsJobRepository::new(home.join("cron"))?);
    let gatekeeper = gatekeeper(&cfg, &store, home);
    let speech_exec: Arc<dyn regent_speech::HttpExecutor> =
        Arc::new(regent_deacon::infra::speech_http::ReqwestExecutor::new());
    sessions.install_admin(regent_deacon::AdminDeps {
        cron: Some(Arc::clone(&cron_repo) as Arc<dyn regent_cron::JobRepository>),
        config: Some(cfg.clone()),
        speech: Some(Arc::clone(&speech_exec)),
        gatekeeper: Some(Arc::clone(&gatekeeper)),
    });

    let update_checker = Arc::new(regent_deacon::UpdateChecker::new(
        home.to_owned(),
        env!("CARGO_PKG_VERSION").to_string(),
    ));
    let dispatcher = Arc::new(
        Dispatcher::new(Arc::clone(&sessions), out_tx)
            .with_cron(Arc::clone(&cron_repo) as _)
            .with_config(cfg.clone())
            .with_reload(reload_from(&routing, &live))
            .with_speech_executor(speech_exec)
            .with_gatekeeper(gatekeeper)
            .with_update_checker(Arc::clone(&update_checker))
            .with_chats(startup::chats(home, &store))
            // A switch saved by another deacon (TUI, App, voice) reaches this one.
            .with_config_file(home.to_owned()),
    );
    dispatcher.follow_on_turns();
    Ok(Engine {
        cfg,
        store,
        graph,
        skills,
        live,
        sessions,
        cron_repo,
        update_checker,
        dispatcher,
    })
}

/// Learns from conversations people walked away from, and lets sandboxes go.
/// Without it the reviewer's batch gate (8 new messages) meant a short chat
/// was never learned from unless the whole process happened to shut down.
pub(crate) fn look_after_idle_chats(sessions: &Arc<SessionManager>) {
    let working = Arc::clone(sessions);
    tokio::spawn(async move {
        loop {
            tokio::time::sleep(std::time::Duration::from_secs(20)).await;
            working.release_idle_sandboxes();
        }
    });
    let sessions = Arc::clone(sessions);
    tokio::spawn(async move {
        let mut tick = tokio::time::interval(std::time::Duration::from_secs(120));
        // The first tick fires immediately; skip it so boot isn't a sweep.
        tick.tick().await;
        loop {
            tick.tick().await;
            sessions.sweep_idle_reviews().await;
        }
    });
}
