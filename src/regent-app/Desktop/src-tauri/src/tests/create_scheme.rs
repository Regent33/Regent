//! The `regent-create` responses: status codes, the page's CSP, and the clock
//! that is added to `index.html` only when the preview asks for it.

use super::{csp, inject, respond};
use std::path::Path;

const PAGE: &str = "<!doctype html><html><head><title>t</title></head><body><script>window.mine = 1</script></body></html>";

fn home() -> tempfile::TempDir {
    let home = tempfile::tempdir().unwrap();
    let dir = home.path().join("artifacts/create/alpha");
    std::fs::create_dir_all(dir.join("assets")).unwrap();
    std::fs::write(dir.join("index.html"), PAGE).unwrap();
    std::fs::write(dir.join("assets/a.css"), "body{}").unwrap();
    std::fs::write(dir.join("assets/a.woff2"), [1u8]).unwrap();
    std::fs::write(home.path().join("secret.txt"), "outside").unwrap();
    home
}

fn get(home: &Path, uri: &str) -> (u16, String, Vec<u8>) {
    let r = respond(home, "GET", uri);
    let ctype = r
        .headers()
        .get("content-type")
        .map_or(String::new(), |v| v.to_str().unwrap().to_owned());
    (r.status().as_u16(), ctype, r.body().clone())
}

fn text(body: &[u8]) -> String {
    String::from_utf8_lossy(body).into_owned()
}

#[test]
fn index_gets_the_clock_only_when_asked() {
    let h = home();
    for base in [
        "http://regent-create.localhost",
        "regent-create://localhost",
    ] {
        let (status, ctype, plain) = get(h.path(), &format!("{base}/alpha/index.html"));
        assert_eq!((status, text(&plain).as_str()), (200, PAGE), "{base}");
        assert!(ctype.starts_with("text/html"), "{ctype}");

        let (status, _, clocked) = get(h.path(), &format!("{base}/alpha/index.html?clock=1"));
        let clocked = text(&clocked);
        assert_eq!(status, 200);
        // The clock is the first script, ahead of the page's own, and the page
        // itself is otherwise untouched.
        let at_clock = clocked.find("__regentSeek").expect("the clock is there");
        assert!(at_clock < clocked.find("window.mine").unwrap());
        assert!(
            clocked.starts_with("<!doctype html><html><head>"),
            "{clocked}"
        );
        assert!(clocked.contains("window.mine = 1") && clocked.contains("<title>t</title>"));
        assert!(
            clocked.contains("regent:") && clocked.contains("seek"),
            "the message listener"
        );
    }
    // Only the page gets it; another value, or another file, does not.
    for uri in [
        "http://regent-create.localhost/alpha/index.html?clock=0",
        "http://regent-create.localhost/alpha/index.html?other=clock=1",
        "http://regent-create.localhost/alpha/assets/a.css?clock=1",
    ] {
        let (_, _, body) = get(h.path(), uri);
        assert!(!text(&body).contains("__regentSeek"), "{uri}");
    }
}

#[test]
fn the_preview_clock_starts_from_the_composition_seed() {
    let h = home();
    let clocked = |h: &Path| text(&get(h, "regent-create://localhost/alpha/index.html?clock=1").2);
    assert!(
        clocked(h.path()).contains("window.__regentSeed = 1;"),
        "default"
    );
    let comp = h.path().join("artifacts/create/alpha/composition.json");
    std::fs::write(comp, r#"{"kind":"motion","seed":42}"#).unwrap();
    assert!(clocked(h.path()).contains("window.__regentSeed = 42;"));
}

/// A prototype is used, so its timers and today's date have to run.
#[test]
fn a_prototype_gets_the_listener_and_no_clock() {
    let h = home();
    let comp = h.path().join("artifacts/create/alpha/composition.json");
    std::fs::write(comp, r#"{"kind":"prototype","width":390,"height":844}"#).unwrap();
    let page = text(
        &get(
            h.path(),
            "regent-create://localhost/alpha/index.html?clock=1",
        )
        .2,
    );
    assert!(page.contains("regent: 'ready'"), "the listener");
    assert!(!page.contains("window.setTimeout ="), "no virtual time");
    assert!(page.find("regent: 'ready'") < page.find("window.mine"));
}

#[test]
fn the_clock_goes_after_head_or_html_never_before_the_doctype() {
    let one = |html: &str| inject(html, "CLOCK");
    assert_eq!(
        one("<!doctype html><head></head>"),
        "<!doctype html><head><script>CLOCK</script></head>"
    );
    assert_eq!(
        one("<!DOCTYPE html><HTML lang=en><body>x"),
        "<!DOCTYPE html><HTML lang=en><script>CLOCK</script><body>x"
    );
    assert_eq!(
        one("<!doctype html><p>x"),
        "<!doctype html><script>CLOCK</script><p>x"
    );
    assert_eq!(one("<p>x"), "<script>CLOCK</script><p>x");
}

#[test]
fn refusals_and_misses_are_403_and_404_with_no_file_content() {
    let h = home();
    let uri = |p: &str| format!("http://regent-create.localhost{p}");
    for p in [
        "/alpha/../secret.txt",
        "/alpha/%2e%2e/secret.txt",
        "/alpha/C:/x",
    ] {
        let (status, _, body) = get(h.path(), &uri(p));
        assert_eq!(status, 403, "{p}");
        assert!(!text(&body).contains("outside"));
    }
    for p in ["/nope/index.html", "/alpha/gone.png"] {
        assert_eq!(get(h.path(), &uri(p)).0, 404, "{p}");
    }
    // Read-only: nothing but GET and HEAD.
    for method in ["POST", "PUT", "DELETE", "PATCH"] {
        let r = respond(h.path(), method, &uri("/alpha/index.html"));
        assert_eq!(r.status().as_u16(), 405, "{method}");
    }
    let head = respond(h.path(), "HEAD", &uri("/alpha/index.html"));
    assert_eq!((head.status().as_u16(), head.body().len()), (200, 0));
}

#[test]
fn every_response_carries_the_policy_and_the_right_type() {
    let h = home();
    let r = respond(
        h.path(),
        "GET",
        "http://regent-create.localhost/alpha/assets/a.woff2",
    );
    let header = |n: &str| r.headers().get(n).map(|v| v.to_str().unwrap().to_owned());
    assert_eq!(header("content-type").as_deref(), Some("font/woff2"));
    assert_eq!(
        header("content-security-policy").as_deref(),
        Some(csp("alpha").as_str())
    );
    assert_eq!(header("x-content-type-options").as_deref(), Some("nosniff"));
    assert_eq!(header("cache-control").as_deref(), Some("no-store"));
    // A page with an opaque origin loads its own fonts: that is a CORS read
    // from origin `null`.
    assert_eq!(
        header("access-control-allow-origin").as_deref(),
        Some("null")
    );
    for refused in [
        respond(h.path(), "GET", "http://regent-create.localhost/x/../y"),
        respond(
            h.path(),
            "POST",
            "http://regent-create.localhost/alpha/index.html",
        ),
    ] {
        assert!(refused.headers().contains_key("content-security-policy"));
    }
    let css = get(
        h.path(),
        "http://regent-create.localhost/alpha/assets/a.css",
    );
    assert!(css.1.starts_with("text/css"), "{}", css.1);
}

/// Lead review of Task 5: one project's page can never read another's (a
/// stranger's gateway /create lands in the same store). Its policy names its
/// own folder only, in both forms of the address, and its files answer a
/// cross-origin read only from a sandboxed page.
#[test]
fn a_page_may_reach_its_own_folder_and_nothing_else_on_the_scheme() {
    let h = home();
    let r = respond(
        h.path(),
        "GET",
        "http://regent-create.localhost/alpha/index.html",
    );
    let header = |n: &str| r.headers()[n].to_str().unwrap().to_owned();
    let policy = header("content-security-policy");
    let own = "http://regent-create.localhost/alpha/ regent-create://localhost/alpha/";
    assert!(policy.contains(own), "{policy}");
    // No source that covers the whole scheme, so /beta/ stays out of reach.
    for whole in ["regent-create: ", "regent-create.localhost ", "'self'"] {
        assert!(!policy.contains(whole), "{whole}: {policy}");
    }
    assert_eq!(header("access-control-allow-origin"), "null");
    let refused = respond(
        h.path(),
        "GET",
        "http://regent-create.localhost/alpha/../secret.txt",
    );
    let refused = refused.headers()["content-security-policy"]
        .to_str()
        .unwrap();
    assert!(refused.starts_with("default-src 'none'"), "{refused}");
}

#[test]
fn the_policy_allows_the_scheme_and_the_five_hosts_and_nothing_else() {
    let policy = csp("alpha");
    for want in [
        "default-src http://regent-create.localhost/alpha/ regent-create://localhost/alpha/ data: blob:",
        "script-src 'unsafe-inline' 'unsafe-eval'",
        "style-src 'unsafe-inline'",
        "connect-src ",
        "form-action 'none'",
        "frame-ancestors ",
    ] {
        assert!(policy.contains(want), "{want}: {policy}");
    }
    // Exactly the hosts the renderer's lockdown allows: read from its source,
    // so the two lists cannot drift apart.
    let network = include_str!("../../../../../crates/regent-media/src/infra/network.rs");
    let listed: Vec<&str> = network
        .split("ALLOWED_HOSTS: [&str; 5] = [")
        .nth(1)
        .unwrap()
        .split(']')
        .next()
        .unwrap()
        .split('"')
        .skip(1)
        .step_by(2)
        .collect();
    assert_eq!(listed.len(), 5);
    for host in &listed {
        assert!(policy.contains(&format!("https://{host}")), "{host}");
    }
    let https = policy.matches("https://").count();
    assert_eq!(
        https,
        listed.len() * 4,
        "each host in default, script, style and connect: {policy}"
    );
    assert!(!policy.contains(" * ") && !policy.contains("http: ") && !policy.contains("https: "));
}
