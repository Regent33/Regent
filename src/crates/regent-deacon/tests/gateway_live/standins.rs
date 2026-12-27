//! What stands in for the world: servers on this computer that speak the real
//! wire format, so the real programs can be run against them. Nothing leaves
//! the machine and no real token or key is used.

mod model;
mod town;

pub use crate::server::Server;
pub use model::{Asked, Model, Reply};
pub use town::{BOT, BOT_NAME, Telegram};

use std::time::Duration;

/// Waits for `what`, or fails the test.
pub fn until<T>(what: &str, mut look: impl FnMut() -> Option<T>) -> T {
    for _ in 0..600 {
        if let Some(found) = look() {
            return found;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    panic!("waited 30 s for {what}");
}
