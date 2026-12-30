//! A caller who pauses mid-thought and goes on before Regent answers
//! ("Would you please…", a beat, "…pull up Anna's Archive"): the second part
//! joins the first, so the agent hears one request instead of answering half
//! of it. Each call session keeps its own last words.

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// Words older than this are a new request, not the rest of one.
pub const JOIN_WINDOW: Duration = Duration::from_secs(30);
/// The most a joined request carries forward, so repeated pauses can't grow
/// it without end.
const MAX_JOINED_CHARS: usize = 2_000;

#[derive(Default)]
pub struct LastHeard(Mutex<HashMap<String, (String, Instant)>>);

impl LastHeard {
    /// What the agent hears: `heard`, after this session's previous words
    /// when the turn `continues` them and they're recent. Remembered either
    /// way, for the next turn.
    pub fn join(&self, session: &str, heard: &str, continues: bool, now: Instant) -> String {
        let mut last = self.0.lock().unwrap_or_else(|e| e.into_inner());
        let joined = match last.get(session) {
            Some((prev, at)) if continues && now.duration_since(*at) <= JOIN_WINDOW => {
                format!("{prev} {heard}")
            }
            _ => heard.to_owned(),
        };
        let start = joined
            .char_indices()
            .rev()
            .nth(MAX_JOINED_CHARS - 1)
            .map_or(0, |(i, _)| i);
        let joined = joined[start..].to_owned();
        last.insert(session.to_owned(), (joined.clone(), now));
        joined
    }

    /// What `session` said last is finished: nothing joins it.
    pub fn forget(&self, session: &str) {
        let mut last = self.0.lock().unwrap_or_else(|e| e.into_inner());
        last.remove(session);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_continuation_joins_the_words_before_it() {
        let heard = LastHeard::default();
        let t0 = Instant::now();
        assert_eq!(
            heard.join("butler", "Would you please", false, t0),
            "Would you please"
        );
        assert_eq!(
            heard.join(
                "butler",
                "pull up Anna's Archive",
                true,
                t0 + Duration::from_secs(2)
            ),
            "Would you please pull up Anna's Archive"
        );
    }

    #[test]
    fn a_new_turn_an_old_one_or_another_caller_never_joins() {
        let heard = LastHeard::default();
        let t0 = Instant::now();
        heard.join("butler", "What time is it", false, t0);
        assert_eq!(heard.join("butler", "Hello", false, t0), "Hello");
        let late = t0 + JOIN_WINDOW + Duration::from_secs(1);
        assert_eq!(heard.join("butler", "again", true, late), "again");
        assert_eq!(heard.join("anywhere", "there", true, late), "there");
    }

    #[test]
    fn repeated_pauses_keep_only_the_latest_words() {
        let heard = LastHeard::default();
        let t0 = Instant::now();
        heard.join("s", &"a".repeat(MAX_JOINED_CHARS), false, t0);
        let joined = heard.join("s", "end", true, t0);
        assert_eq!(joined.chars().count(), MAX_JOINED_CHARS);
        assert!(joined.ends_with(" end"));
    }
}
