//! `Seatbelt`: the macOS native tier behind [`Wrap`]. Build one per turn;
//! each `run` makes its profile and starts `sandbox-exec`.

use super::profile::{MISSING_HINT, SANDBOX_EXEC, profile, sandbox_exec_args};
use crate::domain::policy::Resolved;
use crate::domain::run::{CommandOutput, SandboxError, Wrap};
use crate::domain::tier::NativeStatus;
use crate::infra::{env::posix_env, nested::Nested, posix};
use async_trait::async_trait;
use std::net::SocketAddr;
use std::path::Path;
use std::process::Stdio;
use std::time::Duration;
use tokio::process::Command;

pub struct Seatbelt {
    policy: Resolved,
    proxy_port: u16,
    env: Vec<(String, String)>,
}

/// Looks at git's index when the command ends, also when its future is dropped.
struct PutBack(Option<Nested>);

impl PutBack {
    fn finish(&mut self) -> String {
        self.0.take().map(|n| n.put_back()).unwrap_or_default()
    }
}

impl Drop for PutBack {
    fn drop(&mut self) {
        self.finish();
    }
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
            policy: policy.clone(),
            proxy_port: proxy.port(),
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
        let nested = Nested::now(self.policy.protected());
        let profile = profile(
            self.policy.writable(),
            self.policy.denied_reads(),
            self.policy.listable(),
            &[self.policy.protected(), &nested.units()[..]].concat(),
            self.proxy_port,
        );
        // Declared before the command, so it drops after its tree is dead.
        let mut after = PutBack(Some(nested));
        let mut exec = Command::new(SANDBOX_EXEC);
        (exec.args(sandbox_exec_args(&profile, cmd)))
            .current_dir(cwd)
            .env_clear()
            .envs(self.env.iter().cloned())
            .stdin(Stdio::null());
        let mut out = posix::run(exec, timeout).await?;
        out.stderr.extend(after.finish().bytes());
        Ok(out)
    }
}
