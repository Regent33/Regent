//! Unit tests for `commands`.
use super::rewrite_command;

/// A trusted surface (Desktop, CLI): every command expands.
fn rewrite(text: &str) -> Option<String> {
    rewrite_command(text, true)
}

#[test]
fn create_rewrites_with_the_brief_verbatim() {
    let brief = "a 6 s logo sting, café ☕ — \"dark\" & fast";
    let prompt = rewrite(&format!("  /create  {brief} ")).unwrap();
    assert!(prompt.contains(brief), "{prompt}");
    assert!(prompt.contains(r#"load_tools(["create_project","export_project"])"#));
    assert!(prompt.contains("`create` skill"), "{prompt}");
    assert!(prompt.contains("preview"), "{prompt}");
    // No kind named: the model picks one.
    assert!(prompt.contains("Pick the kind"), "{prompt}");
}

#[test]
fn create_from_file_names_the_kind() {
    let prompt = rewrite("/create from ./pitch/index.html as prototype").unwrap();
    assert!(prompt.contains("./pitch/index.html"), "{prompt}");
    assert!(prompt.contains("prototype"), "{prompt}");
    assert!(prompt.contains("read_file"), "{prompt}");
    assert!(prompt.contains("convert"), "{prompt}");
    assert!(!prompt.contains("Pick the kind"), "{prompt}");
    // A path with spaces is quoted.
    let quoted = rewrite(r#"/create from "C:\my files\a.html" as motion"#).unwrap();
    assert!(quoted.contains(r"C:\my files\a.html"), "{quoted}");
    assert!(quoted.contains("motion"), "{quoted}");
}

#[test]
fn an_unknown_kind_is_refused() {
    let line = rewrite("/create from a.html as poster").unwrap();
    assert!(line.contains("poster"), "{line}");
    assert!(line.contains("motion, mockup or prototype"), "{line}");
    assert!(!line.contains("load_tools"), "no work is started: {line}");
}

#[test]
fn a_brief_that_starts_with_from_is_still_a_brief() {
    let brief = "from scratch as a poster";
    let prompt = rewrite(&format!("/create {brief}")).unwrap();
    assert!(
        prompt.contains(brief) && prompt.contains("load_tools"),
        "{prompt}"
    );
}

#[test]
fn an_empty_create_says_how_to_use_it() {
    let line = rewrite("/create").unwrap();
    assert!(line.contains("/create <brief>"), "{line}");
    assert!(!line.contains("load_tools"), "{line}");
}

#[test]
fn learn_and_init_still_rewrite() {
    let prompt = rewrite("/init").unwrap();
    assert!(prompt.starts_with(
        "Write this project's AGENTS.md: the notes a coding agent reads before working here."
    ));
    assert!(prompt.ends_with("4. Reply with the path and one line on what each section covers."));
    let focused = rewrite("  /init  mostly the API crate").unwrap();
    assert!(
        focused.ends_with("The user adds: mostly the API crate"),
        "{focused}"
    );
    let learn = rewrite("/learn ci flakes").unwrap();
    assert!(learn.starts_with(
        "Learn a durable skill from the following, as the user described it: ci flakes.\n\n1. GATHER"
    ));
    assert!(
        learn.ends_with("If there is genuinely nothing durable to learn, say so and save nothing.")
    );
    assert!(rewrite("/learn").unwrap().contains("THIS conversation"));
}

#[test]
fn plain_text_is_not_a_command() {
    for plain in [
        "/initialize the db",
        "/learning",
        "/creates a thing",
        "/created",
        "init",
        "hello /init",
        "make a /create",
    ] {
        assert_eq!(rewrite(plain), None, "{plain}");
    }
}

#[test]
fn an_untrusted_surface_gets_create_but_not_learn_or_init() {
    // Chat platforms and webhooks: AGENTS.md and skills are durable
    // instructions for the owner's own sessions, so these pass through.
    for owner_only in ["/init", "  /init add a rule", "/learn", "/learn ci flakes"] {
        assert_eq!(rewrite_command(owner_only, false), None, "{owner_only}");
    }
    let create = rewrite_command("/create a launch teaser", false).unwrap();
    assert!(create.contains("a launch teaser"), "{create}");
    assert!(create.contains("create_project"), "{create}");
    assert_eq!(rewrite("/create a launch teaser"), Some(create));
    assert_eq!(rewrite_command("hello", false), None);
}

#[test]
fn plan_and_review_change_nothing_and_work_everywhere() {
    let plan = rewrite("/plan move the login page").unwrap();
    assert!(plan.contains("change nothing yet"), "{plan}");
    assert!(plan.contains("The task: move the login page\n"), "{plan}");
    let review = rewrite("/review src/api").unwrap();
    assert!(review.contains("Change nothing."), "{review}");
    assert!(review.contains("What to review: src/api\n"), "{review}");
    // With nothing after it, each says what it takes.
    assert!(
        rewrite("/plan")
            .unwrap()
            .contains("what we have been talking about")
    );
    assert!(rewrite("/review").unwrap().contains("git diff HEAD"));
    assert_eq!(rewrite_command("/plan x", false), rewrite("/plan x"));
    assert_eq!(rewrite_command("/review", false), rewrite("/review"));
    for plain in ["/planning", "/reviews", "plan it"] {
        assert_eq!(rewrite(plain), None, "{plain}");
    }
}

#[test]
fn a_goal_is_what_follows_the_command() {
    use crate::goal_in;
    assert_eq!(goal_in("  /goal the tests pass "), Some("the tests pass"));
    assert_eq!(goal_in("/goal"), Some(""));
    assert_eq!(goal_in("/goals"), None);
    assert_eq!(goal_in("my /goal"), None);
    // Only `prompt.submit` runs goals; elsewhere it stays plain words.
    assert_eq!(rewrite("/goal the tests pass"), None);
}
