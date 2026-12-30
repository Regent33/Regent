//! Unit tests for `admin_policy`.

use super::{Caller, classified, refusal};

const TRUSTED: Caller = Caller::Agent { untrusted: false };
const UNTRUSTED: Caller = Caller::Agent { untrusted: true };

/// The router's method names, read from its source: `"name" => self.…` arms.
fn routed() -> Vec<&'static str> {
    let router = include_str!("../../application/dispatcher/mod.rs");
    let board = include_str!("../../application/dispatcher/board_routes.rs");
    let providers = include_str!("../../application/dispatcher/providers_ops/routes.rs");
    let sandbox = include_str!("../../application/dispatcher/sandbox_ops/routes.rs");
    let all = router.lines().chain(board.lines());
    let all = all.chain(providers.lines()).chain(sandbox.lines());
    all.filter_map(|l| {
        let l = l.trim_start();
        let rest = l.strip_prefix('"')?;
        let (name, tail) = rest.split_once('"')?;
        tail.trim_start().starts_with("=>").then_some(name)
    })
    .collect()
}

/// ADR-045's rule applied to agent access: the table and the router are one
/// list. A new method fails here until someone decides who may call it.
#[test]
fn every_routed_method_is_classified_and_nothing_else_is() {
    let routed = routed();
    assert!(
        routed.len() > 90,
        "router parse found too few methods: {}",
        routed.len()
    );
    let table: Vec<_> = classified().collect();
    for m in &routed {
        assert!(
            table.contains(m),
            "'{m}' is routed but not classified in admin_policy"
        );
    }
    for m in &table {
        assert!(routed.contains(m), "'{m}' is classified but not routed");
    }
}

#[test]
fn the_owner_is_never_refused() {
    for m in classified().chain(["some.future_method"]) {
        assert_eq!(refusal(Caller::Owner, m), None, "{m}");
    }
}

#[test]
fn unclassified_methods_are_refused_to_the_agent() {
    let err = refusal(TRUSTED, "some.future_method").unwrap();
    assert!(err.contains("isn't a Regent method"), "{err}");
}

/// A model guessed `agents.create` and was told "owner-only… tell the user
/// the command", so it went to the terminal (refused too) and gave up. The
/// method doesn't exist: say so and name the real ones it may run.
#[test]
fn a_guessed_method_name_points_at_the_real_one() {
    let err = refusal(TRUSTED, "agents.create").unwrap();
    assert!(!err.contains("owner-only"), "{err}");
    assert!(err.contains("isn't a Regent method"), "{err}");
    assert!(err.contains("To make one, use 'agents.set'"), "{err}");
    assert!(err.contains("agents.list"), "{err}");
    let err = refusal(TRUSTED, "cron.create").unwrap();
    assert!(err.contains("To make one, use 'cron.add'"), "{err}");
    let err = refusal(TRUSTED, "skills.add").unwrap();
    assert!(err.contains("To make one, use 'skills.create'"), "{err}");
    // Only what this caller may run is offered.
    let err = refusal(UNTRUSTED, "agents.create").unwrap();
    assert!(!err.contains("agents.set"), "{err}");
    // An owner-only method in the family is never offered to the agent.
    let err = refusal(TRUSTED, "session.remove").unwrap();
    assert!(!err.contains("session.delete"), "{err}");
}

#[test]
fn owner_only_methods_are_refused_even_to_a_trusted_agent() {
    for m in [
        "prompt.submit",
        "approval.respond",
        "question.respond",
        "memory.approve",
        "env.set",
        "workspace.set",
        "workspace.write",
        "pty.open",
        "git.push",
        // Critic round 3 #12: injected text must not erase the owner's data.
        "session.delete",
        "memory.forget",
        "artifacts.delete",
        "profile.delete",
        // What Regent read must not become something an agent believes.
        "agents.keep_note",
        "agents.forget_note",
        // A result is judged by a person, and a card may hold their words.
        "kanban.accept",
        "kanban.remove",
    ] {
        let err = refusal(TRUSTED, m).unwrap_or_else(|| panic!("{m} allowed"));
        assert!(err.contains("owner-only"), "{m}: {err}");
    }
}

#[test]
fn a_trusted_agent_keeps_its_admin_commands() {
    for m in [
        "model.set",
        "config.set",
        "cron.add",
        "skills.create",
        "voice.set",
        "status.get",
    ] {
        assert_eq!(refusal(TRUSTED, m), None, "{m}");
    }
}

#[test]
fn an_untrusted_agent_may_only_read_status() {
    for m in [
        "config.set",
        "config.get",
        "cron.add",
        "agents.set",
        "session.history",
        "env.list",
    ] {
        let err = refusal(UNTRUSTED, m).unwrap_or_else(|| panic!("{m} allowed"));
        assert!(err.contains("outside users"), "{m}: {err}");
    }
    for m in ["model.get", "tools.list", "commands.list", "health"] {
        assert_eq!(refusal(UNTRUSTED, m), None, "{m}");
    }
}

/// The App's bridge (`commands.rs::valid_method`) only forwards
/// `namespace.method` in lowercase and underscores, one dot. A name it can't
/// carry is a feature the App can never reach.
#[test]
fn every_namespaced_method_has_exactly_one_dot() {
    let segment_ok =
        |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_lowercase() || b == b'_');
    for m in classified().filter(|m| m.contains('.')) {
        let (ns, name) = m.split_once('.').unwrap();
        assert!(
            segment_ok(ns) && segment_ok(name),
            "'{m}' can't cross the App bridge"
        );
    }
}
