//! A stand-in for GitHub's release page, on this computer.

use sha2::{Digest, Sha256};
use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};
use tauri::Url;

pub const NAME: &str = "Regent.Setup_0.3.0_x64-setup.exe";
/// At the end of an answer: say nothing more, but don't hang up.
pub const QUIET: &[u8] = b"<quiet>";
/// The paths that were asked for.
pub type Asked = Arc<Mutex<Vec<String>>>;

/// Gives each path its raw answer, and the port it runs on to make one with.
pub fn github(answers: impl Fn(&str, u16) -> Vec<u8> + Send + 'static) -> (Url, Asked) {
    let door = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = door.local_addr().unwrap().port();
    let asked = Asked::default();
    let log = Arc::clone(&asked);
    std::thread::spawn(move || {
        for caller in door.incoming() {
            let mut caller = caller.unwrap();
            let (mut request, mut byte) = (Vec::new(), [0u8]);
            while !request.ends_with(b"\r\n\r\n") && caller.read(&mut byte).unwrap_or(0) == 1 {
                request.push(byte[0]);
            }
            let request = String::from_utf8_lossy(&request).into_owned();
            let path = request.split(' ').nth(1).unwrap_or_default().to_owned();
            log.lock().unwrap().push(path.clone());
            let answer = answers(&path, port);
            if let Some(start) = answer.strip_suffix(QUIET) {
                let _ = caller.write_all(start);
                // Until the other side gives up.
                let _ = caller.read(&mut byte);
            } else {
                let _ = caller.write_all(&answer);
            }
        }
    });
    let address = format!("http://127.0.0.1:{port}/download/v0.3.0/{NAME}");
    (Url::parse(&address).unwrap(), asked)
}

pub fn ok(body: &[u8]) -> Vec<u8> {
    let head = format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n", body.len());
    [head.as_bytes(), body].concat()
}

pub fn sent_on(to: &str) -> Vec<u8> {
    format!("HTTP/1.1 302 Found\r\nLocation: {to}\r\nContent-Length: 0\r\n\r\n").into_bytes()
}

pub const GONE: &[u8] = b"HTTP/1.1 404 Not Found\r\nContent-Length: 9\r\n\r\nNot Found";

/// The checksum file for `body`, as the release workflow writes it.
pub fn sums(body: &[u8]) -> Vec<u8> {
    ok(format!(
        "{:x}  Regent Setup_0.3.0_x64-setup.exe\r\n",
        Sha256::digest(body)
    )
    .as_bytes())
}
