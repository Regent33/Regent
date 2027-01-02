//! Starts Regent's own Blender for one script.

use regent_kernel::helper::helper;
use std::path::Path;
use std::process::Stdio;
use std::time::Duration;
use tokio::sync::Mutex;

/// One at a time: several took the graphics driver down with them.
pub(super) static ONE: Mutex<()> = Mutex::const_new(());

/// Runs `script` on `blend`. What it found stands in `work`, also when Blender
/// crashed on the way; this is how it ended. Stop ends Blender with it.
pub(super) async fn run(
    blender: &Path,
    blend: &Path,
    work: &Path,
    (script, job): (&str, &str),
    limit: Duration,
) -> String {
    let mut command = tokio::process::Command::from(helper(blender));
    // Its own settings and add-ons stay out: they could open a second connector.
    command
        .args(["-b", "--factory-startup", "--disable-autoexec"])
        .arg(blend)
        .arg("--python")
        .arg(work.join(script))
        .arg("--")
        .arg(work.join(job))
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    match tokio::time::timeout(limit, command.output()).await {
        Err(_) => format!(
            "it took longer than {} minutes and was stopped",
            limit.as_secs() / 60
        ),
        Ok(Err(error)) => format!("it didn't start: {error}"),
        Ok(Ok(output)) => {
            let said = String::from_utf8_lossy(&output.stderr).into_owned()
                + &String::from_utf8_lossy(&output.stdout);
            let wrong = said.lines().rfind(|line| line.contains("Error"));
            let wrong = wrong.unwrap_or("it closed without a word");
            wrong.chars().take(300).collect()
        }
    }
}
