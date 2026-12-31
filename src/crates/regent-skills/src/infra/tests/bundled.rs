use super::*;

const NOTICES: &str = include_str!("../../../skills/THIRD_PARTY_NOTICES.md");

const EXPECTED: [&str; 33] = [
    "ponytail",
    "code-reviewer",
    "secure-code-guardian",
    "documents",
    "research",
    "humanizer",
    "systematic-debugging",
    "test-driven-development",
    "spike",
    "sketch",
    "github-pr-workflow",
    "arxiv",
    "maps",
    "career-ops",
    "using-superpowers",
    "brainstorming",
    "writing-plans",
    "executing-plans",
    "subagent-driven-development",
    "dispatching-parallel-agents",
    "requesting-code-review",
    "receiving-code-review",
    "verification-before-completion",
    "finishing-a-development-branch",
    "using-git-worktrees",
    "writing-skills",
    "security-audit",
    "design-taste-frontend",
    "reverse-engineer-anything",
    "create",
    "3d-modeling",
    "ffmpeg",
    "diagrams",
];

/// Bundled skills that are third-party work and need a notice. The rest are
/// Regent's own or carry their own header in `bundled.rs`.
const VENDORED: [&str; 19] = [
    "using-superpowers",
    "brainstorming",
    "writing-plans",
    "executing-plans",
    "subagent-driven-development",
    "dispatching-parallel-agents",
    "requesting-code-review",
    "receiving-code-review",
    "verification-before-completion",
    "finishing-a-development-branch",
    "using-git-worktrees",
    "writing-skills",
    "systematic-debugging",
    "test-driven-development",
    "ponytail",
    "code-reviewer",
    "security-audit",
    "design-taste-frontend",
    "reverse-engineer-anything",
];

#[test]
fn all_bundled_skills_parse_with_bundled_provenance() {
    let records = bundled();
    let names: Vec<&str> = records.iter().map(|r| r.meta.name.as_str()).collect();
    assert_eq!(names, EXPECTED);
    for record in &records {
        assert_eq!(record.meta.created_by, "bundled", "{}", record.meta.name);
        assert!(record.meta.pinned, "{} must be pinned", record.meta.name);
        assert!(!record.body.is_empty());
        let desc = &record.meta.description;
        assert!(
            desc.chars().count() <= 60 && desc.ends_with('.'),
            "{}: description breaks the hardline standard",
            record.meta.name
        );
    }
}

#[test]
fn lookup_matches_the_relative_path_exactly() {
    const T: &[BundledSkill] = &[("s", "x", &[("references/a.md", "alpha")])];
    assert_eq!(lookup(T, "s", "references/a.md"), Some("alpha"));
    for miss in ["./references/a.md", "a.md", "../s/references/a.md", ""] {
        assert_eq!(lookup(T, "s", miss), None, "{miss}");
    }
    assert_eq!(lookup(T, "other", "references/a.md"), None);
}

#[test]
fn every_bundled_file_resolves() {
    let mut checked = 0;
    for record in bundled() {
        for file in &record.files {
            let text = bundled_file(&record.meta.name, file);
            assert!(
                text.is_some_and(|t| !t.is_empty()),
                "{}/{file} does not resolve",
                record.meta.name
            );
            checked += 1;
        }
    }
    assert!(
        checked > 30,
        "the vendored skills ship their files: {checked}"
    );
}

/// A notice section is `### <name>`; it must carry a source URL and a licence.
#[test]
fn notices_cover_every_vendored_skill() {
    let section = |name: &str| {
        let head = format!("### {name}\n");
        let start = NOTICES.find(&head)?;
        let rest = &NOTICES[start + head.len()..];
        Some(&rest[..rest.find("\n### ").unwrap_or(rest.len())])
    };
    for name in VENDORED {
        let body = section(name).unwrap_or_else(|| panic!("no notice section for {name}"));
        assert!(body.contains("https://"), "{name}: no source URL");
        assert!(body.contains("MIT"), "{name}: licence not named");
    }
    assert!(
        NOTICES.contains("Permission is hereby granted"),
        "full MIT text"
    );
    assert!(
        !NOTICES.contains("apple-design"),
        "apple-design is not bundled"
    );
}

/// The file says it lists the skills that are other people's work, so the
/// ports that shipped earlier are in it too, with the licence text they need.
#[test]
fn notices_credit_the_earlier_ports_and_carry_their_licences() {
    for name in [
        "humanizer",
        "spike",
        "sketch",
        "github-pr-workflow",
        "arxiv",
        "maps",
        "career-ops",
        "secure-code-guardian",
    ] {
        assert!(NOTICES.contains(name), "{name} is not in the notices");
    }
    assert!(NOTICES.contains("MIT License, NousResearch/hermes-agent"));
    assert!(NOTICES.contains("Copyright (c) 2025 Nous Research"));
    assert!(NOTICES.contains("MIT License, santifer/career-ops"));
    assert!(NOTICES.contains("Copyright (c) 2026 Santiago"));
}
