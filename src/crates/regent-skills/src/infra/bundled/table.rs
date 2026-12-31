//! The compiled-in skill table: `skill!("name")` embeds `skills/name/SKILL.md`,
//! `skill!("name", ["a.md", "scripts/b"])` also embeds those supporting files
//! (paths relative to the skill, exactly as `skill_view` takes them).

use super::BundledSkill;

macro_rules! skill {
    ($name:literal) => {
        skill!($name, [])
    };
    ($name:literal, [$($file:literal),* $(,)?]) => {
        (
            $name,
            include_str!(concat!("../../../skills/", $name, "/SKILL.md")),
            &[$(($file, include_str!(concat!("../../../skills/", $name, "/", $file)))),*],
        )
    };
}

pub const BUNDLED_RAW: &[BundledSkill] = &[
    skill!("ponytail"),
    skill!("code-reviewer"),
    skill!("secure-code-guardian"),
    skill!(
        "documents",
        ["references/design-in-html.md", "references/workbook.md",]
    ),
    skill!("research"),
    // Ported from Hermes Agent (MIT, © 2025 Nous Research) — 2026-07-16.
    skill!("humanizer"),
    skill!(
        "systematic-debugging",
        [
            "condition-based-waiting-example.ts",
            "condition-based-waiting.md",
            "defense-in-depth.md",
            "find-polluter.sh",
            "root-cause-tracing.md",
        ]
    ),
    skill!("test-driven-development", ["writing-good-tests.md",]),
    skill!("spike"),
    skill!("sketch"),
    skill!("github-pr-workflow"),
    skill!("arxiv"),
    skill!("maps"),
    // Adapted from santifer/career-ops (MIT) — 2026-07-16.
    skill!("career-ops"),
    // Vendored third-party skills (obra/superpowers, DietrichGebert/ponytail, security-audit,
    // taste-skill, REA): sources, versions and licences in skills/THIRD_PARTY_NOTICES.md.
    skill!("using-superpowers"),
    skill!("brainstorming", ["builder-check-prompt.md",]),
    skill!("writing-plans"),
    skill!(
        "executing-plans",
        ["scripts/task-done", "scripts/task-start",]
    ),
    skill!(
        "subagent-driven-development",
        [
            "implementer-prompt.md",
            "re-review-prompt.md",
            "scripts/review-package",
            "scripts/sdd-workspace",
            "scripts/task-brief",
            "task-reviewer-prompt.md",
        ]
    ),
    skill!("dispatching-parallel-agents"),
    skill!("requesting-code-review", ["code-reviewer.md",]),
    skill!("receiving-code-review"),
    skill!("verification-before-completion"),
    skill!("finishing-a-development-branch"),
    skill!("using-git-worktrees"),
    skill!(
        "writing-skills",
        [
            "persuasion-principles.md",
            "testing-skills-with-subagents.md",
        ]
    ),
    skill!(
        "security-audit",
        [
            "references/AI-AND-LLM.md",
            "references/ATTACK-CLASSES.md",
            "references/CLIENT-SIDE.md",
            "references/HUNTING.md",
            "references/MEMORY-SAFETY-AND-BINARY.md",
            "references/RECONNAISSANCE.md",
            "references/VALIDATION-AND-REPORTING.md",
            "references/WEB-PROTOCOL-AND-AUTH.md",
            "resources/report-schema.json",
        ]
    ),
    skill!("design-taste-frontend"),
    skill!(
        "reverse-engineer-anything",
        [
            "references/android-applications.md",
            "references/connection-and-recovery.md",
            "references/environments.md",
            "references/evidence-workflows.md",
            "references/javascript-applications.md",
            "references/native-and-artifacts.md",
            "references/runtime-observation.md",
        ]
    ),
    // Regent's own: how to make a Create project (motion, mockup, prototype).
    skill!(
        "create",
        [
            "references/clips-and-sound.md",
            "references/films.md",
            "references/libraries-and-recipes.md",
            "references/prototypes.md",
        ]
    ),
    // Regent's own: 3D models that hold from all sides, and the review that shows it.
    skill!(
        "3d-modeling",
        [
            "references/animation.md",
            "references/blender-python.md",
            "references/forms-and-surfaces.md",
            "references/light-camera-export.md",
        ]
    ),
    // Regent's own (MIT): ffmpeg for editing, sound and exports, tools first.
    skill!(
        "ffmpeg",
        [
            "references/cut-and-join.md",
            "references/export.md",
            "references/picture.md",
            "references/probe-and-check.md",
            "references/sound.md",
        ]
    ),
    // Regent's own: every kind of diagram the App draws. The list is the one
    // the App's readers are tested against, so it is never written twice.
    (
        "diagrams",
        concat!(
            include_str!("../../../skills/diagrams/SKILL.md"),
            include_str!("../../../../../shared/contracts/diagrams.txt")
        ),
        &[],
    ),
];
