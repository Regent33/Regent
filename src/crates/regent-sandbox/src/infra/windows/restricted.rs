//! `Restricted`: the Windows default tier behind [`Wrap`]. Build one per turn
//! (the token and the folder grants are made once, in `new`); each `run`
//! adds only a Job Object and a process.

use super::acl::{self, Grants};
use super::apart::Of;
use super::desktop::Desktop;
use super::job::Job;
use super::programs::{A_SERVER, Programs, Work};
use super::spec::{
    BUILDS, JobLimits, LOCAL, PYTHON, PYTHON_FIRST, ROAMING, command_line, env_block, fresh_seed,
    sandbox_env, synthetic_sid, tool_cache,
};
use super::sys::{Handle, Sid, system_dir};
use super::token;
use super::{apart, guard, jobserver, journal, protect, screens, spawn};
use crate::domain::paths;
use crate::domain::policy::Resolved;
use crate::domain::run::{CommandOutput, SandboxError, Wrap};
use async_trait::async_trait;
use std::io;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

pub struct Restricted {
    token: Handle,
    env: Vec<u16>,
    cmd_exe: PathBuf,
    limits: JobLimits,
    /// The workspace, and the paths in the writable roots each command must
    /// leave as it found them ([`protect`]).
    workspace: PathBuf,
    protected: Vec<PathBuf>,
    regent_home: PathBuf,
    /// Looked at before every command: one made since the build (sandbox
    /// critic r2 CR4), or saved again under its name, has no label yet.
    denied: Vec<PathBuf>,
    listable: Vec<PathBuf>,
    /// What its commands draw and capture: never the owner's screen.
    desktop: Desktop,
    /// The owner's SID and this sandbox's own, for its jobserver.
    names: (String, String),
    /// Those in the folders it may write to, which keep their rights.
    programs: Vec<Arc<Programs>>,
    /// Revoked on drop, after the token is gone.
    _grants: Grants,
}

impl Restricted {
    /// Labels the policy's denied paths (once, for good), holds its writable
    /// folders and the workspace's tool cache for the workspace's own SID
    /// (granting them only if no sandbox in any process holds them yet) and
    /// the turn temp for its own, and builds the token. Only allowlisted
    /// names of `env` reach a command (`spec::sandbox_env`); the proxy,
    /// `TEMP`, the home and the tool caches are set over them.
    ///
    /// Blocking: a first grant walks the whole workspace. Build and drop it
    /// on a blocking thread (`spawn_blocking`).
    pub fn new(
        policy: &Resolved,
        proxy: SocketAddr,
        env: impl IntoIterator<Item = (String, String)>,
    ) -> Result<Self, SandboxError> {
        if let Some(why) = policy.refusal() {
            return Err(SandboxError::Refused(why));
        }
        guard::guard_own_process().map_err(unavailable("guard Regent's own process"))?;
        guard::guard_the_others();
        let workspace = policy.writable().first().cloned().unwrap_or_default();
        let home = policy.regent_home();
        let seed =
            journal::workspace_seed(home, &workspace).map_err(unavailable("pick its SID"))?;
        let sid_text = synthetic_sid(seed);
        let sid = Sid::parse(&sid_text).map_err(unavailable("make its SID"))?;
        let own_text = synthetic_sid(fresh_seed());
        let own = Sid::parse(&own_text).map_err(unavailable("make its SID"))?;
        let mut more = apart::carried(&sid_text, &own_text);
        match screens::close() {
            Ok(()) => more.push(BUILDS.to_owned()),
            Err(error) => tracing::warn!(%error, "sandbox: no builds, a screen stays open"),
        }
        let token = token::restricted(&sid, &own, &more).map_err(unavailable("make its token"))?;
        // The turn temp is this sandbox's alone (sandbox critic r2 M7); the
        // tool cache is shared by the workspace's sandboxes (r2 I5), and the
        // way into it lists, like the way into a session's folder.
        let tmp = policy.turn_tmp();
        let cache = tool_cache(home, seed);
        let python = cache.join(PYTHON);
        std::fs::create_dir_all(&python)
            .and_then(|()| std::fs::write(python.join(PYTHON_FIRST.0), PYTHON_FIRST.1))
            .map_err(unavailable("make its tool cache"))?;
        for folder in [ROAMING, LOCAL] {
            std::fs::create_dir_all(tmp.join(folder)).map_err(unavailable("make its home"))?;
        }
        let mut shared: Vec<PathBuf> = (policy.writable().iter())
            .filter(|w| *w != tmp)
            .cloned()
            .collect();
        shared.push(cache.clone());
        let mut listable = policy.listable().to_vec();
        listable.extend(cache.parent().map(Path::to_path_buf));
        let grants = Grants::apply(
            &[
                (Of::Workspace, &sid_text, &shared),
                (Of::Sandbox, &own_text, &[tmp.to_path_buf()]),
            ],
            policy.denied_reads(),
            &listable,
            policy.once_closed(),
            home,
        )
        .map_err(unavailable("grant its folders"))?;
        let yours = policy.writable().iter().filter(|w| *w != tmp);
        let programs = yours.filter_map(|folder| Programs::of(folder)).collect();
        // One that can't be closed is no reason to have no sandbox.
        if let Err(error) = apart::close_low(policy.low()) {
            tracing::warn!(%error, "sandbox: LocalLow stays open to commands");
        }
        let user = token::user_sid().map_err(unavailable("make its desktop"))?;
        let mut env = sandbox_env(env, proxy, tmp, &cache, Path::exists);
        env.push(("CARGO_MAKEFLAGS".to_owned(), jobserver::told(&own_text)));
        env.sort_by_key(|(k, _)| k.to_uppercase());
        Ok(Self {
            token,
            env: env_block(&env),
            cmd_exe: system_dir()
                .map_err(unavailable("find cmd.exe"))?
                .join("cmd.exe"),
            limits: JobLimits::default(),
            workspace,
            protected: policy.protected().to_vec(),
            regent_home: policy.regent_home().to_path_buf(),
            denied: policy.denied_reads().to_vec(),
            listable,
            desktop: Desktop::new(&user, &own_text).map_err(unavailable("make its desktop"))?,
            names: (user, own_text),
            programs,
            _grants: grants,
        })
    }

    /// Clears the grants of sandboxes that died without dropping (a crash,
    /// a kill), from every process on `regent_home`. Returns how many. Run
    /// once when the deacon starts.
    pub fn sweep(regent_home: &Path) -> Result<usize, SandboxError> {
        let grants = Grants::sweep(regent_home).map_err(unavailable("sweep old grants"))?;
        // And a protected-path snapshot a crash left (sandbox critic r2 CR2).
        Ok(grants + protect::sweep(regent_home))
    }

    /// Takes the "no read from sandboxes" label off the policy's denied
    /// paths: Settings' button and `regent sandbox unlabel`.
    pub fn unlabel(policy: &Resolved) -> Result<(), SandboxError> {
        let all: Vec<PathBuf> = [
            policy.denied_reads(),
            policy.listable(),
            policy.once_closed(),
        ]
        .concat();
        (acl::unlabel(&all).and_then(|()| apart::open_low(policy.low())))
            .map_err(unavailable("remove its labels"))
    }
}

fn unavailable(what: &'static str) -> impl Fn(io::Error) -> SandboxError {
    move |e| SandboxError::Unavailable(format!("the Windows sandbox could not {what}: {e}"))
}

/// Kills the tree if the `run` future is dropped before the command ends.
struct KillOnDrop(Arc<Job>);

impl Drop for KillOnDrop {
    fn drop(&mut self) {
        self.0.kill();
    }
}

#[async_trait]
impl Wrap for Restricted {
    async fn run(
        &self,
        cmd: &str,
        cwd: &Path,
        timeout: Duration,
    ) -> Result<CommandOutput, SandboxError> {
        acl::label_denied(&self.denied, &self.listable)
            .map_err(unavailable("label a denied path"))?;
        let job = Arc::new(Job::new(self.limits)?);
        // cmd.exe refuses a `\\?\` working directory.
        let cwd = PathBuf::from(paths::normalize(&cwd.to_string_lossy()));
        let line = command_line(&self.cmd_exe, cmd);
        let work = Work::begins(&self.programs);
        // Declared first so it drops last: the tree is dead before the restore.
        let (protect, notice) = protect::begin(&self.regent_home, &self.workspace, &self.protected)
            .map_err(SandboxError::Refused)?;
        let desktop = &self.desktop.name;
        let _places = jobserver::open(&self.names.0, &self.names.1)?;
        let child = spawn::spawn(
            &self.token,
            &job,
            &self.cmd_exe,
            &line,
            &self.env,
            &cwd,
            desktop,
        )?;
        let _guard = KillOnDrop(job.clone());
        let mut end = tokio::task::spawn_blocking(move || spawn::wait(child, &job, timeout));
        let out = tokio::select! {
            out = &mut end => out,
            () = tokio::time::sleep(A_SERVER) => {
                drop(work);
                end.await
            }
        };
        let mut out = out
            .map_err(|e| SandboxError::Channel(format!("the wait thread failed: {e}")))?
            .map_err(SandboxError::from)?;
        out.stderr
            .extend(notice.bytes().chain(protect.end().bytes()));
        Ok(out)
    }
}
