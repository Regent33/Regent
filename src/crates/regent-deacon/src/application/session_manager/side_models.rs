//! Models of their own for work behind a chat: `model.review` looks back at
//! what was learned, `model.summary` shortens a long chat, `model.agents` runs
//! the agents a chat starts.

use super::SessionManager;
use crate::domain::config::ModelConfig;
use regent_agent::SideModel;
use std::sync::{Arc, PoisonError, RwLock};

/// `model.*` as config.yaml has it now.
pub(super) type SideModels = Arc<RwLock<ModelConfig>>;

impl SessionManager {
    pub fn set_side_models(&self, config: &ModelConfig) {
        let mut models = (self.side_models.write()).unwrap_or_else(PoisonError::into_inner);
        models.clone_from(config);
    }

    /// The one `pick` names, asked anew each time. Blank is unset.
    pub(super) fn side_model(&self, pick: fn(&ModelConfig) -> &Option<String>) -> SideModel {
        let models = Arc::clone(&self.side_models);
        let factory = Arc::clone(&self.provider_factory);
        SideModel::new(move || {
            let models = models.read().unwrap_or_else(PoisonError::into_inner);
            let model = pick(&models).as_deref().map(str::trim);
            let model = model.filter(|model| !model.is_empty())?.to_owned();
            drop(models);
            Some(factory(&model))
        })
    }
}
