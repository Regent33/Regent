use super::{exchange, output::Output, socket, wire};
use axum::{body::Body, http::StatusCode};
use futures::{FutureExt, SinkExt, StreamExt};
use regent_speech::live::{self, MODELS, Wire};
use serde_json::{Value, json};
use tokio_tungstenite::tungstenite::handshake::server::{Request, Response};
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream, tungstenite::Message};
use tower::ServiceExt;

#[tokio::test]
async fn live_route_rejects_untrusted_or_unbound_audio() {
    let (app, _) = super::super::tests::app();
    for (token, session, expected) in [("", "", 401), ("sekrit", "", 400), ("sekrit", "other", 404)]
    {
        let mut req = super::super::tests::req("POST", "/call/live?model=gpt-live-1.2")
            .header("x-call-token", token);
        if !session.is_empty() {
            req = req.header("x-call-session", session);
        }
        let res = app
            .clone()
            .oneshot(req.body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::from_u16(expected).unwrap());
    }
}

#[tokio::test]
async fn each_model_sends_pcm_and_streams_audio_over_a_real_loopback_websocket() {
    for model in MODELS {
        let id = model.id;
        let place = match id {
            "local" => "ws://127.0.0.1:8080/v1/realtime?model=my-voice",
            _ if model.workspace() => "ws-test",
            _ => "",
        };
        let saved = live::select(id, 1, place).unwrap();
        let choice = live::parse(&saved).unwrap().unwrap();
        let endpoint = wire::endpoint(&choice);
        assert!(endpoint.starts_with("wss://") || endpoint == place);
        assert!(!endpoint.contains("key="));
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let api = model.wire;
        let peer = tokio::spawn(async move {
            let mut server = tokio_tungstenite::accept_async(listener.accept().await.unwrap().0)
                .await
                .unwrap();
            if api == Wire::Qwen {
                server
                    .send(Message::text(r#"{"type":"session.created"}"#))
                    .await
                    .unwrap();
            }
            let raw = server.next().await.unwrap().unwrap();
            let setup: Value = serde_json::from_slice(&raw.into_data()).unwrap();
            assert!(
                setup.to_string().contains("## Your constitution"),
                "ADR-028"
            );
            // A man's voice by name, but for the one that has its own.
            let voice = model.voice(None);
            assert_eq!(voice.is_none(), id == "local");
            let named = voice.is_some_and(|v| setup.to_string().contains(&format!(":\"{v}\"")));
            assert_eq!(named, voice.is_some(), "{setup}");
            let ack = match api {
                Wire::Gemini => {
                    assert_eq!(setup["setup"]["model"], format!("models/{id}"));
                    json!({"setupComplete":{}})
                }
                Wire::Live => {
                    assert_eq!(setup["session"]["model"], id);
                    json!({"type":"session.started"})
                }
                _ => {
                    assert_eq!(setup["type"], "session.update");
                    json!({"type":"session.updated"})
                }
            };
            server.send(Message::text(ack.to_string())).await.unwrap();
            let mut audio = false;
            loop {
                let data = server.next().await.unwrap().unwrap().into_data();
                let v: Value = serde_json::from_slice(&data).unwrap();
                audio |= v.get("audio").is_some() || v["realtimeInput"].get("audio").is_some();
                if v["type"] == "response.create"
                    || v["type"] == "session.input_audio.append"
                    || v["realtimeInput"].get("activityEnd").is_some()
                {
                    break;
                }
            }
            assert!(audio);
            let audio = match api {
                Wire::Gemini => {
                    json!({"serverContent":{"modelTurn":{"parts":[{"inlineData":{"data":"AAD/fw==","mimeType":"audio/pcm;rate=24000"}}]},"turnComplete":true}})
                }
                Wire::Live => json!({"type":"session.output_audio.delta","delta":"AAD/fw=="}),
                Wire::Realtime => json!({"type":"response.output_audio.delta","delta":"AAD/fw=="}),
                Wire::Qwen => json!({"type":"response.audio.delta","delta":"AAD/fw=="}),
            };
            server.send(Message::text(audio.to_string())).await.unwrap();
            if matches!(api, Wire::Qwen | Wire::Realtime) {
                server
                    .send(Message::text(
                        r#"{"type":"response.done","response":{"status":"completed"}}"#,
                    ))
                    .await
                    .unwrap();
            }
            if api == Wire::Live {
                while let Some(Ok(data)) = server.next().await {
                    if data.to_string().contains("session.close") {
                        break;
                    }
                }
            }
        });
        let tcp = tokio::net::TcpStream::connect(addr).await.unwrap();
        let (mut ws, _): (WebSocketStream<_>, _) =
            tokio_tungstenite::client_async(format!("ws://{addr}"), MaybeTlsStream::Plain(tcp))
                .await
                .unwrap();
        let (tx, mut rx) = tokio::sync::mpsc::channel(8);
        let pcm = wire::pcm(api, &vec![0.5; 3200]);
        assert_eq!(
            pcm.len(),
            if matches!(api, Wire::Live | Wire::Realtime) {
                9600
            } else {
                6400
            }
        );
        tokio::time::timeout(std::time::Duration::from_secs(6), async {
            let turn = exchange::Turn {
                pcm,
                pictures: Vec::new(),
                note: None,
                words: async { None }.boxed().shared(),
                hand_over: Box::new(|| panic!("nothing was asked for")),
            };
            socket::handshake(&mut ws, &choice, &[], true)
                .await
                .unwrap();
            exchange::exchange(&mut ws, model, &turn, &tx, &mut Output::default())
                .await
                .unwrap();
            assert!(rx.recv().await.unwrap().contains("UklG"));
            peer.await.unwrap();
        })
        .await
        .unwrap();
    }
}

/// From the saved choice to the open line, with a key saved for the others.
#[tokio::test]
async fn the_server_on_this_computer_is_reached_without_a_key() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let peer = tokio::spawn(async move {
        let mut asked = Vec::new();
        let look = |req: &Request, res: Response| {
            asked.push(req.uri().to_string());
            asked.extend(req.headers().keys().map(ToString::to_string));
            Ok(res)
        };
        let stream = listener.accept().await.unwrap().0;
        let line = tokio_tungstenite::accept_hdr_async(stream, look).await;
        let mut line = line.unwrap();
        line.next().await.unwrap().unwrap();
        let ack = Message::text(r#"{"type":"session.updated"}"#);
        line.send(ack).await.unwrap();
        asked
    });
    let at = format!("ws://127.0.0.1:{port}/v1/realtime?model=my-voice");
    let choice = live::parse(&live::select("local", 1, &at).unwrap());
    let choice = choice.unwrap().unwrap();
    let key = super::key_for("OPENAI_API_KEY=made-up\n", &choice).unwrap();
    assert_eq!(key, "");
    socket::connect(&choice, &key, &[]).await.unwrap();
    let asked = peer.await.unwrap();
    assert_eq!(asked[0], "/v1/realtime?model=my-voice");
    assert!(!asked.iter().any(|h| h == "authorization"), "{asked:?}");

    let gone = socket::connect(&choice, &key, &[]).await.err().unwrap();
    assert!(socket::said(choice.model, gone).contains("isn't running"));
}

/// "Test connection" used to send a locked key as it is saved.
#[cfg(windows)]
#[test]
fn a_locked_key_is_unlocked_for_a_call_and_for_its_test() {
    let sealed = regent_kernel::key_lock::seal("made-up-key").unwrap();
    let env = format!("GEMINI_API_KEY={sealed}\n");
    let choice = live::parse("gemini-live-1|1|").unwrap().unwrap();
    assert_eq!(super::key_for(&env, &choice).unwrap(), "made-up-key");
    assert!(super::key_for("", &choice).unwrap_err().contains("missing"));
}

#[test]
fn live_websocket_tls_has_a_provider_even_in_the_onnx_build() {
    socket::ensure_tls();
    assert!(rustls::crypto::CryptoProvider::get_default().is_some());
}

#[tokio::test]
async fn live_controls_require_a_call_token_and_explicit_test_consent() {
    let (app, _) = super::super::tests::app();
    let check = "/call/live/check?model=gpt-live-1.2&slot=1&consent=false";
    for (path, token, code) in [
        (check, "", 401),
        (check, "sekrit", 403),
        ("/call/live/close", "", 401),
        ("/call/live/close", "sekrit", 400),
    ] {
        let req = super::super::tests::req("POST", path).header("x-call-token", token);
        let res = app
            .clone()
            .oneshot(req.body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::from_u16(code).unwrap());
    }
}

/// Voices come and go. One that is refused must not end the call.
#[tokio::test]
async fn a_refused_voice_is_left_out() {
    let choice = live::parse("gemini-live-1|1|").unwrap().unwrap();
    let named = wire::setup(&choice, &[], true).to_string();
    let plain = wire::setup(&choice, &[], false).to_string();
    assert!(named.contains("Puck") && !plain.contains("speechConfig"));
}
