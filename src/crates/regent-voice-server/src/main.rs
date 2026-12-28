//! regent-voice-server — the local speech server binary. Serves the
//! OpenAI-compatible ASR/TTS endpoints and the hands-free browser call at
//! `/call`, loopback-only (see `infra::http` for the security posture).

use regent_voice_server::infra::engines::Engines;
use regent_voice_server::infra::http::{
    AppState, ensure_agent, prewarm, publish_token_here, router, watch,
};
use std::sync::Arc;
use tokio::sync::RwLock;

#[tokio::main]
async fn main() {
    // Keys the owner locked arrive as locked text; open them before use.
    for why in regent_kernel::key_lock::open_env() {
        println!("  ⚠ {why}");
    }
    let port: u16 = std::env::var("REGENT_VOICE_PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(8000);
    let state = Arc::new(AppState {
        engines: RwLock::new(Engines::unavailable(
            "local engines still loading (first run also downloads models)",
        )),
        deacon: RwLock::new(None),
        agent_note: RwLock::new("warming up".into()),
        agent_retry_at: RwLock::new(None),
        token: format!("{:032x}", rand::random::<u128>()),
        last_heard: Arc::default(),
        cards: Arc::default(),
        live: Arc::default(),
        early: Arc::default(),
        ready: Arc::default(),
        rest: Default::default(),
    });

    println!("regent-voice-server → http://localhost:{port}");

    // Own the port before starting either heavyweight background task. Two
    // desktop readiness calls can race during first render; the loser must
    // exit here instead of also loading Whisper, Kokoro, and a deacon.
    let listener = tokio::net::TcpListener::bind(("127.0.0.1", port))
        .await
        .expect("bind 127.0.0.1");

    // Only the port's owner publishes its token, where the App reads it.
    if let Err(e) = publish_token_here(&state.token) {
        println!("  ⚠ could not save the call token ({e}): the App can't start calls");
    }
    // A terminal run gets the call link with its token; the App's log never.
    if std::io::IsTerminal::is_terminal(&std::io::stdout()) {
        println!(
            "  voice call: http://localhost:{port}/call#token={}",
            state.token
        );
    }

    // Engines load (and on first run download) in the background — the server
    // is reachable immediately; /health carries live progress (download MBs)
    // and flips `warm` when they're in.
    let engine_state = Arc::clone(&state);
    tokio::spawn(async move {
        let note_state = Arc::clone(&engine_state);
        let engines = tokio::task::spawn_blocking(move || {
            Engines::from_env_with(&move |msg: String| {
                println!("  {msg}");
                note_state.engines.blocking_write().note = msg;
            })
        })
        .await
        .unwrap_or_else(|e| Engines::unavailable(&format!("engine load panicked: {e}")));
        let warm = prewarm() && engines.ready();
        if engines.ready() {
            println!("  ✓ local engines ready");
        } else {
            println!("  ⚠ {}", engines.note);
        }
        *engine_state.engines.write().await = engines.clone();
        if warm {
            engine_state.rest.used(std::time::Instant::now());
            // Pre-synthesize the filler lines AND warm the whisper graph so the
            // first call pays neither the TTS nor the ASR cold start. Background
            // — the server stays live.
            tokio::task::spawn_blocking(move || {
                regent_voice_server::application::turn::warm_asr(&engines);
                regent_voice_server::application::turn::warm_fillers(&engines);
            });
        } else {
            // They open, so they work; a gigabyte waits on disk until someone talks.
            engine_state.rest.now(|| engines.unload());
        }
        watch(engine_state);
    });

    // Warm the agent deacon in the background so the server starts instantly
    // and the FIRST call is already agentic (tools/memory). Later turns
    // re-run ensure_agent, so a failure here is retried, never echo-forever.
    let warm_state = Arc::clone(&state);
    tokio::spawn(async move {
        ensure_agent(&warm_state).await;
    });

    // Loopback only — never world-exposed; pair with the Host check inside.
    axum::serve(listener, router(state)).await.expect("serve");
}
