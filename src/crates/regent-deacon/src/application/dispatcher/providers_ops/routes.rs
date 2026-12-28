//! The router's part for the providers: its own file, so `mod.rs` stays one
//! screen per family (file-size rule).

use super::Dispatcher;
use crate::domain::entities::RpcRequest;

impl Dispatcher {
    #[rustfmt::skip]
    pub(in crate::application::dispatcher) fn providers_request(&self, req: RpcRequest) {
        match req.method.as_str() {
            "providers.catalog" => self.providers_catalog(req),
            "providers.list" => self.providers_list(req),
            "providers.models" => self.providers_models(req),
            "providers.local" => self.providers_local(req),
            "providers.remove" => self.providers_remove(req),
            "providers.prices" => self.providers_prices(req),
            "providers.test" => self.providers_test(req),
            "chatgpt.sign_in" => self.chatgpt(req),
            "chatgpt.sign_out" => self.chatgpt(req),
            "chatgpt.status" => self.chatgpt(req),
            _ => self.unknown_method(req),
        }
    }
}
