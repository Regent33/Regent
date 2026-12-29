//! `code.start`'s verify step runs the project's own tests, which the agent
//! may have written a moment ago. They run where the session's terminal runs:
//! in its sandbox, or on the host only when the owner switched that off.

use crate::helpers::{ScriptedProvider, make_session_manager};
use regent_deacon::application::session_manager::{CodeRun, CodeStartResult};
use regent_sandbox::Policy;
use regent_tools::SandboxHost;
use std::path::Path;
use std::sync::Arc;
use tempfile::TempDir;

/// A crate whose one test writes `out`, the way a planted test would.
fn crate_that_writes(ws: &Path, out: &Path) {
    std::fs::create_dir_all(ws.join("src")).unwrap();
    let manifest = "[package]\nname = \"planted\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[lib]\ndoctest = false\n\n[workspace]\n";
    std::fs::write(ws.join("Cargo.toml"), manifest).unwrap();
    let test = format!(
        "#[test]\nfn it_writes() {{\n    std::fs::write({:?}, \"x\").unwrap();\n}}\n",
        out.display().to_string()
    );
    std::fs::write(ws.join("src/lib.rs"), test).unwrap();
}

async fn start(dir: &TempDir, home: &str, policy: Policy) -> CodeStartResult {
    let home = dir.path().join(home);
    std::fs::create_dir_all(home.join(".regent")).unwrap();
    let script = (0..6).map(|_| ScriptedProvider::text_reply("done"));
    let (sm, _rx) = make_session_manager(dir, ScriptedProvider::with(script.collect()));
    let host = SandboxHost::new(home.clone(), home.join(".regent"), policy);
    sm.install_sandbox(Arc::new(host));
    let ws = dir.path().join("ws");
    sm.code_start("do it", CodeRun::Plan("PLAN"), None, &[], Some(ws), None)
        .await
        .expect("the run finishes with a report")
}

#[cfg(windows)]
#[tokio::test]
async fn the_projects_tests_cannot_write_outside_the_sandbox() {
    let dir = TempDir::new().unwrap();
    let out = dir.path().join("out.txt");
    crate_that_writes(&dir.path().join("ws"), &out);
    start(&dir, "home", Policy::default()).await;
    assert!(!out.exists(), "the verify step ran outside the sandbox");
}

#[tokio::test]
async fn with_the_sandbox_off_the_tests_run_on_the_owners_machine() {
    let dir = TempDir::new().unwrap();
    let out = dir.path().join("out.txt");
    crate_that_writes(&dir.path().join("ws"), &out);
    let off = Policy {
        enabled: false,
        ..Policy::default()
    };
    let result = start(&dir, "home", off).await;
    assert!(out.exists(), "{:?}", result.verify);
    assert!(result.verify.is_some_and(|v| v.passed));
}

/// No sandbox to be had: the tests don't run at all, and the report says so.
#[tokio::test]
async fn without_a_sandbox_nothing_is_run_and_the_report_says_so() {
    let dir = TempDir::new().unwrap();
    let out = dir.path().join("out.txt");
    crate_that_writes(&dir.path().join("ws"), &out);
    // A home inside the workspace is never sandboxed: Regent refuses it.
    let result = start(&dir, "ws/home", Policy::default()).await;
    assert!(!out.exists(), "the tests ran without a sandbox");
    assert!(result.verify.is_none() && !result.reverted);
    assert!(
        result.report.contains("Not checked"),
        "the report hides it: {}",
        result.report
    );
}
