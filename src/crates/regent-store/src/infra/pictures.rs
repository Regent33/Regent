//! The picture of each profile (who you talk to) and each named agent (who does
//! the tasks on the board): one small JSON text, a photo or a character, that
//! the App and the terminal both read. It lies in the `persona` table beside the
//! profile's other rows, so it is renamed and deleted with the profile.

use crate::domain::errors::StoreError;
use crate::infra::db::Store;
use crate::infra::profiles::DEFAULT_PROFILE;
use rusqlite::params;

/// The main profile's row: `default` uses the bare keys.
const MAIN_KEY: &str = "picture";

pub(crate) fn agent_key(name: &str) -> String {
    format!("agent.{name}.picture")
}

impl Store {
    /// The row of the picture of `name`, a `profile` or an `agent` that exists.
    fn picture_key(&self, owner: &str, name: &str) -> Result<String, StoreError> {
        let (known, key) = match owner {
            "profile" if name == DEFAULT_PROFILE => (true, MAIN_KEY.to_owned()),
            "profile" => (
                self.list_profiles()?.iter().any(|p| p == name),
                format!("profile.{name}.picture"),
            ),
            "agent" => (self.find_agent(name)?.is_some(), agent_key(name)),
            _ => {
                return Err(StoreError::Profile(
                    "a picture belongs to a 'profile' or an 'agent'".into(),
                ));
            }
        };
        if known {
            return Ok(key);
        }
        Err(StoreError::Profile(format!(
            "there is no {owner} named '{name}'"
        )))
    }

    /// Keeps the picture of `name`, or with `None` takes it away.
    pub fn set_picture(
        &self,
        owner: &str,
        name: &str,
        picture: Option<&str>,
    ) -> Result<(), StoreError> {
        let key = self.picture_key(owner, name)?;
        match picture {
            Some(picture) => self.set_raw_persona(&key, picture),
            None => self.with_write(|tx| {
                tx.execute("DELETE FROM persona WHERE key = ?1", params![key])?;
                Ok(())
            }),
        }
    }

    /// Every picture there is: (`profile` or `agent`, its name, the picture).
    ///
    /// ponytail: all of them in one read, about 70 KB for each photo; ask for
    /// one at a time if somebody ever keeps dozens.
    pub fn list_pictures(&self) -> Result<Vec<(&'static str, String, String)>, StoreError> {
        let rows = self.with_read(|conn| {
            let mut stmt = conn.prepare(
                "SELECT key, content FROM persona WHERE key = ?1
                 OR key LIKE 'profile.%.picture' OR key LIKE 'agent.%.picture' ORDER BY key",
            )?;
            stmt.query_map(params![MAIN_KEY], |r| {
                Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
            })?
            .collect::<Result<Vec<_>, _>>()
        })?;
        let owned = |(key, picture): (String, String)| {
            if key == MAIN_KEY {
                return Some(("profile", DEFAULT_PROFILE.to_owned(), picture));
            }
            let (kind, rest) = key.split_once('.')?;
            let owner = if kind == "agent" { "agent" } else { "profile" };
            let name = rest.strip_suffix(".picture")?.to_owned();
            Some((owner, name, picture))
        };
        Ok(rows.into_iter().filter_map(owned).collect())
    }
}

#[cfg(test)]
#[path = "tests/pictures.rs"]
mod tests;
