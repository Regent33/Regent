//! What is kept of each live call between two turns.
use super::{
    output::{CLOSED, Exchange, Result},
    socket::{self, Socket},
};
use futures::future::{BoxFuture, FutureExt};
use regent_speech::live::Choice;
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
    time::{Duration, Instant, SystemTime},
};

pub(super) const TTL: Duration = Duration::from_secs(50);
const MOST_KEPT: usize = 6;
const MOST_CALLS: usize = 8;
const MOST_PICTURES: usize = 6;

/// The choice, and when the settings file it is in was saved: a line opened
/// with another one is of no use.
pub(super) type With = (String, Option<SystemTime>);
/// A line to the provider, open or still being opened.
pub(super) type Line = BoxFuture<'static, Result<Socket>>;

/// Opens a line, whether or not anybody waits for it yet.
pub(super) fn dial(choice: Choice, key: String, history: Vec<Exchange>) -> Line {
    let line = tokio::spawn(async move { socket::connect(&choice, &key, &history).await });
    line.map(|line| line.unwrap_or(Err(CLOSED))).boxed()
}

/// Its line goes after a while (`TTL`) or when the choice changes; what was said
/// stays until the call ends.
#[derive(Default)]
struct Call {
    when: Option<Instant>,
    with: With,
    line: Option<Line>,
    history: Vec<Exchange>,
}

impl Call {
    fn fits(&self, with: &With) -> bool {
        let recent = self.when.is_some_and(|when| when.elapsed() < TTL);
        self.line.is_some() && recent && self.with == *with && with.1.is_some()
    }
}

/// Pictures of a call that nothing was asked about yet: name and small JPEG.
type Pictures = HashMap<String, Vec<(String, Vec<u8>)>>;

#[derive(Default)]
pub struct Calls(Mutex<HashMap<String, Call>>, Mutex<Pictures>);

/// The call of `session`. A new one takes the place of the oldest when there
/// are too many: an App that crashed never ended its own.
fn of<'a>(all: &'a mut HashMap<String, Call>, session: &str) -> &'a mut Call {
    if all.len() >= MOST_CALLS && !all.contains_key(session) {
        let oldest = all.iter().min_by_key(|(_, call)| call.when);
        if let Some(oldest) = oldest.map(|(id, _)| id.clone()) {
            all.remove(&oldest);
        }
    }
    all.entry(session.to_owned()).or_default()
}

impl Calls {
    /// A picture for a model that sees. The file itself waits with the agent.
    pub(in crate::infra::http) fn show(&self, session: &str, name: String, jpeg: Vec<u8>) {
        let mut all = self.1.lock().unwrap();
        let waiting = all.entry(session.to_owned()).or_default();
        waiting.push((name, jpeg));
        let most = waiting.len().saturating_sub(MOST_PICTURES);
        waiting.drain(..most);
    }
    pub(in crate::infra::http) fn hide(&self, session: &str, name: &str) {
        if let Some(waiting) = self.1.lock().unwrap().get_mut(session) {
            waiting.retain(|(n, _)| n != name);
        }
    }
    pub(super) fn shown(&self, session: &str) -> Vec<(String, Vec<u8>)> {
        self.1.lock().unwrap().remove(session).unwrap_or_default()
    }

    /// Opens a line with `dial` unless there is one that fits. When it did.
    pub(super) fn open_early(
        &self,
        session: &str,
        with: With,
        dial: impl FnOnce(Vec<Exchange>) -> Line,
    ) -> Option<Instant> {
        let mut all = self.0.lock().unwrap();
        let call = of(&mut all, session);
        if call.fits(&with) {
            return None;
        }
        (call.line, call.with) = (Some(dial(call.history.clone())), with);
        call.when = Some(Instant::now());
        call.when
    }
    /// The line, if it still fits, and what was said before `now`, which joins it.
    pub(super) fn resume(
        &self,
        session: &str,
        with: &With,
        now: &Exchange,
    ) -> (Option<Line>, Vec<Exchange>) {
        let mut all = self.0.lock().unwrap();
        let call = of(&mut all, session);
        let fits = call.fits(with);
        let line = call.line.take().filter(|_| fits);
        let before = call.history.clone();
        call.when = Some(Instant::now());
        call.history.push(Arc::clone(now));
        let most = call.history.len().saturating_sub(MOST_KEPT);
        call.history.drain(..most);
        (line, before)
    }
    /// Keeps an open line for the next turn, unless the call ended meanwhile.
    pub(super) fn park(&self, session: &str, with: With, line: Socket) -> Instant {
        let when = Instant::now();
        if let Some(call) = self.0.lock().unwrap().get_mut(session) {
            call.line = Some(async { Ok(line) }.boxed());
            (call.when, call.with) = (Some(when), with);
        }
        when
    }
    /// Closes the line kept since `when`.
    pub(super) fn hang_up(&self, session: &str, when: Instant) {
        if let Some(call) = self.0.lock().unwrap().get_mut(session)
            && call.when == Some(when)
        {
            call.line = None;
        }
    }
    pub(super) fn end(&self, session: &str) {
        self.0.lock().unwrap().remove(session);
        self.1.lock().unwrap().remove(session);
    }
}

#[cfg(test)]
#[path = "calls_tests.rs"]
mod tests;
