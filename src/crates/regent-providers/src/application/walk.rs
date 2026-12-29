//! One request's way down the chain: who is asked next, and when to give up.

use super::{FallbackChat, ProviderError};
use crate::application::health::MAX_FAILOVER_HOPS;
use crate::credit::Credit;
use std::collections::VecDeque;

pub(super) struct Walk<'a> {
    chat: &'a FallbackChat,
    start: usize,
    ahead: VecDeque<usize>,
    /// How many failed that cost time, or that a crowd of requests can knock
    /// over: too busy, broken, silent.
    slow: usize,
    asked: usize,
    pub credit: Option<(usize, Credit)>,
    first_error: Option<ProviderError>,
}

/// Turned down at once, and it would be again: no such model, no credit, no
/// right key. That is no reason not to ask the next one. It was: after two of
/// those, the rest of somebody's list was not reached (2026-12-26).
fn at_once(error: &ProviderError) -> bool {
    matches!(
        error,
        ProviderError::Auth { .. }
            | ProviderError::Api {
                status: 402 | 404,
                ..
            }
    )
}

impl<'a> Walk<'a> {
    pub fn new(chat: &'a FallbackChat) -> Self {
        let start = chat.first();
        Self {
            chat,
            start,
            ahead: chat.candidates(start).into(),
            slow: 0,
            asked: 0,
            credit: None,
            first_error: None,
        }
    }

    /// The next model to ask. One refusal over money may rule out several.
    pub fn next(&mut self) -> Option<usize> {
        loop {
            let index = self.ahead.pop_front()?;
            if self.asked == 0 || self.chat.available(index) {
                self.asked += 1;
                return Some(index);
            }
        }
    }

    fn may_go_on(&self, slow: usize) -> bool {
        slow <= MAX_FAILOVER_HOPS && self.ahead.iter().any(|i| self.chat.available(*i))
    }

    /// `index` answered with nothing at all. Whether another one is asked.
    pub fn passes_over(&mut self, index: usize) -> bool {
        if !self.may_go_on(self.slow + 1) {
            return false;
        }
        self.slow += 1;
        let provider = self.chat.providers[index].model().to_owned();
        self.chat.health.failed(&self.chat.health_keys[index]);
        tracing::warn!(%provider, "provider returned an empty response; trying next in chain");
        self.first_error
            .get_or_insert(ProviderError::Empty { provider });
        true
    }

    /// `index` failed. An error back means that nobody else is asked.
    pub fn failed(&mut self, index: usize, error: ProviderError) -> Result<(), ProviderError> {
        self.chat.cool(index, &error, &mut self.credit);
        self.slow += usize::from(!at_once(&error));
        if self.may_go_on(self.slow) {
            tracing::warn!(provider = self.chat.providers[index].model(), %error,
                           asked = self.asked, "provider failed; trying next in chain");
            self.first_error.get_or_insert(error);
            return Ok(());
        }
        // The denominators an aggregate 429 count hid: how many providers this
        // ONE request actually cost, and what it ended on.
        tracing::warn!(
            attempted = self.asked,
            chain_len = self.chat.providers.len(),
            %error,
            "failover exhausted; surfacing the first error"
        );
        // What the owner picked is what they can put right, not the last
        // stand-in they may not know they have.
        Err(self.first_error.take().unwrap_or(error))
    }

    pub fn answered(&self, index: usize, with_something: bool) {
        self.chat
            .finish(self.start, index, self.credit, with_something);
    }

    pub fn nobody(self) -> ProviderError {
        self.first_error.unwrap_or_else(|| ProviderError::Api {
            status: 402,
            body: "out of credit".into(),
        })
    }
}
