//! Library use cases over the [`SkillRepository`] contract: progressive
//! disclosure (list → view → file), agent-driven create/patch, archive,
//! and the stable-tier prompt index. All telemetry flows through here.

use super::validate::{validate_description, validate_name};
use crate::domain::contracts::SkillRepository;
use crate::domain::entities::{SkillMeta, SkillRecord, SkillSummary};
use crate::domain::errors::SkillError;
use crate::infra::bundled::{BUNDLED_RAW, BundledSkill, lookup};
use std::sync::Arc;

/// Index lines rendered before the MRU cap kicks in (SPL §3.4). Chosen so
/// the bundled skills and a first one of your own render in full; only growth past this pays
/// the "…and K more" line.
///
/// Public because the index is a Tier-1 prompt segment and the deacon's
/// Tier-1 ceiling is the sum of its stores' worst cases: this and
/// [`SKILLS_INDEX_HOOK_BYTES`] ARE the index's worst case, so the deacon
/// derives its share from them instead of copying a number that then drifts.
pub const SKILLS_INDEX_MAX: usize = 34;

/// Description BYTES kept per index line before the hook is elided. The full
/// description still arrives with the body via `skill_view`, so this is a
/// display cap, not a loss.
///
/// Bytes because the deacon's Tier-1 ceiling sums this store's worst case with
/// persona's and graph memory's, and that ceiling measures bytes. A char cap
/// here let a non-Latin index render at up to three times its reserved share
/// and silently evict the memory block.
pub const SKILLS_INDEX_HOOK_BYTES: usize = 140;

pub struct SkillLibrary {
    pub(super) repository: Arc<dyn SkillRepository>,
    /// Compiled-in skills (see `infra::bundled`). Disk wins on name collision —
    /// a user directory named like a bundled skill overrides it entirely.
    pub(super) bundled: Vec<SkillRecord>,
    /// The table `bundled` was parsed from; its supporting files live here.
    pub(super) table: &'static [BundledSkill],
    pub(super) now: fn() -> f64,
}

fn epoch_now() -> f64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0)
}

/// A row for a skill that nobody learned here: it came with Regent, or it is
/// switched off.
pub(super) fn summary_of(record: &SkillRecord) -> SkillSummary {
    SkillSummary {
        name: record.meta.name.clone(),
        description: record.meta.description.clone(),
        tags: record.meta.tags.clone(),
        curatable: record.meta.is_curatable(),
        learned_at: None,
    }
}

impl SkillLibrary {
    #[must_use]
    pub fn new(repository: Arc<dyn SkillRepository>) -> Self {
        Self {
            repository,
            bundled: crate::infra::bundled::bundled(),
            table: BUNDLED_RAW,
            now: epoch_now,
        }
    }

    /// Test seam: inject a deterministic clock.
    #[must_use]
    pub fn with_clock(mut self, now: fn() -> f64) -> Self {
        self.now = now;
        self
    }

    /// Test seam: swap the compiled-in table for a fixture.
    #[must_use]
    pub fn with_bundled(mut self, table: &'static [BundledSkill]) -> Self {
        self.bundled = crate::infra::bundled::parse(table);
        self.table = table;
        self
    }

    #[must_use]
    pub fn repository(&self) -> &Arc<dyn SkillRepository> {
        &self.repository
    }

    /// Level 0: name + description index — disk skills plus the bundled ones
    /// not shadowed by a same-named disk directory.
    pub fn list(&self) -> Result<Vec<SkillSummary>, SkillError> {
        let mut summaries = Vec::new();
        for name in self.repository.list_names()? {
            match self.repository.load(&name) {
                Ok(record) => summaries.push(SkillSummary {
                    curatable: record.meta.is_curatable(),
                    learned_at: (record.meta.created_by == "agent")
                        .then(|| self.repository.added_at(&name))
                        .flatten(),
                    name: record.meta.name,
                    description: record.meta.description,
                    tags: record.meta.tags,
                }),
                Err(error) => tracing::warn!(skill = name, %error, "skipping unreadable skill"),
            }
        }
        let off = self.bundled_off();
        for record in &self.bundled {
            let name = &record.meta.name;
            if !off.contains(name) && !summaries.iter().any(|s| s.name == *name) {
                summaries.push(summary_of(record));
            }
        }
        summaries.sort_by(|a, b| a.name.cmp(&b.name));
        Ok(summaries)
    }

    /// Level 1: full skill content. Counts as a view. Disk wins; a bundled
    /// skill answers only when no disk skill shadows it.
    pub fn view(&self, name: &str) -> Result<SkillRecord, SkillError> {
        let record = match self.repository.load(name) {
            Ok(record) => record,
            Err(SkillError::NotFound(_)) => self
                .bundled
                .iter()
                .find(|r| r.meta.name == name)
                .cloned()
                .ok_or_else(|| SkillError::NotFound(name.to_owned()))?,
            Err(error) => return Err(error),
        };
        // A count that can't be saved is no reason to hide the skill.
        let _ = self.record_activity(name, |r| r.view_count += 1);
        Ok(record)
    }

    /// Level 2: one reference file inside the skill. Mirrors `view`: a disk
    /// skill (and only its files) wins; a bundled skill answers only when no
    /// disk skill shadows it.
    pub fn view_file(&self, name: &str, relative: &str) -> Result<String, SkillError> {
        let content = match self.repository.load(name) {
            Ok(_) => self.repository.read_file(name, relative)?,
            Err(SkillError::NotFound(_)) => self.bundled_file(name, relative)?,
            Err(error) => return Err(error),
        };
        // A count that can't be saved is no reason to hide the skill.
        let _ = self.record_activity(name, |r| r.view_count += 1);
        Ok(content)
    }

    fn bundled_file(&self, name: &str, relative: &str) -> Result<String, SkillError> {
        if relative.starts_with('/') || relative.contains("..") || relative.contains('\\') {
            return Err(SkillError::PathEscape(relative.to_owned()));
        }
        lookup(self.table, name, relative)
            .map(str::to_owned)
            .ok_or_else(|| SkillError::NotFound(format!("{name}/{relative}")))
    }

    /// Creates a new skill (agent provenance by default for tool-driven
    /// creation). Enforces the hardline naming/description standards.
    pub fn create(
        &self,
        name: &str,
        description: &str,
        body: &str,
        created_by: &str,
    ) -> Result<(), SkillError> {
        validate_name(name)?;
        validate_description(description)?;
        if self.repository.exists(name) {
            return Err(SkillError::AlreadyExists(name.to_owned()));
        }
        let meta = SkillMeta::new(name, description, created_by);
        self.repository.save(&meta, body)?;
        self.record_activity(name, |_| {})?;
        Ok(())
    }

    /// Replaces exactly one occurrence of `old_text` in the body.
    pub fn patch(&self, name: &str, old_text: &str, new_text: &str) -> Result<(), SkillError> {
        let record = self.repository.load(name)?;
        if record.body.matches(old_text).count() != 1 {
            return Err(SkillError::PatchMismatch(old_text.to_owned()));
        }
        let body = record.body.replacen(old_text, new_text, 1);
        self.repository.save(&record.meta, &body)?;
        self.record_activity(name, |r| r.patch_count += 1)?;
        Ok(())
    }

    /// Marks a slash-command / workflow invocation.
    pub fn record_use(&self, name: &str) -> Result<(), SkillError> {
        self.record_activity(name, |r| r.use_count += 1)
    }
}
