//! Every platform's own servers, played by one on this computer: it writes down
//! what Regent asks of them and answers like they do. And Regent's side of it,
//! with a stand-in for the turn itself.

use crate::apps::{KEYS, Sent, google};
use crate::discord::{Line, answer_the_phone};
use crate::server::Server;
use async_trait::async_trait;
use axum::Router;
use axum::body::{Body, Bytes};
use axum::extract::WebSocketUpgrade;
use axum::http::{HeaderMap, Request, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use axum::routing::any;
use regent_deacon::DeaconError;
use regent_deacon::infra::http_listener::{ChatReply, ChatService};
use regent_deacon::infra::webhook;
use regent_gateway::{AuthPolicy, AuthSnapshot, QueueGate, RateLimiter, Seen};
use serde_json::{Value, json};
use std::collections::VecDeque;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;
use tokio::sync::{Mutex as Turn, MutexGuard};
use tower::ServiceExt;

/// One thing Regent asked of a platform.
#[derive(Clone, Debug)]
pub struct Call {
    /// Host, path and query.
    pub to: String,
    pub auth: String,
    /// Form fields as they read, not as they travel.
    pub body: String,
}

#[derive(Default)]
struct Book {
    calls: Vec<Call>,
    /// What the next calls get instead of a yes.
    next: VecDeque<(u16, Value)>,
}

pub struct Town {
    pub server: Server,
    pub discord: Arc<Line>,
    book: Arc<Mutex<Book>>,
}

/// The town, for one test at a time: its address holds for the whole program.
pub async fn town() -> (&'static Town, MutexGuard<'static, ()>) {
    static TOWN: OnceLock<Town> = OnceLock::new();
    static ALONE: Turn<()> = Turn::const_new(());
    let alone = ALONE.lock().await;
    let town = TOWN.get_or_init(|| {
        // Nothing of this computer's own Regent: no home, no bot, no key.
        let own = std::env::vars().filter(|(name, _)| name.starts_with("REGENT_"));
        for (name, _) in own.collect::<Vec<_>>() {
            // SAFETY: as below.
            unsafe { std::env::remove_var(name) };
        }
        let home = concat!(env!("CARGO_TARGET_TMPDIR"), "/no-regent-home");
        // SAFETY: as below.
        unsafe { std::env::set_var("REGENT_HOME", home) };
        for (name, value) in KEYS {
            // SAFETY: before anything of Regent's runs in this program.
            unsafe { std::env::set_var(name, value) };
        }
        Town::open()
    });
    *town.book.lock().unwrap() = Book::default();
    (town, alone)
}

/// What an upload or a message gets back: each app reads its own field of it.
fn yes(base: &str) -> Value {
    json!({
        "ok": true, "errcode": 0, "code": 0,
        "id": "MEDIA1", "media_id": "MEDIA1", "file_id": "MEDIA1",
        "upload_url": format!("{base}/files.slack.com/upload/v1/abc"),
        "file_infos": [{"id": "MEDIA1"}],
        "data": {"file_key": "MEDIA1"},
    })
}

impl Town {
    fn open() -> Self {
        let book: Arc<Mutex<Book>> = Arc::default();
        let discord: Arc<Line> = Arc::default();
        let (here, line) = (Arc::clone(&book), Arc::clone(&discord));
        let routes = Router::new()
            .route(
                "/gateway.discord.gg/",
                any(move |ws: WebSocketUpgrade| {
                    let line = Arc::clone(&line);
                    async move { ws.on_upgrade(move |socket| answer_the_phone(socket, line)) }
                }),
            )
            .fallback(move |uri: Uri, headers: HeaderMap, body: Bytes| {
                let answer = asked(&here, &uri, &headers, &body);
                async move { answer }
            });
        let server = Server::open(routes);
        regent_gateway::use_stand_in(&server.url());
        Self {
            server,
            discord,
            book,
        }
    }

    pub fn answers_next(&self, status: u16, body: Value) {
        self.book.lock().unwrap().next.push_back((status, body));
    }

    pub fn calls(&self) -> Vec<Call> {
        self.book.lock().unwrap().calls.clone()
    }

    /// Waits until Regent has asked `n` things.
    pub async fn hears(&self, n: usize) -> Vec<Call> {
        for _ in 0..1200 {
            let calls = self.calls();
            if calls.len() >= n {
                return calls;
            }
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
        panic!("waited 30 s for {n} calls: {:?}", self.calls());
    }
}

fn asked(book: &Mutex<Book>, uri: &Uri, headers: &HeaderMap, body: &Bytes) -> Response {
    let to = uri.to_string().trim_start_matches('/').to_owned();
    if to.starts_with("www.googleapis.com/service_accounts/") {
        return axum::Json(google::public_keys()).into_response();
    }
    let word = |name: &str| headers.get(name).and_then(|v| v.to_str().ok());
    let sent = String::from_utf8_lossy(body);
    let form = word("content-type").is_some_and(|t| t.contains("urlencoded"));
    let base = format!("http://{}", word("host").unwrap_or_default());
    let mut book = book.lock().unwrap();
    book.calls.push(Call {
        to,
        auth: word("authorization").unwrap_or_default().to_owned(),
        body: if form {
            readable(&sent)
        } else {
            sent.into_owned()
        },
    });
    match book.next.pop_front() {
        Some((status, body)) => {
            let status = StatusCode::from_u16(status).unwrap();
            (status, [("retry-after", "0")], axum::Json(body)).into_response()
        }
        None => axum::Json(yes(&base)).into_response(),
    }
}

/// A form as a person reads it: `From=+1555&Body=hello you`.
fn readable(form: &str) -> String {
    let mut out = Vec::new();
    let mut bytes = form.bytes();
    while let Some(b) = bytes.next() {
        out.push(match b {
            b'+' => b' ',
            b'%' => {
                let hex: String = bytes.by_ref().take(2).map(char::from).collect();
                u8::from_str_radix(&hex, 16).unwrap()
            }
            b => b,
        });
    }
    String::from_utf8(out).unwrap()
}

/// Regent, answering `heard <words>` and remembering who said what where.
#[derive(Default)]
pub struct Regent {
    heard: Mutex<Vec<(String, String)>>,
}

impl Regent {
    pub fn heard(&self) -> Vec<(String, String)> {
        self.heard.lock().unwrap().clone()
    }
}

#[async_trait]
impl ChatService for Regent {
    async fn chat(&self, _: Option<String>, _: String) -> Result<ChatReply, DeaconError> {
        unimplemented!("the platforms' chats have a key")
    }

    async fn chat_keyed(&self, key: &str, message: String) -> Result<ChatReply, DeaconError> {
        let reply = format!("heard {message}");
        self.heard.lock().unwrap().push((key.to_owned(), message));
        Ok(ChatReply {
            session: "s".into(),
            reply,
        })
    }
}

/// The way in, open to everybody, with every app set up.
pub fn way_in() -> (Router, Arc<Regent>) {
    let everybody = AuthSnapshot {
        allow_all: true,
        ..Default::default()
    };
    way_in_for(everybody, Seen::in_memory())
}

/// The way in for `people`, with what `seen` remembers.
pub fn way_in_for(people: AuthSnapshot, seen: Seen) -> (Router, Arc<Regent>) {
    let regent: Arc<Regent> = Arc::default();
    let routes = webhook::router(
        webhook::registry_from_env(),
        Arc::clone(&regent) as Arc<dyn ChatService>,
        Arc::new(AuthPolicy::new(people)),
        Arc::new(RateLimiter::per_minute(0)),
        Arc::new(QueueGate::new(0)),
        Arc::new(seen),
    );
    (routes, regent)
}

/// The platform `app` sends `sent`; what Regent answers right away.
pub async fn post(routes: &Router, app: &str, sent: &Sent) -> (StatusCode, String) {
    let mut request = Request::post(format!("/webhook/{app}{}", sent.query));
    for (name, value) in &sent.headers {
        request = request.header(*name, value);
    }
    ask(routes, request, sent.body.clone()).await
}

pub async fn ask(
    routes: &Router,
    request: axum::http::request::Builder,
    body: String,
) -> (StatusCode, String) {
    let request = request.header("host", "regent.example");
    let request = request.body(Body::from(body)).unwrap();
    let response = routes.clone().oneshot(request).await.unwrap();
    let status = response.status();
    let body = axum::body::to_bytes(response.into_body(), 1 << 20).await;
    (status, String::from_utf8(body.unwrap().to_vec()).unwrap())
}
