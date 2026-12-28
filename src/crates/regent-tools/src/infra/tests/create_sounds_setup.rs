//! `setup_sounds`: a pinned install, a chat platform, and the licence. A
//! fake fetcher stands in for the network, so nothing downloads.

use super::sounds_setup::{PACK, SetupSoundsTool};
use super::sounds_tests::{pack_files, run};
use crate::domain::contracts::{ApprovalDecision, ApprovalHandler};
use crate::domain::entities::ToolContext;
use crate::infra::video::{Fetcher, Pin};
use async_trait::async_trait;
use serde_json::json;
use std::io::Write;
use std::path::Path;
use std::sync::{Arc, Mutex};

fn zip_of(files: &[(&str, &[u8])], extra: Option<&str>) -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let opts = zip::write::SimpleFileOptions::default();
    for (name, bytes) in files {
        zip.start_file(format!("regent-sounds-v1/{name}"), opts)
            .unwrap();
        zip.write_all(bytes).unwrap();
    }
    if let Some(evil) = extra {
        zip.start_file(evil, opts).unwrap();
        zip.write_all(b"x").unwrap();
    }
    zip.finish().unwrap().into_inner()
}

struct Approver {
    answer: ApprovalDecision,
    asked: Mutex<Vec<String>>,
}

impl Approver {
    fn new(answer: ApprovalDecision) -> Self {
        Self {
            answer,
            asked: Mutex::default(),
        }
    }
}

#[async_trait]
impl ApprovalHandler for Approver {
    async fn request(&self, tool: &str, action: &str, _reason: &str) -> ApprovalDecision {
        self.asked.lock().unwrap().push(format!("{tool}: {action}"));
        self.answer.clone()
    }
}

struct Fake(Vec<u8>, Mutex<usize>);

#[async_trait]
impl Fetcher for Fake {
    async fn fetch(&self, _url: &str, dest: &Path) -> Result<(), String> {
        *self.1.lock().unwrap() += 1;
        std::fs::write(dest, &self.0).map_err(|e| e.to_string())
    }
}

/// A tool whose pin matches `zip`, and a session in a fresh home.
fn rig(
    zip: Vec<u8>,
    answer: ApprovalDecision,
) -> (
    tempfile::TempDir,
    Arc<Approver>,
    Arc<Fake>,
    ToolContext,
    Pin,
) {
    let home = tempfile::tempdir().unwrap();
    let file = home.path().join("probe.zip");
    std::fs::write(&file, &zip).unwrap();
    let hash = crate::infra::video::sha256_of(&file);
    std::fs::remove_file(file).unwrap();
    let pin = Pin {
        sha256: Box::leak(hash.into_boxed_str()),
        bytes: zip.len() as u64,
        ..PACK
    };
    let approver = Arc::new(Approver::new(answer));
    let ctx = ToolContext::new(home.path().to_path_buf(), approver.clone())
        .with_regent_home(home.path().to_path_buf());
    (home, approver, Arc::new(Fake(zip, Mutex::new(0))), ctx, pin)
}

#[tokio::test]
async fn setup_sounds_pins_url_size_and_hash() {
    // The shipped pin is the published asset (sounds-v1, 2026-11-28).
    assert_eq!((PACK.bytes, &PACK.sha256[..8]), (3_103_214, "BEB7A9F9"));
    // The approval names it all, and the pack lands.
    let (home, approver, fake, ctx, pin) =
        rig(zip_of(&pack_files(true), None), ApprovalDecision::Approve);
    let v = run(&SetupSoundsTool::with(fake.clone(), pin), json!({}), &ctx).await;
    assert_eq!(v["ok"], true, "{v}");
    let asked = approver.asked.lock().unwrap().join("\n");
    for needed in [PACK.url, pin.sha256, "CC0", "setup_sounds"] {
        assert!(asked.contains(needed), "{needed} in {asked}");
    }
    let pack = home.path().join("media/sounds/v1");
    assert!(pack.join("index.json").is_file() && pack.join("whoosh/air-long.ogg").is_file());
    assert_eq!(v["sounds"], 4, "{v}");
    // A wrong hash installs nothing.
    let (home, _a, fake, ctx, pin) =
        rig(zip_of(&pack_files(true), None), ApprovalDecision::Approve);
    let other = Pin {
        sha256: "AB".repeat(32).leak(),
        ..pin
    };
    let v = run(&SetupSoundsTool::with(fake, other), json!({}), &ctx).await;
    assert!(v["error"].as_str().unwrap().contains("SHA-256"), "{v}");
    assert!(!home.path().join("media/sounds/v1").exists());
}

#[tokio::test]
async fn setup_sounds_is_refused_on_chat_platforms() {
    let (_home, approver, fake, ctx, pin) =
        rig(zip_of(&pack_files(true), None), ApprovalDecision::Approve);
    let v = run(
        &SetupSoundsTool::with(fake.clone(), pin),
        json!({}),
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
    assert!(approver.asked.lock().unwrap().is_empty() && *fake.1.lock().unwrap() == 0);
}

#[tokio::test]
async fn the_pack_carries_its_licence() {
    let (home, _a, fake, ctx, pin) =
        rig(zip_of(&pack_files(false), None), ApprovalDecision::Approve);
    let v = run(&SetupSoundsTool::with(fake, pin), json!({}), &ctx).await;
    assert!(v["error"].as_str().unwrap().contains("LICENSE.txt"), "{v}");
    assert!(!home.path().join("media/sounds/v1").exists());
    // A zip entry that climbs out is never written.
    let (home, _a, fake, ctx, pin) = rig(
        zip_of(&pack_files(true), Some("../../evil.txt")),
        ApprovalDecision::Approve,
    );
    let v = run(&SetupSoundsTool::with(fake, pin), json!({}), &ctx).await;
    assert!(v["error"].is_string(), "{v}");
    assert!(!home.path().join("evil.txt").exists() && !home.path().join("media/evil.txt").exists());
}

/// A real built pack (scripts/dev/build-sound-pack.ps1) installs through the
/// same path a user's approval takes: `REGENT_SOUND_PACK=<zip> cargo test
/// -p regent-tools --lib -- --ignored a_built_pack_installs`.
#[tokio::test]
#[ignore = "needs a built pack in REGENT_SOUND_PACK"]
async fn a_built_pack_installs() {
    let zip =
        std::fs::read(std::env::var("REGENT_SOUND_PACK").expect("REGENT_SOUND_PACK")).unwrap();
    let (home, _a, fake, ctx, pin) = rig(zip, ApprovalDecision::Approve);
    let v = run(&SetupSoundsTool::with(fake, pin), json!({}), &ctx).await;
    assert_eq!(v["ok"], true, "{v}");
    assert!(v["sounds"].as_u64().unwrap() >= 100, "{v}");
    assert!(home.path().join("media/sounds/v1/LICENSE.txt").is_file());
}

#[tokio::test]
async fn setup_sounds_repairs_a_pack_with_a_missing_clip() {
    let (home, _, fake, ctx, pin) = rig(zip_of(&pack_files(true), None), ApprovalDecision::Approve);
    let tool = SetupSoundsTool::with(fake.clone(), pin);
    let first = run(&tool, json!({}), &ctx).await;
    assert_eq!(first["ok"], true);
    let clip = home.path().join("media/sounds/v1/whoosh/air-long.ogg");
    std::fs::remove_file(&clip).unwrap();
    let repaired = run(&tool, json!({}), &ctx).await;
    assert_eq!(repaired["ok"], true);
    assert!(clip.is_file(), "repair skipped a missing sound");
    assert_eq!(*fake.1.lock().unwrap(), 2);
}
