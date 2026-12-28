//! The terminal tool in a session's sandbox, live on Windows (the native tier
//! is `Restricted`; the VM tier is a fake until task V2). A throwaway home
//! under %TEMP%, never the owner's folders. The bench is ignored by default:
//!
//! ```text
//! cargo test -p regent-tools --test sandboxed_terminal -- --ignored --nocapture --test-threads=1
//! ```
#![cfg(windows)]

use async_trait::async_trait;
use regent_sandbox::{
    CommandOutput as Ran, NATIVE_LIMITS, NETWORK_CEILING, Policy, RemoveReport, SandboxError,
    VmHost, VmSession, VmSpec, VmStatus,
};
use regent_tools::infra::sandboxed::{SandboxHost, SandboxedBackend};
use regent_tools::infra::terminal::TerminalTool;
use regent_tools::{DenyAll, LocalBackend, ToolContext, ToolExecutor};
use serde_json::{Value, json};
use std::path::PathBuf;
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

struct FakeVm {
    broken: bool,
}

struct Guest;

#[async_trait]
impl VmHost for FakeVm {
    fn status(&self) -> VmStatus {
        VmStatus::Ready
    }
    async fn start(&self, _: &VmSpec) -> Result<Box<dyn VmSession>, SandboxError> {
        match self.broken {
            true => Err(SandboxError::Channel("the guest never answered".into())),
            false => Ok(Box::new(Guest)),
        }
    }
    async fn remove(&self) -> Result<RemoveReport, SandboxError> {
        Ok(RemoveReport::default())
    }
}

#[async_trait]
impl VmSession for Guest {
    async fn run(&self, _: &str, _: &str, _: Duration) -> Result<Ran, SandboxError> {
        let stdout = b"from the vm".to_vec();
        Ok(Ran {
            code: Some(0),
            stdout,
            ..Ran::default()
        })
    }
    async fn stop(&self) {}
}

/// Fields drop in order: the tool (and its sandbox) before the folders.
struct Rig {
    tool: TerminalTool,
    host: Arc<SandboxHost>,
    dir: tempfile::TempDir,
}

impl Rig {
    fn ws(&self) -> PathBuf {
        self.dir.path().join("ws")
    }

    async fn run(&self, command: &str) -> Value {
        let ctx = ToolContext::new(self.ws(), Arc::new(DenyAll));
        let out = self.tool.execute(json!({"command": command}), &ctx).await;
        serde_json::from_str(&out.unwrap()).unwrap()
    }
}

fn rig(policy: Policy, vm: Option<FakeVm>) -> Rig {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    std::fs::create_dir_all(home.join(".regent")).unwrap();
    std::fs::create_dir_all(dir.path().join("ws")).unwrap();
    let mut host = SandboxHost::new(home.clone(), home.join(".regent"), policy);
    if let Some(vm) = vm {
        host = host.with_vm(Arc::new(vm));
    }
    let host = Arc::new(host);
    let cell = Arc::new(OnceLock::new());
    cell.set("live".to_owned()).unwrap();
    let backend = SandboxedBackend::new(Arc::clone(&host), cell);
    let tool = TerminalTool::with_backend(Arc::new(backend));
    Rig { tool, host, dir }
}

#[tokio::test]
async fn a_native_command_writes_its_workspace_and_nowhere_else() {
    let rig = rig(Policy::default(), None);
    let (inside, outside) = (rig.ws().join("in.txt"), rig.dir.path().join("out.txt"));
    let line = format!(
        "echo in> \"{}\" & echo out> \"{}\"",
        inside.display(),
        outside.display()
    );
    let v = rig.run(&line).await;
    assert!(inside.exists(), "{v}");
    assert!(!outside.exists(), "a sandboxed command wrote outside: {v}");
    let note = v["sandbox"].as_str().unwrap();
    assert!(
        note.starts_with(NATIVE_LIMITS) && note.contains(NETWORK_CEILING),
        "{v}"
    );
    // Its home is its own temp folder, never the owner's.
    let v = rig.run("echo %USERPROFILE%").await;
    let profile = v["stdout"].as_str().unwrap().trim().to_owned();
    assert!(profile.contains("regent-sandbox"), "{v}");
    // The ceiling is said once a session, the limits every time.
    let note = v["sandbox"].as_str().unwrap();
    assert!(
        note.starts_with(NATIVE_LIMITS) && !note.contains(NETWORK_CEILING),
        "{v}"
    );
}

#[tokio::test]
async fn local_sessions_take_the_vm_tier_unless_the_owner_switches_back() {
    let rig = rig(Policy::default(), Some(FakeVm { broken: false }));
    let v = rig.run("ver").await;
    assert_eq!(v["stdout"], "from the vm", "{v}");
    let native = Policy {
        vm: false,
        ..Policy::default()
    };
    rig.host.apply(&native);
    let v = rig.run("echo native").await;
    assert_eq!(v["stdout"].as_str().unwrap().trim(), "native", "{v}");
    assert!(v["sandbox"].as_str().unwrap().starts_with(NATIVE_LIMITS));
}

#[tokio::test]
async fn a_broken_vm_tier_falls_back_to_native_never_to_the_host() {
    let rig = rig(Policy::default(), Some(FakeVm { broken: true }));
    let v = rig.run("echo %USERPROFILE%").await;
    let profile = v["stdout"].as_str().unwrap_or_default();
    assert!(profile.contains("regent-sandbox"), "ran on the host? {v}");
    assert!(v["sandbox"].as_str().unwrap().starts_with(NATIVE_LIMITS));
}

fn p50(mut samples: Vec<Duration>) -> Duration {
    samples.sort();
    samples[samples.len() / 2]
}

/// Budget: at most 50 ms per command over a plain spawn, through the whole
/// terminal tool (the tier pick, the session's held sandbox, the note).
#[tokio::test]
#[ignore = "bench: run alone with --ignored"]
async fn budget_terminal_overhead_per_command_is_at_most_50ms() {
    let rig = rig(Policy::default(), None);
    let plain = TerminalTool::with_backend(Arc::new(LocalBackend));
    let ctx = ToolContext::new(rig.ws(), Arc::new(DenyAll));
    let started = Instant::now();
    rig.run("exit 0").await;
    println!(
        "first command (builds the session's sandbox): {:?}",
        started.elapsed()
    );
    let (mut host, mut boxed) = (Vec::new(), Vec::new());
    for i in 0..22 {
        let t = Instant::now();
        plain
            .execute(json!({"command": "exit 0"}), &ctx)
            .await
            .unwrap();
        let h = t.elapsed();
        let t = Instant::now();
        let v = rig.run("exit 0").await;
        assert_eq!(v["exit_code"], 0, "{v}");
        if i >= 2 {
            host.push(h);
            boxed.push(t.elapsed());
        }
    }
    let (host, boxed) = (p50(host), p50(boxed));
    let over = boxed.saturating_sub(host);
    println!("terminal: plain {host:?}, sandboxed {boxed:?}, overhead {over:?}");
    assert!(over <= Duration::from_millis(50), "{over:?}");
}
