//! What each chat app has already sent. A signature proves who wrote a message,
//! not that it is new: whoever holds a recorded one (a tunnel writes them down)
//! could send it again. So every message counts once, also after a restart.

use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet, VecDeque};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// Messages remembered for each app: one every nine seconds, day and night, in
/// at most a megabyte of file. Each app has its own, so a flood in one can't
/// push out what another sent. Where an app signs a time, what no longer fits
/// can't come back either (`App::forgotten`).
const PER_APP: usize = 10_000;
/// Lines the file may have beyond twice what is remembered, before it is
/// written anew.
const SLACK: usize = 1000;
const FILE: &str = "gateway-seen.log";

pub struct Seen {
    memory: Mutex<Memory>,
    /// `None`: only in memory (tests).
    file: Option<PathBuf>,
}

#[derive(Default)]
struct Memory {
    apps: HashMap<String, App>,
    /// In the file, dropped ones included.
    lines: usize,
    /// Bytes of the file when it was last read or written here.
    size: u64,
}

impl Memory {
    /// Takes in what another process wrote: the App's engine and the gateway
    /// hold the one address by turns.
    fn catch_up(&mut self, file: &Path) {
        let size = std::fs::metadata(file).map_or(0, |about| about.len());
        if size == self.size {
            return;
        }
        let all = std::fs::read_to_string(file).unwrap_or_default();
        self.size = size;
        self.lines = all.lines().count();
        for line in all.lines() {
            let mut words = line.split(' ');
            let (Some(app), Some(mark), Some(at)) = (words.next(), words.next(), words.next())
            else {
                continue;
            };
            let Ok(at) = at.parse() else { continue };
            let app = self.apps.entry(app.to_owned()).or_default();
            match u64::from_str_radix(mark, 16) {
                Ok(mark) => drop(app.add(mark, at)),
                // What was dropped before the file was written anew.
                Err(_) => app.forgotten = app.forgotten.max(at),
            }
        }
    }
}

#[derive(Default)]
struct App {
    known: HashSet<u64>,
    /// What is known and when it was written, oldest first.
    order: VecDeque<(u64, u64)>,
    /// The latest time a dropped message was written. Nothing from then or
    /// before is new any more.
    forgotten: u64,
}

impl App {
    /// False when it isn't new. `at` is 0 where the app doesn't say when.
    fn add(&mut self, mark: u64, at: u64) -> bool {
        if (at > 0 && at <= self.forgotten) || !self.known.insert(mark) {
            return false;
        }
        self.order.push_back((mark, at));
        if self.order.len() > PER_APP
            && let Some((oldest, at)) = self.order.pop_front()
        {
            self.known.remove(&oldest);
            self.forgotten = self.forgotten.max(at);
        }
        true
    }
}

impl Seen {
    #[must_use]
    pub fn in_memory() -> Self {
        Self {
            memory: Mutex::default(),
            file: None,
        }
    }

    /// Goes on from what is kept under `home`.
    #[must_use]
    pub fn stored(home: &Path) -> Self {
        Self {
            memory: Mutex::default(),
            file: Some(home.join(FILE)),
        }
    }

    /// Whether any of `marks` is new in `app`, and all of them are known from
    /// now on. `at`: when they were written, in Unix seconds, if the app signs
    /// it. Without a mark there is nothing to know a repeat by.
    pub fn is_new(&self, app: &str, marks: &[String], at: Option<u64>) -> bool {
        if marks.is_empty() {
            return true;
        }
        let at = at.unwrap_or_default();
        let mut memory = self.memory.lock().expect("seen mutex poisoned");
        if let Some(file) = &self.file {
            memory.catch_up(file);
        }
        let known = memory.apps.entry(app.to_owned()).or_default();
        let mut lines = String::new();
        for mark in marks.iter().map(|mark| short(mark)) {
            if known.add(mark, at) {
                lines.push_str(&line(app, mark, at));
            }
        }
        if lines.is_empty() {
            return false;
        }
        if let Err(error) = self.keep(&mut memory, &lines) {
            tracing::warn!(%error, "what the chat apps sent is not kept over a restart");
        }
        true
    }

    fn keep(&self, memory: &mut Memory, lines: &str) -> std::io::Result<()> {
        let Some(file) = &self.file else {
            return Ok(());
        };
        memory.lines += lines.lines().count();
        let live: usize = memory.apps.values().map(|app| app.order.len()).sum();
        if memory.lines <= live * 2 + SLACK {
            let mut options = std::fs::OpenOptions::new();
            let mut open = options.create(true).append(true).open(file)?;
            open.write_all(lines.as_bytes())?;
            memory.size = open.metadata()?.len();
            return Ok(());
        }
        let mut all = String::new();
        for (name, app) in &memory.apps {
            all.push_str(&format!("{name} - {}\n", app.forgotten));
            all.extend(app.order.iter().map(|&(mark, at)| line(name, mark, at)));
        }
        // Whole or not at all: a crash in between must not forget everything.
        let new = file.with_extension(format!("tmp.{}", std::process::id()));
        std::fs::write(&new, &all)?;
        std::fs::rename(&new, file)?;
        memory.lines = all.lines().count();
        memory.size = all.len() as u64;
        Ok(())
    }
}

fn line(app: &str, mark: u64, at: u64) -> String {
    format!("{app} {mark:016x} {at}\n")
}

/// Enough to tell messages apart, and nothing of what they say.
fn short(mark: &str) -> u64 {
    let sum: [u8; 32] = Sha256::digest(mark.as_bytes()).into();
    let mut first = [0; 8];
    first.copy_from_slice(&sum[..8]);
    u64::from_be_bytes(first)
}

#[cfg(test)]
#[path = "tests/seen.rs"]
mod tests;
