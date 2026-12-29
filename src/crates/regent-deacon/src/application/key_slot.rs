//! Which of a provider's keys answers. A setting may name one ("key 2"). Once
//! that key was deleted, everything that named it stopped, with a new key
//! right beside it (2026-12-26): the same service's next key takes over then.
//! Never another service's.

use regent_providers::MAX_KEY_SLOTS;

/// `OPENROUTER_API_KEY`, `OPENROUTER_API_KEY_2`, …
pub(crate) fn var(base: &str, slot: Option<u8>) -> String {
    match slot {
        Some(n) if n >= 2 => format!("{base}_{n}"),
        _ => base.to_owned(),
    }
}

/// The slot to use where `named` is asked for.
pub(crate) fn in_use(base: &str, named: Option<u8>) -> Option<u8> {
    let has = |slot: Option<u8>| {
        let var = var(base, slot);
        // A key that is there but locked is the owner's to unlock, not ours to
        // go around.
        std::env::var(&var).is_ok_and(|key| !key.trim().is_empty())
            || regent_kernel::key_lock::why_not_opened(&var).is_some()
    };
    if has(named) {
        return named;
    }
    let other = (1..=MAX_KEY_SLOTS as u8).map(Some).find(|slot| has(*slot));
    other.unwrap_or(named)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_deleted_key_hands_over_to_the_next_one_of_the_same_service() {
        let set = |var: &str| unsafe { std::env::set_var(var, "k") };
        let base = "KEY_SLOT_TEST_A";
        assert_eq!(in_use(base, Some(2)), Some(2), "none at all: say which");
        set(base);
        assert_eq!(in_use(base, Some(2)), Some(1));
        set("KEY_SLOT_TEST_A_2");
        assert_eq!(in_use(base, Some(2)), Some(2));
        assert_eq!(in_use(base, None), None);
        // Only the second is left.
        unsafe { std::env::remove_var(base) };
        assert_eq!(in_use(base, None), Some(2));
        assert_eq!(var(base, in_use(base, None)), "KEY_SLOT_TEST_A_2");
    }
}
