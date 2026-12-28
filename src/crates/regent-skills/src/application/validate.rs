//! The hardline standards a skill's name and description must meet.

use crate::domain::errors::SkillError;

pub(super) fn validate_name(name: &str) -> Result<(), SkillError> {
    let valid_chars = name
        .chars()
        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_');
    let valid_start = name
        .chars()
        .next()
        .is_some_and(|c| c.is_ascii_alphanumeric());
    if name.is_empty() || name.len() > 64 || !valid_chars || !valid_start {
        return Err(SkillError::Invalid {
            field: "name",
            reason: "must be 1-64 chars of [a-z0-9-_], starting alphanumeric".into(),
        });
    }
    Ok(())
}

pub(super) fn validate_description(description: &str) -> Result<(), SkillError> {
    // Hardline standard: ≤60 chars, ends with a period — long descriptions
    // bloat the index and dilute attention when many skills load.
    // Bytes, matching the index's own cap and the ceiling that sums it.
    let count = description.len();
    if description.trim().is_empty() || count > 60 || !description.trim_end().ends_with('.') {
        return Err(SkillError::Invalid {
            field: "description",
            reason: format!(
                "must be 1-60 bytes ending with a period (got {count}). Bytes, not characters: accented and non-Latin text costs 2-4 bytes each"
            ),
        });
    }
    Ok(())
}
