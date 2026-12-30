//! A picture that goes with one turn's requests and is never kept: no
//! transcript, no store, no log. A call's own model sees the shared screen
//! this way, instead of being told what another model saw.

use std::fmt;
use std::sync::Arc;

#[derive(Clone)]
pub struct Picture {
    pub mime: &'static str,
    pub base64: String,
    /// The text on it, read by this computer: for a model that can't see.
    pub words: String,
    /// The tool call it answers. `words` go there, never into the user's mouth.
    pub call: String,
    allowed: Arc<dyn Fn() -> bool + Send + Sync>,
}

impl Picture {
    /// How the call of a look begins that was made before the turn did.
    pub const AHEAD: &str = "prefetch_";

    /// It was taken while they still spoke, so it goes with their words.
    #[must_use]
    pub fn came_first(&self) -> bool {
        self.call.is_empty() || self.call.starts_with(Self::AHEAD)
    }

    /// `allowed` is asked right before every send: sharing can stop any time.
    #[must_use]
    pub fn new(
        mime: &'static str,
        base64: String,
        allowed: impl Fn() -> bool + Send + Sync + 'static,
    ) -> Self {
        Self {
            mime,
            base64,
            words: String::new(),
            call: String::new(),
            allowed: Arc::new(allowed),
        }
    }

    #[must_use]
    pub fn allowed(&self) -> bool {
        (self.allowed)()
    }
}

/// Its size and nothing on it: a request may be written to a log.
impl fmt::Debug for Picture {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Picture({}, {} bytes)", self.mime, self.base64.len())
    }
}
