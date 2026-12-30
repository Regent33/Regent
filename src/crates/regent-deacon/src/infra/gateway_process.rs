//! The gateway as a running program: whether this Regent home's is up, how it
//! is started and stopped, and what it says about itself. The App, the terminal
//! and the start at sign-in all come through here, so they always agree.
//!
//! The gateway holds `gateway.lock` for as long as it lives. The system lets go
//! of the lock when a program ends, however it ends, so a held lock means "it
//! runs", and the number in `gateway.pid` is then its own. A number alone may
//! belong to another program by now, and stopping that one would be a disaster.

mod launch;
pub mod logon;

pub use launch::{PROGRAM, start, stop};

use serde::{Deserialize, Serialize};
use std::fs::{File, OpenOptions, TryLockError};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum State {
    #[default]
    Stopped,
    Starting,
    Running,
    Failed,
}

/// Why something doesn't work: a `code` the App has words for in the owner's
/// language, the messaging app it is about, and what the other side said.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Trouble {
    /// `nothing_set_up`, `refused`, `busy`, `offline`, `address`, `config`,
    /// `no_program`, `ended`.
    pub code: String,
    pub app: Option<String>,
    pub detail: String,
}

impl Trouble {
    #[must_use]
    pub fn new(code: &str, app: Option<&str>, detail: impl Into<String>) -> Self {
        Self {
            code: code.to_owned(),
            app: app.map(str::to_owned),
            detail: detail.into(),
        }
    }
}

/// What the gateway says about itself, kept in `gateway.pid` under its number.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Report {
    pub state: State,
    /// The messaging apps it answers in.
    pub apps: Vec<String>,
    /// Where the apps that send to a web address reach it on this computer.
    pub address: Option<String>,
    pub trouble: Option<Trouble>,
}

impl Report {
    fn failed(trouble: Trouble) -> Self {
        Self {
            state: State::Failed,
            trouble: Some(trouble),
            ..Self::default()
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Status {
    #[serde(flatten)]
    pub report: Report,
    pub pid: Option<u32>,
    /// Whether it starts when the owner signs in to the computer.
    pub at_login: bool,
}

fn lock_file(home: &Path) -> PathBuf {
    home.join("gateway.lock")
}

fn pid_file(home: &Path) -> PathBuf {
    home.join("gateway.pid")
}

/// The gateway's hold on its home. Only one program has it at a time.
pub struct Claim {
    _lock: File,
    home: PathBuf,
    report: Mutex<Report>,
}

impl Claim {
    /// `Ok(None)`: another gateway already answers for this home.
    pub fn take(home: &Path) -> std::io::Result<Option<Self>> {
        let mut options = OpenOptions::new();
        let lock = options.create(true).truncate(false).write(true);
        let lock = lock.open(lock_file(home))?;
        // Somebody who only looks holds the lock for a moment: ask again.
        for _ in 0..10 {
            match lock.try_lock() {
                Ok(()) => {
                    let claim = Self {
                        _lock: lock,
                        home: home.to_owned(),
                        report: Mutex::default(),
                    };
                    claim.tell(|report| report.state = State::Starting);
                    return Ok(Some(claim));
                }
                Err(TryLockError::WouldBlock) => std::thread::sleep(Duration::from_millis(100)),
                Err(TryLockError::Error(error)) => return Err(error),
            }
        }
        Ok(None)
    }

    /// Changes what the gateway says about itself.
    pub fn tell(&self, change: impl FnOnce(&mut Report)) {
        let mut report = self.report.lock().unwrap_or_else(PoisonError::into_inner);
        let before = report.clone();
        change(&mut report);
        if *report == before {
            return;
        }
        if let Err(error) = write(&self.home, std::process::id(), &report) {
            tracing::warn!(%error, "could not write the gateway's state");
        }
    }

    pub fn fail(&self, trouble: Trouble) {
        self.tell(|report| *report = Report::failed(trouble));
    }
}

/// In one step, so nobody reads half of it.
fn write(home: &Path, pid: u32, report: &Report) -> std::io::Result<()> {
    let said = serde_json::to_string(report)?;
    let temporary = home.join(format!("gateway.pid.{}", std::process::id()));
    std::fs::write(&temporary, format!("{pid}\n{said}\n"))?;
    std::fs::rename(&temporary, pid_file(home))
}

fn is_held(home: &Path) -> bool {
    let Ok(lock) = OpenOptions::new().write(true).open(lock_file(home)) else {
        return false;
    };
    matches!(lock.try_lock(), Err(TryLockError::WouldBlock))
}

/// The number and the report in `gateway.pid`. A gateway from before this
/// version wrote only its number.
fn read(home: &Path) -> Option<(u32, Option<Report>)> {
    let text = std::fs::read_to_string(pid_file(home)).ok()?;
    let (pid, report) = text.trim().split_once('\n').unwrap_or((text.trim(), ""));
    Some((pid.trim().parse().ok()?, serde_json::from_str(report).ok()))
}

/// How this home's gateway is doing now.
#[must_use]
pub fn status(home: &Path) -> Status {
    let at_login = logon::is_on(home);
    let of = |report: Report, pid: Option<u32>| Status {
        report,
        pid,
        at_login,
    };
    let state = |state: State| Report {
        state,
        ..Report::default()
    };
    match (is_held(home), read(home)) {
        // Its first moment, before it has written anything.
        (true, None | Some((_, None))) => of(state(State::Starting), None),
        (true, Some((pid, Some(report)))) => of(report, Some(pid)),
        (false, None) => of(Report::default(), None),
        (false, Some((pid, None))) if launch::is_older_gateway(pid) => {
            of(state(State::Running), Some(pid))
        }
        (false, Some((_, None))) => of(Report::default(), None),
        (false, Some((_, Some(report)))) if report.state == State::Failed => of(report, None),
        // It was up, and nobody stopped it: a crash, or the computer went off.
        (false, Some((_, Some(_)))) => {
            let words = launch::last_words(home);
            of(Report::failed(Trouble::new("ended", None, words)), None)
        }
    }
}

#[cfg(test)]
#[path = "tests/gateway_process.rs"]
mod tests;
