//! Unit tests for `turn_setup` (file-size rule; #[path]).
use super::*;
use regent_gatekeeper::Mode;
#[test]
fn only_the_owners_words_are_asked_about() {
    let note = "Explain this\n\n[Regent anywhere: \"this\" is by their pointer (top).]";
    assert_eq!(super::own_words(note), "Explain this");
    assert_eq!(super::own_words("  plain question "), "plain question");
}

fn cfg(section: Mode, turn_setup: Mode, superpowers: Mode) -> GatekeeperConfig {
    let mut c = GatekeeperConfig {
        mode: section,
        ..Default::default()
    };
    c.decisions.turn_setup.mode = turn_setup;
    c.decisions.superpowers.mode = superpowers;
    c
}

#[test]
fn jev_is_asked_when_turn_setup_or_superpowers_is_on_and_never_on_excluded_sessions() {
    let shadow = cfg(Mode::Shadow, Mode::Shadow, Mode::Shadow);
    let acting = cfg(Mode::On, Mode::Shadow, Mode::On);
    assert!(asks(&shadow, false, false, false));
    assert!(asks(&acting, false, false, false));
    assert!(asks(
        &cfg(Mode::On, Mode::On, Mode::Off),
        false,
        false,
        false
    ));
    // Turn setup off, superpowers acting: still asked, only for superpowers.
    assert!(asks(
        &cfg(Mode::On, Mode::Off, Mode::On),
        false,
        false,
        false
    ));
    // Nothing to learn or do: off, or the section ceiling is off.
    assert!(!asks(
        &cfg(Mode::Shadow, Mode::Off, Mode::Shadow),
        false,
        false,
        false
    ));
    assert!(!asks(
        &cfg(Mode::Off, Mode::Shadow, Mode::On),
        false,
        false,
        false
    ));
    // Voice (without `calls`), chat-platform (keyed) and sandboxed sessions.
    assert!(!asks(&acting, true, false, false));
    assert!(!asks(&acting, false, true, false));
    assert!(!asks(&acting, false, false, true));
    let mut calls = acting;
    calls.decisions.turn_setup.calls = true;
    assert!(asks(&calls, true, false, false), "voice calls opted in");
    assert!(!asks(&calls, true, true, false), "keyed stays out");
}

#[test]
fn a_reading_names_the_tools_to_load() {
    let tools = |action: &str| {
        tools_to_load(&actions(&Reading::Act {
            action: action.to_owned(),
            thresholds: serde_json::json!({}),
        }))
    };
    // Group by group: each is loaded or left alone as a whole.
    let both = tools("preload:documents,superpowers,preload:planning");
    assert_eq!(both.len(), 2, "{both:?}");
    assert!(both[0].contains(&"create_document".to_owned()), "{both:?}");
    assert!(both[1].contains(&"reminder".to_owned()), "{both:?}");
    for nothing in ["none", "superpowers", "prefetch:memory", "preload:unknown"] {
        assert!(tools(nothing).is_empty(), "{nothing}");
    }
    assert!(actions(&Reading::Contradiction).is_empty());
}

/// Two turns close together: the first one's look used to take the newest
/// unlabelled row, which was the second one's, and count its tools too.
#[test]
fn a_turn_labels_its_own_row_with_its_own_tools() {
    let store = regent_store::Store::open_in_memory().unwrap();
    let sid = SessionId::generate();
    store
        .create_session(&sid, "deacon", None, None, None)
        .unwrap();
    let row = regent_store::GatekeeperDecisionRow {
        session_id: Some(sid.to_string()),
        kind: "turn_setup".into(),
        answers_json: Some("{}".into()),
        ..Default::default()
    };
    // Both answers land before either turn is looked at.
    let rows = [(); 2].map(|()| store.record_gatekeeper_decision(&row).unwrap());
    let turns = ["memory_search", "terminal"].map(|tool| {
        std::thread::sleep(Duration::from_millis(5));
        let since = regent_store::now_epoch();
        let call = regent_kernel::ToolCall {
            id: tool.into(),
            name: tool.into(),
            arguments: "{}".into(),
        };
        let used = regent_kernel::ChatMessage::assistant(None, vec![call]);
        store.append_message(&sid, &used, None, None).unwrap();
        since..=regent_store::now_epoch()
    });
    write_label(&store, rows[0], &sid, &turns[0]).unwrap();
    let label = |id: i64| {
        let all = store.gatekeeper_decisions(5).unwrap();
        all.into_iter().find(|r| r.id == id).unwrap().label
    };
    let first: Value = serde_json::from_str(&label(rows[0]).unwrap()).unwrap();
    assert_eq!(first["truth"]["lookup"], "memory", "{first}");
    assert_eq!(first["truth"]["software"], false, "{first}");
    assert_eq!(label(rows[1]), None);
    write_label(&store, rows[1], &sid, &turns[1]).unwrap();
    let second: Value = serde_json::from_str(&label(rows[1]).unwrap()).unwrap();
    assert_eq!(second["truth"]["software"], true, "{second}");
    assert_eq!(second["truth"]["lookup"], "none", "{second}");
    // A label that is there already stays.
    assert_eq!(write_label(&store, rows[1], &sid, &turns[0]), None);
}
