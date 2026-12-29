//! Rerouting policy: stickiness, shared registry health, and which error
//! classes trigger failover.

use crate::{Flaky, request};
use regent_providers::{ChatProvider, FallbackChat, FallbackHealth, ProviderError, gone};
use std::sync::Arc;
use std::time::Duration;

#[tokio::test]
async fn reroutes_when_primary_down_and_stays_while_it_rests() {
    let primary = Flaky::failing_with("primary", || ProviderError::Exhausted {
        attempts: 3,
        last: "503".into(),
    });
    let secondary = Flaky::healthy("secondary");
    let chain = FallbackChat::new(vec![primary.clone(), secondary.clone()]).unwrap();

    // Call 1: primary is down → reroute to the secondary.
    let first = chain.complete(&request()).await.unwrap();
    assert!(first.message.content.unwrap().contains("secondary"));

    // Call 2: the survivor answered, so the chain starts there and does not
    // re-hammer the dead primary (nor pay its retry backoff) every turn.
    chain.complete(&request()).await.unwrap();
    assert_eq!(
        primary.calls(),
        1,
        "dead primary not retried while it rests"
    );
    assert_eq!(secondary.calls(), 2, "stays on the survivor");
}

#[tokio::test]
async fn shared_health_skips_a_recent_failure_across_sessions_then_recovers() {
    let primary = Flaky::failing_with("primary", || ProviderError::Network("down".into()));
    let secondary = Flaky::healthy("secondary");
    let health = Arc::new(FallbackHealth::new(Duration::from_millis(40)));
    let build = || {
        FallbackChat::with_shared_health(
            vec![primary.clone(), secondary.clone()],
            vec!["provider/primary".into(), "provider/secondary".into()],
            Arc::clone(&health),
        )
        .unwrap()
    };

    build().complete(&request()).await.unwrap();
    assert_eq!(primary.calls(), 1);

    // A fresh session shares the registry health and goes straight to the
    // survivor instead of paying the primary timeout again.
    build().complete(&request()).await.unwrap();
    assert_eq!(primary.calls(), 1);
    assert_eq!(secondary.calls(), 2);

    tokio::time::sleep(Duration::from_millis(50)).await;
    build().complete(&request()).await.unwrap();
    assert_eq!(
        primary.calls(),
        2,
        "cooldown expiry re-probes automatically"
    );
}

#[tokio::test]
async fn rate_limited_primary_completes_on_fallback() {
    // 429 on the primary is transient → fail over and complete on the fallback.
    let primary = Flaky::failing_with("primary", || ProviderError::RateLimited {
        retry_after_ms: None,
    });
    let secondary = Flaky::healthy("secondary");
    let chain = FallbackChat::new(vec![primary.clone(), secondary.clone()]).unwrap();

    let response = chain.complete(&request()).await.unwrap();
    assert!(response.message.content.unwrap().contains("secondary"));
    assert_eq!(primary.calls(), 1, "primary attempted once");
    assert_eq!(secondary.calls(), 1, "fallback served the answer");
}

#[tokio::test]
async fn auth_errors_fail_over_but_client_errors_do_not() {
    let bad_key = Flaky::failing_with("bad-key", || ProviderError::Auth { status: 401 });
    let healthy = Flaky::healthy("backup");
    let chain = FallbackChat::new(vec![bad_key, healthy]).unwrap();
    assert!(chain.complete(&request()).await.is_ok());

    let bad_request = Flaky::failing_with("bad-request", || ProviderError::Api {
        status: 400,
        body: "malformed".into(),
    });
    let never_reached = Flaky::healthy("unreachable");
    let chain = FallbackChat::new(vec![bad_request, never_reached.clone()]).unwrap();
    let error = chain.complete(&request()).await.unwrap_err();
    assert!(matches!(error, ProviderError::Api { status: 400, .. }));
    assert_eq!(never_reached.calls(), 0, "4xx must not trigger failover");
}

/// 402 (out of credit) and 404 (a model this host no longer serves) are one
/// host's problem: another provider would answer, so the chain moves on. 400
/// and 413 (a request too large for any host) fail the same way everywhere.
#[tokio::test]
async fn out_of_credit_and_model_gone_fail_over_but_400_and_413_do_not() {
    type Make = fn() -> ProviderError;
    let moves_on: [(u16, Make); 2] = [
        (402, || ProviderError::Api {
            status: 402,
            body: "no credit".into(),
        }),
        (404, || ProviderError::Api {
            status: 404,
            body: "no model".into(),
        }),
    ];
    for (status, make) in moves_on {
        let backup = Flaky::healthy("backup");
        let chain =
            FallbackChat::new(vec![Flaky::failing_with("dead", make), backup.clone()]).unwrap();
        assert!(
            chain.complete(&request()).await.is_ok(),
            "{status} fails over"
        );
        assert_eq!(backup.calls(), 1);
    }
    let stops: [(u16, Make); 2] = [
        (400, || ProviderError::Api {
            status: 400,
            body: "bad".into(),
        }),
        (413, || ProviderError::Api {
            status: 413,
            body: "big".into(),
        }),
    ];
    for (status, make) in stops {
        let never = Flaky::healthy("never");
        let chain =
            FallbackChat::new(vec![Flaky::failing_with("bad", make), never.clone()]).unwrap();
        assert!(
            chain.complete(&request()).await.is_err(),
            "{status} surfaces"
        );
        assert_eq!(never.calls(), 0, "{status} must not trigger failover");
    }
}

#[tokio::test]
async fn whole_chain_down_returns_the_picked_ones_error_and_empty_chain_rejected() {
    let a = Flaky::failing_with("a", || ProviderError::RateLimited {
        retry_after_ms: None,
    });
    let b = Flaky::failing_with("b", || ProviderError::Network("refused".into()));
    let chain = FallbackChat::new(vec![a, b]).unwrap();
    let error = chain.complete(&request()).await.unwrap_err();
    assert!(matches!(error, ProviderError::RateLimited { .. }));

    assert!(FallbackChat::new(vec![]).is_err());
}

/// The main model was out of credit and the first stand-in "not found for
/// account". With a cap on failovers, the end of the list was not reached
/// (2026-12-26).
#[tokio::test]
async fn a_whole_list_is_followed_past_models_that_are_not_there() {
    fn no_such_model() -> ProviderError {
        ProviderError::Api {
            status: 404,
            body: "{\"error\":\"not found\"}".into(),
        }
    }
    let busy = Flaky::failing_with("busy", || ProviderError::RateLimited {
        retry_after_ms: None,
    });
    let dead: Vec<_> = ["dead-1", "dead-2", "dead-3"]
        .map(|name| Flaky::failing_with(name, no_such_model))
        .into();
    let (fourth, last) = (Flaky::healthy("fourth"), Flaky::healthy("last"));
    let mut list: Vec<Arc<dyn ChatProvider>> = vec![busy.clone()];
    list.extend(dead.iter().map(|d| d.clone() as Arc<dyn ChatProvider>));
    list.extend([fourth.clone() as Arc<dyn ChatProvider>, last.clone()]);
    let refs: Vec<_> = (list.iter())
        .map(|p| regent_kernel::ModelRef::new("gone-test", p.model()))
        .collect();
    let chain = FallbackChat::for_models(list, &refs, Arc::default()).unwrap();

    let said = chain.complete(&request()).await.unwrap().message.content;
    assert!(said.unwrap().contains("fourth"), "in the order of the list");
    assert!(dead.iter().all(|d| d.calls() == 1));
    assert_eq!(last.calls(), 0);
    assert!(gone::is_gone("gone-test", "dead-2"));
    assert!(!gone::is_gone("gone-test", "busy"));
    assert!(!gone::is_gone("gone-test", "fourth"));
}
