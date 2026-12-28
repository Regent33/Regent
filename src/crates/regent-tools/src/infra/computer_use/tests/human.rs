use super::*;

#[tokio::test]
async fn human_input_after_the_mark_resolves_the_wait_and_estop_latches_until_rearm() {
    let _guard = TEST_INPUT.lock().await;
    let mark = now_ms();
    tokio::time::sleep(Duration::from_millis(5)).await;
    // Nothing recorded after the mark: the wait must still be pending.
    let pending =
        tokio::time::timeout(Duration::from_millis(120), wait_for_human_input(mark)).await;
    assert!(pending.is_err(), "no human input yet, must keep waiting");
    note_human_input();
    tokio::time::timeout(Duration::from_millis(500), wait_for_human_input(mark))
        .await
        .expect("human input resolves the wait");

    assert!(!halted());
    estop();
    assert!(halted());
    tokio::time::timeout(Duration::from_millis(200), estop_notified())
        .await
        .expect("e-stop wakes the canceller even if it subscribed late");
    estop(); // a second press keeps it latched
    assert!(halted());
    rearm();
    assert!(!halted());
}
