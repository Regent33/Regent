//! `ProviderKind` now lives in `regent-providers` (the gateway builds from
//! the same table); re-exported here so every `crate::domain::config` path
//! and the unit tests keep working.

pub use regent_providers::provider_kind::{MAX_KEY_SLOTS, ProviderKind};

#[cfg(test)]
#[path = "provider_kind_tests.rs"]
mod tests;
