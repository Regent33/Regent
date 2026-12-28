//! Sandbox critic C3: a sandboxed command on the no-admin tier is a local
//! process, so it reached the voice server on loopback, read the call token
//! from `/call/token` (or the `/call` page), and could drive the full agent
//! with auto-approved tools through `/call/text`. Run against a real
//! listener with Regent's own Windows sandbox; temp folders only.
#![cfg(windows)]

use regent_sandbox::{Policy, Restricted, Roots, Wrap};
use regent_voice_server::infra::engines::Engines;
use regent_voice_server::infra::http::{AppState, publish_token, router};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::RwLock;

const TOKEN: &str = "0123456789abcdef0123456789abcdef";

fn state() -> Arc<AppState> {
    Arc::new(AppState {
        engines: RwLock::new(Engines::unavailable("test")),
        deacon: RwLock::new(None),
        agent_note: RwLock::new("test".into()),
        agent_retry_at: RwLock::new(Some(std::time::Instant::now() + Duration::from_secs(3600))),
        token: TOKEN.into(),
        last_heard: Arc::default(),
        cards: Arc::default(),
        live: Arc::default(),
        early: Arc::default(),
        ready: Arc::default(),
        rest: Default::default(),
    })
}

#[tokio::test]
async fn a_sandboxed_process_gets_no_call_token_and_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    let roots = Roots {
        regent_home: home.join(".regent"),
        workspace: home.join(".regent").join("workspaces").join("s1"),
        turn_tmp: dir.path().join("turn"),
        home,
    };
    for d in [&roots.workspace, &roots.turn_tmp] {
        std::fs::create_dir_all(d).unwrap();
    }
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    tokio::spawn(async move { axum::serve(listener, router(state())).await });

    let policy = Policy::default().resolve(&roots);
    let proxy = "127.0.0.1:9".parse().unwrap();
    let sb = Restricted::new(&policy, proxy, std::env::vars()).unwrap();
    // Sandbox critic r2 CR4: the voice server's first start comes after the
    // sandbox was built; the token file is born unreadable all the same.
    let file = publish_token(&roots.regent_home, TOKEN).unwrap();
    let url = format!("http://127.0.0.1:{port}");
    let curl = "curl.exe -s --noproxy * --max-time 5";
    let probes = [
        format!("{curl} {url}/call/token"),
        format!("{curl} {url}/call"),
        format!(r#"type "{}""#, file.display()),
    ];
    for p in &probes {
        let out = sb
            .run(p, &roots.workspace, Duration::from_secs(30))
            .await
            .unwrap();
        let seen = String::from_utf8_lossy(&out.stdout);
        assert!(!seen.contains(TOKEN), "{p} handed out the token");
    }
    let text = format!(
        r#"{curl} -o NUL -w "%{{http_code}}" -X POST -H "x-call-token: wrong" -H "content-type: application/json" -d "{{\"text\":\"hi\"}}" {url}/call/text"#
    );
    let out = sb
        .run(&text, &roots.workspace, Duration::from_secs(30))
        .await
        .unwrap();
    assert_eq!(String::from_utf8_lossy(&out.stdout), "401");
}
