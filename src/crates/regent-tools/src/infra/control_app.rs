//! `control_app` — automate/drive desktop apps via an OS automation script:
//! PowerShell (incl. UI Automation / SendKeys) on Windows, AppleScript on
//! macOS, shell on Linux. This is powerful, so EVERY call is **approval-gated**
//! through the surface's `ApprovalHandler` (CLI prompt / Telegram `/approve`):
//! a denied or unattended call never runs. Distinct from `terminal` by intent
//! (GUI/app automation) and the always-on approval.

use crate::domain::contracts::ToolExecutor;
use crate::domain::entities::ToolContext;
use async_trait::async_trait;
use regent_kernel::helper::helper;
use regent_kernel::{RegentError, ToolDefinition, tool_error_json};
use serde_json::{Value, json};
use std::time::Duration;
use tokio::io::AsyncWriteExt;

const TIMEOUT_SECS: u64 = 120;
const MAX_OUT_CHARS: usize = 16_000;

/// Prepended to every PowerShell script. Without process DPI awareness, a
/// scaled display (125%/150% — most Windows laptops) reports *logical* screen
/// bounds while GDI copies *physical* pixels: a model-written
/// `CopyFromScreen($bounds)` then captures only the top-left ~2/3 of the
/// screen and calls it a screenshot. `computer_use` sets this for its own
/// capture; scripts written here need it just as much. Wrapped in try/catch so
/// a hardened host that refuses `Add-Type` degrades instead of failing the run.
#[cfg(windows)]
const DPI_AWARE: &str = "try { Add-Type -Name Dpi -Namespace RegentCtl -MemberDefinition \
     '[DllImport(\"user32.dll\")] public static extern bool SetProcessDPIAware();' \
     -ErrorAction Stop; [RegentCtl.Dpi]::SetProcessDPIAware() | Out-Null } catch { }\n";

#[must_use]
pub fn definition() -> ToolDefinition {
    ToolDefinition {
        name: "control_app".into(),
        description: "Run an OS automation script on this machine for what computer_use can't do, \
                      such as an app's own scripting: PowerShell on Windows, AppleScript on macOS, \
                      shell on Linux. NOT for windows, tabs, keys, typing, clicks, volume or opening \
                      an app: computer_use does those faster and sees what came of it. Every call \
                      asks the user for approval first, so explain the intent in 'description'."
            .into(),
        parameters: json!({
            "type": "object",
            "properties": {
                "script": {"type": "string", "description": "The automation script to run, with full paths: it doesn't start in the project."},
                "lang": {
                    "type": "string",
                    "enum": ["powershell", "applescript", "shell"],
                    "description": "Script language; defaults to the host OS's native one."
                },
                "description": {
                    "type": "string",
                    "description": "Short human-readable summary of what this will do (shown for approval)."
                }
            },
            "required": ["script"]
        }),
        toolset: "app".into(),
    }
}

pub struct ControlAppTool;

#[async_trait]
impl ToolExecutor for ControlAppTool {
    async fn execute(&self, args: Value, ctx: &ToolContext) -> Result<String, RegentError> {
        let Some(script) = args
            .get("script")
            .and_then(Value::as_str)
            .filter(|s| !s.trim().is_empty())
        else {
            return Ok(tool_error_json("missing required parameter: script"));
        };
        let lang = args
            .get("lang")
            .and_then(Value::as_str)
            .unwrap_or(default_lang());
        let summary = args
            .get("description")
            .and_then(Value::as_str)
            .filter(|d| !d.trim().is_empty())
            .map_or_else(|| first_line(script), str::to_owned);

        // A script would really do it: in practice nothing is touched.
        if super::computer_use::practice() {
            return Ok(tool_error_json(
                "practice mode is on, so nothing was run: say what you would do. Only the owner \
                 can turn practice off (Settings, Safety)",
            ));
        }
        if super::computer_use::human::halted() {
            return Ok(tool_error_json(
                "the emergency stop is on: nothing runs until the user sends a new message",
            ));
        }
        // Privilege gate: powerful, so always ask, and show what will run, not
        // what the model calls it. In Auto mode too once something from outside
        // was read. Non-response resolves to Deny.
        let reason =
            format!("a script on your computer, outside the sandbox. Regent says: {summary}");
        let decision = ctx.ask_final("control_app", script, &reason).await;
        if decision.denied() {
            return Ok(tool_error_json(match decision.feedback() {
                Some(feedback) => format!("control_app denied: {feedback}"),
                None => "control_app denied by approval policy".to_owned(),
            }));
        }
        Ok(run_script(lang, script).await)
    }
}

fn default_lang() -> &'static str {
    if cfg!(windows) {
        "powershell"
    } else if cfg!(target_os = "macos") {
        "applescript"
    } else {
        "shell"
    }
}

fn first_line(s: &str) -> String {
    s.lines().next().unwrap_or("").chars().take(120).collect()
}

/// Run the script under the chosen interpreter with a timeout, capturing
/// stdout/stderr/exit. PowerShell/AppleScript go through a temp script file (no
/// quoting hazards); shell runs inline.
async fn run_script(lang: &str, script: &str) -> String {
    use tokio::process::Command;

    let mut temp: Option<Script> = None;
    let command = match lang {
        "powershell" | "pwsh" => {
            let path = temp_path("ps1");
            #[cfg(windows)]
            let script = &format!("{DPI_AWARE}{script}");
            let file = Script(path.clone());
            if let Err(e) = write_temp(&path, script).await {
                return tool_error_json(e);
            }
            let mut c = Command::from(helper("powershell"));
            c.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-File"])
                .arg(&path);
            temp = Some(file);
            c
        }
        "applescript" | "osascript" => {
            let path = temp_path("scpt");
            let file = Script(path.clone());
            if let Err(e) = write_temp(&path, script).await {
                return tool_error_json(e);
            }
            let mut c = Command::from(helper("osascript"));
            c.arg(&path);
            temp = Some(file);
            c
        }
        _ => {
            let mut c = Command::from(helper("sh"));
            c.arg("-c").arg(script);
            c
        }
    };

    // Ends it, and all it started, on the time limit and on Stop: a script went
    // on typing after Stop before (blind review, 2026-12-27).
    let started = std::time::Instant::now();
    let limit = Duration::from_secs(TIMEOUT_SECS);
    let result = super::backends::run_command(command, None, limit).await;
    drop(temp);

    match result {
        Err(e) => tool_error_json(format!("control_app ({lang}): {e}")),
        Ok(out) => json!({
            "exit_code": out.exit_code,
            "stdout": truncate(&out.stdout),
            "stderr": truncate(&out.stderr),
            "duration_ms": started.elapsed().as_millis() as u64,
            "lang": lang,
        })
        .to_string(),
    }
}

/// The script's file, gone again however the run ends.
struct Script(std::path::PathBuf);
impl Drop for Script {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

fn temp_path(ext: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!(
        "regent-control-{}.{ext}",
        uuid::Uuid::new_v4().simple()
    ))
}

async fn write_temp(path: &std::path::Path, script: &str) -> Result<(), String> {
    let mut f = tokio::fs::File::create(path)
        .await
        .map_err(|e| e.to_string())?;
    f.write_all(script.as_bytes())
        .await
        .map_err(|e| e.to_string())?;
    f.flush().await.map_err(|e| e.to_string())?;
    Ok(())
}

fn truncate(text: &str) -> String {
    if text.chars().count() <= MAX_OUT_CHARS {
        return text.to_owned();
    }
    let head: String = text.chars().take(MAX_OUT_CHARS).collect();
    format!("{head}\n… [truncated at {MAX_OUT_CHARS} chars]")
}

#[cfg(test)]
#[path = "tests/control_app.rs"]
mod tests;
