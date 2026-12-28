//! The voices a live call (Butler, Regent anywhere) can speak with: Kokoro on
//! this computer, or a hosted voice. One table for the deacon's settings and
//! the voice server that speaks. Each provider's host is a constant here and
//! nothing can change it, so a key only ever goes to its own provider.
//!
//! Pure, but for NVIDIA's gRPC client (`riva`, behind the `riva` feature):
//! HTTP requests are described here and sent by the caller (blocking in the
//! voice server, async in the deacon). API shapes checked against the
//! providers' docs on 2026-10-19.

mod gender;
mod keys;
mod listen;
mod reply;
mod requests;
#[cfg(feature = "riva")]
pub mod riva;
#[cfg(feature = "riva")]
pub mod riva_listen;
#[cfg(feature = "riva")]
pub mod riva_online;
mod table;
mod voices;

pub use gender::*;
pub use keys::*;
pub use listen::*;
pub use reply::*;
pub use requests::*;
pub use table::*;
pub use voices::*;

/// What every hosted voice is asked for: raw 16-bit PCM, mono, at this rate.
pub const CALL_SAMPLE_RATE: u32 = 24_000;
/// Cartesia's API version header; the only value it accepted on 2026-10-19.
pub const CARTESIA_VERSION: &str = "2026-08-14";
/// The voice on this computer, and the default.
pub const KOKORO: &str = "kokoro";

/// A voice or model id safe in a URL path and a request body: 1 to 80 of
/// letters, digits, `_`, `-` and `.`. Every provider's ids fit.
#[must_use]
pub fn valid_id(id: &str) -> bool {
    (1..=80).contains(&id.len())
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.'))
}

#[cfg(test)]
#[path = "tests/requests.rs"]
mod tests;

#[cfg(test)]
#[path = "tests/keys.rs"]
mod key_tests;

#[cfg(test)]
#[path = "tests/gender.rs"]
mod gender_tests;
