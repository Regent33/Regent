//! Unit tests for `mod` (extracted for the file-size rule; same
//! module tree via #[path] — `use super::*` still sees the parent).

use super::*;

fn owned(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| (*s).to_owned()).collect()
}

#[test]
fn detect_table() {
    assert_eq!(
        detect_build_tool(&owned(&["Cargo.toml"])),
        Some(BuildTool::Cargo)
    );
    assert_eq!(
        detect_build_tool(&owned(&["package.json"])),
        Some(BuildTool::Npm)
    );
    assert_eq!(
        detect_build_tool(&owned(&["pyproject.toml"])),
        Some(BuildTool::Pytest)
    );
    assert_eq!(
        detect_build_tool(&owned(&["setup.py"])),
        Some(BuildTool::Pytest)
    );
    assert_eq!(
        detect_build_tool(&owned(&["pytest.ini"])),
        Some(BuildTool::Pytest)
    );
    assert_eq!(
        detect_build_tool(&owned(&["tox.ini"])),
        Some(BuildTool::Pytest)
    );
    assert_eq!(
        detect_build_tool(&owned(&["Makefile"])),
        Some(BuildTool::Make)
    );
    assert_eq!(detect_build_tool(&owned(&["README.md", "src"])), None);
    assert_eq!(detect_build_tool(&[]), None);
}

#[test]
fn detect_precedence_and_basename() {
    // Cargo wins over a co-present package.json (a Rust repo with tooling).
    assert_eq!(
        detect_build_tool(&owned(&["package.json", "Cargo.toml", "Makefile"])),
        Some(BuildTool::Cargo)
    );
    // Pytest beats a wrapping Makefile.
    assert_eq!(
        detect_build_tool(&owned(&["Makefile", "pyproject.toml"])),
        Some(BuildTool::Pytest)
    );
    // Matches on the file name even when given full paths.
    assert_eq!(
        detect_build_tool(&owned(&["repo/sub/Cargo.toml"])),
        Some(BuildTool::Cargo)
    );
    // A look-alike name does not match (basename equality, not suffix).
    assert_eq!(detect_build_tool(&owned(&["NotCargo.toml"])), None);
}

/// The line a folder with these files is checked with.
fn line(files: &[&str], manifest: &'static str) -> Option<String> {
    let lane = lane_for(&owned(files), &|_| manifest.to_owned());
    lane.map(|lane| format!("{} {}", lane.program, lane.args).trim().to_owned())
}

#[test]
fn every_kind_of_project_is_checked_its_own_way() {
    let tests = r#"{"scripts":{"test":"x"}}"#;
    for (files, command) in [
        (&["Cargo.toml"][..], "cargo test"),
        (&["package.json"], "npm test"),
        (&["package.json", "pnpm-lock.yaml"], "pnpm run test"),
        (&["package.json", "yarn.lock"], "yarn run test"),
        (&["package.json", "bun.lock"], "bun run test"),
        (&["deno.json"], "deno test"),
        (&["go.mod", "go.sum"], "go test ./..."),
        (&["pyproject.toml"], "pytest"),
        (&["pyproject.toml", "uv.lock"], "uv run pytest"),
        (&["Shop.sln", "README.md"], "dotnet test"),
        (&["pom.xml"], "mvn -q test"),
        (&["build.gradle.kts"], "gradle test"),
        (&["mix.exs"], "mix test"),
        (&["pubspec.yaml"], "dart test"),
        (&["composer.json"], "composer test"),
        (&["Gemfile", ".rspec", "Rakefile"], "bundle exec rspec"),
        (&["Makefile"], "make test"),
    ] {
        assert_eq!(line(files, tests).as_deref(), Some(command), "{files:?}");
    }
    let gradle = line(&["build.gradle", "gradlew"], "").unwrap();
    assert!(
        gradle.contains("gradlew") && gradle.ends_with(" test"),
        "{gradle}"
    );
    let flutter = "dependencies:\n  flutter:\n    sdk: flutter\n";
    assert_eq!(line(&["pubspec.yaml"], flutter).unwrap(), "flutter test");
}

/// A `package.json` that only holds a formatter stood in front of the tests.
#[test]
fn what_has_nothing_to_check_makes_room_for_what_has() {
    let no_scripts = r#"{"devDependencies":{"prettier":"3"}}"#;
    assert_eq!(
        line(&["package.json", "go.mod"], no_scripts).unwrap(),
        "go test ./..."
    );
    assert_eq!(
        line(&["package.json", "pyproject.toml"], no_scripts).unwrap(),
        "pytest"
    );
    assert_eq!(line(&["package.json"], no_scripts), None);
    assert_eq!(line(&["composer.json"], no_scripts), None);
}

#[test]
fn plan_subset_keeps_only_present_read_only_tools() {
    let full = owned(&[
        "read_file",
        "write_file",
        "file_edit",
        "search_files",
        "glob",
        "ls",
        "terminal",
    ]);
    let mut plan = plan_toolset(Phase::Plan, &full);
    plan.sort();
    assert_eq!(plan, owned(&["glob", "ls", "read_file", "search_files"]));
    // Execute keeps the full set, order preserved.
    assert_eq!(plan_toolset(Phase::Execute, &full), full);
}

#[test]
fn plan_subset_does_not_conjure_absent_tools() {
    // Only `ls` of the read-only set is present → only `ls` survives.
    let plan = plan_toolset(Phase::Plan, &owned(&["ls", "terminal", "write_file"]));
    assert_eq!(plan, owned(&["ls"]));
}

#[test]
fn verify_pass_uses_stdout_tail() {
    let out = parse_verify(
        Some(0),
        "compiling\ntest result: ok. 5 passed; 0 failed\n",
        "",
    );
    assert!(out.passed);
    assert_eq!(out.summary, "test result: ok. 5 passed; 0 failed");
}

#[test]
fn verify_fail_uses_stderr_tail() {
    let out = parse_verify(
        Some(101),
        "running 3 tests\n",
        "error[E0433]: failed to resolve\n",
    );
    assert!(!out.passed);
    assert_eq!(out.summary, "error[E0433]: failed to resolve");
}

/// Cargo names the failing test on stdout and ends stderr with "to rerun pass
/// --lib": that line alone is what a repair was given to work from.
#[test]
fn a_failure_keeps_the_end_of_both_outputs_for_the_repair() {
    let noise = "ok\n".repeat(5_000);
    let stdout = format!("{noise}test sums ... FAILED\nassertion failed: 4 == 5\n");
    let stderr = "error: test failed, to rerun pass `--lib`\n";
    let out = parse_verify(Some(101), &stdout, stderr);
    assert_eq!(out.summary, "error: test failed, to rerun pass `--lib`");
    assert!(out.output.contains("4 == 5") && out.output.contains("to rerun"));
    assert!(out.output.len() < 9_000, "{}", out.output.len());
    // Cut between letters, never inside one.
    let wide = "\u{e9}".repeat(9_000);
    assert!(parse_verify(Some(1), &wide, "").output.ends_with('\u{e9}'));
}

#[test]
fn verify_fail_falls_back_to_stdout_then_exit_code() {
    // Failure with no stderr → stdout tail.
    let out = parse_verify(Some(1), "FAILED tests/test_x.py::test_y\n", "");
    assert!(!out.passed);
    assert_eq!(out.summary, "FAILED tests/test_x.py::test_y");
    // Failure with no output at all → exit-code summary.
    let out = parse_verify(Some(2), "  \n", "\n");
    assert!(!out.passed);
    assert_eq!(out.summary, "verification failed (exit 2)");
    // Signal-killed (None) is a failure, never a pass.
    let out = parse_verify(None, "", "");
    assert!(!out.passed);
    assert_eq!(out.summary, "verification failed (terminated by signal)");
}
