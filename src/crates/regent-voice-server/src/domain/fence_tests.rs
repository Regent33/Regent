//! `FenceGate`: what is spoken and when a diagram is ready. Split from
//! `fence.rs` (file-size rule).
use super::*;

#[test]
fn fenced_span_opened_and_closed_across_deltas_is_never_spoken() {
    let mut g = FenceGate::new();
    assert_eq!(g.push("Here is the plan. ```present"), "Here is the plan. ");
    assert_eq!(g.push("{\"type\":\"flow\","), "", "inside fence — dropped");
    assert_eq!(g.push("\"title\":\"X\"}"), "", "still inside — dropped");
    assert_eq!(g.push("```Thanks."), "Thanks.", "closes, tail spoken");
}

#[test]
fn text_before_and_after_a_fence_survives_intact() {
    let mut g = FenceGate::new();
    // Whole fence in one delta: prose on both sides is kept, JSON removed.
    assert_eq!(
        g.push("Before. ```present\n{\"a\":1}\n``` After."),
        "Before.  After."
    );
}

#[test]
fn a_marker_split_across_two_deltas_is_still_detected() {
    let mut g = FenceGate::new();
    // First delta ends on two backticks (ambiguous — carried, not spoken).
    assert_eq!(g.push("Intro ``"), "Intro ");
    // The third backtick arrives next; the fence opens and its body drops.
    assert_eq!(
        g.push("`json\n{\"n\":1}"),
        "",
        "fence detected despite split"
    );
}

#[test]
fn lone_backticks_that_never_form_a_fence_are_kept() {
    let mut g = FenceGate::new();
    assert_eq!(g.push("use `cargo` now."), "use `cargo` now.");
}

/// The leading diagram spec must be announced the moment it completes —
/// it produces no speakable text, so nothing else would flush it.
#[test]
fn closing_a_fence_is_reported_once_on_the_delta_that_closed_it() {
    let mut g = FenceGate::new();
    g.push("```json");
    assert!(!g.closed_fence(), "still open");
    g.push("{\"type\":\"flow\"}");
    assert!(!g.closed_fence(), "still open");
    g.push("```");
    assert!(g.closed_fence(), "the spec is complete");
    g.push(" Now the explanation.");
    assert!(!g.closed_fence(), "not re-reported on later deltas");
}

/// Weak voice models drop the ``` and emit the spec as a bare object. It
/// was spoken aloud AND the diagram waited for a whole sentence.
#[test]
fn a_bare_leading_spec_object_is_never_spoken_and_flushes_on_close() {
    let mut g = FenceGate::new();
    assert_eq!(g.push("{\"type\":\"flow\","), "", "bare spec is not speech");
    assert!(!g.closed_fence(), "still open");
    assert_eq!(g.push("\"title\":\"X\"}"), "", "still the spec");
    assert!(
        g.closed_fence(),
        "complete: flush it now, do not wait for speech"
    );
    assert_eq!(g.push(" Here is how it works."), " Here is how it works.");
    assert!(!g.closed_fence(), "not re-reported");
}

#[test]
fn a_brace_inside_a_spec_label_does_not_unbalance_it() {
    let mut g = FenceGate::new();
    // Braces and an escaped quote INSIDE strings must not move the depth.
    assert_eq!(g.push("{\"title\":\"step {1} of \\\"two\\\"\"}"), "");
    assert!(g.closed_fence(), "the object really closed");
    assert_eq!(g.push("Done."), "Done.");
}

#[test]
fn a_brace_after_speech_has_started_is_ordinary_text() {
    let mut g = FenceGate::new();
    assert_eq!(
        g.push("Use the {placeholder} there."),
        "Use the {placeholder} there."
    );
    assert!(!g.closed_fence());
}

#[test]
fn an_object_that_never_closes_cannot_mute_the_whole_turn() {
    let mut g = FenceGate::new();
    assert_eq!(g.push("{ not really a spec "), "");
    // Past the bound the gate gives up and speech resumes.
    let long = "x".repeat(BARE_OBJECT_MAX);
    let spoken = g.push(&long);
    assert!(!spoken.is_empty(), "the gate must recover, not stay silent");
    assert_eq!(g.push(" and then some."), " and then some.");
}

const SPEC: &str = "{\"type\":\"flow\",\"title\":\"step {1}\"}";

/// The model opened a block, wrote the whole spec and its answer, and never
/// closed it: the caller heard nothing at all (owner, 2026-12-22).
#[test]
fn words_after_a_spec_whose_fence_was_never_closed_are_spoken() {
    let mut g = FenceGate::new();
    assert_eq!(g.push("```json\n"), "");
    assert_eq!(g.push(SPEC), "");
    assert!(!g.closed_fence(), "the closing fence may still come");
    assert_eq!(g.push("\n\n"), "");
    assert_eq!(g.push("First you boil"), "First you boil");
    assert!(g.closed_fence(), "the spec is complete: draw it now");
    assert_eq!(g.push(" the water."), " the water.");
    assert!(!g.closed_fence(), "reported once");
}

#[test]
fn a_fence_that_comes_late_does_not_mute_the_rest() {
    let mut g = FenceGate::new();
    let spoken = g.push(&format!(
        "```present\n{SPEC}\nThat is it.\n```\nAnything else?"
    ));
    assert_eq!(spoken, "That is it.\n\nAnything else?");
}

/// A stray brace or comma after the spec is still the block, not speech.
#[test]
fn stray_json_after_the_spec_is_not_spoken() {
    let mut g = FenceGate::new();
    assert_eq!(
        g.push(&format!("```json\n{SPEC}}},\n```\nDone.")),
        "\nDone."
    );
    let mut g = FenceGate::new();
    let two = format!("```json\n{SPEC},\n{SPEC}\n```\nDone.");
    assert_eq!(g.push(&two), "\nDone.");
}

/// Only a diagram block is followed: other code stays silent to its fence.
#[test]
fn other_code_blocks_are_silent_to_their_end() {
    let mut g = FenceGate::new();
    assert_eq!(
        g.push("```rust\n{ let a = 1; } // words\n```\nDone."),
        "\nDone."
    );
    let mut g = FenceGate::new();
    assert_eq!(g.push("```json\n[1, 2] words\n```Done."), "Done.");
}

/// A label or a fence can straddle two deltas anywhere.
#[test]
fn an_unclosed_spec_streamed_one_character_at_a_time_is_the_same() {
    let mut g = FenceGate::new();
    let mut spoken = String::new();
    let mut ready = 0;
    for c in format!("```json\n{SPEC}\nIt boils `fast`.").chars() {
        spoken += &g.push(&c.to_string());
        ready += usize::from(g.closed_fence());
    }
    assert_eq!((spoken.as_str(), ready), ("It boils `fast`.", 1));
}

/// The diagram grows on screen while it is written, about ten times a second,
/// and only while it is written.
#[test]
fn an_unfinished_spec_is_worth_sending_now_and_then() {
    let at = Duration::from_millis;
    let mut gate = FenceGate::new();
    gate.push("```json\n");
    assert!(!gate.grown(at(500)), "nothing of it yet");
    gate.push("{\"type\":\"flow\",");
    assert!(gate.grown(at(510)));
    assert!(!gate.grown(at(560)), "too soon");
    assert!(gate.grown(at(615)));
    gate.push("\"nodes\":[]}\n```");
    assert!(!gate.grown(at(900)), "whole");
    gate.push("Here it is.");
    assert!(!gate.grown(at(1200)));
}
