//! `setup_ffmpeg`: the pins, the approval, and what happens to a bad download.
//! A fake fetcher stands in for the network: nothing here downloads anything.

use super::download::{Fetcher, Http};
use super::ffmpeg_setup::*;
use crate::domain::contracts::{ApprovalDecision, ApprovalHandler, ToolExecutor};
use crate::domain::entities::ToolContext;
use async_trait::async_trait;
use serde_json::{Value, json};
use std::io::Write;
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

/// Writes a zip of the right shape, but not the pinned one.
struct FakeZip {
    fetched: Mutex<Vec<String>>,
}

#[async_trait]
impl Fetcher for FakeZip {
    async fn fetch(&self, url: &str, dest: &Path) -> Result<(), String> {
        self.fetched.lock().unwrap().push(url.to_owned());
        make_zip(dest);
        Ok(())
    }
}

fn make_zip(dest: &Path) {
    let mut zip = zip::ZipWriter::new(std::fs::File::create(dest).unwrap());
    let opts = zip::write::SimpleFileOptions::default();
    for name in ["ffmpeg.exe", "ffprobe.exe", "ffplay.exe"] {
        zip.start_file(format!("ffmpeg-8.1.2-essentials_build/bin/{name}"), opts)
            .unwrap();
        zip.write_all(name.as_bytes()).unwrap();
    }
    zip.finish().unwrap();
}

fn rig(answer: ApprovalDecision) -> (tempfile::TempDir, Arc<Approver>, ToolContext) {
    let home = tempfile::tempdir().unwrap();
    let approver = Arc::new(Approver {
        answer,
        asked: Mutex::default(),
    });
    let ctx = ToolContext::new(home.path().to_path_buf(), approver.clone())
        .with_regent_home(home.path().to_path_buf());
    (home, approver, ctx)
}

async fn run(tool: &SetupFfmpegTool, ctx: &ToolContext) -> Value {
    serde_json::from_str(&tool.execute(json!({}), ctx).await.unwrap()).unwrap()
}

fn missing() -> bool {
    false
}

#[test]
fn setup_ffmpeg_pins_match_install_ps1() {
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../scripts/install.ps1");
    let text = std::fs::read_to_string(script).unwrap();
    assert!(
        text.contains(&format!("$FFMPEG_VERSION = \"{FFMPEG_VERSION}\"")),
        "version drifted"
    );
    assert!(
        text.contains(&format!("$FFMPEG_SHA256 = \"{FFMPEG_SHA256}\"")),
        "hash drifted"
    );
    assert!(url().contains(&format!("ffmpeg-{FFMPEG_VERSION}-essentials_build.zip")));
}

#[tokio::test]
async fn setup_ffmpeg_is_refused_on_chat_platforms() {
    let (_home, approver, ctx) = rig(ApprovalDecision::Approve);
    let fake = Arc::new(FakeZip {
        fetched: Mutex::default(),
    });
    let tool = SetupFfmpegTool::with(fake.clone(), missing, true);
    let v = run(&tool, &ctx.clone().untrusted()).await;
    assert!(
        v["error"]
            .as_str()
            .unwrap()
            .contains("session the user started"),
        "{v}"
    );
    assert!(approver.asked.lock().unwrap().is_empty() && fake.fetched.lock().unwrap().is_empty());
}

#[tokio::test]
async fn the_approval_names_url_version_and_hash_and_a_no_downloads_nothing() {
    let (home, approver, ctx) = rig(ApprovalDecision::Deny);
    let fake = Arc::new(FakeZip {
        fetched: Mutex::default(),
    });
    let v = run(&SetupFfmpegTool::with(fake.clone(), missing, true), &ctx).await;
    assert!(v["error"].as_str().unwrap().contains("denied"), "{v}");
    let asked = approver.asked.lock().unwrap().join("\n");
    for needed in [FFMPEG_VERSION, FFMPEG_SHA256, "gyan.dev", "setup_ffmpeg"] {
        assert!(asked.contains(needed), "{needed} in {asked}");
    }
    assert!(fake.fetched.lock().unwrap().is_empty());
    assert!(!home.path().join("bin").join("ffmpeg.exe").exists());
}

#[tokio::test]
async fn a_download_with_the_wrong_hash_installs_nothing() {
    let (home, _approver, ctx) = rig(ApprovalDecision::Approve);
    let fake = Arc::new(FakeZip {
        fetched: Mutex::default(),
    });
    let v = run(&SetupFfmpegTool::with(fake.clone(), missing, true), &ctx).await;
    assert!(v["error"].as_str().unwrap().contains("SHA-256"), "{v}");
    assert_eq!(fake.fetched.lock().unwrap().len(), 1);
    assert!(!home.path().join("bin").join("ffmpeg.exe").exists());
}

#[tokio::test]
async fn other_systems_get_the_install_hint_and_an_installed_ffmpeg_is_left_alone() {
    let (_home, approver, ctx) = rig(ApprovalDecision::Approve);
    let fake = Arc::new(FakeZip {
        fetched: Mutex::default(),
    });
    let v = run(&SetupFfmpegTool::with(fake.clone(), missing, false), &ctx).await;
    assert!(v["error"].as_str().unwrap().contains("install"), "{v}");
    let v = run(&SetupFfmpegTool::with(fake, || true, true), &ctx).await;
    assert_eq!(v["already_installed"], true);
    assert!(approver.asked.lock().unwrap().is_empty());
}

#[test]
fn only_ffmpeg_and_ffprobe_are_taken_from_the_zip_and_existing_files_are_kept() {
    let dir = tempfile::tempdir().unwrap();
    let zip = dir.path().join("a.zip");
    make_zip(&zip);
    let bin = dir.path().join("bin");
    std::fs::create_dir_all(&bin).unwrap();
    std::fs::write(bin.join("ffmpeg.exe"), b"mine").unwrap();
    let put = extract_missing(&zip, &bin).unwrap();
    assert_eq!(put, ["ffprobe.exe"]);
    assert_eq!(std::fs::read(bin.join("ffmpeg.exe")).unwrap(), b"mine");
    assert_eq!(
        std::fs::read(bin.join("ffprobe.exe")).unwrap(),
        b"ffprobe.exe"
    );
    assert!(!bin.join("ffplay.exe").exists());
    assert!(extract_missing(&dir.path().join("none.zip"), &bin).is_err());
}

/// A download past its cap stops and leaves no partial file (critic M12). The
/// server is local and sends no Content-Length: only the bytes can trip it.
#[tokio::test]
async fn a_download_past_its_cap_is_stopped_and_removed() {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let server = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/ffmpeg.zip", server.local_addr().unwrap());
    tokio::spawn(async move {
        let (mut s, _) = server.accept().await.unwrap();
        let _ = s.read(&mut [0u8; 2048]).await;
        let head = b"HTTP/1.1 200 OK\r\nConnection: close\r\n\r\n";
        let _ = s.write_all(head).await;
        let _ = s.write_all(&[7u8; 64 * 1024]).await;
    });
    let dir = tempfile::tempdir().unwrap();
    let dest = dir.path().join("ffmpeg.zip");
    let err = Http { cap: 1024 }.fetch(&url, &dest).await.unwrap_err();
    assert!(err.contains("cap"), "{err}");
    assert!(!dest.exists());
}

#[test]
fn a_stale_part_is_removed_before_extracting() {
    let dir = tempfile::tempdir().unwrap();
    let (zip, bin) = (dir.path().join("a.zip"), dir.path().join("bin"));
    make_zip(&zip);
    std::fs::create_dir_all(&bin).unwrap();
    std::fs::write(bin.join("ffmpeg.exe"), b"mine").unwrap();
    std::fs::write(bin.join("ffmpeg.exe.part"), b"left by a failed run").unwrap();
    extract_missing(&zip, &bin).unwrap();
    assert!(!bin.join("ffmpeg.exe.part").exists());
}

/// ffprobe.exe is stored uncompressed with one byte flipped, so its copy
/// fails the CRC check partway through.
#[test]
fn a_failed_copy_leaves_no_part() {
    let dir = tempfile::tempdir().unwrap();
    let (zip, bin) = (dir.path().join("bad.zip"), dir.path().join("bin"));
    let payload = b"PROBE-PAYLOAD-0123456789";
    let mut w = zip::ZipWriter::new(std::fs::File::create(&zip).unwrap());
    let stored =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    w.start_file("x/bin/ffmpeg.exe", stored).unwrap();
    w.write_all(b"ffmpeg").unwrap();
    w.start_file("x/bin/ffprobe.exe", stored).unwrap();
    w.write_all(payload).unwrap();
    w.finish().unwrap();
    let mut bytes = std::fs::read(&zip).unwrap();
    let at = bytes.windows(payload.len()).position(|x| x == payload);
    bytes[at.unwrap()] ^= 0xFF;
    std::fs::write(&zip, bytes).unwrap();
    std::fs::create_dir_all(&bin).unwrap();
    assert!(extract_missing(&zip, &bin).is_err());
    assert!(!bin.join("ffprobe.exe.part").exists());
    assert!(!bin.join("ffprobe.exe").exists());
}
