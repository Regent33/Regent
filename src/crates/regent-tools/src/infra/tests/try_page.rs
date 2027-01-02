use super::*;
use crate::infra::backends::LocalBackend;
use crate::{AllowAll, DenyAll};
use std::path::Path;

fn tool() -> TryPageTool {
    let terminal = TerminalTool::with_backend(Arc::new(LocalBackend));
    TryPageTool { terminal }
}

async fn call(args: Value, ctx: &ToolContext) -> Value {
    let said = tool().execute(args, ctx).await.unwrap();
    serde_json::from_str(&said).unwrap()
}

fn error(said: &Value) -> &str {
    said["error"].as_str().unwrap_or_default()
}

fn here(dir: &Path) -> ToolContext {
    ToolContext::new(dir.canonicalize().unwrap(), Arc::new(AllowAll))
}

/// Node and a browser, or nothing to test.
fn ready() -> bool {
    let node = std::process::Command::new("node").arg("--version").output();
    node.is_ok_and(|ran| ran.status.success())
        && regent_media::infra::browser::discover_browser().is_ok()
}

fn free_port() -> u16 {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    listener.local_addr().unwrap().port()
}

const SERVER: &str = r#"let n = 0;
const page = `<button onclick="fetch('/n').then((r) => r.text()).then((t) => { document.title = t; })">Count</button>`;
require('http').createServer((asked, answer) => {
  answer.setHeader('content-type', 'text/html');
  answer.end(asked.url === '/n' ? String(++n) : page);
}).listen(Number(process.argv[2]), 'localhost');"#;

#[tokio::test(flavor = "multi_thread")]
async fn the_projects_server_runs_while_its_page_is_used_and_no_longer() {
    if !ready() {
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("server.js"), SERVER).unwrap();
    let (ctx, port) = (here(dir.path()), free_port());
    let page = format!("http://localhost:{port}/");
    let steps = json!([{ "click": "Count" }, { "wait": 200 }, { "run": "document.title" }]);
    let start = format!("node server.js {port}");
    let said = call(
        json!({ "page": page, "start": start, "steps": steps }),
        &ctx,
    )
    .await;
    assert_eq!(said["steps"][2]["gave"], "1", "{said}");
    assert!(ctx.outside().take_picture().is_some());
    let from = ctx.outside().source();
    assert!(from.is_none(), "its own page is nobody else's: {from:?}");
    // Given a moment: the process ends after the answer.
    for _ in 0..40 {
        if !answers(port).await {
            return;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    panic!("the server is still there");
}

#[tokio::test]
async fn what_isnt_the_projects_is_left_alone() {
    let dir = tempfile::tempdir().unwrap();
    let ctx = here(dir.path());
    for page in [
        "https://example.com/",
        "http://192.168.0.1:80/",
        "http://localhost.evil.invalid/",
    ] {
        let said = call(json!({ "page": page, "start": "node x" }), &ctx).await;
        assert!(error(&said).contains("localhost"), "{page}: {said}");
    }
    // The owner's, on a port the model was wrong about.
    let theirs = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = theirs.local_addr().unwrap().port();
    let page = format!("http://localhost:{port}/");
    let said = call(json!({ "page": page, "start": "node x" }), &ctx).await;
    assert!(error(&said).contains("already"), "{said}");
    let said = call(json!({ "page": "notes.txt" }), &ctx).await;
    assert!(error(&said).contains(".html"), "{said}");
}

/// It is a command like any other: what the terminal refuses, this does.
#[tokio::test]
async fn the_command_passes_the_terminals_own_gate() {
    let dir = tempfile::tempdir().unwrap();
    let ctx = ToolContext::new(dir.path().canonicalize().unwrap(), Arc::new(DenyAll));
    let page = format!("http://localhost:{}/", free_port());
    let said = call(json!({ "page": page, "start": "regent status" }), &ctx).await;
    assert!(
        error(&said).contains("You ARE the running Regent"),
        "{said}"
    );
}
