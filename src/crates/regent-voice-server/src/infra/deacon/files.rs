//! Pictures and files handed over on a call. Each is staged with the engine at
//! once and waits here; the next request of that call takes them along, so
//! "what is this?" has something to be about. Split from `deacon.rs`.

use super::*;
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;

pub(super) struct File {
    /// As the App calls it: an id, then the name it had.
    name: String,
    /// Where the engine keeps it.
    path: String,
    /// A live model was told of it.
    told: bool,
}

/// Per call session.
pub(super) type Files = StdMutex<HashMap<String, Vec<File>>>;

/// The name a person gave it, short and on one line.
#[must_use]
pub fn given_name(name: &str) -> String {
    let rest = name.strip_prefix("pasted-").unwrap_or(name);
    let id = |id: &str| id.chars().all(|c| c.is_ascii_hexdigit() || c == '-');
    let own = match rest.split_at_checked(36) {
        Some((first, rest)) if id(first) => rest.strip_prefix('-').unwrap_or(name),
        _ => name,
    };
    own.chars().filter(|c| !c.is_control()).take(80).collect()
}

impl DeaconRpc {
    /// Stages one file for `session`'s next request. `Err` says why not.
    pub async fn hand_file(&self, session: &str, name: &str, bytes: &[u8]) -> Result<(), String> {
        let data = STANDARD.encode(bytes);
        let params = json!({"session_id": session, "name": name, "data_base64": data});
        let reply = self
            .call("attachment.put", params, Duration::from_secs(30))
            .await
            .ok_or("Regent did not answer. Try again.")?;
        if let Some(why) = reply.pointer("/error/message").and_then(Value::as_str) {
            return Err(why.to_owned());
        }
        let path = reply.pointer("/result/path").and_then(Value::as_str);
        let path = path.ok_or("Regent could not keep the file.")?.to_owned();
        let mut files = self.files.lock().unwrap();
        let waiting = files.entry(session.to_owned()).or_default();
        waiting.push(File {
            name: name.to_owned(),
            path,
            told: false,
        });
        Ok(())
    }

    /// Taken back before anything was asked about it.
    pub fn take_file_back(&self, session: &str, name: &str) {
        if let Some(waiting) = self.files.lock().unwrap().get_mut(session) {
            waiting.retain(|file| file.name != name);
        }
    }

    pub(super) fn has_files(&self, session: &str) -> bool {
        let files = self.files.lock().unwrap();
        files
            .get(session)
            .is_some_and(|waiting| !waiting.is_empty())
    }

    /// What waits for this session's request, once: the names and the paths.
    pub(super) fn take_files(&self, session: &str) -> (Vec<String>, Vec<String>) {
        let waiting = self.files.lock().unwrap().remove(session);
        let waiting = waiting.unwrap_or_default().into_iter();
        waiting.map(|file| (file.name, file.path)).unzip()
    }

    /// The files a live model wasn't told of yet. They stay for the agent.
    pub fn new_files(&self, session: &str) -> Vec<String> {
        let mut files = self.files.lock().unwrap();
        let waiting = files.get_mut(session).into_iter().flatten();
        waiting
            .filter_map(|file| {
                let new = !std::mem::replace(&mut file.told, true);
                new.then(|| file.name.clone())
            })
            .collect()
    }
}

#[cfg(test)]
#[path = "tests/files.rs"]
mod tests;
