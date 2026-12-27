//! The App's search over a person's own chats. Not the model's recall
//! (`search_messages`): every word typed has to be there, the last one may be
//! half typed, and each chat is found once.

use crate::domain::entities::{INTERNAL_SESSION_SOURCES, SearchHit};
use crate::domain::errors::StoreError;
use crate::infra::db::Store;
use rusqlite::{params, params_from_iter};
use std::collections::HashSet;

/// Messages looked at for one answer: a long chat can hold many hits.
const LOOKED_AT: u32 = 400;

impl Store {
    /// The best message of each chat that has all of `words`, best first.
    /// Regent's own runs and what tools returned are left out.
    pub fn search_chats(&self, words: &str, limit: usize) -> Result<Vec<SearchHit>, StoreError> {
        if words.chars().any(without_spaces) {
            return self.search_letters(words, limit);
        }
        let query = every_word(words);
        if query.is_empty() {
            return Ok(Vec::new());
        }
        let internal = INTERNAL_SESSION_SOURCES.join("','");
        self.with_read(|conn| {
            let mut stmt = conn.prepare(&format!(
                "SELECT m.id, m.session_id, m.role,
                        snippet(messages_fts, 0, '>>>', '<<<', '…', 12),
                        m.timestamp, s.source
                 FROM messages_fts
                 JOIN messages m ON m.id = messages_fts.rowid
                 JOIN sessions s ON s.id = m.session_id
                 WHERE messages_fts MATCH ?1
                   AND m.role IN ('user', 'assistant')
                   AND s.source NOT IN ('{internal}')
                 ORDER BY rank
                 LIMIT ?2"
            ))?;
            let rows = stmt.query_map(params![query, LOOKED_AT], |row| {
                Ok(SearchHit {
                    message_id: row.get(0)?,
                    session_id: row.get(1)?,
                    role: row.get(2)?,
                    snippet: row.get(3)?,
                    timestamp: row.get(4)?,
                    source: row.get(5)?,
                })
            })?;
            one_per_chat(rows, limit)
        })
    }

    /// The same by letters, newest first: the index has no words of a language
    /// that writes none apart, only whole phrases.
    /// ponytail: reads every message (some 50 ms for 100 MB); a trigram index
    /// would not.
    fn search_letters(&self, words: &str, limit: usize) -> Result<Vec<SearchHit>, StoreError> {
        let words: Vec<String> = words.split_whitespace().map(str::to_lowercase).collect();
        let has: String = (1..=words.len())
            .map(|n| format!(" AND instr(lower(m.content), ?{n}) > 0"))
            .collect();
        let internal = INTERNAL_SESSION_SOURCES.join("','");
        self.with_read(|conn| {
            let mut stmt = conn.prepare(&format!(
                "SELECT m.id, m.session_id, m.role, m.content, m.timestamp, s.source
                 FROM messages m JOIN sessions s ON s.id = m.session_id
                 WHERE m.role IN ('user', 'assistant')
                   AND s.source NOT IN ('{internal}'){has}
                 ORDER BY m.timestamp DESC
                 LIMIT {LOOKED_AT}"
            ))?;
            let rows = stmt.query_map(params_from_iter(&words), |row| {
                Ok(SearchHit {
                    message_id: row.get(0)?,
                    session_id: row.get(1)?,
                    role: row.get(2)?,
                    snippet: around(&row.get::<_, String>(3)?, &words[0]),
                    timestamp: row.get(4)?,
                    source: row.get(5)?,
                })
            })?;
            one_per_chat(rows, limit)
        })
    }
}

fn one_per_chat(
    rows: impl Iterator<Item = rusqlite::Result<SearchHit>>,
    limit: usize,
) -> rusqlite::Result<Vec<SearchHit>> {
    let mut seen = HashSet::new();
    let mut hits = Vec::new();
    for hit in rows {
        let hit = hit?;
        if hits.len() < limit && seen.insert(hit.session_id.clone()) {
            hits.push(hit);
        }
    }
    Ok(hits)
}

/// Thai, Lao, Japanese and Chinese write their words without spaces between.
fn without_spaces(c: char) -> bool {
    matches!(c, '\u{0E00}'..='\u{0EFF}' | '\u{3040}'..='\u{30FF}' | '\u{3400}'..='\u{4DBF}'
        | '\u{4E00}'..='\u{9FFF}' | '\u{F900}'..='\u{FAFF}' | '\u{20000}'..='\u{2FA1F}')
}

/// The found word, marked as the index marks it, with some letters around it.
fn around(text: &str, word: &str) -> String {
    let Some(at) = text.find(word) else {
        return text.chars().take(40).collect();
    };
    let (before, after) = (&text[..at], &text[at + word.len()..]);
    let start = before.char_indices().rev().nth(15).map_or(0, |(i, _)| i);
    let end = after.char_indices().nth(25).map_or(after.len(), |(i, _)| i);
    let cut = |more: bool| if more { "…" } else { "" };
    format!(
        "{}{}>>>{word}<<<{}{}",
        cut(start > 0),
        &before[start..],
        &after[..end],
        cut(end < after.len())
    )
}

/// `well, "hello` → `content : ("well,"* "hello"*)`: quoted, so nothing typed
/// is taken for search syntax.
fn every_word(typed: &str) -> String {
    let terms: Vec<String> = typed
        .split(|c: char| c.is_whitespace() || c == '"')
        .filter(|w| w.chars().any(char::is_alphanumeric))
        .map(|w| format!("\"{w}\"*"))
        .collect();
    if terms.is_empty() {
        return String::new();
    }
    format!("content : ({})", terms.join(" "))
}

#[cfg(test)]
#[path = "tests/search_chats.rs"]
mod tests;
