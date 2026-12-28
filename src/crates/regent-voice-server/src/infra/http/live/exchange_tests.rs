//! A turn in which the model asks for things, in every provider's words.
use super::super::{output::CLOSED, socket::Socket};
use super::*;
use futures::{SinkExt, StreamExt};
use regent_speech::live::MODELS;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use tokio::net::{TcpListener, TcpStream};
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream, tungstenite::Message};

type Server = WebSocketStream<TcpStream>;

async fn line() -> (Socket, Server) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let tcp = TcpStream::connect(addr).await.unwrap();
    let there = tokio::spawn(async move {
        let stream = listener.accept().await.unwrap().0;
        tokio_tungstenite::accept_async(stream).await.unwrap()
    });
    let tcp = MaybeTlsStream::Plain(tcp);
    let here = tokio_tungstenite::client_async(format!("ws://{addr}"), tcp).await;
    (here.unwrap().0, there.await.unwrap())
}

/// What the App sent, up to the first message `last` is true for.
async fn heard(server: &mut Server, last: impl Fn(&str) -> bool) -> Vec<String> {
    let mut all = Vec::new();
    loop {
        let text = server.next().await.unwrap().unwrap().to_string();
        let done = last(&text);
        all.push(text);
        if done {
            return all;
        }
    }
}

async fn say(server: &mut Server, event: Value) {
    server.send(Message::text(event.to_string())).await.unwrap();
}

fn turn(hand_over: impl Fn() -> BoxFuture<'static, String> + Send + Sync + 'static) -> Turn {
    Turn {
        pcm: vec![1; 19_200],
        pictures: vec![b"jpeg".to_vec()],
        note: Some("The caller gives you: cat.png".into()),
        words: async { Some("Open Notepad.".to_owned()) }.boxed().shared(),
        hand_over: Box::new(hand_over),
    }
}

/// The model wants a diagram drawn and the caller's words passed on.
fn asks(wire: Wire) -> Value {
    let spec = "{\"type\":\"flow\",\"title\":\"Seed\"}";
    let call = |id: &str, name: &str, args: Value| json!({"type":"function_call","call_id":id,"name":name,"arguments":args.to_string()});
    match wire {
        Wire::Live => json!({"type":"session.delegation.created",
            "delegation":{"id":"h","type":"delegation","target":"client"}}),
        Wire::Gemini => json!({"toolCall":{"functionCalls":[
            {"id":"d","name":"show_diagram","args":{"spec":spec}},
            {"id":"h","name":"hand_over"}]}}),
        _ => json!({"type":"response.done","response":{"status":"completed","output":[
            call("d", "show_diagram", json!({"spec":spec})), call("h", "hand_over", json!({}))]}}),
    }
}

fn speaks(wire: Wire) -> Vec<Value> {
    let sound = "AAD/fw==";
    match wire {
        Wire::Live => vec![json!({"type":"session.output_audio.delta","delta":sound})],
        Wire::Gemini => vec![
            json!({"serverContent":{"turnComplete":true,"modelTurn":{"parts":[
            {"inlineData":{"data":sound,"mimeType":"audio/pcm;rate=24000"}}]}}}),
        ],
        _ => vec![
            json!({"type":"response.audio.delta","delta":sound}),
            json!({"type":"response.done","response":{"status":"completed","output":[]}}),
        ],
    }
}

#[tokio::test]
async fn what_a_model_asks_for_is_done_and_told_to_it() {
    for model in MODELS.iter().filter(|m| !m.is_legacy_qwen()) {
        let (api, id) = (model.wire, model.id);
        let (mut ws, mut server) = line().await;
        let peer = tokio::spawn(async move {
            let first = heard(&mut server, |m| match api {
                Wire::Live => m.contains("input_audio.append"),
                Wire::Gemini => m.contains("activityEnd"),
                _ => m.contains("response.create"),
            });
            let first = first.await;
            say(&mut server, asks(api)).await;
            let last = |m: &str| match api {
                Wire::Live => m.contains("commentary.append"),
                Wire::Gemini => m.contains("\"id\":\"h\""),
                _ => m.contains("response.create"),
            };
            let told = heard(&mut server, last).await;
            for event in speaks(api) {
                say(&mut server, event).await;
            }
            // The line stays open, as a provider's does.
            while let Some(Ok(_)) = server.next().await {}
            (first, told)
        });
        let (tx, mut rx) = tokio::sync::mpsc::channel(32);
        let mut turn = turn(|| async { "Notepad is open.".to_owned() }.boxed());
        if !abilities::sees(model) {
            turn.pictures.clear();
        }
        let mut out = Output::default();
        exchange(&mut ws, model, &turn, &tx, &mut out)
            .await
            .unwrap();
        assert!(out.handed_over, "{id}");
        drop((ws, tx));
        let (first, told) = peer.await.unwrap();

        let at = |what: &str| first.iter().position(|m| m.contains(what));
        assert!(at("cat.png").is_some(), "{id} is told of the file");
        if abilities::sees(model) {
            let jpeg = at("anBlZw==").expect("the picture itself");
            let sound = at("audio_buffer.append").or(at("\"audio\":{")).unwrap();
            assert_eq!(api == Wire::Qwen, sound < jpeg, "{id}: its own order");
        }
        let told = told.join("\n");
        assert!(told.contains("Notepad is open."), "{id}: {told}");
        let mut lines = Vec::new();
        while let Some(line) = rx.recv().await {
            lines.push(line);
        }
        let lines = lines.join("\n");
        let draws = api != Wire::Live;
        assert_eq!(lines.contains("\"drawn\""), draws, "{id}");
        let captioned = matches!(api, Wire::Realtime | Wire::Qwen);
        assert_eq!(lines.contains("Open Notepad."), captioned, "{id}");
        assert!(lines.contains("\"audio\""), "{id}");
    }
}

/// The line to the provider breaks while Regent is working: the work is
/// finished all the same, so its answer can be said on this computer.
#[tokio::test]
async fn work_is_finished_when_the_line_breaks() {
    let model = MODELS.iter().find(|m| m.wire == Wire::Gemini).unwrap();
    let (mut ws, mut server) = line().await;
    tokio::spawn(async move {
        heard(&mut server, |m| m.contains("activityEnd")).await;
        say(&mut server, asks(Wire::Gemini)).await;
    });
    let finished = Arc::new(AtomicBool::new(false));
    let done = Arc::clone(&finished);
    let turn = turn(move || {
        let done = Arc::clone(&done);
        async move {
            tokio::time::sleep(Duration::from_millis(150)).await;
            done.store(true, Ordering::SeqCst);
            "Done.".to_owned()
        }
        .boxed()
    });
    let (tx, _rx) = tokio::sync::mpsc::channel(32);
    let done = exchange(&mut ws, model, &turn, &tx, &mut Output::default()).await;
    assert_eq!(done, Err(CLOSED));
    assert!(finished.load(Ordering::SeqCst));
}
