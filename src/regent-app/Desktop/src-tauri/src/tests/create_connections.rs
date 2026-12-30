//! Where a project's page may connect: its policy, the list that covers what no
//! policy does, and the script for web views that don't know the list.

use super::tests::{get, home, text};
use super::{csp, respond};

/// WebRTC, early connections and pages drawn ahead are in no content policy.
#[test]
fn a_page_connects_to_its_own_folder_and_the_five_hosts_only() {
    let h = home();
    let said = |uri: &str| {
        let uri = format!("http://regent-create.localhost{uri}");
        let r = respond(h.path(), "GET", &uri);
        let list = r.headers()["connection-allowlist"].to_str().unwrap();
        list.to_owned()
    };
    for file in ["/alpha/index.html?clock=1", "/alpha/assets/a.css"] {
        let list = said(file);
        let own = "(\"http://regent-create.localhost/alpha/*\" ";
        assert!(list.starts_with(own), "{list}");
        assert_eq!(list.matches("https://").count(), 5, "{list}");
        assert!(!list.contains("webrtc"), "{list}");
    }
    assert_eq!(said("/nope/index.html"), "()");
}

/// The web views that don't know that header still have no WebRTC in the page.
#[test]
fn webrtc_goes_before_any_other_script() {
    let h = home();
    let comp = h.path().join("artifacts/create/alpha/composition.json");
    let uri = "regent-create://localhost/alpha/index.html?clock=1";
    for kind in ["motion", "prototype"] {
        std::fs::write(&comp, format!(r#"{{"kind":"{kind}"}}"#)).unwrap();
        let page = text(&get(h.path(), uri).2);
        let gone = page.find("delete globalThis[name]").expect(kind);
        assert!(gone < page.find("regent: 'ready'").unwrap(), "{kind}");
        let clock = page.find("__regentSeed").unwrap_or(usize::MAX);
        assert!(gone < clock, "{kind}");
    }
    let conf = include_str!("../../tauri.conf.json");
    assert!(conf.contains(" --webrtc-ip-handling-policy=disable_non_proxied_udp"));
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
