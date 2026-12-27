//! Files on their way to a provider, and the finished ones coming back.

use super::{Api, Found, TIMEOUT, client};
use crate::infra::net::{validate_public_url, with_causes};
use crate::infra::video::stream_to;
use reqwest::{Client, Url, header::LOCATION};
use serde_json::Value;
use std::net::SocketAddr;
use std::path::Path;

/// How often a finished file may be somewhere else.
const HOPS: usize = 5;

impl Api {
    /// For an answer that is the file itself.
    pub(in crate::infra::generation) async fn post_for_file(
        &self,
        path: &str,
        body: &Value,
        dest: &Path,
        cap: u64,
    ) -> Result<(), String> {
        let request = self.client.post(self.url(path)).json(body);
        let resp = self.send(self.signed(request)).await?;
        if resp.status().is_success() {
            return stream_to(resp, dest, cap).await;
        }
        self.read(resp).await?;
        Err("it answered without a file".to_owned())
    }

    /// Hands over a file at an address the provider gave for it. That address
    /// is its own permission, so the key stays home.
    pub(in crate::infra::generation) async fn put(
        &self,
        url: &str,
        headers: &Value,
        bytes: Vec<u8>,
    ) -> Result<(), String> {
        let (url, door) = self.open(url).await?;
        let mut request = door.put(url).body(bytes);
        for (name, value) in headers.as_object().into_iter().flatten() {
            request = request.header(name, value.as_str().unwrap_or_default());
        }
        let sent = request.timeout(TIMEOUT).send().await;
        let status = sent.map_err(|e| with_causes(&e.without_url()))?.status();
        if status.is_success() {
            return Ok(());
        }
        Err(format!("sending the picture failed: HTTP {status}"))
    }

    /// The finished file, wherever the provider keeps it. Each step is
    /// checked again, and only the first can carry the key.
    pub(in crate::infra::generation) async fn fetch(
        &self,
        found: &Found,
        dest: &Path,
        cap: u64,
    ) -> Result<(), String> {
        let mut at = found.url.clone();
        for hop in 0..=HOPS {
            let (url, door) = self.open(&at).await?;
            let mut request = door.get(url.clone());
            if hop == 0 && found.signed && self.is_own(&url) {
                request = self.signed(request);
            }
            let resp = request.send().await;
            // The address may hold a signature of its own.
            let resp = resp.map_err(|e| with_causes(&e.without_url()))?;
            if !resp.status().is_redirection() {
                return stream_to(resp, dest, cap).await;
            }
            let next = resp.headers().get(LOCATION).and_then(|v| v.to_str().ok());
            let next = next.and_then(|to| url.join(to).ok());
            at = next.ok_or("the file moved, and nobody said where")?.into();
        }
        Err("the file kept moving, so it wasn't fetched".to_owned())
    }

    fn is_own(&self, url: &Url) -> bool {
        Url::parse(&self.base).is_ok_and(|base| base.origin() == url.origin())
    }

    /// Who to ask for an address the provider sent. Its own host is reached
    /// as ever. Any other has to be https and out on the internet, never this
    /// computer or its network, and stays the machine that was checked.
    async fn open(&self, url: &str) -> Result<(Url, Client), String> {
        let refused = |why: &str| format!("the provider's link wasn't opened: {why}");
        let url = Url::parse(url).map_err(|_| refused("it isn't a web address"))?;
        if self.is_own(&url) {
            return Ok((url, self.client.clone()));
        }
        if url.scheme() != "https" {
            return Err(refused("it isn't secure"));
        }
        let ip = validate_public_url(&url).await.map_err(|e| refused(&e))?;
        let port = url.port_or_known_default().unwrap_or(443);
        let host = url.host_str().unwrap_or_default();
        let door = client(Some((host, SocketAddr::new(ip, port))))?;
        Ok((url, door))
    }
}
