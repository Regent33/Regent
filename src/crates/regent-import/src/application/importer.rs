//! Copies chats into Regent's own store, and takes a copy back.

use super::listing::{Known, State, state};
use super::read::whole;
use crate::domain::draft::Chat;
use crate::domain::tool::Tool;
use crate::infra::find::{Found, find};
use crate::infra::places::Places;
use regent_store::{ImportOutcome, ImportedChat, Store, StoreError, UndoneImport, now_epoch};
use serde::Serialize;
use std::collections::HashSet;
use std::sync::Arc;

/// One transaction holds this much at most, so a chat that is being written
/// meanwhile never waits long.
const BATCH_CHATS: usize = 25;
const BATCH_LETTERS: usize = 2 * 1024 * 1024;

/// Which chats to copy: these ids, or with `None` all of them.
pub type Pick = Option<HashSet<String>>;

/// A file that couldn't be copied, and why.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Skipped {
    pub file: String,
    pub why: String,
}

impl Skipped {
    pub(super) fn new(found: &Found, why: String) -> Self {
        let file = found.path.file_name().unwrap_or_default();
        Self {
            file: file.to_string_lossy().into_owned(),
            why,
        }
    }
}

#[derive(Debug, Default, PartialEq, Serialize)]
pub struct Report {
    pub added: usize,
    pub updated: usize,
    /// Here already, unchanged.
    pub already: usize,
    /// Left alone: continued in Regent.
    pub continued: usize,
    pub skipped: Vec<Skipped>,
}

impl Report {
    fn count(&mut self, outcome: ImportOutcome) {
        *match outcome {
            ImportOutcome::Added => &mut self.added,
            ImportOutcome::Updated => &mut self.updated,
            ImportOutcome::Continued => &mut self.continued,
        } += 1;
    }
}

#[derive(Clone)]
pub struct Importer {
    pub(super) places: Places,
    pub(super) store: Arc<Store>,
}

impl Importer {
    #[must_use]
    pub fn new(places: Places, store: Arc<Store>) -> Self {
        Self { places, store }
    }

    pub(super) fn known(&self, tool: Tool) -> Result<Known, StoreError> {
        let records = self.store.imported_chats(tool.name())?;
        let by_id = records.into_iter().map(|r| (r.foreign_id.clone(), r));
        Ok(by_id.collect())
    }

    /// Copies what `pick` names and isn't here yet. `progress` hears how many
    /// of how many files are done. The files themselves are only read.
    pub fn copy(
        &self,
        tool: Tool,
        pick: &Pick,
        progress: &dyn Fn(usize, usize),
    ) -> Result<Report, StoreError> {
        let known = self.known(tool)?;
        let run = now_epoch();
        let mut found = find(&self.places, tool);
        found.retain(|f| pick.as_ref().is_none_or(|ids| ids.contains(&f.id)));
        let mut report = Report::default();
        let mut batch = Vec::new();
        let mut letters = 0;
        for (done, file) in found.iter().enumerate() {
            progress(done, found.len());
            match state(&known, file) {
                State::Copied => report.already += 1,
                State::Continued => report.continued += 1,
                State::New | State::Grown => match whole(tool, file) {
                    Ok(Some(chat)) => {
                        letters += chat.messages.iter().map(|m| m.1.len()).sum::<usize>();
                        batch.push(self.ready(file, chat));
                    }
                    Ok(None) => {}
                    Err(why) => report.skipped.push(Skipped::new(file, why)),
                },
            }
            if batch.len() >= BATCH_CHATS || letters >= BATCH_LETTERS {
                self.save(tool, run, &mut batch, &mut report)?;
                letters = 0;
            }
        }
        self.save(tool, run, &mut batch, &mut report)?;
        progress(found.len(), found.len());
        Ok(report)
    }

    /// Takes the newest import from `tool` back, except for chats somebody went
    /// on with in Regent.
    pub fn undo(&self, tool: Tool) -> Result<UndoneImport, StoreError> {
        self.store.undo_import(tool.name())
    }

    fn save(
        &self,
        tool: Tool,
        run: f64,
        batch: &mut Vec<ImportedChat>,
        report: &mut Report,
    ) -> Result<(), StoreError> {
        for outcome in self.store.import_chats(tool.name(), run, batch)? {
            report.count(outcome);
        }
        batch.clear();
        Ok(())
    }

    fn ready(&self, file: &Found, chat: Chat) -> ImportedChat {
        ImportedChat {
            foreign_id: file.id.clone(),
            bytes: file.bytes as i64,
            changed_at: file.changed_at,
            title: chat.title,
            workspace: chat.cwd.as_deref().and_then(|c| self.places.workspace(c)),
            project: chat.cwd,
            started_at: chat.started_at,
            messages: chat.messages,
        }
    }
}
