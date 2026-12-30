//! The token in use, and whether it still is one.

use super::now;
use super::saved::Grant;
use std::time::SystemTime;

pub(super) struct Pass {
    pub grant: Grant,
    /// `Keep::changed` of its sign-in.
    pub of: Option<SystemTime>,
}

/// Good for another minute, and not the one that was just refused.
pub(super) fn works(grant: &Grant, refused: Option<&str>) -> bool {
    grant.until > now() + 60 && refused.is_none_or(|refused| refused != grant.access)
}
