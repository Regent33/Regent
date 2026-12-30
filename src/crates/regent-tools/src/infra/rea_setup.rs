//! `setup_rea` — installs the latest stable REA CLI (`rea-agents` on npm)
//! into `$REGENT_HOME/tools/rea`, after the user approves the exact version.
//! The reverse-engineer-anything skill then runs `rea` through `terminal`.
//!
//! Only this package is installed, never Node or npm: if either is missing
//! the tool says which and stops. The version is resolved from the registry
//! at setup time (`dist-tags.latest`); a pre-release or any answer that is
//! not plain `major.minor.patch` is refused, so what the user approves is
//! always a stable release. Every command goes through [`CommandRunner`], so
//! tests never touch npm.

use crate::application::catalog::ToolCatalog;
use crate::domain::contracts::ToolExecutor;
use crate::domain::entities::ToolContext;
use crate::infra::rea_runner::{CommandRunner, Output, SystemRunner};
use async_trait::async_trait;
use regent_kernel::{RegentError, ToolDefinition, tool_error_json};
use serde_json::{Value, json};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

const REA_PACKAGE: &str = "rea-agents";
const LOOKUP_TIMEOUT: Duration = Duration::from_secs(60);
const VERSION_TIMEOUT: Duration = Duration::from_secs(30);
const INSTALL_TIMEOUT: Duration = Duration::from_secs(300);
/// The shim npm writes into `node_modules/.bin`.
const CLI_FILE: &str = if cfg!(windows) { "rea.cmd" } else { "rea" };

type Version = (u64, u64, u64);

/// `major.minor.patch` and nothing else: no pre-release, no build metadata,
/// no `v`, no leading zeros. What npm prints for `dist-tags.latest`.
fn stable_version(text: &str) -> Option<Version> {
    let parts: Vec<&str> = text.trim().split('.').collect();
    let plain = |p: &&str| {
        !p.is_empty()
            && p.bytes().all(|b| b.is_ascii_digit())
            && (p.len() == 1 || !p.starts_with('0'))
    };
    if parts.len() != 3 || !parts.iter().all(plain) {
        return None;
    }
    let n = |i: usize| parts[i].parse().ok();
    Some((n(0)?, n(1)?, n(2)?))
}

/// The first stable version in a CLI's `--version` text ("rea 7.1.2 (node 22)").
fn version_in(text: &str) -> Option<Version> {
    text.split_whitespace()
        .map(|t| t.trim_start_matches('v'))
        .find_map(stable_version)
}

fn show((a, b, c): Version) -> String {
    format!("{a}.{b}.{c}")
}

/// The last few hundred characters of a command's complaint.
fn tail(text: &str) -> String {
    let text = text.trim();
    let skip = text.chars().count().saturating_sub(400);
    text.chars().skip(skip).collect()
}

pub fn register_rea_setup_tool(catalog: &mut ToolCatalog) -> Result<(), RegentError> {
    catalog.register(
        definition(),
        Arc::new(ReaSetupTool::new(Arc::new(SystemRunner))),
    )
}

#[must_use]
pub fn definition() -> ToolDefinition {
    ToolDefinition {
        name: "setup_rea".into(),
        description: "Install or update the REA reverse-engineering CLI (`rea`) into Regent's own \
                      tools folder, so the reverse-engineer-anything skill can run it with the \
                      terminal tool. Needs Node.js and npm already installed (it will not install \
                      them). It looks up the latest stable rea-agents release, tells the user the \
                      exact version, and installs only after they approve. Returns {ok, cli_path, \
                      version}: call rea through cli_path. Takes no arguments."
            .into(),
        parameters: json!({"type": "object", "properties": {}}),
        toolset: "dev".into(),
    }
}

pub struct ReaSetupTool {
    runner: Arc<dyn CommandRunner>,
}

impl ReaSetupTool {
    #[must_use]
    pub fn new(runner: Arc<dyn CommandRunner>) -> Self {
        Self { runner }
    }

    async fn output(
        &self,
        program: &str,
        args: &[&str],
        limit: Duration,
    ) -> Result<Output, String> {
        let args: Vec<String> = args.iter().map(|a| (*a).to_owned()).collect();
        self.runner.run(program, &args, limit).await
    }

    /// The version a `rea` CLI reports, if it starts and says one.
    async fn installed(&self, cli: &str) -> Option<Version> {
        let out = self
            .output(cli, &["--version"], VERSION_TIMEOUT)
            .await
            .ok()?;
        out.success
            .then(|| version_in(&format!("{} {}", out.stdout, out.stderr)))?
    }

    async fn setup(&self, ctx: &ToolContext) -> Result<Value, String> {
        if ctx.is_untrusted() {
            return Err(
                "setup_rea installs software, so it only runs in a session the user \
                        started; ask them to run it themselves."
                    .into(),
            );
        }
        let missing: Vec<&str> = ["node", "npm"]
            .into_iter()
            .filter(|p| !self.runner.on_path(p))
            .collect();
        if !missing.is_empty() {
            return Err(format!(
                "{} not found on PATH. REA needs Node.js and npm; tell the user to install \
                 them, Regent does not.",
                missing.join(" and ")
            ));
        }
        let home = ctx.regent_home().ok_or("no Regent home folder is known")?;
        let prefix: PathBuf = home.join("tools").join("rea");
        let cli = prefix.join("node_modules").join(".bin").join(CLI_FILE);
        let cli_path = cli.to_string_lossy().into_owned();

        let lookup = self
            .output(
                "npm",
                &["view", REA_PACKAGE, "dist-tags.latest"],
                LOOKUP_TIMEOUT,
            )
            .await?;
        if !lookup.success {
            return Err(format!(
                "could not look up {REA_PACKAGE}: {}",
                tail(&lookup.stderr)
            ));
        }
        let latest = lookup.stdout.trim().to_owned();
        let Some(wanted) = stable_version(&latest) else {
            return Err(format!(
                "the registry's latest {REA_PACKAGE} is '{latest}', which is not a stable \
                 release; nothing was installed."
            ));
        };

        let have = if cli.is_file() {
            self.installed(&cli_path).await
        } else {
            None
        };
        if have.is_some_and(|v| v >= wanted) {
            let version = show(have.unwrap_or(wanted));
            return Ok(json!({"ok": true, "cli_path": cli_path, "version": version,
                             "already_installed": true}));
        }

        let action = match have {
            Some(old) => format!(
                "upgrade {REA_PACKAGE} {} to {latest} in $REGENT_HOME/tools/rea",
                show(old)
            ),
            None => format!("install {REA_PACKAGE} {latest} into $REGENT_HOME/tools/rea"),
        };
        let decision = ctx
            .approval
            .request("setup_rea", &action, "developer tool")
            .await;
        if decision.denied() {
            return Err(match decision.feedback() {
                Some(why) => format!("setup_rea was denied: {why}"),
                None => "setup_rea was denied by the user; nothing was installed.".into(),
            });
        }

        let prefix_arg = prefix.to_string_lossy().into_owned();
        let package = format!("{REA_PACKAGE}@{latest}");
        let args = [
            "install",
            "--prefix",
            &prefix_arg,
            &package,
            "--no-fund",
            "--no-audit",
        ];
        let install = self.output("npm", &args, INSTALL_TIMEOUT).await?;
        if !install.success {
            return Err(format!("npm install failed: {}", tail(&install.stderr)));
        }
        let Some(version) = self.installed(&cli_path).await else {
            return Err(format!(
                "installed {package}, but {cli_path} --version did not answer"
            ));
        };
        Ok(json!({"ok": true, "cli_path": cli_path, "version": show(version)}))
    }
}

#[async_trait]
impl ToolExecutor for ReaSetupTool {
    async fn execute(&self, _args: Value, ctx: &ToolContext) -> Result<String, RegentError> {
        Ok(match self.setup(ctx).await {
            Ok(done) => done.to_string(),
            Err(message) => tool_error_json(message),
        })
    }
}

#[cfg(test)]
#[path = "tests/rea_rig.rs"]
mod rig;
#[cfg(test)]
#[path = "tests/rea_setup.rs"]
mod tests;
