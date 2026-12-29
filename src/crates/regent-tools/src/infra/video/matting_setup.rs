//! `setup_matting`: install the MODNet cut-out model (Apache-2.0) that
//! `edit_video`'s `matte` runs on, after the user approves the exact URL,
//! size, SHA-256 and licence. It is never bundled with Regent.

use super::download::{Fetcher, Http};
use super::pinned::{Pin, fetch_pinned, installed, refuse_untrusted};
use crate::domain::contracts::ToolExecutor;
use crate::domain::entities::ToolContext;
use async_trait::async_trait;
use regent_kernel::{RegentError, ToolDefinition, tool_error_json};
use regent_media::infra::matte::MATTE_MODEL;
use serde_json::{Value, json};
use std::sync::Arc;

/// Hugging Face, pinned to a commit (not `main`); hashed 2026-11-22.
pub(crate) const MODNET: Pin = Pin {
    tool: "setup_matting",
    what: "the MODNet cut-out model",
    url: "https://huggingface.co/Xenova/modnet/resolve/fa2fa546052fba4c08921230a26cc69a333fca12/onnx/model.onnx",
    bytes: 25_888_640,
    sha256: "07C308CF0FC7E6E8B2065A12ED7FC07E1DE8FEBB7DC7839D7B7F15DD66584DF9",
    licence: "Apache-2.0",
};
/// Far past the 26 MB model is not the model.
const CAP: u64 = 64 * 1024 * 1024;

pub(super) fn definition() -> ToolDefinition {
    ToolDefinition {
        name: "setup_matting".into(),
        description: "Install the cut-out model (MODNet, 26 MB, Apache-2.0) that edit_video's \
            matte op needs, into Regent's own models folder. It tells the user the exact URL, \
            size, SHA-256 and licence and installs only after they approve. Takes no \
            arguments. Returns {ok, model}."
            .into(),
        parameters: json!({"type": "object", "properties": {}}),
        toolset: "media".into(),
    }
}

pub(super) struct SetupMattingTool {
    fetcher: Arc<dyn Fetcher>,
    pin: Pin,
}

impl SetupMattingTool {
    pub(super) fn real() -> Self {
        Self {
            fetcher: Arc::new(Http { cap: CAP }),
            pin: MODNET,
        }
    }

    #[cfg(test)]
    pub(super) fn with(fetcher: Arc<dyn Fetcher>, pin: Pin) -> Self {
        Self { fetcher, pin }
    }

    async fn setup(&self, ctx: &ToolContext) -> Result<Value, String> {
        refuse_untrusted(&self.pin, ctx)?;
        let model = ctx
            .regent_home()
            .ok_or("no Regent home folder is known")?
            .join(MATTE_MODEL);
        if installed(&self.pin, &model) {
            return Ok(json!({"ok": true, "already_installed": true, "model": model}));
        }
        let dir = model.parent().expect("the model sits in a folder");
        let tmp = fetch_pinned(&self.pin, self.fetcher.as_ref(), ctx, dir).await?;
        tmp.persist(&model).map_err(|e| e.to_string())?;
        Ok(json!({"ok": true, "model": model, "licence": self.pin.licence}))
    }
}

#[async_trait]
impl ToolExecutor for SetupMattingTool {
    async fn execute(&self, _args: Value, ctx: &ToolContext) -> Result<String, RegentError> {
        Ok(match self.setup(ctx).await {
            Ok(done) => done.to_string(),
            Err(message) => tool_error_json(message),
        })
    }
}
