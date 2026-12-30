//! What a failed command can't say itself: that the sandbox is why, and what
//! works instead. Without it one run tried five ways around a folder that
//! Python had locked (benchmark, 2026-12-28).

use crate::domain::contracts::CommandOutput;

/// STATUS_DLL_INIT_FAILED.
const NEVER_STARTED: i32 = 0xC000_0142_u32 as i32;

const NO_UNIX: &str = "This program can't start in the Windows sandbox. Git's Unix \
    tools (pwd, ls, cat, grep, sh) can't: use cmd's own (cd, dir, type, \
    findstr), PowerShell or Python.";

/// Python gives such a folder to its owner alone, and a sandboxed program is
/// less than that.
const NO_TEMPFILE: &str = "In the Windows sandbox a folder made by Python's tempfile can't be \
    opened. That says nothing about the code. In your own scripts and tests make one with \
    os.mkdir instead, in the project or in %TEMP%.";

/// Node makes that pipe one that only the owner may write to, and a sandboxed
/// program is less than that. Unexplained, it had a project's test script
/// changed to suit the sandbox (benchmark, 2026-12-29).
const NO_PIPED_CHILD: &str = "In the Windows sandbox a Node program can't start another one and \
    read what it says (EPERM). That says nothing about the code: don't change the project or its \
    test script for it. A plain `npm test` or `node --test` is asked about once for each project and \
    then runs outside the sandbox. If this was one, the user hasn't said yes: use `node --test \
    --experimental-test-isolation=none`, or one test file with plain `node`.";

/// cargo and rustc share out their work with a named semaphore, and Windows
/// lets no sandboxed program make one. Unexplained, a build was tried nine
/// ways in one evening (2026-12-29).
const NO_RUST_BUILD: &str = "Rust can't be built in the Windows sandbox: cargo and rustc can't make \
    their jobserver there. That says nothing about the code, and no flag, folder or toolchain \
    changes it. A plain `cargo test` or `cargo build` (at most with `cd`, `&&` and `| findstr`) is \
    asked about once for each project and then runs outside the sandbox. If this was one, the user \
    hasn't said yes: go on without the build, don't ask again, and in your report name the command \
    to check it with, and Settings, Safety.";

pub(super) fn hint(output: &CommandOutput) -> Option<&'static str> {
    if !cfg!(windows) || output.exit_code == Some(0) {
        return None;
    }
    if output.exit_code == Some(NEVER_STARTED) {
        return Some(NO_UNIX);
    }
    let said = [&output.stdout, &output.stderr];
    let has = |a: &str, b: &str| {
        (said.iter()).any(|text| {
            text.lines()
                .any(|line| line.contains(a) && line.contains(b))
        })
    };
    match output.sandbox {
        Some(_) if has("PermissionError", r"\\tmp") => Some(NO_TEMPFILE),
        Some(_) if has("spawn", " EPERM") => Some(NO_PIPED_CHILD),
        Some(_) if has("failed to create jobserver", "") => Some(NO_RUST_BUILD),
        _ => None,
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    #[test]
    fn a_folder_python_locked_is_explained_only_in_the_sandbox() {
        let denied = r"PermissionError: [Errno 13] Permission denied: 'C:\\T\\tmp1o5\\a'";
        let mut output = CommandOutput {
            exit_code: Some(1),
            stdout: String::new(),
            stderr: format!("Traceback\n{denied}"),
            sandbox: Some("in the sandbox".into()),
        };
        assert_eq!(hint(&output), Some(NO_TEMPFILE));
        output.stdout = "  error: 'spawn EPERM'".into();
        output.stderr = String::new();
        assert_eq!(hint(&output), Some(NO_PIPED_CHILD));
        output.stdout =
            r#"failed to create jobserver: Os { code: 5, kind: PermissionDenied }"#.into();
        assert_eq!(hint(&output), Some(NO_RUST_BUILD));
        output.sandbox = None;
        assert_eq!(hint(&output), None);
        output.exit_code = Some(NEVER_STARTED);
        assert_eq!(hint(&output), Some(NO_UNIX));
    }
}
