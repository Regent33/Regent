//! Hold to talk: left Ctrl + left Alt held, and nothing else, for a moment.
//! Pure: the keyboard hook feeds it real (not injected) key events and a
//! timer ticks it; it says when to listen, send, or drop what was heard.

use std::time::{Duration, Instant};

pub const LEFT_CTRL: u32 = 0xA2;
pub const LEFT_ALT: u32 = 0xA4;
/// Stops Regent anywhere (its speech and its widget) from any app.
pub const ESCAPE: u32 = 0x1B;
/// Ctrl + Alt + Space: type the question instead of saying it.
pub const SPACE: u32 = 0x20;
/// Long enough that a Ctrl+Alt shortcut (Ctrl+Alt+T) has pressed its third
/// key first; short enough to feel instant.
pub const ARM: Duration = Duration::from_millis(250);
/// Held modifiers that make it someone else's chord, whenever they went
/// down: both Shifts (Ctrl+Alt+Shift+Esc is the computer-use stop), right
/// Ctrl, right Alt (AltGr) and both Windows keys.
const BLOCKERS: [u32; 6] = [0xA0, 0xA1, 0xA3, 0xA5, 0x5B, 0x5C];

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Cue {
    /// The chord went down: record already, unseen, it may become a question.
    Ready,
    /// It didn't: forget what was recorded.
    Unready,
    /// Start listening (and showing the pill).
    Listen,
    /// The chord was let go: send what was heard.
    Send,
    /// Another key came in: it was a shortcut after all; drop it.
    Cancel,
    /// Esc while not holding: stop talking and clear the widget.
    Dismiss,
    /// Space while the chord is held: open the pill as a box to type in.
    Type,
    /// "Hey Regent" was heard (never from the keys): open as Listen does.
    Wake,
}

#[derive(Default)]
pub struct Hold {
    ctrl: bool,
    alt: bool,
    /// Another key went down while Ctrl or Alt was held: the chord is
    /// someone else's until both are let go.
    other: bool,
    /// One bit per [`BLOCKERS`] key currently held.
    blockers: u8,
    armed_at: Option<Instant>,
    listening: bool,
}

impl Hold {
    /// A real key going down or up. Only left Ctrl and left Alt make the
    /// chord: right Alt is what AltGr sends, so it counts as another key.
    pub fn key(&mut self, vk: u32, down: bool, now: Instant) -> Option<Cue> {
        let was_listening = self.listening;
        // Ctrl + Alt + Space, nothing else held: type instead (W1 step 3),
        // whether or not listening had started. The rest of this hold is
        // then nobody's question.
        if vk == SPACE && down && self.ctrl && self.alt && self.blockers == 0 && !self.other {
            self.other = true;
            self.listening = false;
            self.armed_at = None;
            return Some(Cue::Type);
        }
        match vk {
            LEFT_CTRL => self.ctrl = down,
            LEFT_ALT => self.alt = down,
            _ => {
                if let Some(i) = BLOCKERS.iter().position(|b| *b == vk) {
                    self.blockers = if down {
                        self.blockers | 1 << i
                    } else {
                        self.blockers & !(1 << i)
                    };
                }
                self.other |= down;
            }
        }
        let cue = if self.listening {
            if !(self.ctrl && self.alt) {
                Some(Cue::Send)
            } else if self.other {
                Some(Cue::Cancel)
            } else {
                None
            }
        } else {
            None
        };
        if cue.is_some() {
            self.listening = false;
        }
        if !self.ctrl && !self.alt {
            self.other = false; // fully let go: a clean slate
        }
        let was_armed = self.armed_at.is_some();
        let chord = self.ctrl && self.alt && !self.other && self.blockers == 0 && !self.listening;
        self.armed_at = if chord && cue.is_none() {
            self.armed_at.or(Some(now))
        } else {
            None
        };
        if cue.is_none() && down && vk == ESCAPE && !was_listening {
            return Some(Cue::Dismiss);
        }
        cue.or(match (was_armed, self.armed_at.is_some()) {
            (false, true) => Some(Cue::Ready),
            (true, false) => Some(Cue::Unready),
            _ => None,
        })
    }

    /// On a timer: starts listening once the chord has been held for [`ARM`].
    pub fn tick(&mut self, now: Instant) -> Option<Cue> {
        self.armed_at.filter(|t| now.duration_since(*t) >= ARM)?;
        self.armed_at = None;
        self.listening = true;
        Some(Cue::Listen)
    }
}

#[cfg(test)]
#[path = "tests/hold.rs"]
mod tests;
