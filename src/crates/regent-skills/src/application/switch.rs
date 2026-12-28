//! Switching a skill off and on again. One with a folder moves to the archive
//! and back. One that came with Regent is compiled in and has nothing to move,
//! so its state in the usage log is what says that it's off.

use super::library::{SkillLibrary, summary_of};
use crate::domain::entities::{SkillState, SkillSummary};
use crate::domain::errors::SkillError;
use std::collections::BTreeSet;

impl SkillLibrary {
    /// Archive (never delete). Pinned skills refuse.
    pub fn archive(&self, name: &str) -> Result<(), SkillError> {
        if self.repository.exists(name) {
            if self.repository.load(name)?.meta.pinned {
                return Err(SkillError::Pinned(name.to_owned()));
            }
            self.repository.archive(name)?;
        } else if !self.came_with_regent(name) {
            return Err(SkillError::NotFound(name.to_owned()));
        }
        self.mark(name, SkillState::Archived)
    }

    /// Restore an archived skill to the active set (inverse of `archive`).
    pub fn unarchive(&self, name: &str) -> Result<(), SkillError> {
        match self.repository.unarchive(name) {
            Err(SkillError::NotFound(_))
                if self.came_with_regent(name) && self.bundled_off().contains(name) => {}
            moved => moved?,
        }
        self.mark(name, SkillState::Active)
    }

    /// Level 0 index of the skills that are switched off, so a client can show
    /// them and offer to bring them back.
    pub fn list_archived(&self) -> Result<Vec<SkillSummary>, SkillError> {
        let mut off: Vec<SkillSummary> = self
            .repository
            .list_archived()?
            .iter()
            .map(summary_of)
            .collect();
        let bundled = self.bundled_off();
        for record in &self.bundled {
            let name = &record.meta.name;
            if bundled.contains(name)
                && !self.repository.exists(name)
                && !off.iter().any(|s| s.name == *name)
            {
                off.push(summary_of(record));
            }
        }
        Ok(off)
    }

    /// Whether the person switched this skill off.
    #[must_use]
    pub fn is_off(&self, name: &str) -> bool {
        !self.repository.exists(name)
            && self
                .list_archived()
                .is_ok_and(|off| off.iter().any(|s| s.name == name))
    }

    /// The skills that came with Regent and are switched off. An unreadable log
    /// means none: a skill too many beats a list that doesn't open.
    pub(super) fn bundled_off(&self) -> BTreeSet<String> {
        let usage = self.repository.load_usage().unwrap_or_default();
        let off = usage.skills.into_iter();
        off.filter(|(_, used)| used.state == SkillState::Archived)
            .map(|(name, _)| name)
            .collect()
    }

    fn came_with_regent(&self, name: &str) -> bool {
        self.bundled.iter().any(|record| record.meta.name == name)
    }

    fn mark(&self, name: &str, state: SkillState) -> Result<(), SkillError> {
        let mut usage = self.repository.load_usage()?;
        usage.touch(name, (self.now)(), |used| used.state = state);
        self.repository.save_usage(&usage)
    }
}
