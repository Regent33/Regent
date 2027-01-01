//! Unit tests for `sandboxed`: which tier a session's terminal takes, and
//! that a session keeps one sandbox. The VM tier is a fake here (the real
//! one is task V2); nothing in these tests runs on the bare host unless the
//! owner switched the sandbox off, and a marker file proves it.

use super::*;
use crate::domain::contracts::DenyAll;
use crate::infra::terminal::TerminalTool;
use crate::{ToolContext, ToolExecutor};
use async_trait::async_trait;
use regent_sandbox::{CommandOutput as Ran, RemoveReport, SandboxError, VmSession, VmSpec};
use serde_json::{Value, json};
use std::sync::atomic::{AtomicUsize, Ordering};

/// A VM route that is ready (or says so) and echoes what it was asked.
#[derive(Default)]
struct FakeVm {
    broken: bool,
    starts: AtomicUsize,
    stops: Arc<AtomicUsize>,
}

struct FakeSession(Arc<AtomicUsize>);

#[async_trait]
impl VmHost for FakeVm {
    fn status(&self) -> VmStatus {
        VmStatus::Ready
    }
    async fn start(&self, _spec: &VmSpec) -> Result<Box<dyn VmSession>, SandboxError> {
        if self.broken {
            return Err(SandboxError::Channel("the guest never answered".into()));
        }
        self.starts.fetch_add(1, Ordering::SeqCst);
        Ok(Box::new(FakeSession(Arc::clone(&self.stops))))
    }
    async fn remove(&self) -> Result<RemoveReport, SandboxError> {
        Ok(RemoveReport::default())
    }
}

#[async_trait]
impl VmSession for FakeSession {
    async fn run(&self, cmd: &str, cwd: &str, _t: Duration) -> Result<Ran, SandboxError> {
        let stdout = format!("vm ran {cmd} in {cwd}").into_bytes();
        Ok(Ran {
            code: Some(0),
            stdout,
            ..Ran::default()
        })
    }
    async fn stop(&self) {}
}

impl Drop for FakeSession {
    fn drop(&mut self) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
}

/// The line about the command, with what it said beside it.
fn read_back(out: &str) -> Value {
    let (about, said) = out.split_once('\n').unwrap_or((out, ""));
    let mut about: Value = serde_json::from_str(about).unwrap();
    let (stdout, stderr) = said.split_once("\n[stderr]\n").unwrap_or((said, ""));
    if about.get("exit_code").is_some() {
        about["stdout"] = stdout.into();
        about["stderr"] = stderr.into();
    }
    about
}

struct Rig {
    dir: tempfile::TempDir,
    host: Arc<SandboxHost>,
}

impl Rig {
    fn ws(&self) -> PathBuf {
        self.dir.path().join("ws")
    }

    /// A terminal for session `sid`, untrusted or not, in the workspace.
    async fn run(&self, sid: &str, untrusted: bool, command: &str) -> Value {
        let cell = Arc::new(OnceLock::new());
        cell.set(sid.to_owned()).unwrap();
        let tool = TerminalTool::with_backend(Arc::new(SandboxedBackend::new(
            Arc::clone(&self.host),
            cell,
        )));
        let ctx = ToolContext::new(self.ws(), Arc::new(DenyAll)).with_artifacts_dir(self.ws());
        let ctx = if untrusted { ctx.untrusted() } else { ctx };
        let out = tool.execute(json!({"command": command}), &ctx).await;
        read_back(&out.unwrap())
    }
}

/// A fake home and workspace; `native` is what the host's own mechanism
/// reports, `vm` the VM route.
fn rig(policy: Policy, native: NativeStatus, vm: Option<Arc<FakeVm>>) -> Rig {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    std::fs::create_dir_all(dir.path().join("ws")).unwrap();
    std::fs::create_dir_all(home.join(".regent")).unwrap();
    let mut host = SandboxHost::new(home.clone(), home.join(".regent"), policy).with_native(native);
    if let Some(vm) = vm {
        host = host.with_vm(vm);
    }
    Rig {
        dir,
        host: Arc::new(host),
    }
}

fn missing() -> NativeStatus {
    NativeStatus::Missing("install bubblewrap (apt install bubblewrap)".into())
}

/// `echo` into a marker in the workspace: it exists only if the command ran.
fn marker(rig: &Rig) -> (String, PathBuf) {
    let file = rig.ws().join("ran.txt");
    (format!("echo ran> \"{}\"", file.display()), file)
}

#[tokio::test]
async fn untrusted_sessions_cannot_disable_the_sandbox() {
    let off = Policy {
        enabled: false,
        ..Policy::default()
    };
    let rig = rig(off, NativeStatus::Ready, None);
    let (command, file) = marker(&rig);
    let v = rig.run("chat", true, &command).await;
    let error = v["error"].as_str().unwrap_or_default();
    assert!(error.contains("VM sandbox"), "{v}");
    assert!(!file.exists(), "a chat-platform command ran unsandboxed");
    // The owner's own session, with the sandbox off, runs on the host.
    let v = rig.run("mine", false, &command).await;
    assert_eq!(v["exit_code"], 0, "{v}");
    assert!(file.exists());
}

#[tokio::test]
async fn a_missing_mechanism_refuses_with_a_hint() {
    let rig = rig(Policy::default(), missing(), None);
    let (command, file) = marker(&rig);
    let v = rig.run("mine", false, &command).await;
    let error = v["error"].as_str().unwrap_or_default();
    assert!(error.contains("apt install bubblewrap"), "{v}");
    assert!(error.contains("not run"), "{v}");
    assert!(!file.exists(), "refused, yet it ran");
}

#[tokio::test]
async fn untrusted_sessions_take_the_vm_tier_when_it_is_ready() {
    let vm = Arc::new(FakeVm::default());
    let rig = rig(
        Policy::default(),
        NativeStatus::Ready,
        Some(Arc::clone(&vm)),
    );
    let v = rig.run("chat", true, "uname").await;
    assert_eq!(v["stdout"], "vm ran uname in /work", "{v}");
    assert!(v["sandbox"].as_str().unwrap().contains("VM sandbox"), "{v}");
    assert_eq!(vm.starts.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn a_broken_vm_tier_falls_back_to_native_never_to_the_host() {
    let broken = Arc::new(FakeVm {
        broken: true,
        ..FakeVm::default()
    });
    // No native tier either: refused, never the host.
    let rig = rig(Policy::default(), missing(), Some(broken));
    let (command, file) = marker(&rig);
    let v = rig.run("mine", false, &command).await;
    let error = v["error"].as_str().unwrap_or_default();
    assert!(error.contains("the guest never answered"), "{v}");
    assert!(error.contains("apt install bubblewrap"), "{v}");
    assert!(!file.exists(), "a broken VM tier fell through to the host");
    // A chat session with a broken VM tier is refused too.
    let v = rig.run("chat", true, &command).await;
    assert!(v["error"].as_str().unwrap().contains("VM sandbox"), "{v}");
    assert!(!file.exists());
}

#[tokio::test]
async fn a_session_keeps_one_sandbox_until_the_policy_changes() {
    let vm = Arc::new(FakeVm::default());
    let rig = rig(Policy::default(), missing(), Some(Arc::clone(&vm)));
    for _ in 0..3 {
        rig.run("one", false, "ver").await;
    }
    assert_eq!(
        vm.starts.load(Ordering::SeqCst),
        1,
        "one sandbox per session"
    );
    rig.run("two", false, "ver").await;
    assert_eq!(
        vm.starts.load(Ordering::SeqCst),
        2,
        "another session, its own"
    );
    let wider = Policy {
        allow_domains: vec!["example.com".into()],
        ..Policy::default()
    };
    rig.host.apply(&wider);
    rig.run("one", false, "ver").await;
    assert_eq!(
        vm.starts.load(Ordering::SeqCst),
        3,
        "rebuilt for the new policy"
    );
    rig.host.apply(&wider);
    rig.run("one", false, "ver").await;
    assert_eq!(
        vm.starts.load(Ordering::SeqCst),
        3,
        "the same policy keeps it"
    );
}

#[tokio::test]
async fn an_idle_session_lets_its_sandbox_go() {
    let vm = Arc::new(FakeVm::default());
    let rig = rig(Policy::default(), missing(), Some(Arc::clone(&vm)));
    rig.run("one", false, "ver").await;
    rig.host.release_idle(Duration::ZERO, Duration::MAX);
    assert_eq!(vm.stops.load(Ordering::SeqCst), 0, "still fresh");
    rig.host.release_idle(Duration::MAX, Duration::ZERO);
    // The drop runs on a blocking thread.
    for _ in 0..100 {
        if vm.stops.load(Ordering::SeqCst) == 1 {
            break;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    assert_eq!(vm.stops.load(Ordering::SeqCst), 1, "released when idle");
    rig.run("one", false, "ver").await;
    assert_eq!(vm.starts.load(Ordering::SeqCst), 2, "built again on demand");
}

#[test]
fn the_status_names_each_kind_of_sessions_tier() {
    let vm = Arc::new(FakeVm::default());
    let rig = rig(Policy::default(), NativeStatus::Ready, None);
    assert_eq!(rig.host.tier(SessionTrust::Local), Ok(Tier::Native));
    assert!(rig.host.tier(SessionTrust::ChatPlatform).is_err());
    let rig = self::rig(Policy::default(), NativeStatus::Ready, Some(vm));
    assert_eq!(rig.host.tier(SessionTrust::ChatPlatform), Ok(Tier::Vm));
    let native = Policy {
        vm: false,
        ..Policy::default()
    };
    rig.host.apply(&native);
    assert_eq!(rig.host.tier(SessionTrust::Local), Ok(Tier::Native));
    assert_eq!(rig.host.tier(SessionTrust::ChatPlatform), Ok(Tier::Vm));
}
