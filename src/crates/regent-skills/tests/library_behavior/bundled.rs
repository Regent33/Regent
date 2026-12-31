//! Bundled skills: provenance, disk overrides, and the MRU-capped index.

use crate::library;
use regent_skills::infra::bundled::{BundledSkill, bundled_file};
use regent_skills::{SKILLS_INDEX_MAX, SkillError};

#[test]
fn bundled_skills_list_view_and_yield_to_disk_overrides() {
    let dir = tempfile::tempdir().unwrap();
    let lib = library(dir.path());

    // Present out of the box, with bundled provenance.
    let names: Vec<String> = lib.list().unwrap().into_iter().map(|s| s.name).collect();
    for name in ["ponytail", "code-reviewer", "secure-code-guardian"] {
        assert!(
            names.contains(&name.to_owned()),
            "{name} missing: {names:?}"
        );
    }
    let record = lib.view("ponytail").unwrap();
    assert_eq!(record.meta.created_by, "bundled");
    assert!(record.body.contains("ladder"), "the YAGNI ladder ships");

    // A disk skill with the same name overrides the bundled one entirely.
    lib.create("ponytail", "My own ponytail variant.", "my body", "user")
        .unwrap();
    let record = lib.view("ponytail").unwrap();
    assert_eq!(record.body, "my body");
    let summaries = lib.list().unwrap();
    let mine: Vec<_> = summaries.iter().filter(|s| s.name == "ponytail").collect();
    assert_eq!(mine.len(), 1, "no duplicate listing");
    assert_eq!(mine[0].description, "My own ponytail variant.");

    // Switched off, the person's own copy goes to the archive and the one that
    // came with Regent does not step back in its place.
    lib.archive("ponytail").unwrap();
    assert!(!lib.list().unwrap().iter().any(|s| s.name == "ponytail"));
    lib.unarchive("ponytail").unwrap();
    assert_eq!(lib.view("ponytail").unwrap().body, "my body");
}

// SPL P4 (§3.4): past `SKILLS_INDEX_MAX` skills the index renders only the most-recently-used
// lines plus a "…and K more" pointer; at or under the threshold it's complete.
#[test]
fn index_caps_at_the_most_recently_used_past_the_threshold() {
    let dir = tempfile::tempdir().unwrap();
    let lib = library(dir.path());
    let bundled = lib.list().unwrap().len();
    for i in 0..30 {
        lib.create(
            &format!("skill-{i:02}"),
            "Some fine description here.",
            "b",
            "agent",
        )
        .unwrap();
    }
    // A view stamps last_activity_at — this one must survive the cap even
    // though creation order would place it last alphabetically.
    lib.view("skill-29").unwrap();

    let index = lib.render_index().unwrap();
    let lines = index.matches("\n- ").count();
    assert_eq!(lines, SKILLS_INDEX_MAX + 1, "and the pointer: {index}");
    assert!(index.contains("- skill-29:"), "recently-used survives");
    let more = 30 + bundled - SKILLS_INDEX_MAX;
    assert!(index.contains(&format!("…and {more} more — skills_list shows all.")));

    // A first skill of one's own still fits beside the bundled ones.
    assert_eq!(bundled + 1, SKILLS_INDEX_MAX);
    let small = tempfile::tempdir().unwrap();
    let lib2 = library(small.path());
    for i in 0..1 {
        lib2.create(
            &format!("s-{i}"),
            "Some fine description here.",
            "b",
            "agent",
        )
        .unwrap();
    }
    let idx = lib2.render_index().unwrap();
    assert!(!idx.contains("more — skills_list"));
    assert_eq!(idx.matches("\n- ").count(), SKILLS_INDEX_MAX);
}

// Bundled skills carry supporting files: `view` lists them, `view_file`
// serves them from the binary, and a disk skill of the same name wins whole.
const FIXTURE_SKILL: &str = "---\nname: fixture\ndescription: A fixture skill.\n---\nbody";
const FIXTURE: &[BundledSkill] = &[(
    "fixture",
    FIXTURE_SKILL,
    &[("references/a.md", "alpha"), ("b.md", "beta")],
)];

#[test]
fn bundled_skill_files_are_listed_and_readable() {
    let dir = tempfile::tempdir().unwrap();
    let lib = library(dir.path()).with_bundled(FIXTURE);

    assert_eq!(
        lib.view("fixture").unwrap().files,
        ["references/a.md", "b.md"]
    );
    assert_eq!(
        lib.view_file("fixture", "references/a.md").unwrap(),
        "alpha"
    );
    assert_eq!(bundled_file("ponytail", "nope.md"), None);
}

#[test]
fn bundled_file_paths_never_escape_the_skill() {
    let dir = tempfile::tempdir().unwrap();
    let lib = library(dir.path()).with_bundled(FIXTURE);
    for bad in [
        "../ponytail/SKILL.md",
        "/etc/passwd",
        "references\\a.md",
        "references/../b.md",
        "./b.md",
        "SKILL.md",
    ] {
        assert!(lib.view_file("fixture", bad).is_err(), "{bad} must fail");
    }
}

#[test]
fn a_disk_skill_hides_the_bundled_skills_files() {
    let dir = tempfile::tempdir().unwrap();
    let lib = library(dir.path()).with_bundled(FIXTURE);
    lib.create("fixture", "My own fixture.", "mine", "user")
        .unwrap();

    assert!(matches!(
        lib.view_file("fixture", "references/a.md"),
        Err(SkillError::NotFound(_))
    ));
}

// Every bundled skill is visible from day one: a fresh library (no usage)
// lists all of them, using-superpowers included.
#[test]
fn a_fresh_library_shows_every_bundled_skill() {
    let dir = tempfile::tempdir().unwrap();
    let lib = library(dir.path());
    let bundled = regent_skills::infra::bundled::bundled();
    let visible = lib.index_visible_names().unwrap();
    assert!(visible.contains("using-superpowers"));
    for record in &bundled {
        assert!(visible.contains(&record.meta.name), "{}", record.meta.name);
    }
    assert!(bundled.len() <= regent_skills::SKILLS_INDEX_MAX);
}

/// "Make me a promo video" can mean two things. The index line is all a model
/// sees before it opens the skill, so it says to ask; the skill says how.
#[test]
fn the_create_line_says_to_ask_which_kind_of_video() {
    let dir = tempfile::tempdir().unwrap();
    let index = library(dir.path()).render_index().unwrap();
    let line = index.lines().find(|l| l.starts_with("- create:")).unwrap();
    assert!(line.contains("AI footage? Ask which."), "{line}");
}

/// Regent opens every skill that fits at once. Three of five failed, over the
/// file that counts how often each is used (2026-12-28).
#[test]
fn skills_opened_side_by_side_all_open_and_all_count() {
    let dir = tempfile::tempdir().unwrap();
    let lib = library(dir.path());
    std::thread::scope(|scope| {
        for _ in 0..8 {
            scope.spawn(|| {
                for _ in 0..10 {
                    lib.view("ponytail").unwrap();
                }
            });
        }
    });
    let counted = std::fs::read_to_string(dir.path().join(".usage.json")).unwrap();
    assert!(counted.contains("80"), "{counted}");
}
