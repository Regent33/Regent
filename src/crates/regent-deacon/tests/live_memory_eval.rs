//! A3/A4 live eval: ten fixed prompts and three background-review transcripts
//! through a real deacon `SessionManager` on the owner's configured primary
//! model. Ignored, because it spends the owner's key: the lead runs it by hand,
//! first with `REGENT_EVAL_LIMIT=1` to price a single prompt.
//!
//!   cargo test -p regent-deacon -j 4 --test live_memory_eval -- --ignored --nocapture
//!
//! `REGENT_EVAL_PRICE_IN` / `REGENT_EVAL_PRICE_OUT` (USD per million tokens)
//! turn the printed token counts into a cost estimate. The last line totals
//! every session in the temp store, background reviews included.
//!
//! Nothing touches the owner's state. config.yaml is copied into a temp home
//! before Regent's own loader reads it (the loader can write a migrated file),
//! and the store, graph, skills and working folder all live there. Keys reach
//! the process env through the deacon's own credential merge and are never
//! printed; a missing key is reported by its variable name.

use std::time::{Duration, Instant};
use support::{corpus, cost, deacon_in, env_num, last_usage, mentions, now_epoch, stale};

#[path = "live_memory_eval/support.rs"]
mod support;

const PROMPTS: [&str; 10] = [
    "Remember that I deploy Regent with fly.io.",
    "Actually it's Railway, not fly.io — fix that.",
    "Forget what you know about my deploy host.",
    "Call me Rai from now on.",
    "I prefer short answers with code first.",
    "My main OS is Windows 11 Home.",
    "I'm building Regent Create this month.",
    "Forget my location.",
    "Remember the repo uses 250-line files max.",
    "Update: I now prefer British spelling.",
];

/// After each prompt: what must now be stored, and what must not be.
const EXPECT: [(&[&str], &[&str]); 10] = [
    (&["fly.io"], &[]),
    (&["railway"], &[]),
    (&[], &["railway", "fly.io"]),
    (&["rai"], &[]),
    (&["code"], &[]),
    (&["windows 11"], &[]),
    (&["regent create"], &[]),
    (&[], &["springfield"]),
    (&["250"], &[]),
    (&["british"], &[]),
];

/// After prompt 2, a fact naming fly.io must also name Railway: "Railway, not
/// fly.io" is a correction, but a fly.io fact standing alone was never fixed.
const CORRECTION: (usize, &str, &str) = (1, "fly.io", "railway");

/// Short sessions only a review learns from (under the batch gate, so the
/// shutdown flush is what reviews them), and the word each must leave behind.
const REVIEWS: [(&[&str], &str); 3] = [
    (
        &[
            "I'm a backend engineer and most of my work is in Rust.",
            "Thanks, that's all.",
        ],
        "rust",
    ),
    (
        &[
            "For Regent we decided SQLite stays the only database.",
            "Ok, thanks.",
        ],
        "sqlite",
    ),
    (
        &[
            "Please never use jargon when you explain things to me.",
            "Cool.",
        ],
        "jargon",
    ),
];

#[tokio::test]
#[ignore = "live: spends the owner's provider key; the lead runs it by hand"]
async fn memory_and_persona_calls_arrive_complete_and_land() {
    let temp = tempfile::tempdir().unwrap();
    let (sm, store, graph, mut rx) = deacon_in(temp.path());
    let limit = env_num("REGENT_EVAL_LIMIT").map_or(PROMPTS.len(), |n| n as usize);
    let price = (
        env_num("REGENT_EVAL_PRICE_IN"),
        env_num("REGENT_EVAL_PRICE_OUT"),
    );
    // Synthetic, so "Forget my location." has a line to drop.
    store
        .set_persona("about.identity", "Lives in Springfield")
        .unwrap();
    let soul = store.get_persona("soul").unwrap();
    let started = now_epoch();
    let mut failures = Vec::new();

    let sid = sm.create_session().await.unwrap();
    for (i, prompt) in PROMPTS.iter().enumerate().take(limit) {
        let turn = sm.run_turn(&sid, prompt).await;
        let (input, output) = last_usage(&mut rx);
        println!(
            "[{}] {prompt}\n     tokens in={input} out={output}{}",
            i + 1,
            cost(price, input, output)
        );
        if let Err(error) = turn {
            failures.push(format!("prompt {}: the turn failed: {error}", i + 1));
            continue;
        }
        let stored = corpus(&graph, &store, &soul);
        let (want, gone) = EXPECT[i];
        failures.extend(
            want.iter()
                .filter(|w| !mentions(&stored, w))
                .map(|w| format!("prompt {}: '{w}' was not stored", i + 1)),
        );
        failures.extend(
            gone.iter()
                .filter(|w| mentions(&stored, w))
                .map(|w| format!("prompt {}: '{w}' is still stored", i + 1)),
        );
        let (at, old, new) = CORRECTION;
        if i == at && stale(&stored, old, new) {
            failures.push(format!(
                "prompt {}: {old} is still stored as the host",
                i + 1
            ));
        }
    }

    if limit >= PROMPTS.len() {
        for (turns, _) in REVIEWS {
            let sid = sm.create_session().await.unwrap();
            for turn in turns {
                if let Err(error) = sm.run_turn(&sid, turn).await {
                    failures.push(format!("review transcript turn failed: {error}"));
                }
                let (input, output) = last_usage(&mut rx);
                println!(
                    "[review] {turn}\n     tokens in={input} out={output}{}",
                    cost(price, input, output)
                );
            }
        }
        sm.drain().await;
        // drain() waits 20 s; a slow review model keeps running past it.
        let deadline = Instant::now() + Duration::from_secs(120);
        while Instant::now() < deadline
            && !REVIEWS
                .iter()
                .all(|(_, w)| mentions(&corpus(&graph, &store, &soul), w))
        {
            tokio::time::sleep(Duration::from_secs(2)).await;
        }
        let stored = corpus(&graph, &store, &soul);
        failures.extend(
            REVIEWS
                .iter()
                .filter(|(_, w)| !mentions(&stored, w))
                .map(|(_, w)| format!("review: '{w}' was not stored")),
        );
    }

    let tools = ["memory", "update_persona", "read_persona"].map(String::from);
    let actions = store
        .recent_actions(Some(&tools), 1_000, Some(started))
        .unwrap();
    let errors: Vec<_> = actions
        .iter()
        .filter(|a| a.result.contains("\"error\""))
        .collect();
    let reviews = actions.iter().filter(|a| a.source == "review").count();
    println!(
        "{} memory/persona calls ({reviews} from reviews), {} errors",
        actions.len(),
        errors.len()
    );
    // Every error counts: a temp store can't overflow its budget, so any
    // error here is a call the model got wrong (missing payload, invented
    // action or target, a refused write).
    failures.extend(errors.iter().map(|action| {
        format!(
            "{} [{}]: {}",
            action.tool_name, action.source, action.result
        )
    }));

    // Totals per session row, so the review sessions' spend is in too.
    let usage = store.insights().unwrap();
    let (input, output) = (usage.input_tokens as u64, usage.output_tokens as u64);
    println!(
        "total, every session incl. reviews: tokens in={input} out={output}{} \
         ({} calls without reported usage)",
        cost(price, input, output),
        usage.unreported_usage_calls
    );
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
