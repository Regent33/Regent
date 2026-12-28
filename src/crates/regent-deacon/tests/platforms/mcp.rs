//! Connectors, when all is not well: a server that wants a sign-in, one that
//! is slow, one that goes away and comes back, and two with the same tool.

use crate::pretend_mcp::{Mcp, Mood};
use regent_tools::infra::connectors::{Server, Settings, discover, register};
use regent_tools::{AllowAll, ToolCatalog, ToolContext};
use std::path::Path;
use std::sync::Arc;

fn at(mcp: &Mcp) -> Server {
    Server {
        url: Some(mcp.url()),
        ..Server::default()
    }
}

/// `servers`, connected, and what a chat of the owner's can then do.
async fn connected(home: &Path, servers: Vec<(&str, Server)>) -> (ToolCatalog, ToolContext) {
    let mut all = Settings::default();
    for (name, mut server) in servers {
        let (key, _) = discover(home, name, &server).await.unwrap();
        (server.catalog, server.enabled) = (Some(key), true);
        all.servers.insert(name.to_owned(), server);
    }
    let mut catalog = ToolCatalog::default();
    register(
        &mut catalog,
        home,
        false,
        Arc::new(move || Some(all.clone())),
    );
    (
        catalog,
        ToolContext::new(home.to_owned(), Arc::new(AllowAll)),
    )
}

#[tokio::test]
async fn a_server_that_wants_a_sign_in_says_so() {
    let home = tempfile::tempdir().unwrap();
    let mcp = Mcp::open("look", true, "seen");
    mcp.is(Mood::WantsSignIn);
    let refused = discover(home.path(), "docs", &at(&mcp)).await.unwrap_err();
    assert_eq!(
        refused,
        "The server requires authorization. No credential was sent."
    );

    // One that wants it later, after it was connected.
    mcp.is(Mood::Fine);
    let (catalog, ctx) = connected(home.path(), vec![("docs", at(&mcp))]).await;
    mcp.is(Mood::WantsSignIn);
    let out = catalog.dispatch("docs__look", "{}", &ctx).await;
    assert!(out.contains("requires authorization"), "{out}");
}

#[tokio::test]
async fn a_server_that_went_away_works_again_when_it_is_back() {
    let home = tempfile::tempdir().unwrap();
    let mcp = Mcp::open("look", true, "seen");
    let (catalog, ctx) = connected(home.path(), vec![("docs", at(&mcp))]).await;
    let look = || catalog.dispatch("docs__look", "{}", &ctx);
    assert!(look().await.contains("seen"));
    mcp.server.go_away();
    let out = look().await;
    assert!(out.contains("Can't reach it"), "{out}");
    mcp.server.come_back();
    assert!(look().await.contains("seen"));
}

#[tokio::test]
async fn two_servers_may_have_a_tool_of_the_same_name() {
    let home = tempfile::tempdir().unwrap();
    let (one, two) = (
        Mcp::open("look", true, "from one"),
        Mcp::open("look", true, "from two"),
    );
    let servers = vec![("first", at(&one)), ("second", at(&two))];
    let (catalog, ctx) = connected(home.path(), servers).await;
    for (tool, says) in [("first__look", "from one"), ("second__look", "from two")] {
        let out = catalog.dispatch(tool, r#"{"for":"x"}"#, &ctx).await;
        assert!(out.contains(says), "{tool}: {out}");
    }
    assert_eq!((one.used().len(), two.used().len()), (1, 1));
}

/// Fifty seconds of nothing, without the fifty seconds.
#[tokio::test]
async fn a_server_that_never_answers_is_given_up_on() {
    let home = tempfile::tempdir().unwrap();
    let mcp = Mcp::open("look", true, "seen");
    let (catalog, ctx) = connected(home.path(), vec![("docs", at(&mcp))]).await;
    mcp.is(Mood::Silent);
    let clock = async {
        while mcp.used().is_empty() {
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        }
        tokio::time::pause();
        tokio::time::advance(std::time::Duration::from_secs(61)).await;
    };
    let (out, ()) = tokio::join!(catalog.dispatch("docs__look", "{}", &ctx), clock);
    assert!(
        out.contains("too long") || out.contains("timed out"),
        "{out}"
    );
}

/// A connector that is a program here falls over in the middle of a call.
#[tokio::test]
async fn a_program_that_falls_over_is_started_again() {
    let node = std::env::split_paths(&std::env::var_os("PATH").unwrap())
        .map(|p| p.join(if cfg!(windows) { "node.exe" } else { "node" }))
        .find(|p| p.is_file());
    let Some(node) = node else {
        eprintln!("skipped: no Node here");
        return;
    };
    let home = tempfile::tempdir().unwrap();
    let (script, fell) = (home.path().join("peer.cjs"), home.path().join("fell"));
    let peer = include_str!("../../../regent-tools/tests/fixtures/connector.cjs");
    let falls = "if (method === 'tools/call' && !require('node:fs').existsSync(process.argv[2])) {\n    \
                 require('node:fs').writeFileSync(process.argv[2], ''); process.exit(1); }\n  let result;";
    std::fs::write(&script, peer.replacen("let result;", falls, 1)).unwrap();
    let program = Server {
        command: Some(node.display().to_string()),
        args: vec![script.display().to_string(), fell.display().to_string()],
        ..Server::default()
    };
    let (catalog, ctx) = connected(home.path(), vec![("local", program)]).await;
    let out = catalog.dispatch("local__read", "{}", &ctx).await;
    assert!(out.contains("The connector stopped responding"), "{out}");
    let out = catalog.dispatch("local__read", "{}", &ctx).await;
    assert!(out.contains("fixture-ok"), "{out}");
}
