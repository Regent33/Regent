//! The router's part for the sandbox: its own file (file-size rule).

use super::super::Dispatcher;
use crate::domain::entities::RpcRequest;

impl Dispatcher {
    pub(in crate::application::dispatcher) async fn sandbox_request(&self, req: RpcRequest) {
        match req.method.as_str() {
            "sandbox.status" => self.sandbox_status(req).await,
            "sandbox.set" => self.sandbox_set(req).await,
            "sandbox.allow" => self.sandbox_domain(req, true).await,
            "sandbox.deny" => self.sandbox_domain(req, false).await,
            "sandbox.builds_off" => self.sandbox_builds_off(req).await,
            "sandbox.unlabel" => self.sandbox_unlabel(req).await,
            "sandbox.vm_setup" => self.sandbox_vm(req).await,
            "sandbox.vm_remove" => self.sandbox_vm(req).await,
            _ => self.unknown_method(req),
        }
    }
}
