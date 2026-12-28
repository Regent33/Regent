//! `setup_matting`: the pin, the approval, a bad download and a chat
//! platform. A fake fetcher stands in for the network: nothing downloads.

use super::download::Fetcher;
use super::ffmpeg_setup::sha256_hex;
use super::matting_setup::{MODNET, SetupMattingTool};
use super::pinned::Pin;
use crate::domain::contracts::{ApprovalDecision, ApprovalHandler, ToolExecutor};
use crate::domain::entities::ToolContext;
use async_trait::async_trait;
use regent_media::infra::matte::MATTE_MODEL;
use serde_json::{Value, json};
use std::path::Path;
use std::sync::{Arc, Mutex};

struct Approver {
    answer: ApprovalDecision,
    asked: Mutex<Vec<String>>,
}

#[async_trait]
impl ApprovalHandler for Approver {
    async fn request(&self, tool: &str, action: &str, _reason: &str) -> ApprovalDecision {
        self.asked.lock().unwrap().push(format!("{tool}: {action}"));
        self.answer.clone()
    }
}

/// Writes `bytes` wherever it is asked to download to.
struct Fake {
    bytes: &'static [u8],
    fetched: Mutex<Vec<String>>,
}

#[async_trait]
impl Fetcher for Fake {
    async fn fetch(&self, url: &str, dest: &Path) -> Result<(), String> {
        self.fetched.lock().unwrap().push(url.to_owned());
        std::fs::write(dest, self.bytes).map_err(|e| e.to_string())
    }
}

fn rig(
    answer: ApprovalDecision,
    bytes: &'static [u8],
) -> (tempfile::TempDir, Arc<Approver>, Arc<Fake>, ToolContext) {
    let home = tempfile::tempdir().unwrap();
    let approver = Arc::new(Approver {
        answer,
        asked: Mutex::default(),
    });
    let fake = Arc::new(Fake {
        bytes,
        fetched: Mutex::default(),
    });
    let ctx = ToolContext::new(home.path().to_path_buf(), approver.clone())
        .with_regent_home(home.path().to_path_buf());
    (home, approver, fake, ctx)
}

async fn run(tool: &SetupMattingTool, ctx: &ToolContext) -> Value {
    serde_json::from_str(&tool.execute(json!({}), ctx).await.unwrap()).unwrap()
}

#[tokio::test]
async fn setup_matting_names_url_size_hash_and_licence() {
    let (home, approver, fake, ctx) = rig(ApprovalDecision::Deny, b"x");
    let v = run(&SetupMattingTool::with(fake.clone(), MODNET), &ctx).await;
    assert!(v["error"].as_str().unwrap().contains("denied"), "{v}");
    let asked = approver.asked.lock().unwrap().join("\n");
    for needed in [
        MODNET.url,
        MODNET.sha256,
        "25.9 MB",
        "Apache-2.0",
        "setup_matting",
    ] {
        assert!(asked.contains(needed), "{needed} in {asked}");
    }
    // Pinned to a commit, never to a branch that can move.
    assert!(!MODNET.url.contains("/main/") && MODNET.url.contains("/resolve/fa2fa546"));
    assert!(fake.fetched.lock().unwrap().is_empty());
    assert!(!home.path().join(MATTE_MODEL).exists());
}

#[tokio::test]
async fn a_wrong_hash_installs_nothing() {
    let (home, _approver, fake, ctx) = rig(ApprovalDecision::Approve, b"not the model");
    let v = run(&SetupMattingTool::with(fake.clone(), MODNET), &ctx).await;
    let error = v["error"].as_str().unwrap();
    assert!(
        error.contains("SHA-256") && error.contains("nothing was installed"),
        "{v}"
    );
    let dir = home.path().join(MATTE_MODEL);
    let dir = dir.parent().unwrap();
    assert_eq!(
        std::fs::read_dir(dir).unwrap().count(),
        0,
        "no model, no leftover"
    );
}

#[tokio::test]
async fn the_right_bytes_install_once() {
    let (home, approver, fake, ctx) = rig(ApprovalDecision::Approve, b"model bytes");
    let probe = home.path().join("probe");
    std::fs::write(&probe, b"model bytes").unwrap();
    let hash: &'static str = Box::leak(sha256_hex(&probe).unwrap().into_boxed_str());
    let pin = Pin {
        sha256: hash,
        ..MODNET
    };
    let tool = SetupMattingTool::with(fake.clone(), pin);
    assert_eq!(run(&tool, &ctx).await["ok"], true);
    assert_eq!(
        std::fs::read(home.path().join(MATTE_MODEL)).unwrap(),
        b"model bytes"
    );
    let again = run(&tool, &ctx).await;
    assert_eq!(again["already_installed"], true, "{again}");
    assert_eq!(fake.fetched.lock().unwrap().len(), 1);
    assert_eq!(approver.asked.lock().unwrap().len(), 1, "asked once");
}

#[tokio::test]
async fn setup_matting_is_refused_on_chat_platforms() {
    let (_home, approver, fake, ctx) = rig(ApprovalDecision::Approve, b"x");
    let v = run(
        &SetupMattingTool::with(fake.clone(), MODNET),
        &ctx.untrusted(),
    )
    .await;
    assert!(
        v["error"]
            .as_str()
            .unwrap()
            .contains("session the user started"),
        "{v}"
    );
    assert!(approver.asked.lock().unwrap().is_empty() && fake.fetched.lock().unwrap().is_empty());
}

/// By hand, for the matte speed gate: the real pinned, hash-checked download
/// into `REGENT_MATTE_HOME` (a throwaway Regent home), approved here. It
/// fetches the pinned MODNet file and nothing else.
#[tokio::test]
#[ignore = "downloads the real 26 MB model; run by hand with REGENT_MATTE_HOME"]
async fn the_pinned_model_installs_into_a_throwaway_home() {
    let home = std::env::var_os("REGENT_MATTE_HOME").expect("REGENT_MATTE_HOME");
    let approver = Arc::new(Approver {
        answer: ApprovalDecision::Approve,
        asked: Mutex::default(),
    });
    let ctx = ToolContext::new(home.clone().into(), approver).with_regent_home(home.into());
    let v = run(&SetupMattingTool::real(), &ctx).await;
    assert_eq!(v["ok"], true, "{v}");
}
