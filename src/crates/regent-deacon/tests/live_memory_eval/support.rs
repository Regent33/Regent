//! Plumbing for the live memory eval. Split from `live_memory_eval.rs`
//! (file-size rule).

use regent_deacon::{
    ProviderFactory, ProviderRegistry, SessionManager, agent_template_from, load_config,
};
use regent_graph::{GraphMemory, MemoryTarget};
use regent_skills::{FsSkillRepository, SkillLibrary};
use regent_store::{ABOUT_SECTIONS, Store};
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tokio::sync::mpsc::{UnboundedReceiver, unbounded_channel};

/// A deacon session manager built the way `main.rs` builds one, on a temp home.
pub fn deacon_in(
    temp: &Path,
) -> (
    Arc<SessionManager>,
    Arc<Store>,
    Arc<GraphMemory>,
    UnboundedReceiver<String>,
) {
    let real = std::env::var_os("REGENT_HOME")
        .map(PathBuf::from)
        .or_else(|| {
            let home = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME"))?;
            Some(PathBuf::from(home).join(".regent"))
        })
        .expect("REGENT_HOME, USERPROFILE or HOME");
    std::fs::copy(real.join("config.yaml"), temp.join("config.yaml"))
        .expect("the owner's config.yaml");
    // SAFETY: one test in this binary, and no task has been spawned yet. The
    // merge reads the real home's credential file; everything after it uses
    // the temp home.
    unsafe { std::env::set_var("REGENT_HOME", &real) };
    let merged = regent_tools::reload_credentials_from_dotenv();
    unsafe { std::env::set_var("REGENT_HOME", temp) };
    let cfg = load_config(temp).unwrap();

    let registry = Arc::new(ProviderRegistry::from_config(&cfg.providers));
    let primary = cfg
        .agents_defaults
        .primary
        .clone()
        .expect("config.yaml sets agents_defaults.primary");
    let main = registry
        .provider_for(&primary)
        .unwrap_or_else(|e| panic!("{e}"));
    println!(
        "model: {primary} (review: {:?}); credential vars merged: {merged}",
        cfg.model.review
    );
    let factory: ProviderFactory = {
        let primary = primary.clone();
        Arc::new(move |model: &str| {
            registry
                .resolve_model_str(model, Some(&primary))
                .and_then(|m| registry.provider_for(&m).ok())
                .unwrap_or_else(|| Arc::clone(&main))
        })
    };

    let store = Arc::new(Store::open(&temp.join("state.db")).unwrap());
    let graph = Arc::new(GraphMemory::new(Arc::clone(&store)));
    graph.sync_constitution().unwrap();
    let skills = Arc::new(SkillLibrary::new(Arc::new(
        FsSkillRepository::new(temp.join("skills")).unwrap(),
    )));
    let (tx, rx) = unbounded_channel();
    let sm = Arc::new(SessionManager::new(
        factory,
        primary.to_string(),
        Arc::clone(&store),
        Arc::clone(&graph),
        skills,
        temp.to_path_buf(),
        agent_template_from(&cfg),
        cfg.tools.clone(),
        tx,
    ));
    sm.set_review_model(cfg.model.review.clone());
    (sm, store, graph, rx)
}

/// Every stored fact as its words: one list per memory entry and per profile
/// line (soul lines too, if a call changed the soul), so a check holds
/// wherever the model chose to file a fact.
pub fn corpus(graph: &GraphMemory, store: &Store, soul: &str) -> Vec<Vec<String>> {
    let mut facts: Vec<String> = [MemoryTarget::Memory, MemoryTarget::User]
        .into_iter()
        .flat_map(|target| graph.entries(target).unwrap())
        .collect();
    let mut rows: Vec<String> = ABOUT_SECTIONS
        .iter()
        .map(|(slug, _)| store.get_persona(&format!("about.{slug}")).unwrap())
        .collect();
    let now = store.get_persona("soul").unwrap();
    if now != soul {
        rows.push(now);
    }
    facts.extend(rows.iter().flat_map(|row| row.lines().map(str::to_owned)));
    facts.iter().map(|fact| words(fact)).collect()
}

fn words(text: &str) -> Vec<String> {
    text.to_lowercase()
        .split(|c: char| !c.is_alphanumeric() && c != '.')
        .map(|word| word.trim_matches('.'))
        .filter(|word| !word.is_empty())
        .map(str::to_owned)
        .collect()
}

/// Some fact has `needle`'s words in a row: "rai" matches "Rai", not "Railway".
pub fn mentions(facts: &[Vec<String>], needle: &str) -> bool {
    facts.iter().any(|fact| has(fact, needle))
}

/// Some fact still names `old` without `new`. A correction may well say
/// "Railway, not fly.io"; a fly.io fact standing alone was never corrected.
pub fn stale(facts: &[Vec<String>], old: &str, new: &str) -> bool {
    facts.iter().any(|fact| has(fact, old) && !has(fact, new))
}

fn has(fact: &[String], needle: &str) -> bool {
    let needle = words(needle);
    fact.windows(needle.len())
        .any(|run| run == needle.as_slice())
}

/// The token counts of the turn just run, from its `turn.usage` notification.
pub fn last_usage(rx: &mut UnboundedReceiver<String>) -> (u64, u64) {
    let mut usage = (0, 0);
    while let Ok(line) = rx.try_recv() {
        let Ok(note) = serde_json::from_str::<Value>(&line) else {
            continue;
        };
        if note["method"] == "turn.usage" {
            let params = &note["params"];
            usage = (
                params["input_tokens"].as_u64().unwrap_or(0),
                params["output_tokens"].as_u64().unwrap_or(0),
            );
        }
    }
    usage
}

pub fn cost(price: (Option<f64>, Option<f64>), input: u64, output: u64) -> String {
    match price {
        (Some(per_in), Some(per_out)) => {
            format!(
                " ≈ ${:.4}",
                (input as f64 * per_in + output as f64 * per_out) / 1e6
            )
        }
        _ => " (set REGENT_EVAL_PRICE_IN/OUT for a cost)".to_owned(),
    }
}

pub fn env_num(name: &str) -> Option<f64> {
    std::env::var(name).ok()?.trim().parse().ok()
}

pub fn now_epoch() -> f64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs_f64()
}
