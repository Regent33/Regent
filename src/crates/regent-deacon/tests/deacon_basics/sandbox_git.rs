//! Part H Task 6, CR3's seam: Regent's own git (the Desktop git panel, the
//! coding harness's checkpoint) runs in the session's sandbox. Live on
//! Windows: a throwaway home whose `.gitconfig` names the owner, so a commit
//! that ran sandboxed carries that identity (the sandbox's home is its temp
//! folder; the identity is handed over) and one that ran on the host doesn't.
#![cfg(windows)]

use crate::helpers::{ScriptedProvider, make_session_manager};
use regent_deacon::{Dispatcher, RpcRequest};
use regent_sandbox::Policy;
use regent_tools::SandboxHost;
use serde_json::{Value, json};
use std::path::Path;
use std::process::Command;
use std::sync::Arc;
use tempfile::TempDir;

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_owned()
}

async fn call(
    d: &Dispatcher,
    out: &mut tokio::sync::mpsc::UnboundedReceiver<String>,
    method: &str,
    params: Value,
) -> Value {
    let req = json!({"jsonrpc": "2.0", "id": 9, "method": method, "params": params});
    d.handle(serde_json::from_value::<RpcRequest>(req).unwrap())
        .await;
    loop {
        let line = out.recv().await.expect("a reply");
        let reply: Value = serde_json::from_str(&line).unwrap();
        if reply["id"] == 9 {
            return reply;
        }
    }
}

#[tokio::test]
async fn the_git_panel_commits_inside_the_sessions_sandbox_as_the_owner() {
    if Command::new("git").arg("--version").output().is_err() {
        eprintln!("skipped: git is not installed");
        return;
    }
    let dir = TempDir::new().unwrap();
    let (home, repo) = (dir.path().join("home"), dir.path().join("repo"));
    std::fs::create_dir_all(home.join(".regent")).unwrap();
    std::fs::create_dir_all(&repo).unwrap();
    let identity = "[user]\n\tname = Sandbox Owner\n\temail = owner@sandbox.test\n";
    std::fs::write(home.join(".gitconfig"), identity).unwrap();
    git(&repo, &["init", "-q"]);
    std::fs::write(repo.join("a.txt"), "one\n").unwrap();
    git(&repo, &["add", "-A"]);
    let setup = [
        "-c",
        "user.name=Setup",
        "-c",
        "user.email=setup@test",
        "-c",
        "commit.gpgsign=false",
    ];
    git(
        &repo,
        &[&setup[..], &["commit", "-q", "-m", "init"]].concat(),
    );
    std::fs::write(repo.join("a.txt"), "two\n").unwrap();

    let (sm, _rx) = make_session_manager(&dir, ScriptedProvider::with(vec![]));
    let host = SandboxHost::new(home.clone(), home.join(".regent"), Policy::default());
    sm.install_sandbox(Arc::new(host));
    let sid = sm
        .create_session_with_workspace(Some(repo.clone()))
        .await
        .unwrap();
    let (tx, mut out) = tokio::sync::mpsc::unbounded_channel();
    let d = Dispatcher::new(Arc::clone(&sm), tx);
    let session = json!({"session_id": sid.to_string()});

    let status = call(&d, &mut out, "git.status", session.clone()).await;
    assert_eq!(status["result"]["dirty"], true, "{status}");
    let params = json!({"session_id": sid.to_string(), "message": "two"});
    let commit = call(&d, &mut out, "git.commit", params).await;
    assert!(commit["result"]["sha"].is_string(), "{commit}");
    let author = git(&repo, &["log", "-1", "--format=%an <%ae>"]);
    assert_eq!(author, "Sandbox Owner <owner@sandbox.test>");
    let diff = call(&d, &mut out, "git.diff", session).await;
    assert_eq!(diff["result"]["diff"], "", "{diff}");
}
