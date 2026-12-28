//! What is kept of a sign-in, in this computer's own key store, locked with a
//! key in Regent's folder. Never a file that says anything by itself.

use regent_tools::infra::connectors::auth::vault::Vault;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
#[cfg(test)]
use std::sync::Arc;
use std::time::SystemTime;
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
    Memory(Arc<Mutex<Saved>>, Arc<std::sync::Mutex<Option<SystemTime>>>),
}

const NAME: (&str, &str) = ("chatgpt", "plan");

/// The saved sign-in, held: no other program can renew it meanwhile.
pub(super) struct Open {
    pub saved: Saved,
    place: Place,
}

enum Place {
    System(Vault),
    #[cfg(test)]
    Memory(
        OwnedMutexGuard<Saved>,
        Arc<std::sync::Mutex<Option<SystemTime>>>,
    ),
}

impl Keep {
    /// When somebody last signed in or out, in any program of Regent's.
    pub(super) fn changed(&self) -> Option<SystemTime> {
        match self {
            Self::System(home) => Vault::changed(home, NAME.0, super::AUTH, NAME.1),
            #[cfg(test)]
            Self::Memory(_, changed) => *changed.lock().unwrap(),
        }
    }

    pub(super) async fn open(&self) -> Result<Open, String> {
        match self {
            Self::System(home) => {
                let vault = Vault::open(home, NAME.0, super::AUTH, NAME.1).await?;
                let saved = vault.read()?;
                let saved = saved.and_then(|saved| serde_json::from_slice(&saved).ok());
                let place = Place::System(vault);
                let open = Open {
                    saved: saved.unwrap_or_default(),
                    place,
                };
                open.hide();
                Ok(open)
            }
            #[cfg(test)]
            Self::Memory(kept, changed) => {
                let kept = Arc::clone(kept).lock_owned().await;
                let saved = kept.clone();
                let place = Place::Memory(kept, Arc::clone(changed));
                Ok(Open { saved, place })
            }
        }
    }
}

impl Open {
    /// Its tokens never show in a log or in what a tool brings back.
    fn hide(&self) {
        if let Some(grant) = &self.saved.grant {
            regent_kernel::hide_token(&grant.access);
            regent_kernel::hide_token(&grant.refresh);
        }
    }

    /// Somebody signed in or out: what was saved before is worth nothing now,
    /// and the other programs notice.
    pub(super) fn begin_again(&mut self) -> Result<(), String> {
        match &mut self.place {
            Place::System(vault) => vault.end(),
            #[cfg(test)]
            Place::Memory(_, changed) => *changed.lock().unwrap() = Some(SystemTime::now()),
        }
        self.save()
    }

    pub(super) fn save(&mut self) -> Result<(), String> {
        self.hide();
        match &mut self.place {
            Place::System(vault) => {
                vault.save(&serde_json::to_vec(&self.saved).map_err(|e| e.to_string())?)
            }
            #[cfg(test)]
            Place::Memory(kept, _) => {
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
