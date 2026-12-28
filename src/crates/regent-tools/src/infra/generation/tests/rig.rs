//! What the generation tests share: a provider on this machine, and a person
//! who answers. Nothing here leaves the computer or costs anything.

use super::codex::Codex;
use super::job::Timing;
use super::{GenerationConfig, MediaChoice, Provider, Setup};
use crate::domain::contracts::{ApprovalDecision, ApprovalHandler, ToolExecutor};
use crate::domain::entities::ToolContext;
use async_trait::async_trait;
use regent_kernel::contracts::questionnaire::{
    Answer, Questionnaire, QuestionnaireAnswer, render_text,
};
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

/// One request, as it arrived.
#[derive(Clone)]
pub(super) struct Seen {
    pub(super) line: String,
    headers: Vec<(String, String)>,
    pub(super) body: Vec<u8>,
}

impl Seen {
    pub(super) fn header(&self, name: &str) -> Option<&str> {
        let found = self.headers.iter().find(|(n, _)| n == name);
        found.map(|(_, value)| value.as_str())
    }

    pub(super) fn json(&self) -> Value {
        serde_json::from_slice(&self.body).unwrap()
    }
}

pub(super) enum Reply {
    Json(u16, Value),
    File(Vec<u8>),
    Redirect(String),
    HangUp,
}

pub(super) struct Fake {
    pub(super) at: String,
    seen: Arc<Mutex<Vec<Seen>>>,
}

impl Fake {
    /// `answer` gets the server's own address, the request line
    /// ("POST /images") and how many times it has come in, from 1.
    pub(super) async fn new(
        answer: impl Fn(&str, &str, usize) -> Reply + Send + Sync + 'static,
    ) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let at = format!("http://{}", listener.local_addr().unwrap());
        let seen = Arc::new(Mutex::new(Vec::<Seen>::new()));
        let (log, own) = (Arc::clone(&seen), at.clone());
        tokio::spawn(async move {
            while let Ok((mut socket, _)) = listener.accept().await {
                let Some(request) = read(&mut socket).await else {
                    continue;
                };
                let line = request.line.clone();
                let times = {
                    let mut log = log.lock().unwrap();
                    log.push(request);
                    log.iter().filter(|s| s.line == line).count()
                };
                let (status, extra, body) = match answer(&own, &line, times) {
                    Reply::Json(status, body) => (status, String::new(), body.to_string().into()),
                    Reply::File(bytes) => (200, String::new(), bytes),
                    Reply::Redirect(to) => (302, format!("location: {to}\r\n"), Vec::new()),
                    Reply::HangUp => continue,
                };
                let head = format!(
                    "HTTP/1.1 {status} X\r\n{extra}content-length: {}\r\nconnection: close\r\n\r\n",
                    body.len()
                );
                let _ = socket.write_all(head.as_bytes()).await;
                let _ = socket.write_all(&body).await;
            }
        });
        Self { at, seen }
    }

    pub(super) fn seen(&self) -> Vec<Seen> {
        self.seen.lock().unwrap().clone()
    }

    pub(super) fn lines(&self) -> Vec<String> {
        self.seen().into_iter().map(|s| s.line).collect()
    }

    pub(super) fn one(&self, line: &str) -> Seen {
        let mut all = self.seen().into_iter().filter(|s| s.line == line);
        all.next()
            .unwrap_or_else(|| panic!("no {line}: {:?}", self.lines()))
    }
}

async fn read(socket: &mut TcpStream) -> Option<Seen> {
    let mut raw = Vec::new();
    let mut part = [0u8; 8192];
    loop {
        let got = socket.read(&mut part).await.ok().filter(|n| *n > 0)?;
        raw.extend_from_slice(&part[..got]);
        let Some(end) = raw.windows(4).position(|w| w == b"\r\n\r\n") else {
            continue;
        };
        let head = String::from_utf8_lossy(&raw[..end]).into_owned();
        let mut lines = head.lines();
        let line = lines.next()?.trim_end_matches(" HTTP/1.1").to_owned();
        let headers: Vec<(String, String)> = lines
            .filter_map(|l| l.split_once(": "))
            .map(|(n, v)| (n.to_lowercase(), v.to_owned()))
            .collect();
        let length = headers.iter().find(|(n, _)| n == "content-length");
        let length: usize = length.map_or(0, |(_, v)| v.parse().unwrap());
        let mut body = raw[end + 4..].to_vec();
        while body.len() < length {
            let got = socket.read(&mut part).await.ok().filter(|n| *n > 0)?;
            body.extend_from_slice(&part[..got]);
        }
        return Some(Seen {
            line,
            headers,
            body,
        });
    }
}

/// Auto mode on (`request` says yes), and a person for everything else.
#[derive(Default)]
pub(super) struct Person {
    pub(super) pays: bool,
    /// What they answer to "which kind of video?".
    pub(super) picks: Option<Answer>,
    pub(super) asked: Mutex<Vec<String>>,
}

#[async_trait]
impl ApprovalHandler for Person {
    async fn request(&self, _tool: &str, _action: &str, _reason: &str) -> ApprovalDecision {
        ApprovalDecision::Approve
    }

    async fn request_spend(&self, _tool: &str, action: &str, _reason: &str) -> ApprovalDecision {
        self.asked.lock().unwrap().push(action.to_owned());
        if self.pays {
            ApprovalDecision::Approve
        } else {
            ApprovalDecision::Deny
        }
    }

    fn can_ask_to_spend(&self) -> bool {
        true
    }

    async fn request_structured(&self, card: &Questionnaire) -> QuestionnaireAnswer {
        self.asked.lock().unwrap().push(render_text(card));
        let picks = self.picks.clone();
        QuestionnaireAnswer {
            questionnaire_id: card.id.clone(),
            cancelled: picks.is_none(),
            answers: picks
                .map(|answer| (card.questions[0].id.clone(), answer))
                .into_iter()
                .collect(),
        }
    }
}

impl Person {
    pub(super) fn paying() -> Arc<Self> {
        Arc::new(Self {
            pays: true,
            ..Self::default()
        })
    }

    pub(super) fn asked(&self) -> Vec<String> {
        self.asked.lock().unwrap().clone()
    }
}

/// Every provider has a key here, and the older settings have none.
fn keys(name: &str) -> Option<String> {
    (name.ends_with("_API_KEY") && !name.starts_with("REGENT_")).then(|| format!("for-{name}"))
}

pub(super) fn chosen(provider: Provider, model: &str) -> MediaChoice {
    MediaChoice {
        provider,
        model: model.to_owned(),
        base_url: String::new(),
    }
}

/// The same choice for pictures, clips and sound, answered by `fake`.
pub(super) fn setup(choice: MediaChoice, fake: &Fake) -> Setup {
    let config = GenerationConfig {
        image: choice.clone(),
        video: choice.clone(),
        audio: choice,
    };
    Setup {
        settings: Box::new(move || config.clone()),
        env: keys,
        timing: Timing {
            first: Duration::from_millis(5),
            longest: Duration::from_millis(10),
            limit: Duration::from_millis(400),
        },
        at: Some(fake.at.clone()),
        codex: Codex::of_the_owner(),
    }
}

pub(super) fn session(person: &Arc<Person>) -> (tempfile::TempDir, ToolContext) {
    let dir = tempfile::tempdir().unwrap();
    let ctx = ToolContext::new(dir.path().to_path_buf(), person.clone())
        .with_regent_home(dir.path().join("home"));
    (dir, ctx)
}

pub(super) async fn call(tool: &dyn ToolExecutor, args: Value, ctx: &ToolContext) -> Value {
    serde_json::from_str(&tool.execute(args, ctx).await.unwrap()).unwrap()
}

pub(super) fn why(result: &Value) -> &str {
    let error = result["error"].as_str();
    error.unwrap_or_else(|| panic!("no error in {result}"))
}

pub(super) fn png() -> Vec<u8> {
    let mut out = std::io::Cursor::new(Vec::new());
    let dot = image::DynamicImage::new_rgb8(2, 2);
    dot.write_to(&mut out, image::ImageFormat::Png).unwrap();
    out.into_inner()
}

pub(super) fn priced(usd: &str) -> Reply {
    Reply::Json(200, json!({ "usd": usd }))
}
