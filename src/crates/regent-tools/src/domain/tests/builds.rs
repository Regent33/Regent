use super::super::contracts::CommandOutput;
use super::{builds, stopped};

#[test]
fn a_projects_own_builds_and_tests_are_known_and_nothing_else_is() {
    let dir = tempfile::tempdir().unwrap();
    let project = dir.path().join("shop");
    std::fs::create_dir_all(project.join("app")).unwrap();
    std::fs::create_dir_all(dir.path().join("other")).unwrap();
    let is = |command: &str| builds(command, &project, &project);
    for command in [
        "cargo test",
        "cargo +nightly --locked test -p shop -- --nocapture",
        "cargo.exe build --release",
        "cd app && cargo test 2>&1 | findstr error",
        "cd /d app && npm test",
        "npm run build",
        "npm run test:unit -- --watch=false",
        "pnpm test && pnpm run lint",
        "yarn build",
        "bun test src/a.test.ts",
        "bun run typecheck",
        "npx vitest run",
        "npx -y playwright test",
        "node --test",
        "node --test-reporter=dot --test tests/",
        "tsc --noEmit",
        "git status && cargo check",
        "cargo test 2>&1 | tail -20",
        "cargo fmt --all && cargo test",
    ] {
        assert!(is(command), "not known: {command}");
    }
    for command in [
        "",
        "dir",
        "cargo fmt --check || cargo test",
        "cargo publish",
        "cargo fmt",
        "cargo install shop",
        "cargo test; del a.txt",
        "cargo test & del a.txt",
        "cargo test && del a.txt",
        "cargo test > out.txt",
        "cargo test | send.exe",
        "cargo test $(type notes.txt)",
        "cargo test %USERPROFILE%",
        "cargo test\ndel a.txt",
        "npm run deploy",
        "npm run build-and-deploy",
        "npm install",
        "npx send-it",
        "npx -y send-it vitest",
        "node send.js",
        "powershell -c \"cargo test\"",
        r"cd ..\other && cargo test",
        r"cd \\server\share && cargo test",
        "cd nowhere && cargo test",
        "echo cargo test",
    ] {
        assert!(!is(command), "known: {command}");
    }
    assert!(!builds("cargo test", dir.path(), &project), "above it");
    assert!(builds("cargo test", &project.join("app"), &project));
}

/// `cargo test 2>&1` has it all in one, and a test's own words come there anyway.
#[test]
fn what_the_sandbox_stopped_is_seen_in_either_output() {
    for (said, known) in [
        ("error: failed to create jobserver", true),
        ("SEC_E_NO_CREDENTIALS (0x8009030E)", true),
        ("Error: spawn EPERM", true),
        ("assertion failed", false),
    ] {
        for (stdout, stderr) in [(said, ""), ("", said)] {
            let mut out = CommandOutput {
                exit_code: Some(101),
                stdout: stdout.into(),
                stderr: stderr.into(),
                sandbox: Some("in the sandbox".into()),
            };
            assert_eq!(stopped(&out).is_some(), known, "{said}");
            out.sandbox = None;
            assert_eq!(stopped(&out), None, "no sandbox stopped it");
        }
    }
}
