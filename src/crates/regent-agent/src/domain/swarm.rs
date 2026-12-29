//! Several agents at work on one request: how many, and whether Regent looks
//! for work to share out by himself.

/// The most agents that may work at once: past this a provider's rate limit
/// slows them all down.
pub const MOST_AGENTS: usize = 20;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Swarm {
    /// Every bigger request of the owner's is shared out, not only an Ultra one.
    pub on: bool,
    /// How many work at the same time, agents of agents included. More parts
    /// than that wait their turn. Holds for Ultra too, whether or not `on`.
    pub agents: usize,
}

impl Default for Swarm {
    fn default() -> Self {
        Self {
            on: false,
            agents: 3,
        }
    }
}
