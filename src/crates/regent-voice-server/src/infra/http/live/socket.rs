use super::{
    output::{CLOSED, Exchange, FAILED, Result},
    wire,
};
use futures::{SinkExt, StreamExt};
use regent_speech::live::{Choice, Model, Wire};
use serde_json::Value;
use tokio_tungstenite::{
    MaybeTlsStream, WebSocketStream,
    tungstenite::{Message, client::IntoClientRequest, protocol::WebSocketConfig},
};

pub(super) type Socket = WebSocketStream<MaybeTlsStream<tokio::net::TcpStream>>;
pub(super) const TIMEOUT: &str = "No live voice response. Check the connection and try again.";
const UNREACHED: &str = "Cannot connect to live voice. Check your network and try again.";

/// The same failure in words that fit the model on this computer, which has no
/// network, account or key.
pub(super) fn said(model: &Model, why: &'static str) -> &'static str {
    match why {
        _ if !model.is_local() => why,
        UNREACHED => "LocalAI isn't running at the saved address. Start it and try again.",
        FAILED => "LocalAI refused the call. Its model has to be a voice pipeline; see its log.",
        _ => why,
    }
}

pub(super) async fn read(ws: &mut Socket) -> Result<Value> {
    loop {
        let raw = match ws.next().await {
            Some(Ok(Message::Text(t))) => t.as_bytes().to_vec(),
            Some(Ok(Message::Binary(b))) => b.to_vec(),
            Some(Ok(Message::Ping(_))) => {
                ws.flush().await.map_err(|_| CLOSED)?;
                continue;
            }
            Some(Ok(Message::Pong(_))) => continue,
            _ => return Err(CLOSED),
        };
        let v: Value = serde_json::from_slice(&raw).map_err(|_| FAILED)?;
        if v.get("error").is_some() || v["type"] == "error" {
            return Err(FAILED);
        }
        return Ok(v);
    }
}
pub(super) async fn send(ws: &mut Socket, event: Value) -> Result<()> {
    ws.send(Message::text(event.to_string()))
        .await
        .map_err(|_| CLOSED)
}

// ONNX uses ring while the speech clients enable aws-lc. With both features
// rustls cannot pick a default when tungstenite builds its first TLS client.
pub(super) fn ensure_tls() {
    if rustls::crypto::CryptoProvider::get_default().is_none() {
        let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
    }
}

pub(super) async fn connect(choice: &Choice, key: &str, history: &[Exchange]) -> Result<Socket> {
    ensure_tls();
    let mut ws = open(choice, key).await?;
    // Voices come and go: one that is refused leaves the provider's own.
    match handshake(&mut ws, choice, history, true).await {
        Err(_) if choice.model.voice(None).is_some() => {}
        done => return done.map(|()| ws),
    }
    ws = open(choice, key).await?;
    handshake(&mut ws, choice, history, false).await?;
    Ok(ws)
}

async fn open(choice: &Choice, key: &str) -> Result<Socket> {
    let mut req = wire::endpoint(choice)
        .into_client_request()
        .map_err(|_| FAILED)?;
    let (name, value) = if choice.model.is_local() {
        // Any program could be listening there: it gets no key.
        ("user-agent", "Regent".parse())
    } else if choice.model.wire == Wire::Gemini {
        (
            "x-goog-api-key",
            key.parse::<tokio_tungstenite::tungstenite::http::HeaderValue>(),
        )
    } else {
        ("authorization", format!("Bearer {key}").parse())
    };
    let mut header = value.map_err(|_| "Invalid live voice credential.")?;
    header.set_sensitive(true);
    req.headers_mut().insert(name, header);
    let cfg = WebSocketConfig::default()
        .max_message_size(Some(2 << 20))
        .max_frame_size(Some(2 << 20));
    let (ws, _) = tokio_tungstenite::connect_async_with_config(req, Some(cfg), true)
        .await
        .map_err(|e| match e {
            tokio_tungstenite::tungstenite::Error::Http(_) => FAILED,
            _ => UNREACHED,
        })?;
    Ok(ws)
}

pub(super) async fn handshake(
    ws: &mut Socket,
    choice: &Choice,
    history: &[Exchange],
    named: bool,
) -> Result<()> {
    let api = choice.model.wire;
    if api == Wire::Qwen && read(ws).await?["type"] != "session.created" {
        return Err(FAILED);
    }
    send(ws, wire::setup(choice, history, named)).await?;
    for _ in 0..12 {
        if wire::ready(api, &read(ws).await?) {
            return Ok(());
        }
    }
    Err(FAILED)
}
