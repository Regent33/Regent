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
/// less than that. It doesn't when it reads Regent's `sitecustomize.py`, which
/// `python -I` and `-E` leave out.
const NO_TEMPFILE: &str = "In the Windows sandbox a folder made by Python's tempfile can't be \
    opened. That says nothing about the code. In your own scripts and tests make one with \
    os.mkdir instead, in the project or in %TEMP%.";

/// Only where the sandbox goes without builds (ADR-066): Node makes that pipe
/// one that only the owner may write to. Unexplained, it had a project's test script
/// changed to suit the sandbox (benchmark, 2026-12-29).
const NO_PIPED_CHILD: &str = "In the Windows sandbox a Node program can't start another one and \
    read what it says (EPERM). That says nothing about the code: don't change the project or its \
    test script for it. A plain `npm test` or `node --test` that is stopped is asked about once for each \
    project and then runs outside the sandbox. If this was one, the user hasn't said yes: use `node --test \
    --experimental-test-isolation=none`, or one test file with plain `node`.";

/// The same for cargo and rustc, which share out their work with a named
/// semaphore. Unexplained, a build was tried nine
/// ways in one evening (2026-12-29).
const NO_RUST_BUILD: &str = "Rust can't be built in the Windows sandbox: cargo and rustc can't make \
    their jobserver there. That says nothing about the code, and no flag, folder or toolchain \
    changes it. A plain `cargo test` or `cargo build` (at most with `cd`, `&&` and `| findstr`) is \
    asked about once for each project and then runs outside the sandbox. If this was one, the user \
    hasn't said yes: go on without the build, don't ask again, and in your report name the command \
    to check it with, and Settings, Safety.";

/// Schannel refuses every restricted token, so curl.exe, PowerShell, .NET and
/// cargo can't do TLS in there, whatever the proxy allows.
const NO_TLS: &str = "Windows' own encryption doesn't work in the sandbox: curl.exe, PowerShell, \
    .NET and cargo can't open an https address there. Node (`fetch`, npm), Python (urllib, pip) and git \
    bring their own and can, where the address is allowed.";

/// What git does with another repository, and every hook, goes through the `sh`
/// it brings along. Git's own words about it blame the access rights.
const NO_GIT_SHELL: &str = "Git's own `sh` can't start in the Windows sandbox, and git needs it to \
    clone, fetch, pull or push a repository on this computer, and for hooks. That says nothing \
    about access rights. Copy the folder instead of cloning it, and commit with `--no-verify` if \
    a hook stops you; say in your report that the hook didn't run.";

/// Chromium's own sandbox can't be made inside another one.
const NO_CHROMIUM: &str = "A Chromium browser can't make its own sandbox inside this one and ends \
    without a word. Start it with `--no-sandbox` (Puppeteer: `args: ['--no-sandbox']`), or use the \
    tool `try_page`.";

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
        Some(_) if has("msys-2.0", "") => Some(NO_GIT_SHELL),
        // STATUS_BREAKPOINT, as Puppeteer writes it.
        Some(_) if has("Failed to launch the browser process", "") || has("2147483651", "") => {
            Some(NO_CHROMIUM)
        }
        Some(_) if has("PermissionError", r"\\tmp") => Some(NO_TEMPFILE),
        Some(_) if has("spawn", " EPERM") => Some(NO_PIPED_CHILD),
        Some(_) if has("failed to create jobserver", "") => Some(NO_RUST_BUILD),
        Some(_) if has("SEC_E_NO_CREDENTIALS", "") => Some(NO_TLS),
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
        output.stdout = r"0 [main] sh (3) D:\Git\usr\bin\sh.exe: *** fatal error - \
            NtCreateDirectoryObject(\BaseNamedObjects\msys-2.0S5-0e): 0xC0000022"
            .into();
        assert_eq!(hint(&output), Some(NO_GIT_SHELL));
        output.stdout = "Error: Failed to launch the browser process: Code: 2147483651".into();
        assert_eq!(hint(&output), Some(NO_CHROMIUM));
        output.sandbox = None;
        assert_eq!(hint(&output), None);
        output.exit_code = Some(NEVER_STARTED);
        assert_eq!(hint(&output), Some(NO_UNIX));
    }
}
