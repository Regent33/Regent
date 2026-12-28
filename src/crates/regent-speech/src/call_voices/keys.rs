//! More than one key per hosted voice: the secrets store's numbered slots
//! (`CARTESIA_API_KEY`, then `CARTESIA_API_KEY_2` up to `_8`).
//! `REGENT_CALL_TTS_KEY` names the slot tried first. With
//! `REGENT_CALL_TTS_KEY_SWITCH` on (the default), a key refused for being bad,
//! out of credit or limited hands the sentence to the next filled slot.

/// Slots per provider, as the secrets store numbers them.
pub const KEY_SLOTS: u8 = 8;

/// The env var for `slot`: slot 1 is the base name itself.
#[must_use]
pub fn slot_var(base: &str, slot: u8) -> String {
    if slot <= 1 {
        base.to_owned()
    } else {
        format!("{base}_{slot}")
    }
}

/// A slot number as written in settings: 1 to [`KEY_SLOTS`].
#[must_use]
pub fn parse_slot(text: &str) -> Option<u8> {
    text.trim()
        .parse()
        .ok()
        .filter(|n| (1..=KEY_SLOTS).contains(n))
}

/// Whether switching is on: anything but an explicit off.
#[must_use]
pub fn switch_on(setting: Option<&str>) -> bool {
    !setting.is_some_and(|s| {
        matches!(
            s.trim().to_ascii_lowercase().as_str(),
            "off" | "0" | "false" | "no"
        )
    })
}

/// The slots to try, in order: the chosen one, then (switching on) every
/// other filled one. A chosen slot that's empty (its key was removed) counts
/// as the first filled one, so the call keeps speaking.
#[must_use]
pub fn try_order(filled: &[u8], chosen: u8, switch: bool) -> Vec<u8> {
    let Some(&lowest) = filled.first() else {
        return Vec::new();
    };
    let start = if filled.contains(&chosen) {
        chosen
    } else {
        lowest
    };
    let mut order = vec![start];
    if switch {
        order.extend(filled.iter().copied().filter(|&s| s != start));
    }
    order
}

/// Refusals another key might not get: a bad or forbidden key, no credit, or
/// a limit on this key. Anything else (a wrong voice, an outage) would fail
/// the same way on every key.
#[must_use]
pub fn another_key_may_help(status: u16) -> bool {
    matches!(status, 401 | 402 | 403 | 429)
}
