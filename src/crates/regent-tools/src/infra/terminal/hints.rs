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

pub(super) fn hint(output: &CommandOutput) -> Option<&'static str> {
    if !cfg!(windows) || output.exit_code == Some(0) {
        return None;
    }
    if output.exit_code == Some(NEVER_STARTED) {
        return Some(NO_UNIX);
    }
    let said = [&output.stdout, &output.stderr];
    let denied = |text: &&String| {
        (text.lines()).any(|line| line.contains("PermissionError") && line.contains(r"\\tmp"))
    };
    (output.sandbox.is_some() && said.iter().any(denied)).then_some(NO_TEMPFILE)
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
        output.sandbox = None;
        assert_eq!(hint(&output), None);
        output.exit_code = Some(NEVER_STARTED);
        assert_eq!(hint(&output), Some(NO_UNIX));
    }
}
