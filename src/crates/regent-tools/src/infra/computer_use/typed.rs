//! After typing: the box is read back. Letters that never arrived were not
//! noticed before, and the answer said that it was done (2026-12-27).

use super::{Action, ComputerUseTool};
use crate::domain::reads_instead;
use serde_json::{Value, json};
use std::time::Duration;
use tokio::time::Instant;

/// An app takes typed letters in one after the other.
const ARRIVES: Duration = Duration::from_millis(400);
const EVERY: Duration = Duration::from_millis(25);
/// More than was typed, to show what stands around it.
const AROUND: usize = 40;

impl ComputerUseTool {
    /// Adds what the box reads, when that isn't what was typed.
    pub(super) async fn read_back(&self, action: &Action, result: &mut Value) {
        let Action::Type { text } = action else {
            return;
        };
        let most = text.chars().count() + AROUND;
        let until = Instant::now() + ARRIVES;
        while let Some(before) = self.front.written(most).await {
            let Some(reads) = reads_instead(text, &before) else {
                return;
            };
            if Instant::now() < until {
                tokio::time::sleep(EVERY).await;
                continue;
            }
            result["box_reads"] = json!(reads);
            result["typed_differs"] = json!(
                "The box doesn't read what was typed: box_reads is its end. A box may write a \
                 number or a date its own way. Anything else: put it right before you go on."
            );
            return;
        }
    }
}

#[cfg(test)]
#[path = "tests/typed.rs"]
mod tests;
