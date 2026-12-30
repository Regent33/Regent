//! A list of steps begun while the model still writes it. Writing a plan takes
//! one to three seconds, and doing its first steps far less (2026-12-28).
//!
//! A step runs early only once the next one is known to be a step too: what a
//! call says about the whole of it (`say`, `look`) belongs to its last step, and
//! which that is shows only at the end.

use super::list::{OF_THE_WHOLE, ONE, by_curves, draws, steps};
use super::parse::parse_action;
use super::tidy::tidy;
use serde_json::{Map, Value, json};

/// What is there early for a first step to be done early: which window or tab
/// is meant may stand behind the list.
const WHOLE: [&str; 8] = [
    "click",
    "double_click",
    "right_click",
    "set",
    "type",
    "key",
    "open",
    "scroll",
];

/// What stands open while a step of the list is written.
const IN_A_STEP: [u8; 3] = *b"{[{";

/// Reads the steps out of a call's arguments as they are written.
#[derive(Debug, Default)]
pub struct Written {
    text: String,
    /// How far it was read, and what stands open there.
    at: usize,
    open: Vec<u8>,
    in_words: bool,
    escaped: bool,
    /// Where the words or the step that is being written began.
    from: usize,
    words_from: usize,
    /// The last words of the call itself, or of the step that is being written:
    /// the name of what comes next.
    named: String,
    list: List,
    /// Written whole, and waiting for the next one to begin.
    ready: Option<Value>,
}

#[derive(Debug, Default, PartialEq, Eq)]
enum List {
    #[default]
    NotYet,
    Open,
    /// It ended, or this call can't be begun early.
    Over,
}

impl Written {
    /// The steps that can run now that `piece` was written.
    pub fn push(&mut self, piece: &str) -> Vec<Value> {
        self.text.push_str(piece);
        let mut out = Vec::new();
        while self.at < self.text.len() && self.list != List::Over {
            let c = self.text.as_bytes()[self.at];
            self.read(c, &mut out);
            self.at += 1;
        }
        out
    }

    fn read(&mut self, c: u8, out: &mut Vec<Value>) {
        if self.in_words {
            match c {
                _ if self.escaped => self.escaped = false,
                b'\\' => self.escaped = true,
                b'"' => {
                    self.in_words = false;
                    let words = &self.text[self.words_from + 1..self.at];
                    if self.open == IN_A_STEP && self.named == "action" {
                        // Words written as a step are those of the one before.
                        out.extend(self.ready.take_if(|_| words != "say"));
                    }
                    if self.open == *b"{" || self.open == IN_A_STEP {
                        self.named = words.to_owned();
                    }
                }
                _ => {}
            }
            return;
        }
        match c {
            b'"' => {
                self.in_words = true;
                self.words_from = self.at;
                if self.open == *b"{" {
                    self.from = self.at;
                }
            }
            b'[' if self.open == *b"{" && self.named == "then" => {
                self.open.push(c);
                self.ready = self.first();
                self.list = match self.ready {
                    Some(_) => List::Open,
                    None => List::Over,
                };
            }
            b'{' if self.list == List::Open && self.open == *b"{[" => {
                self.open.push(c);
                self.from = self.at;
                self.named.clear();
            }
            b'{' | b'[' => self.open.push(c),
            b'}' | b']' => {
                self.open.pop();
                if self.list == List::Open {
                    self.closed();
                }
            }
            _ => {}
        }
    }

    /// A step was written to its end, or the list was.
    fn closed(&mut self) {
        if self.open == *b"{[" {
            self.ready = serde_json::from_str(&tidy(&self.text[self.from..=self.at])).ok();
            if !self.ready.as_ref().is_some_and(alone) {
                self.list = List::Over;
            }
        } else if self.open == *b"{" {
            self.list = List::Over;
        }
    }

    /// The call's own step: all that stands before `then`, if that is enough.
    fn first(&self) -> Option<Value> {
        let head = self.text[..self.from].trim_end().trim_end_matches(',');
        let mut step: Value = serde_json::from_str(&tidy(&format!("{head}}}"))).ok()?;
        let own = step.as_object_mut()?;
        for name in OF_THE_WHOLE.into_iter().chain(["meanwhile"]) {
            own.remove(name);
        }
        // A line along a path is all in its path; from x to to_x is not.
        let line = step["action"] == "drag" && step["path"].is_string();
        let says_all = line || WHOLE.iter().any(|a| step["action"] == *a);
        (says_all && alone(&step)).then_some(step)
    }
}

/// A step that makes sense by itself, and isn't a look.
fn alone(step: &Value) -> bool {
    let looks = ["screenshot", "look", "say"]
        .iter()
        .any(|a| step["action"] == *a);
    !looks && step.get("then").is_none() && parse_action(step).is_ok()
}

/// `step` as the tool gets it alone: one line of a drawing is not looked at.
#[must_use]
pub fn of_a_list(step: &Value) -> Value {
    let mut step = step.clone();
    if by_curves(&step) {
        step[ONE] = true.into();
    }
    step
}

/// What is left of `call` once its first steps `ran`: one call again, with all
/// that it says about the whole. `None` when they are not how it begins.
#[must_use]
pub fn rest(call: &Value, ran: &[Value]) -> Option<Value> {
    let mut own = call.clone();
    let then = own.as_object_mut()?.remove("then")?;
    let mut whole = Map::new();
    for name in OF_THE_WHOLE {
        let said = own.as_object_mut()?.remove(name);
        whole.extend(said.map(|said| (name.to_owned(), said)));
    }
    let mut all = vec![own];
    all.extend(then.as_array()?.iter().cloned());
    let begun = ran.len() < all.len() && ran.iter().zip(&all).skip(1).all(|(a, b)| a == b);
    if !begun {
        return None;
    }
    let left = all.split_off(ran.len());
    let mut rest = left[0].clone();
    let step = rest.as_object_mut()?;
    for (name, value) in whole {
        step.entry(name).or_insert(value);
    }
    if steps(call).is_some_and(|all| all.is_ok_and(|all| draws(&all))) {
        step.insert("drawn".into(), true.into());
    }
    if left.len() > 1 {
        step.insert("then".into(), left[1..].into());
    }
    Some(rest)
}

/// The answer for the whole call: `result` came of its last part, after the
/// steps that gave the answers `ran` early.
#[must_use]
pub fn whole(result: &str, ran: &[String]) -> String {
    let said = |answer: &str| -> Value { serde_json::from_str(answer).unwrap_or_default() };
    let mut result = match said(result) {
        Value::Null => json!({"note": result}),
        read => read,
    };
    let mut done: Vec<Value> = ran.iter().map(|one| said(one)["action"].clone()).collect();
    if let Some(later) = result["steps_done"].as_array() {
        done.extend(later.iter().cloned());
    }
    result["steps_done"] = json!(done);
    result.to_string()
}

#[cfg(test)]
#[path = "tests/early.rs"]
mod tests;
