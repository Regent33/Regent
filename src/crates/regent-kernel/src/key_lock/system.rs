//! The master key's place: the macOS Keychain, or the Secret Service of a Linux
//! desktop (GNOME Keyring, KWallet). The same crates keep the MCP sign-ins.

use super::master::{KeyStore, Master};
use keyring_core::{CredentialStore, Entry, Error};
use std::sync::Arc;

pub(super) static MASTER: Master<System> = Master::new(System);

pub(super) struct System;

// The engine reads the key file again only when that changes, not when the key
// store is unlocked: hence the restart.
const REFUSED: &str = if cfg!(target_os = "macos") {
    "the macOS Keychain can't be used (it is locked, or the question was refused). Unlock it and \
     try again; a Regent that is already open needs a restart"
} else {
    "this computer's key store can't be used (it is locked, or there is none: it needs a desktop \
     session with GNOME Keyring or KWallet). Unlock it and try again; a Regent that is already \
     open needs a restart"
};

fn entry() -> Result<Entry, Error> {
    #[cfg(target_os = "macos")]
    let store = apple_native_keyring_store::keychain::Store::new()?;
    // A desktop that never answers must not keep Regent from starting.
    #[cfg(not(target_os = "macos"))]
    let store = dbus_secret_service_keyring_store::Store::new_with_configuration(
        &std::collections::HashMap::from([("connect-timeout", "5")]),
    )?;
    let store: Arc<CredentialStore> = store;
    // `terminal.rs` refuses the agent's commands that read this entry.
    Entry::new_in_store(&store, "Regent", "key-file-master-key")
}

impl KeyStore for System {
    fn read(&self) -> Result<Option<String>, String> {
        match entry().and_then(|entry| entry.get_password()) {
            Ok(key) => Ok(Some(key)),
            Err(Error::NoEntry) => Ok(None),
            Err(_) => Err(REFUSED.to_owned()),
        }
    }

    fn write(&self, key: &str) -> Result<(), String> {
        entry()
            .and_then(|entry| entry.set_password(key))
            .map_err(|_| REFUSED.to_owned())
    }
}
