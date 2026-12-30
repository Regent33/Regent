//! `regent-deacon mcp` — exposes Regent's tool catalog as an MCP server over
//! stdio (an external MCP client spawns this process). stdout carries the JSON-
//! RPC stream; logs go to stderr. The catalog is the core tools plus memory and
//! skills (read from `$REGENT_HOME`), without the ones that use this computer's
//! screen, camera or apps.
//!
//! The client is another program, and what it asks for may come from a web page
//! it read. So it gets what an outside chat gets: the folder it was started in,
//! no local shell, memory it can propose to but not write, and nobody to
//! approve anything.
//!
//! This was its own `regent-mcp` binary until it turned out never to have been
//! packaged by CI or either installer — so `regent mcp serve` failed with
//! "regent-mcp not found" on every machine that installed rather than built
//! from source. It is a subcommand of the deacon instead of a fourth 49MB
//! executable because it already lives in this crate: same dependencies, same
//! catalog wiring, so folding it in costs no archive bytes at all.

use crate::boot::regent_home;
use regent_deacon::load_config;
use regent_skills::{FsSkillRepository, SkillLibrary};
use regent_store::Store;
use regent_tools::{
    DenyAll, StdioServerTransport, ToolCatalog, ToolContext, core_catalog_from_env,
    register_memory_tools, register_skill_tools, serve_catalog, server_card,
};
use std::path::PathBuf;
use std::sync::Arc;

/// Tools for the person at this computer. They see or use what is theirs, and
/// most of them ask nobody first.
const NOT_OFFERED: [&str; 7] = [
    "camera_capture",
    "computer_use",
    "control_app",
    "open_url",
    "play",
    "point_at",
    "show_media",
];

/// Takes out what no client gets, and what the owner switched off
/// (`tools.disabled`).
fn withhold(catalog: &mut ToolCatalog, disabled: &[String]) {
    catalog.disable(&NOT_OFFERED.map(str::to_owned));
    catalog.disable(disabled);
}

fn client_context(folder: PathBuf) -> ToolContext {
    let ctx = ToolContext::new_sandboxed(folder.clone(), folder, Arc::new(DenyAll)).untrusted();
    // From its first call: what it wants may be a page's wish, and a chat it
    // looked up went out in an address before Regent had read anything himself
    // (blind test, 2026-12-28).
    ctx.outside().read("another program", "");
    ctx
}

/// Serve the catalog over stdio, then exit — this never returns to the caller,
/// so none of the daemon wiring in `main::run` is reached.
pub(crate) async fn serve() -> ! {
    // stderr only — stdout is the MCP JSON-RPC stream.
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .with_writer(std::io::stderr)
        .init();
    if let Err(error) = run().await {
        // EOF on stdin is the normal shutdown path; report anything else.
        eprintln!("mcp serve stopped: {error}");
        std::process::exit(1);
    }
    std::process::exit(0);
}

async fn run() -> Result<(), Box<dyn std::error::Error>> {
    let home = regent_home()?;
    // The apps the owner hides stay hidden from an MCP client too, and one they
    // hide while it is connected goes within seconds.
    let tools = load_config(&home)?.tools;
    regent_tools::infra::screen::hide_apps(&tools.hidden_apps);
    let config_home = home.clone();
    tokio::spawn(async move {
        loop {
            tokio::time::sleep(std::time::Duration::from_secs(2)).await;
            if let Ok(cfg) = load_config(&config_home) {
                regent_tools::infra::screen::hide_apps(&cfg.tools.hidden_apps);
            }
        }
    });
    let store = Arc::new(Store::open(&home.join("state.db"))?);
    let graph = Arc::new(regent_graph::GraphMemory::new(Arc::clone(&store)));
    let skills = Arc::new(SkillLibrary::new(Arc::new(FsSkillRepository::new(
        home.join("skills"),
    )?)));

    // Core tools + memory + skills. Session-coupled tools (delegate, send_message,
    // kanban) are deliberately omitted — they belong to a running agent.
    // `core_catalog_from_env` so REGENT_SANDBOX / REGENT_TERMINAL_BACKEND are
    // honoured here too. `core_catalog()` skips that enforcement entirely, so
    // an MCP server started with the sandbox flag set ran host commands anyway.
    let mut catalog = core_catalog_from_env()?;
    register_memory_tools(&mut catalog, Arc::clone(&graph), Arc::clone(&store))?;
    register_skill_tools(&mut catalog, Arc::clone(&skills))?;
    withhold(&mut catalog, &tools.disabled);

    let cwd = std::env::current_dir().unwrap_or_else(|_| ".".into());
    let ctx = client_context(cwd);
    tracing::info!(
        tools = catalog.len(),
        "regent mcp serve — exposing catalog over stdio"
    );

    serve_catalog(
        StdioServerTransport::new()?,
        Arc::new(catalog),
        ctx,
        server_card(),
    )
    .await?;
    Ok(())
}

#[cfg(test)]
#[path = "tests/mcp.rs"]
mod tests;
