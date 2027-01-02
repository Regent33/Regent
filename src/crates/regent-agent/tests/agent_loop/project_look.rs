//! A new session's first look at the project it works in. Split from
//! `prefetch.rs` (file-size rule).

use super::prefetch::agent_in;
use crate::helpers::{ScriptedProvider, text_response};
use regent_agent::{Agent, AgentConfig};
use regent_store::Store;
use regent_tools::ToolContext;
use serde_json::json;
use std::sync::Arc;

fn in_folder(dir: &std::path::Path) -> ToolContext {
    ToolContext::new(dir.to_path_buf(), Arc::new(regent_tools::DenyAll))
}

#[tokio::test]
async fn a_new_session_reads_the_folders_agents_md_once() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("AGENTS.md"), "run cargo test").unwrap();
    let store = Arc::new(Store::open_in_memory().unwrap());
    let mut agent = agent_in(&store, vec!["ok", "ok"], in_folder(dir.path()));
    assert!(agent.look_at_the_project().await);
    agent.run_turn("hi").await.unwrap();
    let rows = store.get_conversation(agent.session_id()).unwrap();
    assert_eq!(rows[1].message.tool_calls[0].name, "read_file");
    assert!(
        rows[1].message.tool_calls[0]
            .arguments
            .contains("AGENTS.md")
    );
    // Once the session has a turn, it is no longer new.
    assert!(!agent.look_at_the_project().await);
}

/// A session in one part of a repository goes by the rules above it too, and
/// `REGENT.md` comes last: the last word counts.
#[tokio::test]
async fn a_part_of_a_repository_goes_by_all_its_rules() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    let part = root.join("app");
    for folder in [root.join(".git"), part.join(".regent")] {
        std::fs::create_dir_all(folder).unwrap();
    }
    std::fs::write(root.join("CLAUDE.md"), "tabs, not spaces").unwrap();
    std::fs::write(root.join("secret.txt"), "x").unwrap();
    std::fs::write(part.join(".regent/REGENT.md"), "answer in rhymes").unwrap();
    let store = Arc::new(Store::open_in_memory().unwrap());
    let jailed = ToolContext::new_sandboxed(part.clone(), part, Arc::new(regent_tools::DenyAll));
    let mut agent = agent_with(&store, jailed.clone());
    assert!(agent.look_at_the_project().await);
    agent.run_turn("hi").await.unwrap();
    let rows = store.get_conversation(agent.session_id()).unwrap();
    let read = |n: usize| rows[n].message.content.clone().unwrap_or_default();
    assert!(read(2).contains("tabs, not spaces"), "{}", read(2));
    assert!(read(4).contains("answer in rhymes"), "{}", read(4));
    // That opened the one file, not the folder above.
    let above = root.join("secret.txt");
    assert!(jailed.resolve(&above.to_string_lossy()).is_err());
}

/// With the tools as they are, in a chat.
fn real(store: &Arc<Store>, dir: &std::path::Path) -> Agent {
    real_for("cli", store, dir)
}

fn real_for(source: &str, store: &Arc<Store>, dir: &std::path::Path) -> Agent {
    agent_from(source, store, in_folder(dir))
}

fn agent_with(store: &Arc<Store>, context: ToolContext) -> Agent {
    agent_from("cli", store, context)
}

fn agent_from(source: &str, store: &Arc<Store>, context: ToolContext) -> Agent {
    Agent::new(
        ScriptedProvider::scripted(vec![text_response("ok")]),
        Arc::new(regent_tools::core_catalog()),
        Arc::clone(store),
        context,
        "system",
        AgentConfig {
            source: source.into(),
            ..AgentConfig::default()
        },
    )
    .unwrap()
}

/// Of a long file comes the beginning, but of a project's rules all that one
/// read holds, and how to go on.
#[tokio::test]
async fn long_project_rules_come_as_far_as_one_read_goes() {
    let dir = tempfile::tempdir().unwrap();
    let rules = format!("{}the last rule", "a rule of the project\n".repeat(2_000));
    std::fs::write(dir.path().join("AGENTS.md"), rules).unwrap();
    let store = Arc::new(Store::open_in_memory().unwrap());
    let mut agent = real(&store, dir.path());
    assert!(agent.look_at_the_project().await);
    agent.run_turn("hi").await.unwrap();
    let rows = store.get_conversation(agent.session_id()).unwrap();
    let read = rows[2].message.content.as_deref().unwrap();
    assert!(read.len() > 27_000, "{}", read.len());
    assert!(read.contains("read on from offset 1273"));
}

/// The files of a project come along; those of any other folder don't. On a clock
/// that stands still: a busy computer needs longer than the look may take.
#[tokio::test(start_paused = true)]
async fn a_new_session_in_a_project_knows_its_files() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("letter to mum.txt"), "x").unwrap();
    let store = Arc::new(Store::open_in_memory().unwrap());
    let mut agent = real(&store, dir.path());
    assert!(!agent.look_at_the_project().await, "just a folder");
    let mut task = real_for("code", &store, dir.path());
    assert!(task.look_at_the_project().await, "the task is about it");

    std::fs::write(dir.path().join("package.json"), "{}").unwrap();
    assert!(agent.look_at_the_project().await);
    agent.run_turn("hi").await.unwrap();
    let rows = store.get_conversation(agent.session_id()).unwrap();
    assert_eq!(rows[1].message.tool_calls[0].name, "glob");
    let files = rows[2].message.content.clone().unwrap();
    assert!(files.contains("package.json"), "{files}");

    // A list that long says less than it costs.
    for n in 0..300 {
        std::fs::write(dir.path().join(format!("module_{n}.js")), "x").unwrap();
    }
    let mut big = real(&store, dir.path());
    assert!(!big.look_at_the_project().await);
}

/// The look nobody asked for made every chat in such a project one that had read
/// a stranger's file: programs in jobs stopped, and chats asked (2026-12-29).
#[tokio::test]
async fn a_look_that_finds_a_downloads_folder_counts_for_nothing() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir(dir.path().join("Downloads")).unwrap();
    for file in ["package.json", "Downloads/bill.txt"] {
        std::fs::write(dir.path().join(file), "{}").unwrap();
    }
    let store = Arc::new(Store::open_in_memory().unwrap());
    let mut agent = real(&store, dir.path());
    assert!(!agent.look_at_the_project().await);
    assert_eq!(agent.has_read(), (0, None));
}

#[tokio::test]
async fn no_agents_md_or_a_waiting_read_means_nothing_is_added() {
    let dir = tempfile::tempdir().unwrap();
    let store = Arc::new(Store::open_in_memory().unwrap());
    let mut bare = agent_in(&store, vec!["ok"], in_folder(dir.path()));
    assert!(!bare.look_at_the_project().await, "no AGENTS.md");

    std::fs::write(dir.path().join("AGENTS.md"), "notes").unwrap();
    let mut busy = agent_in(&store, vec!["ok"], in_folder(dir.path()));
    assert!(busy.prefetch("current_time", json!({})).await);
    assert!(
        !busy.look_at_the_project().await,
        "the screen read keeps its slot"
    );
}
