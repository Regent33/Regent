//! A real browser on a page of a small real server.

use super::*;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

const PAGE: &str = r#"<!doctype html><title>Sums</title>
<style>body{font:16px sans-serif}@media (prefers-color-scheme: dark){body{background:#111;color:#eee}}
@media (max-width:500px){aside{display:none}}</style>
<h1>Sums</h1><aside>Help</aside>
<input aria-label="First"><button id="add">Add it</button><output></output>
<button onclick="confirm('Sure?') && (document.title = 'Gone')">Delete</button>
<button style="display:none">Hidden</button>
<script>
const [field, out] = [document.querySelector('input'), document.querySelector('output')];
document.getElementById('add').onclick = () => { out.textContent = `is ${Number(field.value) + 1}`; };
field.onkeydown = (e) => { if (e.key === 'Enter') out.textContent = `typed ${field.value}`; };
</script>"#;

/// Answers everything with `PAGE` and counts.
fn server() -> (u16, Arc<AtomicUsize>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let (port, hits) = (
        listener.local_addr().unwrap().port(),
        Arc::new(AtomicUsize::new(0)),
    );
    let counted = hits.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { return };
            counted.fetch_add(1, Ordering::SeqCst);
            let _ = stream.read(&mut [0; 4096]);
            let head = "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nConnection: close\r\nContent-Length:";
            let _ = write!(stream, "{head} {}\r\n\r\n{PAGE}", PAGE.len());
        }
    });
    (port, hits)
}

fn place(port: u16) -> Place {
    Place::Server {
        url: format!("http://localhost:{port}/"),
        port,
    }
}

fn steps(steps: Value) -> Vec<Step> {
    serde_json::from_value(steps).unwrap()
}

/// No browser here: nothing to test.
fn browser() -> bool {
    crate::infra::browser::discover_browser().is_ok()
}

#[tokio::test(flavor = "multi_thread")]
async fn a_page_is_used_the_way_a_person_would() {
    if !browser() {
        return;
    }
    let (port, _) = server();
    let tried = try_page(
        place(port),
        steps(json!([
            { "click": "First" }, { "type": "41" }, { "click": "Add it" },
            { "run": "document.querySelector('output').textContent" },
            { "click": "First" }, { "press": "Enter" }, { "look": "typed" },
            { "size": [390, 700] }, { "dark": true },
            { "run": "getComputedStyle(document.body).backgroundColor" },
            { "click": "Hidden" }, { "click": "Delete" }, { "run": "document.title" },
            { "window": 2 }, { "run": "document.title" },
        ])),
    )
    .await
    .unwrap();
    let gave: Vec<&Value> = tried
        .steps
        .iter()
        .filter_map(|step| step.get("gave"))
        .collect();
    assert_eq!(
        gave,
        ["is 42", "rgb(17, 17, 17)", "Gone", "Sums"],
        "{:#?}",
        tried.steps
    );
    let hidden = tried
        .steps
        .iter()
        .find(|step| step["step"] == "click Hidden")
        .unwrap();
    assert!(
        hidden["failed"].as_str().unwrap().contains("add it"),
        "{hidden}"
    );
    let asked = tried
        .steps
        .iter()
        .find(|step| step["step"] == "click Delete")
        .unwrap();
    assert!(
        asked["errors"][0].as_str().unwrap().contains("Sure?"),
        "{asked}"
    );
    assert!(tried.opened.is_empty(), "{:?}", tried.opened);
    assert!(tried.text.contains("Sums") && tried.picture.starts_with(&[0xff, 0xd8]));
    assert_eq!(tried.steps.last().unwrap()["step"], "look: at the end");
}

/// The owner's other servers, and the web, are none of its business.
#[tokio::test(flavor = "multi_thread")]
async fn it_reaches_the_one_server_and_nothing_else() {
    if !browser() {
        return;
    }
    let ((port, _), (other, hits)) = (server(), server());
    let ask = format!(
        "(async () => {{ const said = [];
           for (const at of ['http://127.0.0.1:{other}/', 'http://localhost:{other}/', 'https://example.com/'])
             said.push(await fetch(at, {{ mode: 'no-cors' }}).then(() => 'reached', () => 'no'));
           said.push(await new Promise((done) => {{ const w = new WebSocket('ws://127.0.0.1:{other}/');
             w.onopen = () => done('reached'); w.onerror = () => done('no'); }}));
           said.push(await fetch('/').then((r) => r.status));
           return said.join(' '); }})()"
    );
    let tried = try_page(place(port), steps(json!([{ "run": ask }])))
        .await
        .unwrap();
    assert_eq!(
        tried.steps[0]["gave"], "no no no no 200",
        "{:#?}",
        tried.steps
    );
    assert_eq!(hits.load(Ordering::SeqCst), 0);
}
