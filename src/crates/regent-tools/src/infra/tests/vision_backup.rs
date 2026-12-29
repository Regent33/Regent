//! A slow or failing picture reader never leaves the caller without an answer.
use super::*;
use std::sync::Mutex;
use tokio::time::sleep;

/// `BEHIND` is shared by every read, so these run one at a time.
static ONE: Mutex<()> = Mutex::new(());

async fn after(ms: u64, answer: Result<&str, &str>) -> Result<String, String> {
    sleep(Duration::from_millis(ms)).await;
    answer.map(str::to_owned).map_err(str::to_owned)
}

fn run<T>(test: impl Future<Output = T>) -> T {
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    BEHIND.store(false, Ordering::Relaxed);
    let clock = tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .start_paused(true)
        .build()
        .unwrap();
    clock.block_on(test)
}

#[test]
fn a_healthy_model_answers_alone() {
    run(async {
        let never = async { panic!("the backup must not be asked") };
        let answer = first_answer(after(900, Ok("main")), never, wait(true)).await;
        assert_eq!(answer.unwrap(), "main");
        assert_eq!(wait(true), CALL_WAIT);
    });
}

/// The owner's failure: nothing from the chosen model for six seconds.
#[test]
fn a_silent_model_is_overtaken_inside_a_calls_budget_and_both_are_asked_next_time() {
    run(async {
        let asked = tokio::time::Instant::now();
        let stuck = std::future::pending();
        let answer = first_answer(stuck, after(1800, Ok("backup")), wait(true)).await;
        assert_eq!(answer.unwrap(), "backup");
        assert!(asked.elapsed() < Duration::from_secs(6));
        assert_eq!(wait(true), Duration::ZERO, "no two silent seconds again");

        // The chosen model is quick again: it is back on its own.
        let answer = first_answer(
            after(500, Ok("main")),
            after(1800, Ok("backup")),
            wait(true),
        );
        assert_eq!(answer.await.unwrap(), "main");
        assert_eq!(wait(true), CALL_WAIT);
    });
}

/// Five reads in a row ran out of a call's six seconds, each after waiting two
/// for the same slow model first (owner, 2026-12-22).
#[test]
fn a_read_cut_off_before_either_answered_still_asks_both_at_once_next_time() {
    run(async {
        let read = first_answer(
            std::future::pending(),
            after(4500, Ok("backup")),
            wait(true),
        );
        let budget = Duration::from_secs(6);
        assert!(tokio::time::timeout(budget, read).await.is_err());

        let read = first_answer(
            std::future::pending(),
            after(4500, Ok("backup")),
            wait(true),
        );
        let answer = tokio::time::timeout(budget, read).await;
        assert_eq!(answer.expect("in time").unwrap(), "backup");
    });
}

#[test]
fn a_failure_goes_to_the_backup_at_once_and_two_failures_name_both() {
    run(async {
        let asked = tokio::time::Instant::now();
        let answer = first_answer(
            after(100, Err("HTTP 500")),
            after(800, Ok("backup")),
            wait(true),
        );
        assert_eq!(answer.await.unwrap(), "backup");
        assert!(asked.elapsed() < Duration::from_secs(1));

        for main_first in [100, 5000] {
            let answer = first_answer(
                after(main_first, Err("HTTP 500")),
                after(800, Err("HTTP 402")),
                wait(true),
            );
            let error = answer.await.unwrap_err();
            assert!(
                error.contains("HTTP 500") && error.contains("HTTP 402"),
                "{error}"
            );
        }
        // A slow model still counts when its backup cannot help.
        let slow = first_answer(after(5000, Ok("main")), after(100, Err("no")), wait(true));
        assert_eq!(slow.await.unwrap(), "main");
    });
}

#[test]
fn the_backup_is_another_route_with_its_own_hosts_key() {
    let vars = |model: &'static str| {
        move |name: &str| {
            let value = match name {
                "REGENT_VISION_BACKUP_BASE_URL" => "https://openrouter.ai/api/v1",
                "REGENT_VISION_BACKUP_MODEL" => model,
                "OPENROUTER_API_KEY" => "or-sentinel",
                "REGENT_VISION_API_KEY" => "vision-sentinel",
                _ => return None,
            };
            Some(value.to_owned()).filter(|value| !value.is_empty())
        }
    };
    let main = ("https://integrate.api.nvidia.com/v1", "glm");
    let (base, model, key) = backup_route(main, vars("luna")).unwrap();
    assert_eq!(
        (base.as_str(), model.as_str()),
        ("https://openrouter.ai/api/v1", "luna")
    );
    assert!(
        key == "or-sentinel",
        "the vision key belongs to another host"
    );
    assert!(backup_route(("https://openrouter.ai/api/v1", "luna"), vars("luna")).is_none());
    assert!(backup_route(main, vars("")).is_none() && backup_route(main, |_| None).is_none());
}
