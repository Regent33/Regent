//! What just happened in each webhook chat: the messages that came in (a bare
//! "react to that" names the newest, and a platform that delivers one twice is
//! not answered twice), and what Regent said where the platform tells him his
//! own words.
//!
//! Process-global rather than adapter state because webhook adapters are
//! deliberately stateless: `WebhookPlatformDelivery::from_env` reconstructs them
//! per delivery, so anything remembered inside one is gone by the time the tool
//! runs. The two ends live in different places — the ingress route writes, the
//! delivery sink reads — so the map is what joins them.
//
// ponytail: bounded LRU-by-insertion, last id only. Ceiling: reacting to an
// ARBITRARY older message needs the id plumbed through `MessageEvent`. Do that
// when replies and edits want the same plumbing — all three want it together.

use std::collections::{HashMap, VecDeque};
use std::sync::{Mutex, MutexGuard, OnceLock};
use std::time::{Duration, Instant};

/// Chats remembered before the oldest entries are dropped. A gateway serving
/// several busy platforms should not grow an unbounded map for a feature whose
/// whole point is the message that just arrived.
const MAX_CHATS: usize = 512;
/// How many messages of one chat are remembered, in each direction.
const PER_CHAT: usize = 8;
/// How long after Regent spoke a platform may still report it.
const ECHO: Duration = Duration::from_secs(120);

#[derive(Default)]
struct Chat {
    heard: VecDeque<String>,
    said: VecDeque<(String, Instant)>,
}

type Chats = (HashMap<String, Chat>, VecDeque<String>);

fn seen() -> &'static Mutex<Chats> {
    static SEEN: OnceLock<Mutex<Chats>> = OnceLock::new();
    SEEN.get_or_init(Mutex::default)
}

fn locked() -> MutexGuard<'static, Chats> {
    seen().lock().expect("last_inbound poisoned")
}

/// Runs `with` on the chat, new or known, dropping the oldest chats past the cap.
/// A chat that keeps talking is not re-queued, so an active conversation can
/// still age out — acceptable for a hint whose miss costs little.
fn in_chat<T>(platform: &str, chat_id: &str, with: impl FnOnce(&mut Chat) -> T) -> T {
    let key = format!("{platform}:{chat_id}");
    let mut guard = locked();
    let (map, order) = &mut *guard;
    if !map.contains_key(&key) {
        order.push_back(key.clone());
        while order.len() > MAX_CHATS {
            let oldest = order.pop_front();
            oldest.and_then(|oldest| map.remove(&oldest));
        }
    }
    with(map.entry(key).or_default())
}

fn push<T>(list: &mut VecDeque<T>, item: T) {
    list.push_back(item);
    if list.len() > PER_CHAT {
        list.pop_front();
    }
}

/// Records `message_id` as the newest message in `platform:chat_id`; false when
/// it came in before.
pub(crate) fn remember(platform: &str, chat_id: &str, message_id: &str) -> bool {
    in_chat(platform, chat_id, |chat| {
        let known = chat.heard.iter().any(|id| id == message_id);
        if !known {
            push(&mut chat.heard, message_id.to_owned());
        }
        !known
    })
}

/// The newest message id seen in `platform:chat_id`, if any.
pub(crate) fn latest(platform: &str, chat_id: &str) -> Option<String> {
    let guard = locked();
    let chat = guard.0.get(&format!("{platform}:{chat_id}"))?;
    chat.heard.back().cloned()
}

/// A platform may wrap or re-space a text it reports back.
fn squeezed(text: &str) -> String {
    text.split_whitespace().collect()
}

/// Regent said `text` in a chat that will report it back.
pub(crate) fn said(platform: &str, chat_id: &str, text: &str) {
    let words = (squeezed(text), Instant::now());
    in_chat(platform, chat_id, |chat| push(&mut chat.said, words));
}

/// Whether `text` is Regent hearing himself: the words alone, or behind what
/// the adapter puts before a comment (`[event] KEY: ...`, or a line of its own).
/// Jira reports one comment as two events, so words are not used up.
pub(crate) fn is_own(platform: &str, chat_id: &str, text: &str) -> bool {
    let after_key = text
        .split_once("] ")
        .and_then(|(_, rest)| rest.split_once(": "));
    let after_line = text.split_once('\n');
    let heard: Vec<String> = [Some(text), after_key.map(|x| x.1), after_line.map(|x| x.1)]
        .into_iter()
        .flatten()
        .map(squeezed)
        .collect();
    in_chat(platform, chat_id, |chat| {
        let mut said = chat.said.iter().filter(|(_, when)| when.elapsed() < ECHO);
        said.any(|(words, _)| !words.is_empty() && heard.contains(words))
    })
}

#[cfg(test)]
#[path = "last_inbound_tests.rs"]
mod tests;
