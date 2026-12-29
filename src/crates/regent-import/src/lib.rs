//! Copies a person's old chats from Claude Code and Codex into Regent.
//!
//! - `domain/` turns one line of a chat file into words, and the words into a
//!   chat: no files, no database.
//! - `infra/` finds the files and reads them line by line. It only ever reads,
//!   and never leaves the folders in [`Places`].
//! - `application/` lists, copies and takes back.
//!
//! Everything read here is text from outside: keys are masked and unseen
//! characters dropped on the way in, and every message is marked, so Regent
//! never takes it for something its owner said (ADR-051).
//!
//! The calls block; an async caller runs them on a thread of their own.

pub mod application;
pub mod domain;
pub mod infra;

pub use application::importer::{Importer, Pick, Report, Skipped};
pub use application::listing::{Listed, Listing, State};
pub use domain::tool::Tool;
pub use infra::places::Places;
