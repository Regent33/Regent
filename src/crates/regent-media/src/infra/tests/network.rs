use super::*;
use crate::infra::test_support::{open_test_page, wait_load};
use std::path::PathBuf;

fn root() -> PathBuf {
    std::env::temp_dir()
}

#[test]
fn allowed_hosts_pass() {
    for host in ALLOWED_HOSTS {
        assert!(
            allowed(&format!("https://{host}/lib.js"), &root()),
            "{host}"
        );
    }
    assert!(allowed("https://CDNJS.cloudflare.com/a.js?x=1", &root()));
    assert!(allowed("data:text/plain;base64,aGk=", &root()));
    assert!(allowed("blob:null/1234", &root()));
}

#[test]
fn everything_else_is_denied() {
    for url in [
        "http://cdnjs.cloudflare.com/a.js",
        "https://example.com/",
        "https://1.2.3.4/x.png",
        "https://cdnjs.cloudflare.com.evil.com/a.js",
        "https://cdnjs.cloudflare.com@evil.com/a.js",
        "https://cdnjs.cloudflare.com:8443/a.js",
        "ws://cdnjs.cloudflare.com/",
        "ftp://unpkg.com/a",
        "javascript:alert(1)",
        "not a url",
        "",
    ] {
        assert!(!allowed(url, &root()), "{url}");
    }
}

#[test]
fn file_urls_must_stay_inside_the_root() {
    let dir = tempfile::tempdir().unwrap();
    let inside = dir.path().join("a b").join("it's.png");
    std::fs::create_dir_all(inside.parent().unwrap()).unwrap();
    std::fs::write(&inside, b"x").unwrap();
    let url = |p: &std::path::Path| url::Url::from_file_path(p).unwrap().to_string();

    assert!(allowed(&url(&inside), dir.path()));
    // A file that does not exist yet is still inside.
    assert!(allowed(&url(&dir.path().join("missing.png")), dir.path()));
    // Outside the root, and out through `..`.
    let outside = tempfile::tempdir().unwrap();
    assert!(!allowed(&url(outside.path()), dir.path()));
    let up = format!("{}/../{}", url(dir.path()).trim_end_matches('/'), "x.txt");
    assert!(!allowed(&up, dir.path()));
}

#[test]
fn a_file_url_with_a_host_is_refused_before_any_disk_access() {
    // On Windows this host becomes \\attacker.example\share: an SMB connection
    // (and NTLM) from Regent itself, just to answer "no".
    let hosted = Url::parse("file://attacker.example/share/x.png").unwrap();
    assert_eq!(
        local_file_path(&hosted),
        None,
        "a hosted file: URL has no local path"
    );
    assert!(!allowed(hosted.as_str(), &root()));
    // `localhost` is the same as no host, so ordinary local URLs still work.
    let dir = tempfile::tempdir().unwrap();
    let local = Url::from_file_path(dir.path().join("a.png")).unwrap();
    let via_localhost = local.as_str().replacen("file:///", "file://localhost/", 1);
    assert!(allowed(&via_localhost, dir.path()), "{via_localhost}");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_page_that_phones_home_is_blocked_and_reported() {
    let html = r#"<!doctype html><body><script>
      window.r = {};
      fetch('https://example.com/x').then(() => r.fetch = 'ok', () => r.fetch = 'fail');
      const img = new Image();
      img.onload = () => r.img = 'ok'; img.onerror = () => r.img = 'fail';
      img.src = 'https://1.2.3.4/x.png';
      const ws = new WebSocket('ws://1.2.3.4:80');
      ws.onopen = () => r.ws = 'open'; ws.onerror = () => r.ws = 'fail';
    </script></body>"#;
    let Some(mut page) = open_test_page(html).await else {
        return;
    };
    wait_load(&mut page).await;
    let seen = settle(&page, &["fetch", "img", "ws"]).await;
    let blocked = page.guard.blocked();
    assert!(
        blocked.iter().any(|u| u.contains("example.com")),
        "{blocked:?}"
    );
    assert!(
        blocked.iter().any(|u| u.contains("1.2.3.4/x.png")),
        "{blocked:?}"
    );
    assert!(!seen.contains("\"ok\"") && !seen.contains("open"), "{seen}");
}

/// `window.r` as JSON once every key in `keys` is set, or after 10 s.
async fn wait_for(page: &crate::infra::test_support::TestPage, keys: &[&str]) -> String {
    let mut seen = String::new();
    for _ in 0..100 {
        let v = page.eval("JSON.stringify(window.r)").await;
        seen = v.as_str().unwrap_or_default().to_owned();
        if keys.iter().all(|k| seen.contains(&format!("\"{k}\""))) {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
    seen
}

/// Every key failed: no request succeeded and no socket opened.
fn all_failed(seen: &str, keys: &[&str]) {
    for k in keys {
        assert!(seen.contains(&format!("\"{k}\":\"fail\"")), "{k} in {seen}");
    }
}

async fn settle(page: &crate::infra::test_support::TestPage, keys: &[&str]) -> String {
    let seen = wait_for(page, keys).await;
    all_failed(&seen, keys);
    seen
}

/// `<-loopback>` in the proxy bypass list. Without it Chrome goes straight to
/// loopback, past the dead proxy, and `Fetch` never sees a WebSocket, so a
/// page could talk to any service on this machine.
#[tokio::test(flavor = "multi_thread")]
async fn a_service_on_this_machine_is_never_reached() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let port = listener.local_addr().unwrap().port();
    let html = format!(
        r#"<!doctype html><body><script>
      window.r = {{}};
      const sockets = {{ws4: 'ws://127.0.0.1:{port}/', wsname: 'ws://localhost:{port}/'}};
      for (const [k, url] of Object.entries(sockets)) {{
        const s = new WebSocket(url);
        s.onopen = () => r[k] = 'open'; s.onerror = () => r[k] = 'fail';
      }}
      fetch('http://127.0.0.1:{port}/').then(() => r.get4 = 'ok', () => r.get4 = 'fail');
      fetch('http://localhost:{port}/').then(() => r.getname = 'ok', () => r.getname = 'fail');
    </script></body>"#
    );
    let Some(mut page) = open_test_page(&html).await else {
        return;
    };
    wait_load(&mut page).await;
    let keys = ["ws4", "wsname", "get4", "getname"];
    let seen = wait_for(&page, &keys).await;
    // A connection the kernel completed waits in the backlog, accepted or not.
    let reached = std::iter::from_fn(|| listener.accept().ok()).count();
    assert_eq!(reached, 0, "the page reached 127.0.0.1:{port}: {seen}");
    all_failed(&seen, &keys);
}
