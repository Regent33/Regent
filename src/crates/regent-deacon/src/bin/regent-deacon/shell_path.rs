//! Where programs are on a Mac. An app that is started from the Dock gets the
//! system's own four folders and nothing of what the person has set in their
//! shell, so Regent found no Node, no Cargo and nothing of Homebrew
//! (critic, 2027-01-02).

use std::io::Read;
use regent_kernel::helper::helper;
use std::process::Stdio;
use std::time::{Duration, Instant};

/// One of these is in the path of everybody who installed a tool.
const TOOLS: &[&str] = &["/opt/homebrew/bin", "/usr/local/bin"];
const PATIENCE: Duration = Duration::from_secs(5);

/// The shell's own path, if it says more than `now`.
fn better(now: &str, said: &str) -> Option<String> {
    let path = said.lines().last()?.trim();
    let whole = !path.is_empty() && path.split(':').all(|folder| folder.starts_with('/'));
    let has = |path: &str, folder: &str| path.split(':').any(|one| one == folder);
    let more: Vec<&str> = now.split(':').filter(|one| !has(path, one)).collect();
    let all = [&[path][..], &more].concat().join(":");
    (whole && all != now).then_some(all)
}

/// Asks the person's shell for its path, once, before anything else starts.
pub(crate) fn take_over() {
    let now = std::env::var("PATH").unwrap_or_default();
    let known = now.split(':').any(|folder| TOOLS.contains(&folder));
    if !cfg!(target_os = "macos") || known {
        return;
    }
    let shell = std::env::var("SHELL").unwrap_or_else(|_| "/bin/zsh".to_owned());
    let asked = helper(shell)
        .args(["-ilc", "printf '\\n%s\\n' \"$PATH\""])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn();
    let Ok(mut shell) = asked else {
        return;
    };
    // One that waits for somebody is left behind.
    let began = Instant::now();
    while matches!(shell.try_wait(), Ok(None)) {
        if began.elapsed() > PATIENCE {
            let _ = shell.kill();
            return;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    let mut said = String::new();
    let read = shell
        .stdout
        .take()
        .map(|mut out| out.read_to_string(&mut said));
    if read.is_some_and(|read| read.is_ok())
        && let Some(path) = better(&now, &said)
    {
        // SAFETY: the first thing `main` does, before there is another thread.
        unsafe { std::env::set_var("PATH", path) };
    }
}

#[cfg(test)]
mod tests {
    use super::better;

    #[test]
    fn the_shells_path_comes_first_and_nothing_is_lost() {
        let now = "/usr/bin:/bin:/only/here";
        let said = "Welcome back!\n\n/opt/homebrew/bin:/usr/bin:/bin\n";
        let all = better(now, said);
        assert_eq!(
            all.as_deref(),
            Some("/opt/homebrew/bin:/usr/bin:/bin:/only/here")
        );
        assert_eq!(better(now, now), None);
        for odd in ["", "\n\n", "command not found: zsh", "/usr/bin:relative"] {
            assert_eq!(better(now, odd), None, "{odd}");
        }
    }
}
