//! Named agents, and what changes a profile or a picture of either. Persist first, then notify the owning client,
//! including in-process edits.
use super::SessionManager;
use crate::domain::entities::RpcNotification;
use crate::domain::errors::DeaconError;
use regent_store::{AgentNote, AgentRow, NewNote};
use serde_json::{Value, json};

impl SessionManager {
    pub fn agents_list(&self) -> Result<Vec<AgentRow>, DeaconError> {
        self.store.list_agents().map_err(DeaconError::Store)
    }

    pub fn agents_show(&self, name: &str) -> Result<Option<AgentRow>, DeaconError> {
        self.store.find_agent(name).map_err(DeaconError::Store)
    }

    pub fn agents_set(
        &self,
        name: &str,
        description: &str,
        system_prompt: &str,
        model: Option<&str>,
        tools: Option<&str>,
    ) -> Result<(), DeaconError> {
        self.store
            .upsert_agent(name, description, system_prompt, model, tools)
            .map_err(DeaconError::Store)?;
        self.agents_changed(name, false);
        Ok(())
    }

    pub fn agents_remove(&self, name: &str) -> Result<bool, DeaconError> {
        let removed = self.store.remove_agent(name).map_err(DeaconError::Store)?;
        if removed {
            self.agents_changed(name, true);
        }
        Ok(removed)
    }

    /// Its two memory switches; `None` leaves one as it is.
    pub fn agent_memory(
        &self,
        name: &str,
        learns: Option<bool>,
        reads_owner: Option<bool>,
    ) -> Result<(), DeaconError> {
        if learns.is_some() || reads_owner.is_some() {
            self.store.set_agent_memory(name, learns, reads_owner)?;
            self.agents_changed(name, false);
        }
        Ok(())
    }

    /// Newest first, those that wait for the owner included.
    pub fn agent_notes(&self, name: &str) -> Result<Vec<AgentNote>, DeaconError> {
        Ok(self.store.agent_notes(name)?)
    }

    /// (agent, kept notes, notes that wait for the owner).
    pub fn agent_note_counts(&self) -> Result<Vec<(String, i64, i64)>, DeaconError> {
        Ok(self.store.count_agent_notes()?)
    }

    pub fn agent_remember(&self, note: &NewNote) -> Result<i64, DeaconError> {
        let id = self.store.add_agent_note(note)?;
        self.agents_changed(&note.agent, false);
        Ok(id)
    }

    pub fn agent_keep_note(&self, name: &str, id: i64) -> Result<bool, DeaconError> {
        let kept = self.store.keep_agent_note(name, id)?;
        self.agents_changed(name, false);
        Ok(kept)
    }

    pub fn agent_forget_note(&self, name: &str, id: i64) -> Result<bool, DeaconError> {
        let forgotten = self.store.forget_agent_note(name, id)?;
        self.agents_changed(name, false);
        Ok(forgotten)
    }

    pub fn agent_forget_all(&self, name: &str) -> Result<usize, DeaconError> {
        let count = self.store.forget_agent_notes(name)?;
        self.agents_changed(name, false);
        Ok(count)
    }

    /// Everything of the profile moves with it, and open chats keep running.
    pub fn profile_rename(&self, name: &str, to: &str) -> Result<(), DeaconError> {
        self.store
            .rename_profile(name, to)
            .map_err(DeaconError::Store)?;
        self.notify("pictures.changed", json!({}));
        Ok(())
    }

    /// Deletes the profile; the active one hands over to `default` first.
    pub fn profile_delete(&self, name: &str) -> Result<(), DeaconError> {
        self.store
            .delete_profile(name)
            .map_err(DeaconError::Store)?;
        self.notify("pictures.changed", json!({}));
        Ok(())
    }

    /// (`profile` or `agent`, its name, its picture as JSON text), for all.
    pub fn pictures(&self) -> Result<Vec<(&'static str, String, String)>, DeaconError> {
        self.store.list_pictures().map_err(DeaconError::Store)
    }

    pub fn picture_set(
        &self,
        owner: &str,
        name: &str,
        picture: Option<&str>,
    ) -> Result<(), DeaconError> {
        self.store
            .set_picture(owner, name, picture)
            .map_err(DeaconError::Store)?;
        self.notify("pictures.changed", json!({}));
        Ok(())
    }

    fn agents_changed(&self, name: &str, removed: bool) {
        self.notify("agents.changed", json!({"name": name, "removed": removed}));
    }

    fn notify(&self, method: &str, params: Value) {
        let event = RpcNotification::new(method, params);
        if let Ok(line) = serde_json::to_string(&event) {
            self.out_tx.send(line).ok();
        }
    }
}
