//! Unit tests for `turn_setup` (file-size rule; #[path]).
use super::*;
use crate::domain::entities::question::MAX_QUESTIONS;

fn noul(p: f64) -> Answer {
    Answer::Noul { noul: p }
}

fn pick(choice: &str, confidence: f64) -> Answer {
    Answer::Choice {
        choice: choice.to_owned(),
        probabilities: BTreeMap::new(),
        confidence,
    }
}

fn answers(pairs: &[(&str, Answer)]) -> BTreeMap<String, Answer> {
    pairs
        .iter()
        .map(|(k, v)| ((*k).to_owned(), v.clone()))
        .collect()
}

fn action(reading: Reading) -> String {
    match reading {
        Reading::Act { action, .. } => action,
        Reading::Contradiction => "CONTRADICTION".to_owned(),
    }
}

#[test]
fn every_shape_is_valid_and_versioned_apart() {
    let mut versions = std::collections::BTreeSet::new();
    for (tier, screen) in [(false, false), (true, false), (false, true), (true, true)] {
        let set = questions(tier, screen);
        set.validate().unwrap();
        assert!(set.questions.len() <= MAX_QUESTIONS, "billed per question");
        assert_eq!(set.questions.contains_key("tier"), tier);
        let Question::Choice { criteria, .. } = &set.questions["prefetch"] else {
            panic!()
        };
        assert_eq!(criteria.contains_key("screen"), screen);
        assert!(criteria.contains_key("none"), "always an escape option");
        versions.insert(set.version);
    }
    assert_eq!(versions.len(), 4);
}

#[test]
fn only_the_message_and_two_flags_leave_the_machine() {
    let long = "a".repeat(5_000);
    let s = state(&long, true, false).unwrap();
    assert_eq!(
        s.fields(),
        ["user_message", "has_attachment", "editor_open"]
    );
    assert_eq!(
        s.json()["user_message"].as_str().unwrap().chars().count(),
        1_200
    );
    assert!(s.bytes() <= 2_048);
}

#[test]
fn no_tool_is_in_two_groups() {
    let mut seen = std::collections::BTreeSet::new();
    for (_, _, tools) in GROUPS {
        for tool in *tools {
            assert!(seen.insert(*tool), "{tool} is in two groups");
        }
    }
}

#[test]
fn a_document_request_preloads_documents_and_keeps_the_main_model() {
    let a = answers(&[
        ("tier", pick("main", 0.95)),
        ("needs_tools", noul(0.95)),
        ("grp_documents", noul(0.96)),
        ("prefetch", pick("none", 0.9)),
    ]);
    let light = Situation {
        has_attachment: true,
        light: true,
    };
    assert_eq!(action(read(&a, light)), "pre_escalate,preload:documents");
}

#[test]
fn a_quick_chat_takes_the_fast_model_unless_a_file_came_with_it() {
    let a = answers(&[("tier", pick("quick", 0.9)), ("needs_tools", noul(0.05))]);
    assert_eq!(action(read(&a, Situation::default())), "fast_model");
    let with_file = Situation {
        has_attachment: true,
        light: false,
    };
    assert_eq!(action(read(&a, with_file)), "none");
    let unsure = answers(&[("tier", pick("quick", 0.6)), ("needs_tools", noul(0.05))]);
    assert_eq!(action(read(&unsure, Situation::default())), "none");
}

#[test]
fn contradictions_fall_back() {
    let quick_but_tools = answers(&[("tier", pick("quick", 0.9)), ("needs_tools", noul(0.6))]);
    assert_eq!(
        action(read(&quick_but_tools, Situation::default())),
        "CONTRADICTION"
    );
    let quick_but_group = answers(&[("tier", pick("quick", 0.9)), ("grp_media", noul(0.7))]);
    assert_eq!(
        action(read(&quick_but_group, Situation::default())),
        "CONTRADICTION"
    );
    let main_with_lookup = answers(&[
        ("tier", pick("main", 0.85)),
        ("prefetch", pick("memory", 0.8)),
    ]);
    assert_eq!(
        action(read(&main_with_lookup, Situation::default())),
        "CONTRADICTION"
    );
}

#[test]
fn a_confident_lookup_is_a_prefetch_and_a_weak_one_is_not() {
    let sure = answers(&[("prefetch", pick("current_time", 0.8))]);
    assert_eq!(
        action(read(&sure, Situation::default())),
        "prefetch:current_time"
    );
    let weak = answers(&[("prefetch", pick("current_time", 0.55))]);
    assert_eq!(action(read(&weak, Situation::default())), "none");
}

#[test]
fn a_build_request_adds_superpowers_from_seventy_percent() {
    let at = |p: f64| {
        action(read(
            &answers(&[("superpowers", noul(p))]),
            Situation::default(),
        ))
    };
    assert_eq!(at(0.71), "superpowers");
    assert_eq!(at(SUPERPOWERS), "superpowers", "70% itself counts");
    assert_eq!(at(0.69), "none");
    // It rides beside the other actions, not instead of them.
    let both = answers(&[("grp_documents", noul(0.96)), ("superpowers", noul(0.9))]);
    assert_eq!(
        action(read(&both, Situation::default())),
        "preload:documents,superpowers"
    );
}

#[test]
fn the_superpowers_question_is_asked_and_the_set_is_version_three() {
    for (tier, screen) in [(false, false), (true, false), (false, true), (true, true)] {
        let set = questions(tier, screen);
        let Question::Noul { instructions, .. } = &set.questions["superpowers"] else {
            panic!("superpowers is a Noul");
        };
        assert!(instructions.contains("build, change, fix, debug, test, plan, or review"));
        // This text is what the model is asked and what labels are fitted
        // against: no holes in it (version 2 had a run of nine spaces).
        assert!(!instructions.contains("  "), "{instructions:?}");
        assert!(set.version.starts_with("turn_setup@4"), "{}", set.version);
    }
}
