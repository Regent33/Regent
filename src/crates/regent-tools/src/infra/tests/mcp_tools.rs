//! Unit tests for `mcp_tools` (extracted for the file-size rule; same
//! module tree via #[path] — `use super::*` still sees the parent).

use super::*;
use serde_json::json;

#[test]
fn repairs_quoted_and_schemeless_urls() {
    // The exact shape from the field report: leading quote + dropped colon.
    let out =
        sanitize_url_args(json!({"url": "\"https//search.brave.com/search?q=Claude+fable+5\""}));
    assert_eq!(
        out["url"],
        "https://search.brave.com/search?q=Claude+fable+5"
    );
}

#[test]
fn leaves_well_formed_urls_and_other_args_untouched() {
    let out = sanitize_url_args(json!({"url": "https://example.com/x", "selector": "\"#id\""}));
    assert_eq!(out["url"], "https://example.com/x");
    assert_eq!(out["selector"], "\"#id\""); // only `url` is touched
}

/// Critic M10: navigation needs no approval, so a chat-platform session could
/// open `file:///…/.regent/…` in the browser. It never opens a local file;
/// the owner's own session still can.
#[tokio::test]
async fn an_untrusted_session_never_opens_a_local_file_in_the_browser() {
    use crate::domain::contracts::DenyAll;
    let calls = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let invoker: McpInvoker = {
        let calls = Arc::clone(&calls);
        Arc::new(move |_, _| {
            calls.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            Box::pin(async { Ok(json!({"ok": true})) })
        })
    };
    let navigate = GatedMcpToolExecutor {
        invoker,
        remote_name: "browser_navigate".into(),
        gated: false,
    };
    let here = std::env::temp_dir();
    let owner = ToolContext::new(here.clone(), Arc::new(DenyAll));
    let stranger = owner.clone().untrusted();
    for url in [
        "file:///C:/Users/x/.regent/config.yaml",
        " FILE:/etc/passwd",
        "view-source:file:///x",
    ] {
        let out = navigate
            .execute(json!({"url": url}), &stranger)
            .await
            .unwrap();
        assert!(out.contains("error"), "{url}: {out}");
    }
    assert_eq!(
        calls.load(std::sync::atomic::Ordering::SeqCst),
        0,
        "never sent"
    );
    navigate
        .execute(json!({"url": "https://example.com"}), &stranger)
        .await
        .unwrap();
    navigate
        .execute(json!({"url": "file:///C:/notes.txt"}), &owner)
        .await
        .unwrap();
    assert_eq!(calls.load(std::sync::atomic::Ordering::SeqCst), 2);
}
