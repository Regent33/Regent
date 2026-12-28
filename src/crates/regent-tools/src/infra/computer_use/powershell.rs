//! Native-Windows [`ComputerBackend`]. The mouse, the keyboard, windows and
//! tabs go straight to Windows from this process (`input`, `native`, `windows`,
//! `tabs`). Only its own screenshot, taken where the native capture can't be,
//! is PowerShell. Errors on non-Windows.

use super::{ActOutput, Action, ComputerBackend};
use super::{hand, human, input, levels, native, open, ps_quote, set, tabs, windows};
use crate::infra::screen::popups::{HIDDEN, HIDE, SHOW, WAIT_MS};
use async_trait::async_trait;
use regent_kernel::RegentError;
use std::sync::Mutex;

/// Without it a scaled display (125%/150%, most Windows laptops) captures
/// logical-size screenshots while clicks land in physical pixels, so the model
/// aims at what it saw and misses.
const DPI_AWARE: &str = "Add-Type @\"\nusing System.Runtime.InteropServices;\nnamespace Regent { public class Native { [DllImport(\"user32.dll\")] public static extern bool SetProcessDPIAware(); } }\n\"@\n[Regent.Native]::SetProcessDPIAware() | Out-Null";

/// Remembers the window the last `focus_window` put in front, and when: every
/// later mouse or key action of that request insists that window is still the
/// foreground one. The next request means what the user looks at then.
#[derive(Default)]
pub struct PowerShellBackend {
    pinned: Mutex<Option<(i64, u64)>>,
}

impl PowerShellBackend {
    fn pinned(&self) -> Option<i64> {
        let pinned = *self.pinned.lock().unwrap_or_else(|e| e.into_inner());
        pinned
            .filter(|(_, at)| !human::asked_since(*at))
            .map(|(window, _)| window)
    }
    fn set_pinned(&self, hwnd: Option<i64>) {
        let pin = hwnd.map(|window| (window, human::now_ms()));
        *self.pinned.lock().unwrap_or_else(|e| e.into_inner()) = pin;
    }
}

#[async_trait]
impl ComputerBackend for PowerShellBackend {
    async fn act(&self, action: &Action) -> Result<ActOutput, RegentError> {
        if !cfg!(windows) {
            return Err(tool_err(
                "PowerShell backend is Windows-only; configure a CUA backend elsewhere".into(),
            ));
        }
        // "The user outranks the agent" is enforced around every backend, in
        // `act_unless_human`, not here.
        self.run(action).await
    }
}

impl PowerShellBackend {
    async fn run(&self, action: &Action) -> Result<ActOutput, RegentError> {
        if let Some(message) = super::kept::refusal(action) {
            return Err(tool_err(message));
        }
        match action {
            Action::Screenshot => {
                let path = std::env::temp_dir()
                    .join(format!("regent-shot-{}.png", uuid::Uuid::new_v4().simple()));
                let p = ps_quote(&path.display().to_string());
                // Regent's pop-ups are hidden from this copy only, as in
                // `screen::popups`; no App, and it captures as it always did.
                let script = format!(
                    "{DPI_AWARE}; Add-Type -AssemblyName System.Windows.Forms,System.Drawing; \
                     $bounds=[System.Windows.Forms.Screen]::PrimaryScreen.Bounds; \
                     $bmp=New-Object System.Drawing.Bitmap($bounds.Width,$bounds.Height); \
                     $g=[System.Drawing.Graphics]::FromImage($bmp); \
                     $popups=$null; try {{ $hs=[System.Threading.Semaphore]::OpenExisting('{HIDE}'); \
                     $sh=[System.Threading.Semaphore]::OpenExisting('{SHOW}'); \
                     $rd=[System.Threading.EventWaitHandle]::OpenExisting('{HIDDEN}'); \
                     [void]$hs.Release(); $popups=$sh; [void]$rd.WaitOne({WAIT_MS}) }} catch {{}}; \
                     $g.CopyFromScreen($bounds.Location,[System.Drawing.Point]::Empty,$bounds.Size); \
                     if ($popups) {{ [void]$popups.Release() }}; \
                     $bmp.Save({p},[System.Drawing.Imaging.ImageFormat]::Png); \
                     Write-Output (\"{{0}}x{{1}}\" -f $bounds.Width,$bounds.Height)"
                );
                let dims = run_ps(&script).await?;
                Ok(ActOutput {
                    // ponytail: primary screen only — clicks CAN land on other
                    // monitors (virtual-desktop coords), so say what was seen.
                    note: format!("captured {} (primary screen only)", dims.trim()),
                    image_path: Some(path.display().to_string()),
                })
            }
            Action::ListWindows => said(windows::list()),
            Action::Open { name } => {
                let (window, note) = open::open(name).await.map_err(tool_err)?;
                self.set_pinned(window);
                Ok(ActOutput {
                    note,
                    image_path: None,
                })
            }
            Action::FocusWindow { window_id } => {
                let title = native::focus(*window_id).await.map_err(tool_err)?;
                self.set_pinned(Some(*window_id));
                Ok(ActOutput {
                    note: format!("focused: {title}"),
                    image_path: None,
                })
            }
            Action::CloseWindow { window_id } => {
                let closed = said(windows::close(*window_id).await)?;
                if self.pinned() == Some(*window_id) {
                    self.set_pinned(None);
                }
                Ok(closed)
            }
            Action::Resize { window_id, large } => said(windows::resize(*window_id, *large).await),
            Action::Place { window_id, to } => said(windows::place(*window_id, *to).await),
            Action::Level { dial, change } => said(levels::turn(*dial, *change).await),
            Action::ListTabs { window_id } => said(tabs::list(*window_id).await),
            Action::SelectTab { window_id, target } => {
                let selected = said(tabs::select(*window_id, target).await)?;
                self.set_pinned(Some(*window_id));
                Ok(selected)
            }
            Action::CloseTab { window_id, target } => said(tabs::close(*window_id, target).await),
            Action::Show { x, y } => match hand::points_at(*x, *y) {
                true => said(Ok("showed it with Regent's cursor".into())),
                false => said(Err(
                    "Regent's cursor can't be shown: the App isn't running".into()
                )),
            },
            Action::Set {
                target, at, value, ..
            } => said(set::run(action, target, *at, value, self.pinned()).await),
            Action::Click { .. }
            | Action::Scroll { .. }
            | Action::Drag { .. }
            | Action::Trace { .. }
            | Action::Type { .. }
            | Action::Key { .. } => said(input::run(action, self.pinned()).await),
        }
    }
}

/// What was done, or why it wasn't, as the tool's answer.
fn said(note: Result<String, String>) -> Result<ActOutput, RegentError> {
    note.map_err(tool_err).map(|note| ActOutput {
        note,
        image_path: None,
    })
}

fn tool_err(message: String) -> RegentError {
    RegentError::Tool {
        tool: "computer_use".into(),
        message,
    }
}

pub(crate) async fn run_ps(script: &str) -> Result<String, RegentError> {
    use std::io::Write;
    use tokio::process::Command;

    struct Cleanup(std::path::PathBuf);
    impl Drop for Cleanup {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(&self.0);
        }
    }
    // Keep creation, writes and ownership together. Dropping a pending
    // tokio::fs::File::create could otherwise clean up before it created
    // the script, leaving typed text behind after cancellation.
    let text = script.to_owned();
    let cleanup = tokio::task::spawn_blocking(move || -> std::io::Result<_> {
        let path =
            std::env::temp_dir().join(format!("regent-cu-{}.ps1", uuid::Uuid::new_v4().simple()));
        let file = std::fs::File::create_new(&path)?;
        let cleanup = Cleanup(path);
        let mut file = file;
        // Windows PowerShell 5.1 reads a BOM-less .ps1 as ANSI.
        file.write_all(b"\xEF\xBB\xBF")?;
        file.write_all(text.as_bytes())?;
        Ok(cleanup)
    })
    .await
    .map_err(|e| tool_err(e.to_string()))?
    .map_err(|e| tool_err(e.to_string()))?;
    let mut cmd = Command::new("powershell");
    cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-File"])
        .arg(&cleanup.0);
    // A stopped turn drops this future; the child MUST die with it. Without
    // this, a cancelled `type` kept sending a 3.6k-char document into every
    // window the user switched to — including Regent's own chat box, which
    // submitted the fragments as new user messages.
    cmd.kill_on_drop(true);
    // No console window: under a hidden deacon each action would otherwise pop
    // one that also STEALS FOCUS from the target right before SendKeys fires,
    // breaking the very keystroke being sent.
    crate::infra::child::prep_tokio(&mut cmd);
    match cmd.output().await {
        Ok(out) if out.status.success() => Ok(String::from_utf8_lossy(&out.stdout).into_owned()),
        Ok(out) => Err(tool_err(format!(
            "powershell exited {}: {}",
            out.status.code().unwrap_or(-1),
            String::from_utf8_lossy(&out.stderr)
        ))),
        Err(e) => Err(tool_err(format!("powershell failed to run: {e}"))),
    }
}
