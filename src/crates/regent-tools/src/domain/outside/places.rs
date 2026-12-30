//! The names of the places something is read from, back from a table.

/// All that are written down somewhere: with a job, a card or a chat.
const PLACES: &[&str] = &[
    "a web page",
    "a connector",
    "the screen",
    "a picture",
    "a document",
    "a download",
    "a downloaded file",
    "an attached file",
    "a file",
    "the Library",
    "an earlier tool",
    "another tool",
    "another program",
    "another task",
    "an earlier task",
    "another chat",
    "an earlier chat",
    "an imported chat",
    "a saved note",
    "a board card",
    "an earlier result",
    "a background job",
    "Regent's records",
];

/// One that isn't on the list still counts as outside, only less exactly.
#[must_use]
pub fn known_source(source: &str) -> &'static str {
    let place = PLACES.iter().find(|place| **place == source);
    place.copied().unwrap_or("an earlier chat")
}
