//! `.env` primitives: BOM tolerance, the credential merge, the per-turn skip
//! that keeps it off the hot path, and the Windows SID parse. Everything here
//! goes through a pure helper or a tempdir — never the global `REGENT_HOME`,
//! which the other tests in this crate mutate in parallel.

use super::*;

#[test]
fn invalid_names_and_multiline_or_nul_values_never_reach_the_file() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join(".env");
    std::fs::write(&path, "SAFE_API_KEY=old\n").unwrap();
    let before = std::fs::read_to_string(&path).unwrap();

    for (key, value) in [
        ("REGENT_AUTO_APPROVE=1", "x"),
        ("SAFE_API_KEY", "ok\nREGENT_AUTO_APPROVE=1"),
        ("SAFE_API_KEY", "nul\0value"),
    ] {
        assert!(
            validate_env_pair(key, value).is_err(),
            "{key:?}/{value:?} must be refused"
        );
    }
    assert_eq!(std::fs::read_to_string(&path).unwrap(), before);
}

#[test]
fn a_protection_failure_keeps_the_live_file_and_cleans_the_temporary() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join(".env");
    std::fs::write(&path, "SAFE_API_KEY=old\n").unwrap();

    let error = write_lines_with(&path, &["SAFE_API_KEY=new".to_owned()], |_| {
        Err("ACL denied".to_owned())
    })
    .unwrap_err();
    assert!(error.contains("ACL denied"));
    assert_eq!(
        std::fs::read_to_string(&path).unwrap(),
        "SAFE_API_KEY=old\n"
    );
    let leftovers: Vec<_> = std::fs::read_dir(dir.path())
        .unwrap()
        .filter_map(Result::ok)
        .filter(|entry| entry.file_name().to_string_lossy().contains(".tmp."))
        .collect();
    assert!(leftovers.is_empty(), "temporary secret file leaked");
}

#[test]
fn an_existing_file_is_replaced_as_one_complete_payload() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join(".env");
    std::fs::write(&path, "SAFE_API_KEY=old\nOTHER=value\n").unwrap();

    write_lines(&path, &["SAFE_API_KEY=new".to_owned()]).unwrap();
    assert_eq!(
        std::fs::read_to_string(&path).unwrap(),
        "SAFE_API_KEY=new\n"
    );
}

#[test]
fn setting_normalizes_duplicates_and_removal_deletes_every_assignment() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join(".env");
    std::fs::write(
        &path,
        "TAVILY_API_KEY=old-one\nOTHER=value\n TAVILY_API_KEY=old-two\n",
    )
    .unwrap();

    with_env_lock(&path, || {
        upsert_env_var_at(&path, "TAVILY_API_KEY", "canonical")
    })
    .unwrap();
    let after_set = std::fs::read_to_string(&path).unwrap();
    assert_eq!(after_set.matches("TAVILY_API_KEY=").count(), 1);
    assert!(after_set.contains("TAVILY_API_KEY=canonical"));

    with_env_lock(&path, || remove_env_var_at(&path, "TAVILY_API_KEY")).unwrap();
    let after_remove = std::fs::read_to_string(&path).unwrap();
    assert!(!after_remove.contains("TAVILY_API_KEY="));
    assert!(after_remove.contains("OTHER=value"));
}

#[test]
fn concurrent_writers_keep_every_credential() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join(".env");
    let mut writers = Vec::new();
    for slot in 0..5 {
        let path = path.clone();
        writers.push(std::thread::spawn(move || {
            let key = format!("CONCURRENT_{slot}_API_KEY");
            with_env_lock(&path, || upsert_env_var_at(&path, &key, "saved"))
        }));
    }
    for writer in writers {
        writer.join().unwrap().unwrap();
    }

    let saved = std::fs::read_to_string(&path).unwrap();
    for slot in 0..5 {
        assert!(
            saved.contains(&format!("CONCURRENT_{slot}_API_KEY=saved")),
            "writer {slot} was lost:\n{saved}"
        );
    }
    assert!(!path.with_file_name(".env.lock").exists());
}

/// Windows calls a lock that is just being removed "access denied", which ended
/// a save on GitHub's Windows (2026-12-28).
#[test]
fn a_lock_on_its_way_out_is_waited_for() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join(".env");
    let hold = |path: std::path::PathBuf| {
        move || (0..60).try_for_each(|_| with_env_lock(&path, || Ok(())))
    };
    let all: Vec<_> = (0..8)
        .map(|_| std::thread::spawn(hold(path.clone())))
        .collect();
    for one in all {
        assert_eq!(one.join().unwrap(), Ok(()));
    }
}

#[test]
fn masking_a_unicode_key_tail_never_slices_inside_a_character() {
    assert_eq!(mask("secret-密钥-四五六七"), "****四五六七");
    assert_eq!(mask("密钥"), "****");
}

#[cfg(windows)]
#[test]
fn parses_the_process_token_sid_from_whoami_csv() {
    assert_eq!(
        parse_whoami_sid("\"machine\\user\",\"S-1-5-21-1-2-3-1001\""),
        Some("S-1-5-21-1-2-3-1001".into())
    );
}

/// A missing `.env` is empty; an UNREADABLE one is an error, never empty.
///
/// The distinction is the whole safety property of the write path, which is
/// read-modify-publish: `upsert_env_var_at` reads, drops the key's old line,
/// pushes the new one, and atomically replaces the file. When the read
/// swallowed its error and returned an empty `Vec`, that sequence replaced
/// every credential the user had with the single key being saved — silently,
/// atomically, and reporting success. A fresh install must still work, so
/// NotFound alone maps to empty.
#[test]
fn an_unreadable_env_is_an_error_while_a_missing_one_is_empty() {
    let dir = tempfile::tempdir().unwrap();

    let missing = dir.path().join(".env");
    assert_eq!(
        read_lines(&missing).expect("a fresh install has no .env yet"),
        Vec::<String>::new(),
        "a missing file is genuinely empty - the first save must succeed"
    );

    // A directory in the file's place: read_to_string fails with something
    // that is NOT NotFound, which is the class that used to be swallowed.
    let unreadable = dir.path().join("blocked");
    std::fs::create_dir(&unreadable).unwrap();
    let err = read_lines(&unreadable).expect_err("an unreadable .env must not read as empty");
    assert!(err.contains("cannot read"), "unexpected error: {err}");

    // And the write path refuses rather than publishing a one-line file.
    let refused = upsert_env_var_at(&unreadable, "ANTHROPIC_API_KEY", "sk-new")
        .expect_err("a write must not proceed on an unreadable file");
    assert!(
        refused.contains("cannot read"),
        "unexpected error: {refused}"
    );
}

/// The writer must recognise every assignment the loader honours.
///
/// `apply_credential_lines` trims the name after splitting on `=`, so
/// `KEY =value` is live. While `is_key_line` demanded that `=` touch the key,
/// `remove_env_var` skipped that line and the "deleted" credential loaded again
/// on the next boot; `upsert` left it as a second assignment. Both directions
/// are pinned here because the delete case is the one with teeth.
#[test]
fn a_spaced_assignment_is_the_same_key_to_writer_and_loader() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join(".env");
    std::fs::write(&path, "ANTHROPIC_API_KEY =sk-old\nOPENAI_API_KEY=sk-keep\n").unwrap();

    // The loader honours it, which is what makes the writer's blindness unsafe.
    let lines = read_lines(&path).unwrap();
    assert!(
        is_key_line(&lines[0], "ANTHROPIC_API_KEY"),
        "the writer must see the line the loader acts on: {:?}",
        lines[0]
    );

    // Removal really removes it.
    assert!(remove_env_var_at(&path, "ANTHROPIC_API_KEY").unwrap());
    let after = read_lines(&path).unwrap();
    assert!(
        !after.iter().any(|l| l.contains("sk-old")),
        "the deleted credential survived: {after:?}"
    );
    assert!(
        after.iter().any(|l| l.contains("sk-keep")),
        "removal took an unrelated key with it: {after:?}"
    );

    // And a replace leaves exactly one assignment, not two.
    std::fs::write(&path, "ANTHROPIC_API_KEY =sk-old\n").unwrap();
    upsert_env_var_at(&path, "ANTHROPIC_API_KEY", "sk-new").unwrap();
    let replaced = read_lines(&path).unwrap();
    assert_eq!(
        replaced
            .iter()
            .filter(|l| is_key_line(l, "ANTHROPIC_API_KEY"))
            .count(),
        1,
        "duplicate assignment left behind: {replaced:?}"
    );
    assert!(
        !replaced.iter().any(|l| l.contains("sk-old")),
        "{replaced:?}"
    );
}

#[path = "credential_reload.rs"]
mod credential_reload;
