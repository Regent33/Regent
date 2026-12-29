//! The Library's rules (second brain): what a source may add to the pages.
//!
//! A source is text from outside (ADR-051), and whatever model read it may
//! have done what the source told it to. So its answer is only ever data:
//! titles, claims and links. Regent writes the pages itself and signs every
//! line with the source it came from. A source can add lines under its own
//! name; it can't touch another source's lines, or anything but a page.

mod answer;
mod check;
mod names;
mod page;

pub(crate) use answer::json;
pub use answer::{Draft, parse_answer};
pub use check::Finding;
pub(crate) use check::{added, faults, words};
pub(crate) use names::same;
pub use names::{safe_name, visible};
pub use page::Claim;
pub(crate) use page::{claims, links, merge, page_link, plain, source_link, unescaped};

/// Something to read: a file or a web page.
#[derive(Debug, Clone, Default)]
pub struct Source {
    /// Its file name in the Library, made by [`safe_name`].
    pub name: String,
    /// The path or address the owner gave, for the log.
    pub from: String,
    /// The original, kept as it is.
    pub bytes: Vec<u8>,
    /// What it says.
    pub text: String,
}
