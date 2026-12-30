//! Skills compiled into the binary (`include_str!`) — always available, no
//! install step. They ride the normal SKILL.md pipeline (same frontmatter
//! codec) and the library merges them UNDER the disk repository: a user skill
//! directory with the same name overrides the bundled copy entirely, its
//! supporting files included.

use crate::domain::entities::SkillRecord;
use crate::infra::frontmatter;

/// One supporting file: `(relative path, contents)`.
pub type BundledFile = (&'static str, &'static str);
/// One bundled skill: `(name, SKILL.md, supporting files)`.
pub type BundledSkill = (&'static str, &'static str, &'static [BundledFile]);

mod table;
pub use table::BUNDLED_RAW;

/// The bundled skills, parsed.
#[must_use]
pub fn bundled() -> Vec<SkillRecord> {
    parse(BUNDLED_RAW)
}

/// Parses a bundle table. A malformed asset is skipped with an error log
/// rather than failing the caller; the unit test keeps that path dead.
#[must_use]
pub fn parse(table: &[BundledSkill]) -> Vec<SkillRecord> {
    table
        .iter()
        .filter_map(|(name, raw, files)| match frontmatter::parse(raw) {
            Ok((mut meta, body)) => {
                meta.name = (*name).to_owned();
                Some(SkillRecord {
                    meta,
                    body,
                    files: files.iter().map(|(path, _)| (*path).to_owned()).collect(),
                })
            }
            Err(error) => {
                tracing::error!(skill = name, %error, "bundled skill failed to parse");
                None
            }
        })
        .collect()
}

/// A supporting file of a skill in `table`. Exact relative-path match only,
/// no normalisation: `../other/SKILL.md` and `./a.md` find nothing.
#[must_use]
pub fn lookup(table: &[BundledSkill], name: &str, relative: &str) -> Option<&'static str> {
    let (_, _, files) = table.iter().find(|(n, ..)| *n == name)?;
    files
        .iter()
        .find(|(path, _)| *path == relative)
        .map(|(_, text)| *text)
}

/// A supporting file of a compiled-in skill.
#[must_use]
pub fn bundled_file(name: &str, relative: &str) -> Option<&'static str> {
    lookup(BUNDLED_RAW, name, relative)
}

#[cfg(test)]
#[path = "tests/bundled.rs"]
mod tests;
