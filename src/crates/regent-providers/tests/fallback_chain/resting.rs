//! How long a refused provider rests, and the way back to the picked one.

use crate::{Flaky, request};
use regent_providers::{ChatProvider, FallbackChat, FallbackHealth, ProviderError};
use std::sync::Arc;
use std::time::Duration;

#[tokio::test(start_paused = true)]
async fn unpaid_slot_rests_for_a_minute_even_across_models() {
    let primary = Flaky::failing_with("primary", || ProviderError::Api {
        status: 402,
        body: "private response".into(),
    });
    let other = Flaky::healthy("same slot");
    let backup = Flaky::healthy("other slot");
    let health = Arc::new(FallbackHealth::default());
    use regent_kernel::ModelRef;
    let build = || {
        FallbackChat::for_models(
            vec![primary.clone(), other.clone(), backup.clone()],
            &[
                ModelRef::new("host", "a"),
                ModelRef::new("host", "b").with_key_slot(1),
                ModelRef::new("host", "a").with_key_slot(2),
            ],
            Arc::clone(&health),
        )
        .unwrap()
    };
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
    regent_providers::with_credit_notice(move |note| tx.send(note).unwrap(), async {
        build()
            .complete_streaming(&request(), &|_| {
                assert_eq!(rx.len(), 1, "explain the fallback before streaming");
            })
            .await
            .unwrap();
    })
    .await;
    assert_eq!(
        rx.try_recv().unwrap(),
        "host is out of credit on key 1. Answering with other slot instead."
    );
    assert!(rx.try_recv().is_err());
    assert_eq!(other.calls(), 0, "same empty wallet tried again");
    assert_eq!(backup.calls(), 1);
    tokio::time::advance(Duration::from_secs(59)).await;
    build().complete(&request()).await.unwrap();
    assert_eq!(primary.calls(), 1);
    tokio::time::advance(Duration::from_secs(1)).await;
    build().complete(&request()).await.unwrap();
    assert_eq!(primary.calls(), 2);
    assert_eq!(other.calls(), 0);
}

#[tokio::test(start_paused = true)]
async fn with_nobody_else_to_ask_each_try_asks_the_unpaid_one_again() {
    // "Add credit and try again" has to be true: resting for ten minutes would
    // refuse the owner who has just topped up.
    let primary = Flaky::failing_with("only", || ProviderError::Api {
        status: 402,
        body: "insufficient balance".into(),
    });
    let same_wallet = Flaky::healthy("same wallet");
    let chain = FallbackChat::for_models(
        vec![primary.clone(), same_wallet.clone()],
        &[
            regent_kernel::ModelRef::new("host", "only"),
            regent_kernel::ModelRef::new("host", "other"),
        ],
        Arc::new(FallbackHealth::default()),
    )
    .unwrap();
    for tries in 1..=2 {
        assert!(matches!(
            chain.complete(&request()).await,
            Err(ProviderError::Api { status: 402, .. })
        ));
        assert_eq!(primary.calls(), tries);
    }
    assert!(chain.complete_streaming(&request(), &|_| {}).await.is_err());
    assert_eq!(primary.calls(), 3);
    assert_eq!(same_wallet.calls(), 0, "once a turn is enough");
}

/// One refusal, and a weaker stand-in answered every call for the rest of the
/// evening, while the model the owner had picked was fine again (2026-12-26).
#[tokio::test(start_paused = true)]
async fn it_goes_back_to_the_picked_model_and_asks_a_dead_one_less_and_less() {
    let picked = Flaky::failing_with("picked", || ProviderError::Api {
        status: 402,
        body: "given your current in-flight requests".into(),
    });
    let stand_in = Flaky::healthy("stand-in");
    let chain = FallbackChat::new(vec![picked.clone(), stand_in.clone()]).unwrap();
    chain.complete(&request()).await.unwrap();
    assert_eq!(chain.model(), "stand-in");
    picked.recover();
    chain.complete(&request()).await.unwrap();
    assert_eq!(chain.model(), "stand-in", "it rests for five seconds");
    tokio::time::advance(Duration::from_secs(5)).await;
    chain.complete(&request()).await.unwrap();
    assert_eq!(chain.model(), "picked");

    let dead = Flaky::failing_with("dead", || ProviderError::Network("down".into()));
    let chain = FallbackChat::new(vec![dead.clone(), stand_in]).unwrap();
    for _ in 0..20 {
        chain.complete(&request()).await.unwrap();
        tokio::time::advance(Duration::from_secs(30)).await;
    }
    assert!(dead.calls() <= 6, "{} times in ten minutes", dead.calls());
}
