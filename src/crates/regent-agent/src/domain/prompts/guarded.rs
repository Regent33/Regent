//! The system prompt an agent runs on. There is one way to make one, and it
//! puts the constitution in (ADR-028), so a new kind of agent can't forget it.

use regent_kernel::constitution::with_constitution;

#[derive(Debug, Clone)]
pub(crate) struct SystemPrompt(String);

impl SystemPrompt {
    pub(crate) fn new(prompt: impl Into<String>) -> Self {
        Self(with_constitution(prompt.into()))
    }
}

impl std::ops::Deref for SystemPrompt {
    type Target = String;

    fn deref(&self) -> &String {
        &self.0
    }
}

impl From<SystemPrompt> for String {
    fn from(prompt: SystemPrompt) -> Self {
        prompt.0
    }
}
