//! Do web pages see the clicks, though the user's mouse is put back in the
//! same breath? A page of the test's own, in its own browser window
//! and profile.
//!
//! `#[ignore]`d: it clicks for real for a few seconds.
//!
//!   cargo test -p regent-tools --test computer_use_browser -- --ignored --nocapture
#![cfg(windows)]

use regent_tools::infra::computer_use::{Action, ClickKind, ComputerBackend, PowerShellBackend};
use regent_tools::infra::screen::capture::cursor_position;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

type Heard = Arc<Mutex<Vec<String>>>;

/// Serves the page and keeps what it says back.
async fn serve() -> (u16, Heard) {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let heard = Heard::default();
    let keep = Arc::clone(&heard);
    tokio::spawn(async move {
        while let Ok((mut socket, _)) = listener.accept().await {
            let keep = Arc::clone(&keep);
            tokio::spawn(async move {
                let mut buf = [0; 4096];
                let n = socket.read(&mut buf).await.unwrap_or(0);
                let request = String::from_utf8_lossy(&buf[..n]).into_owned();
                let path = request.split(' ').nth(1).unwrap_or("/");
                if let Some(said) = path.strip_prefix("/said?") {
                    keep.lock().unwrap().push(said.replace("%20", " "));
                }
                let body = include_str!("fixtures/practice_page.html");
                let answer = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: {}\r\n\
                     Connection: close\r\n\r\n{body}",
                    body.len()
                );
                let _ = socket.write_all(answer.as_bytes()).await;
            });
        }
    });
    (port, heard)
}

/// The test's own browser window, closed however the test ends.
struct Browser(std::process::Child);

impl Drop for Browser {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

async fn wait_for(heard: &Heard, start: &str) -> String {
    for _ in 0..300 {
        let found = heard
            .lock()
            .unwrap()
            .iter()
            .find(|s| s.starts_with(start))
            .cloned();
        if let Some(said) = found {
            return said;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    // Let go of the list first: a panic that holds it spoils it for the rest.
    let said = heard.lock().unwrap().clone();
    panic!("the page never said {start:?}; it said {said:?}");
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "clicks for real; run explicitly with --ignored"]
async fn a_web_page_feels_every_action_and_the_users_mouse_stays() {
    let chrome = "C:/Program Files/Google/Chrome/Application/chrome.exe";
    let edge = "C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe";
    let app = if Path::new(chrome).exists() {
        chrome
    } else {
        edge
    };
    let (port, heard) = serve().await;
    let profile = tempfile::tempdir().unwrap();
    let browser = std::process::Command::new(app)
        .arg(format!("--app=http://127.0.0.1:{port}/"))
        .arg(format!("--user-data-dir={}", profile.path().display()))
        .args([
            "--no-first-run",
            "--window-position=60,60",
            "--window-size=1000,500",
        ])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let browser = Browser(browser);
    let place: Vec<f64> = wait_for(&heard, "page ")
        .await
        .split(' ')
        .skip(1)
        .map(|n| n.parse().unwrap())
        .collect();
    let at = |x: f64, y: f64| {
        let on = |start: f64, v: f64| (start + v * place[2]) as i32;
        (on(place[0], x), on(place[1], y))
    };
    let hand = PowerShellBackend::default();
    let mouse = cursor_position();
    let click = |(x, y): (i32, i32), kind| Action::Click { x, y, kind };
    let steps = [
        (click(at(160.0, 80.0), ClickKind::LEFT), "press true"),
        (click(at(460.0, 80.0), ClickKind::DOUBLE), "twice double"),
        (click(at(460.0, 80.0), ClickKind::RIGHT), "menu twice"),
        (
            Action::Scroll {
                at: Some(at(760.0, 120.0)),
                across: false,
                notches: -3,
            },
            "scrolled true",
        ),
        (
            Action::Drag {
                from: at(160.0, 280.0),
                to: at(760.0, 300.0),
                kind: ClickKind::LEFT,
            },
            "dropped",
        ),
    ];
    let mut missed = Vec::new();
    for (action, said) in steps {
        hand.act(&action).await.unwrap();
        assert_eq!(
            cursor_position(),
            mouse,
            "the user's mouse moved: {action:?}"
        );
        let heard = heard.clone();
        let wait = tokio::spawn(async move { wait_for(&heard, said).await });
        if wait.await.is_err() {
            missed.push(said);
        }
        tokio::time::sleep(Duration::from_millis(600)).await;
    }
    drop(browser);
    println!("the page said {:?}", heard.lock().unwrap());
    assert!(missed.is_empty(), "never arrived: {missed:?}");
}
