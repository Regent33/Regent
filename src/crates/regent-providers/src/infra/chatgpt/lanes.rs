//! Which computer at OpenAI a request goes to. What a chat has said lies ready
//! on the one that answered it, and a plan's requests go where the header
//! `session-id` leads. Without it 39 of 88 steps came to another one and paid the
//! full price for the whole chat; with it, none of 31 (2026-12-28).
//!
//! A name for each chat would send every new chat somewhere that has never seen
//! Regent's instructions. So chats that begin the same share a lane. One that
//! starts while another is at work gets the next lane: beyond some 15 requests a
//! minute OpenAI moves to other computers by itself.
//! <https://developers.openai.com/api/docs/guides/prompt-caching>

use serde_json::Value;
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

/// Nobody asked for this long: the next chat may have the lane.
const QUIET: Duration = Duration::from_secs(10);
/// As long as OpenAI keeps a chat ready.
const KEPT: Duration = Duration::from_secs(30 * 60);

/// The chats of each lane, and when they last asked.
type Lanes = Vec<Vec<(String, Instant)>>;

/// Every session has a client of its own, so the lanes are the program's.
static LANES: Mutex<Option<HashMap<u64, Lanes>>> = Mutex::new(None);

/// The name of the lane that `chat` asks on.
pub(super) fn name(chat: &str, body: &Value) -> String {
    let mut begins = DefaultHasher::new();
    for part in [&body["model"], &body["tools"], &body["input"][0]] {
        part.to_string().hash(&mut begins);
    }
    let begins = begins.finish();
    let mut all = LANES.lock().unwrap_or_else(PoisonError::into_inner);
    let lanes = all.get_or_insert_default().entry(begins).or_default();
    format!("regent-{begins:016x}-{}", lane(lanes, chat, Instant::now()))
}

fn lane(lanes: &mut Lanes, chat: &str, now: Instant) -> usize {
    let since = |at: &Instant| now.saturating_duration_since(*at);
    for chats in lanes.iter_mut() {
        chats.retain(|(_, at)| since(at) < KEPT);
    }
    let mine = |chats: &Vec<(String, Instant)>| chats.iter().any(|(name, _)| name == chat);
    let quiet = |chats: &Vec<(String, Instant)>| chats.iter().all(|(_, at)| since(at) >= QUIET);
    let found = lanes
        .iter()
        .position(mine)
        .or_else(|| lanes.iter().position(quiet));
    let at = found.unwrap_or(lanes.len());
    if at == lanes.len() {
        lanes.push(Vec::new());
    }
    lanes[at].retain(|(name, _)| name != chat);
    lanes[at].push((chat.to_owned(), now));
    at
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_chat_stays_on_its_lane_and_the_next_one_takes_it_over() {
        let (mut lanes, start) = (Lanes::new(), Instant::now());
        let mut ask =
            |chat: &str, second: u64| lane(&mut lanes, chat, start + Duration::from_secs(second));
        assert_eq!(ask("a", 0), 0);
        assert_eq!(ask("b", 1), 1, "a is at work");
        assert_eq!(ask("a", 5), 0);
        assert_eq!(ask("c", 20), 0, "nobody is, and the first one is ready");
        assert_eq!(ask("b", 21), 1, "it lies ready there");
        assert_eq!(ask("a", 22), 0);
        assert_eq!(ask("d", 23), 2);
        assert_eq!(ask("b", 24 + KEPT.as_secs()), 0, "long gone");
    }

    #[test]
    fn what_begins_differently_has_another_name() {
        let body = |tools: &str, said: &str| json!({"model": "m", "tools": [tools], "input": [{"content": "I am Regent."}, said]});
        let first = name("lane-test-1", &body("a", "hello"));
        assert_eq!(first, name("lane-test-1", &body("a", "and more")));
        assert_ne!(first, name("lane-test-1", &body("b", "hello")));
        let fits = |c: char| c.is_ascii_alphanumeric() || c == '-';
        assert!(first.len() <= 64 && first.chars().all(fits), "{first}");
    }
}
