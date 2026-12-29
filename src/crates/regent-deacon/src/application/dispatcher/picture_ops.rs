//! `picture.*` — the picture of a profile or a named agent: a photo, or a
//! character the App draws. The App and the terminal send the same file here, so a photo is cut and made small in one place.

use super::super::attachment_ops::MAX_ATTACHMENT_BYTES;
use super::super::{Dispatcher, image_preview};
use super::refusal;
use crate::domain::entities::{RpcRequest, err_response, ok_response};
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde_json::{Value, json};

/// The longest side of a kept photo, in pixels.
const PHOTO_SIDE: u32 = 512;

impl Dispatcher {
    /// `picture.list` → `[{owner: "profile"|"agent", name, picture}]`, where a
    /// picture is `{photo: "data:…"}` or `{shape, color, face, drawing?}`.
    pub(in crate::application::dispatcher) fn picture_list(&self, req: RpcRequest) {
        match self.sessions.pictures() {
            Ok(rows) => {
                let known = rows.into_iter().filter_map(|(owner, name, picture)| {
                    let picture: Value = serde_json::from_str(&picture).ok()?;
                    Some(json!({ "owner": owner, "name": name, "picture": picture }))
                });
                let list: Vec<Value> = known.collect();
                self.send(ok_response(req.id, json!(list)));
            }
            Err(e) => self.send(err_response(req.id, -32000, e.to_string())),
        }
    }

    /// `picture.set {owner, name, photo | look | remove: true}` → `{ok,
    /// picture}`. `photo` is an image file in base64, `look` a character.
    pub(in crate::application::dispatcher) async fn picture_set(&self, req: RpcRequest) {
        let text = |key: &str| req.params.get(key).and_then(Value::as_str);
        let (Some(owner), Some(name)) = (text("owner"), text("name")) else {
            let why = "picture.set needs 'owner' and 'name'";
            self.send(err_response(req.id, -32602, why));
            return;
        };
        let given = match (text("photo"), req.params.get("look")) {
            (Some(photo), None) => cut(photo.to_owned()).await.map(Some),
            (None, Some(look)) => character(look).map(|()| Some(look.clone())),
            (None, None) if req.params.get("remove") == Some(&Value::Bool(true)) => Ok(None),
            _ => Err("picture.set needs one of 'photo', 'look' or 'remove'".to_owned()),
        };
        let picture = match given {
            Ok(picture) => picture,
            Err(why) => return self.send(err_response(req.id, -32602, why)),
        };
        let kept = picture.as_ref().map(Value::to_string);
        match self.sessions.picture_set(owner, name, kept.as_deref()) {
            Ok(()) => self.send(ok_response(
                req.id,
                json!({ "ok": true, "picture": picture }),
            )),
            Err(e) => {
                let (code, why) = refusal(&e);
                self.send(err_response(req.id, code, why));
            }
        }
    }
}

/// A photo as it is kept. Decoding is CPU work; it stays off the reactor.
async fn cut(photo: String) -> Result<Value, String> {
    if photo.len() > MAX_ATTACHMENT_BYTES.div_ceil(3) * 4 {
        return Err("the photo is over 20 MB".to_owned());
    }
    let work = move || -> Result<Value, String> {
        let file = STANDARD
            .decode(photo)
            .map_err(|_| "'photo' is not valid base64".to_owned())?;
        let (mime, bytes) = image_preview::square(&file, PHOTO_SIDE)
            .map_err(|_| "that file is not a photo Regent can read: use PNG, JPG or WebP")?;
        let photo = format!("data:{mime};base64,{}", STANDARD.encode(bytes));
        Ok(json!({ "photo": photo }))
    };
    tokio::task::spawn_blocking(work)
        .await
        .unwrap_or_else(|error| Err(error.to_string()))
}

/// A character is three words, and for one drawn by hand its rows. The words
/// are the App's to know; here they are only kept short and plain.
fn character(look: &Value) -> Result<(), String> {
    let word = |v: &Value| {
        v.as_str().is_some_and(|s| {
            (1..=32).contains(&s.len()) && s.chars().all(|c| c.is_ascii() && !c.is_control())
        })
    };
    let rows = |v: &Value| {
        v.as_array()
            .is_some_and(|rows| rows.len() <= 32 && rows.iter().all(word))
    };
    let whole = look.as_object().is_some_and(|fields| {
        ["shape", "color", "face"]
            .iter()
            .all(|key| fields.get(*key).is_some_and(word))
            && fields.iter().all(|(key, value)| match key.as_str() {
                "shape" | "color" | "face" => true,
                "drawing" => rows(value),
                _ => false,
            })
    });
    if whole {
        return Ok(());
    }
    Err("'look' takes shape, color and face, and drawing for one drawn by hand".to_owned())
}

#[cfg(test)]
#[path = "tests/picture_ops.rs"]
mod tests;
