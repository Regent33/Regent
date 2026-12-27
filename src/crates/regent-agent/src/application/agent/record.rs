//! An exchange that happened elsewhere: a live voice model heard the owner and
//! answered by itself. It joins this conversation, so what is asked of Regent
//! next has what came before, and the call is kept like any other.

use super::Agent;
use regent_kernel::{ChatMessage, RegentError};

impl Agent {
    /// `said` are the owner's own words, `answered` what they heard back.
    pub async fn record(&mut self, said: &str, answered: &str) -> Result<(), RegentError> {
        self.owner_says(said);
        let answer = ChatMessage::assistant(Some(answered.to_owned()), Vec::new());
        for message in [ChatMessage::user(said), answer] {
            self.transcript.push(message.clone())?;
            self.persist(message, None, None).await?;
        }
        Ok(())
    }
}
