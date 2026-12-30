//! The human is superior: a host-side watcher that (1) notices when a real
//! person touches the keyboard or mouse while the agent is acting, and (2)
//! offers a global emergency stop, **Ctrl+Alt+Shift+Esc**.
//!
//! Windows: one thread installs `WH_KEYBOARD_LL` + `WH_MOUSE_LL` hooks and a
//! `RegisterHotKey` chord, then runs a message loop for life. Everything the
//! agent injects (`SendInput` / `keybd_event` / `mouse_event`, which is what
//! `SendKeys` and the PowerShell backend use) carries the `*_INJECTED` flag,
//! so an unflagged key-down or button event is a human. Moving the mouse,
//! scrolling, and pressing only Ctrl, Alt, Shift or a volume key take nothing
//! back: that is someone watching, or talking to Regent on Ctrl + Alt. Neither
//! hook nor hotkey fires while an elevated window or the secure desktop is up
//! (UIPI) — known, accepted.
//!
//! Other platforms: every function is a no-op that reports "no human input"
//! and "not halted", so callers need no `cfg`.
//!
//! State is process-global on purpose: there is one keyboard, and the e-stop
//! must outrank every session.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// Epoch millis of the last non-injected human input event (0 = never).
static LAST_HUMAN_MS: AtomicU64 = AtomicU64::new(0);
/// The same for Ctrl, Alt or Shift alone: it cuts an action short, since the
/// two would mix, but takes nothing back.
static LAST_HELD_MS: AtomicU64 = AtomicU64::new(0);
/// Where the person last pressed the left button (x and y, 32 bits each), and
/// when. The time is written last.
static CLICK_AT: AtomicU64 = AtomicU64::new(0);
static CLICK_MS: AtomicU64 = AtomicU64::new(0);
/// Latched by the e-stop; cleared only by [`rearm`] (a new user turn).
static HALTED: AtomicBool = AtomicBool::new(false);
/// When the user last asked Regent something (epoch millis).
static ASKED_MS: AtomicU64 = AtomicU64::new(0);
/// Up to when their input was for Regent: a request, or a card's answer.
static MEANT_MS: AtomicU64 = AtomicU64::new(0);
static ESTOP: OnceLock<tokio::sync::Notify> = OnceLock::new();

fn estop_notify() -> &'static tokio::sync::Notify {
    ESTOP.get_or_init(tokio::sync::Notify::new)
}

/// Epoch millis now.
pub fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as u64)
}

/// When the last real human input happened (epoch millis; 0 = never seen).
pub fn last_human_input_ms() -> u64 {
    LAST_HUMAN_MS.load(Ordering::Relaxed)
}

/// Record a human input event. The hook thread calls this; tests call it to
/// simulate a person reaching for the keyboard.
pub fn note_human_input() {
    LAST_HUMAN_MS.store(now_ms(), Ordering::Relaxed);
}

/// Record that a person pressed Ctrl, Alt or Shift.
pub fn note_held_key() {
    LAST_HELD_MS.store(now_ms(), Ordering::Relaxed);
}

/// Record where a person pressed the left button, in physical pixels.
pub fn note_click(x: i32, y: i32) {
    let at = (u64::from(x.cast_unsigned()) << 32) | u64::from(y.cast_unsigned());
    CLICK_AT.store(at, Ordering::Release);
    CLICK_MS.store(now_ms(), Ordering::Release);
}

/// The last place a person clicked after `since_ms`.
pub fn click_after(since_ms: u64) -> Option<(i32, i32)> {
    if CLICK_MS.load(Ordering::Acquire) <= since_ms {
        return None;
    }
    let at = CLICK_AT.load(Ordering::Acquire);
    Some((((at >> 32) as u32).cast_signed(), (at as u32).cast_signed()))
}

/// Resolves once a human input event is recorded after `since_ms`. Polled,
/// not signalled: the recorder is a plain atomic written from a raw hook
/// callback, where anything heavier is a liability.
/// ponytail: 50ms poll — a chunk of typing is longer than that anyway.
pub async fn wait_for_human_input(since_ms: u64) {
    loop {
        if last_touch_ms() > since_ms {
            return;
        }
        tokio::time::sleep(LOOK_EVERY).await;
    }
}

const LOOK_EVERY: Duration = Duration::from_millis(50);

fn last_touch_ms() -> u64 {
    last_human_input_ms().max(LAST_HELD_MS.load(Ordering::Relaxed))
}

/// Waits until the person's hands have been off the computer for `quiet`.
/// `false`: they were still busy after `most`.
pub async fn hands_off(quiet: Duration, most: Duration) -> bool {
    let until = tokio::time::Instant::now() + most;
    loop {
        let off = now_ms().saturating_sub(last_touch_ms());
        if !holding() && off >= quiet.as_millis() as u64 {
            return true;
        }
        if tokio::time::Instant::now() >= until {
            return false;
        }
        tokio::time::sleep(LOOK_EVERY).await;
    }
}

/// Whether Ctrl, Alt or Shift is down now: a click would become another one.
pub fn holding() -> bool {
    #[cfg(windows)]
    if !cfg!(test) {
        return windows::holding();
    }
    false
}

/// `true` while the emergency stop is latched.
pub fn halted() -> bool {
    HALTED.load(Ordering::Relaxed)
}

/// Latch the emergency stop and wake whoever is waiting to cancel turns.
pub fn estop() {
    HALTED.store(true, Ordering::Relaxed);
    estop_notify().notify_one();
}

/// Clear the latch. Called when the user sends a new message — a deliberate
/// act, unlike a second (panicked) press of the chord, which must not re-arm.
pub fn rearm() {
    HALTED.store(false, Ordering::Relaxed);
    ASKED_MS.store(now_ms(), Ordering::Relaxed);
    meant_for_regent();
}

/// The keys and clicks up to now answered Regent. They take nothing back.
pub fn meant_for_regent() {
    MEANT_MS.store(now_ms(), Ordering::Relaxed);
}

/// Whether the user has taken the computer back since Regent acted at
/// `acted_ms`, in the request it is working on now.
pub fn took_over_since(acted_ms: u64) -> bool {
    acted_ms >= ASKED_MS.load(Ordering::Relaxed)
        && last_human_input_ms() > acted_ms.max(MEANT_MS.load(Ordering::Relaxed))
}

/// Whether the user has asked for something new after `ms`.
pub fn asked_since(ms: u64) -> bool {
    ASKED_MS.load(Ordering::Relaxed) > ms
}

/// Resolves each time the e-stop fires (a permit is kept if nobody waits).
pub async fn estop_notified() {
    estop_notify().notified().await;
}

/// The chord, for messages to the user and the model.
pub const ESTOP_CHORD: &str = "Ctrl+Alt+Shift+Esc";

/// Start the watcher thread once. Idempotent; a no-op off Windows.
pub fn start() {
    static STARTED: OnceLock<()> = OnceLock::new();
    STARTED.get_or_init(|| {
        // A unit test plays the person itself: whoever is at this computer
        // while it runs must not fail it.
        #[cfg(windows)]
        if !cfg!(test) {
            windows::spawn();
        }
    });
}

#[cfg(windows)]
#[path = "human_windows.rs"]
mod windows;

// Both tests inject events into the same process-wide keyboard watcher.
#[cfg(test)]
pub(super) static TEST_INPUT: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

#[cfg(test)]
#[path = "tests/human.rs"]
mod tests;
