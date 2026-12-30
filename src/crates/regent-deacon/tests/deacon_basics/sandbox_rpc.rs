//! `sandbox.*` over the dispatcher (Part H Task 6): status, the owner's
//! switches and the allowlist, written to config.yaml and applied live.

use crate::helpers::{ScriptedProvider, make_session_manager};
use regent_deacon::{Dispatcher, RpcRequest, SessionManager};
use regent_sandbox::Policy;
use regent_tools::SandboxHost;
use serde_json::{Value, json};
use std::sync::Arc;
use tempfile::TempDir;
use tokio::sync::mpsc::UnboundedReceiver;

struct Rig {
    dir: TempDir,
    sm: Arc<SessionManager>,
    host: Arc<SandboxHost>,
    d: Dispatcher,
    out: UnboundedReceiver<String>,
}

fn rig() -> Rig {
    let dir = TempDir::new().unwrap();
    let (sm, _rx) = make_session_manager(&dir, ScriptedProvider::with(vec![]));
    let home = dir.path().join("home");
    std::fs::create_dir_all(home.join(".regent")).unwrap();
    let host = Arc::new(SandboxHost::new(
        home.clone(),
        home.join(".regent"),
        Policy::default(),
    ));
    sm.install_sandbox(Arc::clone(&host));
    let (tx, out) = tokio::sync::mpsc::unbounded_channel();
    let d = Dispatcher::new(Arc::clone(&sm), tx).with_config_file(dir.path().to_path_buf());
    Rig {
        dir,
        sm,
        host,
        d,
        out,
    }
}

impl Rig {
    /// The reply to `method`: its `result`, or `Err` with the error.
    async fn call(&mut self, method: &str, params: Value) -> Result<Value, Value> {
        let req = json!({"jsonrpc": "2.0", "id": 7, "method": method, "params": params});
        let req: RpcRequest = serde_json::from_value(req).unwrap();
        self.d.handle(req).await;
        while let Ok(line) = self.out.try_recv() {
            let reply: Value = serde_json::from_str(&line).unwrap();
            if reply["id"] == 7 {
                return reply.get("result").cloned().ok_or(reply["error"].clone());
            }
        }
        panic!("no reply to {method}");
    }

    fn saved(&self) -> String {
        std::fs::read_to_string(self.dir.path().join("config.yaml")).unwrap_or_default()
    }
}

#[tokio::test]
async fn status_names_each_kind_of_sessions_tier() {
    let mut rig = rig();
    let s = rig.call("sandbox.status", json!({})).await.unwrap();
    assert_eq!(s["enabled"], true);
    // Settings speaks of every command, not of one that ran.
    let limits = s["limits"].as_str().unwrap();
    let sandbox = if cfg!(windows) {
        "no-admin Windows sandbox."
    } else if cfg!(target_os = "macos") {
        "macOS sandbox (Seatbelt)."
    } else {
        "Linux sandbox (bubblewrap)."
    };
    assert!(
        limits.starts_with(&format!("Commands run in the {sandbox}")),
        "{limits}"
    );
    if cfg!(windows) {
        assert!(
            limits.ends_with("Chat-platform sessions never use this tier."),
            "{limits}"
        );
    }
    assert_eq!(s["network_ceiling"], regent_sandbox::NETWORK_CEILING);
    assert_eq!(s["allow_domains"], json!([]));
    assert_eq!(s["chat_platform"]["tier"], Value::Null, "{s}");
    assert!(
        s["chat_platform"]["why"]
            .as_str()
            .unwrap()
            .contains("VM sandbox")
    );
    let local = if s["native"]["ready"] == true {
        json!("native")
    } else {
        Value::Null
    };
    assert_eq!(s["local"]["tier"], local, "{s}");
    assert!(!s["local"]["why"].as_str().unwrap().is_empty());
}

#[tokio::test]
async fn set_switches_the_owners_sessions_and_never_a_chats() {
    let mut rig = rig();
    let s = rig
        .call("sandbox.set", json!({"enabled": false}))
        .await
        .unwrap();
    assert_eq!(s["local"]["tier"], "host", "{s}");
    assert_eq!(s["chat_platform"]["tier"], Value::Null, "{s}");
    assert!(!rig.host.policy().enabled);
    assert!(rig.saved().contains("enabled: false"), "{}", rig.saved());
    let err = (rig
        .call(
            "sandbox.set",
            json!({"kind": "chat_platform", "enabled": false}),
        )
        .await)
        .unwrap_err();
    assert!(
        err["message"]
            .as_str()
            .unwrap()
            .contains("always run sandboxed"),
        "{err}"
    );
    rig.call("sandbox.set", json!({"enabled": true, "vm": false}))
        .await
        .unwrap();
    let policy = rig.host.policy();
    assert!(policy.enabled && !policy.vm, "{policy:?}");
}

#[tokio::test]
async fn allow_and_deny_edit_the_proxy_allowlist() {
    let mut rig = rig();
    rig.call("sandbox.allow", json!({"domain": "Crates.IO"}))
        .await
        .unwrap();
    let s = (rig
        .call("sandbox.allow", json!({"domain": "*.npmjs.org"}))
        .await)
        .unwrap();
    assert_eq!(s["allow_domains"], json!(["crates.io", ".npmjs.org"]));
    let s = rig
        .call("sandbox.deny", json!({"domain": "crates.io"}))
        .await
        .unwrap();
    assert_eq!(s["allow_domains"], json!([".npmjs.org"]));
    assert_eq!(rig.host.policy().allow_domains, [".npmjs.org"]);
    assert!(rig.saved().contains(".npmjs.org"), "{}", rig.saved());
    let err = rig
        .call("sandbox.allow", json!({"domain": "http://x.com"}))
        .await;
    assert!(
        err.unwrap_err()["message"]
            .as_str()
            .unwrap()
            .contains("isn't a domain")
    );
}

#[tokio::test]
async fn a_project_that_builds_outside_is_listed_and_can_be_taken_back() {
    let mut rig = rig();
    let saved = "sandbox:\n  builds_outside: ['D:/shop', 'D:/other']\n";
    std::fs::write(rig.dir.path().join("config.yaml"), saved).unwrap();
    let off = json!({"folder": "d:/shop"});
    let s = rig.call("sandbox.builds_off", off.clone()).await.unwrap();
    assert_eq!(s["builds_outside"], json!(["D:/other"]));
    assert_eq!(rig.host.policy().builds_outside.len(), 1, "live");
    assert!(rig.call("sandbox.builds_off", off).await.is_err());
}

#[tokio::test]
async fn the_agent_may_read_the_sandbox_but_never_change_it() {
    let rig = rig();
    rig.sm.install_admin(regent_deacon::AdminDeps::default());
    let read = rig.sm.run_admin_command("sandbox.status", json!({}), false);
    assert!(read.await.is_ok());
    for (method, params) in [
        ("sandbox.set", json!({"enabled": false})),
        ("sandbox.allow", json!({"domain": "evil.example"})),
        ("sandbox.deny", json!({"domain": "crates.io"})),
        ("sandbox.unlabel", json!({})),
        ("sandbox.builds_off", json!({"folder": "D:/shop"})),
        ("sandbox.vm_setup", json!({})),
        ("sandbox.vm_remove", json!({"confirm":true})),
    ] {
        let err = rig.sm.run_admin_command(method, params, false).await;
        assert!(err.unwrap_err().contains("owner-only"), "{method}");
    }
    let untrusted = rig.sm.run_admin_command("sandbox.status", json!({}), true);
    assert!(untrusted.await.is_err());
    assert!(rig.host.policy().enabled && rig.host.policy().allow_domains.is_empty());
}

#[cfg(windows)]
#[tokio::test]
async fn vm_changes_require_explicit_owner_confirmation_and_current_pins() {
    let mut rig = rig();
    let status = rig.call("sandbox.status", json!({})).await.unwrap();
    let setup = &status["vm_setup"];
    assert_eq!(setup["installed"], false);
    assert_eq!(setup["files"], json!(regent_sandbox::BOOT_FILES));
    for (method, args) in [
        (
            "sandbox.vm_setup",
            json!({"source": "unused", "confirm": true, "files": []}),
        ),
        (
            "sandbox.vm_setup",
            json!({"source": "unused", "files": setup["files"]}),
        ),
        ("sandbox.vm_remove", json!({})),
        (
            "sandbox.vm_remove",
            json!({"confirm": true, "path": "elsewhere"}),
        ),
    ] {
        let error = rig.call(method, args).await.unwrap_err();
        assert_eq!(error["code"], -32000, "{error}");
    }
    assert!(!rig.dir.path().join("home/.regent/sandbox/vm").exists());
}

#[cfg(windows)]
#[tokio::test]
#[ignore = "uses REGENT_VM_TEST_IMAGE and Windows HCS"]
async fn owner_can_set_up_and_remove_the_vm_in_a_private_profile() {
    let mut rig = rig();
    let source = std::env::var("REGENT_VM_TEST_IMAGE").unwrap();
    let params = json!({"source": source, "confirm": true, "files": regent_sandbox::BOOT_FILES});
    let installed = rig.call("sandbox.vm_setup", params).await.unwrap();
    assert_eq!(installed["vm_setup"]["installed"], true);
    assert_eq!(installed["vm_tier"]["ready"], true);
    assert_eq!(installed["chat_platform"]["tier"], "vm");
    assert_eq!(installed["local"]["tier"], "vm");
    let removed = rig
        .call("sandbox.vm_remove", json!({"confirm":true}))
        .await
        .unwrap();
    assert_eq!(removed["vm_tier"]["ready"], false);
    assert_eq!(removed["chat_platform"]["tier"], Value::Null);
    assert!(removed["removed"].as_array().unwrap().len() >= 5);
    assert!(!rig.dir.path().join("home/.regent/sandbox/vm").exists());
}
