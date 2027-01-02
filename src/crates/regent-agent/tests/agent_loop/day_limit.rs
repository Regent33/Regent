//! What a day may cost (`limits.dollars_a_day`).

use crate::helpers::{ScriptedProvider, echo_catalog, test_context};
use regent_agent::{Agent, AgentConfig};
use regent_store::{Store, UsageBy, UsageOf, Used};
use std::sync::Arc;

#[tokio::test]
async fn once_the_day_is_paid_for_no_turn_begins() {
    let store = Arc::new(Store::open_in_memory().unwrap());
    let paid = Used {
        input: 10,
        cost_nanos: Some(2_000_000_000),
        ..Default::default()
    };
    store.record_unscoped_usage(&paid).unwrap();
    store.limit_the_day(Some(1.5));
    let mut agent = Agent::new(
        ScriptedProvider::runaway(),
        echo_catalog(),
        Arc::clone(&store),
        test_context(),
        "system",
        AgentConfig::default(),
    )
    .unwrap();
    let why = agent.run_turn("go").await.unwrap_err().to_string();
    assert!(why.contains("$1.50") && why.contains("$2.00"), "{why}");
    let calls = store.usage(UsageOf::Days(1), UsageBy::Day);
    assert_eq!(calls.unwrap()[0].calls, 1, "the model was not asked");
}
