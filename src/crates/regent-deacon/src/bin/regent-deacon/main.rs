//! regent-deacon — composition root (canonical `app/di`).
//!
//! Env (required for a live provider):
//!   <PROVIDER>_API_KEY — the provider's own key (e.g. ANTHROPIC_API_KEY)
//!   REGENT_MODEL     — model name
//!   REGENT_BASE_URL  — provider base URL (default: https://openrouter.ai/api)
//!   REGENT_HOME      — override for ~/.regent
//!
//! Wire-up: `engine` (config.yaml → store → graph → skills → provider →
//!          session_manager → dispatcher) → stdio JSON-RPC loop.

mod boot;
mod config_cli;
mod engine;
mod live;
mod mcp;
mod routing;
mod shell_path;
mod startup;

use boot::{regent_home, spawn_cron};
use engine::Engine;
use regent_deacon::spawn_write_loop;
use std::sync::Arc;

fn main() {
    // Before anything is read or started: Setup asks this as administrator.
    if std::env::args().nth(1).as_deref() == Some("--version") {
        println!("regent-deacon {}", env!("CARGO_PKG_VERSION"));
        return;
    }
    regent_kernel::helper::first_thing();
    if regent_tools::was_to_read_a_pdf() {
        return;
    }
    shell_path::take_over();
    startup::until_done(start());
}

async fn start() {
    // Offline subcommands run and exit before any of the daemon wiring below —
    // no store, no provider, no logging file, no stdio protocol. A config bad
    // enough to stop the daemon is exactly when these have to still work.
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().is_some_and(|a| a == "config") {
        let home = regent_home().unwrap_or_else(|e| {
            eprintln!("fatal: {e}");
            std::process::exit(1);
        });
        std::process::exit(config_cli::run(&home, &args[1..]));
    }
    // What came from `.env`, before a locked key in it is opened.
    if let Ok(home) = regent_home() {
        regent_deacon::infra::env_file::remember(&home);
    }
    // Keys the owner locked arrive as locked text; open them before use.
    for why in regent_kernel::key_lock::open_env() {
        eprintln!("{why}");
    }
    // `regent mcp serve` — an MCP client spawns us with this argument and talks
    // JSON-RPC over stdio. Never returns; the daemon wiring below is not reached.
    if args.first().is_some_and(|a| a == "mcp") {
        mcp::serve().await;
    }
    if let Err(e) = run().await {
        eprintln!("fatal: {e}");
        std::process::exit(1);
    }
}

/// The drain takes 22 seconds at most.
const LEAVE_WITHIN: std::time::Duration = std::time::Duration::from_secs(40);

async fn run() -> Result<(), Box<dyn std::error::Error>> {
    let mut transport = regent_deacon::StdioTransport::new()?;
    // Home, logging and credentials, before anything resolves a provider.
    let (home, _log_guard) = startup::prepare()?;
    let engine = engine::build(&home, spawn_write_loop()).await?;
    let Engine {
        cfg,
        store,
        graph,
        skills,
        live,
        sessions,
        cron_repo,
        update_checker,
        dispatcher,
    } = engine;

    // ── Cron loop ─────────────────────────────────────────────────────────────
    spawn_cron(&cron_repo, Arc::clone(&sessions), live.config());

    boot::spawn_services(&cfg, &store, &live, &graph, &skills, &sessions).await?;

    // ── Background update check (ADR-041, Phase 0: notify only) ───────────────
    // Detached so boot and chat turns NEVER wait on it: one cached, conditional
    // GET per home per day (ETag + deterministic jitter). A failure keeps the
    // last good cache and stays silent; `REGENT_NO_UPDATE_CHECK=1` opts out.
    update_checker.spawn();
    engine::look_after_idle_chats(&sessions);

    // ── JSON-RPC main loop ────────────────────────────────────────────────────
    tracing::info!("regent-deacon ready (stdio JSON-RPC 2.0)");

    while let Some(line) = transport.next_line().await {
        dispatcher.accept_line(&line).await;
    }

    // ── Keepalive (background service mode) ───────────────────────────────────
    // `--keepalive` / REGENT_KEEPALIVE=1: run without a connected client so
    // the cron/board loops keep firing — the mode `regent cron autostart`
    // registers at logon. Cron's tick lock keeps a session-spawned deacon
    // from double-firing jobs alongside this one.
    let keepalive = boot::keepalive_requested();
    if keepalive {
        tracing::info!("stdin closed — keepalive mode, cron/board loops stay up");
        std::future::pending::<()>().await
    }

    // ── Graceful shutdown ─────────────────────────────────────────────────────
    // Whoever started it may be gone already: the terminal doesn't wait for what
    // Regent learns from a chat. So nobody is left to end an engine that hangs.
    std::thread::spawn(|| {
        std::thread::sleep(LEAVE_WITHIN);
        std::process::exit(0);
    });
    tracing::info!("stdin closed — draining sessions");
    sessions.drain().await;
    tracing::info!("drained, leaving");
    Ok(())
}
