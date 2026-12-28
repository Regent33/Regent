//! A mouse or keyboard action as the events that make it up. Pure, so it is
//! tested on every OS; `input` sends them.

use super::contract::{Action, Button, ClickKind};
use super::keys;
use super::trace::trace;
use crate::domain::strokes::strokes;
use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Event {
    /// Physical screen pixels.
    Move {
        x: i32,
        y: i32,
    },
    Button {
        button: Button,
        down: bool,
    },
    /// Notches: positive scrolls up, or right when `across`.
    Wheel {
        across: bool,
        notches: i32,
    },
    Key {
        vk: u8,
        down: bool,
    },
    /// One UTF-16 unit of typed text, whatever the keyboard layout.
    Unit {
        unit: u16,
        down: bool,
    },
}

impl Event {
    /// What lets go of whatever this pressed.
    pub(super) fn release(self) -> Option<Self> {
        match self {
            Self::Button { button, down: true } => Some(Self::Button {
                button,
                down: false,
            }),
            Self::Key { vk, down: true } => Some(Self::Key { vk, down: false }),
            Self::Unit { unit, down: true } => Some(Self::Unit { unit, down: false }),
            _ => None,
        }
    }
}

/// Keeps in `up` what lets go of everything still pressed after `event`. A
/// key that repeats is let go once.
pub(super) fn track(up: &mut Vec<Event>, event: Event) {
    let release = event.release();
    up.retain(|one| *one != event && Some(*one) != release);
    up.extend(release);
}

/// Characters per batch of typing. The foreground is checked between batches:
/// the moment another window comes forward (the user took the keyboard) typing
/// stops instead of following them from app to app, as one 3.6k-character
/// send once did, into Google Docs, then Brave's tabs, then Regent's own chat.
pub(super) const TYPE_CHUNK: usize = 40;
/// Between two batches of typing, so a slow app keeps up and a stop is a stop:
/// about 1,300 characters a second.
const TYPE_GAP: Duration = Duration::from_millis(30);
/// Between the events of a Windows-key shortcut. Back to back, the hold does
/// not register before the key and Windows drops it (measured, `win+r`).
const WIN_GAP: Duration = Duration::from_millis(40);
/// Between the steps of a drag: an app starts one only after it sees the mouse
/// move while held. Windows' timers stretch it to about 16 ms.
const DRAG_GAP: Duration = Duration::from_millis(10);
const DRAG_STEPS: i32 = 6;
/// A key that is held repeats, as a real one does: how often, and from when.
const REPEAT: Duration = Duration::from_millis(50);
const REPEATS_FROM: Duration = Duration::from_millis(400);
/// Presses of a volume key at a time: 10 %.
const VOLUME_STEPS: usize = 5;

/// Events that go out together, and the pause before the next lot.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Plan {
    pub(super) batches: Vec<Vec<Event>>,
    pub(super) gap: Duration,
}

/// The events of a mouse or keyboard action; `middle` is where a scroll with
/// no place of its own happens, `home` where the user's mouse is.
pub(super) fn plan(
    action: &Action,
    middle: (i32, i32),
    home: Option<(i32, i32)>,
) -> Result<Plan, String> {
    let once = |events| Plan {
        batches: vec![events],
        gap: Duration::ZERO,
    };
    let back = home.map(|(x, y)| Event::Move { x, y });
    Ok(match action {
        Action::Click { x, y, kind } => {
            let mut events = vec![Event::Move { x: *x, y: *y }];
            if kind.times == 0 {
                // To hover is to stay.
                return Ok(once(events));
            }
            let button = |down| Event::Button {
                button: kind.button,
                down,
            };
            let (hold, let_go) = held(kind);
            events.extend(hold);
            for _ in 1..kind.times {
                events.extend([button(true), button(false)]);
            }
            events.push(button(true));
            let mut last = vec![button(false)];
            last.extend(let_go);
            last.extend(back);
            if kind.hold_ms > 0 {
                return Ok(Plan {
                    batches: vec![events, last],
                    gap: Duration::from_millis(kind.hold_ms.into()),
                });
            }
            events.extend(last);
            once(events)
        }
        Action::Scroll {
            at,
            across,
            notches,
        } => {
            let (x, y) = at.unwrap_or(middle);
            let step = Event::Wheel {
                across: *across,
                notches: notches.signum(),
            };
            let mut events = vec![Event::Move { x, y }];
            events.extend(vec![step; notches.unsigned_abs() as usize]);
            events.extend(back);
            once(events)
        }
        Action::Drag { from, to, kind } => {
            let button = |down| Event::Button {
                button: kind.button,
                down,
            };
            let (hold, let_go) = held(kind);
            let mut start = vec![Event::Move {
                x: from.0,
                y: from.1,
            }];
            start.extend(hold);
            start.push(button(true));
            let mut batches = vec![start];
            batches.extend((1..=DRAG_STEPS).map(|i| {
                let along = |a: i32, b: i32| a + (b - a) * i / DRAG_STEPS;
                vec![Event::Move {
                    x: along(from.0, to.0),
                    y: along(from.1, to.1),
                }]
            }));
            batches.push([vec![button(false)], let_go].concat());
            Plan {
                batches,
                gap: DRAG_GAP,
            }
        }
        Action::Trace { lines, kind } => Plan {
            batches: trace(&strokes(lines)?, kind),
            gap: DRAG_GAP,
        },
        Action::Type { text, .. } => {
            let chars: Vec<char> = text.replace("\r\n", "\n").chars().collect();
            let batches = chars
                .chunks(TYPE_CHUNK)
                .map(|chunk| chunk.iter().flat_map(|c| typed(*c)).collect())
                .collect();
            Plan {
                batches,
                gap: TYPE_GAP,
            }
        }
        Action::Key { combo, hold_ms } => {
            let (modifiers, key) = keys::parse(combo)?;
            let press = |down| move |vk: &u8| Event::Key { vk: *vk, down };
            if *hold_ms > 0 {
                let hold = Duration::from_millis((*hold_ms).into());
                let all: Vec<u8> = modifiers.into_iter().chain([key]).collect();
                let steps = hold.div_duration_f32(REPEAT).ceil().max(1.0) as u32;
                let mut batches: Vec<Vec<Event>> = vec![all.iter().map(press(true)).collect()];
                batches.extend((1..steps).map(|step| match REPEAT * step >= REPEATS_FROM {
                    true => vec![press(true)(&key)],
                    false => Vec::new(),
                }));
                batches.push(all.iter().rev().map(press(false)).collect());
                return Ok(Plan {
                    batches,
                    gap: hold / steps,
                });
            }
            let mut events: Vec<Event> = modifiers.iter().map(press(true)).collect();
            events.extend([true, false].map(|down| Event::Key { vk: key, down }));
            events.extend(modifiers.iter().rev().map(press(false)));
            // One press moves the volume by 2 %, which nobody hears.
            if keys::volume(key) {
                events = events.repeat(VOLUME_STEPS);
            }
            if key == keys::WIN || modifiers.contains(&keys::WIN) {
                Plan {
                    batches: events.into_iter().map(|e| vec![e]).collect(),
                    gap: WIN_GAP,
                }
            } else {
                once(events)
            }
        }
        other => return Err(format!("{} is not mouse or keyboard input", other.label())),
    })
}

/// Pressing the keys held during a click, and letting go of them.
pub(super) fn held(kind: &ClickKind) -> (Vec<Event>, Vec<Event>) {
    let key = |down| move |vk| Event::Key { vk, down };
    let hold = kind.keys().map(key(true)).collect();
    (hold, kind.keys().rev().map(key(false)).collect())
}

/// Enter and Tab are keys; everything else is typed as the character itself.
pub(super) fn typed(c: char) -> Vec<Event> {
    let both = |event: fn(u16, bool) -> Event, code: u16| [event(code, true), event(code, false)];
    let key = |vk, down| Event::Key { vk: vk as u8, down };
    match c {
        '\n' | '\r' => both(key, 0x0D).into(),
        '\t' => both(key, 0x09).into(),
        c => c
            .encode_utf16(&mut [0; 2])
            .iter()
            .flat_map(|unit| both(|unit, down| Event::Unit { unit, down }, *unit))
            .collect(),
    }
}

#[cfg(test)]
#[path = "tests/plan_more.rs"]
mod more_tests;
#[cfg(test)]
#[path = "tests/plan.rs"]
mod tests;
