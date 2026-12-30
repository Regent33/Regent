//! Edit-time diagnostics (gap H5): after a successful `file_edit` /
//! `write_file` / `apply_patch`, run the cheap per-language check and attach
//! what broke to the SAME tool result, so the model reacts now instead of
//! stacking errors until the end-of-run verify. Two invariants:
//! diagnostics NEVER fail an edit (any spawn/timeout/parse problem degrades
//! to "no diagnostics", log-only), and results stay well-formed JSON (the
//! findings ride a `diagnostics` field, never appended text).

use super::project_tool;
use crate::domain::{BuildTool, detect_build_tool};
use async_trait::async_trait;
use regent_kernel::{RegentError, paths::spawn_cwd};
use regent_tools::infra::terminal::program_waits;
use regent_tools::{TerminalBackend, ToolCatalog, ToolContext, ToolExecutor};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

/// Hard ceiling per check — a cold `cargo check` may exceed it; that check is
/// skipped (the end-of-run verify still catches everything).
const CHECK_TIMEOUT: Duration = Duration::from_secs(10);
/// Error lines kept from the checker's output.
const MAX_LINES: usize = 15;

/// Keeps cmd.exe from starting a `node.bat` that sits in the project instead of
/// Node. In `sh` it is a `set` that does nothing.
const NOT_FROM_HERE: &str = "set NoDefaultCurrentDirectoryInExePath=1& ";

/// One per harness run: the workspace root, its build tool, detected once, and
/// the terminal its checks run in.
pub struct Diagnostics {
    workspace: PathBuf,
    tool: Option<BuildTool>,
    terminal: Arc<dyn TerminalBackend>,
}

impl Diagnostics {
    /// Detects the workspace's build tool from its root entries. Unreadable
    /// root → no tool → every check is a silent skip.
    #[must_use]
    pub fn detect(workspace: &Path, terminal: Arc<dyn TerminalBackend>) -> Self {
        let names: Vec<String> = std::fs::read_dir(workspace)
            .map(|entries| {
                entries
                    .filter_map(|e| e.ok()?.file_name().to_str().map(str::to_owned))
                    .collect()
            })
            .unwrap_or_default();
        Self {
            workspace: spawn_cwd(workspace),
            tool: detect_build_tool(&names),
            terminal,
        }
    }

    /// `changed` as a shell argument, from the workspace root (the root has
    /// another name inside a VM). `None` for a file outside it, or a name a
    /// shell could read as more than a name.
    fn argument(&self, changed: &str) -> Option<String> {
        let path = spawn_cwd(Path::new(changed));
        let inside = if path.is_absolute() {
            path.strip_prefix(&self.workspace).ok()?
        } else {
            path.as_path()
        };
        let name = inside.to_str()?.replace('\\', "/");
        let plain = |c: char| c.is_alphanumeric() || " /._-+@,=()[]~".contains(c);
        (name.chars().all(plain) && !name.contains("..")).then(|| format!("\"./{name}\""))
    }

    /// The checker and its arguments for `changed`, or `None` when no cheap
    /// check applies.
    fn command_for(&self, changed: &str) -> Option<(&'static str, String)> {
        let ext = Path::new(changed).extension()?.to_str()?;
        match ext {
            "rs" if self.tool == Some(BuildTool::Cargo) => {
                Some(("cargo", "check -q --message-format=short".to_owned()))
            }
            "ts" | "tsx" if self.workspace.join("tsconfig.json").exists() => {
                Some(("tsc", "--noEmit".to_owned()))
            }
            "js" | "mjs" | "cjs" => Some(("node", format!("--check {}", self.argument(changed)?))),
            // `-I`: a `py_compile.py` in the project isn't what gets run.
            "py" => {
                let file = self.argument(changed)?;
                Some(("python", format!("-I -m py_compile {file}")))
            }
            _ => None,
        }
    }

    /// Runs the per-language check for `changed`. `Some(output)` = it reported
    /// errors; `None` = clean, not applicable, or the check itself failed
    /// (no such program / no sandbox / timeout) — diagnostics must never fail
    /// an edit.
    pub async fn check(&self, changed: &str, ctx: &ToolContext) -> Option<String> {
        let (program, args) = self.command_for(changed)?;
        // Nobody asked for this check, so nobody is asked about it either.
        program_waits(self.terminal.as_ref(), program, ctx)
            .is_none()
            .then_some(())?;
        let checked = project_tool::run(
            self.terminal.as_ref(),
            ctx,
            (&format!("{NOT_FROM_HERE}{program}"), &args),
            &self.workspace,
            CHECK_TIMEOUT,
        )
        .await;
        let output = match checked {
            Ok(output) if output.exit_code == Some(0) => return None,
            Ok(output) => output,
            Err(error) => {
                tracing::debug!(check = program, file = changed, %error, "no diagnostics");
                return None;
            }
        };
        let lines: Vec<&str> = output
            .stderr
            .lines()
            .chain(output.stdout.lines())
            .filter(|l| !l.trim().is_empty())
            .take(MAX_LINES)
            .collect();
        (!lines.is_empty()).then(|| lines.join("\n"))
    }
}

/// How a wrapper finds the changed file in its tool's args.
type PathFrom = fn(&Value) -> Option<String>;

/// Extracts the edited path from `file_edit`/`write_file` args.
fn path_arg(args: &Value) -> Option<String> {
    args.get("path").and_then(Value::as_str).map(str::to_owned)
}

/// Extracts the first touched path from an `apply_patch` V4A patch body.
fn patch_path(args: &Value) -> Option<String> {
    args.get("patch")?.as_str()?.lines().find_map(|line| {
        line.strip_prefix("*** Update File: ")
            .or_else(|| line.strip_prefix("*** Add File: "))
            .map(|p| p.trim().to_owned())
    })
}

/// Decorator: run the inner edit, then attach checker findings (if any) as a
/// `diagnostics` field on the successful JSON-object result.
struct DiagnosticsWrap {
    inner: Arc<dyn ToolExecutor>,
    diagnostics: Arc<Diagnostics>,
    path_from: PathFrom,
}

#[async_trait]
impl ToolExecutor for DiagnosticsWrap {
    async fn execute(&self, args: Value, ctx: &ToolContext) -> Result<String, RegentError> {
        let result = self.inner.execute(args.clone(), ctx).await?;
        let Some(path) = (self.path_from)(&args) else {
            return Ok(result);
        };
        // Only a successful edit earns a check — error results pass through.
        let Ok(mut value) = serde_json::from_str::<Value>(&result) else {
            return Ok(result);
        };
        if !value.is_object() || value.get("error").is_some() {
            return Ok(result);
        }
        if let Some(output) = self.diagnostics.check(&path, ctx).await {
            value["diagnostics"] = json!({ "file": path, "output": output });
            return Ok(value.to_string());
        }
        Ok(result)
    }
}

/// Wraps the editing tools of `catalog` with edit-time diagnostics for
/// `workspace`, run in `terminal`. Applied to code-execute catalogs only (chat
/// sessions are untouched); missing tools are silently skipped.
pub fn wrap_diagnostics(
    catalog: &mut ToolCatalog,
    workspace: &Path,
    terminal: Arc<dyn TerminalBackend>,
) {
    let diagnostics = Arc::new(Diagnostics::detect(workspace, terminal));
    let wraps: [(&str, PathFrom); 3] = [
        ("file_edit", path_arg),
        ("write_file", path_arg),
        ("apply_patch", patch_path),
    ];
    for (name, path_from) in wraps {
        let diagnostics = Arc::clone(&diagnostics);
        catalog.wrap_executor(name, move |inner| {
            Arc::new(DiagnosticsWrap {
                inner,
                diagnostics,
                path_from,
            })
        });
    }
}

#[cfg(test)]
#[path = "diagnostics_tests.rs"]
mod tests;
