//! WeChat Work / WeCom (企业微信) callback adapter. WeCom uses the **same**
//! WXBizMsgCrypt scheme as WeChat (see [`super::wechat_crypto`]) but is *always*
//! encrypted: the `GET` verification `echostr` is itself ciphertext that must be
//! decrypted and echoed back as plaintext, and message `POST`s carry an
//! `<Encrypt>` body signed by `msg_signature` in the query string. Replies go
//! out-of-band via the corp message API with an operator-supplied access token.

use super::wechat_crypto;
use crate::domain::contracts::{
    SendAuth, SendBody, SendRequest, WebhookAdapter, WebhookFileSender, WebhookRequest,
};
use crate::domain::entities::{MessageEvent, OutboundMessage};
use crate::domain::errors::GatewayError;
use crate::domain::gate::sent_just_now;
use crate::infra::send::{accepted, at};
use async_trait::async_trait;
use serde_json::{Value, json};
use std::path::Path;

pub struct WeComAdapter {
    token: String,
    encoding_aes_key: String,
    access_token: Option<String>,
    agent_id: String,
}

impl WeComAdapter {
    #[must_use]
    pub fn new(
        token: impl Into<String>,
        encoding_aes_key: impl Into<String>,
        access_token: Option<String>,
        agent_id: impl Into<String>,
    ) -> Self {
        Self {
            token: token.into(),
            encoding_aes_key: encoding_aes_key.into(),
            access_token: access_token.filter(|t| !t.is_empty()),
            agent_id: agent_id.into(),
        }
    }

    fn parse_query(query: &str) -> Vec<(String, String)> {
        form_urlencoded::parse(query.as_bytes())
            .map(|(k, v)| (k.into_owned(), v.into_owned()))
            .collect()
    }

    fn url_query(url: &str) -> Vec<(String, String)> {
        Self::parse_query(url.split_once('?').map_or("", |(_, q)| q))
    }

    fn param<'a>(pairs: &'a [(String, String)], key: &str) -> Option<&'a str> {
        pairs
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.as_str())
    }
}

impl WebhookAdapter for WeComAdapter {
    fn platform(&self) -> &str {
        "wecom"
    }

    /// Signing material is in the query string — the body-only path can't
    /// verify it (the route uses `verify_request`).
    fn verify(&self, _body: &[u8], _signature: Option<&str>, _timestamp: Option<&str>) -> bool {
        false
    }

    fn verify_request(&self, request: &WebhookRequest<'_>) -> bool {
        let query = Self::url_query(request.url);
        let (Some(sig), Some(ts), Some(nonce)) = (
            Self::param(&query, "msg_signature"),
            Self::param(&query, "timestamp"),
            Self::param(&query, "nonce"),
        ) else {
            return false;
        };
        if !sent_just_now(ts) {
            return false;
        }
        let body = std::str::from_utf8(request.body).unwrap_or_default();
        let Some(encrypt) = wechat_crypto::xml_field(body, "Encrypt") else {
            return false;
        };
        wechat_crypto::ct_eq(
            wechat_crypto::signature(&[&self.token, ts, nonce, encrypt]).as_bytes(),
            sig.as_bytes(),
        )
    }

    /// WeCom's `echostr` is **encrypted**: verify the query signature, then
    /// decrypt and echo the plaintext challenge (unlike WeChat's plaintext one).
    fn verify_get(&self, query: &str) -> Option<String> {
        let pairs = Self::parse_query(query);
        let sig = Self::param(&pairs, "msg_signature")?;
        let ts = Self::param(&pairs, "timestamp")?;
        let nonce = Self::param(&pairs, "nonce")?;
        let echostr = Self::param(&pairs, "echostr")?;
        if !wechat_crypto::ct_eq(
            wechat_crypto::signature(&[&self.token, ts, nonce, echostr]).as_bytes(),
            sig.as_bytes(),
        ) {
            return None;
        }
        let plain = wechat_crypto::decrypt(&self.encoding_aes_key, echostr)?;
        String::from_utf8(plain).ok()
    }

    fn parse_webhook(&self, body: &[u8]) -> Result<Vec<MessageEvent>, GatewayError> {
        let raw = std::str::from_utf8(body).map_err(|e| GatewayError::Parse(e.to_string()))?;
        let Some(encrypt) = wechat_crypto::xml_field(raw, "Encrypt") else {
            return Ok(Vec::new());
        };
        let Some(bytes) = wechat_crypto::decrypt(&self.encoding_aes_key, encrypt) else {
            return Err(GatewayError::Parse(
                "wecom: undecryptable callback body".to_owned(),
            ));
        };
        let xml = String::from_utf8(bytes).map_err(|e| GatewayError::Parse(e.to_string()))?;
        let kind = wechat_crypto::xml_field(&xml, "MsgType");
        if let Some(what) = wechat_crypto::sent_instead(kind)
            && let Some(user) = wechat_crypto::xml_field(&xml, "FromUserName")
        {
            return Ok(vec![MessageEvent::unreadable(
                "wecom", user, user, what, "",
            )]);
        }
        if kind != Some("text") {
            return Ok(Vec::new());
        }
        let (Some(user), Some(text)) = (
            wechat_crypto::xml_field(&xml, "FromUserName"),
            wechat_crypto::xml_field(&xml, "Content"),
        ) else {
            return Ok(Vec::new());
        };
        Ok(vec![MessageEvent {
            platform: "wecom".to_owned(),
            chat_id: user.to_owned(),
            user_id: user.to_owned(),
            text: text.to_owned(),
            private: true,
        }])
    }

    fn send_request(&self, message: &OutboundMessage) -> SendRequest {
        let token = self.access_token.as_deref().unwrap_or_default();
        // WeCom's `agentid` is numeric — send it as a number when it parses,
        // else fall back to the raw string (constructor stays string-typed).
        let agent_id = self
            .agent_id
            .parse::<i64>()
            .map_or_else(|_| json!(self.agent_id), |n| json!(n));
        SendRequest {
            url: format!("https://qyapi.weixin.qq.com/cgi-bin/message/send?access_token={token}"),
            auth: SendAuth::None,
            body: SendBody::Json(json!({
                "touser": message.chat_id,
                "msgtype": "text",
                "agentid": agent_id,
                "text": { "content": message.text },
            })),
        }
    }

    fn inbound_message_ids(&self, body: &[u8]) -> Vec<(String, String)> {
        let sealed = std::str::from_utf8(body)
            .ok()
            .and_then(|raw| wechat_crypto::xml_field(raw, "Encrypt"));
        let open = sealed.and_then(|sealed| wechat_crypto::decrypt(&self.encoding_aes_key, sealed));
        wechat_crypto::message_id(&String::from_utf8(open.unwrap_or_default()).unwrap_or_default())
    }

    /// WeCom carries the signature in the query string, not a header.
    fn signature_header(&self) -> Option<&str> {
        None
    }

    /// 2048 bytes; a Chinese character is three.
    fn max_text(&self) -> usize {
        680
    }
}

mod files;

#[cfg(test)]
#[path = "wecom_tests.rs"]
mod tests;
