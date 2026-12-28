//! Keeps fenced code out of the *spoken* stream while the full reply still
//! reaches the client. The model may append a ```present block (a diagram
//! spec) at the end of a butler reply; that JSON must never be synthesized to
//! audio, but the client still needs it verbatim to render the diagram.
//!
//! Deltas arrive token-by-token, so a ``` marker can straddle two deltas — a
//! trailing run of 1–2 backticks is *carried* until the next delta decides
//! whether it completes a fence. `strip_markdown` only drops COMPLETE fences,
//! so a fence spanning sentences/deltas would otherwise leak to TTS; this gate
//! removes fenced spans as they stream, before the sentence splitter sees them.

use std::time::Duration;

/// Where the stream is, as to a ``` fence.
#[derive(Default, PartialEq)]
enum Fence {
    #[default]
    Out,
    /// Just opened: the label so far. A diagram label, then `{`, is a spec.
    Label(String),
    /// Following the spec's object.
    Spec,
    /// The object is whole: the closing fence comes next, or was forgotten.
    After,
    /// Any other code, silent to its end.
    Code,
}

/// Streaming fence filter. Feed each brain delta through [`FenceGate::push`];
/// only the speakable portion (text outside ``` fences) comes back out.
#[derive(Default)]
pub struct FenceGate {
    fence: Fence,
    /// The words began before the block was closed: its fence may still come.
    owed: bool,
    /// Count of trailing backticks (1–2) not yet resolved into a ``` marker.
    carry: usize,
    /// Did the delta just fed close a fence? See [`FenceGate::closed_fence`].
    closed: bool,
    /// Has any speakable text been seen this turn? Only while this is false can
    /// a bare `{` open the unfenced-spec path below.
    spoke: bool,
    /// Brace depth of a bare leading spec object; 0 = not in one.
    depth: usize,
    in_string: bool,
    escaped: bool,
    /// Chars consumed by the bare object, for the runaway bound.
    eaten: usize,
    /// When the unfinished spec was last worth sending.
    sent: Duration,
}

/// A diagram spec is a few hundred bytes. If a bare `{` has not balanced by
/// this much, it was not a spec and the gate stops swallowing — otherwise one
/// stray brace would mute the entire turn.
/// ponytail: fixed bound, not a parser. Raise it if a real spec ever grows past
/// this; the failure mode it guards is silence, which is far worse than a
/// spec's opening fragment going unspoken.
const BARE_OBJECT_MAX: usize = 4096;

/// How often an unfinished spec is sent, so its diagram grows on screen: often
/// enough to look alive, seldom enough not to flood the client.
const GROWS: Duration = Duration::from_millis(100);

impl FenceGate {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// True when the delta just fed CLOSED a fenced span. A butler reply leads
    /// with its diagram spec, which yields no speakable text — so the turn loop
    /// emits no `reply` line while it streams, and the client cannot draw the
    /// diagram until a whole spoken sentence has also arrived. This lets the
    /// caller flush the spec the instant it is complete instead.
    #[must_use]
    pub fn closed_fence(&self) -> bool {
        self.closed
    }

    /// A spec is being written, and `now` it has been a while since this last
    /// said so.
    pub fn grown(&mut self, now: Duration) -> bool {
        let due = self.depth > 0 && now.saturating_sub(self.sent) >= GROWS;
        if due {
            self.sent = now;
        }
        due
    }

    /// Feed one delta; returns only the text safe to speak. Fence markers and
    /// everything between them are dropped. A partial backtick run at the end
    /// is held (see `carry`) so a ``` split across deltas is still detected.
    pub fn push(&mut self, delta: &str) -> String {
        self.closed = false;
        let mut out = String::new();
        // Re-materialize carried backticks in front of this delta so a marker
        // split across deltas is seen as one contiguous run.
        let mut run = self.carry;
        self.carry = 0;
        for c in delta.chars() {
            // A weak voice model drops the ``` and emits the spec as a bare
            // leading object. Unfenced, it was neither removed from TTS (the
            // JSON got read aloud) nor flushed early, so the diagram waited for
            // a whole spoken sentence. Handled here, in the shared gate, so
            // both callers — the TTS strip and the early `reply` flush — are
            // fixed by one guard.
            if self.depth > 0 {
                self.eat_object(c);
                continue;
            }
            if c == '`' {
                run += 1;
                if run == 3 {
                    self.marker();
                    run = 0; // the marker is consumed, never spoken
                }
                continue;
            }
            if self.fence != Fence::Out && !self.forgot_to_close(c) {
                run = 0; // code, never spoken
                continue;
            }
            // A non-backtick ends the run: 1–2 were literal inline-code
            // punctuation — restore them (strip_markdown drops them later).
            out.extend(std::iter::repeat_n('`', run));
            run = 0;
            if !self.spoke {
                if c == '{' {
                    self.depth = 1;
                    self.eaten = 1;
                    continue;
                }
                if !c.is_whitespace() {
                    self.spoke = true;
                }
            }
            out.push(c);
        }
        // A trailing 1–2 backtick run is ambiguous — it may open/close a fence
        // once the next delta lands, so hold it rather than speak it.
        self.carry = run;
        out
    }

    /// A whole ``` marker: opens a block, or closes the one we are in.
    fn marker(&mut self) {
        if self.fence != Fence::Out {
            self.fence = Fence::Out;
            self.closed = true; // a spec just completed
        } else if !std::mem::take(&mut self.owed) {
            self.fence = Fence::Label(String::new());
        }
    }

    /// One char inside a block. `true`: it is speech, because the model wrote
    /// the whole spec, forgot to close the block and went on to its answer.
    /// Waiting for a fence that never came said nothing at all (owner,
    /// 2026-12-22). The App's `closeSpecFence` draws by the same rule.
    fn forgot_to_close(&mut self, c: char) -> bool {
        match &mut self.fence {
            Fence::Label(label) if c == '{' => {
                let diagram = matches!(label.trim(), "" | "json" | "present");
                self.fence = if diagram { Fence::Spec } else { Fence::Code };
                (self.depth, self.eaten) = (usize::from(diagram), 1);
            }
            Fence::Label(label) => label.push(c),
            // More JSON is still the block; a stray brace or comma is nothing.
            Fence::After if matches!(c, '{' | '[' | '"') => self.fence = Fence::Code,
            Fence::After if !c.is_whitespace() && !matches!(c, '}' | ',' | ']') => {
                self.fence = Fence::Out;
                (self.closed, self.owed, self.spoke) = (true, true, true);
                return true;
            }
            _ => {}
        }
        false
    }

    /// One char of a spec object, bare or fenced. Braces inside string literals must not
    /// move the depth, so the string/escape state is tracked too — a spec label
    /// like "step {1}" would otherwise unbalance it and mute the turn.
    fn eat_object(&mut self, c: char) {
        self.eaten += 1;
        if self.eaten > BARE_OBJECT_MAX {
            self.leave_object(Fence::Code);
            return;
        }
        if self.escaped {
            self.escaped = false;
            return;
        }
        if self.in_string {
            match c {
                '\\' => self.escaped = true,
                '"' => self.in_string = false,
                _ => {}
            }
            return;
        }
        match c {
            '"' => self.in_string = true,
            '{' => self.depth += 1,
            '}' => {
                self.depth -= 1;
                if self.depth == 0 {
                    // Bare: the same signal a closing ``` gives, so the caller
                    // can flush the spec now instead of waiting for speech.
                    self.closed = self.fence == Fence::Out;
                    self.leave_object(Fence::After);
                }
            }
            _ => {}
        }
    }

    /// Leave the object: a fenced one goes on to `next`. `spoke` is set either
    /// way so a later `{` in the same turn is ordinary text, never a second spec.
    fn leave_object(&mut self, next: Fence) {
        if self.fence == Fence::Spec {
            self.fence = next;
        }
        self.depth = 0;
        self.in_string = false;
        self.escaped = false;
        self.spoke = true;
    }
}

#[cfg(test)]
#[path = "fence_tests.rs"]
mod tests;
