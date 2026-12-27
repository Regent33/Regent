//! The Gatekeeper layer's RPC surface and Phase 1's exit criterion: wiring it
//! in — even in shadow mode with consent — changes no turn and sends nothing
//! during chat. A scripted System One endpoint stands in for Jev.

use crate::helpers::{ScriptedProvider, make_session_manager};
use async_trait::async_trait;
use regent_deacon::application::gatekeeper_runtime::GatekeeperRuntime;
use regent_deacon::{DeaconConfig, Dispatcher, RpcRequest};
use regent_gatekeeper::{HttpError, HttpReply, JsonHttp, Mode};
use serde_json::{Value, json};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tempfile::TempDir;
use tokio::sync::mpsc::{UnboundedReceiver, unbounded_channel};

const KEY_VAR: &str = "GK_RPC_TEST_KEY";

/// Answers the canned connection test (or refuses the key) and records bodies.
pub(crate) struct FakeJev {
    status: u16,
    pub(crate) calls: AtomicUsize,
    pub(crate) bodies: Mutex<Vec<Value>>,
}

#[async_trait]
impl JsonHttp for FakeJev {
    async fn post_json(
        &self,
        _: &str,
        _: &str,
        body: &Value,
        _: Duration,
    ) -> Result<HttpReply, HttpError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        self.bodies.lock().unwrap().push(body.clone());
        // The canned test's two answers, plus a plain one for any other
        // question asked (turn setup): a Noul says no, a Choice takes its
        // first option.
        let mut answers = json!({
            "greeting": {"type": "noul", "noul": 0.95},
            "tier": {"type": "choice", "choice": "quick",
                     "probabilities": {"quick": 0.9, "main": 0.07, "unclear": 0.03},
                     "confidence": 0.85}
        });
        let asked = body["questions"].as_object().cloned().unwrap_or_default();
        for (id, q) in &asked {
            if answers.get(id).is_some() {
                continue;
            }
            answers[id] = match q["type"].as_str() {
                Some("choice") => {
                    // The escape option when there is one ("none"), as for "hi".
                    let first = q["criteria"]
                        .as_object()
                        .and_then(|c| c.keys().find(|k| *k == "none").or(c.keys().next()).cloned());
                    let first = first.unwrap_or_default();
                    json!({"type": "choice", "choice": first,
                           "probabilities": {first.clone(): 1.0}, "confidence": 0.9})
                }
                _ => json!({"type": "noul", "noul": 0.05}),
            };
        }
        let answer = json!({
            "model": "jev-1.13.0",
            "answers": answers,
            "usage": {"input_tokens": 400, "output_tokens": 0}
        });
        Ok(HttpReply {
            status: self.status,
            retry_after_secs: None,
            body: answer.to_string().into_bytes(),
        })
    }
}

pub(crate) fn fake(status: u16) -> Arc<FakeJev> {
    Arc::new(FakeJev {
        status,
        calls: AtomicUsize::new(0),
        bodies: Mutex::default(),
    })
}

pub(crate) fn config(mode: Mode) -> DeaconConfig {
    // SAFETY: a variable name only this module uses.
    unsafe { std::env::set_var(KEY_VAR, "tsk-rpc-test-key-000000") };
    let mut cfg = DeaconConfig::default();
    cfg.gatekeeper.mode = mode;
    cfg.gatekeeper.consent = mode != Mode::Off;
    for backend in &mut cfg.gatekeeper.backends {
        backend.api_key_env = KEY_VAR.to_owned();
    }
    cfg
}

pub(crate) struct Rig {
    pub(crate) d: Dispatcher,
    pub(crate) out: UnboundedReceiver<String>,
    pub(crate) sm: Arc<regent_deacon::SessionManager>,
    pub(crate) dir: TempDir,
}

pub(crate) fn rig(
    cfg: DeaconConfig,
    http: Option<Arc<FakeJev>>,
    replies: Vec<regent_providers::ChatResponse>,
) -> Rig {
    let dir = TempDir::new().unwrap();
    let (sm, _rx) = make_session_manager(&dir, ScriptedProvider::with(replies));
    // Rigs compared for identical prompts must not straddle a minute.
    sm.install_clock(|| chrono::DateTime::UNIX_EPOCH.with_timezone(&chrono::Local));
    let (tx, out) = unbounded_channel();
    let mut d = Dispatcher::new(Arc::clone(&sm), tx).with_config(cfg.clone());
    // Both rigs register the same admin-backed tools, so any difference in a
    // turn can only come from the Gatekeeper layer.
    let mut deps = regent_deacon::AdminDeps::default();
    if let Some(http) = http {
        let store = Arc::new(regent_store::Store::open(&dir.path().join("state.db")).unwrap());
        let runtime = Arc::new(GatekeeperRuntime::new(&cfg.gatekeeper, store, http));
        deps.gatekeeper = Some(Arc::clone(&runtime));
        d = d.with_gatekeeper(runtime);
    }
    sm.install_admin(deps);
    Rig { d, out, sm, dir }
}

pub(crate) async fn call(r: &mut Rig, method: &str, params: Value) -> Value {
    r.d.handle(RpcRequest {
        jsonrpc: "2.0".into(),
        method: method.into(),
        params,
        id: Some(json!(7)),
    })
    .await;
    loop {
        let line = tokio::time::timeout(Duration::from_secs(10), r.out.recv())
            .await
            .unwrap()
            .unwrap();
        let v: Value = serde_json::from_str(&line).unwrap();
        if v.get("id") == Some(&json!(7)) {
            return v;
        }
    }
}

#[tokio::test]
async fn status_reports_the_layer_off_with_the_consent_notice() {
    let mut r = rig(config(Mode::Off), Some(fake(200)), vec![]);
    let v = call(&mut r, "gatekeeper.status", json!({})).await;
    let s = &v["result"];
    assert_eq!(s["mode"], "off", "{v}");
    assert_eq!(s["backends"][0]["kind"], "openrouter");
    assert_eq!(s["backends"][1]["kind"], "typesafe");
    assert_eq!(s["backends"][0]["has_key"], true);
    assert!(
        s["consent_notice"]
            .as_str()
            .unwrap()
            .contains("leaves your machine")
    );
    assert_eq!(s["today"]["decisions"], 0);
}

#[tokio::test]
async fn the_owners_test_sends_only_the_canned_state_and_is_logged() {
    let jev = fake(200);
    let mut r = rig(config(Mode::Off), Some(Arc::clone(&jev)), vec![]);
    let v = call(&mut r, "gatekeeper.test", json!({"backend": "typesafe"})).await;
    let t = &v["result"];
    assert_eq!(t["ok"], true, "{v}");
    assert_eq!(t["backend"], "typesafe");
    assert_eq!(t["model_answered"], "jev-1.13.0");
    let body = jev.bodies.lock().unwrap()[0].clone();
    let fields: Vec<_> = body["state"].as_object().unwrap().keys().cloned().collect();
    assert_eq!(
        fields,
        ["sample_message"],
        "no user data in a connection test"
    );
    let store = regent_store::Store::open(&r.dir.path().join("state.db")).unwrap();
    let row = &store.gatekeeper_decisions(1).unwrap()[0];
    assert_eq!(
        (row.kind.as_str(), row.model_answered.as_deref()),
        ("test", Some("jev-1.13.0"))
    );
    assert!(
        row.answers_json.as_deref().unwrap().contains("0.85"),
        "confidence logged"
    );
}

#[tokio::test]
async fn a_refused_key_reports_why() {
    let mut r = rig(config(Mode::Off), Some(fake(401)), vec![]);
    let v = call(&mut r, "gatekeeper.test", json!({})).await;
    assert_eq!(v["result"]["ok"], false, "{v}");
    assert_eq!(v["result"]["reason"], "error");
    assert_eq!(v["result"]["detail"], "Auth");
}

#[tokio::test]
async fn bench_reports_latency_percentiles_per_backend() {
    let mut r = rig(config(Mode::Off), Some(fake(200)), vec![]);
    let v = call(&mut r, "gatekeeper.bench", json!({"n": 3})).await;
    let report = v["result"]["backends"].as_array().unwrap().clone();
    assert_eq!(report.len(), 2, "{v}");
    for b in report {
        assert_eq!(
            (b["calls"].as_u64(), b["ok"].as_u64()),
            (Some(3), Some(3)),
            "{b}"
        );
        assert!(b["p50_ms"].is_u64() && b["p95_ms"].is_u64(), "{b}");
    }
}

#[tokio::test]
async fn the_agent_reads_status_but_never_sets_tests_or_benches() {
    let r = rig(config(Mode::Off), Some(fake(200)), vec![]);
    assert!(
        r.sm.run_admin_command("gatekeeper.status", json!({}), false)
            .await
            .is_ok()
    );
    for method in ["gatekeeper.set", "gatekeeper.test", "gatekeeper.bench"] {
        let err =
            r.sm.run_admin_command(method, json!({"mode": "on"}), false)
                .await
                .unwrap_err();
        assert!(err.contains("owner-only"), "{method}: {err}");
    }
    let err =
        r.sm.run_admin_command("gatekeeper.status", json!({}), true)
            .await
            .unwrap_err();
    assert!(err.contains("outside users"), "{err}");
}

/// With no key anywhere, the owner's test says so ("no_key") rather than
/// blaming a breaker; the CLI turns that into "save a key with …". A
/// TypeSafe-only route, so nothing depends on OPENROUTER_API_KEY (the
/// openrouter route's fallback) and no test mutates the process environment.
#[tokio::test]
async fn a_test_with_no_key_reports_no_key() {
    let mut cfg = config(Mode::Off);
    cfg.gatekeeper = cfg
        .gatekeeper
        .with_route(regent_gatekeeper::BackendId::TypeSafe, None)
        .unwrap();
    cfg.gatekeeper.backends[0].api_key_env = "GK_RPC_TEST_KEY_NEVER_SET".to_owned();
    let jev = fake(200);
    let mut r = rig(cfg, Some(Arc::clone(&jev)), vec![]);
    let v = call(&mut r, "gatekeeper.test", json!({})).await;
    assert_eq!(v["result"]["ok"], false, "{v}");
    assert_eq!(v["result"]["reason"], "no_key", "{v}");
    assert_eq!(
        jev.calls.load(Ordering::SeqCst),
        0,
        "nothing sent without a key"
    );
}
