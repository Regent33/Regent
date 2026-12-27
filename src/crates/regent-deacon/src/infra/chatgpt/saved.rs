//! What is kept of a sign-in, in this computer's own key store. Never a file.

use regent_tools::infra::connectors::auth::vault::Vault;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
#[cfg(test)]
use std::sync::Arc;
#[cfg(test)]
use tokio::sync::{Mutex, OwnedMutexGuard};

#[derive(Clone, Default, Serialize, Deserialize)]
pub(super) struct Saved {
    /// This installation, to OpenAI. Stays when they sign out.
    pub host_id: Option<String>,
    /// What OpenAI calls Regent here since the first sign-in. Stays too.
    pub client_id: Option<String>,
    /// The account's email, to show who is signed in.
    pub who: Option<String>,
    pub grant: Option<Grant>,
}

/// What a sign-in is worth: an hour's token, and the one that buys the next.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub(super) struct Grant {
    pub access: String,
    pub refresh: String,
    /// Seconds since 1970.
    pub until: u64,
}

pub(super) enum Keep {
    /// The key store, for this `REGENT_HOME`.
    System(PathBuf),
    #[cfg(test)]
    Memory(Arc<Mutex<Saved>>),
}

/// The saved sign-in, held: no other program can renew it meanwhile.
pub(super) struct Open {
    pub saved: Saved,
    place: Place,
}

enum Place {
    System(Vault),
    #[cfg(test)]
    Memory(OwnedMutexGuard<Saved>),
}

impl Keep {
    pub(super) async fn open(&self) -> Result<Open, String> {
        match self {
            Self::System(home) => {
                let vault = Vault::open(home, "chatgpt", super::AUTH, "plan").await?;
                let saved = match vault.is_empty()? {
                    true => Saved::default(),
                    false => serde_json::from_slice(&vault.load()?).unwrap_or_default(),
                };
                let place = Place::System(vault);
                Ok(Open { saved, place })
            }
            #[cfg(test)]
            Self::Memory(kept) => {
                let kept = Arc::clone(kept).lock_owned().await;
                let saved = kept.clone();
                let place = Place::Memory(kept);
                Ok(Open { saved, place })
            }
        }
    }
}

impl Open {
    pub(super) fn save(&mut self) -> Result<(), String> {
        match &mut self.place {
            Place::System(vault) => {
                vault.save(&serde_json::to_vec(&self.saved).map_err(|e| e.to_string())?)
            }
            #[cfg(test)]
            Place::Memory(kept) => {
                **kept = self.saved.clone();
                Ok(())
            }
        }
    }
}

#[cfg(test)]
impl Open {
    pub(super) fn forget(&self) {
        if let Place::System(vault) = &self.place {
            vault.clear().unwrap();
        }
    }
}
