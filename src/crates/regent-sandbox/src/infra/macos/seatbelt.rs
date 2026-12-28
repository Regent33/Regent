//! `Seatbelt`: the macOS native tier behind [`Wrap`]. Build one per turn
//! (the profile is made once, in `new`); each `run` starts `sandbox-exec`.

use super::profile::{MISSING_HINT, Profile, SANDBOX_EXEC, profile, sandbox_exec_args};
use crate::domain::policy::Resolved;
use crate::domain::run::{CommandOutput, SandboxError, Wrap};
use crate::domain::tier::NativeStatus;
use crate::infra::{env::posix_env, posix};
use async_trait::async_trait;
use std::net::SocketAddr;
use std::path::Path;
use std::process::Stdio;
use std::time::Duration;
use tokio::process::Command;

pub struct Seatbelt {
    profile: Profile,
    env: Vec<(String, String)>,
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
        Ok(Self {
            profile: profile(
                policy.writable(),
                policy.denied_reads(),
                policy.listable(),
                policy.protected(),
                proxy.port(),
            ),
            env: posix_env(env, proxy, policy.turn_tmp()),
        })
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
        let mut exec = Command::new(SANDBOX_EXEC);
        (exec.args(sandbox_exec_args(&self.profile, cmd)))
            .current_dir(cwd)
            .env_clear()
            .envs(self.env.iter().cloned())
            .stdin(Stdio::null());
        Ok(posix::run(exec, timeout).await?)
    }
}
