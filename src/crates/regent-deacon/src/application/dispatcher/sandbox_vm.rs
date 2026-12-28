//! Owner-only offline VM management. The engine's own immutable pins must
//! match the bytes and hashes the caller displayed before confirmation.
use super::Dispatcher;
use super::sandbox_ops::status;
use crate::domain::entities::{RpcRequest, err_response, ok_response};
use regent_tools::SandboxHost;
use serde_json::{Value, json};

pub(super) fn details(host: &SandboxHost) -> Value {
    #[cfg(windows)]
    {
        json!({"files": regent_sandbox::BOOT_FILES, "installed": host.vm_installed()})
    }
    #[cfg(not(windows))]
    {
        let _ = host;
        Value::Null
    }
}

impl Dispatcher {
    pub(super) async fn sandbox_vm(&self, req: RpcRequest) {
        let Some(host) = self.sandbox_or_reply(&req) else {
            return;
        };
        let result = change(&host, &req.method, &req.params).await;
        match result {
            Ok(removed) => {
                let mut state = status(&host).await;
                state["removed"] = json!(removed);
                self.send(ok_response(req.id, state));
            }
            Err(why) => self.send(err_response(req.id, -32000, why)),
        }
    }
}

#[cfg(not(windows))]
async fn change(_: &SandboxHost, _: &str, _: &Value) -> Result<Vec<String>, String> {
    Err("Offline VM setup is available on Windows x64.".into())
}

#[cfg(windows)]
async fn change(host: &SandboxHost, method: &str, params: &Value) -> Result<Vec<String>, String> {
    match method {
        "sandbox.vm_setup" => {
            let source = params["source"]
                .as_str()
                .filter(|p| !p.trim().is_empty())
                .ok_or("Choose the local folder containing kernel and initrd.img.")?;
            let expected =
                json!({"source": source, "files": regent_sandbox::BOOT_FILES, "confirm": true});
            if params != &expected {
                return Err("Review and confirm the boot files for this build.".into());
            }
            host.setup_vm(source.into()).await?;
            Ok(Vec::new())
        }
        "sandbox.vm_remove" if params == &json!({"confirm": true}) => host.remove_vm().await,
        _ => Err("Confirm removal of the VM sandbox.".into()),
    }
}
