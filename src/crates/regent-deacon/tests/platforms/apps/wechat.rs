//! WeChat and WeCom: their proof is in the address, and WeCom seals the body.

use super::signed::{now, sha1_of_sorted};
use super::{Sent, number};

pub fn wechat(words: &str, key: &str) -> Sent {
    let nonce = number();
    let sum = sha1_of_sorted(&[key, &now(), &nonce]);
    Sent {
        query: format!("?signature={sum}&timestamp={}&nonce={nonce}", now()),
        headers: vec![],
        body: format!(
            "<xml><FromUserName><![CDATA[openid1]]></FromUserName>\
             <MsgType><![CDATA[text]]></MsgType><Content><![CDATA[{words}]]></Content></xml>"
        ),
    }
}

/// `hello wecom` from w1, sealed by the platform's own recipe with the key in
/// `KEYS`: padded to 32 bytes, 23 of them here.
const SEALED: &str = "70Gr5nnvKkO9ocqTiPqtul7Ke9lzfQeMHcAHHyL99NvYW3ikDTXcEQQ9B1RLCkVx1Sa1lXqP+bReemgN2xGubsCa8l/7p6AwfllSaIZvPrBfZIn/Y5SJfZin3D6tYPmgm2O2gkFXbm98A5Ll0L18KI2sLYWm9kwkMg64V2H51Qt/O+MMjP2dPMzAKA+QhPSvwyiSYUVQdWgtNn59VFoXxA==";
/// The number WeCom asks for when the address is set up, sealed the same way.
pub const SEALED_NUMBER: &str =
    "70Gr5nnvKkO9ocqTiPqtuj6NSTTdb8FabVXDgdfdK5HdHe8EohlNEloJRYvUYqzNJtM5R3FNNrTgHx09YGPoNg==";

pub fn wecom(_words: &str, key: &str) -> Sent {
    let query = wecom_query(SEALED, key);
    let body = format!("<xml><Encrypt><![CDATA[{SEALED}]]></Encrypt></xml>");
    Sent {
        query,
        headers: vec![],
        body,
    }
}

pub fn wecom_query(sealed: &str, key: &str) -> String {
    let sum = sha1_of_sorted(&[key, &now(), "n1", sealed]);
    format!("?msg_signature={sum}&timestamp={}&nonce=n1", now())
}
