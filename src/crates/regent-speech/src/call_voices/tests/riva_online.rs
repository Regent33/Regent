//! NVIDIA's streaming voice against a stand-in in this process: nothing goes
//! out, and no real key is used.
use super::*;
use std::sync::{Arc, Mutex};
use tonic::codegen::{BoxFuture, BoxStream, Context, Poll, Service, http, tokio_stream};
use tonic::{Request, Response, Status, body};

/// Answers with `pieces`, then refuses with `end` if it has one.
#[derive(Clone)]
struct Riva {
    pieces: Vec<Vec<u8>>,
    end: Option<Status>,
    asked: Arc<Mutex<Vec<String>>>,
}

impl Service<Request<SynthesizeSpeechRequest>> for Riva {
    type Response = Response<BoxStream<SynthesizeSpeechResponse>>;
    type Error = Status;
    type Future = std::future::Ready<Result<Self::Response, Status>>;
    fn poll_ready(&mut self, _: &mut Context<'_>) -> Poll<Result<(), Status>> {
        Poll::Ready(Ok(()))
    }
    fn call(&mut self, _: Request<SynthesizeSpeechRequest>) -> Self::Future {
        let sound = |audio| Ok(SynthesizeSpeechResponse { audio });
        let lines: Vec<_> = self.pieces.drain(..).map(sound).collect();
        let lines = lines.into_iter().chain(self.end.take().map(Err));
        let lines: BoxStream<_> = Box::pin(tokio_stream::iter(lines.collect::<Vec<_>>()));
        std::future::ready(Ok(Response::new(lines)))
    }
}

/// The wire side of the same stand-in.
#[derive(Clone)]
struct Wire(Riva);

impl Service<http::Request<body::Body>> for Wire {
    type Response = http::Response<body::Body>;
    type Error = std::convert::Infallible;
    type Future = BoxFuture<Self::Response, Self::Error>;
    fn poll_ready(&mut self, _: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
        Poll::Ready(Ok(()))
    }
    fn call(&mut self, request: http::Request<body::Body>) -> Self::Future {
        let riva = self.0.clone();
        let header = |name| request.headers().get(name).unwrap().to_str().unwrap();
        let seen = [request.uri().path(), header("function-id")].map(str::to_owned);
        riva.asked.lock().unwrap().extend(seen);
        Box::pin(async move {
            type Codec = tonic_prost::ProstCodec<SynthesizeSpeechResponse, SynthesizeSpeechRequest>;
            let mut server = tonic::server::Grpc::new(Codec::default());
            Ok(server.server_streaming(riva, request).await)
        })
    }
}

fn riva(pieces: &[&[u8]], end: Option<Status>) -> Wire {
    Wire(Riva {
        pieces: pieces.iter().map(|p| p.to_vec()).collect(),
        end,
        asked: Arc::default(),
    })
}

const VOICE: &str = "Magpie-Multilingual.EN-US.Jason";

#[tokio::test]
async fn the_sound_comes_in_pieces() {
    let wire = riva(&[&[1, 0], &[], &[2, 0]], None);
    let mut speaking = speak(wire.clone(), "fixture", VOICE, "Hi.").await.unwrap();
    assert_eq!(speaking.next().await.unwrap(), Some(vec![1, 0]));
    assert_eq!(speaking.next().await.unwrap(), Some(vec![2, 0]));
    assert_eq!(speaking.next().await.unwrap(), None);
    assert_eq!(*wire.0.asked.lock().unwrap(), [ONLINE, MAGPIE_FUNCTION]);
}

#[tokio::test]
async fn a_refusal_comes_before_the_first_sound_and_reads_like_any_other() {
    let refused = Status::unauthenticated("no such key: fixture");
    let wire = riva(&[], Some(refused));
    let (why, http) = speak(wire, "fixture", VOICE, "Hi.").await.err().unwrap();
    assert_eq!(http, 401);
    assert!(
        why.contains("refused the key") && !why.contains("fixture"),
        "{why}"
    );
    let silent = speak(riva(&[], None), "fixture", VOICE, "Hi.").await;
    assert_eq!(silent.err().unwrap().1, 503);
}

#[tokio::test]
async fn one_that_stops_midway_says_so() {
    let wire = riva(&[&[1, 0]], Some(Status::unavailable("gone")));
    let mut speaking = speak(wire, "fixture", VOICE, "Hi.").await.unwrap();
    assert!(speaking.next().await.unwrap().is_some());
    assert!(speaking.next().await.is_err());
}
