//! `regent-gateway`: the program that answers in the messaging apps while the
//! App and the terminal are closed. It runs the same engine they do (`engine`);
//! what is its own is only who is asked for messages (`chat_apps`).
//!
//!   regent-gateway         answers until it is stopped
//!   regent-gateway start   starts that in the background, if it isn't up yet:
//!                          what runs when the owner signs in to the computer
//!
//! Env: it reads `$REGENT_HOME/.env` by itself. The bots are
//! `REGENT_TELEGRAM_TOKEN` and `REGENT_DISCORD_TOKEN`; the other apps' names are
//! in `regent_gateway::PLATFORM_CREDENTIALS`.

// The engine's own files: one composition for both programs, so neither can
// have a tool, a limit or a way to the model that the other hasn't.
#[allow(dead_code)]
#[path = "../regent-deacon/boot.rs"]
mod boot;
#[allow(dead_code)]
#[path = "../regent-deacon/engine.rs"]
mod engine;
#[allow(dead_code)]
#[path = "../regent-deacon/live.rs"]
mod live;
#[allow(dead_code)]
#[path = "../regent-deacon/routing.rs"]
mod routing;
#[allow(dead_code)]
#[path = "../regent-deacon/startup.rs"]
mod startup;

use regent_deacon::application::chat_apps::{self, Setup};
use regent_deacon::infra::env_file;
use regent_deacon::infra::gateway_process::{self, Claim, State, Trouble};
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;

fn main() -> ExitCode {
    regent_kernel::helper::no_libraries_from_here();
    if regent_tools::was_to_read_a_pdf() {
        return ExitCode::SUCCESS;
    }
    let home = match boot::regent_home() {
        Ok(home) => home,
        Err(error) => return give_up(&error.to_string()),
    };
    if std::env::args().nth(1).as_deref() == Some("start") {
        let now = gateway_process::start(&home);
        return ExitCode::from(u8::from(now.report.state == State::Failed));
    }
    if let Err(error) = regent_kernel::paths::private_home(&home) {
        return give_up(&error.to_string());
    }
    // One for each home: two would take each other's messages.
    let claim = match Claim::take(&home) {
        Ok(Some(claim)) => Arc::new(claim),
        Ok(None) => return give_up("another gateway already answers for this Regent"),
        Err(error) => return give_up(&format!("{}: {error}", home.display())),
    };
    // SAFETY: nothing has started another thread yet.
    unsafe { env_file::merge(&home) };
    regent_gateway::apply_capability_defaults();
    // Keys the owner locked arrive as locked text; open them before use.
    for why in regent_kernel::key_lock::open_env() {
        eprintln!("{why}");
    }
    let trouble = match tokio::runtime::Runtime::new() {
        Ok(runtime) => {
            let ended = runtime.block_on(serve(home, Arc::clone(&claim)));
            runtime.shutdown_timeout(std::time::Duration::from_millis(200));
            // The settings can't be read, or the store can't be opened.
            ended.unwrap_or_else(|error| Trouble::new("config", None, error.to_string()))
        }
        Err(error) => Trouble::new("ended", None, error.to_string()),
    };
    let said = format!("{}: {}", trouble.code, trouble.detail);
    claim.fail(trouble);
    give_up(&said)
}

fn give_up(why: &str) -> ExitCode {
    eprintln!("fatal: {why}");
    ExitCode::FAILURE
}

/// Answers until there is nothing left to answer in, and says why.
async fn serve(home: PathBuf, claim: Arc<Claim>) -> Result<Trouble, Box<dyn std::error::Error>> {
    let (home, _log_guard) = startup::prepare_at(home)?;
    // Nobody reads what the engine tells a client here, and it holds people's
    // words: it goes nowhere, not into a log.
    let (out_tx, mut nobody) = tokio::sync::mpsc::unbounded_channel();
    tokio::spawn(async move { while nobody.recv().await.is_some() {} });

    // The dispatcher keeps the sessions on config.yaml: it lives as long as they.
    let engine = engine::build(&home, out_tx).await?;
    engine::look_after_idle_chats(&engine.sessions);
    // An operator's chat can use the screen, so the keys that stop it work here.
    if regent_tools::infra::computer_use::is_enabled() {
        regent_deacon::spawn_emergency_stop(Arc::clone(&engine.sessions));
    }
    let trouble = chat_apps::serve(Setup {
        sessions: Arc::clone(&engine.sessions),
        config: engine.cfg.clone(),
        home,
        jobs: Arc::clone(&engine.cron_repo) as _,
        claim,
    });
    Ok(trouble.await)
}
