//! Unit tests for `cache`.

use super::DecisionCache;
use crate::domain::entities::answer::{BackendId, Decision};
use tokio::time::{Duration, Instant, advance};

fn decision() -> Decision {
    Decision {
        answers: Default::default(),
        model_requested: "typesafe/jev-1.13".into(),
        model_answered: "jev-1.13.0".into(),
        backend: BackendId::OpenRouter,
        latency_ms: 200,
        input_tokens: 300,
        cost_usd: 0.0,
    }
}

#[tokio::test(start_paused = true)]
async fn entries_expire_and_zero_ttl_never_caches() {
    let mut c = DecisionCache::default();
    let ttl = Duration::from_secs(600);
    c.put("k".into(), decision(), ttl, Instant::now());
    assert!(c.get("k", ttl, Instant::now()).is_some());
    advance(Duration::from_secs(601)).await;
    assert!(c.get("k", ttl, Instant::now()).is_none());

    c.put("z".into(), decision(), Duration::ZERO, Instant::now());
    assert!(c.get("z", ttl, Instant::now()).is_none());
}

#[tokio::test(start_paused = true)]
async fn it_stays_bounded() {
    let mut c = DecisionCache::default();
    let ttl = Duration::from_secs(600);
    for i in 0..300 {
        c.put(format!("k{i}"), decision(), ttl, Instant::now());
        advance(Duration::from_millis(1)).await;
    }
    assert_eq!(c.entries.len(), super::MAX_ENTRIES);
    assert!(c.get("k0", ttl, Instant::now()).is_none(), "oldest evicted");
    assert!(c.get("k299", ttl, Instant::now()).is_some());
}
