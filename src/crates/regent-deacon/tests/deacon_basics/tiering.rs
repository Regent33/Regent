//! SPL P4 (§3.5): adaptive tool tiering — residency is earned by usage — and
//! the catalog-size acceptance gate. The behavioral risk (the model not
//! *realizing* it needs a deferred tool) is covered by the post-ship eval;
//! these tests prove the mechanics: unused tools defer, pinned and
//! recently-used tools stay resident, and the default model-facing catalog
//! fits the ≤1.5k-token ceiling. (ADR-038 light-profile routing/escalation
//! tests live in light_profile.rs.)

use crate::helpers::{ScriptedProvider, make_session_manager, make_session_manager_with_tools};
use regent_kernel::{ChatMessage, SessionId};
use serde_json::{Value, json};
use tempfile::TempDir;

/// The model-facing tool names from `fixed_prefix`'s serialized definitions.
pub(crate) fn visible_names(defs_json: &str) -> Vec<String> {
    let v: Value = serde_json::from_str(defs_json).unwrap();
    v.as_array()
        .unwrap()
        .iter()
        .map(|d| d["name"].as_str().unwrap().to_owned())
        .collect()
}

/// Wire-shape token estimate (chars/4) of one definition, matching
/// `token_budget.rs` so numbers are comparable across the two files.
fn wire_tokens(def: &Value) -> usize {
    json!({
        "name": def["name"],
        "description": def["description"],
        "input_schema": def["parameters"],
    })
    .to_string()
    .chars()
    .count()
    .div_ceil(4)
}

// A fresh store has no usage → every unpinned tool defers; pinned tools and
// the load_tools loader stay; the model-facing catalog fits the P4 ceiling.
#[tokio::test]
async fn fresh_store_defers_unpinned_and_catalog_fits_the_ceiling() {
    let dir = TempDir::new().unwrap();
    let provider = ScriptedProvider::with(vec![]);
    let (sm, _rx) = make_session_manager(&dir, provider);
    sm.install_admin(regent_deacon::AdminDeps::default());

    let (_prompt, defs_json) = sm.fixed_prefix().await.unwrap();
    let names = visible_names(&defs_json);

    for pinned in [
        "read_file",
        "terminal",
        "web_search",
        "memory_search",
        "session_search",
        "current_time",
        "play",
        "code_task",
        "apply_patch",
    ] {
        assert!(
            names.contains(&pinned.to_owned()),
            "{pinned} stays resident"
        );
    }
    assert!(names.contains(&"load_tools".to_owned()), "loader present");
    for unused in ["memory", "background_task", "video_analyze"] {
        assert!(
            !names.contains(&unused.to_owned()),
            "{unused} has no recorded use — deferred"
        );
    }

    // Acceptance ceiling. P4's proposal target was 1.5k with a minimal pinned
    // set; the user then mandated (2026-07-11) that recall, time, web-fetch,
    // skills loaders, and the code_task router never hide behind load_tools —
    // that richer always-on set measures ~2.1k. 2026-07-16: create_document +
    // the 10 everyday tools shipped deferred, growing the load_tools index by
    // ~190 tokens (11 entries × name + 60-char hook), followed by the native
    // document/everyday surface, brought the measured catalog to 2.61k.
    // 2026-07-18: camera_capture (137) + vision_analyze (158) moved from
    // deferred to pinned so a Butler "can you see me?" turn is callable on
    // turn 1 — deferred, they forced the weak driver into a reasoning-only
    // dead-end that fires reveal_all_deferred and busts the tier0 prompt-prefix
    // cache for the rest of the vision exchange. Net +~250 (full schemas in,
    // their load_tools hooks out) puts the measured catalog at 2.86k — a
    // one-time first-turn cost that then rides the STABLE cached prefix (no
    // mid-session reveal, no repeated cache bust).
    // 2026-07-27: the owner made board tracking unconditional — every task
    // request files a card — so `kanban` can no longer sit behind a load_tools
    // hop a weak model skips. Its schema (action enum + 4 fields) is ~250,
    // trimmed to ~160 net by cutting the category list out of its description
    // (that list lives in the system prompt; duplicating it bought nothing).
    // Measured 3.11k. Raised deliberately: this gate exists to catch
    // ACCIDENTAL growth, and a tool the prompt requires on every turn is not
    // that. It still stops regression from HERE.
    // 2026-08-10: measured 3.15k EXACTLY — zero headroom. `session_list` gained
    // an `actions` mode (+19: 100 -> 119) after the owner hit a light chat
    // claiming "no record" of a website it had itself opened; every read path
    // over the action log was relevance-ranked or metadata-only. Folded into an
    // already-resident tool rather than added as a new one precisely because of
    // this gate — a new tool's own name/description overhead cost ~3x the mode.
    // Raised deliberately, same as the kanban raise above: this gate catches
    // ACCIDENTAL growth, and it still stops regression from HERE.
    //
    // Repayment target for the token phase, measured the same day: `load_tools`
    // alone is 550 tokens — 17% of the whole catalog — because its index caps
    // each deferred tool at a 60-char hook and MOST tools are deferred. Trim
    // that and this ceiling should come DOWN, not up. Next three: kanban 246,
    // session_list 119, file_edit 161.
    // 2026-10-17: +12 (3.187k) for Butler Point's `point_at`, the owner's
    // ask. It is deferred, so the cost is its `load_tools` index entry alone.
    // 2026-10-24: +20 (3.207k) for `read_persona` (A4: reads left
    // update_persona, whose `get` had no payload to require). Deferred too, so
    // again only its index entry.
    // 2026-11-03: +19 (3.226k) for `setup_rea` (Part B, the approval-gated
    // REA install). Deferred, so again only its index entry: the first 60
    // characters of its description, whatever they say.
    // 2026-11-09: +50 (3.280k) for `render_video`, `edit_video` and
    // `setup_ffmpeg` (Part C, video). All three are deferred, so again only
    // their index entries (about 17 tokens each) in `load_tools`.
    // 2026-11-12: +30 (3.320k) for `create_project` and `export_project`
    // (Part D, Regent Create). Deferred too: two more index entries.
    // 2026-11-27: +60 (3.380k) for `setup_matting`, `setup_sounds` and
    // `find_sounds` (Part D2, clips and sound). Deferred: three index entries.
    // 2026-12-25: +110 (3.490k) for faster computer use: `say` on `play`,
    // `open_url` and `computer_use` (21 each) saves a whole second model call,
    // and windows by name instead of `list_windows` first saves another.
    // 2026-12-28: +230 (3.720k) for `computer_use`: `set` with two worked
    // examples, formatted text, writing by hand. Without the examples the model
    // clicked and pressed letters: a form took 14 s and now 5, a mail came out
    // wrong and is right in 3.3 (docs/plans/regent-anywhere-vs-skydive.md).
    let v: Value = serde_json::from_str(&defs_json).unwrap();
    let total: usize = v.as_array().unwrap().iter().map(wire_tokens).sum();
    assert!(
        total <= 3_720,
        "model-facing catalog is {total} tokens (> 3.72k): {names:?}"
    );
}

// The `tools.deferred` defaults name tools by bare string — nothing else ties
// them to the registry, so a tool rename would silently stop deferring it
// (quietly regressing the token budget). Pin the core-catalog-registered
// entries to reality; the rest are deacon-wired and exercised above.
#[test]
fn default_deferred_names_match_registered_core_tools() {
    let registered: std::collections::BTreeSet<String> = regent_tools::core_catalog()
        .definitions()
        .into_iter()
        .map(|d| d.name)
        .collect();
    let deferred = regent_deacon::ToolsConfig::default().deferred;
    for name in [
        "create_document",
        "calc",
        "convert",
        "date_calc",
        "dictionary",
        "qr_code",
        "random_gen",
        "reminder",
        "sun_moon",
        "weather",
        "world_time",
        "image_generation",
        "video_generation",
        "audio_generation",
        "video_analyze",
        "control_app",
        "read_document",
    ] {
        assert!(
            deferred.iter().any(|d| d == name),
            "'{name}' fell out of the deferred defaults"
        );
        assert!(
            registered.contains(name),
            "deferred default '{name}' is not a registered core tool — renamed?"
        );
    }
}

// A tool invoked inside the 30-day window earns residency: its schema is back
// in the catalog at the next session build, unprompted.
#[tokio::test]
async fn recorded_use_promotes_a_tool_back_into_the_catalog() {
    let dir = TempDir::new().unwrap();
    let provider = ScriptedProvider::with(vec![]);
    let (sm, _rx) = make_session_manager(&dir, provider);
    sm.install_admin(regent_deacon::AdminDeps::default());

    // A recorded memory-tool invocation (the messages ledger IS the counter).
    let sid = SessionId::generate();
    sm.store_handle()
        .create_session(&sid, "deacon", None, None, None)
        .unwrap();
    sm.store_handle()
        .append_message(
            &sid,
            &ChatMessage::tool_result("call_1", "memory", "{\"ok\":true}"),
            None,
            None,
        )
        .unwrap();

    let (_prompt, defs_json) = sm.fixed_prefix().await.unwrap();
    let names = visible_names(&defs_json);
    assert!(
        names.contains(&"memory".to_owned()),
        "usage earned residency: {names:?}"
    );
    // Still-unused peers stay deferred.
    assert!(!names.contains(&"background_task".to_owned()));
}

#[path = "tiering_profiles.rs"]
mod profiles;
