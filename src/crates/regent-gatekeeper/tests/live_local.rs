//! A real model on this computer, asked the real turn questions. Ignored: it
//! needs a model server.
//! `REGENT_LOCAL_BASE=http://127.0.0.1:11434/v1 REGENT_LOCAL_MODEL=qwen3:1.7b
//!  cargo test -p regent-gatekeeper --test live_local -- --ignored --nocapture`

use async_trait::async_trait;
use regent_gatekeeper::questions::turn_setup::{self, Situation};
use regent_gatekeeper::{DecisionBackend, HttpError, HttpReply, JsonHttp, LocalBackend, Reading};
use serde_json::Value;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::sync::Arc;
use std::time::Duration;

/// Just enough HTTP for a server on this computer; the engine uses reqwest.
struct Plain;

#[async_trait]
impl JsonHttp for Plain {
    async fn post_json(
        &self,
        url: &str,
        _bearer: &str,
        body: &Value,
        timeout: Duration,
    ) -> Result<HttpReply, HttpError> {
        let failed = |e: std::io::Error| HttpError::Transport(e.to_string());
        let rest = url.strip_prefix("http://").expect("a plain local address");
        let (host, path) = rest.split_once('/').expect("a path");
        let mut to = TcpStream::connect(host).map_err(failed)?;
        to.set_read_timeout(Some(timeout)).map_err(failed)?;
        let body = body.to_string();
        let length = body.len();
        write!(
            to,
            "POST /{path} HTTP/1.0\r\nHost: {host}\r\nContent-Type: application/json\r\nContent-Length: {length}\r\n\r\n{body}"
        )
        .map_err(failed)?;
        let mut raw = Vec::new();
        to.read_to_end(&mut raw).map_err(failed)?;
        let head = raw.windows(4).position(|w| w == b"\r\n\r\n").unwrap_or(0);
        let status = String::from_utf8_lossy(&raw[9..12]).parse().unwrap_or(0);
        Ok(HttpReply {
            status,
            retry_after_secs: None,
            body: raw[head + 4..].to_vec(),
        })
    }
}

/// What somebody writes, and the action that should come of it (`none`: no tool
/// has to be loaded).
const SAID: [(&str, &str); 15] = [
    ("What's the weather in Cebu tomorrow?", "preload:everyday"),
    ("Convert 5 miles to km", "preload:everyday"),
    ("Make me a PowerPoint about coffee", "preload:documents"),
    ("Summarize report.pdf for me", "preload:documents"),
    ("Draw a picture of a cat on the moon", "preload:media"),
    ("Remind me to call Anna at 5pm", "preload:planning"),
    ("Pause the music", "preload:app_control"),
    ("Send this file to my Telegram", "preload:delivery"),
    (
        "Fix the login bug in my app and run the tests",
        "superpowers",
    ),
    ("Hi! How are you?", "none"),
    ("Thanks, that helped a lot", "none"),
    ("Why is the sky blue?", "none"),
    ("Tell me a joke", "none"),
    ("What does the word ubiquitous mean?", "preload:everyday"),
    (
        "What did we talk about yesterday?",
        "prefetch:past_sessions",
    ),
];

#[tokio::test]
#[ignore = "needs a model server on this computer"]
async fn a_small_model_picks_the_tools_a_person_would() {
    let of = |name: &str| std::env::var(name).unwrap_or_default();
    let base = of("REGENT_LOCAL_BASE");
    let model = LocalBackend::new(Some(&base), &of("REGENT_LOCAL_MODEL"), Arc::new(Plain));
    let set = turn_setup::questions(false, false);
    let wait = Duration::from_secs(60);
    let (mut right, mut extra, mut took) = (0, 0, Vec::new());
    for (said, want) in SAID {
        let state = turn_setup::state(said, false, false).unwrap();
        let d = model.evaluate(&state, &set, wait).await.unwrap();
        took.push(d.latency_ms);
        let action = match turn_setup::read(&d.answers, Situation::default()) {
            Reading::Act { action, .. } => action,
            Reading::Contradiction => "contradiction".to_owned(),
        };
        let hit = action.split(',').any(|a| a == want);
        right += usize::from(hit);
        extra += action
            .split(',')
            .filter(|a| *a != want && a.starts_with("preload"))
            .count();
        let mark = if hit { "ok  " } else { "MISS" };
        println!(
            "{mark} {:>5} ms  {said}  wanted {want}, got {action}",
            d.latency_ms
        );
    }
    took.sort_unstable();
    let (all, middle) = (SAID.len(), took[took.len() / 2]);
    println!("{right} of {all} right, {extra} tool groups too many, typically {middle} ms");
    assert!(right * 2 > all, "worse than a coin");
}
