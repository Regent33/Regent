//! What there is to copy, before anything is copied.

use super::importer::{Importer, Skipped};
use super::read::{DAMAGED, peek, too_large};
use crate::domain::tool::Tool;
use crate::infra::find::{Found, find};
use regent_store::{ImportRecord, StoreError};
use serde::Serialize;
use std::collections::HashMap;

/// Files looked at side by side: most of the time goes into opening them.
const HANDS: usize = 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum State {
    New,
    /// Here already, and longer by now.
    Grown,
    Copied,
    /// Here already and continued in Regent: never touched again.
    Continued,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Listed {
    pub id: String,
    pub title: String,
    pub project: Option<String>,
    pub started_at: f64,
    /// When something was last said in it: a restored file has a new date.
    pub used_at: f64,
    pub bytes: u64,
    pub state: State,
}

#[derive(Debug, Default, PartialEq, Serialize)]
pub struct Listing {
    /// Newest first.
    pub chats: Vec<Listed>,
    pub skipped: Vec<Skipped>,
    /// How many chats the newest import brought, while it can be undone.
    pub undo: i64,
}

pub(super) type Known = HashMap<String, ImportRecord>;

pub(super) fn state(known: &Known, found: &Found) -> State {
    match known.get(&found.id) {
        None => State::New,
        Some(record) if record.continued => State::Continued,
        Some(r) if (r.bytes, r.changed_at) == (found.bytes as i64, found.changed_at) => {
            State::Copied
        }
        Some(_) => State::Grown,
    }
}

impl Importer {
    /// Every chat of `tool` on this computer. Copies nothing.
    pub fn list(&self, tool: Tool) -> Result<Listing, StoreError> {
        let known = self.known(tool)?;
        let found = find(&self.places, tool);
        let some = found.chunks(found.len().div_ceil(HANDS).max(1));
        let looked: Vec<Result<Option<Listed>, Skipped>> = std::thread::scope(|scope| {
            let hands: Vec<_> = some
                .map(|some| {
                    let known = &known;
                    scope.spawn(move || some.iter().map(|f| look(tool, f, known)).collect())
                })
                .collect();
            let done = hands.into_iter().map(|h| h.join().unwrap_or_default());
            done.flat_map(|part: Vec<_>| part).collect()
        });
        let mut listing = Listing {
            undo: self.store.last_import(tool.name())?.map_or(0, |l| l.chats),
            ..Listing::default()
        };
        for one in looked {
            match one {
                Ok(chat) => listing.chats.extend(chat),
                Err(skipped) => listing.skipped.push(skipped),
            }
        }
        listing
            .chats
            .sort_by(|a, b| b.used_at.total_cmp(&a.used_at));
        Ok(listing)
    }
}

/// `None` for a file nobody spoke in, or a helper's run.
fn look(tool: Tool, found: &Found, known: &Known) -> Result<Option<Listed>, Skipped> {
    if let Some(why) = too_large(found) {
        return Err(Skipped::new(found, why));
    }
    let draft = peek(tool, found)
        .map_err(|e| Skipped::new(found, format!("the file can't be read ({e})")))?;
    if draft.helper {
        return Ok(None);
    }
    if draft.read == 0 && found.bytes > 0 {
        return Err(Skipped::new(found, DAMAGED.to_owned()));
    }
    Ok(draft.title().filter(|_| draft.has_words()).map(|title| {
        let started_at = draft.started_at.unwrap_or(found.changed_at);
        Listed {
            id: found.id.clone(),
            title,
            project: draft.cwd.clone(),
            started_at,
            used_at: draft.last_at,
            bytes: found.bytes,
            state: state(known, found),
        }
    }))
}
