//! `Seatbelt`: the macOS native tier behind [`Wrap`]. Build one per session;
//! each `run` makes its profile and starts `sandbox-exec`.

use super::inside;
use super::leftovers::{self, Running};
use super::profile::{MISSING_HINT, Opens, SANDBOX_EXEC, profile};
use super::repositories::Repositories;
use super::start::{self, SHELL};
use crate::domain::allowlist::Allowlist;
use crate::domain::paths::within;
use crate::domain::policy::Resolved;
use crate::domain::run::{CommandOutput, SandboxError, Wrap};
use crate::domain::tier::NativeStatus;
use crate::infra::{env::posix_env, git_home::git_folders, nested::Nested, posix};
use async_trait::async_trait;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;
use tokio::process::Command;

pub struct Seatbelt {
    policy: Resolved,
    proxy_port: u16,
    env: Vec<(String, String)>,
    commands: AtomicU64,
    running: Running,
}

/// What has to be done when a command ends, also when its future is dropped.
struct After<'a> {
    mark: String,
    git: Option<(Repositories, Nested)>,
    regent_home: &'a Path,
}

impl After<'_> {
    fn finish(&mut self) -> String {
        let Some((repositories, nested)) = self.git.take() else {
            return String::new();
        };
        // Its programs first: one that lived on changed git's folder later
        // (critic, 2027-01-02). Git itself runs last, in what is clean by then.
        inside::end(&self.mark);
        repositories.after(self.regent_home) + &nested.put_back()
    }
}

impl Drop for After<'_> {
    fn drop(&mut self) {
        self.finish();
    }
}

/// Ends the programs and removes the temp folders that a killed Regent left in
/// its sandboxes. Another living Regent's stay. Says how many there were.
pub fn sweep(regent_home: &Path) -> usize {
    leftovers::sweep(regent_home, inside::end)
}

impl Seatbelt {
    /// Ready, or missing with the fix: what `new` checks.
    pub fn status() -> NativeStatus {
        match Path::new(SANDBOX_EXEC).is_file() {
            true => NativeStatus::Ready,
            false => NativeStatus::Missing(MISSING_HINT.into()),
        }
    }

    /// Refuses, with the reason and the fix, when the policy's folders are
    /// unsafe or `sandbox-exec` is missing. Only allowlisted names of `env`
    /// reach a command ([`posix_env`]).
    pub fn new(
        policy: &Resolved,
        proxy: SocketAddr,
        env: impl IntoIterator<Item = (String, String)>,
    ) -> Result<Self, SandboxError> {
        if let Some(why) = policy.refusal() {
            return Err(SandboxError::Refused(why));
        }
        if let NativeStatus::Missing(why) = Self::status() {
            return Err(SandboxError::Unavailable(why));
        }
        let mut env = posix_env(env, proxy, policy.turn_tmp());
        env.extend(start::variables(policy.local_servers()));
        Ok(Self {
            policy: policy.clone(),
            proxy_port: proxy.port(),
            env,
            commands: AtomicU64::new(0),
            running: Running::begin(policy.regent_home(), policy.turn_tmp())?,
        })
    }

    /// The git folders of the writable folders that have theirs elsewhere.
    fn git_elsewhere(&self) -> Vec<PathBuf> {
        let writable = self.policy.writable().iter();
        let all = writable
            .filter(|w| *w != self.policy.turn_tmp())
            .flat_map(|w| git_folders(w));
        let closed = |git: &PathBuf| self.policy.denied_reads().iter().any(|d| within(git, d));
        all.filter(|git| !closed(git)).collect()
    }
}

impl Drop for Seatbelt {
    /// `running` goes after this, and takes the temp folder along.
    fn drop(&mut self) {
        inside::end(&self.running.mark);
    }
}

#[async_trait]
impl Wrap for Seatbelt {
    async fn run(
        &self,
        cmd: &str,
        cwd: &Path,
        timeout: Duration,
    ) -> Result<CommandOutput, SandboxError> {
        let (policy, session) = (&self.policy, &self.running.mark);
        let number = self.commands.fetch_add(1, Ordering::Relaxed);
        let marks = [session.clone(), format!("{session}.{number}")];
        let elsewhere = self.git_elsewhere();
        let nested = Nested::now(&[policy.protected(), &elsewhere].concat());
        let others = nested.units().into_iter().chain(elsewhere.clone());
        let repositories = Repositories::now(policy.protected(), others);
        let own = policy.protected().iter();
        let guarded = own.filter(|p| !repositories.is_missing(p)).cloned();
        let profile = profile(&Opens {
            writable: policy.writable(),
            denied: policy.denied_reads(),
            listable: policy.listable(),
            protected: &guarded.chain(nested.units()).collect::<Vec<_>>(),
            git: &elsewhere,
            temp: policy.turn_tmp(),
            proxy_port: self.proxy_port,
            local_servers: policy.local_servers(),
            websites: *policy.allowlist() != Allowlist::default(),
            marks: &marks,
        });
        // Declared before the command, so it drops after its group is dead.
        let mut after = After {
            mark: marks[1].clone(),
            git: Some((repositories, nested)),
            regent_home: policy.regent_home(),
        };
        let mut shell = Command::new(SHELL);
        (shell.args(start::arguments(&profile, cmd)))
            .current_dir(cwd)
            .env_clear()
            .envs(self.env.iter().cloned())
            .stdin(Stdio::piped());
        let mut out = posix::run(shell, timeout).await?;
        out.stderr.extend(after.finish().bytes());
        Ok(out)
    }
}
