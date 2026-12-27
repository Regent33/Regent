//! The Gatekeeper layer (ADR-047): a fast, typed decision layer inside the
//! deacon. It asks Jev (TypeSafe's System One model) closed questions and gets
//! typed answers with probabilities in a few hundred milliseconds, or a model on
//! this computer when the owner picks one. Code acts on them; the chat model
//! still writes every reply.
//!
//! It never grants anything. Every failure, doubt, or switch-off is a
//! [`Outcome::Fallback`], which means "do exactly what Regent does today". The
//! crate does no I/O of its own: HTTP, the ledger and the calendar are ports
//! the deacon implements.

pub mod application;
pub mod domain;
pub mod infra;
pub mod questions;

pub use application::chain::BackendStatus;
pub use application::gatekeeper::{Failure, Gatekeeper, GatekeeperStatus, kill_switch_on};
pub use application::reliability::breaker::BreakerState;
pub use domain::contracts::{
    BackendError, Clock, DecisionBackend, DecisionRecord, HttpError, HttpReply, JsonHttp,
    LedgerSink,
};
pub use domain::entities::answer::{
    Answer, BackendId, Decision, DecisionKind, FallbackReason, Outcome,
};
pub use domain::entities::context::{DecisionContext, Interpreter, Reading};
pub use domain::entities::question::{NoulCriteria, Question, QuestionSet};
pub use domain::entities::safe_state::{SafeState, StateBuilder, StateError};
pub use domain::entities::settings::{Mode, Settings};
pub use infra::local::backend::{LOCAL_BASE, LocalBackend};
pub use infra::systemone::backend::{OPENROUTER_BASE, SystemOneBackend, TYPESAFE_BASE};
pub use infra::systemone::wire::MAX_RESPONSE_BYTES;

#[cfg(test)]
mod tests {
    pub mod support;
}
