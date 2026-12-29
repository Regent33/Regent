//! A run of a scheduled job as every surface sees it.

use super::run_json;
use regent_store::Store;

#[test]
fn a_run_says_in_one_word_what_came_of_it_and_why() {
    let store = Store::open_in_memory().unwrap();
    let seen = |state: &str| {
        let mut run = store.last_cron_run("job_a").unwrap().unwrap();
        run.state = state.to_owned();
        run.error = Some("HTTP 402".to_owned());
        run_json(&run)
    };
    store
        .claim_job("r1", "cron", "job_a", "News?", "k", 1, None, None, None)
        .unwrap();
    for (kept, said) in [
        ("queued", "running"),
        ("running", "running"),
        // An answer nobody could check is still an answer.
        ("inconclusive", "done"),
        ("succeeded", "done"),
        ("failed", "failed"),
        ("timed_out", "timed_out"),
        ("interrupted", "stopped"),
        ("cancelled", "stopped"),
    ] {
        assert_eq!(seen(kept)["state"], said, "{kept}");
    }
    let failed = seen("failed");
    assert_eq!(
        (&failed["id"], &failed["error"]),
        (&"r1".into(), &"HTTP 402".into())
    );
}
