//! Unit tests for `video_analyze` (extracted for the file-size rule; same
//! module tree via #[path] — `use super::*` still sees the parent).

use super::*;
use crate::domain::contracts::DenyAll;
use std::sync::Arc;

#[test]
fn mime_by_extension() {
    assert_eq!(mime_for("a.webm"), "video/webm");
    assert_eq!(mime_for("clip.MOV"), "video/mov");
    assert_eq!(mime_for("x.mkv"), "video/mp4");
    assert_eq!(mime_for("noext"), "video/mp4");
}

#[tokio::test]
async fn resolves_a_local_video_and_missing_param_errors() {
    let dir = tempfile::tempdir().unwrap();
    tokio::fs::write(dir.path().join("v.mp4"), b"\x00\x00\x00fake")
        .await
        .unwrap();
    let ctx = ToolContext::new(dir.path().to_path_buf(), Arc::new(DenyAll));
    let (mime, _bytes) = resolve_video("v.mp4", &ctx).await.unwrap();
    assert_eq!(mime, "video/mp4");

    let out = VideoAnalyzeTool.execute(json!({}), &ctx).await.unwrap();
    assert!(out.contains("missing required parameter"), "got: {out}");
}

/// A server that answers with "go to the other one, and take it all along".
#[tokio::test]
async fn the_film_does_not_go_on_to_another_address() {
    use std::io::{Read, Write};
    let other = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    other.set_nonblocking(true).unwrap();
    let to = other.local_addr().unwrap();
    let first = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", first.local_addr().unwrap());
    let server = std::thread::spawn(move || {
        let (mut caller, _) = first.accept().unwrap();
        let _ = caller.read(&mut [0; 8192]).unwrap();
        let answer = "HTTP/1.1 307 Temporary Redirect\r\nConnection: close\r\nContent-Length: 0";
        write!(caller, "{answer}\r\nLocation: http://{to}/x\r\n\r\n").unwrap();
    });
    let said = call_video(
        &base,
        "m",
        "made-up",
        "what is it?",
        "data:video/mp4;base64,AAAA",
    );
    assert!(said.await.is_err());
    server.join().unwrap();
    assert!(other.accept().is_err(), "the film went on to the other one");
}
