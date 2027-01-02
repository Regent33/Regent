//! What stays on this computer is no download: 125 of the 185 commands that
//! counted as one in the owner's own chats only asked their own server
//! (measured 2026-12-29).

use super::super::of;
use crate::DenyAll;
use crate::domain::entities::ToolContext;
use serde_json::{Value, json};
use std::sync::Arc;

fn from(tool: &str, toolset: &str, args: Value) -> Option<&'static str> {
    let ctx = ToolContext::new(std::env::temp_dir(), Arc::new(DenyAll));
    of(tool, Some(toolset), &args, "{}", &ctx)
}

fn command(command: &str) -> Option<&'static str> {
    from("terminal", "terminal", json!({"command": command}))
}

#[test]
fn asking_your_own_server_is_no_download() {
    for own in [
        "curl http://localhost:3000",
        "curl.exe -s http://127.0.0.1:8080/health",
        r#"curl -s -o nul -w "%{http_code}" "http://localhost:3000/a?b=1&c=2""#,
        r#"curl -s -m 5 -X POST -H "Content-Type: application/json" -d "{\"a\": 1}" http://localhost:4000/x"#,
        "curl localhost:3000/api/items",
        "cd web && curl -sS http://[::1]:5173/ | findstr title",
    ] {
        assert_eq!(command(own), None, "{own}");
    }
}

#[test]
fn a_command_that_may_reach_further_is_one() {
    for further in [
        "curl https://example.com",
        "curl http://localhost:3000 https://example.com",
        "curl http://localhost:3000 example.com",
        "curl http://localhost:3000 & curl example.com",
        "curl http://localhost@example.com/",
        "curl http://localhost.example.com/",
        "curl ftp://localhost/a",
        "curl http://localhost:3000@example.com/",
        // It follows where the server sends it, or goes through another one.
        "curl -L http://localhost:3000",
        "curl -sL http://localhost:3000",
        "curl --proxy example.com http://localhost:3000",
        "curl -K more.txt http://localhost:3000",
        "irm http://localhost:3000",
        // Worked out by the shell first.
        "curl http://localhost:3000/$(curl example.com)",
        "curl http://localhost:3000/`curl example.com`",
        "curl -H \"a: $(curl example.com)\" http://localhost:3000",
        "curl http://localhost:3000 ^\nexample.com",
        "curl -d \"a http://localhost:3000",
        "git pull && curl http://localhost:3000",
        "curl",
    ] {
        assert_eq!(command(further), Some("a download"), "{further}");
    }
}

/// A helper tried the server it had just written. From then on every test run
/// waited for a yes, in Auto mode too, and nobody was there (2027-01-01).
#[test]
fn a_script_that_tries_your_own_server_is_no_download() {
    for own in [
        r#"node -e "s.listen(0, () => fetch('http://127.0.0.1:' + s.address().port))""#,
        r#"node -e "fetch(`http://localhost:${port}/api/items`)""#,
        r#"python -c "import requests; print(requests.get('http://localhost:8000').text)""#,
        r#"python -c "get(f'http://[::1]:{port}/a')""#,
        "set DATABASE_URL=postgres://me:word@localhost:5432/test && npm test",
        "npm run e2e -- --url http://localhost:3000/",
    ] {
        assert_eq!(command(own), None, "{own}");
    }
    for further in [
        r#"node -e "fetch('https://example.com')""#,
        r#"node -e "fetch('http://localhost:3000'); fetch('https://example.com')""#,
        r#"node -e "fetch('http://localhost.example.com')""#,
        r#"node -e "fetch('http://localhost@example.com')""#,
        r#"node -e "fetch('http://localhost:3000@example.com')""#,
        r#"node -e "fetch(`http://localhost:${word}@example.com`)""#,
        r#"node -e "fetch('http://127.0.0.10.example.com')""#,
    ] {
        assert_eq!(command(further), Some("a download"), "{further}");
    }
}

/// It opens the page for the owner and answers with the address alone.
#[test]
fn opening_a_page_for_the_owner_reads_nothing() {
    let args = json!({"target": "https://example.com"});
    assert_eq!(from("open_url", "web", args.clone()), None);
    assert_eq!(from("web_fetch", "web", args), Some("a web page"));
}
